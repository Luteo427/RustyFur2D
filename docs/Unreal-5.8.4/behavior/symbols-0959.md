# Записи 958001–959000

[По модулям](README.md) · [Предыдущий том](symbols-0958.md) · [Следующий том](symbols-0960.md)

<a id="sym-958001"></a>

## FQuadricAttr::FQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 330 · prototype

```
FQuadricAttr::FQuadricAttr(const QVec3 p0,const QVec3 p1,const QVec3 p2,const float * a0,const float * a1,const float * a2,const float * AttributeWeights,uint32 NumAttributes)
```

[Разбор связанной реализации](symbols-0958.md#sym-957958)

<a id="sym-958002"></a>

## FQuadricAttr::Rebase

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 336 · prototype

```
void FQuadricAttr::Rebase(const FVector3f & Point,const float * Attributes,const float * AttributeWeights,uint32 NumAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-958003"></a>

## FQuadricAttr::Add

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 337 · prototype

```
void FQuadricAttr::Add(const FQuadricAttr & q,const FVector3f & Point,const float * Attribute,const float * AttributeWeights,uint32 NumAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-958004"></a>

## FQuadricAttr::Add

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 338 · prototype

```
void FQuadricAttr::Add(const FQuadricAttr & q,uint32 NumAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-958005"></a>

## FQuadricAttr::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 340 · prototype

```
void FQuadricAttr::Zero(uint32 NumAttributes)
```

[Разбор связанной реализации](symbols-0958.md#sym-957962)

<a id="sym-958006"></a>

## FQuadricAttr::Evaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 343 · prototype

```
float FQuadricAttr::Evaluate(const FVector3f & Point,const float * Attributes,const float * AttributeWeights,uint32 NumAttributes) const
```

Комментарий исходника

```
Evaluate error at point with attributes and weights
```

<a id="sym-958007"></a>

## FQuadricAttr::CalcAttributesAndEvaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 346 · prototype

```
float FQuadricAttr::CalcAttributesAndEvaluate(const FVector3f & Point,float * Attributes,const float * AttributeWeights,uint32 NumAttributes) const
```

Комментарий исходника

```
Calculate attributes for point and evaluate error
```

<a id="sym-958008"></a>

## TQuadricAttr::TQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 361 · function

```
TQuadricAttr::TQuadricAttr()
```

AST · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-958009"></a>

## TQuadricAttr::TQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 362 · prototype

```
TQuadricAttr::TQuadricAttr(const QVec3 p0,const QVec3 p1,const QVec3 p2,const float * a0,const float * a1,const float * a2,const float * AttributeWeights)
```

[Разбор связанной реализации](symbols-0959.md#sym-958017)

<a id="sym-958010"></a>

## TQuadricAttr::Rebase

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 368 · prototype

```
void TQuadricAttr::Rebase(const FVector3f & Point,const float * Attributes,const float * AttributeWeights)
```

[Разбор связанной реализации](symbols-0959.md#sym-958018)

<a id="sym-958011"></a>

## TQuadricAttr::Add

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 369 · prototype

```
void TQuadricAttr::Add(const TQuadricAttr<NumAttributes> & q,const FVector3f & Point,const float * Attribute,const float * AttributeWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-958012"></a>

## TQuadricAttr::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 371 · prototype

```
void TQuadricAttr::Zero()
```

[Разбор связанной реализации](symbols-0959.md#sym-958019)

<a id="sym-958013"></a>

## TQuadricAttr::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 373 · prototype

```
TQuadricAttr<NumAttributes> & TQuadricAttr::operator +=(const FQuadric & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-958014"></a>

## TQuadricAttr::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 374 · prototype

```
TQuadricAttr<NumAttributes> & TQuadricAttr::operator +=(const TQuadricAttr<NumAttributes> & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-958015"></a>

## TQuadricAttr::Evaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 377 · prototype

```
float TQuadricAttr::Evaluate(const FVector3f & Point,const float * Attributes,const float * AttributeWeights) const
```

Комментарий исходника

```
Evaluate error at point with attributes and weights
```

<a id="sym-958016"></a>

## TQuadricAttr::CalcAttributesAndEvaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 380 · prototype

```
float TQuadricAttr::CalcAttributesAndEvaluate(const FVector3f & Point,float * Attributes,const float * AttributeWeights) const
```

Комментарий исходника

```
Calculate attributes for point and evaluate error
```

<a id="sym-958017"></a>

## TQuadricAttr::TQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 387 · function

```
TQuadricAttr::TQuadricAttr(const QVec3 p0,const QVec3 p1,const QVec3 p2,const float * a0,const float * a1,const float * a2,const float * AttributeWeights)
```

AST · строки 387–396

```
391 Инициализирует — : FQuadricAttr( p0, p1, p2, a0, a1, a2, AttributeWeights, NumAttributes )
396 Пустое тело функции.
```

<a id="sym-958018"></a>

## TQuadricAttr::Rebase

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 399 · function

```
void TQuadricAttr::Rebase(const FVector3f & Point,const float * Attribute,const float * AttributeWeights)
```

Передаёт управление Rebase с аргументами  Point, Attribute, AttributeWeights, NumAttributes . Сам вызов записан как отдельная инструкция.

AST · строки 399–404

```
403 Вызывает Rebase( Point, Attribute, AttributeWeights, NumAttributes )
```

<a id="sym-958019"></a>

## TQuadricAttr::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 407 · function

```
void TQuadricAttr::Zero()
```

Передаёт управление Zero с аргументами  NumAttributes . Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает Zero( NumAttributes )
```

<a id="sym-958020"></a>

## TQuadricAttr::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 413 · function

```
TQuadricAttr<NumAttributes> & TQuadricAttr::operator +=(const TQuadricAttr<NumAttributes> & RESTRICT q)
```

Границы Ctags · строки 413–442

```
415 Обновляет nxx операцией += с q.nxx
416 Обновляет nyy операцией += с q.nyy
417 Обновляет nzz операцией += с q.nzz
419 Обновляет nxy операцией += с q.nxy
420 Обновляет nxz операцией += с q.nxz
421 Обновляет nyz операцией += с q.nyz
423 Обновляет dn операцией += с q.dn
424 Обновляет d2 операцией += с q.d2
426 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
428   Обновляет g[i][0] операцией += с q.g[i][0]
429   Обновляет g[i][1] операцией += с q.g[i][1]
430   Обновляет g[i][2] операцией += с q.g[i][2]
431   Обновляет d[i] операцией += с q.d[i]
434 Обновляет a операцией += с q.a
436 Ветка препроцессора — #if VOLUME_CONSTRAINT
437   Обновляет nv операцией += с q.nv
438   Обновляет dv операцией += с q.dv
441 Возвращает *this
```

<a id="sym-958021"></a>

## TQuadricAttr::CalcAttributesAndEvaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 445 · function

```
float TQuadricAttr::CalcAttributesAndEvaluate(const FVector3f & Point,float * RESTRICT Attributes,const float * RESTRICT AttributeWeights) const
```

Возвращает результат FQuadricAttr::CalcAttributesAndEvaluate с аргументами  Point, Attributes, AttributeWeights, NumAttributes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает FQuadricAttr::CalcAttributesAndEvaluate( Point, Attributes, AttributeWeights, NumAttributes )
```

<a id="sym-958022"></a>

## FQuadricAttrOptimizer::FQuadricAttrOptimizer

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 454 · prototype

```
FQuadricAttrOptimizer::FQuadricAttrOptimizer()
```

[Разбор связанной реализации](symbols-0959.md#sym-958028)

<a id="sym-958023"></a>

## FQuadricAttrOptimizer::AddQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 456 · prototype

```
void FQuadricAttrOptimizer::AddQuadric(const FQuadric & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-958024"></a>

## FQuadricAttrOptimizer::AddQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 457 · prototype

```
void FQuadricAttrOptimizer::AddQuadric(const FQuadricAttr & q,uint32 NumAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-958025"></a>

## FQuadricAttrOptimizer::Optimize

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 460 · prototype

```
bool FQuadricAttrOptimizer::Optimize(FVector3f & Position) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957965)

Комментарий исходника

```
Find optimal point for minimal error
```

<a id="sym-958026"></a>

## FQuadricAttrOptimizer::OptimizeVolume

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 461 · prototype

```
bool FQuadricAttrOptimizer::OptimizeVolume(FVector3f & Position) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957966)

<a id="sym-958027"></a>

## FQuadricAttrOptimizer::OptimizeLinear

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 462 · prototype

```
bool FQuadricAttrOptimizer::OptimizeLinear(const FVector3f & Position0,const FVector3f & Position1,FVector3f & Position) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957967)

<a id="sym-958028"></a>

## FQuadricAttrOptimizer::FQuadricAttrOptimizer

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 492 · function

```
FQuadricAttrOptimizer::FQuadricAttrOptimizer()
```

AST · строки 492–519

```
494 Записывает в nxx значение 0.0
495 Записывает в nyy значение 0.0
496 Записывает в nzz значение 0.0
498 Записывает в nxy значение 0.0
499 Записывает в nxz значение 0.0
500 Записывает в nyz значение 0.0
502 Записывает в dn значение 0.0
504 Записывает в a значение 0.0
506 Ветка препроцессора — #if VOLUME_CONSTRAINT
507   Записывает в nv значение 0.0
508   Записывает в dv значение 0.0
511 Записывает в BBtxx значение 0.0
512 Записывает в BBtyy значение 0.0
513 Записывает в BBtzz значение 0.0
514 Записывает в BBtxy значение 0.0
515 Записывает в BBtxz значение 0.0
516 Записывает в BBtyz значение 0.0
518 Записывает в Bd значение 0.0
```

<a id="sym-958029"></a>

## FQuadricAttrOptimizer::AddQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 521 · function

```
void FQuadricAttrOptimizer::AddQuadric(const FQuadric & RESTRICT q)
```

AST · строки 521–534

```
523 Обновляет nxx операцией += с q.nxx
524 Обновляет nyy операцией += с q.nyy
525 Обновляет nzz операцией += с q.nzz
527 Обновляет nxy операцией += с q.nxy
528 Обновляет nxz операцией += с q.nxz
529 Обновляет nyz операцией += с q.nyz
531 Обновляет dn операцией += с q.dn
```

<a id="sym-958030"></a>

## FQuadricAttrOptimizer::AddQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 536 · function

```
void FQuadricAttrOptimizer::AddQuadric(const FQuadricAttr & RESTRICT q,uint32 NumAttributes)
```

AST с фрагментами · строки 536–575

```
538 Если ( q.a < (QScalar)SMALL_NUMBER )
539   Завершает вызов без значения
541 Обновляет nxx операцией += с q.nxx
542 Обновляет nyy операцией += с q.nyy
543 Обновляет nzz операцией += с q.nzz
545 Обновляет nxy операцией += с q.nxy
546 Обновляет nxz операцией += с q.nxz
547 Обновляет nyz операцией += с q.nyz
549 Обновляет dn операцией += с q.dn
551 Обновляет a операцией += с q.a
553 Ветка препроцессора — #if VOLUME_CONSTRAINT
554   Обновляет nv операцией += с q.nv
555   Обновляет dv операцией += с q.dv
558 Операция — QVec3* RESTRICT g = (QVec3*)( &q + 1 )
559 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
561 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
564   Обновляет BBtxx операцией += с g[i].x * g[i].x
565   Обновляет BBtyy операцией += с g[i].y * g[i].y
566   Обновляет BBtzz операцией += с g[i].z * g[i].z
568   Обновляет BBtxy операцией += с g[i].x * g[i].y
569   Обновляет BBtxz операцией += с g[i].x * g[i].z
570   Обновляет BBtyz операцией += с g[i].y * g[i].z
573   Обновляет Bd операцией += с g[i] * d[i]
```

<a id="sym-958031"></a>

## FQuadricSimplifierMeshReductionModule::~FQuadricSimplifierMeshReductionModule

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 22 · function

```
FQuadricSimplifierMeshReductionModule::~FQuadricSimplifierMeshReductionModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-958032"></a>

## FQuadricSimplifierMeshReductionModule::StartupModule

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 25 · prototype

```
void FQuadricSimplifierMeshReductionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958054)

Комментарий исходника

```
IModuleInterface interface.
```

<a id="sym-958033"></a>

## FQuadricSimplifierMeshReductionModule::ShutdownModule

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 26 · prototype

```
void FQuadricSimplifierMeshReductionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958055)

<a id="sym-958034"></a>

## FQuadricSimplifierMeshReductionModule::GetStaticMeshReductionInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 29 · prototype

```
class:IMeshReduction * FQuadricSimplifierMeshReductionModule::GetStaticMeshReductionInterface()
```

[Разбор связанной реализации](symbols-0959.md#sym-958056)

Комментарий исходника

```
IMeshReductionModule interface.
```

<a id="sym-958035"></a>

## FQuadricSimplifierMeshReductionModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 30 · prototype

```
class:IMeshReduction * FQuadricSimplifierMeshReductionModule::GetSkeletalMeshReductionInterface()
```

[Разбор связанной реализации](symbols-0959.md#sym-958057)

<a id="sym-958036"></a>

## FQuadricSimplifierMeshReductionModule::GetMeshMergingInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 31 · prototype

```
class:IMeshMerging * FQuadricSimplifierMeshReductionModule::GetMeshMergingInterface()
```

[Разбор связанной реализации](symbols-0959.md#sym-958058)

<a id="sym-958037"></a>

## FQuadricSimplifierMeshReductionModule::GetDistributedMeshMergingInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 32 · prototype

```
class:IMeshMerging * FQuadricSimplifierMeshReductionModule::GetDistributedMeshMergingInterface()
```

[Разбор связанной реализации](symbols-0959.md#sym-958059)

<a id="sym-958038"></a>

## FQuadricSimplifierMeshReductionModule::GetName

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 33 · prototype

```
FString FQuadricSimplifierMeshReductionModule::GetName()
```

[Разбор связанной реализации](symbols-0959.md#sym-958060)

<a id="sym-958039"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogQuadricSimplifier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-958040"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FQuadricSimplifierMeshReductionModule,QuadricMeshReduction)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-958041"></a>

## CorrectAttributes

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 40 · function

```
void CorrectAttributes(float * Attributes)
```

AST · строки 40–54

```
42 Объявляет — FVector3f& TangentX = *reinterpret_cast< FVector3f* >( Attributes );
43 Объявляет — FVector3f& TangentY = *reinterpret_cast< FVector3f* >( Attributes + 3 );
44 Объявляет — FVector3f& TangentZ = *reinterpret_cast< FVector3f* >( Attributes + 3 + 3 );
45 Объявляет — FLinearColor& Color = *reinterpret_cast< FLinearColor* >( Attributes + 3 + 3 + 3 );
47 Вызывает TangentZ.Normalize()
48 Обновляет TangentX операцией -= с ( TangentX | TangentZ ) * TangentZ
49 Вызывает TangentX.Normalize()
50 Обновляет TangentY операцией -= с ( TangentY | TangentZ ) * TangentZ
51 Обновляет TangentY операцией -= с ( TangentY | TangentX ) * TangentX
52 Вызывает TangentY.Normalize()
53 Записывает в Color значение Color.GetClamped()
```

<a id="sym-958042"></a>

## VertsEqual

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 56 · function

```
bool VertsEqual(const FLerpVert & A,const FLerpVert & B)
```

AST · строки 56–77

```
58 Если ( !PointsEqual( A.Position, B.Position ) || !NormalsEqual( A.TangentX, B.TangentX ) || !NormalsEqual( A.TangentY, B.TangentY ) || !NormalsEqual( A.TangentZ, B.TangentZ ) || !A.Color.Equals( B.Color ) )
64   Возвращает false
68 Цикл — for( int32 UVIndex = 0; UVIndex < MAX_STATIC_TEXCOORDS; UVIndex++ )
70   Если ( !UVsEqual( A.UVs[ UVIndex ], B.UVs[ UVIndex ] ) )
72     Возвращает false
76 Возвращает true
```

<a id="sym-958043"></a>

## FQuadricSimplifierMeshReduction::GetVersionString

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 82 · function

```
const FString & FQuadricSimplifierMeshReduction::GetVersionString() const
```

Границы Ctags · строки 82–92

```
90 Объявляет — static FString Version = TEXT("QuadricMeshReduction_V2.1");
91 Возвращает Version
```

<a id="sym-958044"></a>

## FQuadricSimplifierMeshReduction::ReduceMeshDescription

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 94 · function

```
void FQuadricSimplifierMeshReduction::ReduceMeshDescription(FMeshDescription & OutReducedMesh,float & OutMaxDeviation,const FMeshDescription & InMesh,const FOverlappingCorners & InOverlappingCorners,const struct FMeshReductionSettings & ReductionSettings)
```

AST · строки 94–490

```
102 Вызывает check(&InMesh != &OutReducedMesh)
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FQuadricSimplifierMeshReduction::ReduceMeshDescription)
104 Объявляет — const uint32 NumTexCoords = MAX_STATIC_TEXCOORDS;
105 Объявляет — int32 InMeshNumTexCoords = 1;
107 Объявляет — TMap<FVertexID, FVertexID> VertexIDRemap;
109 Объявляет — bool bWeldVertices = ReductionSettings.WeldingThreshold > 0.0f;
110 Если (bWeldVertices)
112   Вызывает FStaticMeshOperations::BuildWeldedVertexIDRemap(InMesh, ReductionSettings.WeldingThreshold, VertexIDRemap)
115 Объявляет — TArray< FLerpVert > Verts;
116 Объявляет — TArray< uint32 > Indexes;
117 Объявляет — TArray< int32 > MaterialIndexes;
119 Объявляет — TMap< int32, int32 > VertsMap;
121 Объявляет — int32 NumFaces = InMesh.Triangles().Num();
122 Объявляет — int32 NumWedges = NumFaces * 3;
123 Объявляет — const FStaticMeshConstAttributes InMeshAttribute(InMesh);
124 Объявляет — TVertexAttributesConstRef<FVector3f> InVertexPositions = InMeshAttribute.GetVertexPositions();
125 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> InVertexNormals = InMeshAttribute.GetVertexInstanceNormals();
126 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> InVertexTangents = InMeshAttribute.GetVertexInstanceTangents();
127 Объявляет — TVertexInstanceAttributesConstRef<float> InVertexBinormalSigns = InMeshAttribute.GetVertexInstanceBinormalSigns();
128 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> InVertexColors = InMeshAttribute.GetVertexInstanceColors();
129 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InVertexUVs = InMeshAttribute.GetVertexInstanceUVs();
130 Объявляет — TPolygonGroupAttributesConstRef<FName> InPolygonGroupMaterialNames = InMeshAttribute.GetPolygonGroupMaterialSlotNames();
132 Объявляет — TPolygonGroupAttributesRef<FName> OutPolygonGroupMaterialNames = OutReducedMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
134 Объявляет — float SurfaceArea = 0.0f;
136 Объявляет — int32 WedgeIndex = 0;
137 Перебор — for (const FTriangleID TriangleID : InMesh.Triangles().GetElementIDs())
139   Объявляет — const FPolygonGroupID PolygonGroupID = InMesh.GetTrianglePolygonGroup(TriangleID);
140   Объявляет — TArrayView<const FVertexID> VertexIDs = InMesh.GetTriangleVertices(TriangleID);
142   Объявляет — FVector3f CornerPositions[3];
143   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert)
145     Объявляет — const FVertexID TmpVertexID = VertexIDs[TriVert];
146     Объявляет — const FVertexID VertexID = bWeldVertices ? VertexIDRemap[TmpVertexID] : TmpVertexID;
147     Записывает в CornerPositions[TriVert] значение InVertexPositions[VertexID]
151   Если ( PointsEqual(CornerPositions[0], CornerPositions[1]) || PointsEqual(CornerPositions[0], CornerPositions[2]) || PointsEqual(CornerPositions[1], CornerPositions[2]) )
155     Обновляет WedgeIndex операцией += с 3
156     Переходит к следующей итерации — continue;
159   Объявляет — int32 VertexIndices[3];
160   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert, ++WedgeIndex)
162     Объявляет — const FVertexInstanceID VertexInstanceID = InMesh.GetTriangleVertexInstance(TriangleID, TriVert);
163     Объявляет — const int32 VertexInstanceValue = VertexInstanceID.GetValue();
164     Объявляет — const FVector3f& VertexPosition = CornerPositions[TriVert];
166     Объявляет — FLerpVert NewVert;
168     Записывает в NewVert.Position значение CornerPositions[TriVert]
169     Записывает в NewVert.TangentX значение InVertexTangents[ VertexInstanceID ]
170     Записывает в NewVert.TangentZ значение InVertexNormals[ VertexInstanceID ]
171     Записывает в NewVert.TangentY значение FVector3f(0.0f)
172     Если (!NewVert.TangentZ.IsNearlyZero(SMALL_NUMBER) && !NewVert.TangentX.IsNearlyZero(SMALL_NUMBER))
174       Записывает в NewVert.TangentY значение FVector3f::CrossProduct(NewVert.TangentZ, NewVert.TangentX).GetSafeNormal() * InVertexBinormalSigns[ VertexInstanceID ]
178     Записывает в NewVert.TangentX значение NewVert.TangentX.ContainsNaN() ? FVector3f::ZeroVector : NewVert.TangentX
179     Записывает в NewVert.TangentY значение NewVert.TangentY.ContainsNaN() ? FVector3f::ZeroVector : NewVert.TangentY
180     Записывает в NewVert.TangentZ значение NewVert.TangentZ.ContainsNaN() ? FVector3f::ZeroVector : NewVert.TangentZ
181     Записывает в NewVert.Color значение FLinearColor(InVertexColors[ VertexInstanceID ])
183     Цикл — for (int32 UVIndex = 0; UVIndex < NumTexCoords; UVIndex++)
185       Если (UVIndex < InVertexUVs.GetNumChannels())
187         Записывает в NewVert.UVs[UVIndex] значение InVertexUVs.Get(VertexInstanceID, UVIndex)
188         Записывает в InMeshNumTexCoords значение FMath::Max(UVIndex + 1, InMeshNumTexCoords)
190       Иначе
192         Записывает в NewVert.UVs[UVIndex] значение FVector2f::ZeroVector
197     Вызывает CorrectAttributes( (float*)&NewVert.TangentX )
202     Объявляет — const TArray<int32>& DupVerts = InOverlappingCorners.FindIfOverlapping(WedgeIndex);
204     Объявляет — int32 Index = INDEX_NONE;
205     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
207       Если (DupVerts[k] >= WedgeIndex)
210         Выходит из ближайшего цикла или switch — break;
213       Объявляет — int32* Location = VertsMap.Find(DupVerts[k]);
214       Если (Location)
216         Объявляет — FLerpVert& FoundVert = Verts[*Location];
217         Если ( VertsEqual( NewVert, FoundVert ) )
219           Записывает в Index значение *Location
220           Выходит из ближайшего цикла или switch — break;
224     Если (Index == INDEX_NONE)
226       Записывает в Index значение Verts.Add(NewVert)
227       Вызывает VertsMap.Add(WedgeIndex, Index)
229     Записывает в VertexIndices[TriVert] значение Index
233   Если (VertexIndices[0] == VertexIndices[1] || VertexIndices[1] == VertexIndices[2] || VertexIndices[0] == VertexIndices[2])
237     Переходит к следующей итерации — continue;
241   Объявляет — FVector3f Edge01 = CornerPositions[1] - CornerPositions[0];
242   Объявляет — FVector3f Edge12 = CornerPositions[2] - CornerPositions[1];
243   Объявляет — FVector3f Edge20 = CornerPositions[0] - CornerPositions[2];
245   Объявляет — float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size();
246   Обновляет SurfaceArea операцией += с TriArea
249   Вызывает Indexes.Add(VertexIndices[0])
250   Вызывает Indexes.Add(VertexIndices[1])
251   Вызывает Indexes.Add(VertexIndices[2])
253   Вызывает MaterialIndexes.Add( PolygonGroupID.GetValue() )
256 Объявляет — uint32 NumVerts = Verts.Num();
257 Объявляет — uint32 NumIndexes = Indexes.Num();
258 Объявляет — uint32 NumTris = NumIndexes / 3;
261 Объявляет — uint32 TargetNumTris = NumTris;
261 Операция — ;
262 Объявляет — uint32 TargetNumVerts = NumVerts;
263 Если (ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Triangles || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Any)
266   Записывает в TargetNumTris значение FMath::CeilToInt(NumTris * ReductionSettings.PercentTriangles)
267   Записывает в TargetNumTris значение FMath::Min(ReductionSettings.MaxNumOfTriangles, TargetNumTris)
270 Если (ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Vertices || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Any)
273   Записывает в TargetNumVerts значение FMath::CeilToInt(NumVerts * ReductionSettings.PercentVertices)
274   Записывает в TargetNumVerts значение FMath::Min(ReductionSettings.MaxNumOfVerts, TargetNumVerts)
278 Записывает в TargetNumTris значение FMath::Max(TargetNumTris, 64u)
280 Записывает в TargetNumVerts значение FMath::Max(TargetNumVerts, 4u)
282 Если ( TargetNumVerts < NumVerts || TargetNumTris < NumTris )
284   Объявляет — const uint32 NumAttributes = ( sizeof( FLerpVert ) - sizeof( FVector3f ) ) / sizeof(float);
285   Объявляет — float AttributeWeights[ NumAttributes ] = { 0.1f, 0.1f, 0.1f, // Tangent[0] 0.1f, 0.1f, 0.1f, // Tangent[1] 16.0f, 16.0f, 16.0f // Normal };
291   Объявляет — float* ColorWeights = AttributeWeights + 9;
292   Объявляет — float* UVWeights = ColorWeights + 4;
294   Объявляет — bool bHasColors = true;
297   Если ( bHasColors )
299     Записывает в ColorWeights[0] значение 0.1f
300     Записывает в ColorWeights[1] значение 0.1f
301     Записывает в ColorWeights[2] значение 0.1f
302     Записывает в ColorWeights[3] значение 0.1f
305   Объявляет — float UVWeight = 0.5f;
306   Цикл — for( int32 UVIndex = 0; UVIndex < InVertexUVs.GetNumChannels(); UVIndex++ )
310     Объявляет — float MinUV = +FLT_MAX;
311     Объявляет — float MaxUV = -FLT_MAX;
313     Цикл — for( int32 VertexIndex = 0; VertexIndex < Verts.Num(); VertexIndex++ )
315       Записывает в MinUV значение FMath::Min( MinUV, Verts[ VertexIndex ].UVs[ UVIndex ].X )
316       Записывает в MinUV значение FMath::Min( MinUV, Verts[ VertexIndex ].UVs[ UVIndex ].Y )
317       Записывает в MaxUV значение FMath::Max( MaxUV, Verts[ VertexIndex ].UVs[ UVIndex ].X )
318       Записывает в MaxUV значение FMath::Max( MaxUV, Verts[ VertexIndex ].UVs[ UVIndex ].Y )
321     Записывает в UVWeights[ 2 * UVIndex + 0 ] значение UVWeight / FMath::Max( 1.0f, MaxUV - MinUV )
322     Записывает в UVWeights[ 2 * UVIndex + 1 ] значение UVWeight / FMath::Max( 1.0f, MaxUV - MinUV )
325   Объявляет — FMeshSimplifier Simplifier( (float*)Verts.GetData(), Verts.Num(), Indexes.GetData(), Indexes.Num(), MaterialIndexes.GetData(), NumAttributes );
327   Вызывает Simplifier.SetAttributeWeights( AttributeWeights )
328   Вызывает Simplifier.SetCorrectAttributes( CorrectAttributes )
329   Вызывает Simplifier.SetEdgeWeight( 512.0f )
330   Вызывает Simplifier.SetLimitErrorToSurfaceArea( false )
332   Записывает в Simplifier.DegreePenalty значение 100.0f
333   Записывает в Simplifier.InversionPenalty значение 1000000.0f
335   Объявляет — float MaxErrorSqr = Simplifier.Simplify( TargetNumVerts, TargetNumTris, 0.0f, 4, 2, MAX_flt );
337   Если ( Simplifier.GetRemainingNumVerts() == 0 || Simplifier.GetRemainingNumTris() == 0 )
340     Записывает в OutReducedMesh значение InMesh
341     Записывает в OutMaxDeviation значение 0.0f
342     Завершает вызов без значения
345   Вызывает Simplifier.Compact()
347   Вызывает Verts.SetNum( Simplifier.GetRemainingNumVerts() )
348   Вызывает Indexes.SetNum( Simplifier.GetRemainingNumTris() * 3 )
349   Вызывает MaterialIndexes.SetNum( Simplifier.GetRemainingNumTris() )
351   Записывает в NumVerts значение Simplifier.GetRemainingNumVerts()
352   Записывает в NumTris значение Simplifier.GetRemainingNumTris()
353   Записывает в NumIndexes значение NumTris * 3
355   Записывает в OutMaxDeviation значение FMath::Sqrt( MaxErrorSqr ) / 8.0f
357 Иначе
360   Записывает в OutMaxDeviation значение 0.0f
365 Вызывает OutReducedMesh.Empty()
368 Перебор — for (const FPolygonGroupID PolygonGroupID : InMesh.PolygonGroups().GetElementIDs())
370   Вызывает OutReducedMesh.CreatePolygonGroupWithID(PolygonGroupID)
371   Записывает в OutPolygonGroupMaterialNames[PolygonGroupID] значение InPolygonGroupMaterialNames[PolygonGroupID]
374 Объявляет — TVertexAttributesRef<FVector3f> OutVertexPositions = OutReducedMesh.GetVertexPositions();
377 Цикл — for (int32 VertexIndex = 0; VertexIndex < (int32)NumVerts; ++VertexIndex)
379   Объявляет — FVertexID AddedVertexId = OutReducedMesh.CreateVertex();
380   Записывает в OutVertexPositions[AddedVertexId] значение Verts[VertexIndex].Position
381   Вызывает check(AddedVertexId.GetValue() == VertexIndex)
384 Объявляет — TMap<int32, FPolygonGroupID> PolygonGroupMapping;
386 Объявляет — FStaticMeshAttributes Attributes(OutReducedMesh);
387 Объявляет — TVertexInstanceAttributesRef<FVector3f> OutVertexNormals = Attributes.GetVertexInstanceNormals();
388 Объявляет — TVertexInstanceAttributesRef<FVector3f> OutVertexTangents = Attributes.GetVertexInstanceTangents();
389 Объявляет — TVertexInstanceAttributesRef<float> OutVertexBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
390 Объявляет — TVertexInstanceAttributesRef<FVector4f> OutVertexColors = Attributes.GetVertexInstanceColors();
391 Объявляет — TVertexInstanceAttributesRef<FVector2f> OutVertexUVs = Attributes.GetVertexInstanceUVs();
394 Вызывает OutVertexUVs.SetNumChannels(InMeshNumTexCoords)
397 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < (int32)NumTris; TriangleIndex++)
399   Объявляет — FVertexInstanceID CornerInstanceIDs[3];
401   Объявляет — FVertexID CornerVerticesIDs[3];
402   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
404     Объявляет — int32 VertexInstanceIndex = TriangleIndex * 3 + CornerIndex;
405     Объявляет — const FVertexInstanceID VertexInstanceID(VertexInstanceIndex);
406     Записывает в CornerInstanceIDs[CornerIndex] значение VertexInstanceID
407     Объявляет — int32 ControlPointIndex = Indexes[VertexInstanceIndex];
408     Объявляет — const FVertexID VertexID(ControlPointIndex);
410     Записывает в CornerVerticesIDs[CornerIndex] значение VertexID
411     Объявляет — FVertexInstanceID AddedVertexInstanceId = OutReducedMesh.CreateVertexInstance(VertexID);
413     Вызывает check(AddedVertexInstanceId == VertexInstanceID)
414     Вызывает check(AddedVertexInstanceId.GetValue() == VertexInstanceIndex)
417     Записывает в OutVertexTangents[AddedVertexInstanceId] значение Verts[Indexes[VertexInstanceIndex]].TangentX
418     Записывает в OutVertexBinormalSigns[AddedVertexInstanceId] значение GetBasisDeterminantSign( (FVector)Verts[Indexes[VertexInstanceIndex]].TangentX, (FVector)Verts[Indexes[VertexInstanceIndex]].TangentY, (FVector)Verts[Indexes[VertexInstanceIndex]].TangentZ)
422     Записывает в OutVertexNormals[AddedVertexInstanceId] значение Verts[Indexes[VertexInstanceIndex]].TangentZ
425     Записывает в OutVertexColors[AddedVertexInstanceId] значение Verts[Indexes[VertexInstanceIndex]].Color
428     Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < InMeshNumTexCoords; TexCoordIndex++)
430       Вызывает OutVertexUVs.Set(AddedVertexInstanceId, TexCoordIndex, Verts[Indexes[VertexInstanceIndex]].UVs[TexCoordIndex])
435   Объявляет — int32 MaterialIndex = MaterialIndexes[TriangleIndex];
436   Объявляет — FPolygonGroupID MaterialPolygonGroupID = INDEX_NONE;
437   Если (!PolygonGroupMapping.Contains(MaterialIndex))
439     Объявляет — FPolygonGroupID PolygonGroupID(MaterialIndex);
440     Вызывает check(InMesh.PolygonGroups().IsValid(PolygonGroupID))
441     Записывает в MaterialPolygonGroupID значение OutReducedMesh.PolygonGroups().Num() > MaterialIndex ? PolygonGroupID : OutReducedMesh.CreatePolygonGroup()
444     Вызывает InMesh.PolygonGroupAttributes().ForEach( [&OutReducedMesh, PolygonGroupID, MaterialPolygonGroupID](const FName Name, const auto ArrayRef) { for (int32 Index = 0; Index < ArrayRef.GetNumChannels(); ++Index) { // Only copy shared attribute values, since input mesh description can differ from output mesh description const auto& Value = ArrayRef.Get(PolygonGroupID, Index); if (OutReducedMesh.PolygonGroupAttributes().HasAttribute(Name)) { OutReducedMesh.PolygonGroupAttributes().SetAttribute(MaterialPolygonGroupID, Name, Index, Value); } } } )
458     Вызывает PolygonGroupMapping.Add(MaterialIndex, MaterialPolygonGroupID)
460   Иначе
462     Записывает в MaterialPolygonGroupID значение PolygonGroupMapping[MaterialIndex]
466   Объявляет — TArray<FEdgeID> NewEdgeIDs;
467   Объявляет — const FTriangleID NewTriangleID = OutReducedMesh.CreateTriangle(MaterialPolygonGroupID, CornerInstanceIDs, &NewEdgeIDs);
468   Перебор — for (const FEdgeID& NewEdgeID : NewEdgeIDs)
473 Вызывает Verts.Empty()
474 Вызывает Indexes.Empty()
477 Объявляет — TArray<FPolygonGroupID> ToDeletePolygonGroupIDs;
478 Перебор — for (const FPolygonGroupID PolygonGroupID : OutReducedMesh.PolygonGroups().GetElementIDs())
480   Если (OutReducedMesh.GetPolygonGroupPolygonIDs(PolygonGroupID).Num() == 0)
482     Вызывает ToDeletePolygonGroupIDs.Add(PolygonGroupID)
485 Перебор — for (const FPolygonGroupID& PolygonGroupID : ToDeletePolygonGroupIDs)
487   Вызывает OutReducedMesh.DeletePolygonGroup(PolygonGroupID)
```

<a id="sym-958045"></a>

## FQuadricSimplifierMeshReduction::ReduceMeshDescription::__anon5966c4a80102

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 446 · function

```
FQuadricSimplifierMeshReduction::ReduceMeshDescription::__anon5966c4a80102(const FName Name, const auto ArrayRef)
```

Лямбда AST · строки 446–456

```
445 Захват лямбды — [&OutReducedMesh, PolygonGroupID, MaterialPolygonGroupID]
447 Цикл — for (int32 Index = 0; Index < ArrayRef.GetNumChannels(); ++Index)
450   Объявляет — const auto& Value = ArrayRef.Get(PolygonGroupID, Index);
451   Если (OutReducedMesh.PolygonGroupAttributes().HasAttribute(Name))
453     Вызывает OutReducedMesh.PolygonGroupAttributes().SetAttribute(MaterialPolygonGroupID, Name, Index, Value)
```

<a id="sym-958046"></a>

## FQuadricSimplifierMeshReduction::ReduceSkeletalMesh

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 492 · function

```
bool FQuadricSimplifierMeshReduction::ReduceSkeletalMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex,const class ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 492–499

```
498 Возвращает false
```

<a id="sym-958047"></a>

## FQuadricSimplifierMeshReduction::IsSupported

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 501 · function

```
bool FQuadricSimplifierMeshReduction::IsSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 501–504

```
503 Возвращает true
```

<a id="sym-958048"></a>

## FQuadricSimplifierMeshReduction::IsReductionActive

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 509 · function

```
bool FQuadricSimplifierMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings) const
```

Возвращает результат IsReductionActive с аргументами ReductionSettings, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает IsReductionActive(ReductionSettings, 0, 0)
```

<a id="sym-958049"></a>

## FQuadricSimplifierMeshReduction::IsReductionActive

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 514 · function

```
bool FQuadricSimplifierMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

AST · строки 514–537

```
516 Объявляет — float Threshold_One = (1.0f - UE_KINDA_SMALL_NUMBER);
517 Выбор ветви — switch (ReductionSettings.TerminationCriterion)
519   Ветка EStaticMeshReductionTerimationCriterion::Triangles
521     Возвращает ReductionSettings.PercentTriangles < Threshold_One || ReductionSettings.MaxNumOfTriangles < NumTriangles
523   Ветка EStaticMeshReductionTerimationCriterion::Vertices
525     Возвращает ReductionSettings.PercentVertices < Threshold_One || ReductionSettings.MaxNumOfVerts < NumVertices
527   Ветка EStaticMeshReductionTerimationCriterion::Any
529     Возвращает ReductionSettings.PercentTriangles < Threshold_One || ReductionSettings.PercentVertices < Threshold_One || ReductionSettings.MaxNumOfTriangles < NumTriangles || ReductionSettings.MaxNumOfVerts < NumVertices
536 Возвращает false
```

<a id="sym-958050"></a>

## FQuadricSimplifierMeshReduction::IsReductionActive

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 539 · function

```
bool FQuadricSimplifierMeshReduction::IsReductionActive(const FSkeletalMeshOptimizationSettings & ReductionSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-958051"></a>

## FQuadricSimplifierMeshReduction::IsReductionActive

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 544 · function

```
bool FQuadricSimplifierMeshReduction::IsReductionActive(const struct FSkeletalMeshOptimizationSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–547

```
546 Возвращает false
```

<a id="sym-958052"></a>

## FQuadricSimplifierMeshReduction::~FQuadricSimplifierMeshReduction

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 549 · function

```
FQuadricSimplifierMeshReduction::~FQuadricSimplifierMeshReduction()
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-958053"></a>

## FQuadricSimplifierMeshReduction::Create

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 551 · function

```
FQuadricSimplifierMeshReduction * FQuadricSimplifierMeshReduction::Create()
```

AST · строки 551–554

```
553 Возвращает new FQuadricSimplifierMeshReduction
```

<a id="sym-958054"></a>

## FQuadricSimplifierMeshReductionModule::StartupModule

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 559 · function

```
void FQuadricSimplifierMeshReductionModule::StartupModule()
```

AST · строки 559–563

```
561 Вызывает GQuadricSimplifierMeshReduction.Reset(FQuadricSimplifierMeshReduction::Create())
562 Вызывает IModularFeatures::Get().RegisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
```

<a id="sym-958055"></a>

## FQuadricSimplifierMeshReductionModule::ShutdownModule

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 565 · function

```
void FQuadricSimplifierMeshReductionModule::ShutdownModule()
```

AST · строки 565–569

```
567 Записывает в GQuadricSimplifierMeshReduction значение nullptr
568 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
```

<a id="sym-958056"></a>

## FQuadricSimplifierMeshReductionModule::GetStaticMeshReductionInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 571 · function

```
IMeshReduction * FQuadricSimplifierMeshReductionModule::GetStaticMeshReductionInterface()
```

Возвращает результат GQuadricSimplifierMeshReduction.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает GQuadricSimplifierMeshReduction.Get()
```

<a id="sym-958057"></a>

## FQuadricSimplifierMeshReductionModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 576 · function

```
IMeshReduction * FQuadricSimplifierMeshReductionModule::GetSkeletalMeshReductionInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 576–579

```
578 Возвращает nullptr
```

<a id="sym-958058"></a>

## FQuadricSimplifierMeshReductionModule::GetMeshMergingInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 581 · function

```
IMeshMerging * FQuadricSimplifierMeshReductionModule::GetMeshMergingInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 581–584

```
583 Возвращает nullptr
```

<a id="sym-958059"></a>

## FQuadricSimplifierMeshReductionModule::GetDistributedMeshMergingInterface

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 586 · function

```
class:IMeshMerging * FQuadricSimplifierMeshReductionModule::GetDistributedMeshMergingInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 586–589

```
588 Возвращает nullptr
```

<a id="sym-958060"></a>

## FQuadricSimplifierMeshReductionModule::GetName

Source/Developer/MeshSimplifier/Private/QuadricMeshReduction.cpp, строка 591 · function

```
FString FQuadricSimplifierMeshReductionModule::GetName()
```

Возвращает результат FString с аргументами "QuadricMeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает FString("QuadricMeshReduction")
```

<a id="sym-958061"></a>

## TUnrolledLinkList::TNode::TNode

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 25 · function

```
TUnrolledLinkList::TNode::TNode()
```

AST · строки 25–28

```
26 Инициализирует — : next(NULL) , prev(NULL)
28 Пустое тело функции.
```

<a id="sym-958062"></a>

## TUnrolledLinkList::TNode::~TNode

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 30 · function

```
TUnrolledLinkList::TNode::~TNode()
```

AST · строки 30–30

```
30 Операция — delete next
```

<a id="sym-958063"></a>

## TUnrolledLinkList::TIterator::TIterator

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 43 · function

```
TUnrolledLinkList::TIterator::TIterator()
```

AST · строки 43–46

```
44 Инициализирует — : node(NULL) , index(0)
46 Пустое тело функции.
```

<a id="sym-958064"></a>

## TUnrolledLinkList::TIterator::operator *

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 48 · function

```
T & TUnrolledLinkList::TIterator::operator *()
```

Границы Ctags · строки 48–48

```
48 Возвращает node->block[ index & (blockSize - 1) ]
```

<a id="sym-958065"></a>

## TUnrolledLinkList::TIterator::operator ->

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 49 · function

```
T * TUnrolledLinkList::TIterator::operator ->()
```

AST · строки 49–49

```
49 Возвращает &node->block[ index & (blockSize - 1) ]
```

<a id="sym-958066"></a>

## TUnrolledLinkList::TIterator::operator ==

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 51 · function

```
bool TUnrolledLinkList::TIterator::operator ==(const TIterator & i) const
```

Результат определяет оператор == для левого операнда index и правого операнда i.index.

AST · строки 51–51

```
51 Возвращает index == i.index
```

<a id="sym-958067"></a>

## TUnrolledLinkList::TIterator::operator !=

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 52 · function

```
bool TUnrolledLinkList::TIterator::operator !=(const TIterator & i) const
```

Результат определяет оператор != для левого операнда index и правого операнда i.index.

AST · строки 52–52

```
52 Возвращает index != i.index
```

<a id="sym-958068"></a>

## TUnrolledLinkList::TIterator::operator ++

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 54 · function

```
TIterator & TUnrolledLinkList::TIterator::operator ++()
```

Границы Ctags · строки 54–60

```
56 Вызывает checkSlow( node )
57 Операция — index++
58 Записывает в node значение ( index & (blockSize - 1) ) ? node : node->next
59 Возвращает *this
```

<a id="sym-958069"></a>

## TUnrolledLinkList::TIterator::TIterator

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 63 · function

```
TUnrolledLinkList::TIterator::TIterator(TNode * n,uint32 i)
```

AST · строки 63–66

```
64 Инициализирует — : node(n) , index(i)
66 Пустое тело функции.
```

<a id="sym-958070"></a>

## TUnrolledLinkList::TUnrolledLinkList

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 73 · prototype

```
TUnrolledLinkList::TUnrolledLinkList()
```

[Разбор связанной реализации](symbols-0959.md#sym-958078)

<a id="sym-958071"></a>

## TUnrolledLinkList::Num

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 75 · function

```
uint32 TUnrolledLinkList::Num() const
```

AST · строки 75–75

```
75 Возвращает num
```

<a id="sym-958072"></a>

## TUnrolledLinkList::Add

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 77 · prototype

```
void TUnrolledLinkList::Add(const T & Element)
```

[Разбор связанной реализации](symbols-0959.md#sym-958079)

<a id="sym-958073"></a>

## TUnrolledLinkList::Remove

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 78 · prototype

```
void TUnrolledLinkList::Remove(const T & Element)
```

[Разбор связанной реализации](symbols-0959.md#sym-958080)

<a id="sym-958074"></a>

## TUnrolledLinkList::Remove

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 79 · prototype

```
void TUnrolledLinkList::Remove(const TIterator & i)
```

[Разбор связанной реализации](symbols-0959.md#sym-958081)

<a id="sym-958075"></a>

## TUnrolledLinkList::Clear

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 81 · prototype

```
void TUnrolledLinkList::Clear()
```

[Разбор связанной реализации](symbols-0959.md#sym-958082)

<a id="sym-958076"></a>

## TUnrolledLinkList::Begin

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 83 · function

```
TIterator TUnrolledLinkList::Begin()
```

Возвращает результат TIterator с аргументами  &head, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает TIterator( &head, 0 )
```

<a id="sym-958077"></a>

## TUnrolledLinkList::End

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 84 · function

```
TIterator TUnrolledLinkList::End()
```

Возвращает результат TIterator с аргументами  freeNode, num . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает TIterator( freeNode, num )
```

<a id="sym-958078"></a>

## TUnrolledLinkList::TUnrolledLinkList

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 93 · function

```
TUnrolledLinkList::TUnrolledLinkList()
```

Границы Ctags · строки 93–98

```
97 Операция — static_assert((blockSize & (blockSize - 1)) == 0, "Block size must be power of 2.");
```

<a id="sym-958079"></a>

## TUnrolledLinkList::Add

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 101 · function

```
void TUnrolledLinkList::Add(const T & Element)
```

AST · строки 101–118

```
103 Если ( num != 0 && ( num & (blockSize - 1) ) == 0 )
105   Если ( !freeNode->next )
107     Записывает в freeNode->next значение new TNode
108     Записывает в freeNode->next->prev значение freeNode
111   Записывает в freeNode значение freeNode->next
114 Вызывает checkSlow( freeNode )
116 Записывает в freeNode->block[ num & (blockSize - 1) ] значение Element
117 Операция — num++
```

<a id="sym-958080"></a>

## TUnrolledLinkList::Remove

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 121 · function

```
void TUnrolledLinkList::Remove(const T & Element)
```

AST · строки 121–131

```
123 Цикл — for( TIterator i = Begin(); i != End(); ++i )
125   Если ( *i == Element )
127     Вызывает Remove( i )
128     Завершает вызов без значения
```

<a id="sym-958081"></a>

## TUnrolledLinkList::Remove

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 134 · function

```
void TUnrolledLinkList::Remove(const TIterator & i)
```

AST · строки 134–155

```
136 Вызывает checkSlow( num > 0 )
137 Вызывает checkSlow( i.index < num )
139 Операция — num--
141 Если ( i.index != num )
144   Записывает в i.node->block[ i.index & (blockSize - 1) ] значение freeNode->block[ num & (blockSize - 1) ]
147 Если ( ( num & (blockSize - 1) ) == 0 )
150   Операция — delete freeNode->next
151   Записывает в freeNode->next значение NULL
153   Записывает в freeNode значение freeNode->prev ? freeNode->prev : freeNode
```

<a id="sym-958082"></a>

## TUnrolledLinkList::Clear

Source/Developer/MeshSimplifier/Private/UnrolledLinkList.h, строка 158 · function

```
void TUnrolledLinkList::Clear()
```

AST · строки 158–165

```
160 Операция — delete head.next
161 Записывает в head.next значение NULL
162 Записывает в head.prev значение NULL
163 Записывает в freeNode значение &head
164 Записывает в num значение 0
```

<a id="sym-958083"></a>

## FGenerateCardMeshContext::FGenerateCardMeshContext

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 38 · function

```
FGenerateCardMeshContext::FGenerateCardMeshContext(const FString & InMeshName,const FEmbreeScene & InEmbreeScene,FCardRepresentationData & InOutData)
```

AST · строки 38–42

```
38 Инициализирует — : MeshName(InMeshName), EmbreeScene(InEmbreeScene), OutData(InOutData)
42 Пустое тело функции.
```

<a id="sym-958084"></a>

## FIntBox::FIntBox

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 47 · function

```
FIntBox::FIntBox()
```

AST · строки 47–50

```
48 Инициализирует — : Min(INT32_MAX) , Max(-INT32_MAX)
50 Пустое тело функции.
```

<a id="sym-958085"></a>

## FIntBox::FIntBox

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 52 · function

```
FIntBox::FIntBox(const FIntVector & InMin,const FIntVector & InMax)
```

AST · строки 52–55

```
53 Инициализирует — : Min(InMin) , Max(InMax)
55 Пустое тело функции.
```

<a id="sym-958086"></a>

## FIntBox::Init

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 57 · function

```
void FIntBox::Init()
```

AST · строки 57–61

```
59 Записывает в Min значение FIntVector(INT32_MAX)
60 Записывает в Max значение FIntVector(-INT32_MAX)
```

<a id="sym-958087"></a>

## FIntBox::Add

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 63 · function

```
void FIntBox::Add(const FIntVector & Point)
```

AST · строки 63–67

```
65 Записывает в Min значение FIntVector(FMath::Min(Min.X, Point.X), FMath::Min(Min.Y, Point.Y), FMath::Min(Min.Z, Point.Z))
66 Записывает в Max значение FIntVector(FMath::Max(Max.X, Point.X), FMath::Max(Max.Y, Point.Y), FMath::Max(Max.Z, Point.Z))
```

<a id="sym-958088"></a>

## FIntBox::GetFaceXY

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 69 · function

```
FIntVector2 FIntBox::GetFaceXY() const
```

Возвращает результат FIntVector2 с аргументами Max.X + 1 - Min.X, Max.Y + 1 - Min.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FIntVector2(Max.X + 1 - Min.X, Max.Y + 1 - Min.Y)
```

<a id="sym-958089"></a>

## FIntBox::GetFaceArea

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 74 · function

```
int32 FIntBox::GetFaceArea() const
```

AST · строки 74–77

```
76 Возвращает (Max.X + 1 - Min.X) * (Max.Y + 1 - Min.Y)
```

<a id="sym-958090"></a>

## FIntBox::Contains

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 79 · function

```
bool FIntBox::Contains(const FIntBox & Other) const
```

AST · строки 79–89

```
81 Если (Other.Min.X >= Min.X && Other.Max.X <= Max.X && Other.Min.Y >= Min.Y && Other.Max.Y <= Max.Y && Other.Min.Z >= Min.Z && Other.Max.Z <= Max.Z)
85   Возвращает true
88 Возвращает false
```

<a id="sym-958091"></a>

## FIntBox::GetAxisDistanceFromBox

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 91 · function

```
FIntVector FIntBox::GetAxisDistanceFromBox(const FIntBox & Box)
```

AST · строки 91–101

```
93 Объявляет — const FIntVector CenterDelta2 = (Max - Min) - (Box.Max - Box.Min);
94 Объявляет — const FIntVector ExtentSum2 = (Max + Min) + (Box.Max + Box.Min);
96 Объявляет — FIntVector AxisDistance;
97 Записывает в AxisDistance.X значение FMath::Max(FMath::Abs(CenterDelta2.X) - ExtentSum2.X, 0) / 2
98 Записывает в AxisDistance.Y значение FMath::Max(FMath::Abs(CenterDelta2.Y) - ExtentSum2.Y, 0) / 2
99 Записывает в AxisDistance.Z значение FMath::Max(FMath::Abs(CenterDelta2.Z) - ExtentSum2.Z, 0) / 2
100 Возвращает AxisDistance
```

<a id="sym-958092"></a>

## FIntBox::GetAxisDistanceFromPoint

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 103 · function

```
FIntVector FIntBox::GetAxisDistanceFromPoint(const FIntVector & Point)
```

AST · строки 103–110

```
105 Объявляет — FIntVector AxisDistance;
106 Записывает в AxisDistance.X значение FMath::Max(FMath::Max(Min.X - Point.X, Point.X - Max.X), 0)
107 Записывает в AxisDistance.Y значение FMath::Max(FMath::Max(Min.Y - Point.Y, Point.Y - Max.Y), 0)
108 Записывает в AxisDistance.Z значение FMath::Max(FMath::Max(Min.Z - Point.Z, Point.Z - Max.Z), 0)
109 Возвращает AxisDistance
```

<a id="sym-958093"></a>

## FIntBox::GetCenter

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 112 · function

```
FVector3f FIntBox::GetCenter() const
```

AST · строки 112–115

```
114 Возвращает FVector3f(Max + Min) * 0.5f
```

<a id="sym-958094"></a>

## FSurfelScenePerDirection::Init

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 145 · function

```
void FSurfelScenePerDirection::Init()
```

AST · строки 145–149

```
147 Вызывает DebugData.Init()
148 Вызывает Surfels.Reset()
```

<a id="sym-958095"></a>

## FAxisAlignedDirectionBasis::TransformSurfel

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 165 · function

```
FVector3f FAxisAlignedDirectionBasis::TransformSurfel(FIntVector SurfelCoord) const
```

AST · строки 165–168

```
167 Возвращает LocalToWorldRotation.TransformPosition(FVector3f(SurfelCoord.X + 0.5f, SurfelCoord.Y + 0.5f, SurfelCoord.Z)) * VoxelSize + LocalToWorldOffset
```

<a id="sym-958096"></a>

## AxisAlignedDirectionIndexToNormal

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 184 · function

```
FVector3f AxisAlignedDirectionIndexToNormal(int32 AxisAlignedDirectionIndex)
```

AST · строки 184–191

```
186 Объявляет — const int32 AxisIndex = AxisAlignedDirectionIndex / 2;
188 Объявляет — FVector3f Normal(0.0f, 0.0f, 0.0f);
189 Записывает в Normal[AxisIndex] значение AxisAlignedDirectionIndex & 1 ? 1.0f : -1.0f
190 Возвращает Normal
```

<a id="sym-958097"></a>

## FSurfelCluster::Init

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 209 · function

```
void FSurfelCluster::Init(int32 InNearPlane)
```

AST · строки 209–218

```
211 Вызывает Bounds.Init()
212 Вызывает SurfelIndices.Reset()
213 Записывает в NearPlane значение InNearPlane
214 Записывает в Coverage значение 0.0f
215 Записывает в WeightedCoverage значение 0.0f
216 Записывает в BestSurfelIndex значение INVALID_SURFEL_INDEX
217 Записывает в BestSurfelDistance значение FLT_MAX
```

<a id="sym-958098"></a>

## FSurfelCluster::IsValid

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 220 · function

```
bool FSurfelCluster::IsValid(const FClusteringParams & ClusteringParams) const
```

AST · строки 220–224

```
222 Возвращает WeightedCoverage >= (NearPlane == 0 ? ClusteringParams.MinOuterClusterCoverage : ClusteringParams.MinClusterCoverage) && GetDensity() > ClusteringParams.MinDensityPerCluster
```

<a id="sym-958099"></a>

## FSurfelCluster::GetDensity

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 226 · function

```
float FSurfelCluster::GetDensity() const
```

AST · строки 226–230

```
228 Объявляет — const float Density = Coverage / (float)Bounds.GetFaceArea();
229 Возвращает Density
```

<a id="sym-958100"></a>

## FSurfelCluster::AddSurfel

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 232 · prototype

```
void FSurfelCluster::AddSurfel(const FSurfelScenePerDirection & SurfelScene,FSurfelIndex SurfelToAddIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958101)

<a id="sym-958101"></a>

## FSurfelCluster::AddSurfel

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 235 · function

```
void FSurfelCluster::AddSurfel(const FSurfelScenePerDirection & SurfelScene,FSurfelIndex SurfelIndex)
```

AST · строки 235–248

```
237 Объявляет — const FSurfel& Surfel = SurfelScene.Surfels[SurfelIndex];
238 Если (Surfel.Coord.Z >= NearPlane && Surfel.MinRayZ <= NearPlane)
240   Вызывает SurfelIndices.Add(SurfelIndex)
241   Вызывает Bounds.Add(Surfel.Coord)
242   Обновляет Coverage операцией += с Surfel.Coverage
243   Обновляет WeightedCoverage операцией += с Surfel.WeightedCoverage
246   Вызывает check(NearPlane <= Bounds.Min.Z)
```

<a id="sym-958102"></a>

## ComputeSurfelVisibility

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 265 · function

```
FSurfelVisibility ComputeSurfelVisibility(const FGenerateCardMeshContext & Context,const TArray<FSurfelSample> & SurfelSamples,uint32 SurfelSamplesOffset,uint32 SurfelSamplesNum,const TArray<FVector3f> & RayDirectionsOverHemisphere,FLumenCardBuildDebugData & DebugData)
```

AST · строки 265–345

```
273 Объявляет — uint32 SurfelSampleIndex = 0;
274 Объявляет — uint32 NumHits = 0;
275 Объявляет — uint32 NumBackFaceHits = 0;
276 Объявляет — const float SurfaceRayBias = 0.1f;
277 Объявляет — float VisibilitySum = 0.0f;
279 Цикл — for (int32 RayIndex = 0; RayIndex < RayDirectionsOverHemisphere.Num(); ++RayIndex)
281   Объявляет — const FSurfelSample& SurfelSample = SurfelSamples[SurfelSampleIndex + SurfelSamplesOffset];
282   Объявляет — const FMatrix44f SurfaceBasis = GetTangentBasisFrisvad(SurfelSample.Normal);
283   Объявляет — const FVector3f RayOrigin = SurfelSample.Position;
284   Объявляет — const FVector3f RayDirection = SurfaceBasis.TransformVector(RayDirectionsOverHemisphere[RayIndex]);
286   Объявляет — FEmbreeRay EmbreeRay;
287   Записывает в EmbreeRay.ray.org_x значение RayOrigin.X
288   Записывает в EmbreeRay.ray.org_y значение RayOrigin.Y
289   Записывает в EmbreeRay.ray.org_z значение RayOrigin.Z
290   Записывает в EmbreeRay.ray.dir_x значение RayDirection.X
291   Записывает в EmbreeRay.ray.dir_y значение RayDirection.Y
292   Записывает в EmbreeRay.ray.dir_z значение RayDirection.Z
293   Записывает в EmbreeRay.ray.tnear значение SurfaceRayBias
294   Записывает в EmbreeRay.ray.tfar значение FLT_MAX
295   Записывает в EmbreeRay.ray.mask значение 0xFFFFFFFF
297   Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
298     Объявляет — FEmbreeRayQueryContext EmbreeContext;
299     Вызывает rtcInitRayQueryContext(&EmbreeContext)
300     Объявляет — RTCIntersectArguments args;
301     Вызывает rtcInitIntersectArguments(&args)
302     Записывает в args.context значение &EmbreeContext
303     Вызывает rtcIntersect1(Context.EmbreeScene.Scene, &EmbreeRay, &args)
304     Ветка препроцессора — #else
305       Объявляет — FEmbreeIntersectionContext EmbreeContext;
306       Вызывает rtcInitIntersectContext(&EmbreeContext)
307       Вызывает rtcIntersect1(Context.EmbreeScene.Scene, &EmbreeContext, &EmbreeRay)
310   Если (EmbreeRay.hit.geomID != RTC_INVALID_GEOMETRY_ID && EmbreeRay.hit.primID != RTC_INVALID_GEOMETRY_ID)
312     Операция — ++NumHits
313     Если (FVector::DotProduct((FVector)RayDirection, (FVector)EmbreeRay.GetHitNormal()) > 0.0f && !EmbreeContext.IsHitTwoSided())
315       Операция — ++NumBackFaceHits
317     Иначе
319       Обновляет VisibilitySum операцией += с 0.0f
322   Иначе
324     Обновляет VisibilitySum операцией += с 1.0f
327   Ветка препроцессора — #if 0
328     Объявляет — FLumenCardBuildDebugData::FRay& SurfelRay = DebugData.SurfelRays.AddDefaulted_GetRef();
329     Записывает в SurfelRay.RayStart значение RayOrigin
330     Записывает в SurfelRay.RayEnd значение RayOrigin + RayDirection * (EmbreeRay.ray.tfar < FLT_MAX ? EmbreeRay.ray.tfar : 200.0f)
331     Записывает в SurfelRay.bHit значение EmbreeRay.ray.tfar < FLT_MAX
334   Записывает в SurfelSampleIndex значение (SurfelSampleIndex + 1) % SurfelSamplesNum
337 Объявляет — const bool bInsideGeometry = NumHits > 0.8f * RayDirectionsOverHemisphere.Num() && NumBackFaceHits > 0.2f * RayDirectionsOverHemisphere.Num();
341 Объявляет — FSurfelVisibility SurfelVisibility;
342 Записывает в SurfelVisibility.Visibility значение VisibilitySum / RayDirectionsOverHemisphere.Num()
343 Записывает в SurfelVisibility.bValid значение !bInsideGeometry
344 Возвращает SurfelVisibility
```

<a id="sym-958103"></a>

## GenerateSurfelsForDirection

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 350 · function

```
void GenerateSurfelsForDirection(const FGenerateCardMeshContext & Context,const FAxisAlignedDirectionBasis & ClusterBasis,const TArray<FVector3f> & RayDirectionsOverHemisphere,const FClusteringParams & ClusteringParams,FSurfelScenePerDirection & SurfelScenePerDirection)
```

AST с фрагментами · строки 350–597

```
357 Объявляет — const float NormalWeightTreshold = MeshCardRepresentation::GetNormalTreshold();
358 Объявляет — const FVector3f RayDirection = ClusterBasis.LocalToWorldRotation.GetScaledAxis(EAxis::Type::Z);
360 Объявляет — const uint32 NumSurfelSamples = 32;
361 Объявляет — const uint32 MinSurfelSamples = 1;
363 Объявляет — TArray<FSurfelSample> SurfelSamples;
364 Объявляет — TArray<uint32> NumSurfelSamplesPerCell;
365 Объявляет — TArray<uint32> SurfelSamplesOffsetPerCell;
367 Цикл — for (int32 CoordY = 0; CoordY < ClusterBasis.VolumeSize.Y; ++CoordY)
369   Цикл — for (int32 CoordX = 0; CoordX < ClusterBasis.VolumeSize.X; ++CoordX)
371     Вызывает SurfelSamples.Reset()
372     Вызывает NumSurfelSamplesPerCell.SetNum(ClusterBasis.VolumeSize.Z)
373     Вызывает SurfelSamplesOffsetPerCell.SetNum(ClusterBasis.VolumeSize.Z)
374     Цикл — for (int32 CoordZ = 0; CoordZ < ClusterBasis.VolumeSize.Z; ++CoordZ)
376       Записывает в NumSurfelSamplesPerCell[CoordZ] значение 0
377       Записывает в SurfelSamplesOffsetPerCell[CoordZ] значение 0
381     Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSurfelSamples; ++SampleIndex)
383       Объявляет — FVector3f Jitter;
384       Записывает в Jitter.X значение (SampleIndex + 0.5f) / NumSurfelSamples
385       Записывает в Jitter.Y значение (double)ReverseBits(SampleIndex) / (double)0x100000000LL
387       Объявляет — FVector3f RayOrigin = ClusterBasis.LocalToWorldRotation.TransformPosition(FVector3f(CoordX + Jitter.X, CoordY + Jitter.Y, 0.0f)) * ClusteringParams.VoxelSize + ClusterBasis.LocalToWorldOffset;
391       Объявляет — const float NearPlaneOffset = 2.0f * ClusteringParams.VoxelSize;
392       Обновляет RayOrigin операцией -= с RayDirection * NearPlaneOffset
395       Объявляет — int32 LastHitCoordZ = -2;
396       Объявляет — int32 SkipPrimId = RTC_INVALID_GEOMETRY_ID;
397       Объявляет — float RayTNear = 0.0f;
399       Цикл с условием — while (LastHitCoordZ + 1 < ClusterBasis.VolumeSize.Z)
401         Объявляет — FEmbreeRay EmbreeRay;
402         Записывает в EmbreeRay.ray.org_x значение RayOrigin.X
403         Записывает в EmbreeRay.ray.org_y значение RayOrigin.Y
404         Записывает в EmbreeRay.ray.org_z значение RayOrigin.Z
405         Записывает в EmbreeRay.ray.dir_x значение RayDirection.X
406         Записывает в EmbreeRay.ray.dir_y значение RayDirection.Y
407         Записывает в EmbreeRay.ray.dir_z значение RayDirection.Z
408         Записывает в EmbreeRay.ray.tnear значение RayTNear
409         Записывает в EmbreeRay.ray.tfar значение FLT_MAX
410         Записывает в EmbreeRay.ray.mask значение 0xFFFFFFFF
412         Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
413           Объявляет — FEmbreeRayQueryContext EmbreeContext;
414           Вызывает rtcInitRayQueryContext(&EmbreeContext)
415           Записывает в EmbreeContext.SkipPrimId значение SkipPrimId
416           Объявляет — RTCIntersectArguments args;
417           Вызывает rtcInitIntersectArguments(&args)
418           Записывает в args.context значение &EmbreeContext
419           Вызывает rtcIntersect1(Context.EmbreeScene.Scene, &EmbreeRay, &args)
420           Ветка препроцессора — #else
421             Объявляет — FEmbreeIntersectionContext EmbreeContext;
422             Вызывает rtcInitIntersectContext(&EmbreeContext)
423             Записывает в EmbreeContext.SkipPrimId значение SkipPrimId
424             Вызывает rtcIntersect1(Context.EmbreeScene.Scene, &EmbreeContext, &EmbreeRay)
427         Если (EmbreeRay.hit.geomID != RTC_INVALID_GEOMETRY_ID && EmbreeRay.hit.primID != RTC_INVALID_GEOMETRY_ID)
429           Объявляет — const int32 HitCoordZ = FMath::Clamp((EmbreeRay.ray.tfar - NearPlaneOffset) / ClusteringParams.VoxelSize, 0, ClusterBasis.VolumeSize.Z - 1);
431           Объявляет — FVector SurfaceNormal = (FVector)EmbreeRay.GetHitNormal();
432           Объявляет — float NdotD = FVector::DotProduct((FVector)-RayDirection, SurfaceNormal);
435           Если (NdotD < 0.0f && EmbreeContext.IsHitTwoSided())
437             Записывает в NdotD значение -NdotD
438             Записывает в SurfaceNormal значение -SurfaceNormal
441           Объявляет — const bool bPassProjectionTest = NdotD >= NormalWeightTreshold;
442           Если (bPassProjectionTest && HitCoordZ >= 0 && HitCoordZ > LastHitCoordZ + 1 && HitCoordZ < ClusterBasis.VolumeSize.Z)
444             Объявляет — FSurfelSample& SurfelSample = SurfelSamples.AddDefaulted_GetRef();
445             Записывает в SurfelSample.Position значение RayOrigin + RayDirection * EmbreeRay.ray.tfar
446             Записывает в SurfelSample.Normal значение (FVector3f)SurfaceNormal
447             Записывает в SurfelSample.CellZ значение HitCoordZ
448             Записывает в SurfelSample.MinRayZ значение 0
450             Если (LastHitCoordZ >= 0)
452               Записывает в SurfelSample.MinRayZ значение FMath::Max(SurfelSample.MinRayZ, LastHitCoordZ + 1)
457           Записывает в LastHitCoordZ значение HitCoordZ
459           Объявляет — const float SafeTFar = FMath::Max(EmbreeRay.ray.tfar, EmbreeRay.ray.tnear);
460           Записывает в RayTNear значение std::nextafter(FMath::Max(NearPlaneOffset + (LastHitCoordZ + 1) * ClusteringParams.VoxelSize, SafeTFar), std::numeric_limits<float>::infinity())
461           Записывает в SkipPrimId значение EmbreeRay.hit.primID
463         Иначе
465           Выходит из ближайшего цикла или switch — break;
472     Операция — struct FSortByZ { FORCEINLINE bool operator()(const FSurfelSample& A, const FSurfelSample& B) const { if (A.CellZ != B.CellZ) { return A.CellZ < B.CellZ; } if (A.MinRayZ != B.MinRayZ) { return A.MinRayZ > B.MinRayZ; } if (A.Position.X != B.Position.X) { return A.Position.X < B.Position.X; } if (A.Position.Y != B.Position.Y) { return A.Position.Y < B.Position.Y; } return A.Position.Z < B.Position.Z; } }
500     Вызывает SurfelSamples.Sort(FSortByZ())
502     Цикл — for (int32 SampleIndex = 0; SampleIndex < SurfelSamples.Num(); ++SampleIndex)
504       Объявляет — const FSurfelSample& SurfelSample = SurfelSamples[SampleIndex];
505       Операция — ++NumSurfelSamplesPerCell[SurfelSample.CellZ]
508     Цикл — for (int32 CoordZ = 1; CoordZ < ClusterBasis.VolumeSize.Z; ++CoordZ)
510       Записывает в SurfelSamplesOffsetPerCell[CoordZ] значение SurfelSamplesOffsetPerCell[CoordZ - 1] + NumSurfelSamplesPerCell[CoordZ - 1]
515     Цикл — for (int32 CoordZ = 0; CoordZ < ClusterBasis.VolumeSize.Z; ++CoordZ)
517       Объявляет — const int32 CellNumSurfelSamples = NumSurfelSamplesPerCell[CoordZ];
518       Объявляет — const int32 CellSurfelSamplesOffset = SurfelSamplesOffsetPerCell[CoordZ];
520       Объявляет — int32 SurfelSampleSpanBegin = 0;
521       Объявляет — int32 SurfelSampleSpanSize = 0;
523       Объявляет — bool bAnySurfelAdded = false;
524       Цикл с условием — while (SurfelSampleSpanBegin + 1 < CellNumSurfelSamples)
528         Записывает в SurfelSampleSpanSize значение 0
529         Цикл — for (int32 SampleIndex = SurfelSampleSpanBegin; SampleIndex < CellNumSurfelSamples; ++SampleIndex)
531           Если (SurfelSamples[SampleIndex].MinRayZ == SurfelSamples[SurfelSampleSpanBegin].MinRayZ)
533             Операция — ++SurfelSampleSpanSize
535           Иначе
537             Выходит из ближайшего цикла или switch — break;
541         Если (SurfelSampleSpanSize >= MinSurfelSamples)
543           Объявляет — FSurfelVisibility SurfelVisibility = ComputeSurfelVisibility( Context, SurfelSamples, CellSurfelSamplesOffset + SurfelSampleSpanBegin, SurfelSampleSpanSize, RayDirectionsOverHemisphere, SurfelScenePerDirection.DebugData);
551           Объявляет — const float Coverage = SurfelSampleSpanSize / float(NumSurfelSamples);
553           Если (SurfelVisibility.bValid)
555             Объявляет — const int32 MedianMinRayZ = SurfelSamples[CellSurfelSamplesOffset + SurfelSampleSpanBegin].MinRayZ;
557             Объявляет — FSurfel& Surfel = SurfelScenePerDirection.Surfels.AddDefaulted_GetRef();
558             Записывает в Surfel.Coord значение FIntVector(CoordX, CoordY, CoordZ)
559             Записывает в Surfel.MinRayZ значение MedianMinRayZ
560             Записывает в Surfel.Coverage значение Coverage
561             Записывает в Surfel.WeightedCoverage значение Coverage * (SurfelVisibility.Visibility + 1.0f)
562             Вызывает check(Surfel.Coord.Z > Surfel.MinRayZ || Surfel.MinRayZ == 0)
565           Если (ClusteringParams.bDebug)
567             Объявляет — FLumenCardBuildDebugData::FSurfel& DebugSurfel = SurfelScenePerDirection.DebugData.Surfels.AddDefaulted_GetRef();
568             Записывает в DebugSurfel.Position значение ClusterBasis.TransformSurfel(FIntVector(CoordX, CoordY, CoordZ))
569             Записывает в DebugSurfel.Normal значение -RayDirection
570             Записывает в DebugSurfel.Coverage значение Coverage
571             Записывает в DebugSurfel.Visibility значение SurfelVisibility.Visibility
572             Записывает в DebugSurfel.SourceSurfelIndex значение SurfelScenePerDirection.Surfels.Num() - 1
573             Записывает в DebugSurfel.Type значение SurfelVisibility.bValid ? FLumenCardBuildDebugData::ESurfelType::Valid : FLumenCardBuildDebugData::ESurfelType::Invalid
574             Записывает в bAnySurfelAdded значение true
578         Обновляет SurfelSampleSpanBegin операцией += с SurfelSampleSpanSize
581       Операция — #define DEBUG_ADD_ALL_SURFELS 0
582       Ветка препроцессора — #if DEBUG_ADD_ALL_SURFELS
583         Если (ClusteringParams.bDebug && !bAnySurfelAdded)
585           Объявляет — FLumenCardBuildDebugData::FSurfel& DebugSurfel = SurfelScenePerDirection.DebugData.Surfels.AddDefaulted_GetRef();
586           Записывает в DebugSurfel.Position значение ClusterBasis.TransformSurfel(FIntVector(CoordX, CoordY, CoordZ))
587           Записывает в DebugSurfel.Normal значение -RayDirection
588           Записывает в DebugSurfel.Coverage значение 1.0f
589           Записывает в DebugSurfel.Visibility значение 1.0f
590           Записывает в DebugSurfel.SourceSurfelIndex значение SurfelScenePerDirection.Surfels.Num() - 1
591           Записывает в DebugSurfel.Type значение FLumenCardBuildDebugData::ESurfelType::Invalid
```

<a id="sym-958104"></a>

## GenerateSurfelsForDirection::FSortByZ::operator ()

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 474 · function

```
bool GenerateSurfelsForDirection::FSortByZ::operator ()(const FSurfelSample & A,const FSurfelSample & B) const
```

AST · строки 474–497

```
476 Если (A.CellZ != B.CellZ)
478   Возвращает A.CellZ < B.CellZ
481 Если (A.MinRayZ != B.MinRayZ)
483   Возвращает A.MinRayZ > B.MinRayZ
486 Если (A.Position.X != B.Position.X)
488   Возвращает A.Position.X < B.Position.X
491 Если (A.Position.Y != B.Position.Y)
493   Возвращает A.Position.Y < B.Position.Y
496 Возвращает A.Position.Z < B.Position.Z
```

<a id="sym-958105"></a>

## InitClusteringParams

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 599 · function

```
void InitClusteringParams(FClusteringParams & ClusteringParams,const FBox & MeshCardsBounds,int32 MaxVoxels,int32 MaxLumenMeshCards)
```

AST · строки 599–687

```
601 Объявляет — const float TargetVoxelSize = 10.0f;
603 Объявляет — const FVector3f MeshCardsBoundsSize = 2.0f * (FVector3f)MeshCardsBounds.GetExtent();
604 Объявляет — const float MaxMeshCardsBounds = MeshCardsBoundsSize.GetMax();
607 Объявляет — const float MaxSizeInVoxels = FMath::Clamp(MaxMeshCardsBounds / TargetVoxelSize + 0.5f, 1, MaxVoxels);
608 Объявляет — const float VoxelSize = FMath::Max(TargetVoxelSize, MaxMeshCardsBounds / MaxSizeInVoxels);
610 Объявляет — FIntVector SizeInVoxels;
611 Записывает в SizeInVoxels.X значение FMath::Clamp(FMath::RoundToFloat(MeshCardsBoundsSize.X / VoxelSize), 1, MaxVoxels)
612 Записывает в SizeInVoxels.Y значение FMath::Clamp(FMath::RoundToFloat(MeshCardsBoundsSize.Y / VoxelSize), 1, MaxVoxels)
613 Записывает в SizeInVoxels.Z значение FMath::Clamp(FMath::RoundToFloat(MeshCardsBoundsSize.Z / VoxelSize), 1, MaxVoxels)
615 Объявляет — const FVector3f VoxelBoundsCenter = (FVector3f)MeshCardsBounds.GetCenter();
616 Объявляет — const FVector3f VoxelBoundsExtent = FVector3f(SizeInVoxels) * VoxelSize * 0.5f;
617 Объявляет — const FVector3f VoxelBoundsMin = VoxelBoundsCenter - VoxelBoundsExtent;
618 Объявляет — const FVector3f VoxelBoundsMax = VoxelBoundsCenter + VoxelBoundsExtent;
620 Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
622   Объявляет — FAxisAlignedDirectionBasis& ClusterBasis = ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex];
623   Записывает в ClusterBasis.VoxelSize значение VoxelSize
625   Объявляет — FVector3f XAxis = FVector3f(1.0f, 0.0f, 0.0f);
626   Объявляет — FVector3f YAxis = FVector3f(0.0f, 1.0f, 0.0f);
627   Выбор ветви — switch (AxisAlignedDirectionIndex / 2)
629     Ветка 0
630       Записывает в XAxis значение FVector3f(0.0f, 1.0f, 0.0f)
631       Записывает в YAxis значение FVector3f(0.0f, 0.0f, 1.0f)
632       Выходит из ближайшего цикла или switch — break;
634     Ветка 1
635       Записывает в XAxis значение FVector3f(1.0f, 0.0f, 0.0f)
636       Записывает в YAxis значение FVector3f(0.0f, 0.0f, 1.0f)
637       Выходит из ближайшего цикла или switch — break;
639     Ветка 2
640       Записывает в XAxis значение FVector3f(1.0f, 0.0f, 0.0f)
641       Записывает в YAxis значение FVector3f(0.0f, 1.0f, 0.0f)
642       Выходит из ближайшего цикла или switch — break;
645   Объявляет — FVector3f ZAxis = AxisAlignedDirectionIndexToNormal(AxisAlignedDirectionIndex);
647   Записывает в ClusterBasis.LocalToWorldRotation значение FMatrix44f(XAxis, YAxis, -ZAxis, FVector3f::ZeroVector)
649   Записывает в ClusterBasis.LocalToWorldOffset значение VoxelBoundsMin
650   Если (AxisAlignedDirectionIndex & 1)
652     Записывает в ClusterBasis.LocalToWorldOffset[AxisAlignedDirectionIndex / 2] значение VoxelBoundsMax[AxisAlignedDirectionIndex / 2]
655   Выбор ветви — switch (AxisAlignedDirectionIndex / 2)
657     Ветка 0
658       Записывает в ClusterBasis.VolumeSize.X значение SizeInVoxels.Y
659       Записывает в ClusterBasis.VolumeSize.Y значение SizeInVoxels.Z
660       Записывает в ClusterBasis.VolumeSize.Z значение SizeInVoxels.X
661       Выходит из ближайшего цикла или switch — break;
663     Ветка 1
664       Записывает в ClusterBasis.VolumeSize.X значение SizeInVoxels.X
665       Записывает в ClusterBasis.VolumeSize.Y значение SizeInVoxels.Z
666       Записывает в ClusterBasis.VolumeSize.Z значение SizeInVoxels.Y
667       Выходит из ближайшего цикла или switch — break;
669     Ветка 2
670       Записывает в ClusterBasis.VolumeSize.X значение SizeInVoxels.X
671       Записывает в ClusterBasis.VolumeSize.Y значение SizeInVoxels.Y
672       Записывает в ClusterBasis.VolumeSize.Z значение SizeInVoxels.Z
673       Выходит из ближайшего цикла или switch — break;
677 Объявляет — const float AverageFaceArea = 2.0f * (SizeInVoxels.X * SizeInVoxels.Y + SizeInVoxels.X * SizeInVoxels.Z + SizeInVoxels.Y * SizeInVoxels.Z) / 6.0f;
679 Записывает в ClusteringParams.VoxelSize значение VoxelSize
680 Записывает в ClusteringParams.MinDensityPerCluster значение MeshCardRepresentation::GetMinDensity()
681 Записывает в ClusteringParams.MinDensityPerCluster значение MeshCardRepresentation::GetMinDensity() / 3.0f
682 Записывает в ClusteringParams.MinClusterCoverage значение 15.0f
683 Записывает в ClusteringParams.MinOuterClusterCoverage значение FMath::Min(ClusteringParams.MinClusterCoverage, 0.5f * AverageFaceArea)
684 Записывает в ClusteringParams.MaxLumenMeshCards значение MaxLumenMeshCards
685 Записывает в ClusteringParams.bDebug значение MeshCardRepresentation::IsDebugMode()
686 Записывает в ClusteringParams.bSingleThreadedBuild значение CVarCardRepresentationParallelBuild.GetValueOnAnyThread() == 0
```

<a id="sym-958106"></a>

## InitSurfelScene

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 689 · function

```
void InitSurfelScene(const FGenerateCardMeshContext & Context,const FBox & MeshCardsBounds,int32 MaxLumenMeshCards,FSurfelScene & SurfelScene,FClusteringParams & ClusteringParams)
```

AST · строки 689–766

```
696 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateSurfels)
698 Если (Context.EmbreeScene.NumTrianglesTotal == 0)
700   Завершает вызов без значения
704 Объявляет — constexpr uint32 NumRayDirectionsOverHemisphere = 32;
705 Объявляет — TArray<FVector3f> RayDirectionsOverHemisphere;
707 Объявляет — FRandomStream RandomStream(0);
708 Вызывает MeshUtilities::GenerateStratifiedUniformHemisphereSamples(NumRayDirectionsOverHemisphere, RandomStream, RayDirectionsOverHemisphere)
711 Объявляет — const int32 DebugSurfelDirection = MeshCardRepresentation::GetDebugSurfelDirection();
714 Объявляет — int32 TargetNumSufels = 10000;
715 Объявляет — float MaxVoxels = 64;
717 Тело цикла — do
719   Вызывает InitClusteringParams(ClusteringParams, MeshCardsBounds, MaxVoxels, MaxLumenMeshCards)
721   Вызывает ParallelFor(TEXT("InitSurfelScene.PF"), MeshCardGen::NumAxisAlignedDirections, 1, [&](int32 AxisAlignedDirectionIndex) { if (DebugSurfelDirection < 0 || DebugSurfelDirection == AxisAlignedDirectionIndex) { FSurfelScenePerDirection& SurfelScenePerDirection = SurfelScene.Directions[AxisAlignedDirectionIndex]; SurfelScenePerDirection.Init(); GenerateSurfelsForDirection( Context, ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex], RayDirectionsOverHemisphere, ClusteringParams, SurfelScenePerDirection ); } }, ClusteringParams.bSingleThreadedBuild ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
739   Записывает в SurfelScene.NumSurfels значение 0
740   Перебор — for (const FSurfelScenePerDirection& SurfelScenePerDirection : SurfelScene.Directions)
742     Обновляет SurfelScene.NumSurfels операцией += с SurfelScenePerDirection.Surfels.Num()
745   Записывает в MaxVoxels значение MaxVoxels / 2
717 Условие продолжения — (SurfelScene.NumSurfels > TargetNumSufels && MaxVoxels > 1)
748 Если (ClusteringParams.bDebug)
750   Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
752     Объявляет — FLumenCardBuildDebugData& MergedDebugData = Context.OutData.MeshCardsBuildData.DebugData;
753     Объявляет — FLumenCardBuildDebugData& DirectionDebugData = SurfelScene.Directions[AxisAlignedDirectionIndex].DebugData;
755     Объявляет — const int32 SurfelOffset = MergedDebugData.Surfels.Num();
757     Вызывает MergedDebugData.Surfels.Append(DirectionDebugData.Surfels)
758     Вызывает MergedDebugData.SurfelRays.Append(DirectionDebugData.SurfelRays)
760     Цикл — for (FSurfelIndex SurfelIndex = SurfelOffset; SurfelIndex < MergedDebugData.Surfels.Num(); ++SurfelIndex)
762       Обновляет MergedDebugData.Surfels[SurfelIndex].SourceSurfelIndex операцией += с SurfelOffset
```

<a id="sym-958107"></a>

## InitSurfelScene::__anon895e34030102

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 723 · function

```
InitSurfelScene::__anon895e34030102(int32 AxisAlignedDirectionIndex)
```

Лямбда AST · строки 723–737

```
722 Захват лямбды — [&]
724 Если (DebugSurfelDirection < 0 || DebugSurfelDirection == AxisAlignedDirectionIndex)
726   Объявляет — FSurfelScenePerDirection& SurfelScenePerDirection = SurfelScene.Directions[AxisAlignedDirectionIndex];
727   Вызывает SurfelScenePerDirection.Init()
729   Вызывает GenerateSurfelsForDirection( Context, ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex], RayDirectionsOverHemisphere, ClusteringParams, SurfelScenePerDirection )
```

<a id="sym-958108"></a>

## UpdateMeshCardsCoverage

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 782 · function

```
void UpdateMeshCardsCoverage(const FSurfelScene & SurfelScene,const FClusteringParams & ClusteringParams,FMeshCards & MeshCards)
```

AST · строки 782–803

```
784 Записывает в MeshCards.WeightedSurfaceCoverage значение 0.0f
785 Записывает в MeshCards.SurfaceArea значение 0.0f
786 Записывает в MeshCards.NumSurfels значение 0
787 Записывает в MeshCards.NumClusters значение 0
789 Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
791   Объявляет — TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters;
792   Объявляет — const TArray<FSurfel>& Surfels = SurfelScene.Directions[AxisAlignedDirectionIndex].Surfels;
794   Перебор — for (FSurfelCluster& Cluster : Clusters)
796     Обновляет MeshCards.WeightedSurfaceCoverage операцией += с Cluster.WeightedCoverage
797     Обновляет MeshCards.SurfaceArea операцией += с Cluster.Bounds.GetFaceArea()
800   Обновляет MeshCards.NumSurfels операцией += с Surfels.Num()
801   Обновляет MeshCards.NumClusters операцией += с Clusters.Num()
```

<a id="sym-958109"></a>

## BuildCluster

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 808 · function

```
void BuildCluster(int32 NearPlane,const FSurfelScenePerDirection & SurfelScene,TBitArray<> & SurfelAssignedToAnyCluster,FSurfelCluster & Cluster)
```

AST · строки 808–823

```
814 Вызывает Cluster.Init(NearPlane)
816 Цикл — for (int32 SurfelIndex = 0; SurfelIndex < SurfelScene.Surfels.Num(); ++SurfelIndex)
818   Если (!SurfelAssignedToAnyCluster[SurfelIndex])
820     Вызывает Cluster.AddSurfel(SurfelScene, SurfelIndex)
```

<a id="sym-958110"></a>

## CommitCluster

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 828 · function

```
void CommitCluster(TArray<FSurfelCluster> & Clusters,TBitArray<> & SurfelAssignedToAnyCluster,FSurfelCluster const & Cluster)
```

AST · строки 828–835

```
830 Перебор — for (int32 SurfelIndex : Cluster.SurfelIndices)
832   Записывает в SurfelAssignedToAnyCluster[SurfelIndex] значение true
834 Вызывает Clusters.Add(Cluster)
```

<a id="sym-958111"></a>

## LimitClusters

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 840 · function

```
void LimitClusters(const FClusteringParams & ClusteringParams,const FSurfelScene & SurfelScene,FMeshCards & MeshCards)
```

AST с фрагментами · строки 840–902

```
842 Объявляет — int32 NumClusters = 0;
844 Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
846   Объявляет — TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters;
847   Объявляет — const TArray<FSurfel>& Surfels = SurfelScene.Directions[AxisAlignedDirectionIndex].Surfels;
849   Операция — struct FSortByClusterWeightedCoverage { FORCEINLINE bool operator()(const FSurfelCluster& A, const FSurfelCluster& B) const { if (A.WeightedCoverage != B.WeightedCoverage) { return A.WeightedCoverage > B.WeightedCoverage; } const FVector3f CenterA = A.Bounds.GetCenter(); const FVector3f CenterB = B.Bounds.GetCenter(); if (CenterA.X != CenterB.X) { return CenterA.X < CenterB.X; } if (CenterA.Y != CenterB.Y) { return CenterA.Y < CenterB.Y; } return CenterA.Z < CenterB.Z; } }
875   Вызывает Clusters.Sort(FSortByClusterWeightedCoverage())
876   Обновляет NumClusters операцией += с Clusters.Num()
879 Цикл с условием — while (NumClusters > ClusteringParams.MaxLumenMeshCards)
881   Объявляет — float SmallestClusterWeightedCoverage = FLT_MAX;
882   Объявляет — int32 SmallestClusterDirectionIndex = 0;
884   Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
886     Объявляет — const TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters;
887     Если (Clusters.Num() > 0)
889       Объявляет — const FSurfelCluster& Cluster = Clusters.Last();
890       Если (Cluster.WeightedCoverage < SmallestClusterWeightedCoverage)
892         Записывает в SmallestClusterDirectionIndex значение AxisAlignedDirectionIndex
893         Записывает в SmallestClusterWeightedCoverage значение Cluster.WeightedCoverage
898   Объявляет — FMeshCardsPerDirection& MeshCardsPerDirection = MeshCards.Directions[SmallestClusterDirectionIndex];
899   Вызывает MeshCardsPerDirection.Clusters.Pop()
900   Операция — --NumClusters
```

<a id="sym-958112"></a>

## LimitClusters::FSortByClusterWeightedCoverage::operator ()

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 851 · function

```
bool LimitClusters::FSortByClusterWeightedCoverage::operator ()(const FSurfelCluster & A,const FSurfelCluster & B) const
```

AST · строки 851–872

```
853 Если (A.WeightedCoverage != B.WeightedCoverage)
855   Возвращает A.WeightedCoverage > B.WeightedCoverage
858 Объявляет — const FVector3f CenterA = A.Bounds.GetCenter();
859 Объявляет — const FVector3f CenterB = B.Bounds.GetCenter();
861 Если (CenterA.X != CenterB.X)
863   Возвращает CenterA.X < CenterB.X
866 Если (CenterA.Y != CenterB.Y)
868   Возвращает CenterA.Y < CenterB.Y
871 Возвращает CenterA.Z < CenterB.Z
```

<a id="sym-958113"></a>

## BuildSurfelClusters

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 907 · function

```
void BuildSurfelClusters(const FBox & MeshBounds,const FGenerateCardMeshContext & Context,const FSurfelScene & SurfelScene,const FClusteringParams & ClusteringParams,FMeshCards & MeshCards)
```

AST · строки 907–962

```
909 Объявляет — TBitArray<> SurfelAssignedToAnyClusterArray[MeshCardGen::NumAxisAlignedDirections];
910 Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
912   Вызывает SurfelAssignedToAnyClusterArray[AxisAlignedDirectionIndex].Init(false, SurfelScene.Directions[AxisAlignedDirectionIndex].Surfels.Num())
915 Вызывает ParallelFor(TEXT("BuildMeshCards.PF"), MeshCardGen::NumAxisAlignedDirections, 1, [&](int32 AxisAlignedDirectionIndex) { const FSurfelScenePerDirection& SurfelScenePerDirection = SurfelScene.Directions[AxisAlignedDirectionIndex]; TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters; TBitArray<>& SurfelAssignedToAnyCluster = SurfelAssignedToAnyClusterArray[AxisAlignedDirectionIndex]; const FAxisAlignedDirectionBasis& ClusterBasis = ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex]; FSurfelCluster TempCluster; BuildCluster(/*NearPlane*/ 0, SurfelScenePerDirection, SurfelAssignedToAnyCluster, TempCluster); if (TempCluster.IsValid(ClusteringParams)) { CommitCluster(Clusters, SurfelAssignedToAnyCluster, TempCluster); } // Assume that two sided is foliage and revert to a simpler box projection if (!Context.EmbreeScene.bMostlyTwoSided) { FSurfelCluster BestCluster; bool bCanAddCluster = true; while (bCanAddCluster) { BestCluster.Init(-1); for (int32 NearPlane = 1; NearPlane < ClusterBasis.VolumeSize.Z; ++NearPlane) { BuildCluster(NearPlane, SurfelScenePerDirection, SurfelAssignedToAnyCluster, TempCluster); if (TempCluster.IsValid(ClusteringParams) && TempCluster.WeightedCoverage > BestCluster.WeightedCoverage) { BestCluster = TempCluster; } } bCanAddCluster = BestCluster.IsValid(ClusteringParams); if (bCanAddCluster) { CommitCluster(Clusters, SurfelAssignedToAnyCluster, BestCluster); } } } }, ClusteringParams.bSingleThreadedBuild ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
961 Вызывает LimitClusters(ClusteringParams, SurfelScene, MeshCards)
```

<a id="sym-958114"></a>

## BuildSurfelClusters::__anon895e34030202

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 917 · function

```
BuildSurfelClusters::__anon895e34030202(int32 AxisAlignedDirectionIndex)
```

Лямбда AST · строки 917–959

```
916 Захват лямбды — [&]
918 Объявляет — const FSurfelScenePerDirection& SurfelScenePerDirection = SurfelScene.Directions[AxisAlignedDirectionIndex];
919 Объявляет — TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters;
920 Объявляет — TBitArray<>& SurfelAssignedToAnyCluster = SurfelAssignedToAnyClusterArray[AxisAlignedDirectionIndex];
921 Объявляет — const FAxisAlignedDirectionBasis& ClusterBasis = ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex];
923 Объявляет — FSurfelCluster TempCluster;
924 Вызывает BuildCluster(/*NearPlane*/ 0, SurfelScenePerDirection, SurfelAssignedToAnyCluster, TempCluster)
926 Если (TempCluster.IsValid(ClusteringParams))
928   Вызывает CommitCluster(Clusters, SurfelAssignedToAnyCluster, TempCluster)
932 Если (!Context.EmbreeScene.bMostlyTwoSided)
934   Объявляет — FSurfelCluster BestCluster;
936   Объявляет — bool bCanAddCluster = true;
937   Цикл с условием — while (bCanAddCluster)
939     Вызывает BestCluster.Init(-1)
941     Цикл — for (int32 NearPlane = 1; NearPlane < ClusterBasis.VolumeSize.Z; ++NearPlane)
943       Вызывает BuildCluster(NearPlane, SurfelScenePerDirection, SurfelAssignedToAnyCluster, TempCluster)
945       Если (TempCluster.IsValid(ClusteringParams) && TempCluster.WeightedCoverage > BestCluster.WeightedCoverage)
947         Записывает в BestCluster значение TempCluster
951     Записывает в bCanAddCluster значение BestCluster.IsValid(ClusteringParams)
952     Если (bCanAddCluster)
954       Вызывает CommitCluster(Clusters, SurfelAssignedToAnyCluster, BestCluster)
```

<a id="sym-958115"></a>

## SerializeLOD

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 964 · function

```
void SerializeLOD(const FGenerateCardMeshContext & Context,const FClusteringParams & ClusteringParams,const FSurfelScene & SurfelScene,FMeshCards const & MeshCards,const FBox & MeshCardsBounds,FMeshCardsBuildData & MeshCardsBuildData)
```

AST · строки 964–1076

```
972 Объявляет — int32 SourceSurfelOffset = 0;
974 Цикл — for (int32 AxisAlignedDirectionIndex = 0; AxisAlignedDirectionIndex < MeshCardGen::NumAxisAlignedDirections; ++AxisAlignedDirectionIndex)
976   Объявляет — const FAxisAlignedDirectionBasis& ClusterBasis = ClusteringParams.ClusterBasis[AxisAlignedDirectionIndex];
977   Объявляет — const FSurfelScenePerDirection& SurfelScenePerDirection = SurfelScene.Directions[AxisAlignedDirectionIndex];
978   Объявляет — const TArray<FSurfel>& Surfels = SurfelScenePerDirection.Surfels;
979   Объявляет — const TArray<FSurfelCluster>& Clusters = MeshCards.Directions[AxisAlignedDirectionIndex].Clusters;
981   Объявляет — TBitArray<> DebugSurfelInCluster;
982   Объявляет — TBitArray<> DebugSurfelInAnyCluster(false, Surfels.Num());
984   Объявляет — const FBox3f LocalMeshCardsBounds = FBox3f(MeshCardsBounds.ShiftBy((FVector)-ClusterBasis.LocalToWorldOffset).TransformBy(FMatrix(ClusterBasis.LocalToWorldRotation.GetTransposed())));
986   Перебор — for (const FSurfelCluster& Cluster : Clusters)
989     Объявляет — FVector3f ClusterBoundsMin = (FVector3f(Cluster.Bounds.Min) - FVector3f(0.0f, 0.0f, 0.5f)) * ClusteringParams.VoxelSize;
990     Объявляет — FVector3f ClusterBoundsMax = (FVector3f(Cluster.Bounds.Max) + FVector3f(1.0f, 1.0f, 1.5f)) * ClusteringParams.VoxelSize;
994     Объявляет — static float MarginZ = 10.0f;
995     Записывает в ClusterBoundsMin.X значение FMath::Max(ClusterBoundsMin.X, LocalMeshCardsBounds.Min.X)
996     Записывает в ClusterBoundsMin.Y значение FMath::Max(ClusterBoundsMin.Y, LocalMeshCardsBounds.Min.Y)
997     Записывает в ClusterBoundsMin.Z значение FMath::Max(ClusterBoundsMin.Z, LocalMeshCardsBounds.Min.Z - MarginZ)
998     Записывает в ClusterBoundsMax.X значение FMath::Min(ClusterBoundsMax.X, LocalMeshCardsBounds.Max.X)
999     Записывает в ClusterBoundsMax.Y значение FMath::Min(ClusterBoundsMax.Y, LocalMeshCardsBounds.Max.Y)
1000     Записывает в ClusterBoundsMax.Z значение FMath::Min(ClusterBoundsMax.Z, LocalMeshCardsBounds.Max.Z + MarginZ)
1002     Объявляет — const FVector3f ClusterBoundsOrigin = (ClusterBoundsMax + ClusterBoundsMin) * 0.5f;
1003     Объявляет — const FVector3f ClusterBoundsExtent = (ClusterBoundsMax - ClusterBoundsMin) * 0.5f;
1004     Объявляет — const FVector3f MeshClusterBoundsOrigin = ClusterBasis.LocalToWorldRotation.TransformPosition(ClusterBoundsOrigin) + ClusterBasis.LocalToWorldOffset;
1006     Объявляет — FLumenCardBuildData BuiltData;
1007     Записывает в BuiltData.OBB.Origin значение MeshClusterBoundsOrigin
1008     Записывает в BuiltData.OBB.Extent значение ClusterBoundsExtent
1009     Записывает в BuiltData.OBB.AxisX значение ClusterBasis.LocalToWorldRotation.GetScaledAxis(EAxis::X)
1010     Записывает в BuiltData.OBB.AxisY значение ClusterBasis.LocalToWorldRotation.GetScaledAxis(EAxis::Y)
1011     Записывает в BuiltData.OBB.AxisZ значение -ClusterBasis.LocalToWorldRotation.GetScaledAxis(EAxis::Z)
1012     Записывает в BuiltData.AxisAlignedDirectionIndex значение AxisAlignedDirectionIndex
1013     Вызывает MeshCardsBuildData.CardBuildData.Add(BuiltData)
1015     Если (ClusteringParams.bDebug)
1017       Вызывает DebugSurfelInCluster.Reset()
1018       Вызывает DebugSurfelInCluster.Add(false, Surfels.Num())
1020       Объявляет — FLumenCardBuildDebugData::FSurfelCluster& DebugCluster = MeshCardsBuildData.DebugData.Clusters.AddDefaulted_GetRef();
1021       Вызывает DebugCluster.Surfels.Reserve(DebugCluster.Surfels.Num() + Surfels.Num())
1023       Перебор — for (FSurfelIndex SurfelIndex : Cluster.SurfelIndices)
1025         Объявляет — FLumenCardBuildDebugData::FSurfel DebugSurfel;
1026         Записывает в DebugSurfel.Position значение ClusterBasis.TransformSurfel(Surfels[SurfelIndex].Coord)
1027         Записывает в DebugSurfel.Normal значение AxisAlignedDirectionIndexToNormal(AxisAlignedDirectionIndex)
1028         Записывает в DebugSurfel.SourceSurfelIndex значение SourceSurfelOffset + SurfelIndex
1029         Записывает в DebugSurfel.Type значение FLumenCardBuildDebugData::ESurfelType::Cluster
1030         Вызывает DebugCluster.Surfels.Add(DebugSurfel)
1032         Объявляет — const int32 SurfelMinRayZ = Surfels[SurfelIndex].MinRayZ;
1033         Если (SurfelMinRayZ > 0)
1035           Объявляет — FIntVector MinRayZCoord = Surfels[SurfelIndex].Coord;
1036           Записывает в MinRayZCoord.Z значение SurfelMinRayZ
1038           Объявляет — FLumenCardBuildDebugData::FRay DebugRay;
1039           Записывает в DebugRay.RayStart значение DebugSurfel.Position
1040           Записывает в DebugRay.RayEnd значение ClusterBasis.TransformSurfel(MinRayZCoord)
1041           Записывает в DebugRay.bHit значение false
1042           Вызывает DebugCluster.Rays.Add(DebugRay)
1045         Записывает в DebugSurfelInAnyCluster[SurfelIndex] значение true
1046         Записывает в DebugSurfelInCluster[SurfelIndex] значение true
1049       Цикл — for (FSurfelIndex SurfelIndex = 0; SurfelIndex < Surfels.Num(); ++SurfelIndex)
1051         Если (!DebugSurfelInCluster[SurfelIndex])
1053           Объявляет — FLumenCardBuildDebugData::FSurfel DebugSurfel;
1054           Записывает в DebugSurfel.Position значение ClusterBasis.TransformSurfel(Surfels[SurfelIndex].Coord)
1055           Записывает в DebugSurfel.Normal значение AxisAlignedDirectionIndexToNormal(AxisAlignedDirectionIndex)
1056           Записывает в DebugSurfel.SourceSurfelIndex значение SourceSurfelOffset + SurfelIndex
1057           Записывает в DebugSurfel.Type значение DebugSurfelInAnyCluster[SurfelIndex] ? FLumenCardBuildDebugData::ESurfelType::Used : FLumenCardBuildDebugData::ESurfelType::Idle
1058           Вызывает DebugCluster.Surfels.Add(DebugSurfel)
1064   Обновляет SourceSurfelOffset операцией += с Surfels.Num()
1067 Если (ClusteringParams.bDebug)
1069   Вызывает UE_LOGF(LogMeshUtilities, Log, "CardGen Mesh:%ls Surfels:%d Clusters:%d WeightedSurfaceCoverage:%f ClusterArea:%f", *Context.MeshName, MeshCards.NumSurfels, MeshCards.NumClusters, MeshCards.WeightedSurfaceCoverage, MeshCards.SurfaceArea)
```

<a id="sym-958116"></a>

## BuildMeshCards

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 1078 · function

```
void BuildMeshCards(const FBox & MeshBounds,const FGenerateCardMeshContext & Context,int32 MaxLumenMeshCards,FCardRepresentationData & OutData)
```

AST · строки 1078–1104

```
1081 Объявляет — const FVector MeshCardsBoundsCenter = MeshBounds.GetCenter();
1082 Объявляет — const FVector MeshCardsBoundsExtent = FVector::Max(MeshBounds.GetExtent() + 1.0f, FVector(1.0f));
1083 Объявляет — const FBox MeshCardsBounds(MeshCardsBoundsCenter - MeshCardsBoundsExtent, MeshCardsBoundsCenter + MeshCardsBoundsExtent);
1086 Объявляет — FSurfelScene SurfelScene;
1087 Объявляет — FClusteringParams ClusteringParams;
1088 Вызывает InitSurfelScene(Context, MeshCardsBounds, MaxLumenMeshCards, SurfelScene, ClusteringParams)
1090 Объявляет — FMeshCards MeshCards;
1091 Вызывает BuildSurfelClusters(MeshBounds, Context, SurfelScene, ClusteringParams, MeshCards)
1093 Записывает в OutData.MeshCardsBuildData.Bounds значение MeshCardsBounds
1094 Записывает в OutData.MeshCardsBuildData.bMostlyTwoSided значение Context.EmbreeScene.bMostlyTwoSided
1095 Вызывает OutData.MeshCardsBuildData.CardBuildData.Reset()
1097 Вызывает SerializeLOD(Context, ClusteringParams, SurfelScene, MeshCards, MeshCardsBounds, OutData.MeshCardsBuildData)
1099 Записывает в OutData.MeshCardsBuildData.DebugData.NumSurfels значение 0
1100 Перебор — for (const FSurfelScenePerDirection& SurfelScenePerDirection : SurfelScene.Directions)
1102   Обновляет OutData.MeshCardsBuildData.DebugData.NumSurfels операцией += с SurfelScenePerDirection.Surfels.Num()
```

<a id="sym-958117"></a>

## FMeshUtilities::MemoryForGenerateMeshCardRepresentation

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 1108 · function

```
int64 FMeshUtilities::MemoryForGenerateMeshCardRepresentation(uint64_t IndexCount)
```

AST · строки 1108–1112

```
1111 Возвращает 1.5f * MeshRepresentation::MemoryEstimateForEmbreeScene(IndexCount)
```

<a id="sym-958118"></a>

## FMeshUtilities::GenerateCardRepresentationData

Source/Developer/MeshUtilities/Private/MeshCardRepresentationUtilities.cpp, строка 1114 · function

```
bool FMeshUtilities::GenerateCardRepresentationData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,const FDistanceFieldVolumeData * DistanceFieldVolumeData,int32 MaxLumenMeshCards,bool bGenerateAsIfTwoSided,FCardRepresentationData & OutData)
```

AST · строки 1114–1172

```
1122 Ветка препроцессора — #if USE_EMBREE
1123   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshUtilities::GenerateCardRepresentationData)
1125   Если (MaxLumenMeshCards > 0)
1127     Объявляет — const double StartTime = FPlatformTime::Seconds();
1131     Объявляет — const bool bIncludeTranslucentTriangles = true;
1133     Объявляет — FEmbreeScene EmbreeScene;
1134     Вызывает MeshRepresentation::SetupEmbreeScene(MeshName, bGenerateAsIfTwoSided, EmbreeScene)
1136     Если (!EmbreeScene.Scene)
1138       Возвращает false
1141     Если (!MeshRepresentation::AddMeshDataToEmbreeScene(EmbreeScene, MeshData, bIncludeTranslucentTriangles))
1143       Возвращает false
1146     Вызывает EmbreeScene.Commit()
1148     Объявляет — FGenerateCardMeshContext Context(MeshName, EmbreeScene, OutData);
1151     Объявляет — const FBox3f BuildCardsBounds = DistanceFieldVolumeData && DistanceFieldVolumeData->LocalSpaceMeshBounds.IsValid ? DistanceFieldVolumeData->LocalSpaceMeshBounds : MeshData.Bounds.GetBox();
1152     Вызывает BuildMeshCards(FBox(BuildCardsBounds), Context, MaxLumenMeshCards, OutData)
1154     Вызывает MeshRepresentation::DeleteEmbreeScene(EmbreeScene)
1156     Объявляет — const float TimeElapsed = (float)(FPlatformTime::Seconds() - StartTime);
1157     Если (TimeElapsed > 1.0f)
1159       Вызывает UE_LOGF(LogMeshUtilities, Log, "Finished mesh card build in %.1fs %ls tris:%d surfels:%d", TimeElapsed, *MeshName, EmbreeScene.NumTrianglesTotal, OutData.MeshCardsBuildData.DebugData.NumSurfels)
1167   Возвращает true
1168   Ветка препроцессора — #else
1169     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Platform did not set USE_EMBREE, GenerateCardRepresentationData failed.")
1170     Возвращает false
```

<a id="sym-958119"></a>

## DistanceFieldUtilityCookStats::__anon1eab41450102

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 20 · function

```
DistanceFieldUtilityCookStats::__anon1eab41450102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — []
21 Вызывает UsageStats.LogStats(AddStat, TEXT("DistanceField.Usage"), TEXT(""))
```

<a id="sym-958120"></a>

## EmbreePointQueryFunction

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 41 · function

```
bool EmbreePointQueryFunction(RTCPointQueryFunctionArguments * args)
```

AST · строки 41–104

```
43 Объявляет — const FEmbreePointQueryContext* Context = (const FEmbreePointQueryContext*)args->context;
45 Вызывает check(args->userPtr)
46 Объявляет — float& ClosestDistanceSq = *(float*)(args->userPtr);
48 Объявляет — int32 GeometryIndex = args->geomID;
50 Если (Context->instID[0] != RTC_INVALID_GEOMETRY_ID)
53   Записывает в GeometryIndex значение Context->instID[0]
56 Объявляет — const FEmbreeGeometryAsset* GeometryAsset = Context->Scene->Geometries[GeometryIndex].Asset;
57 Объявляет — const int32 NumTriangles = GeometryAsset->NumTriangles;
59 Объявляет — const int32 TriangleIndex = args->primID;
60 Вызывает check(TriangleIndex < NumTriangles)
62 Объявляет — const FVector3f* VertexBuffer = (const FVector3f*)GeometryAsset->VertexArray.GetData();
63 Объявляет — const uint32* IndexBuffer = (const uint32*)GeometryAsset->IndexArray.GetData();
65 Объявляет — const uint32 I0 = IndexBuffer[TriangleIndex * 3 + 0];
66 Объявляет — const uint32 I1 = IndexBuffer[TriangleIndex * 3 + 1];
67 Объявляет — const uint32 I2 = IndexBuffer[TriangleIndex * 3 + 2];
69 Объявляет — FVector3f V0 = VertexBuffer[I0];
70 Объявляет — FVector3f V1 = VertexBuffer[I1];
71 Объявляет — FVector3f V2 = VertexBuffer[I2];
73 Если (Context->instID[0] != RTC_INVALID_GEOMETRY_ID)
76   Объявляет — FMatrix44f* InstToWorld = (FMatrix44f*)Context->inst2world[0];
78   Записывает в V0 значение InstToWorld->TransformPosition(V0)
79   Записывает в V1 значение InstToWorld->TransformPosition(V1)
80   Записывает в V2 значение InstToWorld->TransformPosition(V2)
83 Объявляет — const FVector3f QueryPosition(args->query->x, args->query->y, args->query->z);
85 Объявляет — const FVector3f ClosestPoint = (FVector3f)FMath::ClosestPointOnTriangleToPoint((FVector)QueryPosition, (FVector)V0, (FVector)V1, (FVector)V2);
86 Объявляет — const float QueryDistanceSq = (ClosestPoint - QueryPosition).SizeSquared();
88 Если (QueryDistanceSq < ClosestDistanceSq)
90   Записывает в ClosestDistanceSq значение QueryDistanceSq
92   Объявляет — bool bShrinkQuery = true;
94   Если (bShrinkQuery)
96     Записывает в args->query->radius значение FMath::Sqrt(ClosestDistanceSq)
98     Возвращает true
103 Возвращает false
```

<a id="sym-958121"></a>

## ComputeLinearVoxelIndex

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 106 · function

```
int32 ComputeLinearVoxelIndex(FIntVector VoxelCoordinate,FIntVector VolumeDimensions)
```

AST · строки 106–109

```
108 Возвращает (VoxelCoordinate.Z * VolumeDimensions.Y + VoxelCoordinate.Y) * VolumeDimensions.X + VoxelCoordinate.X
```

<a id="sym-958122"></a>

## FSparseMeshDistanceFieldAsyncTask::FSparseMeshDistanceFieldAsyncTask

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 114 · function

```
FSparseMeshDistanceFieldAsyncTask::FSparseMeshDistanceFieldAsyncTask(const FEmbreeScene & InEmbreeScene,const TArray<FVector3f> * InSampleDirections,float InLocalSpaceTraceDistance,FBox3f InVolumeBounds,float InLocalToVolumeScale,FVector2f InDistanceFieldToVolumeScaleBias,FInt32Vector InBrickCoordinate,FInt32Vector InIndirectionSize,bool bInUsePointQuery)
```

AST · строки 114–136

```
124 Инициализирует — : EmbreeScene(InEmbreeScene), SampleDirections(InSampleDirections), LocalSpaceTraceDistance(InLocalSpaceTraceDistance), VolumeBounds(InVolumeBounds), LocalToVolumeScale(InLocalToVolumeScale), DistanceFieldToVolumeScaleBias(InDistanceFieldToVolumeScaleBias), BrickCoordinate(InBrickCoordinate), IndirectionSize(InIndirectionSize), bUsePointQuery(bInUsePointQuery), BrickMaxDistance(MIN_uint8), BrickMinDistance(MAX_uint8)
136 Пустое тело функции.
```

<a id="sym-958123"></a>

## FSparseMeshDistanceFieldAsyncTask::DoWork

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 138 · prototype

```
void FSparseMeshDistanceFieldAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0959.md#sym-958124)

<a id="sym-958124"></a>

## FSparseMeshDistanceFieldAsyncTask::DoWork

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 161 · function

```
void FSparseMeshDistanceFieldAsyncTask::DoWork()
```

AST с фрагментами · строки 161–298

```
163 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSparseMeshDistanceFieldAsyncTask::DoWork)
164 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = DistanceFieldUtilityCookStats::UsageStats.TimeSyncWork())
164 Операция — ;
165 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
167 Объявляет — const FVector IndirectionVoxelSize = VolumeBounds.GetSize() / FVector(IndirectionSize);
168 Объявляет — const FVector DistanceFieldVoxelSize = IndirectionVoxelSize / FVector(DistanceField::UniqueDataBrickSize);
169 Объявляет — const FVector BrickMinPosition = VolumeBounds.Min + FVector(BrickCoordinate) * IndirectionVoxelSize;
171 Вызывает DistanceFieldVolume.Empty(DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize)
172 Вызывает DistanceFieldVolume.AddZeroed(DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize)
174 Цикл — for (int32 ZIndex = 0; ZIndex < DistanceField::BrickSize; ZIndex++)
176   Цикл — for (int32 YIndex = 0; YIndex < DistanceField::BrickSize; YIndex++)
178     Цикл — for (int32 XIndex = 0; XIndex < DistanceField::BrickSize; XIndex++)
180       Если (XIndex == DebugX && YIndex == DebugY && ZIndex == DebugZ)
182         Объявляет — int32 DebugBreak = 0;
185       Объявляет — const FVector VoxelPosition = FVector(XIndex, YIndex, ZIndex) * DistanceFieldVoxelSize + BrickMinPosition;
186       Объявляет — const int32 Index = (ZIndex * DistanceField::BrickSize * DistanceField::BrickSize + YIndex * DistanceField::BrickSize + XIndex);
188       Объявляет — float MinLocalSpaceDistance = LocalSpaceTraceDistance;
190       Объявляет — bool bTraceRays = true;
192       Если (bUsePointQuery)
194         Объявляет — RTCPointQuery PointQuery;
195         Записывает в PointQuery.x значение VoxelPosition.X
196         Записывает в PointQuery.y значение VoxelPosition.Y
197         Записывает в PointQuery.z значение VoxelPosition.Z
198         Записывает в PointQuery.time значение 0
199         Записывает в PointQuery.radius значение LocalSpaceTraceDistance
201         Объявляет — FEmbreePointQueryContext QueryContext;
202         Вызывает rtcInitPointQueryContext(&QueryContext)
203         Записывает в QueryContext.Scene значение &EmbreeScene
204         Объявляет — float ClosestUnsignedDistanceSq = (LocalSpaceTraceDistance * 2.0f) * (LocalSpaceTraceDistance * 2.0f);
205         Вызывает rtcPointQuery(EmbreeScene.Scene, &PointQuery, &QueryContext, EmbreePointQueryFunction, &ClosestUnsignedDistanceSq)
207         Объявляет — const float ClosestDistance = FMath::Sqrt(ClosestUnsignedDistanceSq);
208         Записывает в bTraceRays значение ClosestDistance <= LocalSpaceTraceDistance
209         Записывает в MinLocalSpaceDistance значение FMath::Min(MinLocalSpaceDistance, ClosestDistance)
212       Если (bTraceRays)
214         Объявляет — int32 Hit = 0;
215         Объявляет — int32 HitBack = 0;
217         Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleDirections->Num(); SampleIndex++)
219           Объявляет — const FVector UnitRayDirection = (FVector)(*SampleDirections)[SampleIndex];
220           Объявляет — const float PullbackEpsilon = 1.e-4f;
223           Объявляет — const FVector StartPosition = VoxelPosition - PullbackEpsilon * LocalSpaceTraceDistance * UnitRayDirection;
224           Объявляет — const FVector EndPosition = VoxelPosition + UnitRayDirection * LocalSpaceTraceDistance;
226           Если (FMath::LineBoxIntersection(VolumeBounds, VoxelPosition, EndPosition, UnitRayDirection))
228             Объявляет — FEmbreeRay EmbreeRay;
230             Объявляет — FVector RayDirection = EndPosition - VoxelPosition;
231             Записывает в EmbreeRay.ray.org_x значение StartPosition.X
232             Записывает в EmbreeRay.ray.org_y значение StartPosition.Y
233             Записывает в EmbreeRay.ray.org_z значение StartPosition.Z
234             Записывает в EmbreeRay.ray.dir_x значение RayDirection.X
235             Записывает в EmbreeRay.ray.dir_y значение RayDirection.Y
236             Записывает в EmbreeRay.ray.dir_z значение RayDirection.Z
237             Записывает в EmbreeRay.ray.tnear значение 0
238             Записывает в EmbreeRay.ray.tfar значение 1.0f
239             Записывает в EmbreeRay.ray.mask значение 0xFFFFFFFF
241             Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
242               Объявляет — FEmbreeRayQueryContext EmbreeContext;
243               Вызывает rtcInitRayQueryContext(&EmbreeContext)
244               Объявляет — RTCIntersectArguments args;
245               Вызывает rtcInitIntersectArguments(&args)
246               Записывает в args.context значение &EmbreeContext
247               Вызывает rtcIntersect1(EmbreeScene.Scene, &EmbreeRay, &args)
248               Ветка препроцессора — #else
249                 Объявляет — FEmbreeIntersectionContext EmbreeContext;
250                 Вызывает rtcInitIntersectContext(&EmbreeContext)
251                 Вызывает rtcIntersect1(EmbreeScene.Scene, &EmbreeContext, &EmbreeRay)
254             Если (EmbreeRay.hit.geomID != RTC_INVALID_GEOMETRY_ID && EmbreeRay.hit.primID != RTC_INVALID_GEOMETRY_ID)
256               Вызывает check(EmbreeContext.ElementIndex != -1)
257               Операция — Hit++
259               Объявляет — const FVector HitNormal = (FVector)EmbreeRay.GetHitNormal();
261               Если (FVector::DotProduct(UnitRayDirection, HitNormal) > 0 && !EmbreeContext.IsHitTwoSided())
263                 Операция — HitBack++
266               Если (!bUsePointQuery)
268                 Объявляет — const float CurrentDistance = EmbreeRay.ray.tfar * LocalSpaceTraceDistance;
270                 Если (CurrentDistance < MinLocalSpaceDistance)
272                   Записывает в MinLocalSpaceDistance значение CurrentDistance
280         Если (Hit > 0 && HitBack > .25f * SampleDirections->Num())
282           Обновляет MinLocalSpaceDistance операцией *= с -1
287       Объявляет — const float VolumeSpaceDistance = MinLocalSpaceDistance * LocalToVolumeScale;
289       Объявляет — const float RescaledDistance = (VolumeSpaceDistance - DistanceFieldToVolumeScaleBias.Y) / DistanceFieldToVolumeScaleBias.X;
290       Вызывает check(DistanceField::DistanceFieldFormat == PF_G8)
291       Объявляет — const uint8 QuantizedDistance = FMath::Clamp<int32>(FMath::FloorToInt(RescaledDistance * 255.0f + .5f), 0, 255);
292       Записывает в DistanceFieldVolume[Index] значение QuantizedDistance
293       Записывает в BrickMaxDistance значение FMath::Max(BrickMaxDistance, QuantizedDistance)
294       Записывает в BrickMinDistance значение FMath::Min(BrickMinDistance, QuantizedDistance)
```

<a id="sym-958125"></a>

## FMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 300 · function

```
int64_t FMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData(const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale)
```

AST · строки 300–357

```
308 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DistanceFields.MaxPerMeshResolution"));
309 Объявляет — const int32 PerMeshMax = CVar->GetValueOnAnyThread();
312 Объявляет — const int32 MaxNumBlocksOneDim = FMath::Min<int32>(FMath::DivideAndRoundNearest(DistanceFieldResolutionScale <= 1 ? PerMeshMax / 2 : PerMeshMax, DistanceField::UniqueDataBrickSize), DistanceField::MaxIndirectionDimension - 1);
314 Объявляет — static const auto CVarDensity = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DistanceFields.DefaultVoxelDensity"));
315 Объявляет — const float VoxelDensity = CVarDensity->GetValueOnAnyThread();
317 Объявляет — const float NumVoxelsPerLocalSpaceUnit = VoxelDensity * DistanceFieldResolutionScale;
319 Объявляет — FBox3f LocalSpaceMeshBounds(MeshData.Bounds.GetBox());
323 Объявляет — FVector3f MeshBoundsCenter = LocalSpaceMeshBounds.GetCenter();
324 Объявляет — FVector3f MeshBoundsExtent = FVector3f::Max(LocalSpaceMeshBounds.GetExtent(), FVector3f::OneVector);
325 Записывает в LocalSpaceMeshBounds.Min значение MeshBoundsCenter - MeshBoundsExtent
326 Записывает в LocalSpaceMeshBounds.Max значение MeshBoundsCenter + MeshBoundsExtent
328 Объявляет — const FVector3f DesiredDimensions = FVector3f(LocalSpaceMeshBounds.GetSize() * NumVoxelsPerLocalSpaceUnit / (float)DistanceField::UniqueDataBrickSize);
330 Объявляет — const FInt32Vector Mip0IndirectionDimensions = FInt32Vector( FMath::Clamp(FMath::RoundToInt(DesiredDimensions.X), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Y), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Z), 1, MaxNumBlocksOneDim));
337 Объявляет — const int64 TotalBrickCount = (Mip0IndirectionDimensions.X * DistanceField::UniqueDataBrickSize * Mip0IndirectionDimensions.Y * DistanceField::UniqueDataBrickSize * Mip0IndirectionDimensions.Z * DistanceField::UniqueDataBrickSize);
343 Объявляет — const int32 Base = 1000;
344 Объявляет — const int32 Ratio = CVarDistanceFieldsEstimateRatio.GetValueOnAnyThread();
346 Объявляет — const int64 MeshUtilTotal = Base + TotalBrickCount * Ratio;
350 Объявляет — const uint32 NumIndices = MeshData.SourceMeshData ? MeshData.SourceMeshData->GetNumIndices() : MeshData.LODModel->IndexBuffer.GetNumIndices();
351 Объявляет — const int64 EmbreeUsage = MeshRepresentation::MemoryEstimateForEmbreeScene(NumIndices);
355 Объявляет — const int64 Total = MeshUtilTotal + EmbreeUsage;
356 Возвращает Total
```

<a id="sym-958126"></a>

## BuildSignedDistanceField

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 359 · function

```
void BuildSignedDistanceField(FString MeshName,const FEmbreeScene & EmbreeScene,const FBoxSphereBounds3f & Bounds,float DistanceFieldResolutionScale,FDistanceFieldVolumeData & OutData)
```

AST с фрагментами · строки 359–589

```
367 Объявляет — const bool bUsePointQuery = true;
369 Объявляет — TArray<FVector3f> SampleDirections;
371 Объявляет — const int32 NumVoxelDistanceSamples = bUsePointQuery ? 49 : 576;
372 Объявляет — FRandomStream RandomStream(0);
373 Вызывает MeshUtilities::GenerateStratifiedUniformHemisphereSamples(NumVoxelDistanceSamples, RandomStream, SampleDirections)
374 Объявляет — TArray<FVector3f> OtherHemisphereSamples;
375 Вызывает MeshUtilities::GenerateStratifiedUniformHemisphereSamples(NumVoxelDistanceSamples, RandomStream, OtherHemisphereSamples)
377 Цикл — for (int32 i = 0; i < OtherHemisphereSamples.Num(); i++)
379   Объявляет — FVector3f Sample = OtherHemisphereSamples[i];
380   Обновляет Sample.Z операцией *= с -1.0f
381   Вызывает SampleDirections.Add(Sample)
385 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DistanceFields.MaxPerMeshResolution"));
386 Объявляет — const int32 PerMeshMax = CVar->GetValueOnAnyThread();
389 Объявляет — const int32 MaxNumBlocksOneDim = FMath::Min<int32>(FMath::DivideAndRoundNearest(DistanceFieldResolutionScale <= 1 ? PerMeshMax / 2 : PerMeshMax, DistanceField::UniqueDataBrickSize), DistanceField::MaxIndirectionDimension - 1);
391 Объявляет — static const auto CVarDensity = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DistanceFields.DefaultVoxelDensity"));
392 Объявляет — const float VoxelDensity = CVarDensity->GetValueOnAnyThread();
394 Объявляет — const float NumVoxelsPerLocalSpaceUnit = VoxelDensity * DistanceFieldResolutionScale;
395 Объявляет — FBox3f LocalSpaceMeshBounds(Bounds.GetBox());
399 Объявляет — FVector3f MeshBoundsCenter = LocalSpaceMeshBounds.GetCenter();
400 Объявляет — FVector3f MeshBoundsExtent = FVector3f::Max(LocalSpaceMeshBounds.GetExtent(), FVector3f::OneVector);
401 Записывает в LocalSpaceMeshBounds.Min значение MeshBoundsCenter - MeshBoundsExtent
402 Записывает в LocalSpaceMeshBounds.Max значение MeshBoundsCenter + MeshBoundsExtent
408 Если (EmbreeScene.bMostlyTwoSided)
410   Объявляет — const FVector3f DesiredDimensions = LocalSpaceMeshBounds.GetSize() * FVector3f(NumVoxelsPerLocalSpaceUnit / (float)DistanceField::UniqueDataBrickSize);
411   Объявляет — const FInt32Vector Mip0IndirectionDimensions = FInt32Vector( FMath::Clamp(FMath::RoundToInt(DesiredDimensions.X), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Y), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Z), 1, MaxNumBlocksOneDim));
416   Объявляет — const float CentralDifferencingExpandInVoxels = .25f;
417   Объявляет — const FVector3f TexelObjectSpaceSize = LocalSpaceMeshBounds.GetSize() / FVector3f(Mip0IndirectionDimensions * DistanceField::UniqueDataBrickSize - FInt32Vector(2 * CentralDifferencingExpandInVoxels));
418   Записывает в LocalSpaceMeshBounds значение LocalSpaceMeshBounds.ExpandBy(TexelObjectSpaceSize)
422 Объявляет — const float LocalToVolumeScale = 1.0f / LocalSpaceMeshBounds.GetExtent().GetMax();
424 Объявляет — const FVector3f DesiredDimensions = FVector3f(LocalSpaceMeshBounds.GetSize() * NumVoxelsPerLocalSpaceUnit / (float)DistanceField::UniqueDataBrickSize);
425 Объявляет — const FInt32Vector Mip0IndirectionDimensions = FInt32Vector( FMath::Clamp(FMath::RoundToInt(DesiredDimensions.X), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Y), 1, MaxNumBlocksOneDim), FMath::Clamp(FMath::RoundToInt(DesiredDimensions.Z), 1, MaxNumBlocksOneDim));
430 Объявляет — TArray<uint8> StreamableMipData;
432 Цикл — for (int32 MipIndex = 0; MipIndex < DistanceField::NumMips; MipIndex++)
434   Объявляет — const FInt32Vector IndirectionDimensions = FInt32Vector( FMath::DivideAndRoundUp(Mip0IndirectionDimensions.X, 1 << MipIndex), FMath::DivideAndRoundUp(Mip0IndirectionDimensions.Y, 1 << MipIndex), FMath::DivideAndRoundUp(Mip0IndirectionDimensions.Z, 1 << MipIndex));
440   Объявляет — const FVector3f TexelObjectSpaceSize = LocalSpaceMeshBounds.GetSize() / FVector3f(IndirectionDimensions * DistanceField::UniqueDataBrickSize - FIntVector(2 * DistanceField::MeshDistanceFieldObjectBorder));
441   Объявляет — const FBox3f DistanceFieldVolumeBounds = LocalSpaceMeshBounds.ExpandBy(TexelObjectSpaceSize);
443   Объявляет — const FVector3f IndirectionVoxelSize = DistanceFieldVolumeBounds.GetSize() / FVector3f(IndirectionDimensions);
444   Объявляет — const float IndirectionVoxelRadius = IndirectionVoxelSize.Size();
446   Объявляет — const FVector3f VolumeSpaceDistanceFieldVoxelSize = IndirectionVoxelSize * LocalToVolumeScale / FVector3f(DistanceField::UniqueDataBrickSize);
447   Объявляет — const float MaxDistanceForEncoding = VolumeSpaceDistanceFieldVoxelSize.Size() * DistanceField::BandSizeInVoxels;
448   Объявляет — const float LocalSpaceTraceDistance = MaxDistanceForEncoding / LocalToVolumeScale;
449   Объявляет — const FVector2f DistanceFieldToVolumeScaleBias(2.0f * MaxDistanceForEncoding, -MaxDistanceForEncoding);
451   Объявляет — TArray<FSparseMeshDistanceFieldAsyncTask> AsyncTasks;
452   Вызывает AsyncTasks.Reserve(IndirectionDimensions.X * IndirectionDimensions.Y * IndirectionDimensions.Z)
454   Цикл — for (int32 ZIndex = 0; ZIndex < IndirectionDimensions.Z; ZIndex++)
456     Цикл — for (int32 YIndex = 0; YIndex < IndirectionDimensions.Y; YIndex++)
458       Цикл — for (int32 XIndex = 0; XIndex < IndirectionDimensions.X; XIndex++)
460         Вызывает AsyncTasks.Emplace( EmbreeScene, &SampleDirections, LocalSpaceTraceDistance, DistanceFieldVolumeBounds, LocalToVolumeScale, DistanceFieldToVolumeScaleBias, FInt32Vector(XIndex, YIndex, ZIndex), IndirectionDimensions, bUsePointQuery)
474   Объявляет — static bool bMultiThreaded = true;
476   Если (bMultiThreaded)
478     Объявляет — EParallelForFlags Flags = EParallelForFlags::BackgroundPriority | EParallelForFlags::Unbalanced;
479     Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto AsyncTimer = DistanceFieldUtilityCookStats::UsageStats.TimeAsyncWait())
479     Операция — ;
480     Вызывает COOK_STAT(AsyncTimer.TrackCyclesOnly())
482     Вызывает ParallelForTemplate( TEXT("GenerateSignedDistanceFieldVolumeData.PF"), AsyncTasks.Num(), 1, [&AsyncTasks](int32 TaskIndex) { AsyncTasks[TaskIndex].DoWork(); }, Flags)
489   Иначе
491     Перебор — for (FSparseMeshDistanceFieldAsyncTask& AsyncTask : AsyncTasks)
493       Вызывает AsyncTask.DoWork()
497   Объявляет — FSparseDistanceFieldMip& OutMip = OutData.Mips[MipIndex];
498   Объявляет — TArray<uint32> IndirectionTable;
499   Вызывает IndirectionTable.Empty(IndirectionDimensions.X * IndirectionDimensions.Y * IndirectionDimensions.Z)
500   Вызывает IndirectionTable.AddUninitialized(IndirectionDimensions.X * IndirectionDimensions.Y * IndirectionDimensions.Z)
502   Цикл — for (int32 i = 0; i < IndirectionTable.Num(); i++)
504     Записывает в IndirectionTable[i] значение DistanceField::InvalidBrickIndex
507   Объявляет — TArray<FSparseMeshDistanceFieldAsyncTask*> ValidBricks;
508   Вызывает ValidBricks.Empty(AsyncTasks.Num())
510   Цикл — for (int32 TaskIndex = 0; TaskIndex < AsyncTasks.Num(); TaskIndex++)
512     Если (AsyncTasks[TaskIndex].BrickMinDistance < MAX_uint8 && AsyncTasks[TaskIndex].BrickMaxDistance > MIN_uint8)
514       Вызывает ValidBricks.Add(&AsyncTasks[TaskIndex])
518   Объявляет — const uint32 NumBricks = ValidBricks.Num();
520   Объявляет — const uint32 BrickSizeBytes = DistanceField::BrickSize * DistanceField::BrickSize * DistanceField::BrickSize * GPixelFormats[DistanceField::DistanceFieldFormat].BlockBytes;
522   Объявляет — TArray<uint8> DistanceFieldBrickData;
523   Вызывает DistanceFieldBrickData.Empty(BrickSizeBytes * NumBricks)
524   Вызывает DistanceFieldBrickData.AddUninitialized(BrickSizeBytes * NumBricks)
526   Цикл — for (int32 BrickIndex = 0; BrickIndex < ValidBricks.Num(); BrickIndex++)
528     Объявляет — const FSparseMeshDistanceFieldAsyncTask& Brick = *ValidBricks[BrickIndex];
529     Объявляет — const int32 IndirectionIndex = ComputeLinearVoxelIndex(Brick.BrickCoordinate, IndirectionDimensions);
530     Записывает в IndirectionTable[IndirectionIndex] значение BrickIndex
532     Вызывает check(BrickSizeBytes == Brick.DistanceFieldVolume.Num() * Brick.DistanceFieldVolume.GetTypeSize())
533     Вызывает FPlatformMemory::Memcpy(&DistanceFieldBrickData[BrickIndex * BrickSizeBytes], Brick.DistanceFieldVolume.GetData(), Brick.DistanceFieldVolume.Num() * Brick.DistanceFieldVolume.GetTypeSize())
536   Объявляет — const int32 IndirectionTableBytes = IndirectionTable.Num() * IndirectionTable.GetTypeSize();
537   Объявляет — const int32 MipDataBytes = IndirectionTableBytes + DistanceFieldBrickData.Num();
539   Если (MipIndex == DistanceField::NumMips - 1)
541     Вызывает OutData.AlwaysLoadedMip.Empty(MipDataBytes)
542     Вызывает OutData.AlwaysLoadedMip.AddUninitialized(MipDataBytes)
544     Вызывает FPlatformMemory::Memcpy(&OutData.AlwaysLoadedMip[0], IndirectionTable.GetData(), IndirectionTableBytes)
546     Если (DistanceFieldBrickData.Num() > 0)
548       Вызывает FPlatformMemory::Memcpy(&OutData.AlwaysLoadedMip[IndirectionTableBytes], DistanceFieldBrickData.GetData(), DistanceFieldBrickData.Num())
551   Иначе
553     Записывает в OutMip.BulkOffset значение StreamableMipData.Num()
554     Вызывает StreamableMipData.AddUninitialized(MipDataBytes)
555     Записывает в OutMip.BulkSize значение StreamableMipData.Num() - OutMip.BulkOffset
556     Вызывает checkf(OutMip.BulkSize > 0, TEXT("BulkSize was 0 for %s with %ux%ux%u indirection"), *MeshName, IndirectionDimensions.X, IndirectionDimensions.Y, IndirectionDimensions.Z)
558     Вызывает FPlatformMemory::Memcpy(&StreamableMipData[OutMip.BulkOffset], IndirectionTable.GetData(), IndirectionTableBytes)
560     Если (DistanceFieldBrickData.Num() > 0)
562       Вызывает FPlatformMemory::Memcpy(&StreamableMipData[OutMip.BulkOffset + IndirectionTableBytes], DistanceFieldBrickData.GetData(), DistanceFieldBrickData.Num())
566   Записывает в OutMip.IndirectionDimensions значение IndirectionDimensions
567   Записывает в OutMip.DistanceFieldToVolumeScaleBias значение DistanceFieldToVolumeScaleBias
568   Записывает в OutMip.NumDistanceFieldBricks значение NumBricks
571   Объявляет — const FVector3f VirtualUVMin = FVector3f(DistanceField::MeshDistanceFieldObjectBorder) / FVector3f(IndirectionDimensions * DistanceField::UniqueDataBrickSize);
572   Объявляет — const FVector3f VirtualUVSize = FVector3f(IndirectionDimensions * DistanceField::UniqueDataBrickSize - FInt32Vector(2 * DistanceField::MeshDistanceFieldObjectBorder)) / FVector3f(IndirectionDimensions * DistanceField::UniqueDataBrickSize);
574   Объявляет — const FVector3f VolumePositionExtent = LocalSpaceMeshBounds.GetExtent() * LocalToVolumeScale;
577   Записывает в OutMip.VolumeToVirtualUVScale значение VirtualUVSize / (2 * VolumePositionExtent)
578   Записывает в OutMip.VolumeToVirtualUVAdd значение VolumePositionExtent * OutMip.VolumeToVirtualUVScale + VirtualUVMin
581 Записывает в OutData.bMostlyTwoSided значение EmbreeScene.bMostlyTwoSided
582 Записывает в OutData.LocalSpaceMeshBounds значение LocalSpaceMeshBounds
584 Вызывает OutData.StreamableMips.Lock(LOCK_READ_WRITE)
585 Объявляет — uint8* Ptr = (uint8*)OutData.StreamableMips.Realloc(StreamableMipData.Num());
586 Вызывает FMemory::Memcpy(Ptr, StreamableMipData.GetData(), StreamableMipData.Num())
587 Вызывает OutData.StreamableMips.Unlock()
588 Вызывает OutData.StreamableMips.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
```

<a id="sym-958127"></a>

## BuildSignedDistanceField::__anon1eab41450202

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 485 · function

```
BuildSignedDistanceField::__anon1eab41450202(int32 TaskIndex)
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [&AsyncTasks]
486 Вызывает AsyncTasks[TaskIndex].DoWork()
```

<a id="sym-958128"></a>

## FMeshUtilities::GenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 591 · function

```
void FMeshUtilities::GenerateSignedDistanceFieldVolumeData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided,class FDistanceFieldVolumeData & OutData)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_EMBREE
```

AST с фрагментами · строки 591–645

```
598 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateSignedDistanceFieldVolumeData)
599 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = DistanceFieldUtilityCookStats::UsageStats.TimeSyncWork())
599 Операция — ;
600 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
602 Если (DistanceFieldResolutionScale > 0)
604   Объявляет — const double StartTime = FPlatformTime::Seconds();
605   Объявляет — const bool bIncludeTranslucentTriangles = false;
607   Объявляет — FEmbreeScene EmbreeScene;
608   Вызывает MeshRepresentation::SetupEmbreeScene(MeshName, bGenerateAsIfTwoSided, EmbreeScene)
611   Если (!EmbreeScene.Scene)
613     Завершает вызов без значения
616   Если (!MeshRepresentation::AddMeshDataToEmbreeScene(EmbreeScene, MeshData, bIncludeTranslucentTriangles))
618     Завершает вызов без значения
621   Вызывает EmbreeScene.Commit()
623   Вызывает BuildSignedDistanceField(MeshName, EmbreeScene, MeshData.Bounds, DistanceFieldResolutionScale, OutData)
625   Вызывает MeshRepresentation::DeleteEmbreeScene(EmbreeScene)
627   Объявляет — const float BuildTime = (float)(FPlatformTime::Seconds() - StartTime);
629   Если (BuildTime > 1.0f)
631     Объявляет — const FInt32Vector Mip0IndirectionDimensions = OutData.Mips[0].IndirectionDimensions;
633     Вызывает UE_LOGF(LogMeshUtilities, Log, "Finished distance field build in %.1fs - %ux%ux%u sparse distance field, %.1fMb total, %.1fMb always loaded, %u%% occupied, %u triangles, %ls", BuildTime, Mip0IndirectionDimensions.X * DistanceField::UniqueDataBrickSize, Mip0IndirectionDimensions.Y * DistanceField::UniqueDataBrickSize, Mip0IndirectionDimensions.Z * DistanceField::UniqueDataBrickSize, (OutData.GetResourceSizeBytes() + OutData.StreamableMips.GetBulkDataSize()) / 1024.0f / 1024.0f, (OutData.AlwaysLoadedMip.GetAllocatedSize()) / 1024.0f / 1024.0f, FMath::RoundToInt(100.0f * OutData.Mips[0].NumDistanceFieldBricks / (float)(Mip0IndirectionDimensions.X * Mip0IndirectionDimensions.Y * Mip0IndirectionDimensions.Z)), EmbreeScene.NumTrianglesTotal, *MeshName)
```

<a id="sym-958129"></a>

## FMeshUtilities::GenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Private/MeshDistanceFieldUtilities.cpp, строка 649 · function

```
void FMeshUtilities::GenerateSignedDistanceFieldVolumeData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided,class FDistanceFieldVolumeData & OutData)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_EMBREE → #else
```

AST · строки 649–660

```
656 Если (DistanceFieldResolutionScale > 0)
658   Вызывает UE_LOGF(LogMeshUtilities, Warning, "Couldn't generate distance field for mesh, platform is missing Embree support.")
```

<a id="sym-958130"></a>

## UniformSampleHemisphere

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 22 · function

```
FVector3f UniformSampleHemisphere(FVector2D Uniforms)
```

AST · строки 22–52

```
24 Записывает в Uniforms значение Uniforms * 2.0f - 1.0f
26 Если (Uniforms == FVector2D::ZeroVector)
28   Возвращает FVector3f::ZeroVector
31 Объявляет — float R;
32 Объявляет — float Theta;
34 Если (FMath::Abs(Uniforms.X) > FMath::Abs(Uniforms.Y))
36   Записывает в R значение Uniforms.X
37   Записывает в Theta значение (float)PI / 4 * (Uniforms.Y / Uniforms.X)
39 Иначе
41   Записывает в R значение Uniforms.Y
42   Записывает в Theta значение (float)PI / 2 - (float)PI / 4 * (Uniforms.X / Uniforms.Y)
46 Объявляет — const float U = R * FMath::Cos(Theta);
47 Объявляет — const float V = R * FMath::Sin(Theta);
48 Объявляет — const float R2 = R * R;
51 Возвращает FVector3f(U * FMath::Sqrt(2 - R2), V * FMath::Sqrt(2 - R2), 1.0f - R2)
```

<a id="sym-958131"></a>

## MeshUtilities::GenerateStratifiedUniformHemisphereSamples

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 54 · function

```
void MeshUtilities::GenerateStratifiedUniformHemisphereSamples(int32 NumSamples,FRandomStream & RandomStream,TArray<FVector3f> & Samples)
```

AST · строки 54–76

```
56 Объявляет — const int32 NumSamplesDim = FMath::TruncToInt(FMath::Sqrt((float)NumSamples));
58 Вызывает Samples.Empty(NumSamplesDim * NumSamplesDim)
60 Цикл — for (int32 IndexX = 0; IndexX < NumSamplesDim; IndexX++)
62   Цикл — for (int32 IndexY = 0; IndexY < NumSamplesDim; IndexY++)
64     Объявляет — const float U1 = RandomStream.GetFraction();
65     Объявляет — const float U2 = RandomStream.GetFraction();
67     Объявляет — const float Fraction1 = (IndexX + U1) / (float)NumSamplesDim;
68     Объявляет — const float Fraction2 = (IndexY + U2) / (float)NumSamplesDim;
70     Объявляет — FVector3f Tmp = UniformSampleHemisphere(FVector2D(Fraction1, Fraction2));
73     Вызывает Samples.Add(FVector3f(Tmp))
```

<a id="sym-958132"></a>

## EmbreeFilterFunc

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 79 · function

```
void EmbreeFilterFunc(const struct RTCFilterFunctionNArguments * args)
```

AST · строки 79–97

```
81 Объявляет — const FEmbreeGeometryAsset* GeometryAsset = (const FEmbreeGeometryAsset*)args->geometryUserPtr;
82 Объявляет — FEmbreeTriangleDesc Desc = GeometryAsset->TriangleDescs[RTCHitN_primID(args->hit, 1, 0)];
84 Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
85   Объявляет — FEmbreeRayQueryContext& EmbreeContext = *static_cast<FEmbreeRayQueryContext*>(args->context);
86   Ветка препроцессора — #else
87     Объявляет — FEmbreeIntersectionContext& EmbreeContext = *static_cast<FEmbreeIntersectionContext*>(args->context);
89 Записывает в EmbreeContext.ElementIndex значение Desc.ElementIndex
91 Объявляет — const RTCHit& EmbreeHit = *(RTCHit*)args->hit;
92 Если (EmbreeContext.SkipPrimId != RTC_INVALID_GEOMETRY_ID && EmbreeContext.SkipPrimId == EmbreeHit.primID)
95   Записывает в args->valid[0] значение 0
```

<a id="sym-958133"></a>

## EmbreeErrorFunc

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 99 · function

```
void EmbreeErrorFunc(void * userPtr,RTCError code,const char * str)
```

AST · строки 99–112

```
101 Объявляет — FString ErrorString;
102 Объявляет — TArray<TCHAR, FString::AllocatorType>& ErrorStringArray = ErrorString.GetCharArray();
103 Вызывает ErrorStringArray.Empty()
105 Объявляет — int32 StrLen = FCStringAnsi::Strlen(str);
106 Объявляет — int32 Length = FUTF8ToTCHAR_Convert::ConvertedLength(str, StrLen);
107 Вызывает ErrorStringArray.AddUninitialized(Length + 1)
108 Вызывает FUTF8ToTCHAR_Convert::Convert(ErrorStringArray.GetData(), ErrorStringArray.Num(), reinterpret_cast<const ANSICHAR*>(str), StrLen)
109 Записывает в ErrorStringArray[Length] значение TEXT('\0')
111 Вызывает UE_LOGF(LogMeshUtilities, Error, "Embree error: %ls Code=%u", *ErrorString, (uint32)code)
```

<a id="sym-958134"></a>

## LLM_DEFINE_TAG

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 114 · prototype

```
LLM_DEFINE_TAG(Embree)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-958135"></a>

## EmbreeMemoryMonitor

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 117 · function

```
bool EmbreeMemoryMonitor(void * userPtr,ssize_t bytes,bool post)
```

AST · строки 117–123

```
119 Вызывает LLM_SCOPE_BYTAG(Embree)
120 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Default, static_cast<int64>(bytes)))
122 Возвращает true
```

<a id="sym-958136"></a>

## MeshRepresentation::MemoryEstimateForEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 126 · function

```
int64_t MeshRepresentation::MemoryEstimateForEmbreeScene(uint64_t IndexCount)
```

AST · строки 126–138

```
128 Ветка препроцессора — #if USE_EMBREE
130   Объявляет — const int64_t EmbreeDeviceUsage = 1024 * 1024 * 16;
134   Возвращает (CVarMemoryEstimateFactor.GetValueOnAnyThread() * IndexCount) + (1024 * 1024) + EmbreeDeviceUsage
135   Ветка препроцессора — #else
136     Возвращает 0
```

<a id="sym-958137"></a>

## MeshRepresentation::SetupEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 140 · function

```
void MeshRepresentation::SetupEmbreeScene(FString MeshName,bool bGenerateAsIfTwoSided,FEmbreeScene & OutEmbreeScene)
```

AST · строки 140–178

```
142 Записывает в OutEmbreeScene.MeshName значение MeshName
143 Записывает в OutEmbreeScene.bGenerateAsIfTwoSided значение bGenerateAsIfTwoSided
145 Ветка препроцессора — #if USE_EMBREE
146   Записывает в OutEmbreeScene.Device значение rtcNewDevice(nullptr)
147   Вызывает rtcSetDeviceErrorFunction(OutEmbreeScene.Device, EmbreeErrorFunc, nullptr)
148   Вызывает LLM_IF_ENABLED(rtcSetDeviceMemoryMonitorFunction(OutEmbreeScene.Device, EmbreeMemoryMonitor, &OutEmbreeScene))
150   Объявляет — RTCError ReturnErrorNewDevice = rtcGetDeviceError(OutEmbreeScene.Device);
151   Если (ReturnErrorNewDevice == RTC_ERROR_OUT_OF_MEMORY)
153     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to created Embree device for %ls (OUT_OF_MEMORY).", *MeshName)
154     Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
156   Если (ReturnErrorNewDevice != RTC_ERROR_NONE)
158     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to created Embree device for %ls. Code: %d", *MeshName, (int32)ReturnErrorNewDevice)
159     Завершает вызов без значения
162   Записывает в OutEmbreeScene.Scene значение rtcNewScene(OutEmbreeScene.Device)
163   Вызывает rtcSetSceneFlags(OutEmbreeScene.Scene, RTC_SCENE_FLAG_NONE)
165   Объявляет — RTCError ReturnErrorNewScene = rtcGetDeviceError(OutEmbreeScene.Device);
166   Если (ReturnErrorNewScene == RTC_ERROR_OUT_OF_MEMORY)
168     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to created Embree scene for %ls (OUT_OF_MEMORY).", *MeshName)
169     Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
171   Если (ReturnErrorNewScene != RTC_ERROR_NONE)
173     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to created Embree scene for %ls. Code: %d", *MeshName, (int32)ReturnErrorNewScene)
174     Вызывает rtcReleaseDevice(OutEmbreeScene.Device)
175     Завершает вызов без значения
```

<a id="sym-958138"></a>

## MeshRepresentation::DeleteEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 180 · function

```
void MeshRepresentation::DeleteEmbreeScene(FEmbreeScene & EmbreeScene)
```

AST · строки 180–196

```
182 Ветка препроцессора — #if USE_EMBREE
183   Перебор — for (FEmbreeGeometryAsset& Asset : EmbreeScene.GeometryAssets)
185     Если (Asset.Scene != nullptr)
187       Вызывает rtcReleaseScene(Asset.Scene)
191   Вызывает rtcReleaseScene(EmbreeScene.Scene)
192   Вызывает rtcReleaseDevice(EmbreeScene.Device)
195 Записывает в EmbreeScene значение FEmbreeScene()
```

<a id="sym-958139"></a>

## MeshRepresentation::AddMeshDataToEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 198 · function

```
bool MeshRepresentation::AddMeshDataToEmbreeScene(FEmbreeScene & EmbreeScene,const FMeshDataForDerivedDataTask & MeshData,bool bIncludeTranslucentTriangles)
```

AST · строки 198–238

```
200 Если ((MeshData.SourceMeshData == nullptr || !MeshData.SourceMeshData->IsValid()) && MeshData.LODModel == nullptr)
202   Вызывает UE_LOGF(LogMeshUtilities, Warning, "Provided MeshData for %ls doesn't contain any data.", *EmbreeScene.MeshName)
203   Возвращает false
206 Объявляет — const FEmbreeGeometryAsset* GeometryAsset = EmbreeScene.AddGeometryAsset(MeshData.SourceMeshData, MeshData.LODModel, MeshData.SectionData, bIncludeTranslucentTriangles, false);
208 Объявляет — const FEmbreeGeometry* Geometry = EmbreeScene.AddGeometry(GeometryAsset);
210 Объявляет — TArray<const FEmbreeGeometryAsset*> PartGeometryAssets;
211 Вызывает PartGeometryAssets.Reserve(MeshData.Parts.Num())
213 Перебор — for (const FSignedDistanceFieldBuildPartData& Part : MeshData.Parts)
215   Если (Part.SourceMeshData.IsValid())
217     Вызывает PartGeometryAssets.Add(EmbreeScene.AddGeometryAsset(&Part.SourceMeshData, nullptr, Part.SectionData, bIncludeTranslucentTriangles, true))
219   Иначе
221     Вызывает PartGeometryAssets.Add(nullptr)
225 Перебор — for (const FNaniteAssemblyNode& Node : MeshData.Nodes)
227   Если (PartGeometryAssets[Node.PartIndex] != nullptr)
229     Объявляет — const FEmbreeGeometry* PartGeometryInstance = EmbreeScene.AddGeometryInstance(PartGeometryAssets[Node.PartIndex], Node.Transform.ToMatrixWithScale());
231   Иначе
233     Вызывает UE_LOGF(LogStaticMesh, Warning, "Nanite Assembly node ignored because corresponding part doesn't have a valid representation. See previous line(s) for details.")
237 Возвращает true
```

<a id="sym-958140"></a>

## FEmbreeScene::AddGeometryAsset

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 240 · function

```
const FEmbreeGeometryAsset * FEmbreeScene::AddGeometryAsset(const FSourceMeshDataForDerivedDataTask * SourceMeshData,const FStaticMeshLODResources * LODModel,TConstArrayView<FSignedDistanceFieldBuildSectionData> SectionData,bool bIncludeTranslucentTriangles,bool bInstantiable)
```

AST · строки 240–472

```
247 Вызывает check((SourceMeshData != nullptr && SourceMeshData->IsValid()) || (LODModel != nullptr))
249 Ветка препроцессора — #if USE_EMBREE
250   Объявляет — const uint32 NumVertices = (SourceMeshData && SourceMeshData->IsValid()) ? SourceMeshData->GetNumVertices() : LODModel->VertexBuffers.PositionVertexBuffer.GetNumVertices();
251   Объявляет — const uint32 NumIndices = (SourceMeshData && SourceMeshData->IsValid()) ? SourceMeshData->GetNumIndices() : LODModel->IndexBuffer.GetNumIndices();
252   Объявляет — const int32 NumTriangles = NumIndices / 3;
254   Объявляет — const FStaticMeshSectionArray& Sections = (SourceMeshData && SourceMeshData->IsValid()) ? SourceMeshData->Sections : LODModel->Sections;
256   Объявляет — TArray<int32> FilteredTriangles;
257   Вызывает FilteredTriangles.Empty(NumTriangles)
260   Объявляет — bool bWarnOnceSectionData = false;
262   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
264     Объявляет — FVector3f V0, V1, V2;
266     Если (SourceMeshData && SourceMeshData->IsValid())
268       Объявляет — const uint32 I0 = SourceMeshData->TriangleIndices[TriangleIndex * 3 + 0];
269       Объявляет — const uint32 I1 = SourceMeshData->TriangleIndices[TriangleIndex * 3 + 1];
270       Объявляет — const uint32 I2 = SourceMeshData->TriangleIndices[TriangleIndex * 3 + 2];
272       Записывает в V0 значение SourceMeshData->VertexPositions[I0]
273       Записывает в V1 значение SourceMeshData->VertexPositions[I1]
274       Записывает в V2 значение SourceMeshData->VertexPositions[I2]
276     Иначе
278       Объявляет — const FIndexArrayView Indices = LODModel->IndexBuffer.GetArrayView();
279       Объявляет — const uint32 I0 = Indices[TriangleIndex * 3 + 0];
280       Объявляет — const uint32 I1 = Indices[TriangleIndex * 3 + 1];
281       Объявляет — const uint32 I2 = Indices[TriangleIndex * 3 + 2];
283       Записывает в V0 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I0)
284       Записывает в V1 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I1)
285       Записывает в V2 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I2)
288     Объявляет — const FVector3f TriangleNormal = ((V1 - V2) ^ (V0 - V2));
289     Объявляет — const bool bDegenerateTriangle = TriangleNormal.SizeSquared() < SMALL_NUMBER;
290     Если (!bDegenerateTriangle)
292       Объявляет — bool bIncludeTriangle = false;
294       Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
296         Объявляет — const FStaticMeshSection& Section = Sections[SectionIndex];
298         Если ((uint32)(TriangleIndex * 3) >= Section.FirstIndex && (uint32)(TriangleIndex * 3) < Section.FirstIndex + Section.NumTriangles * 3)
300           Если (SectionData.IsValidIndex(SectionIndex))
302             Объявляет — const bool bIsOpaqueOrMasked = !IsTranslucentBlendMode(SectionData[SectionIndex].BlendMode);
303             Записывает в bIncludeTriangle значение (bIsOpaqueOrMasked || bIncludeTranslucentTriangles) && SectionData[SectionIndex].bAffectDistanceFieldLighting
305           Иначе
305             Если (bWarnOnceSectionData)
307               Вызывает UE_LOGF(LogMeshUtilities, Warning, "Missing section data for %ls, section = %d.", *MeshName, SectionIndex)
308               Записывает в bWarnOnceSectionData значение false
311           Выходит из ближайшего цикла или switch — break;
315       Если (bIncludeTriangle)
317         Вызывает FilteredTriangles.Add(TriangleIndex)
322   Объявляет — FEmbreeGeometryAsset& GeometryAsset = *new FEmbreeGeometryAsset;
324   Объявляет — const int32 NumBufferVerts = 1;
326   Вызывает GeometryAsset.VertexArray.Empty(NumVertices + NumBufferVerts)
327   Вызывает GeometryAsset.VertexArray.AddUninitialized(NumVertices + NumBufferVerts)
329   Объявляет — const int32 NumFilteredIndices = FilteredTriangles.Num() * 3;
331   Вызывает GeometryAsset.IndexArray.Empty(NumFilteredIndices)
332   Вызывает GeometryAsset.IndexArray.AddUninitialized(NumFilteredIndices)
334   Вызывает GeometryAsset.TriangleDescs.Empty(FilteredTriangles.Num())
336   Объявляет — FVector3f* EmbreeVertices = GeometryAsset.VertexArray.GetData();
337   Объявляет — uint32* EmbreeIndices = GeometryAsset.IndexArray.GetData();
339   Цикл — for (int32 FilteredTriangleIndex = 0; FilteredTriangleIndex < FilteredTriangles.Num(); FilteredTriangleIndex++)
341     Объявляет — uint32 I0, I1, I2;
342     Объявляет — FVector3f V0, V1, V2;
344     Объявляет — const int32 TriangleIndex = FilteredTriangles[FilteredTriangleIndex];
345     Если (SourceMeshData && SourceMeshData->IsValid())
347       Записывает в I0 значение SourceMeshData->TriangleIndices[TriangleIndex * 3 + 0]
348       Записывает в I1 значение SourceMeshData->TriangleIndices[TriangleIndex * 3 + 1]
349       Записывает в I2 значение SourceMeshData->TriangleIndices[TriangleIndex * 3 + 2]
351       Записывает в V0 значение SourceMeshData->VertexPositions[I0]
352       Записывает в V1 значение SourceMeshData->VertexPositions[I1]
353       Записывает в V2 значение SourceMeshData->VertexPositions[I2]
355     Иначе
357       Объявляет — const FIndexArrayView Indices = LODModel->IndexBuffer.GetArrayView();
358       Записывает в I0 значение Indices[TriangleIndex * 3 + 0]
359       Записывает в I1 значение Indices[TriangleIndex * 3 + 1]
360       Записывает в I2 значение Indices[TriangleIndex * 3 + 2]
362       Записывает в V0 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I0)
363       Записывает в V1 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I1)
364       Записывает в V2 значение LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(I2)
367     Объявляет — bool bTriangleIsTwoSided = false;
369     Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
371       Объявляет — const FStaticMeshSection& Section = Sections[SectionIndex];
373       Если ((uint32)(TriangleIndex * 3) >= Section.FirstIndex && (uint32)(TriangleIndex * 3) < Section.FirstIndex + Section.NumTriangles * 3)
375         Если (SectionData.IsValidIndex(SectionIndex))
377           Записывает в bTriangleIsTwoSided значение SectionData[SectionIndex].bTwoSided
379         Иначе
379           Если (bWarnOnceSectionData)
381             Вызывает UE_LOGF(LogMeshUtilities, Warning, "Missing section data for %ls, section = %d.", *MeshName, SectionIndex)
382             Записывает в bWarnOnceSectionData значение false
385         Выходит из ближайшего цикла или switch — break;
390     Записывает в EmbreeIndices[FilteredTriangleIndex * 3 + 0] значение I0
391     Записывает в EmbreeIndices[FilteredTriangleIndex * 3 + 1] значение I1
392     Записывает в EmbreeIndices[FilteredTriangleIndex * 3 + 2] значение I2
394     Записывает в EmbreeVertices[I0] значение V0
395     Записывает в EmbreeVertices[I1] значение V1
396     Записывает в EmbreeVertices[I2] значение V2
398     Объявляет — FEmbreeTriangleDesc Desc;
400     Записывает в Desc.ElementIndex значение bGenerateAsIfTwoSided || bTriangleIsTwoSided ? 1 : 0
401     Вызывает GeometryAsset.TriangleDescs.Add(Desc)
406   Записывает в GeometryAsset.NumVertices значение NumVertices
407   Записывает в GeometryAsset.NumTriangles значение FilteredTriangles.Num()
409   Записывает в GeometryAsset.SectionNumTriangles значение 0
410   Записывает в GeometryAsset.SectionNumTwoSidedTriangles значение 0
412   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
414     Объявляет — const FStaticMeshSection& Section = Sections[SectionIndex];
416     Если (SectionData.IsValidIndex(SectionIndex))
418       Обновляет GeometryAsset.SectionNumTriangles операцией += с Section.NumTriangles
420       Если (SectionData[SectionIndex].bTwoSided)
422         Обновляет GeometryAsset.SectionNumTwoSidedTriangles операцией += с Section.NumTriangles
425     Иначе
425       Если (bWarnOnceSectionData)
427         Вызывает UE_LOGF(LogMeshUtilities, Warning, "Missing section data for %ls, section = %d.", *MeshName, SectionIndex)
428         Записывает в bWarnOnceSectionData значение false
433   Если (bInstantiable)
435     Объявляет — RTCGeometry ImplGeometry = rtcNewGeometry(Device, RTC_GEOMETRY_TYPE_TRIANGLE);
437     Вызывает rtcSetSharedGeometryBuffer(ImplGeometry, RTC_BUFFER_TYPE_VERTEX, 0, RTC_FORMAT_FLOAT3, EmbreeVertices, 0, sizeof(FVector3f), GeometryAsset.NumVertices)
438     Вызывает rtcSetSharedGeometryBuffer(ImplGeometry, RTC_BUFFER_TYPE_INDEX, 0, RTC_FORMAT_UINT3, EmbreeIndices, 0, sizeof(uint32) * 3, GeometryAsset.NumTriangles)
440     Вызывает rtcSetGeometryUserData(ImplGeometry, &GeometryAsset)
441     Вызывает rtcSetGeometryIntersectFilterFunction(ImplGeometry, EmbreeFilterFunc)
443     Вызывает rtcCommitGeometry(ImplGeometry)
445     Записывает в GeometryAsset.Scene значение rtcNewScene(Device)
447     Вызывает rtcAttachGeometry(GeometryAsset.Scene, ImplGeometry)
448     Вызывает rtcReleaseGeometry(ImplGeometry)
450     Вызывает rtcCommitScene(GeometryAsset.Scene)
452     Объявляет — RTCError ReturnError = rtcGetDeviceError(Device);
453     Если (ReturnError == RTC_ERROR_OUT_OF_MEMORY)
455       Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to create instantiable Embree geometry for %ls (OUT_OF_MEMORY).", *MeshName)
456       Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
459     Если (ReturnError != RTC_ERROR_NONE)
461       Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to create instantiable Embree geometry for %ls. Code: %d", *MeshName, (int32)ReturnError)
462       Возвращает nullptr
466   Вызывает GeometryAssets.Add(&GeometryAsset)
468   Возвращает &GeometryAsset
469   Ветка препроцессора — #else
470     Возвращает nullptr
```

<a id="sym-958141"></a>

## FEmbreeScene::AddGeometry

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 474 · function

```
const FEmbreeGeometry * FEmbreeScene::AddGeometry(const FEmbreeGeometryAsset * GeometryAsset)
```

AST · строки 474–516

```
476 Ветка препроцессора — #if USE_EMBREE
477   Объявляет — const FVector3f* VerticesData = GeometryAsset->VertexArray.GetData();
478   Объявляет — const uint32* IndicesData = GeometryAsset->IndexArray.GetData();
480   Объявляет — RTCGeometry ImplGeometry = rtcNewGeometry(Device, RTC_GEOMETRY_TYPE_TRIANGLE);
482   Вызывает rtcSetSharedGeometryBuffer(ImplGeometry, RTC_BUFFER_TYPE_VERTEX, 0, RTC_FORMAT_FLOAT3, VerticesData, 0, sizeof(FVector3f), GeometryAsset->NumVertices)
483   Вызывает rtcSetSharedGeometryBuffer(ImplGeometry, RTC_BUFFER_TYPE_INDEX, 0, RTC_FORMAT_UINT3, IndicesData, 0, sizeof(uint32) * 3, GeometryAsset->NumTriangles)
485   Вызывает rtcSetGeometryUserData(ImplGeometry, (void*)GeometryAsset)
486   Вызывает rtcSetGeometryIntersectFilterFunction(ImplGeometry, EmbreeFilterFunc)
488   Вызывает rtcCommitGeometry(ImplGeometry)
490   Объявляет — uint32 GeometryId = rtcAttachGeometry(Scene, ImplGeometry);
491   Вызывает rtcReleaseGeometry(ImplGeometry)
493   Объявляет — RTCError ReturnError = rtcGetDeviceError(Device);
494   Если (ReturnError == RTC_ERROR_OUT_OF_MEMORY)
496     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to add geometry to Embree scene for %ls (OUT_OF_MEMORY).", *MeshName)
497     Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
500   Если (ReturnError != RTC_ERROR_NONE)
502     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to add geometry to Embree scene for %ls. Code: %d", *MeshName, (int32)ReturnError)
503     Возвращает nullptr
506   Объявляет — FEmbreeGeometry& Geometry = *new FEmbreeGeometry;
507   Записывает в Geometry.Asset значение GeometryAsset
508   Записывает в Geometry.GeometryId значение GeometryId
510   Вызывает Geometries.Add(&Geometry)
512   Возвращает &Geometry
513   Ветка препроцессора — #else
514     Возвращает nullptr
```

<a id="sym-958142"></a>

## FEmbreeScene::AddGeometryInstance

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 518 · function

```
const FEmbreeGeometry * FEmbreeScene::AddGeometryInstance(const FEmbreeGeometryAsset * GeometryAsset,const FMatrix44f & Transform)
```

AST · строки 518–554

```
520 Ветка препроцессора — #if USE_EMBREE
522   Объявляет — RTCGeometry ImplGeometry = rtcNewGeometry(Device, RTC_GEOMETRY_TYPE_INSTANCE);
524   Вызывает rtcSetGeometryInstancedScene(ImplGeometry, GeometryAsset->Scene)
525   Вызывает rtcSetGeometryTransform(ImplGeometry, 0, RTC_FORMAT_FLOAT4X4_COLUMN_MAJOR, (const float*)Transform.M)
526   Вызывает rtcCommitGeometry(ImplGeometry)
528   Объявляет — uint32 GeometryId = rtcAttachGeometry(Scene, ImplGeometry);
529   Вызывает rtcReleaseGeometry(ImplGeometry)
531   Объявляет — RTCError ReturnError = rtcGetDeviceError(Device);
532   Если (ReturnError == RTC_ERROR_OUT_OF_MEMORY)
534     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to add geometry instance to Embree scene for %ls (OUT_OF_MEMORY).", *MeshName)
535     Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
538   Если (ReturnError != RTC_ERROR_NONE)
540     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to add geometry instance to Embree scene for %ls. Code: %d", *MeshName, (int32)ReturnError)
541     Возвращает nullptr
544   Объявляет — FEmbreeGeometry& Geometry = *new FEmbreeGeometry;
545   Записывает в Geometry.Asset значение GeometryAsset
546   Записывает в Geometry.GeometryId значение GeometryId
548   Вызывает Geometries.Add(&Geometry)
550   Возвращает &Geometry
551   Ветка препроцессора — #else
552     Возвращает nullptr
```

<a id="sym-958143"></a>

## FEmbreeScene::Commit

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.cpp, строка 556 · function

```
void FEmbreeScene::Commit()
```

AST · строки 556–589

```
558 Ветка препроцессора — #if USE_EMBREE
560   Записывает в NumTrianglesTotal значение 0
562   Объявляет — uint32 SectionNumTwoSidedTriangles = 0;
563   Объявляет — uint32 SectionNumTriangles = 0;
565   Перебор — for (FEmbreeGeometry& Geometry : Geometries)
567     Обновляет NumTrianglesTotal операцией += с Geometry.Asset->NumTriangles
569     Обновляет SectionNumTwoSidedTriangles операцией += с Geometry.Asset->SectionNumTwoSidedTriangles
570     Обновляет SectionNumTriangles операцией += с Geometry.Asset->SectionNumTriangles
573   Записывает в bMostlyTwoSided значение SectionNumTwoSidedTriangles * 4 >= SectionNumTriangles || bGenerateAsIfTwoSided
575   Вызывает rtcCommitScene(Scene)
577   Объявляет — RTCError ReturnError = rtcGetDeviceError(Device);
578   Если (ReturnError == RTC_ERROR_OUT_OF_MEMORY)
580     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to commit Embree scene for %ls (OUT_OF_MEMORY).", *MeshName)
581     Вызывает FPlatformMemory::OnOutOfMemory(0, 16)
583   Если (ReturnError != RTC_ERROR_NONE)
585     Вызывает UE_LOGF(LogMeshUtilities, Warning, "Failed to commit Embree scene for %ls. Code: %d", *MeshName, (int32)ReturnError)
586     Завершает вызов без значения
```

<a id="sym-958144"></a>

## FEmbreeTriangleDesc::IsTwoSided

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 28 · function

```
bool FEmbreeTriangleDesc::IsTwoSided() const
```

Результат определяет оператор == для левого операнда ElementIndex и правого операнда 1.

AST · строки 28–32

```
31 Возвращает ElementIndex == 1
```

<a id="sym-958145"></a>

## FEmbreeScene::AddGeometryAsset

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 60 · prototype

```
const FEmbreeGeometryAsset * FEmbreeScene::AddGeometryAsset(const FSourceMeshDataForDerivedDataTask * SourceMeshData,const FStaticMeshLODResources * LODModel,TConstArrayView<FSignedDistanceFieldBuildSectionData> SectionData,bool bIncludeTranslucentTriangles,bool bInstantiable)
```

[Разбор связанной реализации](symbols-0959.md#sym-958140)

<a id="sym-958146"></a>

## FEmbreeScene::AddGeometry

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 67 · prototype

```
const FEmbreeGeometry * FEmbreeScene::AddGeometry(const FEmbreeGeometryAsset * GeometryAsset)
```

[Разбор связанной реализации](symbols-0959.md#sym-958141)

<a id="sym-958147"></a>

## FEmbreeScene::AddGeometryInstance

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 69 · prototype

```
const FEmbreeGeometry * FEmbreeScene::AddGeometryInstance(const FEmbreeGeometryAsset * GeometryAsset,const FMatrix44f & Transform)
```

[Разбор связанной реализации](symbols-0959.md#sym-958142)

<a id="sym-958148"></a>

## FEmbreeScene::Commit

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 71 · prototype

```
void FEmbreeScene::Commit()
```

[Разбор связанной реализации](symbols-0959.md#sym-958143)

<a id="sym-958149"></a>

## FEmbreeRay::FEmbreeRay

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 89 · function

```
FEmbreeRay::FEmbreeRay()
```

AST · строки 89–98

```
89 Инициализирует — : ElementIndex(-1)
92 Записывает в hit.u значение hit.v = 0
93 Записывает в ray.time значение 0
94 Записывает в ray.mask значение 0xFFFFFFFF
95 Записывает в hit.geomID значение RTC_INVALID_GEOMETRY_ID
96 Записывает в hit.instID[0] значение RTC_INVALID_GEOMETRY_ID
97 Записывает в hit.primID значение RTC_INVALID_GEOMETRY_ID
```

<a id="sym-958150"></a>

## FEmbreeRay::GetHitNormal

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 100 · function

```
FVector3f FEmbreeRay::GetHitNormal() const
```

AST · строки 100–103

```
102 Возвращает FVector3f(-hit.Ng_x, -hit.Ng_y, -hit.Ng_z).GetSafeNormal()
```

<a id="sym-958151"></a>

## FEmbreeRay::IsHitTwoSided

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 105 · function

```
bool FEmbreeRay::IsHitTwoSided() const
```

Результат определяет оператор == для левого операнда ElementIndex и правого операнда 1.

AST · строки 105–109

```
108 Возвращает ElementIndex == 1
```

<a id="sym-958152"></a>

## FEmbreeRayQueryContext::FEmbreeRayQueryContext

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 118 · function

```
FEmbreeRayQueryContext::FEmbreeRayQueryContext()
```

AST · строки 118–120

```
118 Инициализирует — : ElementIndex(-1)
120 Пустое тело функции.
```

<a id="sym-958153"></a>

## FEmbreeRayQueryContext::IsHitTwoSided

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 129 · function

```
bool FEmbreeRayQueryContext::IsHitTwoSided() const
```

Результат определяет оператор == для левого операнда ElementIndex и правого операнда 1.

AST · строки 129–133

```
132 Возвращает ElementIndex == 1
```

<a id="sym-958154"></a>

## MeshRepresentation::SetupEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 147 · prototype

```
void MeshRepresentation::SetupEmbreeScene(FString MeshName,bool bGenerateAsIfTwoSided,FEmbreeScene & OutEmbreeScene)
```

[Разбор связанной реализации](symbols-0959.md#sym-958137)

<a id="sym-958155"></a>

## MeshRepresentation::DeleteEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 149 · prototype

```
void MeshRepresentation::DeleteEmbreeScene(FEmbreeScene & EmbreeScene)
```

[Разбор связанной реализации](symbols-0959.md#sym-958138)

<a id="sym-958156"></a>

## MeshRepresentation::MemoryEstimateForEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 151 · prototype

```
int64_t MeshRepresentation::MemoryEstimateForEmbreeScene(uint64_t IndexCount)
```

[Разбор связанной реализации](symbols-0959.md#sym-958136)

<a id="sym-958157"></a>

## MeshRepresentation::AddMeshDataToEmbreeScene

Source/Developer/MeshUtilities/Private/MeshRepresentationCommon.h, строка 153 · prototype

```
bool MeshRepresentation::AddMeshDataToEmbreeScene(FEmbreeScene & EmbreeScene,const FMeshDataForDerivedDataTask & MeshData,bool bIncludeTranslucentTriangles)
```

[Разбор связанной реализации](symbols-0959.md#sym-958139)

<a id="sym-958158"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 131 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshUtilities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-958159"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 144 · prototype

```
IMPLEMENT_MODULE(FMeshUtilities,MeshUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-958160"></a>

## FMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 146 · function

```
void FMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint16> & Indices)
```

Передаёт управление BuildOptimizationThirdParty::CacheOptimizeIndexBuffer с аргументами Indices. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-958161"></a>

## FMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 151 · function

```
void FMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint32> & Indices)
```

Передаёт управление BuildOptimizationThirdParty::CacheOptimizeIndexBuffer с аргументами Indices. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-958162"></a>

## FMeshUtilities::BuildSkeletalAdjacencyIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 156 · function

```
void FMeshUtilities::BuildSkeletalAdjacencyIndexBuffer(const TArray<FSoftSkinVertex> & VertexBuffer,const uint32 TexCoordCount,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

Передаёт управление BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer с аргументами VertexBuffer, TexCoordCount, Indices, OutPnAenIndices. Сам вызов записан как отдельная инструкция.

AST · строки 156–164

```
163 Вызывает BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer(VertexBuffer, TexCoordCount, Indices, OutPnAenIndices)
```

<a id="sym-958163"></a>

## CalculateTriangleTangentInternal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 166 · function

```
void CalculateTriangleTangentInternal(const FVector3f & VertexPosA,const FVector2f & VertexUVA,const FVector3f & VertexPosB,const FVector2f & VertexUVB,const FVector3f & VertexPosC,const FVector2f & VertexUVC,TArray<FVector3f> & OutTangents,float CompareThreshold)
```

AST · строки 166–255

```
172 Вызывает OutTangents.Reset(3)
173 Вызывает OutTangents.AddZeroed(3)
174 Объявляет — const FVector3f Positions[3] = { VertexPosA, VertexPosB, VertexPosC };
175 Объявляет — const FVector3f Normal = ((Positions[1] - Positions[2]) ^ (Positions[0] - Positions[2])).GetSafeNormal(CompareThreshold);
177 Если (!Normal.IsNearlyZero(FLT_MIN))
179   Объявляет — FMatrix44f ParameterToLocal( FPlane4f(Positions[1].X - Positions[0].X, Positions[1].Y - Positions[0].Y, Positions[1].Z - Positions[0].Z, 0), FPlane4f(Positions[2].X - Positions[0].X, Positions[2].Y - Positions[0].Y, Positions[2].Z - Positions[0].Z, 0), FPlane4f(Positions[0].X, Positions[0].Y, Positions[0].Z, 0), FPlane4f(0, 0, 0, 1) );
186   Объявляет — const FVector2f T1 = VertexUVA;
187   Объявляет — const FVector2f T2 = VertexUVB;
188   Объявляет — const FVector2f T3 = VertexUVC;
190   Объявляет — FMatrix44f ParameterToTexture( FPlane4f(T2.X - T1.X, T2.Y - T1.Y, 0, 0), FPlane4f(T3.X - T1.X, T3.Y - T1.Y, 0, 0), FPlane4f(T1.X, T1.Y, 1, 0), FPlane4f(0, 0, 0, 1) );
197   Если (!FMath::IsNearlyZero(ParameterToTexture.Determinant()))
200     Объявляет — const FMatrix44f TextureToLocal = ParameterToTexture.Inverse() * ParameterToLocal;
202     Записывает в OutTangents[0] значение (TextureToLocal.TransformVector(FVector3f(1, 0, 0)).GetSafeNormal())
203     Записывает в OutTangents[1] значение (TextureToLocal.TransformVector(FVector3f(0, 1, 0)).GetSafeNormal())
205   Иначе
209     Если (Normal.Z < 0.0f)
211       Объявляет — const float A = 1.0f / (1.0f - Normal.Z);
212       Объявляет — const float B = Normal.X * Normal.Y * A;
214       Записывает в OutTangents[0] значение FVector3f(1.0f - Normal.X * Normal.X * A, -B, Normal.X)
215       Записывает в OutTangents[1] значение FVector3f(B, Normal.Y * Normal.Y * A - 1.0f, -Normal.Y)
217     Иначе
219       Объявляет — const float A = 1.0f / (1.0f + Normal.Z);
220       Объявляет — const float B = -Normal.X * Normal.Y * A;
222       Записывает в OutTangents[0] значение FVector3f(1.0f - Normal.X * Normal.X * A, B, -Normal.X)
223       Записывает в OutTangents[1] значение FVector3f(B, 1.0f - Normal.Y * Normal.Y * A, -Normal.Y)
227   Записывает в OutTangents[2] значение (Normal)
229   Вызывает FVector3f::CreateOrthonormalBasis( OutTangents[0], OutTangents[1], OutTangents[2] )
235   Если (OutTangents[0].IsNearlyZero() || OutTangents[0].ContainsNaN() || OutTangents[1].IsNearlyZero() || OutTangents[1].ContainsNaN())
238     Записывает в OutTangents[0] значение FVector3f::ZeroVector
239     Записывает в OutTangents[1] значение FVector3f::ZeroVector
242   Если (OutTangents[2].IsNearlyZero() || OutTangents[2].ContainsNaN())
244     Записывает в OutTangents[2] значение FVector3f::ZeroVector
247 Иначе
251   Записывает в OutTangents[0] значение (FVector3f::ZeroVector)
252   Записывает в OutTangents[1] значение (FVector3f::ZeroVector)
253   Записывает в OutTangents[2] значение (FVector3f::ZeroVector)
```

<a id="sym-958164"></a>

## FMeshUtilities::CalculateTriangleTangent

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 257 · function

```
void FMeshUtilities::CalculateTriangleTangent(const FSoftSkinVertex & VertexA,const FSoftSkinVertex & VertexB,const FSoftSkinVertex & VertexC,TArray<FVector3f> & OutTangents,float CompareThreshold)
```

Передаёт управление CalculateTriangleTangentInternal с аргументами VertexA.Position, VertexA.UVs[0] , VertexB.Position, VertexB.UVs[0] , VertexC.Position, VertexC.UVs[0] , OutTangents, CompareThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 257–263

```
259 Вызывает CalculateTriangleTangentInternal(VertexA.Position, VertexA.UVs[0] , VertexB.Position, VertexB.UVs[0] , VertexC.Position, VertexC.UVs[0] , OutTangents, CompareThreshold)
```

<a id="sym-958165"></a>

## FMeshUtilities::CalcBoneVertInfos

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 265 · function

```
void FMeshUtilities::CalcBoneVertInfos(USkeletalMesh * SkeletalMesh,TArray<FBoneVertInfo> & Infos,bool bOnlyDominant,int32 LodIndex)
```

Передаёт управление FMeshUtilitiesEngine::CalcBoneVertInfos с аргументами SkeletalMesh, Infos, bOnlyDominant, LodIndex. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает FMeshUtilitiesEngine::CalcBoneVertInfos(SkeletalMesh, Infos, bOnlyDominant, LodIndex)
```

<a id="sym-958166"></a>

## AddOrDuplicateMaterial

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 271 · function

```
void AddOrDuplicateMaterial(UMaterialInterface * InMaterialInterface,const FString & InPackageName,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 271–302

```
273 Если (InMaterialInterface && !InMaterialInterface->GetOuter()->IsA<UPackage>())
277   Объявляет — FString OriginalMaterialName = InMaterialInterface->GetName();
278   Объявляет — FString MaterialPath = FPackageName::GetLongPackagePath(InPackageName) / OriginalMaterialName;
279   Объявляет — FString MaterialName;
280   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
281   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(MaterialPath, TEXT(""), MaterialPath, MaterialName)
282   Объявляет — UPackage* MaterialPackage = CreatePackage( *MaterialPath);
285   Объявляет — UMaterialInterface* NewMaterialInterface = DuplicateObject<UMaterialInterface>(InMaterialInterface, MaterialPackage, *MaterialName);
286   Вызывает NewMaterialInterface->SetFlags(RF_Public | RF_Standalone)
288   Если (UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(NewMaterialInterface))
290     Объявляет — UMaterialInstanceDynamic* OldMaterialInstanceDynamic = CastChecked<UMaterialInstanceDynamic>(InMaterialInterface);
291     Вызывает MaterialInstanceDynamic->K2_CopyMaterialInstanceParameters(OldMaterialInstanceDynamic)
294   Вызывает NewMaterialInterface->MarkPackageDirty()
296   Вызывает FAssetRegistryModule::AssetCreated(NewMaterialInterface)
298   Записывает в InMaterialInterface значение NewMaterialInterface
301 Вызывает OutMaterials.Add(InMaterialInterface)
```

<a id="sym-958167"></a>

## ProcessMaterials

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 306 · function

```
void ProcessMaterials(ComponentType * InComponent,const FString & InPackageName,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 306–314

```
308 Объявляет — const int32 NumMaterials = InComponent->GetNumMaterials();
309 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
311   Объявляет — UMaterialInterface* MaterialInterface = InComponent->GetMaterial(MaterialIndex);
312   Вызывает AddOrDuplicateMaterial(MaterialInterface, InPackageName, OutMaterials)
```

<a id="sym-958168"></a>

## IsValidSkinnedMeshComponent

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 317 · function

```
bool IsValidSkinnedMeshComponent(USkinnedMeshComponent * InComponent)
```

AST · строки 317–320

```
319 Возвращает InComponent && InComponent->MeshObject && InComponent->IsVisible()
```

<a id="sym-958169"></a>

## FRawMeshTracker::FRawMeshTracker

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 325 · function

```
FRawMeshTracker::FRawMeshTracker()
```

AST · строки 325–329

```
326 Инициализирует — : bValidColors(false)
328 Вызывает FMemory::Memset(bValidTexCoords, 0)
```

<a id="sym-958170"></a>

## SkinnedMeshToRawMeshes

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 336 · function

```
void SkinnedMeshToRawMeshes(USkinnedMeshComponent * InSkinnedMeshComponent,int32 InOverallMaxLODs,const FMatrix & InComponentToWorld,const FString & InPackageName,TArray<FRawMeshTracker> & OutRawMeshTrackers,TArray<FRawMesh> & OutRawMeshes,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 336–439

```
338 Объявляет — const int32 BaseMaterialIndex = OutMaterials.Num();
341 Объявляет — const int32 NumLODs = InSkinnedMeshComponent->GetNumLODs();
343 Объявляет — int32 MinLOD = InSkinnedMeshComponent->ComputeMinLOD();
345 Цикл — for (int32 OverallLODIndex = MinLOD; OverallLODIndex < InOverallMaxLODs; OverallLODIndex++)
347   Объявляет — int32 LODIndexRead = FMath::Min(OverallLODIndex, NumLODs - 1);
349   Объявляет — FRawMesh& RawMesh = OutRawMeshes[OverallLODIndex];
350   Объявляет — FRawMeshTracker& RawMeshTracker = OutRawMeshTrackers[OverallLODIndex];
351   Объявляет — const int32 BaseVertexIndex = RawMesh.VertexPositions.Num();
353   Объявляет — FSkeletalMeshLODInfo& SrcLODInfo = *(InSkinnedMeshComponent->GetSkinnedAsset()->GetLODInfo(LODIndexRead));
356   Объявляет — TArray<FFinalSkinVertex> FinalVertices;
357   Вызывает InSkinnedMeshComponent->GetCPUSkinnedVertices(FinalVertices, LODIndexRead)
359   Объявляет — FSkeletalMeshRenderData& SkeletalMeshRenderData = InSkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData();
360   Объявляет — FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LODIndexRead];
363   Цикл — for (int32 VertIndex = 0; VertIndex < FinalVertices.Num(); ++VertIndex)
365     Вызывает RawMesh.VertexPositions.Add((FVector4f)InComponentToWorld.TransformPosition((FVector)FinalVertices[VertIndex].Position))
368   Объявляет — const uint32 NumTexCoords = FMath::Min(LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords(), (uint32)MAX_MESH_TEXTURE_COORDS);
369   Объявляет — const int32 NumSections = LODData.RenderSections.Num();
370   Объявляет — FRawStaticIndexBuffer16or32Interface& IndexBuffer = *LODData.MultiSizeIndexContainer.GetIndexBuffer();
372   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
374     Объявляет — const FSkelMeshRenderSection& SkelMeshSection = LODData.RenderSections[SectionIndex];
375     Если (InSkinnedMeshComponent->IsMaterialSectionShown(SkelMeshSection.MaterialIndex, LODIndexRead))
378       Объявляет — const int32 NumWedges = SkelMeshSection.NumTriangles * 3;
379       Цикл — for(int32 WedgeIndex = 0; WedgeIndex < NumWedges; WedgeIndex++)
381         Объявляет — const int32 VertexIndexForWedge = IndexBuffer.Get(SkelMeshSection.BaseIndex + WedgeIndex);
383         Вызывает RawMesh.WedgeIndices.Add(BaseVertexIndex + VertexIndexForWedge)
385         Объявляет — const FFinalSkinVertex& SkinnedVertex = FinalVertices[VertexIndexForWedge];
386         Объявляет — const FVector3f TangentX = (FVector4f)InComponentToWorld.TransformVector(SkinnedVertex.TangentX.ToFVector());
387         Объявляет — const FVector3f TangentZ = (FVector4f)InComponentToWorld.TransformVector(SkinnedVertex.TangentZ.ToFVector());
388         Объявляет — const FVector4 UnpackedTangentZ = SkinnedVertex.TangentZ.ToFVector4();
389         Объявляет — const FVector3f TangentY = (TangentZ ^ TangentX).GetSafeNormal() * UnpackedTangentZ.W;
391         Вызывает RawMesh.WedgeTangentX.Add(TangentX)
392         Вызывает RawMesh.WedgeTangentY.Add(TangentY)
393         Вызывает RawMesh.WedgeTangentZ.Add(TangentZ)
395         Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; TexCoordIndex++)
397           Если (TexCoordIndex >= NumTexCoords)
399             Вызывает RawMesh.WedgeTexCoords[TexCoordIndex].AddDefaulted()
401           Иначе
403             Вызывает RawMesh.WedgeTexCoords[TexCoordIndex].Add(LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndexForWedge, TexCoordIndex))
404             Записывает в RawMeshTracker.bValidTexCoords[TexCoordIndex] значение true
408         Если (LODData.StaticVertexBuffers.ColorVertexBuffer.IsInitialized() && LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
410           Вызывает RawMesh.WedgeColors.Add(LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndexForWedge))
411           Записывает в RawMeshTracker.bValidColors значение true
413         Иначе
415           Вызывает RawMesh.WedgeColors.Add(FColor::White)
419       Объявляет — int32 MaterialIndex = SkelMeshSection.MaterialIndex;
421       Если (SrcLODInfo.LODMaterialMap.IsValidIndex(SectionIndex) && SrcLODInfo.LODMaterialMap[SectionIndex] != INDEX_NONE)
423         Записывает в MaterialIndex значение FMath::Clamp<int32>(SrcLODInfo.LODMaterialMap[SectionIndex], 0, InSkinnedMeshComponent->GetSkinnedAsset()->GetMaterials().Num() - 1)
427       Цикл — for (uint32 TriIndex = 0; TriIndex < SkelMeshSection.NumTriangles; TriIndex++)
429         Вызывает RawMesh.FaceMaterialIndices.Add(BaseMaterialIndex + MaterialIndex)
430         Вызывает RawMesh.FaceSmoothingMasks.Add(0)
435   Вызывает RawMesh.CompactMaterialIndices()
438 Вызывает ProcessMaterials<USkinnedMeshComponent>(InSkinnedMeshComponent, InPackageName, OutMaterials)
```

<a id="sym-958171"></a>

## IsValidStaticMeshComponent

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 442 · function

```
bool IsValidStaticMeshComponent(UStaticMeshComponent * InComponent)
```

AST · строки 442–445

```
444 Возвращает InComponent && InComponent->GetStaticMesh() && InComponent->GetStaticMesh()->GetRenderData() && InComponent->IsVisible()
```

<a id="sym-958172"></a>

## StaticMeshToRawMeshes

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 448 · function

```
void StaticMeshToRawMeshes(UStaticMeshComponent * InStaticMeshComponent,int32 InOverallMaxLODs,const FMatrix & InComponentToWorld,const FString & InPackageName,TArray<FRawMeshTracker> & OutRawMeshTrackers,TArray<FRawMesh> & OutRawMeshes,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 448–540

```
450 Объявляет — const int32 BaseMaterialIndex = OutMaterials.Num();
452 Объявляет — const int32 NumLODs = InStaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources.Num();
454 Объявляет — const UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(InStaticMeshComponent);
455 Объявляет — const int32 NumInstances = ISMC ? ISMC->GetInstanceCount() : 1;
456 Объявляет — auto GetInstanceTransformMatrix = [ISMC, InStaticMeshComponent, NumInstances](int32 InstanceIndex) { if (ISMC && InstanceIndex <= NumInstances) { FTransform InstanceTransform; ISMC->GetInstanceTransform(InstanceIndex, InstanceTransform); return InstanceTransform.ToMatrixWithScale(); } return FMatrix::Identity; };
468 Цикл — for (int32 OverallLODIndex = 0; OverallLODIndex < InOverallMaxLODs; OverallLODIndex++)
470   Объявляет — int32 LODIndexRead = FMath::Min(OverallLODIndex, NumLODs - 1);
472   Объявляет — FRawMesh& RawMesh = OutRawMeshes[OverallLODIndex];
473   Объявляет — FRawMeshTracker& RawMeshTracker = OutRawMeshTrackers[OverallLODIndex];
474   Объявляет — const FStaticMeshLODResources& LODResource = InStaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndexRead];
476   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; InstanceIndex++)
478     Объявляет — const FMatrix InstanceToWorld = GetInstanceTransformMatrix(InstanceIndex) * InComponentToWorld;
479     Объявляет — const int32 BaseVertexIndex = RawMesh.VertexPositions.Num();
481     Цикл — for (int32 VertIndex = 0; VertIndex < LODResource.GetNumVertices(); ++VertIndex)
483       Вызывает RawMesh.VertexPositions.Add(FVector4f(InstanceToWorld.TransformPosition((FVector)LODResource.VertexBuffers.PositionVertexBuffer.VertexPosition((uint32)VertIndex))))
486     Объявляет — const FIndexArrayView IndexArrayView = LODResource.IndexBuffer.GetArrayView();
487     Объявляет — const FStaticMeshVertexBuffer& StaticMeshVertexBuffer = LODResource.VertexBuffers.StaticMeshVertexBuffer;
488     Объявляет — const int32 NumTexCoords = FMath::Min(StaticMeshVertexBuffer.GetNumTexCoords(), (uint32)MAX_MESH_TEXTURE_COORDS);
489     Объявляет — const int32 NumSections = LODResource.Sections.Num();
491     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
493       Объявляет — const FStaticMeshSection& StaticMeshSection = LODResource.Sections[SectionIndex];
495       Объявляет — const int32 NumIndices = StaticMeshSection.NumTriangles * 3;
496       Цикл — for (int32 IndexIndex = 0; IndexIndex < NumIndices; IndexIndex++)
498         Объявляет — int32 Index = IndexArrayView[StaticMeshSection.FirstIndex + IndexIndex];
499         Вызывает RawMesh.WedgeIndices.Add(BaseVertexIndex + Index)
501         Вызывает RawMesh.WedgeTangentX.Add(FVector4f(InstanceToWorld.TransformVector(FVector(StaticMeshVertexBuffer.VertexTangentX(Index)))))
502         Вызывает RawMesh.WedgeTangentY.Add(FVector4f(InstanceToWorld.TransformVector(FVector(StaticMeshVertexBuffer.VertexTangentY(Index)))))
503         Вызывает RawMesh.WedgeTangentZ.Add(FVector4f(InstanceToWorld.TransformVector(FVector(StaticMeshVertexBuffer.VertexTangentZ(Index)))))
505         Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; TexCoordIndex++)
507           Если (TexCoordIndex >= NumTexCoords)
509             Вызывает RawMesh.WedgeTexCoords[TexCoordIndex].AddDefaulted()
511           Иначе
513             Вызывает RawMesh.WedgeTexCoords[TexCoordIndex].Add(StaticMeshVertexBuffer.GetVertexUV(Index, TexCoordIndex))
514             Записывает в RawMeshTracker.bValidTexCoords[TexCoordIndex] значение true
518         Если (LODResource.VertexBuffers.ColorVertexBuffer.IsInitialized())
520           Вызывает RawMesh.WedgeColors.Add(LODResource.VertexBuffers.ColorVertexBuffer.VertexColor(Index))
521           Записывает в RawMeshTracker.bValidColors значение true
523         Иначе
525           Вызывает RawMesh.WedgeColors.Add(FColor::White)
530       Цикл — for (uint32 TriIndex = 0; TriIndex < StaticMeshSection.NumTriangles; TriIndex++)
532         Вызывает RawMesh.FaceMaterialIndices.Add(BaseMaterialIndex + StaticMeshSection.MaterialIndex)
533         Вызывает RawMesh.FaceSmoothingMasks.Add(0)
539 Вызывает ProcessMaterials<UStaticMeshComponent>(InStaticMeshComponent, InPackageName, OutMaterials)
```

<a id="sym-958173"></a>

## StaticMeshToRawMeshes::__anon756388d60102

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 457 · function

```
StaticMeshToRawMeshes::__anon756388d60102(int32 InstanceIndex)
```

Лямбда AST · строки 457–466

```
456 Захват лямбды — [ISMC, InStaticMeshComponent, NumInstances]
458 Если (ISMC && InstanceIndex <= NumInstances)
460   Объявляет — FTransform InstanceTransform;
461   Вызывает ISMC->GetInstanceTransform(InstanceIndex, InstanceTransform)
462   Возвращает InstanceTransform.ToMatrixWithScale()
465 Возвращает FMatrix::Identity
```

<a id="sym-958174"></a>

## FMeshUtilities::ConvertMeshesToStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 542 · function

```
UStaticMesh * FMeshUtilities::ConvertMeshesToStaticMesh(const TArray<UMeshComponent * > & InMeshComponents,const FTransform & InRootTransform,const FString & InPackageName)
```

AST · строки 542–774

```
544 Объявляет — UStaticMesh* StaticMesh = nullptr;
547 Объявляет — FString MeshName;
548 Объявляет — FString PackageName;
549 Если (InPackageName.IsEmpty())
551   Объявляет — FString NewNameSuggestion = FString(TEXT("StaticMesh"));
552   Объявляет — FString DefaultPath;
553   Объявляет — const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
554   Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, DefaultPath)
556   Если (DefaultPath.IsEmpty())
558     Записывает в DefaultPath значение TEXT("/Game/Meshes")
561   Объявляет — FString PackageNameSuggestion = DefaultPath / NewNameSuggestion;
562   Объявляет — FString Name;
563   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
564   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageNameSuggestion, TEXT(""), PackageNameSuggestion, Name)
566   Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("ConvertToStaticMeshPickName", "Choose New StaticMesh Location")) .DefaultAssetPath(FText::FromString(PackageNameSuggestion));
571   Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
574     Записывает в PackageName значение PickAssetPathWidget->GetFullAssetPath().ToString()
575     Записывает в MeshName значение FPackageName::GetLongPackageAssetName(PackageName)
578     Если (MeshName.IsEmpty())
581       Записывает в PackageName значение PackageNameSuggestion
582       Записывает в MeshName значение *Name
586 Иначе
588   Записывает в PackageName значение InPackageName
589   Записывает в MeshName значение *FPackageName::GetLongPackageAssetName(PackageName)
592 Если (!PackageName.IsEmpty() && !MeshName.IsEmpty())
594   Объявляет — TArray<FRawMesh> RawMeshes;
595   Объявляет — TArray<UMaterialInterface*> Materials;
597   Объявляет — TArray<FRawMeshTracker> RawMeshTrackers;
599   Объявляет — FMatrix WorldToRoot = InRootTransform.ToMatrixWithScale().Inverse();
602   Объявляет — int32 OverallMaxLODs = 0;
603   Перебор — for (UMeshComponent* MeshComponent : InMeshComponents)
605     Объявляет — USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent);
606     Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
608     Если (IsValidSkinnedMeshComponent(SkinnedMeshComponent))
610       Записывает в OverallMaxLODs значение FMath::Max(SkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num(), OverallMaxLODs)
612     Иначе
612       Если (IsValidStaticMeshComponent(StaticMeshComponent))
614         Записывает в OverallMaxLODs значение FMath::Max(StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources.Num(), OverallMaxLODs)
619   Вызывает RawMeshes.SetNum(OverallMaxLODs)
620   Вызывает RawMeshTrackers.SetNum(OverallMaxLODs)
623   Перебор — for (UMeshComponent* MeshComponent : InMeshComponents)
625     Объявляет — FMatrix ComponentToWorld = MeshComponent->GetComponentTransform().ToMatrixWithScale() * WorldToRoot;
627     Объявляет — USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent);
628     Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
630     Если (IsValidSkinnedMeshComponent(SkinnedMeshComponent))
632       Вызывает SkinnedMeshToRawMeshes(SkinnedMeshComponent, OverallMaxLODs, ComponentToWorld, PackageName, RawMeshTrackers, RawMeshes, Materials)
634     Иначе
634       Если (IsValidStaticMeshComponent(StaticMeshComponent))
636         Вызывает StaticMeshToRawMeshes(StaticMeshComponent, OverallMaxLODs, ComponentToWorld, PackageName, RawMeshTrackers, RawMeshes, Materials)
640   Объявляет — uint32 MaxInUseTextureCoordinate = 0;
643   Вызывает check(RawMeshes.Num() == RawMeshTrackers.Num())
644   Цикл — for (int32 RawMeshIndex = 0; RawMeshIndex < RawMeshes.Num(); RawMeshIndex++)
646     Если (!RawMeshTrackers[RawMeshIndex].bValidColors)
648       Вызывает RawMeshes[RawMeshIndex].WedgeColors.Empty()
651     Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; TexCoordIndex++)
653       Если (!RawMeshTrackers[RawMeshIndex].bValidTexCoords[TexCoordIndex])
655         Вызывает RawMeshes[RawMeshIndex].WedgeTexCoords[TexCoordIndex].Empty()
657       Иначе
660         Записывает в MaxInUseTextureCoordinate значение FMath::Max(MaxInUseTextureCoordinate, TexCoordIndex)
666   Объявляет — bool bValidData = false;
667   Перебор — for (FRawMesh& RawMesh : RawMeshes)
669     Если (RawMesh.IsValidOrFixable())
671       Записывает в bValidData значение true
672       Выходит из ближайшего цикла или switch — break;
676   Если (bValidData)
679     Объявляет — UPackage* Package = CreatePackage( *PackageName);
680     Вызывает check(Package)
683     Записывает в StaticMesh значение NewObject<UStaticMesh>(Package, *MeshName, RF_Public | RF_Standalone)
684     Вызывает StaticMesh->InitResources()
686     Вызывает StaticMesh->SetLightingGuid()
689     Объявляет — const uint32 LightMapIndex = FMath::Min(MaxInUseTextureCoordinate + 1, (uint32)MAX_MESH_TEXTURE_COORDS - 1);
692     Перебор — for (FRawMesh& RawMesh : RawMeshes)
694       Если (RawMesh.IsValidOrFixable())
696         Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
697         Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
698         Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
699         Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение true
700         Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
701         Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
702         Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение true
703         Записывает в SrcModel.BuildSettings.SrcLightmapIndex значение 0
704         Записывает в SrcModel.BuildSettings.DstLightmapIndex значение LightMapIndex
705         Вызывает SrcModel.SaveRawMesh(RawMesh)
710     Перебор — for(UMaterialInterface* Material : Materials)
712       Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material))
716     Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
719     Вызывает StaticMesh->SetLightMapCoordinateIndex(LightMapIndex)
722     Цикл — for (int32 RawMeshLODIndex = 0; RawMeshLODIndex < RawMeshes.Num(); RawMeshLODIndex++)
724       Объявляет — const FRawMesh& RawMesh = RawMeshes[RawMeshLODIndex];
725       Объявляет — TArray<int32> UniqueMaterialIndices;
726       Перебор — for (int32 MaterialIndex : RawMesh.FaceMaterialIndices)
728         Вызывает UniqueMaterialIndices.AddUnique(MaterialIndex)
731       Объявляет — int32 SectionIndex = 0;
732       Перебор — for (int32 UniqueMaterialIndex : UniqueMaterialIndices)
734         Если (RawMesh.MaterialIndexToImportIndex.IsValidIndex(UniqueMaterialIndex))
736           Вызывает StaticMesh->GetSectionInfoMap().Set(RawMeshLODIndex, SectionIndex, FMeshSectionInfo(RawMesh.MaterialIndexToImportIndex[UniqueMaterialIndex]))
738         Иначе
740           Вызывает StaticMesh->GetSectionInfoMap().Set(RawMeshLODIndex, SectionIndex, FMeshSectionInfo(UniqueMaterialIndex))
742         Операция — SectionIndex++
745     Вызывает StaticMesh->GetOriginalSectionInfoMap().CopyFrom(StaticMesh->GetSectionInfoMap())
748     Вызывает StaticMesh->Build(false)
749     Вызывает StaticMesh->PostEditChange()
751     Вызывает StaticMesh->MarkPackageDirty()
754     Вызывает FAssetRegistryModule::AssetCreated(StaticMesh)
757     Если (GIsEditor)
759       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SkeletalMeshConverted", "Successfully Converted Mesh"), FText::FromString(StaticMesh->GetName())));
760       Записывает в Info.ExpireDuration значение 8.0f
761       Записывает в Info.bUseLargeFont значение false
762       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([=]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({ StaticMesh })); })
763       Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewAnimationHyperlink", "Open {0}"), FText::FromString(StaticMesh->GetName()))
764       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
765       Если ( Notification.IsValid() )
767         Вызывает Notification->SetCompletionState( SNotificationItem::CS_Success )
773 Возвращает StaticMesh
```

<a id="sym-958175"></a>

## FMeshUtilities::ConvertMeshesToStaticMesh::__anon756388d60202

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 762 · function

```
FMeshUtilities::ConvertMeshesToStaticMesh::__anon756388d60202()
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — [=]
762 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({ StaticMesh }))
```

<a id="sym-958176"></a>

## FMeshUtilities::BuildSkeletalModelFromChunks

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 785 · function

```
void FMeshUtilities::BuildSkeletalModelFromChunks(FSkeletalMeshLODModel & LODModel,const FReferenceSkeleton & RefSkeleton,TArray<FSkinnedMeshChunk * > & Chunks,const TArray<int32> & PointToOriginalMap,bool bCacheOptimize)
```

AST · строки 785–994

```
793 Ветка препроцессора — #if WITH_EDITORONLY_DATA
795   Вызывает LODModel.Sections.Empty()
796   Записывает в LODModel.NumVertices значение 0
797   Вызывает LODModel.IndexBuffer.Empty()
800   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ++ChunkIndex)
802     Объявляет — FSkinnedMeshChunk* SrcChunk = Chunks[ChunkIndex];
804     Объявляет — FSkelMeshSection& Section = *new(LODModel.Sections) FSkelMeshSection();
805     Записывает в Section.MaterialIndex значение SrcChunk->MaterialIndex
806     Вызывает Exchange(Section.BoneMap, SrcChunk->BoneMap)
808     Записывает в Section.OriginalDataSectionIndex значение SrcChunk->OriginalSectionIndex
809     Записывает в Section.ChunkedParentSectionIndex значение SrcChunk->ParentChunkSectionIndex
812     Цикл — for (int32 BoneIndex = 0; BoneIndex < Section.BoneMap.Num(); ++BoneIndex)
814       Вызывает LODModel.ActiveBoneIndices.AddUnique(Section.BoneMap[BoneIndex])
819   Вызывает RefSkeleton.EnsureParentsExistAndSort(LODModel.ActiveBoneIndices)
822   Вызывает LODModel.MeshToImportVertexMap.Empty()
823   Записывает в LODModel.MaxImportVertex значение 0
826   Объявляет — TArray< TArray<uint32> > VertexIndexRemap;
827   Вызывает VertexIndexRemap.Empty(LODModel.Sections.Num())
828   Объявляет — TArray<uint32>& RawPointIndices = LODModel.GetRawPointIndices();
829   Вызывает RawPointIndices.Reset()
831   Записывает в LODModel.NumVertices значение 0
833   Объявляет — int32 PrevMaterialIndex = -1;
834   Объявляет — int32 CurrentChunkBaseVertexIndex = -1;
835   Объявляет — int32 CurrentChunkVertexCount = -1;
836   Объявляет — int32 CurrentVertexIndex = 0;
839   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
841     Если (IsInGameThread())
843       Вызывает GWarn->StatusUpdate(SectionIndex, LODModel.Sections.Num(), NSLOCTEXT("UnrealEd", "ProcessingSections", "Processing Sections"))
846     Объявляет — FSkinnedMeshChunk* SrcChunk = Chunks[SectionIndex];
847     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
848     Объявляет — TArray<FSoftSkinBuildVertex>& ChunkVertices = SrcChunk->Vertices;
849     Объявляет — TArray<uint32>& ChunkIndices = SrcChunk->Indices;
852     Если (bCacheOptimize)
854       Вызывает CacheOptimizeIndexBuffer(ChunkIndices)
858     Записывает в Section.NumTriangles значение ChunkIndices.Num() / 3
859     Объявляет — TArray<FSoftSkinBuildVertex> OriginalVertices;
860     Вызывает Exchange(ChunkVertices, OriginalVertices)
861     Вызывает ChunkVertices.AddUninitialized(OriginalVertices.Num())
863     Объявляет — TArray<int32> IndexCache;
864     Вызывает IndexCache.AddUninitialized(ChunkVertices.Num())
865     Вызывает FMemory::Memset(IndexCache.GetData(), INDEX_NONE, IndexCache.Num() * IndexCache.GetTypeSize())
866     Объявляет — int32 NextAvailableIndex = 0;
868     Цикл — for (int32 Index = 0; Index < ChunkIndices.Num(); Index++)
870       Объявляет — const int32 OriginalIndex = ChunkIndices[Index];
871       Объявляет — const int32 CachedIndex = IndexCache[OriginalIndex];
873       Если (CachedIndex == INDEX_NONE)
876         Записывает в ChunkIndices[Index] значение NextAvailableIndex
878         Записывает в IndexCache[OriginalIndex] значение NextAvailableIndex
879         Операция — NextAvailableIndex++
881       Иначе
884         Записывает в ChunkIndices[Index] значение CachedIndex
887       Записывает в ChunkVertices[ChunkIndices[Index]] значение OriginalVertices[OriginalIndex]
892   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
894     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
895     Объявляет — TArray<FSoftSkinBuildVertex>& ChunkVertices = Chunks[SectionIndex]->Vertices;
897     Если (IsInGameThread())
900       Вызывает GWarn->StatusUpdate(SectionIndex, LODModel.Sections.Num(), NSLOCTEXT("UnrealEd", "ProcessingChunks", "Processing Chunks"))
903     Записывает в CurrentVertexIndex значение 0
904     Записывает в CurrentChunkVertexCount значение 0
905     Записывает в PrevMaterialIndex значение Section.MaterialIndex
908     Записывает в Section.BaseVertexIndex значение CurrentChunkBaseVertexIndex = LODModel.NumVertices
911     Обновляет LODModel.NumVertices операцией += с ChunkVertices.Num()
914     Объявляет — TArray<uint32>& ChunkVertexIndexRemap = *new(VertexIndexRemap)TArray<uint32>();
915     Вызывает ChunkVertexIndexRemap.AddUninitialized(ChunkVertices.Num())
917     Цикл — for (int32 VertexIndex = 0; VertexIndex < ChunkVertices.Num(); VertexIndex++)
919       Объявляет — const FSoftSkinBuildVertex& SoftVertex = ChunkVertices[VertexIndex];
921       Объявляет — FSoftSkinVertex NewVertex;
922       Записывает в NewVertex.Position значение SoftVertex.Position
923       Записывает в NewVertex.TangentX значение SoftVertex.TangentX
924       Записывает в NewVertex.TangentY значение SoftVertex.TangentY
925       Записывает в NewVertex.TangentZ значение SoftVertex.TangentZ
926       Вызывает FMemory::Memcpy(NewVertex.UVs, SoftVertex.UVs, sizeof(FVector2f)*MAX_TEXCOORDS)
927       Записывает в NewVertex.Color значение SoftVertex.Color
928       Цикл — for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i)
933         Если (Section.BoneMap.IsValidIndex(SoftVertex.InfluenceBones[i]))
935           Записывает в NewVertex.InfluenceBones[i] значение SoftVertex.InfluenceBones[i]
936           Записывает в NewVertex.InfluenceWeights[i] значение SoftVertex.InfluenceWeights[i]
939       Вызывает Section.SoftVertices.Add(NewVertex)
940       Записывает в ChunkVertexIndexRemap[VertexIndex] значение (uint32)(Section.BaseVertexIndex + CurrentVertexIndex)
941       Операция — CurrentVertexIndex++
943       Вызывает RawPointIndices.Add(SoftVertex.PointWedgeIdx)
945       Объявляет — const int32 RawVertIndex = PointToOriginalMap[SoftVertex.PointWedgeIdx];
946       Вызывает LODModel.MeshToImportVertexMap.Add(RawVertIndex)
947       Записывает в LODModel.MaxImportVertex значение FMath::Max<float>(LODModel.MaxImportVertex, RawVertIndex)
951     Записывает в Section.NumVertices значение Section.SoftVertices.Num()
954     Вызывает Section.CalcMaxBoneInfluences()
955     Вызывает Section.CalcUse16BitBoneIndex()
958     Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Section %u: %u vertices, %u active bones", SectionIndex, Section.GetNumVertices(), Section.BoneMap.Num() )
966   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
968     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
970     Объявляет — const TArray<uint32>& SectionIndices = Chunks[SectionIndex]->Indices;
972     Записывает в Section.BaseIndex значение LODModel.IndexBuffer.Num()
973     Объявляет — const int32 NumIndices = SectionIndices.Num();
974     Объявляет — const TArray<uint32>& SectionVertexIndexRemap = VertexIndexRemap[SectionIndex];
975     Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
977       Объявляет — uint32 VertexIndex = SectionVertexIndexRemap[SectionIndices[Index]];
978       Вызывает LODModel.IndexBuffer.Add(VertexIndex)
983   Цикл — for (int32 i = 0; i < Chunks.Num(); ++i)
985     Операция — delete Chunks[i]
986     Записывает в Chunks[i] значение nullptr
988   Вызывает Chunks.Empty()
991   Вызывает USkeletalMesh::CalculateRequiredBones(LODModel, RefSkeleton, nullptr)
```

<a id="sym-958177"></a>

## ComputeNumTexCoords

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1000 · function

```
int32 ComputeNumTexCoords(FRawMesh const & RawMesh,int32 MaxSupportedTexCoords)
```

AST · строки 1000–1013

```
1002 Объявляет — int32 NumWedges = RawMesh.WedgeIndices.Num();
1003 Объявляет — int32 NumTexCoords = 0;
1004 Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; ++TexCoordIndex)
1006   Если (RawMesh.WedgeTexCoords[TexCoordIndex].Num() != NumWedges)
1008     Выходит из ближайшего цикла или switch — break;
1010   Операция — NumTexCoords++
1012 Возвращает FMath::Min(NumTexCoords, MaxSupportedTexCoords)
```

<a id="sym-958178"></a>

## GetPositionForWedge

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1015 · function

```
FVector3f GetPositionForWedge(FRawMesh const & Mesh,int32 WedgeIndex)
```

AST · строки 1015–1019

```
1017 Объявляет — int32 VertexIndex = Mesh.WedgeIndices[WedgeIndex];
1018 Возвращает Mesh.VertexPositions[VertexIndex]
```

<a id="sym-958179"></a>

## TEdgeBuilder::DoesEdgeMatch

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1064 · prototype

```
bool TEdgeBuilder::DoesEdgeMatch(int32 Index1,int32 Index2,FMeshEdgeDef * OtherEdge)
```

Явное объявление · строки 1064–1064

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958180"></a>

## TEdgeBuilder::FindOppositeEdge

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1075 · function

```
FMeshEdgeDef * TEdgeBuilder::FindOppositeEdge(int32 Index1,int32 Index2)
```

AST · строки 1075–1094

```
1077 Объявляет — FMeshEdgeDef* Edge = NULL;
1079 Вызывает WorkingEdgeList.Reset()
1080 Вызывает VertexToEdgeList.MultiFind(Vertices[Index2].Position, WorkingEdgeList)
1082 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < WorkingEdgeList.Num() && Edge == NULL; EdgeIndex++)
1085   Объявляет — FMeshEdgeDef* OtherEdge = WorkingEdgeList[EdgeIndex];
1087   Если (OtherEdge != NULL && DoesEdgeMatch(Index1, Index2, OtherEdge))
1090     Записывает в Edge значение OtherEdge
1093 Возвращает Edge
```

<a id="sym-958181"></a>

## TEdgeBuilder::AddEdge

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1103 · function

```
void TEdgeBuilder::AddEdge(int32 Index1,int32 Index2,int32 Triangle)
```

AST · строки 1103–1124

```
1107 Объявляет — FMeshEdgeDef* OtherEdge = FindOppositeEdge(Index1, Index2);
1108 Если (OtherEdge == NULL)
1111   Объявляет — int32 EdgeIndex = Edges.AddZeroed();
1112   Записывает в Edges[EdgeIndex].Vertices[0] значение Index1
1113   Записывает в Edges[EdgeIndex].Vertices[1] значение Index2
1114   Записывает в Edges[EdgeIndex].Faces[0] значение Triangle
1115   Записывает в Edges[EdgeIndex].Faces[1] значение -1
1118   Вызывает VertexToEdgeList.Add(Vertices[Index1].Position, &Edges[EdgeIndex])
1120 Иначе
1122   Записывает в OtherEdge->Faces[1] значение Triangle
```

<a id="sym-958182"></a>

## TEdgeBuilder::TEdgeBuilder

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1130 · function

```
TEdgeBuilder::TEdgeBuilder(const TArray<uint32> & InIndices,const TArray<VertexClass> & InVertices,TArray<FMeshEdgeDef> & OutEdges)
```

AST · строки 1130–1138

```
1132 Инициализирует — : Indices(InIndices), Vertices(InVertices), Edges(OutEdges)
1137 Вызывает Edges.Empty(Indices.Num())
```

<a id="sym-958183"></a>

## TEdgeBuilder::~TEdgeBuilder

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1143 · function

```
TEdgeBuilder::~TEdgeBuilder()
```

AST · строки 1143–1143

```
1143 Пустое тело функции.
```

<a id="sym-958184"></a>

## TEdgeBuilder::FindEdges

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1150 · function

```
void TEdgeBuilder::FindEdges(void)
```

AST · строки 1150–1171

```
1153 Объявляет — int32 TriangleCount = Indices.Num() / 3;
1154 Объявляет — int32 EdgeCount = 0;
1156 Цикл — for (int32 Triangle = 0; Triangle < TriangleCount; Triangle++)
1159   Объявляет — int32 TriangleIndex = Triangle * 3;
1161   Объявляет — int32 Index1 = Indices[TriangleIndex];
1162   Объявляет — int32 Index2 = Indices[TriangleIndex + 1];
1163   Объявляет — int32 Index3 = Indices[TriangleIndex + 2];
1165   Вызывает AddEdge(Index1, Index2, Triangle)
1167   Вызывает AddEdge(Index2, Index3, Triangle)
1169   Вызывает AddEdge(Index3, Index1, Triangle)
```

<a id="sym-958185"></a>

## FStaticMeshEdgeBuilder::FStaticMeshEdgeBuilder

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1186 · function

```
FStaticMeshEdgeBuilder::FStaticMeshEdgeBuilder(const TArray<uint32> & InIndices,const TArray<FStaticMeshBuildVertex> & InVertices,TArray<FMeshEdgeDef> & OutEdges)
```

AST · строки 1186–1191

```
1188 Инициализирует — : TEdgeBuilder<FStaticMeshBuildVertex>(InIndices, InVertices, OutEdges)
1190 Пустое тело функции.
```

<a id="sym-958186"></a>

## FStaticMeshEdgeBuilder::DoesEdgeMatch

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1202 · function

```
bool FStaticMeshEdgeBuilder::DoesEdgeMatch(int32 Index1,int32 Index2,FMeshEdgeDef * OtherEdge)
```

AST · строки 1202–1206

```
1204 Возвращает Vertices[OtherEdge->Vertices[1]].Position == Vertices[Index1].Position && OtherEdge->Faces[1] == -1
```

<a id="sym-958187"></a>

## ComputeTriangleTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1209 · function

```
void ComputeTriangleTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutTangentZ,float ComparisonThreshold)
```

AST · строки 1209–1248

```
1219 Объявляет — const int32 NumTriangles = InIndices.Num() / 3;
1220 Вызывает OutTangentX.Empty(NumTriangles)
1221 Вызывает OutTangentY.Empty(NumTriangles)
1222 Вызывает OutTangentZ.Empty(NumTriangles)
1225 Объявляет — float RealComparisonThreshold = FMath::Max(ComparisonThreshold, FLT_MIN);
1227 Объявляет — TArray<FVector3f> TriangleTangents;
1228 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; TriangleIndex++)
1230   Объявляет — FVector3f Positions[3];
1231   Объявляет — FVector2f UVs[3];
1232   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1234     Записывает в Positions[Index] значение InVertices[InIndices[TriangleIndex * 3 + Index]]
1235     Записывает в UVs[Index] значение InUVs[TriangleIndex * 3 + Index]
1237   Вызывает TriangleTangents.Reset()
1238   Вызывает CalculateTriangleTangentInternal(Positions[0], UVs[0], Positions[1], UVs[1], Positions[2], UVs[2], TriangleTangents, RealComparisonThreshold)
1239   Вызывает check(TriangleTangents.Num() == 3)
1240   Вызывает OutTangentX.Add(TriangleTangents[0])
1241   Вызывает OutTangentY.Add(TriangleTangents[1])
1242   Вызывает OutTangentZ.Add(TriangleTangents[2])
1245 Вызывает check(OutTangentX.Num() == NumTriangles)
1246 Вызывает check(OutTangentY.Num() == NumTriangles)
1247 Вызывает check(OutTangentZ.Num() == NumTriangles)
```

<a id="sym-958188"></a>

## ComputeTriangleTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1250 · function

```
void ComputeTriangleTangents(TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutTangentZ,FRawMesh const & RawMesh,float ComparisonThreshold)
```

Передаёт управление ComputeTriangleTangents с аргументами RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], OutTangentX, OutTangentY, OutTangentZ, ComparisonThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 1250–1259

```
1258 Вызывает ComputeTriangleTangents(RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], OutTangentX, OutTangentY, OutTangentZ, ComparisonThreshold)
```

<a id="sym-958189"></a>

## FMeshUtilities::FindOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1268 · function

```
void FMeshUtilities::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,float ComparisonThreshold) const
```

AST · строки 1268–1275

```
1274 Записывает в OutOverlappingCorners значение FOverlappingCorners(InVertices, InIndices, ComparisonThreshold)
```

<a id="sym-958190"></a>

## FMeshUtilities::FindOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1283 · function

```
void FMeshUtilities::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,FRawMesh const & RawMesh,float ComparisonThreshold) const
```

AST · строки 1283–1290

```
1289 Записывает в OutOverlappingCorners значение FOverlappingCorners(RawMesh.VertexPositions, RawMesh.WedgeIndices, ComparisonThreshold)
```

<a id="sym-958191"></a>

## ComputeTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1304 · function

```
void ComputeTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & SmoothingGroupIndices,const FOverlappingCorners & OverlappingCorners,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutTangentZ,const uint32 TangentOptions)
```

AST · строки 1304–1632

```
1316 Объявляет — bool bBlendOverlappingNormals = (TangentOptions & ETangentOptions::BlendOverlappingNormals) != 0;
1317 Объявляет — bool bIgnoreDegenerateTriangles = (TangentOptions & ETangentOptions::IgnoreDegenerateTriangles) != 0;
1318 Объявляет — float ComparisonThreshold = bIgnoreDegenerateTriangles ? THRESH_POINTS_ARE_SAME : 0.0f;
1321 Объявляет — TArray<FVector3f> TriangleTangentX;
1322 Объявляет — TArray<FVector3f> TriangleTangentY;
1323 Объявляет — TArray<FVector3f> TriangleTangentZ;
1325 Вызывает ComputeTriangleTangents( InVertices, InIndices, InUVs, TriangleTangentX, TriangleTangentY, TriangleTangentZ, bIgnoreDegenerateTriangles ? SMALL_NUMBER : FLT_MIN )
1336 Объявляет — TArray<FFanFace> RelevantFacesForCorner[3];
1337 Объявляет — TArray<int32> AdjacentFaces;
1339 Объявляет — int32 NumWedges = InIndices.Num();
1340 Объявляет — int32 NumFaces = NumWedges / 3;
1343 Если (OutTangentX.Num() != NumWedges)
1345   Вызывает OutTangentX.Empty(NumWedges)
1346   Вызывает OutTangentX.AddZeroed(NumWedges)
1348 Если (OutTangentY.Num() != NumWedges)
1350   Вызывает OutTangentY.Empty(NumWedges)
1351   Вызывает OutTangentY.AddZeroed(NumWedges)
1353 Если (OutTangentZ.Num() != NumWedges)
1355   Вызывает OutTangentZ.Empty(NumWedges)
1356   Вызывает OutTangentZ.AddZeroed(NumWedges)
1359 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
1361   Объявляет — int32 WedgeOffset = FaceIndex * 3;
1362   Объявляет — FVector3f CornerPositions[3];
1363   Объявляет — FVector3f CornerTangentX[3];
1364   Объявляет — FVector3f CornerTangentY[3];
1365   Объявляет — FVector3f CornerTangentZ[3];
1367   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
1369     Записывает в CornerTangentX[CornerIndex] значение FVector3f::ZeroVector
1370     Записывает в CornerTangentY[CornerIndex] значение FVector3f::ZeroVector
1371     Записывает в CornerTangentZ[CornerIndex] значение FVector3f::ZeroVector
1372     Записывает в CornerPositions[CornerIndex] значение InVertices[InIndices[WedgeOffset + CornerIndex]]
1373     Вызывает RelevantFacesForCorner[CornerIndex].Reset()
1377   Если (PointsEqual(CornerPositions[0], CornerPositions[1], ComparisonThreshold) || PointsEqual(CornerPositions[0], CornerPositions[2], ComparisonThreshold) || PointsEqual(CornerPositions[1], CornerPositions[2], ComparisonThreshold))
1381     Переходит к следующей итерации — continue;
1385   Объявляет — bool bCornerHasTangents[3] = { 0 };
1386   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
1388     Записывает в bCornerHasTangents[CornerIndex] значение !OutTangentX[WedgeOffset + CornerIndex].IsZero() && !OutTangentY[WedgeOffset + CornerIndex].IsZero() && !OutTangentZ[WedgeOffset + CornerIndex].IsZero()
1392   Если (bCornerHasTangents[0] && bCornerHasTangents[1] && bCornerHasTangents[2])
1394     Переходит к следующей итерации — continue;
1398   Объявляет — float Determinant = FVector3f::Triple( TriangleTangentX[FaceIndex], TriangleTangentY[FaceIndex], TriangleTangentZ[FaceIndex] );
1405   Вызывает AdjacentFaces.Reset()
1406   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1408     Объявляет — int32 ThisCornerIndex = WedgeOffset + CornerIndex;
1409     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(ThisCornerIndex);
1410     Цикл — for (int32 k = 0, nk = DupVerts.Num() ; k < nk; k++)
1412       Вызывает AdjacentFaces.Add(DupVerts[k] / 3)
1414     Если (DupVerts.Num() == 0)
1416       Вызывает AdjacentFaces.Add(ThisCornerIndex / 3)
1422   Вызывает AdjacentFaces.Sort()
1425   Объявляет — int32 LastIndex = -1;
1426   Перебор — for (int32 OtherFaceIndex : AdjacentFaces)
1428     Если (LastIndex == OtherFaceIndex)
1430       Переходит к следующей итерации — continue;
1433     Записывает в LastIndex значение OtherFaceIndex
1435     Цикл — for (int32 OurCornerIndex = 0; OurCornerIndex < 3; ++OurCornerIndex)
1437       Если (bCornerHasTangents[OurCornerIndex])
1438         Переходит к следующей итерации — continue;
1440       Объявляет — FFanFace NewFanFace;
1441       Объявляет — int32 CommonIndexCount = 0;
1444       Если (FaceIndex == OtherFaceIndex)
1446         Записывает в CommonIndexCount значение 3
1447         Записывает в NewFanFace.LinkedVertexIndex значение OurCornerIndex
1449       Иначе
1452         Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; ++OtherCornerIndex)
1454           Если (CornerPositions[OurCornerIndex].Equals(InVertices[InIndices[OtherFaceIndex * 3 + OtherCornerIndex]], ComparisonThreshold))
1456             Операция — CommonIndexCount++
1457             Записывает в NewFanFace.LinkedVertexIndex значение OtherCornerIndex
1463       Если (CommonIndexCount > 0)
1465         Записывает в NewFanFace.FaceIndex значение OtherFaceIndex
1466         Записывает в NewFanFace.bFilled значение (OtherFaceIndex == FaceIndex)
1467         Записывает в NewFanFace.bBlendTangents значение NewFanFace.bFilled
1468         Записывает в NewFanFace.bBlendNormals значение NewFanFace.bFilled
1469         Вызывает RelevantFacesForCorner[OurCornerIndex].Add(NewFanFace)
1476   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1478     Если (bCornerHasTangents[CornerIndex])
1479       Переходит к следующей итерации — continue;
1481     Объявляет — int32 NewConnections;
1482     Тело цикла — do
1484       Записывает в NewConnections значение 0
1485       Цикл — for (int32 OtherFaceIdx = 0, ni = RelevantFacesForCorner[CornerIndex].Num() ; OtherFaceIdx < ni; ++OtherFaceIdx)
1487         Объявляет — FFanFace& OtherFace = RelevantFacesForCorner[CornerIndex][OtherFaceIdx];
1489         Если (OtherFace.bFilled)
1491           Цикл — for (int32 NextFaceIndex = 0, nk = RelevantFacesForCorner[CornerIndex].Num() ; NextFaceIndex < nk ; ++NextFaceIndex)
1493             Объявляет — FFanFace& NextFace = RelevantFacesForCorner[CornerIndex][NextFaceIndex];
1494             Если (!NextFace.bFilled)
1496               Если ((NextFaceIndex != OtherFaceIdx) && (SmoothingGroupIndices[NextFace.FaceIndex] & SmoothingGroupIndices[OtherFace.FaceIndex]))
1499                 Объявляет — int32 CommonVertices = 0;
1500                 Объявляет — int32 CommonTangentVertices = 0;
1501                 Объявляет — int32 CommonNormalVertices = 0;
1502                 Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; ++OtherCornerIndex)
1504                   Цикл — for (int32 NextCornerIndex = 0; NextCornerIndex < 3; ++NextCornerIndex)
1506                     Объявляет — int32 NextVertexIndex = InIndices[NextFace.FaceIndex * 3 + NextCornerIndex];
1507                     Объявляет — int32 OtherVertexIndex = InIndices[OtherFace.FaceIndex * 3 + OtherCornerIndex];
1508                     Если (PointsEqual( InVertices[NextVertexIndex], InVertices[OtherVertexIndex], ComparisonThreshold))
1513                       Операция — CommonVertices++
1516                       Объявляет — const FVector2f& UVOne = InUVs[NextFace.FaceIndex * 3 + NextCornerIndex];
1517                       Объявляет — const FVector2f& UVTwo = InUVs[OtherFace.FaceIndex * 3 + OtherCornerIndex];
1519                       Если (UVsEqual(UVOne, UVTwo))
1521                         Операция — CommonTangentVertices++
1523                       Если (bBlendOverlappingNormals || NextVertexIndex == OtherVertexIndex)
1526                         Операция — CommonNormalVertices++
1532                 Если (CommonVertices > 1)
1534                   Записывает в NextFace.bFilled значение true
1535                   Записывает в NextFace.bBlendNormals значение (CommonNormalVertices > 1)
1536                   Операция — NewConnections++
1539                   Если (OtherFace.bBlendTangents && CommonTangentVertices > 1)
1541                     Объявляет — float OtherDeterminant = FVector3f::Triple( TriangleTangentX[NextFace.FaceIndex], TriangleTangentY[NextFace.FaceIndex], TriangleTangentZ[NextFace.FaceIndex] );
1546                     Если ((Determinant * OtherDeterminant) > 0.0f)
1548                       Записывает в NextFace.bBlendTangents значение true
1482     Условие продолжения — (NewConnections > 0)
1561   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1563     Если (bCornerHasTangents[CornerIndex])
1565       Записывает в CornerTangentX[CornerIndex] значение OutTangentX[WedgeOffset + CornerIndex]
1566       Записывает в CornerTangentY[CornerIndex] значение OutTangentY[WedgeOffset + CornerIndex]
1567       Записывает в CornerTangentZ[CornerIndex] значение OutTangentZ[WedgeOffset + CornerIndex]
1569     Иначе
1571       Цикл — for (int32 RelevantFaceIdx = 0; RelevantFaceIdx < RelevantFacesForCorner[CornerIndex].Num(); ++RelevantFaceIdx)
1573         Объявляет — FFanFace const& RelevantFace = RelevantFacesForCorner[CornerIndex][RelevantFaceIdx];
1574         Если (RelevantFace.bFilled)
1576           Объявляет — int32 OtherFaceIndex = RelevantFace.FaceIndex;
1577           Если (RelevantFace.bBlendTangents)
1579             Обновляет CornerTangentX[CornerIndex] операцией += с TriangleTangentX[OtherFaceIndex]
1580             Обновляет CornerTangentY[CornerIndex] операцией += с TriangleTangentY[OtherFaceIndex]
1582           Если (RelevantFace.bBlendNormals)
1584             Обновляет CornerTangentZ[CornerIndex] операцией += с TriangleTangentZ[OtherFaceIndex]
1588       Если (!OutTangentX[WedgeOffset + CornerIndex].IsZero())
1590         Записывает в CornerTangentX[CornerIndex] значение OutTangentX[WedgeOffset + CornerIndex]
1592       Если (!OutTangentY[WedgeOffset + CornerIndex].IsZero())
1594         Записывает в CornerTangentY[CornerIndex] значение OutTangentY[WedgeOffset + CornerIndex]
1596       Если (!OutTangentZ[WedgeOffset + CornerIndex].IsZero())
1598         Записывает в CornerTangentZ[CornerIndex] значение OutTangentZ[WedgeOffset + CornerIndex]
1604   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1606     Вызывает CornerTangentX[CornerIndex].Normalize()
1607     Вызывает CornerTangentY[CornerIndex].Normalize()
1608     Вызывает CornerTangentZ[CornerIndex].Normalize()
1611     Обновляет CornerTangentY[CornerIndex] операцией -= с CornerTangentX[CornerIndex] * (CornerTangentX[CornerIndex] | CornerTangentY[CornerIndex])
1612     Вызывает CornerTangentY[CornerIndex].Normalize()
1614     Обновляет CornerTangentX[CornerIndex] операцией -= с CornerTangentZ[CornerIndex] * (CornerTangentZ[CornerIndex] | CornerTangentX[CornerIndex])
1615     Вызывает CornerTangentX[CornerIndex].Normalize()
1616     Обновляет CornerTangentY[CornerIndex] операцией -= с CornerTangentZ[CornerIndex] * (CornerTangentZ[CornerIndex] | CornerTangentY[CornerIndex])
1617     Вызывает CornerTangentY[CornerIndex].Normalize()
1621   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1623     Записывает в OutTangentX[WedgeOffset + CornerIndex] значение CornerTangentX[CornerIndex]
1624     Записывает в OutTangentY[WedgeOffset + CornerIndex] значение CornerTangentY[CornerIndex]
1625     Записывает в OutTangentZ[WedgeOffset + CornerIndex] значение CornerTangentZ[CornerIndex]
1629 Вызывает check(OutTangentX.Num() == NumWedges)
1630 Вызывает check(OutTangentY.Num() == NumWedges)
1631 Вызывает check(OutTangentZ.Num() == NumWedges)
```

<a id="sym-958192"></a>

## ComputeTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1635 · function

```
void ComputeTangents(FRawMesh & RawMesh,const FOverlappingCorners & OverlappingCorners,uint32 TangentOptions)
```

Передаёт управление ComputeTangents с аргументами RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], RawMesh.FaceSmoothingMasks, OverlappingCorners, RawMesh.WedgeTangentX, RawMesh.WedgeTangentY, RawMesh.WedgeTangentZ, TangentOptions. Сам вызов записан как отдельная инструкция.

AST · строки 1635–1642

```
1641 Вызывает ComputeTangents(RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], RawMesh.FaceSmoothingMasks, OverlappingCorners, RawMesh.WedgeTangentX, RawMesh.WedgeTangentY, RawMesh.WedgeTangentZ, TangentOptions)
```

<a id="sym-958193"></a>

## MikkTSpace_Mesh::MikkTSpace_Mesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1658 · function

```
MikkTSpace_Mesh::MikkTSpace_Mesh(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,TArray<FVector3f> & InOutVertexTangentsX,TArray<FVector3f> & InOutVertexTangentsY,const TArray<FVector3f> & InVertexTangentsZ)
```

AST · строки 1658–1674

```
1666 Инициализирует — : Vertices(InVertices), Indices(InIndices), UVs(InUVs), TangentsX(InOutVertexTangentsX), TangentsY(InOutVertexTangentsY), TangentsZ(InVertexTangentsZ)
1673 Пустое тело функции.
```

<a id="sym-958194"></a>

## MikkGetNumFaces

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1677 · function

```
int MikkGetNumFaces(const SMikkTSpaceContext * Context)
```

AST · строки 1677–1681

```
1679 Объявляет — MikkTSpace_Mesh *UserData = (MikkTSpace_Mesh*)(Context->m_pUserData);
1680 Возвращает UserData->Indices.Num() / 3
```

<a id="sym-958195"></a>

## MikkGetNumVertsOfFace

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1683 · function

```
int MikkGetNumVertsOfFace(const SMikkTSpaceContext * Context,const int FaceIdx)
```

AST · строки 1683–1687

```
1686 Возвращает 3
```

<a id="sym-958196"></a>

## MikkGetPosition

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1689 · function

```
void MikkGetPosition(const SMikkTSpaceContext * Context,float Position[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1689–1696

```
1691 Объявляет — MikkTSpace_Mesh *UserData = (MikkTSpace_Mesh*)(Context->m_pUserData);
1692 Объявляет — FVector3f VertexPosition = UserData->Vertices[ UserData->Indices[FaceIdx * 3 + VertIdx] ];
1693 Записывает в Position[0] значение VertexPosition.X
1694 Записывает в Position[1] значение VertexPosition.Y
1695 Записывает в Position[2] значение VertexPosition.Z
```

<a id="sym-958197"></a>

## MikkGetNormal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1698 · function

```
void MikkGetNormal(const SMikkTSpaceContext * Context,float Normal[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1698–1706

```
1700 Объявляет — MikkTSpace_Mesh *UserData = (MikkTSpace_Mesh*)(Context->m_pUserData);
1701 Объявляет — const FVector3f& VertexNormal = UserData->TangentsZ[FaceIdx * 3 + VertIdx];
1702 Цикл — for (int32 i = 0; i < 3; ++i)
1704   Записывает в Normal[i] значение VertexNormal[i]
```

<a id="sym-958198"></a>

## MikkSetTSpaceBasic

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1708 · function

```
void MikkSetTSpaceBasic(const SMikkTSpaceContext * Context,const float Tangent[3],const float BitangentSign,const int FaceIdx,const int VertIdx)
```

AST · строки 1708–1722

```
1710 Объявляет — MikkTSpace_Mesh *UserData = (MikkTSpace_Mesh*)(Context->m_pUserData);
1711 Объявляет — FVector3f &VertexTangent = UserData->TangentsX[FaceIdx * 3 + VertIdx];
1712 Цикл — for (int32 i = 0; i < 3; ++i)
1714   Записывает в VertexTangent[i] значение Tangent[i]
1716 Объявляет — FVector3f Bitangent = BitangentSign * FVector3f::CrossProduct(UserData->TangentsZ[FaceIdx * 3 + VertIdx], VertexTangent);
1717 Объявляет — FVector3f &VertexBitangent = UserData->TangentsY[FaceIdx * 3 + VertIdx];
1718 Цикл — for (int32 i = 0; i < 3; ++i)
1720   Записывает в VertexBitangent[i] значение -Bitangent[i]
```

<a id="sym-958199"></a>

## MikkGetTexCoord

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1724 · function

```
void MikkGetTexCoord(const SMikkTSpaceContext * Context,float UV[2],const int FaceIdx,const int VertIdx)
```

AST · строки 1724–1730

```
1726 Объявляет — MikkTSpace_Mesh *UserData = (MikkTSpace_Mesh*)(Context->m_pUserData);
1727 Объявляет — const FVector2f &TexCoord = UserData->UVs[FaceIdx * 3 + VertIdx];
1728 Записывает в UV[0] значение TexCoord.X
1729 Записывает в UV[1] значение TexCoord.Y
```

<a id="sym-958200"></a>

## MikkTSpace_Skeletal_Mesh::MikkTSpace_Skeletal_Mesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1749 · function

```
MikkTSpace_Skeletal_Mesh::MikkTSpace_Skeletal_Mesh(const TArray<SkeletalMeshImportData::FMeshWedge> & Wedges,const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FVector3f> & Points,bool bInComputeNormals,TArray<FVector3f> & VertexTangentsX,TArray<FVector3f> & VertexTangentsY,TArray<FVector3f> & VertexTangentsZ)
```

AST · строки 1749–1767

```
1758 Инициализирует — : wedges(Wedges), faces(Faces), points(Points), bComputeNormals(bInComputeNormals), TangentsX(VertexTangentsX), TangentsY(VertexTangentsY), TangentsZ(VertexTangentsZ)
1766 Пустое тело функции.
```

<a id="sym-958201"></a>

## MikkGetNumFaces_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1770 · function

```
int MikkGetNumFaces_Skeletal(const SMikkTSpaceContext * Context)
```

AST · строки 1770–1774

```
1772 Объявляет — MikkTSpace_Skeletal_Mesh *UserData = (MikkTSpace_Skeletal_Mesh*)(Context->m_pUserData);
1773 Возвращает UserData->faces.Num()
```

<a id="sym-958202"></a>

## MikkGetNumVertsOfFace_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1776 · function

```
int MikkGetNumVertsOfFace_Skeletal(const SMikkTSpaceContext * Context,const int FaceIdx)
```

AST · строки 1776–1780

```
1779 Возвращает 3
```

<a id="sym-958203"></a>

## MikkGetPosition_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1782 · function

```
void MikkGetPosition_Skeletal(const SMikkTSpaceContext * Context,float Position[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1782–1789

```
1784 Объявляет — MikkTSpace_Skeletal_Mesh *UserData = (MikkTSpace_Skeletal_Mesh*)(Context->m_pUserData);
1785 Объявляет — const FVector3f &VertexPosition = UserData->points[UserData->wedges[UserData->faces[FaceIdx].iWedge[VertIdx]].iVertex];
1786 Записывает в Position[0] значение VertexPosition.X
1787 Записывает в Position[1] значение VertexPosition.Y
1788 Записывает в Position[2] значение VertexPosition.Z
```

<a id="sym-958204"></a>

## MikkGetNormal_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1791 · function

```
void MikkGetNormal_Skeletal(const SMikkTSpaceContext * Context,float Normal[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1791–1808

```
1793 Объявляет — MikkTSpace_Skeletal_Mesh *UserData = (MikkTSpace_Skeletal_Mesh*)(Context->m_pUserData);
1795 Если (UserData->bComputeNormals)
1796   Объявляет — FVector3f &VertexNormal = UserData->TangentsZ[FaceIdx * 3 + VertIdx];
1797   Записывает в Normal[0] значение VertexNormal.X
1798   Записывает в Normal[1] значение VertexNormal.Y
1799   Записывает в Normal[2] значение VertexNormal.Z
1801 Иначе
1803   Объявляет — const FVector3f &VertexNormal = UserData->faces[FaceIdx].TangentZ[VertIdx];
1804   Записывает в Normal[0] значение VertexNormal.X
1805   Записывает в Normal[1] значение VertexNormal.Y
1806   Записывает в Normal[2] значение VertexNormal.Z
```

<a id="sym-958205"></a>

## MikkSetTSpaceBasic_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1810 · function

```
void MikkSetTSpaceBasic_Skeletal(const SMikkTSpaceContext * Context,const float Tangent[3],const float BitangentSign,const int FaceIdx,const int VertIdx)
```

AST · строки 1810–1832

```
1812 Объявляет — MikkTSpace_Skeletal_Mesh *UserData = (MikkTSpace_Skeletal_Mesh*)(Context->m_pUserData);
1813 Объявляет — FVector3f &VertexTangent = UserData->TangentsX[FaceIdx * 3 + VertIdx];
1814 Записывает в VertexTangent.X значение Tangent[0]
1815 Записывает в VertexTangent.Y значение Tangent[1]
1816 Записывает в VertexTangent.Z значение Tangent[2]
1818 Объявляет — FVector3f Bitangent;
1820 Если (UserData->bComputeNormals)
1821   Записывает в Bitangent значение BitangentSign * FVector3f::CrossProduct(UserData->TangentsZ[FaceIdx * 3 + VertIdx], VertexTangent)
1823 Иначе
1825   Записывает в Bitangent значение BitangentSign * FVector3f::CrossProduct(UserData->faces[FaceIdx].TangentZ[VertIdx], VertexTangent)
1827 Объявляет — FVector3f &VertexBitangent = UserData->TangentsY[FaceIdx * 3 + VertIdx];
1829 Записывает в VertexBitangent.X значение -Bitangent[0]
1830 Записывает в VertexBitangent.Y значение -Bitangent[1]
1831 Записывает в VertexBitangent.Z значение -Bitangent[2]
```

<a id="sym-958206"></a>

## MikkGetTexCoord_Skeletal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1834 · function

```
void MikkGetTexCoord_Skeletal(const SMikkTSpaceContext * Context,float UV[2],const int FaceIdx,const int VertIdx)
```

AST · строки 1834–1840

```
1836 Объявляет — MikkTSpace_Skeletal_Mesh *UserData = (MikkTSpace_Skeletal_Mesh*)(Context->m_pUserData);
1837 Объявляет — const FVector2f &TexCoord = UserData->wedges[UserData->faces[FaceIdx].iWedge[VertIdx]].UVs[0];
1838 Записывает в UV[0] значение TexCoord.X
1839 Записывает в UV[1] значение TexCoord.Y
```

<a id="sym-958207"></a>

## ComputeNormals

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 1842 · function

```
void ComputeNormals(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & SmoothingGroupIndices,const FOverlappingCorners & OverlappingCorners,TArray<FVector3f> & OutTangentZ,const uint32 TangentOptions)
```

AST · строки 1842–2095

```
1852 Объявляет — bool bBlendOverlappingNormals = (TangentOptions & ETangentOptions::BlendOverlappingNormals) != 0;
1853 Объявляет — bool bIgnoreDegenerateTriangles = (TangentOptions & ETangentOptions::IgnoreDegenerateTriangles) != 0;
1854 Объявляет — float ComparisonThreshold = bIgnoreDegenerateTriangles ? THRESH_POINTS_ARE_SAME : 0.0f;
1857 Объявляет — TArray<FVector3f> TriangleTangentX;
1858 Объявляет — TArray<FVector3f> TriangleTangentY;
1859 Объявляет — TArray<FVector3f> TriangleTangentZ;
1861 Вызывает ComputeTriangleTangents( InVertices, InIndices, InUVs, TriangleTangentX, TriangleTangentY, TriangleTangentZ, bIgnoreDegenerateTriangles ? SMALL_NUMBER : FLT_MIN )
1872 Объявляет — TArray<FFanFace> RelevantFacesForCorner[3];
1875 Объявляет — int32 NumWedges = InIndices.Num();
1876 Объявляет — int32 NumFaces = NumWedges / 3;
1879 Если (OutTangentZ.Num() != NumWedges)
1882   Вызывает OutTangentZ.Empty(NumWedges)
1883   Вызывает OutTangentZ.AddZeroed(NumWedges)
1887 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
1889   Объявляет — int32 WedgeOffset = FaceIndex * 3;
1890   Объявляет — FVector3f CornerPositions[3];
1891   Объявляет — FVector3f CornerNormal[3];
1893   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
1895     Записывает в CornerNormal[CornerIndex] значение FVector3f::ZeroVector
1896     Записывает в CornerPositions[CornerIndex] значение InVertices[InIndices[WedgeOffset + CornerIndex]]
1897     Вызывает RelevantFacesForCorner[CornerIndex].Reset()
1901   Если (PointsEqual(CornerPositions[0], CornerPositions[1], ComparisonThreshold) || PointsEqual(CornerPositions[0], CornerPositions[2], ComparisonThreshold) || PointsEqual(CornerPositions[1], CornerPositions[2], ComparisonThreshold))
1905     Переходит к следующей итерации — continue;
1909   Объявляет — bool bCornerHasNormal[3] = { 0 };
1910   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
1912     Записывает в bCornerHasNormal[CornerIndex] значение !OutTangentZ[WedgeOffset + CornerIndex].IsZero()
1914   Если (bCornerHasNormal[0] && bCornerHasNormal[1] && bCornerHasNormal[2])
1916     Переходит к следующей итерации — continue;
1921   Объявляет — TSet<int32> AdjacentFaces;
1922   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1924     Объявляет — int32 ThisCornerIndex = WedgeOffset + CornerIndex;
1925     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(ThisCornerIndex);
1926     Если (DupVerts.Num() == 0)
1929       Вызывает AdjacentFaces.Add(ThisCornerIndex / 3)
1931     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
1933       Вызывает AdjacentFaces.Add(DupVerts[k] / 3)
1943   Перебор — for (int32 OtherFaceIndex : AdjacentFaces )
1946     Цикл — for (int32 OurCornerIndex = 0; OurCornerIndex < 3; ++OurCornerIndex)
1948       Если (bCornerHasNormal[OurCornerIndex])
1949         Переходит к следующей итерации — continue;
1951       Объявляет — FFanFace NewFanFace;
1952       Объявляет — int32 CommonIndexCount = 0;
1955       Если (FaceIndex == OtherFaceIndex)
1957         Записывает в CommonIndexCount значение 3
1958         Записывает в NewFanFace.LinkedVertexIndex значение OurCornerIndex
1960       Иначе
1963         Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; OtherCornerIndex++)
1965           Если (PointsEqual( CornerPositions[OurCornerIndex], InVertices[InIndices[OtherFaceIndex * 3 + OtherCornerIndex]], ComparisonThreshold ))
1971             Операция — CommonIndexCount++
1972             Записывает в NewFanFace.LinkedVertexIndex значение OtherCornerIndex
1978       Если (CommonIndexCount > 0)
1980         Записывает в NewFanFace.FaceIndex значение OtherFaceIndex
1981         Записывает в NewFanFace.bFilled значение (OtherFaceIndex == FaceIndex)
1982         Записывает в NewFanFace.bBlendTangents значение NewFanFace.bFilled
1983         Записывает в NewFanFace.bBlendNormals значение NewFanFace.bFilled
1984         Вызывает RelevantFacesForCorner[OurCornerIndex].Add(NewFanFace)
1991   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
1993     Если (bCornerHasNormal[CornerIndex])
1994       Переходит к следующей итерации — continue;
1996     Объявляет — int32 NewConnections;
1997     Тело цикла — do
1999       Записывает в NewConnections значение 0
2000       Цикл — for (int32 OtherFaceIdx = 0; OtherFaceIdx < RelevantFacesForCorner[CornerIndex].Num(); OtherFaceIdx++)
2002         Объявляет — FFanFace& OtherFace = RelevantFacesForCorner[CornerIndex][OtherFaceIdx];
2004         Если (OtherFace.bFilled)
2006           Цикл — for (int32 NextFaceIndex = 0; NextFaceIndex < RelevantFacesForCorner[CornerIndex].Num(); NextFaceIndex++)
2008             Объявляет — FFanFace& NextFace = RelevantFacesForCorner[CornerIndex][NextFaceIndex];
2009             Если (!NextFace.bFilled)
2011               Если ((NextFaceIndex != OtherFaceIdx) && (SmoothingGroupIndices[NextFace.FaceIndex] & SmoothingGroupIndices[OtherFace.FaceIndex]))
2014                 Объявляет — int32 CommonVertices = 0;
2015                 Объявляет — int32 CommonNormalVertices = 0;
2016                 Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; ++OtherCornerIndex)
2018                   Цикл — for (int32 NextCornerIndex = 0; NextCornerIndex < 3; ++NextCornerIndex)
2020                     Объявляет — int32 NextVertexIndex = InIndices[NextFace.FaceIndex * 3 + NextCornerIndex];
2021                     Объявляет — int32 OtherVertexIndex = InIndices[OtherFace.FaceIndex * 3 + OtherCornerIndex];
2022                     Если (PointsEqual( InVertices[NextVertexIndex], InVertices[OtherVertexIndex], ComparisonThreshold))
2027                       Операция — CommonVertices++
2028                       Если (bBlendOverlappingNormals || NextVertexIndex == OtherVertexIndex)
2031                         Операция — CommonNormalVertices++
2037                 Если (CommonVertices > 1)
2039                   Записывает в NextFace.bFilled значение true
2040                   Записывает в NextFace.bBlendNormals значение (CommonNormalVertices > 1)
2041                   Операция — NewConnections++
1997     Условие продолжения — (NewConnections > 0)
2054   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
2056     Если (bCornerHasNormal[CornerIndex])
2058       Записывает в CornerNormal[CornerIndex] значение OutTangentZ[WedgeOffset + CornerIndex]
2060     Иначе
2062       Цикл — for (int32 RelevantFaceIdx = 0; RelevantFaceIdx < RelevantFacesForCorner[CornerIndex].Num(); RelevantFaceIdx++)
2064         Объявляет — FFanFace const& RelevantFace = RelevantFacesForCorner[CornerIndex][RelevantFaceIdx];
2065         Если (RelevantFace.bFilled)
2067           Объявляет — int32 OtherFaceIndex = RelevantFace.FaceIndex;
2068           Если (RelevantFace.bBlendNormals)
2070             Обновляет CornerNormal[CornerIndex] операцией += с TriangleTangentZ[OtherFaceIndex]
2074       Если (!OutTangentZ[WedgeOffset + CornerIndex].IsZero())
2076         Записывает в CornerNormal[CornerIndex] значение OutTangentZ[WedgeOffset + CornerIndex]
2082   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
2084     Вызывает CornerNormal[CornerIndex].Normalize()
2088   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
2090     Записывает в OutTangentZ[WedgeOffset + CornerIndex] значение CornerNormal[CornerIndex]
2094 Вызывает check(OutTangentZ.Num() == NumWedges)
```

<a id="sym-958208"></a>

## ComputeTangents_MikkTSpace

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2097 · function

```
void ComputeTangents_MikkTSpace(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<FVector3f> & InNormals,bool bIgnoreDegenerateTriangles,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY)
```

AST · строки 2097–2154

```
2107 Объявляет — const int32 NumWedges = InIndices.Num();
2109 Объявляет — bool bTangentsComputationNeeded = false;
2111 Если (OutTangentX.Num() != NumWedges)
2113   Вызывает OutTangentX.Empty(NumWedges)
2114   Вызывает OutTangentX.AddZeroed(NumWedges)
2115   Записывает в bTangentsComputationNeeded значение true
2117 Если (OutTangentY.Num() != NumWedges)
2119   Вызывает OutTangentY.Empty(NumWedges)
2120   Вызывает OutTangentY.AddZeroed(NumWedges)
2121   Записывает в bTangentsComputationNeeded значение true
2124 Если (!bTangentsComputationNeeded && NumWedges > 0)
2126   Цикл — for (int32 WedgeIdx = 0; WedgeIdx < NumWedges && !bTangentsComputationNeeded; ++WedgeIdx)
2128     Записывает в bTangentsComputationNeeded значение OutTangentX[WedgeIdx].IsNearlyZero() || OutTangentY[WedgeIdx].IsNearlyZero()
2132 Если (!bTangentsComputationNeeded)
2134   Завершает вызов без значения
2137 Объявляет — MikkTSpace_Mesh MikkTSpaceMesh(InVertices, InIndices, InUVs, OutTangentX, OutTangentY, InNormals);
2140 Объявляет — SMikkTSpaceInterface MikkTInterface;
2141 Записывает в MikkTInterface.m_getNormal значение MikkGetNormal
2142 Записывает в MikkTInterface.m_getNumFaces значение MikkGetNumFaces
2143 Записывает в MikkTInterface.m_getNumVerticesOfFace значение MikkGetNumVertsOfFace
2144 Записывает в MikkTInterface.m_getPosition значение MikkGetPosition
2145 Записывает в MikkTInterface.m_getTexCoord значение MikkGetTexCoord
2146 Записывает в MikkTInterface.m_setTSpaceBasic значение MikkSetTSpaceBasic
2147 Записывает в MikkTInterface.m_setTSpace значение nullptr
2149 Объявляет — SMikkTSpaceContext MikkTContext;
2150 Записывает в MikkTContext.m_pInterface значение &MikkTInterface
2151 Записывает в MikkTContext.m_pUserData значение (void*)(&MikkTSpaceMesh)
2152 Записывает в MikkTContext.m_bIgnoreDegenerates значение bIgnoreDegenerateTriangles
2153 Вызывает genTangSpaceDefault(&MikkTContext)
```

<a id="sym-958209"></a>

## ComputeTangents_MikkTSpace

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2156 · function

```
void ComputeTangents_MikkTSpace(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & SmoothingGroupIndices,const FOverlappingCorners & OverlappingCorners,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutTangentZ,const uint32 TangentOptions)
```

AST · строки 2156–2179

```
2168 Вызывает ComputeNormals( InVertices, InIndices, InUVs, SmoothingGroupIndices, OverlappingCorners, OutTangentZ, TangentOptions )
2170 Объявляет — bool bIgnoreDegenerateTriangles = (TangentOptions & ETangentOptions::IgnoreDegenerateTriangles) != 0;
2172 Объявляет — int32 NumWedges = InIndices.Num();
2174 Вызывает ComputeTangents_MikkTSpace(InVertices, InIndices, InUVs, OutTangentZ, bIgnoreDegenerateTriangles, OutTangentX, OutTangentY)
2176 Вызывает check(OutTangentX.Num() == NumWedges)
2177 Вызывает check(OutTangentY.Num() == NumWedges)
2178 Вызывает check(OutTangentZ.Num() == NumWedges)
```

<a id="sym-958210"></a>

## ComputeTangents_MikkTSpace

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2181 · function

```
void ComputeTangents_MikkTSpace(FRawMesh & RawMesh,const FOverlappingCorners & OverlappingCorners,uint32 TangentOptions)
```

Передаёт управление ComputeTangents_MikkTSpace с аргументами RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], RawMesh.FaceSmoothingMasks, OverlappingCorners, RawMesh.WedgeTangentX, RawMesh.WedgeTangentY, RawMesh.WedgeTangentZ, TangentOptions. Сам вызов записан как отдельная инструкция.

AST · строки 2181–2188

```
2187 Вызывает ComputeTangents_MikkTSpace(RawMesh.VertexPositions, RawMesh.WedgeIndices, RawMesh.WedgeTexCoords[0], RawMesh.FaceSmoothingMasks, OverlappingCorners, RawMesh.WedgeTangentX, RawMesh.WedgeTangentY, RawMesh.WedgeTangentZ, TangentOptions)
```

<a id="sym-958211"></a>

## BuildDepthOnlyIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2190 · function

```
void BuildDepthOnlyIndexBuffer(TArray<uint32> & OutDepthIndices,const TArray<FStaticMeshBuildVertex> & InVertices,const TArray<uint32> & InIndices,const TArrayView<FStaticMeshSection> & InSections)
```

AST · строки 2190–2254

```
2197 Объявляет — int32 NumVertices = InVertices.Num();
2198 Если (InIndices.Num() <= 0 || NumVertices <= 0)
2200   Вызывает OutDepthIndices.Empty()
2201   Завершает вызов без значения
2205 Объявляет — TArray<FIndexAndZ> VertIndexAndZ;
2206 Вызывает VertIndexAndZ.Empty(NumVertices)
2207 Цикл — for (int32 VertIndex = 0; VertIndex < NumVertices; VertIndex++)
2209   Операция — new(VertIndexAndZ)FIndexAndZ(VertIndex, InVertices[VertIndex].Position)
2211 Вызывает VertIndexAndZ.Sort(FCompareIndexAndZ())
2214 Объявляет — TArray<uint32> IndexMap;
2215 Вызывает IndexMap.AddUninitialized(NumVertices)
2216 Вызывает FMemory::Memset(IndexMap.GetData(), 0xFF, NumVertices * sizeof(uint32))
2219 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
2221   Объявляет — uint32 SrcIndex = VertIndexAndZ[i].Index;
2222   Объявляет — float Z = VertIndexAndZ[i].Z;
2223   Записывает в IndexMap[SrcIndex] значение FMath::Min(IndexMap[SrcIndex], SrcIndex)
2226   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
2228     Если (FMath::Abs(VertIndexAndZ[j].Z - Z) > THRESH_POINTS_ARE_SAME * 4.01f)
2229       Выходит из ближайшего цикла или switch — break;
2231     Объявляет — uint32 OtherIndex = VertIndexAndZ[j].Index;
2232     Если (PointsEqual(InVertices[SrcIndex].Position, InVertices[OtherIndex].Position,/*bUseEpsilonCompare=*/ false))
2234       Записывает в IndexMap[SrcIndex] значение FMath::Min(IndexMap[SrcIndex], OtherIndex)
2235       Записывает в IndexMap[OtherIndex] значение FMath::Min(IndexMap[OtherIndex], SrcIndex)
2242 Вызывает OutDepthIndices.Empty()
2243 Цикл — for (int32 SectionIndex = 0; SectionIndex < InSections.Num(); ++SectionIndex)
2245   Объявляет — const FStaticMeshSection& Section = InSections[SectionIndex];
2246   Объявляет — int32 FirstIndex = Section.FirstIndex;
2247   Объявляет — int32 LastIndex = FirstIndex + Section.NumTriangles * 3;
2248   Цикл — for (int32 SrcIndex = FirstIndex; SrcIndex < LastIndex; ++SrcIndex)
2250     Объявляет — uint32 VertIndex = InIndices[SrcIndex];
2251     Вызывает OutDepthIndices.Add(IndexMap[VertIndex])
```

<a id="sym-958212"></a>

## GetComparisonThreshold

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2256 · function

```
float GetComparisonThreshold(FMeshBuildSettings const & BuildSettings)
```

Выбирает возвращаемое выражение по условию BuildSettings.bRemoveDegenerates. При истинном условии вычисляется THRESH_POINTS_ARE_SAME, при ложном — 0.0f.

AST · строки 2256–2259

```
2258 Возвращает BuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f
```

<a id="sym-958213"></a>

## BuildStaticMeshVertex

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2265 · function

```
void BuildStaticMeshVertex(const FRawMesh & RawMesh,const FMatrix44f & ScaleMatrix,const FVector3f & Position,int32 WedgeIndex,FStaticMeshBuildVertex & Vertex)
```

AST · строки 2265–2294

```
2267 Записывает в Vertex.Position значение Position
2269 Записывает в Vertex.TangentX значение ScaleMatrix.TransformVector(RawMesh.WedgeTangentX[WedgeIndex]).GetSafeNormal()
2270 Записывает в Vertex.TangentY значение ScaleMatrix.TransformVector(RawMesh.WedgeTangentY[WedgeIndex]).GetSafeNormal()
2271 Записывает в Vertex.TangentZ значение ScaleMatrix.TransformVector(RawMesh.WedgeTangentZ[WedgeIndex]).GetSafeNormal()
2273 Если (RawMesh.WedgeColors.IsValidIndex(WedgeIndex))
2275   Записывает в Vertex.Color значение RawMesh.WedgeColors[WedgeIndex]
2277 Иначе
2279   Записывает в Vertex.Color значение FColor::White
2282 Объявляет — static const int32 NumTexCoords = FMath::Min<int32>(MAX_MESH_TEXTURE_COORDS, MAX_STATIC_TEXCOORDS);
2283 Цикл — for (int32 i = 0; i < NumTexCoords; ++i)
2285   Если (RawMesh.WedgeTexCoords[i].IsValidIndex(WedgeIndex))
2287     Записывает в Vertex.UVs[i] значение RawMesh.WedgeTexCoords[i][WedgeIndex]
2289   Иначе
2291     Записывает в Vertex.UVs[i] значение FVector2f(0.0f, 0.0f)
```

<a id="sym-958214"></a>

## AreVerticesEqual

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2296 · function

```
bool AreVerticesEqual(FStaticMeshBuildVertex const & A,FStaticMeshBuildVertex const & B,float ComparisonThreshold)
```

AST · строки 2296–2321

```
2302 Если (!PointsEqual(A.Position, B.Position, ComparisonThreshold) || !NormalsEqual(A.TangentX, B.TangentX) || !NormalsEqual(A.TangentY, B.TangentY) || !NormalsEqual(A.TangentZ, B.TangentZ) || A.Color != B.Color)
2308   Возвращает false
2312 Цикл — for (int32 UVIndex = 0; UVIndex < MAX_STATIC_TEXCOORDS; UVIndex++)
2314   Если (!UVsEqual(A.UVs[UVIndex], B.UVs[UVIndex]))
2316     Возвращает false
2320 Возвращает true
```

<a id="sym-958215"></a>

## FMeshUtilities::BuildStaticMeshVertexAndIndexBuffers

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2323 · function

```
void FMeshUtilities::BuildStaticMeshVertexAndIndexBuffers(TArray<FStaticMeshBuildVertex> & OutVertices,TArray<TArray<uint32>> & OutPerSectionIndices,TArray<int32> & OutWedgeMap,const FRawMesh & RawMesh,const FOverlappingCorners & OverlappingCorners,const TMap<uint32,uint32> & MaterialToSectionMapping,float ComparisonThreshold,FVector3f BuildScale,int32 ImportVersion)
```

AST · строки 2323–2439

```
2335 Объявляет — TMap<int32, int32> FinalVerts;
2336 Объявляет — int32 NumFaces = RawMesh.WedgeIndices.Num() / 3;
2337 Вызывает OutWedgeMap.Reset(RawMesh.WedgeIndices.Num())
2338 Объявляет — FMatrix44f ScaleMatrix(FScaleMatrix44f(BuildScale).Inverse().GetTransposed());
2341 Вызывает OutVertices.Reserve((int32)(NumFaces * 1.2) + 16)
2344 Вызывает OutVertices.AddUninitialized(1)
2345 Объявляет — FStaticMeshBuildVertex *ThisVertex = &OutVertices.Last();
2348 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
2350   Объявляет — int32 VertexIndices[3];
2351   Объявляет — FVector3f CornerPositions[3];
2353   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
2355     Записывает в CornerPositions[CornerIndex] значение GetPositionForWedge(RawMesh, FaceIndex * 3 + CornerIndex)
2359   Если (PointsEqual(CornerPositions[0], CornerPositions[1], ComparisonThreshold) || PointsEqual(CornerPositions[0], CornerPositions[2], ComparisonThreshold) || PointsEqual(CornerPositions[1], CornerPositions[2], ComparisonThreshold))
2363     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
2365       Вызывает OutWedgeMap.Add(INDEX_NONE)
2367     Переходит к следующей итерации — continue;
2370   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
2372     Объявляет — int32 WedgeIndex = FaceIndex * 3 + CornerIndex;
2373     Вызывает BuildStaticMeshVertex(RawMesh, ScaleMatrix, CornerPositions[CornerIndex] * BuildScale, WedgeIndex, *ThisVertex)
2375     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(WedgeIndex);
2377     Объявляет — int32 Index = INDEX_NONE;
2378     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
2380       Если (DupVerts[k] >= WedgeIndex)
2383         Выходит из ближайшего цикла или switch — break;
2386       Объявляет — int32 *Location = FinalVerts.Find(DupVerts[k]);
2387       Если (Location != NULL && AreVerticesEqual(*ThisVertex, OutVertices[*Location], ComparisonThreshold))
2390         Записывает в Index значение *Location
2391         Выходит из ближайшего цикла или switch — break;
2394     Если (Index == INDEX_NONE)
2397       Записывает в Index значение OutVertices.Num() - 1
2398       Вызывает FinalVerts.Add(WedgeIndex, Index)
2401       Вызывает OutVertices.AddUninitialized(1)
2402       Записывает в ThisVertex значение &OutVertices.Last()
2404     Записывает в VertexIndices[CornerIndex] значение Index
2408   Если (VertexIndices[0] == VertexIndices[1] || VertexIndices[1] == VertexIndices[2] || VertexIndices[0] == VertexIndices[2])
2412     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
2414       Вызывает OutWedgeMap.Add(INDEX_NONE)
2416     Переходит к следующей итерации — continue;
2420   Объявляет — uint32 SectionIndex = 0;
2421   Если (ImportVersion < RemoveStaticMeshSkinxxWorkflow)
2423     Записывает в SectionIndex значение FMath::Clamp(RawMesh.FaceMaterialIndices[FaceIndex], 0, OutPerSectionIndices.Num() - 1)
2425   Иначе
2427     Записывает в SectionIndex значение MaterialToSectionMapping.FindChecked(RawMesh.FaceMaterialIndices[FaceIndex])
2429   Объявляет — TArray<uint32>& SectionIndices = OutPerSectionIndices[SectionIndex];
2430   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
2432     Вызывает SectionIndices.Add(VertexIndices[CornerIndex])
2433     Вызывает OutWedgeMap.Add(VertexIndices[CornerIndex])
2438 Вызывает OutVertices.Pop(EAllowShrinking::No)
```

<a id="sym-958216"></a>

## FMeshUtilities::CacheOptimizeVertexAndIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2441 · function

```
void FMeshUtilities::CacheOptimizeVertexAndIndexBuffer(TArray<FStaticMeshBuildVertex> & Vertices,TArray<TArray<uint32>> & PerSectionIndices,TArray<int32> & WedgeMap)
```

AST · строки 2441–2503

```
2448 Объявляет — TArray<FStaticMeshBuildVertex> OriginalVertices = Vertices;
2451 Объявляет — TArray<int32> IndexCache;
2452 Вызывает IndexCache.AddUninitialized(Vertices.Num())
2453 Вызывает FMemory::Memset(IndexCache.GetData(), INDEX_NONE, IndexCache.Num() * IndexCache.GetTypeSize())
2454 Объявляет — int32 NextAvailableIndex = 0;
2459 Цикл — for (int32 SectionIndex = 0; SectionIndex < PerSectionIndices.Num(); SectionIndex++)
2461   Объявляет — TArray<uint32>& Indices = PerSectionIndices[SectionIndex];
2463   Если (Indices.Num())
2466     Вызывает CacheOptimizeIndexBuffer(Indices)
2469     Объявляет — TArray<uint32> OriginalIndices = Indices;
2472     Цикл — for (int32 Index = 0; Index < Indices.Num(); Index++)
2474       Объявляет — const int32 CachedIndex = IndexCache[OriginalIndices[Index]];
2476       Если (CachedIndex == INDEX_NONE)
2479         Записывает в Indices[Index] значение NextAvailableIndex
2481         Записывает в IndexCache[OriginalIndices[Index]] значение NextAvailableIndex
2482         Операция — NextAvailableIndex++
2484       Иначе
2487         Записывает в Indices[Index] значение CachedIndex
2490       Записывает в Vertices[Indices[Index]] значение OriginalVertices[OriginalIndices[Index]]
2495 Цикл — for (int32 i = 0; i < WedgeMap.Num(); i++)
2497   Объявляет — int32 MappedIndex = WedgeMap[i];
2498   Если (MappedIndex != INDEX_NONE)
2500     Записывает в WedgeMap[i] значение IndexCache[MappedIndex]
```

<a id="sym-958217"></a>

## FLayoutUVRawMeshView::FLayoutUVRawMeshView

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2512 · function

```
FLayoutUVRawMeshView::FLayoutUVRawMeshView(FRawMesh & InRawMesh,uint32 InSrcChannel,uint32 InDstChannel)
```

AST · строки 2512–2517

```
2513 Инициализирует — : RawMesh(InRawMesh) , SrcChannel(InSrcChannel) , DstChannel(InDstChannel) , bNormalsValid(InRawMesh.WedgeTangentZ.Num() == InRawMesh.WedgeTexCoords[InSrcChannel].Num())
2517 Пустое тело функции.
```

<a id="sym-958218"></a>

## FLayoutUVRawMeshView::GetNumIndices

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2519 · function

```
uint32 FLayoutUVRawMeshView::GetNumIndices() const
```

Возвращает результат RawMesh.WedgeIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2519–2519

```
2519 Возвращает RawMesh.WedgeIndices.Num()
```

<a id="sym-958219"></a>

## FLayoutUVRawMeshView::GetPosition

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2520 · function

```
FVector3f FLayoutUVRawMeshView::GetPosition(uint32 Index) const
```

Возвращает результат RawMesh.GetWedgePosition с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2520–2520

```
2520 Возвращает RawMesh.GetWedgePosition(Index)
```

<a id="sym-958220"></a>

## FLayoutUVRawMeshView::GetNormal

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2521 · function

```
FVector3f FLayoutUVRawMeshView::GetNormal(uint32 Index) const
```

AST · строки 2521–2521

```
2521 Возвращает bNormalsValid ? RawMesh.WedgeTangentZ[Index] : FVector3f::ZeroVector
```

<a id="sym-958221"></a>

## FLayoutUVRawMeshView::GetInputTexcoord

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2522 · function

```
FVector2f FLayoutUVRawMeshView::GetInputTexcoord(uint32 Index) const
```

AST · строки 2522–2522

```
2522 Возвращает RawMesh.WedgeTexCoords[SrcChannel][Index]
```

<a id="sym-958222"></a>

## FLayoutUVRawMeshView::InitOutputTexcoords

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2524 · function

```
void FLayoutUVRawMeshView::InitOutputTexcoords(uint32 Num)
```

AST · строки 2524–2524

```
2524 Вызывает RawMesh.WedgeTexCoords[DstChannel].SetNumUninitialized( Num )
```

<a id="sym-958223"></a>

## FLayoutUVRawMeshView::SetOutputTexcoord

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2525 · function

```
void FLayoutUVRawMeshView::SetOutputTexcoord(uint32 Index,const FVector2f & Value)
```

AST · строки 2525–2525

```
2525 Записывает в RawMesh.WedgeTexCoords[DstChannel][Index] значение Value
```

<a id="sym-958224"></a>

## FStaticMeshUtilityBuilder::FStaticMeshUtilityBuilder

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2531 · function

```
FStaticMeshUtilityBuilder::FStaticMeshUtilityBuilder(UStaticMesh * InStaticMesh)
```

AST · строки 2531–2531

```
2531 Инициализирует — : Stage(EStage::Uninit), NumValidLODs(0), StaticMesh(InStaticMesh)
2531 Пустое тело функции.
```

<a id="sym-958225"></a>

## FStaticMeshUtilityBuilder::GatherSourceMeshesPerLOD

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2533 · function

```
bool FStaticMeshUtilityBuilder::GatherSourceMeshesPerLOD(IMeshReduction * MeshReduction)
```

AST · строки 2533–2679

```
2535 Вызывает check(Stage == EStage::Uninit)
2536 Вызывает check(StaticMesh != nullptr)
2537 Объявляет — ELightmapUVVersion LightmapUVVersion = (ELightmapUVVersion)StaticMesh->GetLightmapUVVersion();
2539 Объявляет — FMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<FMeshUtilities>("MeshUtilities");
2542 Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
2543 Цикл — for (int32 LODIndex = 0; LODIndex < NumSourceModels; ++LODIndex)
2545   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
2546   Объявляет — FRawMesh& RawMesh = *new FRawMesh;
2547   Вызывает LODMeshes.Add(&RawMesh)
2548   Объявляет — FOverlappingCorners& OverlappingCorners = *new FOverlappingCorners;
2549   Вызывает LODOverlappingCorners.Add(&OverlappingCorners)
2551   Если (!SrcModel.IsRawMeshEmpty())
2553     Вызывает SrcModel.LoadRawMesh(RawMesh)
2555     Если (!RawMesh.IsValidOrFixable())
2557       Вызывает UE_LOGF(LogMeshUtilities, Error, "Raw mesh is corrupt for LOD%d.", LODIndex)
2558       Возвращает false
2560     Записывает в LODBuildSettings[LODIndex] значение SrcModel.BuildSettings
2562     Объявляет — float ComparisonThreshold = GetComparisonThreshold(LODBuildSettings[LODIndex]);
2563     Объявляет — int32 NumWedges = RawMesh.WedgeIndices.Num();
2566     Вызывает MeshUtilities.FindOverlappingCorners(OverlappingCorners, RawMesh, ComparisonThreshold)
2569     Объявляет — bool bRecomputeNormals = SrcModel.BuildSettings.bRecomputeNormals || RawMesh.WedgeTangentZ.Num() != NumWedges;
2570     Объявляет — bool bRecomputeTangents = SrcModel.BuildSettings.bRecomputeTangents || RawMesh.WedgeTangentX.Num() != NumWedges || RawMesh.WedgeTangentY.Num() != NumWedges;
2573     Если (bRecomputeTangents)
2575       Вызывает RawMesh.WedgeTangentX.Empty(NumWedges)
2576       Вызывает RawMesh.WedgeTangentX.AddZeroed(NumWedges)
2577       Вызывает RawMesh.WedgeTangentY.Empty(NumWedges)
2578       Вызывает RawMesh.WedgeTangentY.AddZeroed(NumWedges)
2580     Если (bRecomputeNormals)
2582       Вызывает RawMesh.WedgeTangentZ.Empty(NumWedges)
2583       Вызывает RawMesh.WedgeTangentZ.AddZeroed(NumWedges)
2589     Объявляет — uint32 TangentOptions = ETangentOptions::BlendOverlappingNormals;
2590     Если (SrcModel.BuildSettings.bRemoveDegenerates)
2593       Обновляет TangentOptions операцией |= с ETangentOptions::IgnoreDegenerateTriangles
2597     Если (SrcModel.BuildSettings.bUseMikkTSpace && (SrcModel.BuildSettings.bRecomputeNormals || SrcModel.BuildSettings.bRecomputeTangents))
2599       Вызывает ComputeTangents_MikkTSpace(RawMesh, OverlappingCorners, TangentOptions)
2601     Иначе
2603       Вызывает ComputeTangents(RawMesh, OverlappingCorners, TangentOptions)
2608     Вызывает check(RawMesh.WedgeTangentX.Num() == NumWedges)
2609     Вызывает check(RawMesh.WedgeTangentY.Num() == NumWedges)
2610     Вызывает check(RawMesh.WedgeTangentZ.Num() == NumWedges)
2613     Если (SrcModel.BuildSettings.bGenerateLightmapUVs)
2615       Если (RawMesh.WedgeTexCoords[SrcModel.BuildSettings.SrcLightmapIndex].Num() == 0)
2617         Записывает в SrcModel.BuildSettings.SrcLightmapIndex значение 0
2620       Объявляет — FLayoutUVRawMeshView RawMeshView(RawMesh, SrcModel.BuildSettings.SrcLightmapIndex, SrcModel.BuildSettings.DstLightmapIndex);
2621       Объявляет — FLayoutUV Packer(RawMeshView);
2622       Вызывает Packer.SetVersion(LightmapUVVersion)
2624       Вызывает Packer.FindCharts(OverlappingCorners)
2626       Объявляет — int32 EffectiveMinLightmapResolution = SrcModel.BuildSettings.MinLightmapResolution;
2627       Если (LightmapUVVersion >= ELightmapUVVersion::ConsiderLightmapPadding)
2629         Если (GLightmassDebugOptions.bPadMappings)
2631           Обновляет EffectiveMinLightmapResolution операцией -= с 2
2635       Объявляет — bool bPackSuccess = Packer.FindBestPacking(EffectiveMinLightmapResolution);
2636       Если (bPackSuccess)
2638         Вызывает Packer.CommitPackedUVs()
2641     Записывает в HasRawMesh[LODIndex] значение true
2643   Иначе
2643     Если (LODIndex > 0 && MeshReduction)
2647       Объявляет — int32 BaseRawMeshIndex = LODIndex - 1;
2648       Записывает в RawMesh значение LODMeshes[BaseRawMeshIndex]
2649       Записывает в OverlappingCorners значение LODOverlappingCorners[BaseRawMeshIndex]
2650       Записывает в LODBuildSettings[LODIndex] значение LODBuildSettings[BaseRawMeshIndex]
2651       Записывает в HasRawMesh[LODIndex] значение false
2653       Объявляет — int32 SectionNumber = StaticMesh->GetOriginalSectionInfoMap().GetSectionNumber(BaseRawMeshIndex);
2654       Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNumber; ++SectionIndex)
2656         Объявляет — FMeshSectionInfo Info = StaticMesh->GetOriginalSectionInfoMap().Get(BaseRawMeshIndex, SectionIndex);
2657         Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2658         Вызывает StaticMesh->GetOriginalSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2662 Вызывает check(LODMeshes.Num() == NumSourceModels)
2663 Вызывает check(LODOverlappingCorners.Num() == NumSourceModels)
2666 Если (LODMeshes.Num() == 0)
2668   Вызывает UE_LOGF(LogMeshUtilities, Error, "Raw Mesh data contains no mesh data to build a mesh that can be rendered.")
2669   Возвращает false
2671 Иначе
2671   Если (LODMeshes[0].WedgeIndices.Num() == 0)
2673     Вызывает UE_LOGF(LogMeshUtilities, Error, "Raw Mesh data contains no wedge index data to build a mesh that can be rendered.")
2674     Возвращает false
2677 Записывает в Stage значение EStage::Gathered
2678 Возвращает true
```

<a id="sym-958226"></a>

## FStaticMeshUtilityBuilder::ReduceLODs

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2681 · function

```
bool FStaticMeshUtilityBuilder::ReduceLODs(const FStaticMeshLODGroup & LODGroup,IMeshReduction * MeshReduction,TArray<bool> & OutWasReduced)
```

AST · строки 2681–2792

```
2683 Вызывает check(Stage == EStage::Gathered)
2684 Вызывает check(StaticMesh != nullptr)
2685 Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
2686 Если (NumSourceModels == 0)
2688   Вызывает UE_LOGF(LogMeshUtilities, Error, "Mesh contains zero source models.")
2689   Возвращает false
2692 Объявляет — FMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<FMeshUtilities>("MeshUtilities");
2695 Цикл — for (int32 LODIndex = 0; LODIndex < NumSourceModels; ++LODIndex)
2697   Объявляет — const FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
2698   Объявляет — FMeshReductionSettings ReductionSettings = LODGroup.GetSettings(SrcModel.ReductionSettings, LODIndex);
2699   Записывает в LODMaxDeviation[NumValidLODs] значение 0.0f
2700   Если (LODIndex != NumValidLODs)
2702     Записывает в LODBuildSettings[NumValidLODs] значение LODBuildSettings[LODIndex]
2703     Записывает в LODOverlappingCorners[NumValidLODs] значение LODOverlappingCorners[LODIndex]
2706   Если (MeshReduction && (ReductionSettings.PercentTriangles < 1.0f || ReductionSettings.MaxDeviation > 0.0f))
2708     Объявляет — FRawMesh& InMesh = LODMeshes[ReductionSettings.BaseLODModel];
2709     Объявляет — FRawMesh& DestMesh = LODMeshes[NumValidLODs];
2710     Объявляет — FOverlappingCorners& InOverlappingCorners = LODOverlappingCorners[ReductionSettings.BaseLODModel];
2711     Объявляет — FOverlappingCorners& DestOverlappingCorners = LODOverlappingCorners[NumValidLODs];
2713     Объявляет — FMeshDescription SrcMeshdescription;
2714     Вызывает FStaticMeshAttributes(SrcMeshdescription).Register()
2716     Объявляет — FMeshDescription DestMeshdescription;
2717     Вызывает FStaticMeshAttributes(DestMeshdescription).Register()
2719     Объявляет — TMap<int32, FName> FromMaterialMap;
2720     Вызывает FStaticMeshOperations::ConvertFromRawMesh(InMesh, SrcMeshdescription, FromMaterialMap)
2721     Вызывает MeshReduction->ReduceMeshDescription(DestMeshdescription, LODMaxDeviation[NumValidLODs], SrcMeshdescription, InOverlappingCorners, ReductionSettings)
2722     Объявляет — TMap<FName, int32> ToMaterialMap;
2723     Вызывает FStaticMeshOperations::ConvertToRawMesh(DestMeshdescription, DestMesh, ToMaterialMap)
2725     Если (DestMesh.WedgeIndices.Num() > 0 && !DestMesh.IsValid())
2727       Вызывает UE_LOGF(LogMeshUtilities, Error, "Mesh reduction produced a corrupt mesh for LOD%d", LODIndex)
2728       Возвращает false
2730     Записывает в OutWasReduced[LODIndex] значение true
2733     Объявляет — float ComparisonThreshold = GetComparisonThreshold(LODBuildSettings[NumValidLODs]);
2734     Вызывает MeshUtilities.FindOverlappingCorners(DestOverlappingCorners, DestMesh, ComparisonThreshold)
2738     Если (StaticMesh != nullptr)
2740       Если (DestMesh.IsValid())
2743         Объявляет — const FMeshSectionInfoMap& BaseLODModelSectionInfoMap = StaticMesh->GetSectionInfoMap();
2744         Объявляет — TArray<int32> UniqueMaterialIndex;
2746         Объявляет — int32 NumFaces = DestMesh.FaceMaterialIndices.Num();
2747         Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
2749           Объявляет — int32 MaterialIndex = DestMesh.FaceMaterialIndices[FaceIndex];
2750           Вызывает UniqueMaterialIndex.AddUnique(MaterialIndex)
2753         Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueMaterialIndex.Num(); ++SectionIndex)
2757           Если (BaseLODModelSectionInfoMap.IsValidSection(ReductionSettings.BaseLODModel, UniqueMaterialIndex[SectionIndex]))
2759             Объявляет — FMeshSectionInfo SectionInfo = BaseLODModelSectionInfoMap.Get(ReductionSettings.BaseLODModel, UniqueMaterialIndex[SectionIndex]);
2761             Если (BaseLODModelSectionInfoMap.IsValidSection(LODIndex, SectionIndex))
2764               Объявляет — FMeshSectionInfo OriginalLODSectionInfo = BaseLODModelSectionInfoMap.Get(LODIndex, SectionIndex);
2765               Если (OriginalLODSectionInfo.MaterialIndex == SectionInfo.MaterialIndex)
2767                 Записывает в SectionInfo.bCastShadow значение OriginalLODSectionInfo.bCastShadow
2768                 Записывает в SectionInfo.bEnableCollision значение OriginalLODSectionInfo.bEnableCollision
2772             Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
2779   Если (LODMeshes[NumValidLODs].WedgeIndices.Num() > 0)
2781     Операция — NumValidLODs++
2785 Если (NumValidLODs < 1)
2787   Вызывает UE_LOGF(LogMeshUtilities, Error, "Mesh reduction produced zero LODs.")
2788   Возвращает false
2790 Записывает в Stage значение EStage::Reduce
2791 Возвращает true
```

<a id="sym-958227"></a>

## FStaticMeshUtilityBuilder::GenerateRenderingMeshes

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 2794 · function

```
bool FStaticMeshUtilityBuilder::GenerateRenderingMeshes(FMeshUtilities & MeshUtilities,FStaticMeshRenderData & OutRenderData)
```

AST · строки 2794–3008

```
2796 Вызывает check(Stage == EStage::Reduce)
2797 Вызывает check(StaticMesh != nullptr)
2799 Объявляет — int32 ImportVersion = StaticMesh->GetImportVersion();
2802 Вызывает OutRenderData.AllocateLODResources(NumValidLODs)
2803 Цикл — for (int32 LODIndex = 0; LODIndex < NumValidLODs; ++LODIndex)
2805   Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LODIndex);
2806   Объявляет — FStaticMeshLODResources& LODModel = OutRenderData.LODResources[LODIndex];
2807   Объявляет — FRawMesh& RawMesh = LODMeshes[LODIndex];
2808   Записывает в LODModel.MaxDeviation значение LODMaxDeviation[LODIndex]
2810   Объявляет — TArray<FStaticMeshBuildVertex> Vertices;
2811   Объявляет — TArray<TArray<uint32> > PerSectionIndices;
2813   Объявляет — TMap<uint32, uint32> MaterialToSectionMapping;
2816   Объявляет — TArray<int32> MaterialIndices;
2817   Перебор — for ( const int32 MaterialIndex : RawMesh.FaceMaterialIndices )
2820     Вызывает MaterialIndices.AddUnique(MaterialIndex)
2825   Цикл — for ( int32 Index = 0; Index < MaterialIndices.Num(); ++Index)
2827     Объявляет — const int32 MaterialIndex = MaterialIndices[Index];
2828     Объявляет — FStaticMeshSection* Section = new(LODModel.Sections) FStaticMeshSection();
2829     Записывает в Section->MaterialIndex значение MaterialIndex
2830     Если (ImportVersion < RemoveStaticMeshSkinxxWorkflow)
2832       Вызывает MaterialToSectionMapping.Add(MaterialIndex, MaterialIndex)
2834     Иначе
2836       Вызывает MaterialToSectionMapping.Add(MaterialIndex, Index)
2838     Операция — new(PerSectionIndices)TArray<uint32>
2846   Объявляет — TArray<int32> TempWedgeMap;
2847   Объявляет — TArray<int32>& WedgeMap = SourceModel.ReductionSettings.PercentTriangles >= 1.0f ? LODModel.WedgeMap : TempWedgeMap;
2848   Вызывает WedgeMap.Reset()
2849   Объявляет — float ComparisonThreshold = GetComparisonThreshold(LODBuildSettings[LODIndex]);
2850   Вызывает MeshUtilities.BuildStaticMeshVertexAndIndexBuffers(Vertices, PerSectionIndices, WedgeMap, RawMesh, LODOverlappingCorners[LODIndex], MaterialToSectionMapping, ComparisonThreshold, (FVector3f)LODBuildSettings[LODIndex].BuildScale3D, ImportVersion)
2851   Вызывает check(WedgeMap.Num() == RawMesh.WedgeIndices.Num())
2853   Если (RawMesh.WedgeIndices.Num() < 100000 * 3)
2855     Вызывает MeshUtilities.CacheOptimizeVertexAndIndexBuffer(Vertices, PerSectionIndices, WedgeMap)
2856     Вызывает check(WedgeMap.Num() == RawMesh.WedgeIndices.Num())
2860   Вызывает verifyf(Vertices.Num() != 0, TEXT("No valid vertices found for the mesh."))
2863   Объявляет — int32 NumTexCoords = ComputeNumTexCoords(RawMesh, MAX_STATIC_TEXCOORDS);
2864   Вызывает LODModel.VertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(LODBuildSettings[LODIndex].bUseHighPrecisionTangentBasis)
2865   Вызывает LODModel.VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(LODBuildSettings[LODIndex].bUseFullPrecisionUVs)
2866   Объявляет — FStaticMeshVertexBufferFlags StaticMeshVertexBufferFlags;
2867   Записывает в StaticMeshVertexBufferFlags.bNeedsCPUAccess значение true
2868   Записывает в StaticMeshVertexBufferFlags.bUseBackwardsCompatibleF16TruncUVs значение LODBuildSettings[LODIndex].bUseBackwardsCompatibleF16TruncUVs
2869   Вызывает LODModel.VertexBuffers.StaticMeshVertexBuffer.Init(Vertices, NumTexCoords, StaticMeshVertexBufferFlags)
2870   Вызывает LODModel.VertexBuffers.PositionVertexBuffer.Init(Vertices)
2871   Вызывает LODModel.VertexBuffers.ColorVertexBuffer.Init(Vertices)
2874   Объявляет — TArray<uint32> CombinedIndices;
2875   Объявляет — bool bNeeds32BitIndices = false;
2876   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
2878     Объявляет — FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
2879     Объявляет — TArray<uint32> const& SectionIndices = PerSectionIndices[SectionIndex];
2880     Записывает в Section.FirstIndex значение 0
2881     Записывает в Section.NumTriangles значение 0
2882     Записывает в Section.MinVertexIndex значение 0
2883     Записывает в Section.MaxVertexIndex значение 0
2885     Если (SectionIndices.Num())
2887       Записывает в Section.FirstIndex значение CombinedIndices.Num()
2888       Записывает в Section.NumTriangles значение SectionIndices.Num() / 3
2890       Вызывает CombinedIndices.AddUninitialized(SectionIndices.Num())
2891       Объявляет — uint32* DestPtr = &CombinedIndices[Section.FirstIndex];
2892       Объявляет — uint32 const* SrcPtr = SectionIndices.GetData();
2894       Записывает в Section.MinVertexIndex значение *SrcPtr
2895       Записывает в Section.MaxVertexIndex значение *SrcPtr
2897       Цикл — for (int32 Index = 0; Index < SectionIndices.Num(); Index++)
2899         Объявляет — uint32 VertIndex = *SrcPtr++;
2901         Обновляет bNeeds32BitIndices операцией |= с (VertIndex > MAX_uint16)
2902         Записывает в Section.MinVertexIndex значение FMath::Min<uint32>(VertIndex, Section.MinVertexIndex)
2903         Записывает в Section.MaxVertexIndex значение FMath::Max<uint32>(VertIndex, Section.MaxVertexIndex)
2904         Записывает в *DestPtr++ значение VertIndex
2908   Вызывает LODModel.IndexBuffer.SetIndices(CombinedIndices, bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit)
2911   Если (LODModel.AdditionalIndexBuffers && StaticMesh->GetSourceModel(0).BuildSettings.bBuildReversedIndexBuffer)
2913     Объявляет — TArray<uint32> InversedIndices;
2914     Объявляет — const int32 IndexCount = CombinedIndices.Num();
2915     Вызывает InversedIndices.AddUninitialized(IndexCount)
2917     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); ++SectionIndex)
2919       Объявляет — const FStaticMeshSection& SectionInfo = LODModel.Sections[SectionIndex];
2920       Объявляет — const int32 SectionIndexCount = SectionInfo.NumTriangles * 3;
2922       Цикл — for (int32 i = 0; i < SectionIndexCount; ++i)
2924         Записывает в InversedIndices[SectionInfo.FirstIndex + i] значение CombinedIndices[SectionInfo.FirstIndex + SectionIndexCount - 1 - i]
2927     Вызывает LODModel.AdditionalIndexBuffers->ReversedIndexBuffer.SetIndices(InversedIndices, bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit)
2931   Объявляет — TArray<uint32> DepthOnlyIndices;
2933   Вызывает BuildDepthOnlyIndexBuffer( DepthOnlyIndices, Vertices, CombinedIndices, LODModel.Sections )
2940   Если (DepthOnlyIndices.Num() < 50000 * 3)
2942     Вызывает MeshUtilities.CacheOptimizeIndexBuffer(DepthOnlyIndices)
2945   Вызывает LODModel.DepthOnlyIndexBuffer.SetIndices(DepthOnlyIndices, bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit)
2949   Если (LODModel.AdditionalIndexBuffers && StaticMesh->GetSourceModel(0).BuildSettings.bBuildReversedIndexBuffer)
2951     Объявляет — TArray<uint32> ReversedDepthOnlyIndices;
2952     Объявляет — const int32 IndexCount = DepthOnlyIndices.Num();
2953     Вызывает ReversedDepthOnlyIndices.AddUninitialized(IndexCount)
2954     Цикл — for (int32 i = 0; i < IndexCount; ++i)
2956       Записывает в ReversedDepthOnlyIndices[i] значение DepthOnlyIndices[IndexCount - 1 - i]
2958     Вызывает LODModel.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.SetIndices(ReversedDepthOnlyIndices, bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit)
2962   Если (LODModel.AdditionalIndexBuffers)
2964     Объявляет — TArray<FMeshEdgeDef> Edges;
2965     Объявляет — TArray<uint32> WireframeIndices;
2967     Вызывает FStaticMeshEdgeBuilder(CombinedIndices, Vertices, Edges).FindEdges()
2968     Вызывает WireframeIndices.Empty(2 * Edges.Num())
2969     Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); EdgeIndex++)
2971       Объявляет — FMeshEdgeDef& Edge = Edges[EdgeIndex];
2972       Вызывает WireframeIndices.Add(Edge.Vertices[0])
2973       Вызывает WireframeIndices.Add(Edge.Vertices[1])
2975     Вызывает LODModel.AdditionalIndexBuffers->WireframeIndexBuffer.SetIndices(WireframeIndices, bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit)
2980 Если (NumValidLODs > 0)
2982   Записывает в OutRenderData.MaterialIndexToImportIndex значение LODMeshes[0].MaterialIndexToImportIndex
2986 Объявляет — FBounds3f Bounds;
2987 Объявляет — FPositionVertexBuffer& BasePositionVertexBuffer = OutRenderData.LODResources[0].VertexBuffers.PositionVertexBuffer;
2988 Цикл — for (uint32 VertexIndex = 0; VertexIndex < BasePositionVertexBuffer.GetNumVertices(); VertexIndex++)
2990   Обновляет Bounds операцией += с BasePositionVertexBuffer.VertexPosition(VertexIndex)
2992 Записывает в OutRenderData.Bounds.Origin значение (FVector)Bounds.GetCenter()
2993 Записывает в OutRenderData.Bounds.BoxExtent значение (FVector)Bounds.GetExtent()
2996 Записывает в OutRenderData.Bounds.SphereRadius значение 0.0f
2997 Цикл — for (uint32 VertexIndex = 0; VertexIndex < BasePositionVertexBuffer.GetNumVertices(); VertexIndex++)
2999   Записывает в OutRenderData.Bounds.SphereRadius значение FMath::Max( (BasePositionVertexBuffer.VertexPosition(VertexIndex) - (FVector3f)OutRenderData.Bounds.Origin).SizeSquared(), OutRenderData.Bounds.SphereRadius )
3004 Записывает в OutRenderData.Bounds.SphereRadius значение FMath::Sqrt( OutRenderData.Bounds.SphereRadius )
3006 Записывает в Stage значение EStage::GenerateRendering
3007 Возвращает true
```

<a id="sym-958228"></a>

## FStaticMeshUtilityBuilder::ReplaceRawMeshModels

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3010 · function

```
bool FStaticMeshUtilityBuilder::ReplaceRawMeshModels()
```

AST · строки 3010–3029

```
3012 Вызывает check(Stage == EStage::Reduce)
3013 Вызывает check(StaticMesh != nullptr)
3015 Вызывает check(HasRawMesh[0])
3016 Вызывает check(StaticMesh->GetNumSourceModels() >= NumValidLODs)
3017 Объявляет — bool bDirty = false;
3018 Цикл — for (int32 Index = 1; Index < NumValidLODs; ++Index)
3020   Если (!HasRawMesh[Index])
3022     Вызывает StaticMesh->GetSourceModel(Index).SaveRawMesh(LODMeshes[Index])
3023     Записывает в bDirty значение true
3027 Записывает в Stage значение EStage::ReplaceRaw
3028 Возвращает true
```

<a id="sym-958229"></a>

## FixupMaterialSlotNames_Implementation

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3054 · function

```
void FixupMaterialSlotNames_Implementation(TArray<MaterialSlotType> & MaterialSlots)
```

AST · строки 3054–3092

```
3056 Объявляет — TArray<FName> UniqueMImportedaterialSlotName;
3059 Перебор — for (MaterialSlotType& MaterialSlot : MaterialSlots)
3061   Если (MaterialSlot.ImportedMaterialSlotName == NAME_None)
3063     Если (MaterialSlot.MaterialSlotName != NAME_None)
3065       Записывает в MaterialSlot.ImportedMaterialSlotName значение MaterialSlot.MaterialSlotName
3067     Иначе
3067       Если (MaterialSlot.MaterialInterface != nullptr)
3069         Записывает в MaterialSlot.ImportedMaterialSlotName значение MaterialSlot.MaterialInterface->GetFName()
3071       Иначе
3073         Записывает в MaterialSlot.ImportedMaterialSlotName значение FName(TEXT("MaterialSlot"))
3077   Объявляет — FString BaseMaterialSlotName = MaterialSlot.ImportedMaterialSlotName.ToString();
3078   Объявляет — FString UniqueName = BaseMaterialSlotName;
3079   Объявляет — int32 UniqueIndex = 1;
3080   Цикл с условием — while (UniqueMImportedaterialSlotName.Contains(FName(*UniqueName)))
3082     Записывает в UniqueName значение FString::Printf(TEXT("%s_%d"), *BaseMaterialSlotName, UniqueIndex)
3083     Операция — UniqueIndex++
3085   Записывает в MaterialSlot.ImportedMaterialSlotName значение FName(*UniqueName)
3086   Вызывает UniqueMImportedaterialSlotName.Add(MaterialSlot.ImportedMaterialSlotName)
3087   Если (MaterialSlot.MaterialSlotName == NAME_None)
3089     Записывает в MaterialSlot.MaterialSlotName значение MaterialSlot.ImportedMaterialSlotName
```

<a id="sym-958230"></a>

## FMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3094 · function

```
void FMeshUtilities::FixupMaterialSlotNames(UStaticMesh * StaticMesh) const
```

AST · строки 3094–3097

```
3096 Вызывает FixupMaterialSlotNames_Implementation(StaticMesh->GetStaticMaterials())
```

<a id="sym-958231"></a>

## FMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3099 · function

```
void FMeshUtilities::FixupMaterialSlotNames(USkeletalMesh * SkeletalMesh) const
```

AST · строки 3099–3102

```
3101 Вызывает FixupMaterialSlotNames_Implementation(SkeletalMesh->GetMaterials())
```

<a id="sym-958232"></a>

## FMeshUtilities::BuildStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3104 · function

```
bool FMeshUtilities::BuildStaticMesh(FStaticMeshRenderData & OutRenderData,UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup)
```

AST · строки 3104–3124

```
3106 Объявляет — int32 LightmapUVVersion = StaticMesh->GetLightmapUVVersion();
3107 Объявляет — int32 ImportVersion = StaticMesh->GetImportVersion();
3109 Объявляет — IMeshReductionManagerModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
3110 Объявляет — FStaticMeshUtilityBuilder Builder(StaticMesh);
3111 Если (!Builder.GatherSourceMeshesPerLOD(Module.GetStaticMeshReductionInterface()))
3113   Возвращает false
3116 Объявляет — TArray<bool> WasReduced;
3117 Вызывает WasReduced.AddZeroed(StaticMesh->GetNumSourceModels())
3118 Если (!Builder.ReduceLODs(LODGroup, Module.GetStaticMeshReductionInterface(), WasReduced))
3120   Возвращает false
3123 Возвращает Builder.GenerateRenderingMeshes(*this, OutRenderData)
```

<a id="sym-958233"></a>

## FMeshUtilities::GenerateStaticMeshLODs

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3126 · function

```
bool FMeshUtilities::GenerateStaticMeshLODs(UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup)
```

AST · строки 3126–3150

```
3128 Объявляет — int32 LightmapUVVersion = StaticMesh->GetLightmapUVVersion();
3130 Объявляет — FStaticMeshUtilityBuilder Builder(StaticMesh);
3131 Объявляет — IMeshReductionManagerModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
3132 Если (!Builder.GatherSourceMeshesPerLOD(Module.GetStaticMeshReductionInterface()))
3134   Возвращает false
3137 Объявляет — TArray<bool> WasReduced;
3138 Вызывает WasReduced.AddZeroed(StaticMesh->GetNumSourceModels())
3139 Если (!Builder.ReduceLODs(LODGroup, Module.GetStaticMeshReductionInterface(), WasReduced))
3141   Возвращает false
3144 Если (WasReduced.Contains(true))
3146   Возвращает Builder.ReplaceRawMeshModels()
3149 Возвращает false
```

<a id="sym-958234"></a>

## SkeletalMeshBuildData::SkeletalMeshBuildData

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3155 · function

```
SkeletalMeshBuildData::SkeletalMeshBuildData(FSkeletalMeshLODModel & InLODModel,const FReferenceSkeleton & InRefSkeleton,const TArray<SkeletalMeshImportData::FVertInfluence> & InInfluences,const TArray<SkeletalMeshImportData::FMeshWedge> & InWedges,const TArray<SkeletalMeshImportData::FMeshFace> & InFaces,const TArray<FVector3f> & InPoints,const TArray<int32> & InPointToOriginalMap,const IMeshUtilities::MeshBuildOptions & InBuildOptions,TArray<FText> * InWarningMessages,TArray<FName> * InWarningNames)
```

AST · строки 3155–3219

```
3166 Инициализирует — : MikkTUserData(InWedges, InFaces, InPoints, InBuildOptions.bComputeNormals, TangentX, TangentY, TangentZ) , LODModel(InLODModel) , RefSkeleton(InRefSkeleton) , Influences(InInfluences) , Wedges(InWedges) , Faces(InFaces) , Points(InPoints) , PointToOriginalMap(InPointToOriginalMap) , BuildOptions(InBuildOptions) , OutWarningMessages(InWarningMessages) , OutWarningNames(InWarningNames) , bTooManyVerts(false)
3179 Записывает в MikkTInterface.m_getNormal значение MikkGetNormal_Skeletal
3180 Записывает в MikkTInterface.m_getNumFaces значение MikkGetNumFaces_Skeletal
3181 Записывает в MikkTInterface.m_getNumVerticesOfFace значение MikkGetNumVertsOfFace_Skeletal
3182 Записывает в MikkTInterface.m_getPosition значение MikkGetPosition_Skeletal
3183 Записывает в MikkTInterface.m_getTexCoord значение MikkGetTexCoord_Skeletal
3184 Записывает в MikkTInterface.m_setTSpaceBasic значение MikkSetTSpaceBasic_Skeletal
3185 Записывает в MikkTInterface.m_setTSpace значение nullptr
3188 Если (!InBuildOptions.bComputeNormals || !InBuildOptions.bComputeTangents)
3190   Если (!InBuildOptions.bComputeTangents)
3192     Вызывает TangentX.AddZeroed(Wedges.Num())
3193     Вызывает TangentY.AddZeroed(Wedges.Num())
3196   Если (!InBuildOptions.bComputeNormals)
3198     Вызывает TangentZ.AddZeroed(Wedges.Num())
3202   Перебор — for (const SkeletalMeshImportData::FMeshFace& MeshFace : Faces)
3204     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
3206       Объявляет — uint32 WedgeIndex = MeshFace.iWedge[CornerIndex];
3207       Если (!InBuildOptions.bComputeTangents)
3209         Записывает в TangentX[WedgeIndex] значение MeshFace.TangentX[CornerIndex]
3210         Записывает в TangentY[WedgeIndex] значение MeshFace.TangentY[CornerIndex]
3212       Если (!InBuildOptions.bComputeNormals)
3214         Записывает в TangentZ[WedgeIndex] значение MeshFace.TangentZ[CornerIndex]
```

<a id="sym-958235"></a>

## SkeletalMeshBuildData::GetWedgeIndex

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3221 · function

```
uint32 SkeletalMeshBuildData::GetWedgeIndex(uint32 FaceIndex,uint32 TriIndex) const
```

AST · строки 3221–3224

```
3223 Возвращает Faces[FaceIndex].iWedge[TriIndex]
```

<a id="sym-958236"></a>

## SkeletalMeshBuildData::GetVertexIndex

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3226 · function

```
uint32 SkeletalMeshBuildData::GetVertexIndex(uint32 WedgeIndex) const
```

AST · строки 3226–3229

```
3228 Возвращает Wedges[WedgeIndex].iVertex
```

<a id="sym-958237"></a>

## SkeletalMeshBuildData::GetVertexIndex

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3231 · function

```
uint32 SkeletalMeshBuildData::GetVertexIndex(uint32 FaceIndex,uint32 TriIndex) const
```

AST · строки 3231–3234

```
3233 Возвращает Wedges[Faces[FaceIndex].iWedge[TriIndex]].iVertex
```

<a id="sym-958238"></a>

## SkeletalMeshBuildData::GetVertexPosition

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3236 · function

```
const FVector3f & SkeletalMeshBuildData::GetVertexPosition(uint32 WedgeIndex) const
```

Границы Ctags · строки 3236–3239

```
3238 Возвращает Points[Wedges[WedgeIndex].iVertex]
```

<a id="sym-958239"></a>

## SkeletalMeshBuildData::GetVertexPosition

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3241 · function

```
const FVector3f & SkeletalMeshBuildData::GetVertexPosition(uint32 FaceIndex,uint32 TriIndex) const
```

Границы Ctags · строки 3241–3244

```
3243 Возвращает Points[Wedges[Faces[FaceIndex].iWedge[TriIndex]].iVertex]
```

<a id="sym-958240"></a>

## SkeletalMeshBuildData::GetVertexUV

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3246 · function

```
const FVector2f & SkeletalMeshBuildData::GetVertexUV(uint32 FaceIndex,uint32 TriIndex,uint32 UVIndex) const
```

Границы Ctags · строки 3246–3249

```
3248 Возвращает Wedges[Faces[FaceIndex].iWedge[TriIndex]].UVs[UVIndex]
```

<a id="sym-958241"></a>

## SkeletalMeshBuildData::GetFaceSmoothingGroups

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3251 · function

```
uint32 SkeletalMeshBuildData::GetFaceSmoothingGroups(uint32 FaceIndex) const
```

AST · строки 3251–3254

```
3253 Возвращает Faces[FaceIndex].SmoothingGroups
```

<a id="sym-958242"></a>

## SkeletalMeshBuildData::GetNumFaces

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3256 · function

```
uint32 SkeletalMeshBuildData::GetNumFaces() const
```

Возвращает результат Faces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3256–3259

```
3258 Возвращает Faces.Num()
```

<a id="sym-958243"></a>

## SkeletalMeshBuildData::GetNumWedges

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3261 · function

```
uint32 SkeletalMeshBuildData::GetNumWedges() const
```

Возвращает результат Wedges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3261–3264

```
3263 Возвращает Wedges.Num()
```

<a id="sym-958244"></a>

## SkeletalMeshBuildData::GetTangentArray

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3266 · function

```
TArray<FVector3f> & SkeletalMeshBuildData::GetTangentArray(uint32 Axis)
```

Границы Ctags · строки 3266–3278

```
3268 Если (Axis == 0)
3270   Возвращает TangentX
3272 Иначе
3272   Если (Axis == 1)
3274     Возвращает TangentY
3277 Возвращает TangentZ
```

<a id="sym-958245"></a>

## SkeletalMeshBuildData::ValidateTangentArraySize

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3280 · function

```
void SkeletalMeshBuildData::ValidateTangentArraySize() const
```

AST · строки 3280–3285

```
3282 Вызывает check(TangentX.Num() == Wedges.Num())
3283 Вызывает check(TangentY.Num() == Wedges.Num())
3284 Вызывает check(TangentZ.Num() == Wedges.Num())
```

<a id="sym-958246"></a>

## SkeletalMeshBuildData::GetMikkTInterface

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3287 · function

```
SMikkTSpaceInterface * SkeletalMeshBuildData::GetMikkTInterface()
```

Применяет унарный оператор & к MikkTInterface и возвращает результат.

AST · строки 3287–3290

```
3289 Возвращает &MikkTInterface
```

<a id="sym-958247"></a>

## SkeletalMeshBuildData::GetMikkTUserData

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3292 · function

```
void * SkeletalMeshBuildData::GetMikkTUserData()
```

AST · строки 3292–3295

```
3294 Возвращает (void*)&MikkTUserData
```

<a id="sym-958248"></a>

## FSkeletalMeshUtilityBuilder::FSkeletalMeshUtilityBuilder

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3322 · function

```
FSkeletalMeshUtilityBuilder::FSkeletalMeshUtilityBuilder()
```

AST · строки 3322–3325

```
3323 Инициализирует — : Stage(EStage::Uninit)
3324 Пустое тело функции.
```

<a id="sym-958249"></a>

## FSkeletalMeshUtilityBuilder::Skeletal_FindOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3328 · function

```
void FSkeletalMeshUtilityBuilder::Skeletal_FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,SkeletalMeshBuildData & BuildData,float ComparisonThreshold)
```

AST · строки 3328–3375

```
3334 Объявляет — int32 NumFaces = BuildData.GetNumFaces();
3335 Объявляет — int32 NumWedges = BuildData.GetNumWedges();
3336 Вызывает check(NumFaces * 3 <= NumWedges)
3339 Объявляет — TArray<FIndexAndZ> VertIndexAndZ;
3340 Вызывает VertIndexAndZ.Empty(NumWedges)
3341 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
3343   Цикл — for (int32 TriIndex = 0; TriIndex < 3; ++TriIndex)
3345     Объявляет — uint32 Index = BuildData.GetWedgeIndex(FaceIndex, TriIndex);
3346     Операция — new(VertIndexAndZ)FIndexAndZ(Index, BuildData.GetVertexPosition(Index))
3351 Вызывает VertIndexAndZ.Sort(FCompareIndexAndZ())
3353 Вызывает OutOverlappingCorners.Init(NumWedges)
3356 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
3359   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
3361     Если (FMath::Abs(VertIndexAndZ[j].Z - VertIndexAndZ[i].Z) > ComparisonThreshold)
3362       Выходит из ближайшего цикла или switch — break;
3364     Объявляет — const FVector3f& PositionA = BuildData.GetVertexPosition(VertIndexAndZ[i].Index);
3365     Объявляет — const FVector3f& PositionB = BuildData.GetVertexPosition(VertIndexAndZ[j].Index);
3367     Если (PointsEqual(PositionA, PositionB, ComparisonThreshold))
3369       Вызывает OutOverlappingCorners.Add(VertIndexAndZ[i].Index, VertIndexAndZ[j].Index)
3374 Вызывает OutOverlappingCorners.FinishAdding()
```

<a id="sym-958250"></a>

## FSkeletalMeshUtilityBuilder::Skeletal_ComputeTriangleTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3377 · function

```
void FSkeletalMeshUtilityBuilder::Skeletal_ComputeTriangleTangents(TArray<FVector3f> & TriangleTangentX,TArray<FVector3f> & TriangleTangentY,TArray<FVector3f> & TriangleTangentZ,SkeletalMeshBuildData & BuildData,float ComparisonThreshold)
```

AST · строки 3377–3414

```
3385 Объявляет — int32 NumTriangles = BuildData.GetNumFaces();
3386 Вызывает TriangleTangentX.Reset(NumTriangles)
3387 Вызывает TriangleTangentY.Reset(NumTriangles)
3388 Вызывает TriangleTangentZ.Reset(NumTriangles)
3391 Объявляет — float RealComparisonThreshold = FMath::Max(ComparisonThreshold, FLT_MIN);
3393 Объявляет — TArray<FVector3f> TriangleTangents;
3394 Вызывает TriangleTangents.Reserve(NumTriangles * 3)
3396 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; TriangleIndex++)
3398   Объявляет — const FVector3f& Position0 = BuildData.GetVertexPosition(TriangleIndex, 0);
3399   Объявляет — const FVector3f& Position1 = BuildData.GetVertexPosition(TriangleIndex, 1);
3400   Объявляет — const FVector3f& Position2 = BuildData.GetVertexPosition(TriangleIndex, 2);
3402   Объявляет — const int32 UVIndex = 0;
3403   Объявляет — const FVector2f& UV0 = FVector2f(BuildData.GetVertexUV(TriangleIndex, 0, UVIndex));
3404   Объявляет — const FVector2f& UV1 = FVector2f(BuildData.GetVertexUV(TriangleIndex, 1, UVIndex));
3405   Объявляет — const FVector2f& UV2 = FVector2f(BuildData.GetVertexUV(TriangleIndex, 2, UVIndex));
3407   Вызывает CalculateTriangleTangentInternal(Position0, UV0, Position1, UV1, Position2, UV2, TriangleTangents, RealComparisonThreshold)
3408   Вызывает checkSlow(TriangleTangents.Num() == 3)
3410   Вызывает TriangleTangentX.Add(TriangleTangents[0])
3411   Вызывает TriangleTangentY.Add(TriangleTangents[1])
3412   Вызывает TriangleTangentZ.Add(TriangleTangents[2])
```

<a id="sym-958251"></a>

## FSkeletalMeshUtilityBuilder::AddAdjacentFace

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3424 · function

```
void FSkeletalMeshUtilityBuilder::AddAdjacentFace(SkeletalMeshBuildData & BuildData,TBitArray<> & FaceAdded,TMap<int32,TArray<int32>> & VertexIndexToAdjacentFaces,int32 FaceIndex,TArray<int32> & TriangleQueue,FAdjacentFaceContext & Context,const bool bConnectByEdge)
```

AST · строки 3424–3457

```
3426 Вызывает checkSlow(FaceAdded.Num() == (int32)BuildData.GetNumFaces())
3428 Вызывает Context.AdjacentFaceCommonVertices.Reset()
3430 Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
3432   Объявляет — int32 VertexIndex = BuildData.GetVertexIndex(FaceIndex, Corner);
3433   Объявляет — TArray<int32>& AdjacentFaces = VertexIndexToAdjacentFaces.FindChecked(VertexIndex);
3434   Цикл — for (int32 AdjacentFaceArrayIndex = 0; AdjacentFaceArrayIndex < AdjacentFaces.Num(); ++AdjacentFaceArrayIndex)
3436     Объявляет — int32 AdjacentFaceIndex = AdjacentFaces[AdjacentFaceArrayIndex];
3437     Если (!FaceAdded[AdjacentFaceIndex] && AdjacentFaceIndex != FaceIndex)
3439       Объявляет — bool bAddConnected = !bConnectByEdge;
3440       Если (bConnectByEdge)
3442         Объявляет — int32& AdjacentFaceCommonVerticeCount = Context.AdjacentFaceCommonVertices.FindOrAdd(AdjacentFaceIndex);
3443         Операция — AdjacentFaceCommonVerticeCount++
3445         Записывает в bAddConnected значение AdjacentFaceCommonVerticeCount > 1
3448       Если (bAddConnected)
3450         Вызывает TriangleQueue.Add(AdjacentFaceIndex)
3452         Записывает в FaceAdded[AdjacentFaceIndex] значение true
```

<a id="sym-958252"></a>

## FSkeletalMeshUtilityBuilder::Skeletal_FillPolygonPatch

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3463 · function

```
void FSkeletalMeshUtilityBuilder::Skeletal_FillPolygonPatch(SkeletalMeshBuildData & BuildData,TArray<int32> & FaceIndexToPatchIndex,const bool bConnectByEdge)
```

AST · строки 3463–3512

```
3465 Объявляет — int32 NumTriangles = BuildData.GetNumFaces();
3466 Вызывает check(FaceIndexToPatchIndex.Num() == NumTriangles)
3468 Объявляет — int32 PatchIndex = 0;
3470 Объявляет — TMap<int32, TArray<int32>> VertexIndexToAdjacentFaces;
3471 Вызывает VertexIndexToAdjacentFaces.Reserve(NumTriangles*2)
3472 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumTriangles; ++FaceIndex)
3474   Объявляет — int32 WedgeOffset = FaceIndex * 3;
3475   Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
3477     Объявляет — int32 VertexIndex = BuildData.GetVertexIndex(FaceIndex, Corner);
3478     Объявляет — TArray<int32>& AdjacentFaces = VertexIndexToAdjacentFaces.FindOrAdd(VertexIndex);
3479     Вызывает AdjacentFaces.AddUnique(FaceIndex)
3484 Объявляет — TBitArray<> FaceAdded;
3485 Вызывает FaceAdded.Init(false, NumTriangles)
3487 Объявляет — TArray<int32> TriangleQueue;
3488 Вызывает TriangleQueue.Reserve(100)
3490 Объявляет — FAdjacentFaceContext FaceContext;
3491 Вызывает FaceContext.AdjacentFaceCommonVertices.Reserve(100)
3493 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumTriangles; ++FaceIndex)
3495   Если (FaceAdded[FaceIndex])
3497     Переходит к следующей итерации — continue;
3500   Вызывает TriangleQueue.Reset()
3501   Вызывает TriangleQueue.Add(FaceIndex)
3502   Записывает в FaceAdded[FaceIndex] значение true
3503   Цикл с условием — while (TriangleQueue.Num() > 0)
3505     Объявляет — int32 CurrentTriangleIndex = TriangleQueue.Pop(EAllowShrinking::No);
3506     Записывает в FaceIndexToPatchIndex[CurrentTriangleIndex] значение PatchIndex
3508     Вызывает AddAdjacentFace(BuildData, FaceAdded, VertexIndexToAdjacentFaces, CurrentTriangleIndex, TriangleQueue, FaceContext, bConnectByEdge)
3510   Операция — PatchIndex++
```

<a id="sym-958253"></a>

## FSkeletalMeshUtilityBuilder::IsTriangleMirror

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3514 · function

```
bool FSkeletalMeshUtilityBuilder::IsTriangleMirror(SkeletalMeshBuildData & BuildData,const TArray<FVector3f> & TriangleTangentZ,const uint32 FaceIdxA,const uint32 FaceIdxB)
```

AST · строки 3514–3545

```
3516 Если (FaceIdxA == FaceIdxB)
3518   Возвращает false
3520 Цикл — for (int32 CornerA = 0; CornerA < 3; ++CornerA)
3522   Объявляет — const FVector3f& CornerAPosition = BuildData.GetVertexPosition((FaceIdxA * 3) + CornerA);
3523   Объявляет — bool bFoundMatch = false;
3524   Цикл — for (int32 CornerB = 0; CornerB < 3; ++CornerB)
3526     Объявляет — const FVector3f& CornerBPosition = BuildData.GetVertexPosition((FaceIdxB * 3) + CornerB);
3527     Если (PointsEqual(CornerAPosition, CornerBPosition, BuildData.BuildOptions.OverlappingThresholds))
3529       Записывает в bFoundMatch значение true
3530       Выходит из ближайшего цикла или switch — break;
3534   Если (!bFoundMatch)
3536     Возвращает false
3540 Если (FMath::IsNearlyEqual(FVector3f::DotProduct(TriangleTangentZ[FaceIdxA], TriangleTangentZ[FaceIdxB]), -1.0f, KINDA_SMALL_NUMBER))
3542   Возвращает true
3544 Возвращает false
```

<a id="sym-958254"></a>

## FSkeletalMeshUtilityBuilder::Skeletal_ComputeTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3547 · function

```
void FSkeletalMeshUtilityBuilder::Skeletal_ComputeTangents(const FString & SkeletalMeshName,SkeletalMeshBuildData & BuildData,const FOverlappingCorners & OverlappingCorners)
```

AST · строки 3547–3962

```
3553 Объявляет — bool bBlendOverlappingNormals = true;
3554 Объявляет — bool bIgnoreDegenerateTriangles = BuildData.BuildOptions.bRemoveDegenerateTriangles;
3555 Объявляет — bool bComputeWeightedNormals = BuildData.BuildOptions.bComputeWeightedNormals;
3556 Объявляет — bool bUseMikktSpace = BuildData.BuildOptions.bUseMikkTSpace && (BuildData.BuildOptions.bComputeNormals || BuildData.BuildOptions.bComputeTangents);
3558 Объявляет — int32 NumFaces = BuildData.GetNumFaces();
3559 Объявляет — int32 NumWedges = BuildData.GetNumWedges();
3560 Вызывает check(NumFaces * 3 <= NumWedges)
3563 Объявляет — TArray<FVector3f> TriangleTangentX;
3564 Объявляет — TArray<FVector3f> TriangleTangentY;
3565 Объявляет — TArray<FVector3f> TriangleTangentZ;
3567 Вызывает Skeletal_ComputeTriangleTangents( TriangleTangentX, TriangleTangentY, TriangleTangentZ, BuildData, bIgnoreDegenerateTriangles ? SMALL_NUMBER : FLT_MIN )
3575 Объявляет — TArray<int32> FaceIndexToPatchIndex;
3576 Вызывает FaceIndexToPatchIndex.AddZeroed(NumFaces)
3578 Объявляет — const bool bConnectByEdge = true;
3579 Вызывает Skeletal_FillPolygonPatch(BuildData, FaceIndexToPatchIndex, bConnectByEdge)
3581 Объявляет — TArray<FVector3f>& WedgeTangentX = BuildData.GetTangentArray(0);
3582 Объявляет — TArray<FVector3f>& WedgeTangentY = BuildData.GetTangentArray(1);
3583 Объявляет — TArray<FVector3f>& WedgeTangentZ = BuildData.GetTangentArray(2);
3586 Объявляет — TArray<FFanFace> RelevantFacesForCorner[3];
3587 Объявляет — TArray<int32> AdjacentFaces;
3590 Если (WedgeTangentX.Num() != NumWedges)
3592   Вызывает WedgeTangentX.Empty(NumWedges)
3593   Вызывает WedgeTangentX.AddZeroed(NumWedges)
3595 Если (WedgeTangentY.Num() != NumWedges)
3597   Вызывает WedgeTangentY.Empty(NumWedges)
3598   Вызывает WedgeTangentY.AddZeroed(NumWedges)
3600 Если (WedgeTangentZ.Num() != NumWedges)
3602   Вызывает WedgeTangentZ.Empty(NumWedges)
3603   Вызывает WedgeTangentZ.AddZeroed(NumWedges)
3606 Объявляет — bool bIsZeroLengthNormalErrorMessageDisplayed = false;
3608 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
3610   Объявляет — int32 PatchIndex = FaceIndexToPatchIndex[FaceIndex];
3611   Объявляет — int32 WedgeOffset = FaceIndex * 3;
3612   Объявляет — FVector3f CornerPositions[3];
3613   Объявляет — FVector3f CornerTangentX[3];
3614   Объявляет — FVector3f CornerTangentY[3];
3615   Объявляет — FVector3f CornerNormal[3];
3617   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3619     Записывает в CornerTangentX[CornerIndex] значение FVector3f::ZeroVector
3620     Записывает в CornerTangentY[CornerIndex] значение FVector3f::ZeroVector
3621     Записывает в CornerNormal[CornerIndex] значение FVector3f::ZeroVector
3622     Записывает в CornerPositions[CornerIndex] значение BuildData.GetVertexPosition(FaceIndex, CornerIndex)
3623     Вызывает RelevantFacesForCorner[CornerIndex].Reset()
3627   Если (PointsEqual(CornerPositions[0], CornerPositions[1], BuildData.BuildOptions.OverlappingThresholds) || PointsEqual(CornerPositions[0], CornerPositions[2], BuildData.BuildOptions.OverlappingThresholds) || PointsEqual(CornerPositions[1], CornerPositions[2], BuildData.BuildOptions.OverlappingThresholds))
3631     Переходит к следующей итерации — continue;
3635   Объявляет — bool bCornerHasNormal[3] = { 0 };
3636   Объявляет — bool bCornerHasTangents[3] = { 0 };
3637   Объявляет — bool bSkipNTB = true;
3638   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3640     Записывает в bCornerHasNormal[CornerIndex] значение !WedgeTangentZ[WedgeOffset + CornerIndex].IsNearlyZero()
3641     Записывает в bCornerHasTangents[CornerIndex] значение !WedgeTangentX[WedgeOffset + CornerIndex].IsNearlyZero() && !WedgeTangentY[WedgeOffset + CornerIndex].IsNearlyZero()
3644     Если (!bCornerHasNormal[CornerIndex] || (!bUseMikktSpace && !bCornerHasTangents[CornerIndex]))
3646       Записывает в bSkipNTB значение false
3649   Если (bSkipNTB)
3651     Переходит к следующей итерации — continue;
3655   Объявляет — float Determinant = FVector3f::Triple( TriangleTangentX[FaceIndex], TriangleTangentY[FaceIndex], TriangleTangentZ[FaceIndex] );
3662   Вызывает AdjacentFaces.Reset()
3663   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3665     Объявляет — int32 ThisCornerIndex = WedgeOffset + CornerIndex;
3666     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(ThisCornerIndex);
3667     Если (DupVerts.Num() == 0)
3669       Вызывает AdjacentFaces.AddUnique(ThisCornerIndex / 3)
3671     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
3673       Объявляет — int32 PotentialTriangleIndex = DupVerts[k] / 3;
3675       Если (TriangleTangentZ.IsValidIndex(PotentialTriangleIndex))
3677         Объявляет — bool bDegeneratedTriangles = TriangleTangentZ[FaceIndex].IsNearlyZero() || TriangleTangentZ[PotentialTriangleIndex].IsNearlyZero();
3679         Если ((bDegeneratedTriangles || !IsTriangleMirror(BuildData, TriangleTangentZ, FaceIndex, PotentialTriangleIndex)) && PatchIndex == FaceIndexToPatchIndex[PotentialTriangleIndex])
3681           Вызывает AdjacentFaces.AddUnique(PotentialTriangleIndex)
3689   Вызывает AdjacentFaces.Sort()
3692   Цикл — for (int32 AdjacentFaceIndex = 0; AdjacentFaceIndex < AdjacentFaces.Num(); AdjacentFaceIndex++)
3694     Объявляет — int32 OtherFaceIndex = AdjacentFaces[AdjacentFaceIndex];
3695     Цикл — for (int32 OurCornerIndex = 0; OurCornerIndex < 3; OurCornerIndex++)
3697       Если (bCornerHasNormal[OurCornerIndex] && (bUseMikktSpace || bCornerHasTangents[OurCornerIndex]))
3698         Переходит к следующей итерации — continue;
3700       Объявляет — FFanFace NewFanFace;
3701       Объявляет — int32 CommonIndexCount = 0;
3704       Если (FaceIndex == OtherFaceIndex)
3706         Записывает в CommonIndexCount значение 3
3707         Записывает в NewFanFace.LinkedVertexIndex значение OurCornerIndex
3709       Иначе
3712         Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; OtherCornerIndex++)
3714           Если (PointsEqual( CornerPositions[OurCornerIndex], BuildData.GetVertexPosition(OtherFaceIndex, OtherCornerIndex), BuildData.BuildOptions.OverlappingThresholds ))
3720             Операция — CommonIndexCount++
3721             Записывает в NewFanFace.LinkedVertexIndex значение OtherCornerIndex
3727       Если (CommonIndexCount > 0)
3729         Записывает в NewFanFace.FaceIndex значение OtherFaceIndex
3730         Записывает в NewFanFace.bFilled значение (OtherFaceIndex == FaceIndex)
3731         Записывает в NewFanFace.bBlendTangents значение NewFanFace.bFilled
3732         Записывает в NewFanFace.bBlendNormals значение NewFanFace.bFilled
3733         Вызывает RelevantFacesForCorner[OurCornerIndex].Add(NewFanFace)
3740   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3742     Если (bCornerHasNormal[CornerIndex] && (bUseMikktSpace || bCornerHasTangents[CornerIndex]))
3743       Переходит к следующей итерации — continue;
3745     Объявляет — int32 NewConnections;
3746     Тело цикла — do
3748       Записывает в NewConnections значение 0
3749       Цикл — for (int32 OtherFaceIdx = 0; OtherFaceIdx < RelevantFacesForCorner[CornerIndex].Num(); OtherFaceIdx++)
3751         Объявляет — FFanFace& OtherFace = RelevantFacesForCorner[CornerIndex][OtherFaceIdx];
3753         Если (OtherFace.bFilled)
3755           Цикл — for (int32 NextFaceIndex = 0; NextFaceIndex < RelevantFacesForCorner[CornerIndex].Num(); NextFaceIndex++)
3757             Объявляет — FFanFace& NextFace = RelevantFacesForCorner[CornerIndex][NextFaceIndex];
3758             Если (!NextFace.bFilled)
3760               Если ((NextFaceIndex != OtherFaceIdx) && (BuildData.GetFaceSmoothingGroups(NextFace.FaceIndex) & BuildData.GetFaceSmoothingGroups(OtherFace.FaceIndex)))
3763                 Объявляет — int32 CommonVertices = 0;
3764                 Объявляет — int32 CommonTangentVertices = 0;
3765                 Объявляет — int32 CommonNormalVertices = 0;
3766                 Цикл — for (int32 OtherCornerIndex = 0; OtherCornerIndex < 3; OtherCornerIndex++)
3768                   Цикл — for (int32 NextCornerIndex = 0; NextCornerIndex < 3; NextCornerIndex++)
3770                     Объявляет — int32 NextVertexIndex = BuildData.GetVertexIndex(NextFace.FaceIndex, NextCornerIndex);
3771                     Объявляет — int32 OtherVertexIndex = BuildData.GetVertexIndex(OtherFace.FaceIndex, OtherCornerIndex);
3772                     Если (PointsEqual( BuildData.GetVertexPosition(NextFace.FaceIndex, NextCornerIndex), BuildData.GetVertexPosition(OtherFace.FaceIndex, OtherCornerIndex), BuildData.BuildOptions.OverlappingThresholds))
3777                       Операция — CommonVertices++
3778                       Если (!bUseMikktSpace && UVsEqual( BuildData.GetVertexUV(NextFace.FaceIndex, NextCornerIndex, 0), BuildData.GetVertexUV(OtherFace.FaceIndex, OtherCornerIndex, 0), BuildData.BuildOptions.OverlappingThresholds))
3783                         Операция — CommonTangentVertices++
3785                       Если (bBlendOverlappingNormals || NextVertexIndex == OtherVertexIndex)
3788                         Операция — CommonNormalVertices++
3794                 Если (CommonVertices > 1)
3796                   Записывает в NextFace.bFilled значение true
3797                   Записывает в NextFace.bBlendNormals значение (CommonNormalVertices > 1)
3798                   Операция — NewConnections++
3800                   Если (!bUseMikktSpace && OtherFace.bBlendTangents && CommonTangentVertices > 1)
3802                     Объявляет — float OtherDeterminant = FVector3f::Triple( TriangleTangentX[NextFace.FaceIndex], TriangleTangentY[NextFace.FaceIndex], TriangleTangentZ[NextFace.FaceIndex] );
3807                     Если ((Determinant * OtherDeterminant) > 0.0f)
3809                       Записывает в NextFace.bBlendTangents значение true
3746     Условие продолжения — (NewConnections > 0)
3823   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3825     Объявляет — bool bUseProvidedNormal = bCornerHasNormal[CornerIndex];
3826     Объявляет — bool bUseProvidedTangents = !bUseMikktSpace && bCornerHasTangents[CornerIndex];
3827     Если (bUseProvidedNormal)
3829       Записывает в CornerNormal[CornerIndex] значение WedgeTangentZ[WedgeOffset + CornerIndex]
3831     Если (bUseProvidedTangents)
3833       Записывает в CornerTangentX[CornerIndex] значение WedgeTangentX[WedgeOffset + CornerIndex]
3834       Записывает в CornerTangentY[CornerIndex] значение WedgeTangentY[WedgeOffset + CornerIndex]
3837     Если (!bUseProvidedNormal || !bUseProvidedTangents)
3839       Цикл — for (int32 RelevantFaceIdx = 0; RelevantFaceIdx < RelevantFacesForCorner[CornerIndex].Num(); RelevantFaceIdx++)
3841         Объявляет — FFanFace const& RelevantFace = RelevantFacesForCorner[CornerIndex][RelevantFaceIdx];
3842         Если (RelevantFace.bFilled)
3844           Объявляет — int32 OtherFaceIndex = RelevantFace.FaceIndex;
3845           Объявляет — float CornerWeight = 1.0f;
3846           Если (bComputeWeightedNormals)
3848             Объявляет — FVector3f OtherFacePoint[3] = { BuildData.GetVertexPosition(OtherFaceIndex, 0), BuildData.GetVertexPosition(OtherFaceIndex, 1), BuildData.GetVertexPosition(OtherFaceIndex, 2) };
3849             Объявляет — float OtherFaceArea = TriangleUtilities::ComputeTriangleArea(OtherFacePoint[0], OtherFacePoint[1], OtherFacePoint[2]);
3850             Объявляет — int32 OtherFaceCornerIndex = RelevantFace.LinkedVertexIndex;
3851             Объявляет — float OtherFaceAngle = TriangleUtilities::ComputeTriangleCornerAngle(OtherFacePoint[OtherFaceCornerIndex], OtherFacePoint[(OtherFaceCornerIndex + 1) % 3], OtherFacePoint[(OtherFaceCornerIndex + 2) % 3]);
3853             Записывает в CornerWeight значение OtherFaceArea * OtherFaceAngle
3855           Если (!bUseProvidedTangents && RelevantFace.bBlendTangents)
3857             Обновляет CornerTangentX[CornerIndex] операцией += с CornerWeight * TriangleTangentX[OtherFaceIndex]
3858             Обновляет CornerTangentY[CornerIndex] операцией += с CornerWeight * TriangleTangentY[OtherFaceIndex]
3860           Если (!bUseProvidedNormal && RelevantFace.bBlendNormals)
3862             Обновляет CornerNormal[CornerIndex] операцией += с CornerWeight * TriangleTangentZ[OtherFaceIndex]
3866       Если (!WedgeTangentX[WedgeOffset + CornerIndex].IsNearlyZero())
3868         Записывает в CornerTangentX[CornerIndex] значение WedgeTangentX[WedgeOffset + CornerIndex]
3870       Если (!WedgeTangentY[WedgeOffset + CornerIndex].IsNearlyZero())
3872         Записывает в CornerTangentY[CornerIndex] значение WedgeTangentY[WedgeOffset + CornerIndex]
3874       Если (!WedgeTangentZ[WedgeOffset + CornerIndex].IsNearlyZero())
3876         Записывает в CornerNormal[CornerIndex] значение WedgeTangentZ[WedgeOffset + CornerIndex]
3882   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3884     Вызывает CornerNormal[CornerIndex].Normalize()
3885     Если (!bUseMikktSpace)
3889       Если (CornerTangentX[CornerIndex].IsNearlyZero())
3891         Записывает в CornerTangentX[CornerIndex] значение FVector3f::XAxisVector
3893       Если (CornerTangentY[CornerIndex].IsNearlyZero())
3895         Записывает в CornerTangentY[CornerIndex] значение FVector3f::YAxisVector
3897       Вызывает FVector3f::CreateOrthonormalBasis(CornerTangentX[CornerIndex], CornerTangentY[CornerIndex], CornerNormal[CornerIndex])
3901   Объявляет — auto VerifyTangentSpace = [&bIsZeroLengthNormalErrorMessageDisplayed, &BuildData, &SkeletalMeshName](FVector3f& NormalizedVector) { if (NormalizedVector.IsNearlyZero() || NormalizedVector.ContainsNaN()) { NormalizedVector = FVector3f::ZeroVector; //We also notify the log that we compute a zero length normals, so the user is aware of it if (!bIsZeroLengthNormalErrorMessageDisplayed) { bIsZeroLengthNormalErrorMessageDisplayed = true; // add warning message if available, do a log if not FFormatNamedArguments Args; Args.Add(TEXT("SkeletalMeshName"), FText::FromString(SkeletalMeshName)); FText TextMessage = FText::Format(LOCTEXT("Skeletal_ComputeTangents_MikkTSpace_Warning_ZeroLengthNormal", "{SkeletalMeshName} ComputeTangents MikkTSpace function: Compute a zero length normal vector."), Args); if (BuildData.OutWarningMessages) { BuildData.OutWarningMessages->Add(TextMessage); if (BuildData.OutWarningNames) { BuildData.OutWarningNames->Add(FFbxErrors::Generic_Mesh_TangentsComputeError); } } else { UE_LOGF(LogSkeletalMesh, Display, "%ls", *(TextMessage.ToString())); } } } };
3932   Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
3934     Вызывает VerifyTangentSpace(CornerNormal[CornerIndex])
3935     Записывает в WedgeTangentZ[WedgeOffset + CornerIndex] значение CornerNormal[CornerIndex]
3937     Если (!bUseMikktSpace)
3939       Вызывает VerifyTangentSpace(CornerTangentX[CornerIndex])
3940       Записывает в WedgeTangentX[WedgeOffset + CornerIndex] значение CornerTangentX[CornerIndex]
3942       Вызывает VerifyTangentSpace(CornerTangentY[CornerIndex])
3943       Записывает в WedgeTangentY[WedgeOffset + CornerIndex] значение CornerTangentY[CornerIndex]
3948 Если (bUseMikktSpace)
3951   Объявляет — SMikkTSpaceContext MikkTContext;
3952   Записывает в MikkTContext.m_pInterface значение BuildData.GetMikkTInterface()
3953   Записывает в MikkTContext.m_pUserData значение BuildData.GetMikkTUserData()
3956   Вызывает genTangSpaceDefault(&MikkTContext)
3959 Вызывает check(WedgeTangentX.Num() == NumWedges)
3960 Вызывает check(WedgeTangentY.Num() == NumWedges)
3961 Вызывает check(WedgeTangentZ.Num() == NumWedges)
```

<a id="sym-958255"></a>

## FSkeletalMeshUtilityBuilder::Skeletal_ComputeTangents::__anon756388d60302

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3902 · function

```
FSkeletalMeshUtilityBuilder::Skeletal_ComputeTangents::__anon756388d60302(FVector3f& NormalizedVector)
```

Лямбда AST · строки 3902–3929

```
3901 Захват лямбды — [&bIsZeroLengthNormalErrorMessageDisplayed, &BuildData, &SkeletalMeshName]
3903 Если (NormalizedVector.IsNearlyZero() || NormalizedVector.ContainsNaN())
3905   Записывает в NormalizedVector значение FVector3f::ZeroVector
3907   Если (!bIsZeroLengthNormalErrorMessageDisplayed)
3909     Записывает в bIsZeroLengthNormalErrorMessageDisplayed значение true
3912     Объявляет — FFormatNamedArguments Args;
3913     Вызывает Args.Add(TEXT("SkeletalMeshName"), FText::FromString(SkeletalMeshName))
3914     Объявляет — FText TextMessage = FText::Format(LOCTEXT("Skeletal_ComputeTangents_MikkTSpace_Warning_ZeroLengthNormal", "{SkeletalMeshName} ComputeTangents MikkTSpace function: Compute a zero length normal vector."), Args);
3915     Если (BuildData.OutWarningMessages)
3917       Вызывает BuildData.OutWarningMessages->Add(TextMessage)
3918       Если (BuildData.OutWarningNames)
3920         Вызывает BuildData.OutWarningNames->Add(FFbxErrors::Generic_Mesh_TangentsComputeError)
3923     Иначе
3925       Вызывает UE_LOGF(LogSkeletalMesh, Display, "%ls", *(TextMessage.ToString()))
```

<a id="sym-958256"></a>

## FSkeletalMeshUtilityBuilder::PrepareSourceMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 3964 · function

```
bool FSkeletalMeshUtilityBuilder::PrepareSourceMesh(const FString & SkeletalMeshName,SkeletalMeshBuildData & BuildData)
```

AST · строки 3964–4012

```
3966 Вызывает check(Stage == EStage::Uninit)
3968 Вызывает BeginSlowTask()
3970 Объявляет — FOverlappingCorners& OverlappingCorners = *new FOverlappingCorners;
3971 Вызывает LODOverlappingCorners.Add(&OverlappingCorners)
3973 Объявляет — float ComparisonThreshold = THRESH_POINTS_ARE_SAME;
3974 Объявляет — int32 NumWedges = BuildData.GetNumWedges();
3977 Вызывает Skeletal_FindOverlappingCorners(OverlappingCorners, BuildData, ComparisonThreshold)
3980 Объявляет — bool bRecomputeNormals = BuildData.BuildOptions.bComputeNormals;
3981 Объявляет — bool bRecomputeTangents = BuildData.BuildOptions.bComputeTangents;
3984 Если (bRecomputeTangents)
3986   Объявляет — TArray<FVector3f>& TangentX = BuildData.GetTangentArray(0);
3987   Объявляет — TArray<FVector3f>& TangentY = BuildData.GetTangentArray(1);
3989   Вызывает TangentX.Empty(NumWedges)
3990   Вызывает TangentX.AddZeroed(NumWedges)
3991   Вызывает TangentY.Empty(NumWedges)
3992   Вызывает TangentY.AddZeroed(NumWedges)
3994 Если (bRecomputeNormals)
3996   Объявляет — TArray<FVector3f>& TangentZ = BuildData.GetTangentArray(2);
3997   Вызывает TangentZ.Empty(NumWedges)
3998   Вызывает TangentZ.AddZeroed(NumWedges)
4002 Вызывает Skeletal_ComputeTangents(SkeletalMeshName, BuildData, OverlappingCorners)
4005 Вызывает BuildData.ValidateTangentArraySize()
4006 Вызывает check(LODOverlappingCorners.Num() == 1)
4008 Вызывает EndSlowTask()
4010 Записывает в Stage значение EStage::Prepared
4011 Возвращает true
```

<a id="sym-958257"></a>

## FSkeletalMeshUtilityBuilder::GenerateSkeletalRenderMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4014 · function

```
bool FSkeletalMeshUtilityBuilder::GenerateSkeletalRenderMesh(SkeletalMeshBuildData & BuildData)
```

AST · строки 4014–4232

```
4016 Вызывает check(Stage == EStage::Prepared)
4018 Вызывает BeginSlowTask()
4021 Объявляет — TArray<int32> WedgeInfluenceIndices;
4022 Объявляет — TMap<uint32, uint32> VertexIndexToInfluenceIndexMap;
4024 Цикл — for (uint32 LookIdx = 0; LookIdx < (uint32)BuildData.Influences.Num(); LookIdx++)
4027   Если (!VertexIndexToInfluenceIndexMap.Find(BuildData.Influences[LookIdx].VertIndex))
4029     Вызывает VertexIndexToInfluenceIndexMap.Add(BuildData.Influences[LookIdx].VertIndex, LookIdx)
4033 Цикл — for (int32 WedgeIndex = 0; WedgeIndex < BuildData.Wedges.Num(); WedgeIndex++)
4035   Объявляет — uint32* InfluenceIndex = VertexIndexToInfluenceIndexMap.Find(BuildData.Wedges[WedgeIndex].iVertex);
4037   Если (InfluenceIndex)
4039     Вызывает WedgeInfluenceIndices.Add(*InfluenceIndex)
4041   Иначе
4044     Вызывает WedgeInfluenceIndices.Add(0)
4047     Если (BuildData.OutWarningMessages)
4049       Вызывает BuildData.OutWarningMessages->Add(FText::Format(FText::FromString("Missing influence on vert {0}. Weighting it to root."), FText::FromString(FString::FromInt(BuildData.Wedges[WedgeIndex].iVertex))))
4050       Если (BuildData.OutWarningNames)
4052         Вызывает BuildData.OutWarningNames->Add(FFbxErrors::SkeletalMesh_VertMissingInfluences)
4058 Вызывает check(BuildData.Wedges.Num() == WedgeInfluenceIndices.Num())
4060 Объявляет — TArray<FSkeletalMeshVertIndexAndZ> VertIndexAndZ;
4061 Объявляет — TArray<FSoftSkinBuildVertex> RawVertices;
4063 Вызывает VertIndexAndZ.Empty(BuildData.Faces.Num() * 3)
4064 Вызывает RawVertices.Reserve(BuildData.Faces.Num() * 3)
4066 Объявляет — const int32 InfluenceLimit = FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset( BuildData.BuildOptions.BoneInfluenceLimit, BuildData.BuildOptions.TargetPlatform);
4069 Объявляет — bool bIsFirstBoneInfluenceTruncation = true;
4070 Цикл — for (int32 FaceIndex = 0; FaceIndex < BuildData.Faces.Num(); FaceIndex++)
4074   Если (FaceIndex % 5000 == 0)
4076     Вызывает UpdateSlowTask(FaceIndex, BuildData.Faces.Num())
4079   Объявляет — const SkeletalMeshImportData::FMeshFace& Face = BuildData.Faces[FaceIndex];
4081   Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; VertexIndex++)
4083     Объявляет — FSoftSkinBuildVertex Vertex;
4084     Объявляет — const uint32 WedgeIndex = BuildData.GetWedgeIndex(FaceIndex, VertexIndex);
4085     Объявляет — const SkeletalMeshImportData::FMeshWedge& Wedge = BuildData.Wedges[WedgeIndex];
4087     Записывает в Vertex.Position значение BuildData.GetVertexPosition(FaceIndex, VertexIndex)
4089     Объявляет — FVector3f TangentX, TangentY, TangentZ;
4090     Записывает в TangentX значение BuildData.TangentX[WedgeIndex].GetSafeNormal()
4091     Записывает в TangentY значение BuildData.TangentY[WedgeIndex].GetSafeNormal()
4092     Записывает в TangentZ значение BuildData.TangentZ[WedgeIndex].GetSafeNormal()
4095     Вызывает TangentX.Normalize()
4096     Вызывает TangentY.Normalize()
4097     Вызывает TangentZ.Normalize()
4099     Записывает в Vertex.TangentX значение TangentX
4100     Записывает в Vertex.TangentY значение TangentY
4101     Записывает в Vertex.TangentZ значение TangentZ
4103     Цикл — for (int32 UVIndex = 0; UVIndex < MAX_TEXCOORDS; ++UVIndex)
4105       Записывает в Vertex.UVs[UVIndex] значение Wedge.UVs[UVIndex]
4108     Записывает в Vertex.Color значение Wedge.Color
4112     Объявляет — int32 InfIdx = WedgeInfluenceIndices[Face.iWedge[VertexIndex]];
4113     Объявляет — int32 LookIdx = InfIdx;
4115     Объявляет — uint32 InfluenceCount = 0;
4116     Цикл с условием — while (BuildData.Influences.IsValidIndex(LookIdx) && (BuildData.Influences[LookIdx].VertIndex == Wedge.iVertex))
4118       Операция — InfluenceCount++
4119       Операция — LookIdx++
4122     Записывает в InfluenceCount значение FMath::Min<uint32>(InfluenceCount, MAX_TOTAL_INFLUENCES)
4126     Записывает в InfluenceCount значение FMath::Min<uint32>(InfluenceCount, InfluenceLimit)
4129     Если (InfluenceCount > EXTRA_BONE_INFLUENCES && !FGPUBaseSkinVertexFactory::UseUnlimitedBoneInfluences(InfluenceCount, BuildData.BuildOptions.TargetPlatform))
4132       Если (bIsFirstBoneInfluenceTruncation)
4134         Если (BuildData.OutWarningMessages)
4136           Вызывает BuildData.OutWarningMessages->Add(FText::FromString(FString::Printf(TEXT("Skeletal mesh of %d bone influences requires unlimited bone influence mode on. Influence truncated to %d."), InfluenceCount, EXTRA_BONE_INFLUENCES)))
4137           Если (BuildData.OutWarningNames)
4139             Вызывает BuildData.OutWarningNames->Add(FFbxErrors::SkeletalMesh_TooManyInfluences)
4143         Записывает в bIsFirstBoneInfluenceTruncation значение false
4146       Записывает в InfluenceCount значение EXTRA_BONE_INFLUENCES
4149     Объявляет — using namespace UE::AnimationCore;
4152     Объявляет — FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES];
4153     Объявляет — float InfluenceWeights[MAX_TOTAL_INFLUENCES];
4155     Объявляет — int32 ActualInfluenceCount = 0;
4156     Цикл — for (uint32 Index = 0; Index < InfluenceCount; Index++)
4158       Объявляет — const FBoneIndexType BoneIndex = BuildData.Influences[InfIdx + Index].BoneIndex;
4159       Если (BoneIndex >= BuildData.RefSkeleton.GetRawBoneNum())
4160         Переходит к следующей итерации — continue;
4162       Записывает в InfluenceBones[ActualInfluenceCount] значение BoneIndex
4163       Записывает в InfluenceWeights[ActualInfluenceCount] значение (BuildData.Influences[InfIdx + Index].Weight)
4164       Операция — ActualInfluenceCount++
4167     Объявляет — const FBoneWeights BoneWeights = FBoneWeights::Create(InfluenceBones, InfluenceWeights, ActualInfluenceCount);
4169     Вызывает FMemory::Memzero(Vertex.InfluenceBones)
4170     Вызывает FMemory::Memzero(Vertex.InfluenceWeights)
4172     Если (BoneWeights.Num() == 0)
4174       Записывает в Vertex.InfluenceWeights[0] значение std::numeric_limits<uint16>::max()
4176     Иначе
4178       Объявляет — int32 Index = 0;
4179       Перебор — for (FBoneWeight BoneWeight : BoneWeights)
4181         Записывает в Vertex.InfluenceBones[Index] значение BoneWeight.GetBoneIndex()
4182         Записывает в Vertex.InfluenceWeights[Index] значение BoneWeight.GetRawWeight()
4183         Операция — Index++
4189     Записывает в Vertex.PointWedgeIdx значение Wedge.iVertex
4191     Объявляет — int32 RawIndex = RawVertices.Add(Vertex);
4194     Объявляет — FSkeletalMeshVertIndexAndZ IAndZ;
4195     Записывает в IAndZ.Index значение RawIndex
4196     Объявляет — const FVector3f& V = Vertex.Position;
4197     Записывает в IAndZ.Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
4199     Вызывает VertIndexAndZ.Add(IAndZ)
4204 Вызывает SkeletalMeshTools::BuildSkeletalMeshChunks(BuildData.Faces, RawVertices, VertIndexAndZ, BuildData.BuildOptions.OverlappingThresholds, BuildData.Chunks, BuildData.bTooManyVerts)
4207 Объявляет — TMap<uint32, TArray<FBoneIndexType>> AlternateBoneIDs;
4208 Вызывает AlternateBoneIDs.Reserve(BuildData.Points.Num())
4209 Перебор — for (const auto& Kvp : BuildData.LODModel.SkinWeightProfiles)
4211   Объявляет — const FImportedSkinWeightProfileData& ImportedProfileData = Kvp.Value;
4212   Если (ImportedProfileData.SourceModelInfluences.Num() > 0)
4214     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < ImportedProfileData.SourceModelInfluences.Num(); ++InfluenceIndex)
4216       Объявляет — const SkeletalMeshImportData::FVertInfluence& VertInfluence = ImportedProfileData.SourceModelInfluences[InfluenceIndex];
4217       Если (VertInfluence.Weight > 0.0f)
4219         Объявляет — TArray<FBoneIndexType>& BoneMap = AlternateBoneIDs.FindOrAdd(VertInfluence.VertIndex);
4220         Вызывает BoneMap.AddUnique(VertInfluence.BoneIndex)
4226 Вызывает SkeletalMeshTools::ChunkSkinnedVertices(BuildData.Chunks, AlternateBoneIDs, FGPUBaseSkinVertexFactory::GHardwareMaxGPUSkinBones)
4228 Вызывает EndSlowTask()
4230 Записывает в Stage значение EStage::GenerateRendering
4231 Возвращает true
```

<a id="sym-958258"></a>

## FSkeletalMeshUtilityBuilder::BeginSlowTask

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4234 · function

```
void FSkeletalMeshUtilityBuilder::BeginSlowTask()
```

AST · строки 4234–4240

```
4236 Если (IsInGameThread())
4238   Вызывает GWarn->BeginSlowTask(NSLOCTEXT("UnrealEd", "ProcessingSkeletalTriangles", "Processing Mesh Triangles"), true)
```

<a id="sym-958259"></a>

## FSkeletalMeshUtilityBuilder::UpdateSlowTask

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4242 · function

```
void FSkeletalMeshUtilityBuilder::UpdateSlowTask(int32 Numerator,int32 Denominator)
```

AST · строки 4242–4248

```
4244 Если (IsInGameThread())
4246   Вызывает GWarn->StatusUpdate(Numerator, Denominator, NSLOCTEXT("UnrealEd", "ProcessingSkeletalTriangles", "Processing Mesh Triangles"))
```

<a id="sym-958260"></a>

## FSkeletalMeshUtilityBuilder::EndSlowTask

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4250 · function

```
void FSkeletalMeshUtilityBuilder::EndSlowTask()
```

AST · строки 4250–4256

```
4252 Если (IsInGameThread())
4254   Вызывает GWarn->EndSlowTask()
```

<a id="sym-958261"></a>

## FMeshUtilities::BuildSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4270 · function

```
bool FMeshUtilities::BuildSkeletalMesh(FSkeletalMeshLODModel & LODModel,const FString & SkeletalMeshName,const FReferenceSkeleton & RefSkeleton,const TArray<SkeletalMeshImportData::FVertInfluence> & Influences,const TArray<SkeletalMeshImportData::FMeshWedge> & Wedges,const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FVector3f> & Points,const TArray<int32> & PointToOriginalMap,const MeshBuildOptions & BuildOptions,TArray<FText> * OutWarningMessages,TArray<FName> * OutWarningNames)
```

AST · строки 4270–4439

```
4284 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4286   Объявляет — auto UpdateOverlappingVertices = [](FSkeletalMeshLODModel& InLODModel) { // clear first int32 MaxSectionVertices = 0; for (int32 SectionIdx = 0; SectionIdx < InLODModel.Sections.Num(); SectionIdx++) { FSkelMeshSection& CurSection = InLODModel.Sections[SectionIdx]; CurSection.OverlappingVertices.Reset(); MaxSectionVertices = FMath::Max(MaxSectionVertices, CurSection.SoftVertices.Num()); } TArray<FIndexAndZ> VertIndexAndZ; VertIndexAndZ.Reserve(MaxSectionVertices); for (int32 SectionIdx = 0; SectionIdx < InLODModel.Sections.Num(); SectionIdx++) { FSkelMeshSection& CurSection = InLODModel.Sections[SectionIdx]; const int32 NumSoftVertices = CurSection.SoftVertices.Num(); // Create a list of vertex Z/index pairs VertIndexAndZ.Reset(); for (int32 VertIndex = 0; VertIndex < NumSoftVertices; ++VertIndex) { FSoftSkinVertex& SrcVert = CurSection.SoftVertices[VertIndex]; new(VertIndexAndZ)FIndexAndZ(VertIndex, SrcVert.Position); } VertIndexAndZ.Sort(FCompareIndexAndZ()); // Search for duplicates, quickly! for (int32 i = 0; i < VertIndexAndZ.Num(); ++i) { const uint32 SrcVertIndex = VertIndexAndZ[i].Index; const float Z = VertIndexAndZ[i].Z; FSoftSkinVertex& SrcVert = CurSection.SoftVertices[SrcVertIndex]; // only need to search forward, since we add pairs both ways for (int32 j = i + 1; j < VertIndexAndZ.Num(); ++j) { if (FMath::Abs(VertIndexAndZ[j].Z - Z) > THRESH_POINTS_ARE_SAME) break; // can't be any more dups const uint32 IterVertIndex = VertIndexAndZ[j].Index; FSoftSkinVertex& IterVert = CurSection.SoftVertices[IterVertIndex]; if (PointsEqual(SrcVert.Position, IterVert.Position)) { // if so, we add to overlapping vert TArray<int32>& SrcValueArray = CurSection.OverlappingVertices.FindOrAdd(SrcVertIndex); SrcValueArray.Add(IterVertIndex); TArray<int32>& IterValueArray = CurSection.OverlappingVertices.FindOrAdd(IterVertIndex); IterValueArray.Add(SrcVertIndex); } } } } };
4346   Объявляет — SkeletalMeshBuildData BuildData( LODModel, RefSkeleton, Influences, Wedges, Faces, Points, PointToOriginalMap, BuildOptions, OutWarningMessages, OutWarningNames);
4358   Объявляет — FSkeletalMeshUtilityBuilder Builder;
4359   Если (!Builder.PrepareSourceMesh(SkeletalMeshName, BuildData))
4361     Возвращает false
4364   Если (!Builder.GenerateSkeletalRenderMesh(BuildData))
4366     Возвращает false
4370   Вызывает Builder.BeginSlowTask()
4371   Вызывает BuildSkeletalModelFromChunks(BuildData.LODModel, BuildData.RefSkeleton, BuildData.Chunks, BuildData.PointToOriginalMap, BuildOptions.bCacheOptimize)
4372   Вызывает UpdateOverlappingVertices(BuildData.LODModel)
4373   Вызывает Builder.EndSlowTask()
4376   Если (IsInGameThread())
4378     Объявляет — bool bHasBadSections = false;
4379     Цикл — for (int32 SectionIndex = 0; SectionIndex < BuildData.LODModel.Sections.Num(); SectionIndex++)
4381       Объявляет — FSkelMeshSection& Section = BuildData.LODModel.Sections[SectionIndex];
4382       Обновляет bHasBadSections операцией |= с (Section.NumTriangles == 0)
4385       Вызывает UE_LOGF(LogSkeletalMesh, Log, "Section %u: Material=%u, %u triangles", SectionIndex, Section.MaterialIndex, Section.NumTriangles )
4391     Если (bHasBadSections)
4393       Объявляет — FText BadSectionMessage(NSLOCTEXT("UnrealEd", "Error_SkeletalMeshHasBadSections", "Input mesh has a section with no triangles.  This mesh may not render properly."));
4394       Если (BuildData.OutWarningMessages)
4396         Вызывает BuildData.OutWarningMessages->Add(BadSectionMessage)
4397         Если (BuildData.OutWarningNames)
4399           Вызывает BuildData.OutWarningNames->Add(FFbxErrors::SkeletalMesh_SectionWithNoTriangle)
4402       Иначе
4404         Вызывает FMessageDialog::Open(EAppMsgType::Ok, BadSectionMessage)
4408     Если (BuildData.bTooManyVerts)
4410       Объявляет — FText TooManyVertsMessage(NSLOCTEXT("UnrealEd", "Error_SkeletalMeshTooManyVertices", "Input mesh has too many vertices.  The generated mesh will be corrupt!  Consider adding extra materials to split up the source mesh into smaller chunks."));
4412       Если (BuildData.OutWarningMessages)
4414         Вызывает BuildData.OutWarningMessages->Add(TooManyVertsMessage)
4415         Если (BuildData.OutWarningNames)
4417           Вызывает BuildData.OutWarningNames->Add(FFbxErrors::SkeletalMesh_TooManyVertices)
4420       Иначе
4422         Вызывает FMessageDialog::Open(EAppMsgType::Ok, TooManyVertsMessage)
4427   Возвращает true
4428   Ветка препроцессора — #else
4429     Если (OutWarningMessages)
4431       Вызывает OutWarningMessages->Add(FText::FromString(TEXT("Cannot call FMeshUtilities::BuildSkeletalMesh on a console!")))
4433     Иначе
4435       Вызывает UE_LOGF(LogSkeletalMesh, Fatal, "Cannot call FMeshUtilities::BuildSkeletalMesh on a console!")
4437     Возвращает false
```

<a id="sym-958262"></a>

## FMeshUtilities::BuildSkeletalMesh::__anon756388d60402

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4287 · function

```
FMeshUtilities::BuildSkeletalMesh::__anon756388d60402(FSkeletalMeshLODModel& InLODModel)
```

Лямбда AST · строки 4287–4344

```
4286 Захват лямбды — []
4290 Объявляет — int32 MaxSectionVertices = 0;
4292 Цикл — for (int32 SectionIdx = 0; SectionIdx < InLODModel.Sections.Num(); SectionIdx++)
4294   Объявляет — FSkelMeshSection& CurSection = InLODModel.Sections[SectionIdx];
4295   Вызывает CurSection.OverlappingVertices.Reset()
4297   Записывает в MaxSectionVertices значение FMath::Max(MaxSectionVertices, CurSection.SoftVertices.Num())
4300 Объявляет — TArray<FIndexAndZ> VertIndexAndZ;
4301 Вызывает VertIndexAndZ.Reserve(MaxSectionVertices)
4303 Цикл — for (int32 SectionIdx = 0; SectionIdx < InLODModel.Sections.Num(); SectionIdx++)
4305   Объявляет — FSkelMeshSection& CurSection = InLODModel.Sections[SectionIdx];
4306   Объявляет — const int32 NumSoftVertices = CurSection.SoftVertices.Num();
4309   Вызывает VertIndexAndZ.Reset()
4310   Цикл — for (int32 VertIndex = 0; VertIndex < NumSoftVertices; ++VertIndex)
4312     Объявляет — FSoftSkinVertex& SrcVert = CurSection.SoftVertices[VertIndex];
4313     Операция — new(VertIndexAndZ)FIndexAndZ(VertIndex, SrcVert.Position)
4315   Вызывает VertIndexAndZ.Sort(FCompareIndexAndZ())
4318   Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); ++i)
4320     Объявляет — const uint32 SrcVertIndex = VertIndexAndZ[i].Index;
4321     Объявляет — const float Z = VertIndexAndZ[i].Z;
4322     Объявляет — FSoftSkinVertex& SrcVert = CurSection.SoftVertices[SrcVertIndex];
4325     Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); ++j)
4327       Если (FMath::Abs(VertIndexAndZ[j].Z - Z) > THRESH_POINTS_ARE_SAME)
4328         Выходит из ближайшего цикла или switch — break;
4330       Объявляет — const uint32 IterVertIndex = VertIndexAndZ[j].Index;
4331       Объявляет — FSoftSkinVertex& IterVert = CurSection.SoftVertices[IterVertIndex];
4332       Если (PointsEqual(SrcVert.Position, IterVert.Position))
4335         Объявляет — TArray<int32>& SrcValueArray = CurSection.OverlappingVertices.FindOrAdd(SrcVertIndex);
4336         Вызывает SrcValueArray.Add(IterVertIndex)
4338         Объявляет — TArray<int32>& IterValueArray = CurSection.OverlappingVertices.FindOrAdd(IterVertIndex);
4339         Вызывает IterValueArray.Add(SrcVertIndex)
```

<a id="sym-958263"></a>

## TangentFailSafe

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4444 · function

```
void TangentFailSafe(const FVector3f & TriangleTangentX,const FVector3f & TriangleTangentY,const FVector3f & TriangleTangentZ,FVector3f & TangentX,FVector3f & TangentY,FVector3f & TangentZ)
```

AST · строки 4444–4548

```
4447 Объявляет — bool bTangentXZero = TangentX.IsNearlyZero() || TangentX.ContainsNaN();
4448 Объявляет — bool bTangentYZero = TangentY.IsNearlyZero() || TangentY.ContainsNaN();
4449 Объявляет — bool bTangentZZero = TangentZ.IsNearlyZero() || TangentZ.ContainsNaN();
4451 Если (!bTangentXZero && !bTangentYZero && !bTangentZZero)
4454   Завершает вызов без значения
4456 Если (!bTangentZZero)
4458   Если (!bTangentXZero)
4461     Записывает в TangentY значение FVector3f::CrossProduct(TangentZ, TangentX).GetSafeNormal()
4463   Иначе
4463     Если (!bTangentYZero)
4466       Записывает в TangentX значение FVector3f::CrossProduct(TangentY, TangentZ).GetSafeNormal()
4468     Иначе
4471       Записывает в TangentX значение TriangleTangentX.GetSafeNormal()
4472       Записывает в TangentY значение TriangleTangentY.GetSafeNormal()
4475 Иначе
4475   Если (!bTangentXZero)
4477     Если (!bTangentYZero)
4480       Записывает в TangentZ значение FVector3f::CrossProduct(TangentX, TangentY).GetSafeNormal()
4482     Иначе
4485       Записывает в TangentZ значение TriangleTangentZ.GetSafeNormal()
4486       Записывает в TangentY значение TriangleTangentY.GetSafeNormal()
4489   Иначе
4489     Если (!bTangentYZero)
4492       Записывает в TangentX значение TriangleTangentX.GetSafeNormal()
4493       Записывает в TangentZ значение TriangleTangentZ.GetSafeNormal()
4495     Иначе
4498       Записывает в TangentX значение TriangleTangentX.GetSafeNormal()
4499       Записывает в TangentY значение TriangleTangentY.GetSafeNormal()
4500       Записывает в TangentZ значение TriangleTangentZ.GetSafeNormal()
4503 Объявляет — bool bParaXY = FVector3f::Parallel(TangentX, TangentY);
4504 Объявляет — bool bParaYZ = FVector3f::Parallel(TangentY, TangentZ);
4505 Объявляет — bool bParaZX = FVector3f::Parallel(TangentZ, TangentX);
4506 Если (bParaXY || bParaYZ || bParaZX)
4509   Если (bParaXY && !bParaZX)
4511     Записывает в TangentY значение FVector3f::CrossProduct(TangentZ, TangentX).GetSafeNormal()
4513   Иначе
4513     Если (bParaXY && !bParaYZ)
4515       Записывает в TangentX значение FVector3f::CrossProduct(TangentY, TangentZ).GetSafeNormal()
4517     Иначе
4520       Записывает в TangentX значение FVector3f(1.0f, 0.0f, 0.0f)
4521       Записывает в TangentY значение FVector3f(0.0f, 1.0f, 0.0f)
4522       Записывает в TangentZ значение FVector3f(0.0f, 0.0f, 1.0f)
4525 Иначе
4528   Обновляет TangentY операцией -= с TangentX * (TangentX | TangentY)
4529   Вызывает TangentY.Normalize()
4531   Обновляет TangentX операцией -= с TangentZ * (TangentZ | TangentX)
4532   Обновляет TangentY операцией -= с TangentZ * (TangentZ | TangentY)
4534   Вызывает TangentX.Normalize()
4535   Вызывает TangentY.Normalize()
4538   Если (TangentZ.IsNearlyZero() || TangentZ.ContainsNaN() || TangentX.IsNearlyZero() || TangentX.ContainsNaN() || TangentY.IsNearlyZero() || TangentY.ContainsNaN())
4543     Записывает в TangentX значение FVector3f(1.0f, 0.0f, 0.0f)
4544     Записывает в TangentY значение FVector3f(0.0f, 1.0f, 0.0f)
4545     Записывает в TangentZ значение FVector3f(0.0f, 0.0f, 1.0f)
```

<a id="sym-958264"></a>

## NonOpaqueMaterialPredicate

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4550 · function

```
bool NonOpaqueMaterialPredicate(UStaticMeshComponent * InMesh)
```

AST · строки 4550–4563

```
4552 Объявляет — TArray<UMaterialInterface*> OutMaterials;
4553 Вызывает InMesh->GetUsedMaterials(OutMaterials)
4554 Перебор — for (auto Material : OutMaterials)
4556   Если (Material == nullptr || !IsOpaqueBlendMode(*Material))
4558     Возвращает true
4562 Возвращает false
```

<a id="sym-958265"></a>

## FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4565 · function

```
void FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,FRawMesh & OutRawMesh) const
```

AST · строки 4565–4576

```
4568 Если (bRecomputeNormals || bRecomputeTangents)
4570   Объявляет — float ComparisonThreshold = InBuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
4571   Объявляет — FOverlappingCorners OverlappingCorners;
4572   Вызывает FindOverlappingCorners(OverlappingCorners, OutRawMesh, ComparisonThreshold)
4574   Вызывает RecomputeTangentsAndNormalsForRawMesh( bRecomputeTangents, bRecomputeNormals, InBuildSettings, OverlappingCorners, OutRawMesh )
```

<a id="sym-958266"></a>

## FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4578 · function

```
void FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,const FOverlappingCorners & InOverlappingCorners,FRawMesh & OutRawMesh) const
```

AST · строки 4578–4622

```
4580 Объявляет — const int32 NumWedges = OutRawMesh.WedgeIndices.Num();
4583 Если (bRecomputeTangents)
4585   Вызывает OutRawMesh.WedgeTangentX.Empty(NumWedges)
4586   Вызывает OutRawMesh.WedgeTangentX.AddZeroed(NumWedges)
4587   Вызывает OutRawMesh.WedgeTangentY.Empty(NumWedges)
4588   Вызывает OutRawMesh.WedgeTangentY.AddZeroed(NumWedges)
4591 Если (bRecomputeNormals)
4593   Вызывает OutRawMesh.WedgeTangentZ.Empty(NumWedges)
4594   Вызывает OutRawMesh.WedgeTangentZ.AddZeroed(NumWedges)
4598 Если (bRecomputeNormals || bRecomputeTangents)
4601   Объявляет — uint32 TangentOptions = ETangentOptions::BlendOverlappingNormals;
4602   Если (InBuildSettings.bRemoveDegenerates)
4605     Обновляет TangentOptions операцией |= с ETangentOptions::IgnoreDegenerateTriangles
4608   Если (InBuildSettings.bUseMikkTSpace)
4610     Вызывает ComputeTangents_MikkTSpace(OutRawMesh, InOverlappingCorners, TangentOptions)
4612   Иначе
4614     Вызывает ComputeTangents(OutRawMesh, InOverlappingCorners, TangentOptions)
4619 Вызывает check(OutRawMesh.WedgeTangentX.Num() == NumWedges)
4620 Вызывает check(OutRawMesh.WedgeTangentY.Num() == NumWedges)
4621 Вызывает check(OutRawMesh.WedgeTangentZ.Num() == NumWedges)
```

<a id="sym-958267"></a>

## FMeshUtilities::ExtractMeshDataForGeometryCache

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4624 · function

```
void FMeshUtilities::ExtractMeshDataForGeometryCache(FRawMesh & RawMesh,const FMeshBuildSettings & BuildSettings,TArray<FStaticMeshBuildVertex> & OutVertices,TArray<TArray<uint32>> & OutPerSectionIndices,int32 ImportVersion)
```

AST · строки 4624–4698

```
4626 Объявляет — int32 NumWedges = RawMesh.WedgeIndices.Num();
4629 Объявляет — bool bRecomputeNormals = (BuildSettings.bRecomputeNormals) || RawMesh.WedgeTangentZ.Num() == 0;
4630 Объявляет — bool bRecomputeTangents = (BuildSettings.bRecomputeTangents) || RawMesh.WedgeTangentX.Num() == 0 || RawMesh.WedgeTangentY.Num() == 0;
4633 Если (bRecomputeTangents)
4635   Вызывает RawMesh.WedgeTangentX.Empty(NumWedges)
4636   Вызывает RawMesh.WedgeTangentX.AddZeroed(NumWedges)
4637   Вызывает RawMesh.WedgeTangentY.Empty(NumWedges)
4638   Вызывает RawMesh.WedgeTangentY.AddZeroed(NumWedges)
4641 Если (bRecomputeNormals)
4643   Вызывает RawMesh.WedgeTangentZ.Empty(NumWedges)
4644   Вызывает RawMesh.WedgeTangentZ.AddZeroed(NumWedges)
4648 Объявляет — FOverlappingCorners OverlappingCorners;
4649 Если (bRecomputeNormals || bRecomputeTangents)
4651   Объявляет — float ComparisonThreshold = GetComparisonThreshold(BuildSettings);
4652   Вызывает FindOverlappingCorners(OverlappingCorners, RawMesh, ComparisonThreshold)
4655   Объявляет — uint32 TangentOptions = ETangentOptions::BlendOverlappingNormals;
4656   Если (BuildSettings.bRemoveDegenerates)
4659     Обновляет TangentOptions операцией |= с ETangentOptions::IgnoreDegenerateTriangles
4661   Если (BuildSettings.bUseMikkTSpace)
4663     Вызывает ComputeTangents_MikkTSpace(RawMesh, OverlappingCorners, TangentOptions)
4665   Иначе
4667     Вызывает ComputeTangents(RawMesh, OverlappingCorners, TangentOptions)
4672 Вызывает check(RawMesh.WedgeTangentX.Num() == NumWedges)
4673 Вызывает check(RawMesh.WedgeTangentY.Num() == NumWedges)
4674 Вызывает check(RawMesh.WedgeTangentZ.Num() == NumWedges)
4676 Объявляет — TArray<int32> OutWedgeMap;
4678 Объявляет — int32 MaxMaterialIndex = 1;
4679 Цикл — for (int32 FaceIndex = 0; FaceIndex < RawMesh.FaceMaterialIndices.Num(); FaceIndex++)
4681   Записывает в MaxMaterialIndex значение FMath::Max<int32>(RawMesh.FaceMaterialIndices[FaceIndex], MaxMaterialIndex)
4684 Объявляет — TMap<uint32, uint32> MaterialToSectionMapping;
4685 Цикл — for (int32 i = 0; i <= MaxMaterialIndex; ++i)
4687   Вызывает OutPerSectionIndices.Push(TArray<uint32>())
4688   Вызывает MaterialToSectionMapping.Add(i, i)
4691 Вызывает BuildStaticMeshVertexAndIndexBuffers(OutVertices, OutPerSectionIndices, OutWedgeMap, RawMesh, OverlappingCorners, MaterialToSectionMapping, KINDA_SMALL_NUMBER, (FVector3f)BuildSettings.BuildScale3D, ImportVersion)
4693 Если (RawMesh.WedgeIndices.Num() < 100000 * 3)
4695   Вызывает CacheOptimizeVertexAndIndexBuffer(OutVertices, OutPerSectionIndices, OutWedgeMap)
4696   Вызывает check(OutWedgeMap.Num() == RawMesh.WedgeIndices.Num())
```

<a id="sym-958268"></a>

## FMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4704 · function

```
void FMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,TArray<FBox2D> & OutBounds) const
```

AST · строки 4704–4734

```
4706 Объявляет — TArray<FSoftSkinVertex> Vertices;
4707 Вызывает LODModel.GetVertices(Vertices)
4709 Объявляет — const uint32 SectionCount = (uint32)LODModel.NumNonClothingSections();
4711 Вызывает check(OutBounds.Num() != 0)
4713 Цикл — for (uint32 SectionIndex = 0; SectionIndex < SectionCount; ++SectionIndex)
4715   Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
4716   Объявляет — const uint32 FirstIndex = Section.BaseIndex;
4717   Объявляет — const uint32 LastIndex = FirstIndex + Section.NumTriangles * 3;
4718   Объявляет — const int32 MaterialIndex = Section.MaterialIndex;
4720   Если (OutBounds.Num() <= MaterialIndex)
4722     Вызывает OutBounds.SetNumZeroed(MaterialIndex + 1)
4725   Цикл — for (uint32 Index = FirstIndex; Index < LastIndex; ++Index)
4727     Объявляет — uint32 VertexIndex = LODModel.IndexBuffer[Index];
4728     Объявляет — FSoftSkinVertex& Vertex = Vertices[VertexIndex];
4730     Объявляет — FVector2D TexCoord = FVector2D(Vertex.UVs[0]);
4731     Обновляет OutBounds[MaterialIndex] операцией += с TexCoord
```

<a id="sym-958269"></a>

## FMeshUtilities::RemoveBonesFromMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4736 · function

```
bool FMeshUtilities::RemoveBonesFromMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex,const TArray<FName> * BoneNamesToRemove) const
```

AST · строки 4736–4742

```
4738 Объявляет — IMeshBoneReductionModule& MeshBoneReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshBoneReductionModule>("MeshBoneReduction");
4739 Объявляет — IMeshBoneReduction * MeshBoneReductionInterface = MeshBoneReductionModule.GetMeshBoneReductionInterface();
4741 Возвращает MeshBoneReductionInterface->ReduceBoneCounts(SkeletalMesh, LODIndex, BoneNamesToRemove)
```

<a id="sym-958270"></a>

## FMeshUtilities::GetBoneReductionData

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4744 · function

```
bool FMeshUtilities::GetBoneReductionData(const USkeletalMesh * SkeletalMesh,int32 LODIndex,TMap<uint16,uint16> & OutBonesToReplace) const
```

AST · строки 4744–4750

```
4746 Объявляет — IMeshBoneReductionModule& MeshBoneReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshBoneReductionModule>("MeshBoneReduction");
4747 Объявляет — IMeshBoneReduction* MeshBoneReductionInterface = MeshBoneReductionModule.GetMeshBoneReductionInterface();
4749 Возвращает MeshBoneReductionInterface ? MeshBoneReductionInterface->GetBoneReductionData(SkeletalMesh, LODIndex, OutBonesToReplace) : false
```

<a id="sym-958271"></a>

## FMeshSimplifcationSettingsCustomization::MakeInstance

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4755 · function

```
TSharedRef<IDetailCustomization> FMeshSimplifcationSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMeshSimplifcationSettingsCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4755–4758

```
4757 Возвращает MakeShareable( new FMeshSimplifcationSettingsCustomization )
```

<a id="sym-958272"></a>

## FMeshSimplifcationSettingsCustomization::CustomizeDetails

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4760 · function

```
void FMeshSimplifcationSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 4760–4787

```
4762 Записывает в MeshReductionModuleProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshSimplificationSettings, MeshReductionModuleName))
4764 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("General"));
4766 Объявляет — IDetailPropertyRow& PropertyRow = Category.AddProperty(MeshReductionModuleProperty);
4768 Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget();
4769 Операция — WidgetRow.NameContent() [ MeshReductionModuleProperty->CreatePropertyNameWidget() ]
4774 Операция — WidgetRow.ValueContent() .MaxDesiredWidth(0) [ SNew(SComboButton) .OnGetMenuContent(this, &FMeshSimplifcationSettingsCustomization::GenerateMeshSimplifierMenu) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FMeshSimplifcationSettingsCustomization::GetCurrentMeshSimplifierName) ] ]
```

<a id="sym-958273"></a>

## FMeshSimplifcationSettingsCustomization::GetCurrentMeshSimplifierName

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4790 · function

```
FText FMeshSimplifcationSettingsCustomization::GetCurrentMeshSimplifierName() const
```

AST · строки 4790–4803

```
4792 Если (MeshReductionModuleProperty->IsValidHandle())
4794   Объявляет — FText Name;
4795   Вызывает MeshReductionModuleProperty->GetValueAsDisplayText(Name)
4797   Возвращает Name
4799 Иначе
4801   Возвращает LOCTEXT("AutomaticMeshReductionPlugin", "Automatic")
```

<a id="sym-958274"></a>

## FMeshSimplifcationSettingsCustomization::GenerateMeshSimplifierMenu

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4805 · function

```
TSharedRef<SWidget> FMeshSimplifcationSettingsCustomization::GenerateMeshSimplifierMenu() const
```

AST · строки 4805–4839

```
4807 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
4809 Объявляет — TArray<FName> ModuleNames;
4810 Вызывает FModuleManager::Get().FindModules(TEXT("*MeshReduction"), ModuleNames)
4812 Если (ModuleNames.Num() > 0)
4814   Перебор — for(FName ModuleName : ModuleNames)
4816     Объявляет — IMeshReductionModule& Module = FModuleManager::LoadModuleChecked<IMeshReductionModule>(ModuleName);
4818     Объявляет — IMeshReduction* StaticMeshReductionInterface = Module.GetStaticMeshReductionInterface();
4820     Если (StaticMeshReductionInterface)
4822       Объявляет — FUIAction UIAction;
4823       Вызывает UIAction.ExecuteAction.BindSP(const_cast<FMeshSimplifcationSettingsCustomization*>(this), &FMeshSimplifcationSettingsCustomization::OnMeshSimplificationModuleChosen, ModuleName)
4824       Вызывает UIAction.GetActionCheckState.BindSP(const_cast<FMeshSimplifcationSettingsCustomization*>(this), &FMeshSimplifcationSettingsCustomization::IsMeshSimplificationModuleChosen, ModuleName)
4826       Вызывает MenuBuilder.AddMenuEntry(FText::FromName(ModuleName), FText::GetEmpty(), FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
4830   Вызывает MenuBuilder.AddMenuSeparator()
4834 Объявляет — FUIAction OpenMarketplaceAction;
4835 Вызывает OpenMarketplaceAction.ExecuteAction.BindSP(const_cast<FMeshSimplifcationSettingsCustomization*>(this), &FMeshSimplifcationSettingsCustomization::OnFindReductionPluginsClicked)
4836 Объявляет — FSlateIcon Icon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenMarketplace.Menu");
4837 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FindMoreReductionPluginsLink", "Search the Marketplace"), LOCTEXT("FindMoreReductionPluginsLink_Tooltip", "Opens the Marketplace to find more mesh reduction plugins"), Icon, OpenMarketplaceAction)
4838 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-958275"></a>

## FMeshSimplifcationSettingsCustomization::OnMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4841 · function

```
void FMeshSimplifcationSettingsCustomization::OnMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 4841–4847

```
4843 Если (MeshReductionModuleProperty->IsValidHandle())
4845   Вызывает MeshReductionModuleProperty->SetValue(ModuleName)
```

<a id="sym-958276"></a>

## FMeshSimplifcationSettingsCustomization::IsMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4849 · function

```
ECheckBoxState FMeshSimplifcationSettingsCustomization::IsMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 4849–4859

```
4851 Если (MeshReductionModuleProperty->IsValidHandle())
4853   Объявляет — FName CurrentModuleName;
4854   Вызывает MeshReductionModuleProperty->GetValue(CurrentModuleName)
4855   Возвращает CurrentModuleName == ModuleName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
4858 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-958277"></a>

## FMeshSimplifcationSettingsCustomization::OnFindReductionPluginsClicked

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4861 · function

```
void FMeshSimplifcationSettingsCustomization::OnFindReductionPluginsClicked()
```

AST · строки 4861–4867

```
4863 Объявляет — FString URL;
4864 Вызывает FUnrealEdMisc::Get().GetURL(TEXT("MeshSimplificationPluginsURL"), URL)
4866 Вызывает FUnrealEdMisc::Get().OpenMarketplace(URL)
```

<a id="sym-958278"></a>

## FSkeletalMeshSimplificationSettingsCustomization::MakeInstance

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4875 · function

```
TSharedRef<IDetailCustomization> FSkeletalMeshSimplificationSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalMeshSimplificationSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4875–4878

```
4877 Возвращает MakeShareable(new FSkeletalMeshSimplificationSettingsCustomization)
```

<a id="sym-958279"></a>

## FSkeletalMeshSimplificationSettingsCustomization::CustomizeDetails

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4880 · function

```
void FSkeletalMeshSimplificationSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 4880–4907

```
4882 Записывает в SkeletalMeshReductionModuleProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletalMeshSimplificationSettings, SkeletalMeshReductionModuleName))
4884 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("General"));
4886 Объявляет — IDetailPropertyRow& PropertyRow = Category.AddProperty(SkeletalMeshReductionModuleProperty);
4888 Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget();
4889 Операция — WidgetRow.NameContent() [ SkeletalMeshReductionModuleProperty->CreatePropertyNameWidget() ]
4894 Операция — WidgetRow.ValueContent() .MaxDesiredWidth(0) [ SNew(SComboButton) .OnGetMenuContent(this, &FSkeletalMeshSimplificationSettingsCustomization::GenerateSkeletalMeshSimplifierMenu) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshSimplificationSettingsCustomization::GetCurrentSkeletalMeshSimplifierName) ] ]
```

<a id="sym-958280"></a>

## FSkeletalMeshSimplificationSettingsCustomization::GetCurrentSkeletalMeshSimplifierName

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4910 · function

```
FText FSkeletalMeshSimplificationSettingsCustomization::GetCurrentSkeletalMeshSimplifierName() const
```

AST · строки 4910–4923

```
4912 Если (SkeletalMeshReductionModuleProperty->IsValidHandle())
4914   Объявляет — FText Name;
4915   Вызывает SkeletalMeshReductionModuleProperty->GetValueAsDisplayText(Name)
4917   Возвращает Name
4919 Иначе
4921   Возвращает LOCTEXT("AutomaticSkeletalMeshReductionPlugin", "Automatic")
```

<a id="sym-958281"></a>

## FSkeletalMeshSimplificationSettingsCustomization::GenerateSkeletalMeshSimplifierMenu

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4925 · function

```
TSharedRef<SWidget> FSkeletalMeshSimplificationSettingsCustomization::GenerateSkeletalMeshSimplifierMenu() const
```

AST · строки 4925–4959

```
4927 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
4929 Объявляет — TArray<FName> ModuleNames;
4930 Вызывает FModuleManager::Get().FindModules(TEXT("*MeshReduction"), ModuleNames)
4932 Если (ModuleNames.Num() > 0)
4934   Перебор — for (FName ModuleName : ModuleNames)
4936     Объявляет — IMeshReductionModule& Module = FModuleManager::LoadModuleChecked<IMeshReductionModule>(ModuleName);
4938     Объявляет — IMeshReduction* SkeletalMeshReductionInterface = Module.GetSkeletalMeshReductionInterface();
4940     Если (SkeletalMeshReductionInterface)
4942       Объявляет — FUIAction UIAction;
4943       Вызывает UIAction.ExecuteAction.BindSP(const_cast<FSkeletalMeshSimplificationSettingsCustomization*>(this), &FSkeletalMeshSimplificationSettingsCustomization::OnSkeletalMeshSimplificationModuleChosen, ModuleName)
4944       Вызывает UIAction.GetActionCheckState.BindSP(const_cast<FSkeletalMeshSimplificationSettingsCustomization*>(this), &FSkeletalMeshSimplificationSettingsCustomization::IsSkeletalMeshSimplificationModuleChosen, ModuleName)
4946       Вызывает MenuBuilder.AddMenuEntry(FText::FromName(ModuleName), FText::GetEmpty(), FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
4950   Вызывает MenuBuilder.AddMenuSeparator()
4954 Объявляет — FUIAction OpenMarketplaceAction;
4955 Вызывает OpenMarketplaceAction.ExecuteAction.BindSP(const_cast<FSkeletalMeshSimplificationSettingsCustomization*>(this), &FSkeletalMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked)
4956 Объявляет — FSlateIcon Icon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenMarketplace.Menu");
4957 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FindMoreReductionPluginsLink", "Search the Marketplace"), LOCTEXT("FindMoreReductionPluginsLink_Tooltip", "Opens the Marketplace to find more mesh reduction plugins"), Icon, OpenMarketplaceAction)
4958 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-958282"></a>

## FSkeletalMeshSimplificationSettingsCustomization::OnSkeletalMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4961 · function

```
void FSkeletalMeshSimplificationSettingsCustomization::OnSkeletalMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 4961–4967

```
4963 Если (SkeletalMeshReductionModuleProperty->IsValidHandle())
4965   Вызывает SkeletalMeshReductionModuleProperty->SetValue(ModuleName)
```

<a id="sym-958283"></a>

## FSkeletalMeshSimplificationSettingsCustomization::IsSkeletalMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4969 · function

```
ECheckBoxState FSkeletalMeshSimplificationSettingsCustomization::IsSkeletalMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 4969–4979

```
4971 Если (SkeletalMeshReductionModuleProperty->IsValidHandle())
4973   Объявляет — FName CurrentModuleName;
4974   Вызывает SkeletalMeshReductionModuleProperty->GetValue(CurrentModuleName)
4975   Возвращает CurrentModuleName == ModuleName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
4978 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-958284"></a>

## FSkeletalMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4981 · function

```
void FSkeletalMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked()
```

AST · строки 4981–4987

```
4983 Объявляет — FString URL;
4984 Вызывает FUnrealEdMisc::Get().GetURL(TEXT("MeshSimplificationPluginsURL"), URL)
4986 Вызывает FUnrealEdMisc::Get().OpenMarketplace(URL)
```

<a id="sym-958285"></a>

## FProxyLODMeshSimplificationSettingsCustomization::MakeInstance

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 4995 · function

```
TSharedRef<IDetailCustomization> FProxyLODMeshSimplificationSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FProxyLODMeshSimplificationSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4995–4998

```
4997 Возвращает MakeShareable(new FProxyLODMeshSimplificationSettingsCustomization)
```

<a id="sym-958286"></a>

## FProxyLODMeshSimplificationSettingsCustomization::CustomizeDetails

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5000 · function

```
void FProxyLODMeshSimplificationSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 5000–5027

```
5002 Записывает в ProxyLODMeshReductionModuleProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UProxyLODMeshSimplificationSettings, ProxyLODMeshReductionModuleName))
5004 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("General"));
5006 Объявляет — IDetailPropertyRow& PropertyRow = Category.AddProperty(ProxyLODMeshReductionModuleProperty);
5008 Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget();
5009 Операция — WidgetRow.NameContent() [ ProxyLODMeshReductionModuleProperty->CreatePropertyNameWidget() ]
5014 Операция — WidgetRow.ValueContent() .MaxDesiredWidth(0) [ SNew(SComboButton) .OnGetMenuContent(this, &FProxyLODMeshSimplificationSettingsCustomization::GenerateProxyLODMeshSimplifierMenu) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FProxyLODMeshSimplificationSettingsCustomization::GetCurrentProxyLODMeshSimplifierName) ] ]
```

<a id="sym-958287"></a>

## FProxyLODMeshSimplificationSettingsCustomization::GetCurrentProxyLODMeshSimplifierName

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5030 · function

```
FText FProxyLODMeshSimplificationSettingsCustomization::GetCurrentProxyLODMeshSimplifierName() const
```

AST · строки 5030–5043

```
5032 Если (ProxyLODMeshReductionModuleProperty->IsValidHandle())
5034   Объявляет — FText Name;
5035   Вызывает ProxyLODMeshReductionModuleProperty->GetValueAsDisplayText(Name)
5037   Возвращает Name
5039 Иначе
5041   Возвращает LOCTEXT("AutomaticProxyLODMeshReductionPlugin", "Automatic")
```

<a id="sym-958288"></a>

## FProxyLODMeshSimplificationSettingsCustomization::GenerateProxyLODMeshSimplifierMenu

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5045 · function

```
TSharedRef<SWidget> FProxyLODMeshSimplificationSettingsCustomization::GenerateProxyLODMeshSimplifierMenu() const
```

AST · строки 5045–5079

```
5047 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
5049 Объявляет — TArray<FName> ModuleNames;
5050 Вызывает FModuleManager::Get().FindModules(TEXT("*MeshReduction"), ModuleNames)
5052 Если (ModuleNames.Num() > 0)
5054   Перебор — for (FName ModuleName : ModuleNames)
5056     Объявляет — IMeshReductionModule& Module = FModuleManager::LoadModuleChecked<IMeshReductionModule>(ModuleName);
5058     Объявляет — IMeshMerging* MeshMergingInterface = Module.GetMeshMergingInterface();
5060     Если (MeshMergingInterface)
5062       Объявляет — FUIAction UIAction;
5063       Вызывает UIAction.ExecuteAction.BindSP(const_cast<FProxyLODMeshSimplificationSettingsCustomization*>(this), &FProxyLODMeshSimplificationSettingsCustomization::OnProxyLODMeshSimplificationModuleChosen, ModuleName)
5064       Вызывает UIAction.GetActionCheckState.BindSP(const_cast<FProxyLODMeshSimplificationSettingsCustomization*>(this), &FProxyLODMeshSimplificationSettingsCustomization::IsProxyLODMeshSimplificationModuleChosen, ModuleName)
5066       Вызывает MenuBuilder.AddMenuEntry(FText::FromName(ModuleName), FText::GetEmpty(), FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
5070   Вызывает MenuBuilder.AddMenuSeparator()
5074 Объявляет — FUIAction OpenMarketplaceAction;
5075 Вызывает OpenMarketplaceAction.ExecuteAction.BindSP(const_cast<FProxyLODMeshSimplificationSettingsCustomization*>(this), &FProxyLODMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked)
5076 Объявляет — FSlateIcon Icon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.OpenMarketplace.Menu");
5077 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FindMoreReductionPluginsLink", "Search the Marketplace"), LOCTEXT("FindMoreReductionPluginsLink_Tooltip", "Opens the Marketplace to find more mesh reduction plugins"), Icon, OpenMarketplaceAction)
5078 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-958289"></a>

## FProxyLODMeshSimplificationSettingsCustomization::OnProxyLODMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5081 · function

```
void FProxyLODMeshSimplificationSettingsCustomization::OnProxyLODMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 5081–5087

```
5083 Если (ProxyLODMeshReductionModuleProperty->IsValidHandle())
5085   Вызывает ProxyLODMeshReductionModuleProperty->SetValue(ModuleName)
```

<a id="sym-958290"></a>

## FProxyLODMeshSimplificationSettingsCustomization::IsProxyLODMeshSimplificationModuleChosen

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5089 · function

```
ECheckBoxState FProxyLODMeshSimplificationSettingsCustomization::IsProxyLODMeshSimplificationModuleChosen(FName ModuleName)
```

AST · строки 5089–5099

```
5091 Если (ProxyLODMeshReductionModuleProperty->IsValidHandle())
5093   Объявляет — FName CurrentModuleName;
5094   Вызывает ProxyLODMeshReductionModuleProperty->GetValue(CurrentModuleName)
5095   Возвращает CurrentModuleName == ModuleName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
5098 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-958291"></a>

## FProxyLODMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5101 · function

```
void FProxyLODMeshSimplificationSettingsCustomization::OnFindReductionPluginsClicked()
```

AST · строки 5101–5107

```
5103 Объявляет — FString URL;
5104 Вызывает FUnrealEdMisc::Get().GetURL(TEXT("MeshSimplificationPluginsURL"), URL)
5106 Вызывает FUnrealEdMisc::Get().OpenMarketplace(URL)
```

<a id="sym-958292"></a>

## FMeshUtilities::StartupModule

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5116 · function

```
void FMeshUtilities::StartupModule()
```

AST · строки 5116–5159

```
5118 Вызывает FModuleManager::Get().LoadModule("MaterialBaking")
5119 Вызывает FModuleManager::Get().LoadModule(TEXT("MeshMergeUtilities"))
5120 Вызывает FModuleManager::Get().LoadModule(TEXT("MeshBoneReduction"))
5122 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
5124 Вызывает PropertyEditorModule.RegisterCustomClassLayout("MeshSimplificationSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FMeshSimplifcationSettingsCustomization::MakeInstance))
5125 Вызывает PropertyEditorModule.RegisterCustomClassLayout("SkeletalMeshSimplificationSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalMeshSimplificationSettingsCustomization::MakeInstance))
5126 Вызывает PropertyEditorModule.RegisterCustomClassLayout("ProxyLODMeshSimplificationSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FProxyLODMeshSimplificationSettingsCustomization::MakeInstance))
5128 Объявляет — static const TConsoleVariableData<int32>* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.TriangleOrderOptimization"));
5130 Записывает в bDisableTriangleOrderOptimization значение (CVar->GetValueOnGameThread() == 2)
5132 Записывает в bUsingNvTriStrip значение !bDisableTriangleOrderOptimization && (CVar->GetValueOnGameThread() == 0)
5134 Объявляет — IMeshReductionManagerModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
5135 Объявляет — IMeshReduction* StaticMeshReduction = Module.GetStaticMeshReductionInterface();
5139 Записывает в VersionString значение FString::Printf( TEXT("%s%s%s"), MESH_UTILITIES_VER, StaticMeshReduction ? *StaticMeshReduction->GetVersionString() : TEXT(""), bUsingNvTriStrip ? TEXT("_NvTriStrip") : TEXT("") )
5147 Записывает в ModuleLoadedDelegateHandle значение FModuleManager::Get().OnModulesChanged().AddLambda([this](FName InModuleName, EModuleChangeReason InChangeReason) { if (InChangeReason == EModuleChangeReason::ModuleLoaded) { if (InModuleName == "LevelEditor") { AddLevelViewportMenuExtender(); } } })
5158 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FMeshUtilities::RegisterMenus))
```

<a id="sym-958293"></a>

## FMeshUtilities::StartupModule::__anon756388d60502

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5148 · function

```
FMeshUtilities::StartupModule::__anon756388d60502(FName InModuleName, EModuleChangeReason InChangeReason)
```

Лямбда AST · строки 5148–5156

```
5147 Захват лямбды — [this]
5149 Если (InChangeReason == EModuleChangeReason::ModuleLoaded)
5151   Если (InModuleName == "LevelEditor")
5153     Вызывает AddLevelViewportMenuExtender()
```

<a id="sym-958294"></a>

## FMeshUtilities::ShutdownModule

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5161 · function

```
void FMeshUtilities::ShutdownModule()
```

AST · строки 5161–5179

```
5163 Вызывает UToolMenus::UnRegisterStartupCallback(this)
5164 Вызывает UToolMenus::UnregisterOwner(this)
5166 Объявляет — static const FName PropertyEditorModuleName("PropertyEditor");
5167 Если (FModuleManager::Get().IsModuleLoaded(PropertyEditorModuleName))
5169   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
5171   Вызывает PropertyEditorModule.UnregisterCustomClassLayout("MeshSimplificationSettings")
5172   Вызывает PropertyEditorModule.UnregisterCustomClassLayout("SkeletalMeshSimplificationSettings")
5173   Вызывает PropertyEditorModule.UnregisterCustomClassLayout("ProxyLODMeshSimplificationSettings")
5176 Вызывает RemoveLevelViewportMenuExtender()
5177 Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleLoadedDelegateHandle)
5178 Вызывает VersionString.Empty()
```

<a id="sym-958295"></a>

## FMeshUtilities::RegisterMenus

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5181 · function

```
void FMeshUtilities::RegisterMenus()
```

AST · строки 5181–5187

```
5183 Вызывает AddMakeStaticMeshEntryToToolMenu("AssetEditor.AnimationEditor.ToolBar")
5184 Вызывает AddMakeStaticMeshEntryToToolMenu("AssetEditor.AnimationBlueprintEditor.MainMenu.Tools")
5185 Вызывает AddMakeStaticMeshEntryToToolMenu("AssetEditor.SkeletalMeshEditor.ToolBar")
5186 Вызывает AddMakeStaticMeshEntryToToolMenu("AssetEditor.SkeletonEditor.ToolBar")
```

<a id="sym-958296"></a>

## FMeshUtilities::GenerateUniqueUVsForSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5189 · function

```
bool FMeshUtilities::GenerateUniqueUVsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

AST · строки 5189–5257

```
5192 Объявляет — TArray<FSoftSkinVertex> Vertices;
5193 Вызывает LODModel.GetVertices(Vertices)
5195 Объявляет — int32 NumCorners = LODModel.IndexBuffer.Num();
5198 Объявляет — FRawMesh TempMesh;
5199 Вызывает TempMesh.WedgeIndices.AddUninitialized(NumCorners)
5200 Вызывает TempMesh.WedgeTexCoords[0].AddUninitialized(NumCorners)
5201 Вызывает TempMesh.VertexPositions.AddUninitialized(NumCorners)
5205 Объявляет — TArray<int32> LastWedgeCorner;
5206 Вызывает LastWedgeCorner.AddUninitialized(Vertices.Num())
5207 Объявляет — TArray<int32> PrevCorner;
5208 Вызывает PrevCorner.AddUninitialized(NumCorners)
5209 Цикл — for (int32 Index = 0; Index < Vertices.Num(); Index++)
5211   Записывает в LastWedgeCorner[Index] значение -1
5214 Цикл — for (int32 Index = 0; Index < NumCorners; Index++)
5217   Объявляет — int32 VertexIndex = LODModel.IndexBuffer[Index];
5218   Объявляет — FSoftSkinVertex& Vertex = Vertices[VertexIndex];
5219   Записывает в TempMesh.WedgeIndices[Index] значение Index
5220   Записывает в TempMesh.WedgeTexCoords[0][Index] значение Vertex.UVs[0]
5221   Записывает в TempMesh.VertexPositions[Index] значение Vertex.Position
5223   Объявляет — int32 PrevCornerIndex = LastWedgeCorner[VertexIndex];
5224   Записывает в LastWedgeCorner[VertexIndex] значение Index
5225   Записывает в PrevCorner[Index] значение PrevCornerIndex
5229 Объявляет — FOverlappingCorners OverlappingCorners;
5230 Вызывает OverlappingCorners.Init(NumCorners)
5231 Цикл — for (int32 Index = 0; Index < NumCorners; Index++)
5233   Объявляет — int VertexIndex = LODModel.IndexBuffer[Index];
5234   Цикл — for (int32 CornerIndex = LastWedgeCorner[VertexIndex]; CornerIndex >= 0; CornerIndex = PrevCorner[CornerIndex])
5236     Если (CornerIndex != Index)
5238       Вызывает OverlappingCorners.Add(Index, CornerIndex)
5242 Вызывает OverlappingCorners.FinishAdding()
5245 Объявляет — FLayoutUVRawMeshView TempMeshView(TempMesh, 0, 1);
5246 Объявляет — FLayoutUV Packer(TempMeshView);
5247 Вызывает Packer.FindCharts(OverlappingCorners)
5249 Объявляет — bool bPackSuccess = Packer.FindBestPacking(FMath::Clamp(TextureResolution / 4, 32, 512));
5250 Если (bPackSuccess)
5252   Вызывает Packer.CommitPackedUVs()
5254   Записывает в OutTexCoords значение TempMesh.WedgeTexCoords[1]
5256 Возвращает bPackSuccess
```

<a id="sym-958297"></a>

## FMeshUtilities::CalculateTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5259 · function

```
void FMeshUtilities::CalculateTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutNormals) const
```

AST · строки 5259–5274

```
5261 Объявляет — const float ComparisonThreshold = (InTangentOptions & ETangentOptions::IgnoreDegenerateTriangles) ? THRESH_POINTS_ARE_SAME : 0.0f;
5263 Объявляет — FOverlappingCorners OverlappingCorners;
5264 Вызывает FindOverlappingCorners(OverlappingCorners, InVertices, InIndices, ComparisonThreshold)
5266 Если (InTangentOptions & ETangentOptions::UseMikkTSpace)
5268   Вызывает ComputeTangents_MikkTSpace(InVertices, InIndices, InUVs, InSmoothingGroupIndices, OverlappingCorners, OutTangentX, OutTangentY, OutNormals, InTangentOptions)
5270 Иначе
5272   Вызывает ComputeTangents(InVertices, InIndices, InUVs, InSmoothingGroupIndices, OverlappingCorners, OutTangentX, OutTangentY, OutNormals, InTangentOptions)
```

<a id="sym-958298"></a>

## FMeshUtilities::CalculateMikkTSpaceTangents

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5276 · function

```
void FMeshUtilities::CalculateMikkTSpaceTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<FVector3f> & InNormals,bool bIgnoreDegenerateTriangles,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY) const
```

Передаёт управление ComputeTangents_MikkTSpace с аргументами InVertices, InIndices, InUVs, InNormals, bIgnoreDegenerateTriangles, OutTangentX, OutTangentY. Сам вызов записан как отдельная инструкция.

AST · строки 5276–5279

```
5278 Вызывает ComputeTangents_MikkTSpace(InVertices, InIndices, InUVs, InNormals, bIgnoreDegenerateTriangles, OutTangentX, OutTangentY)
```

<a id="sym-958299"></a>

## FMeshUtilities::CalculateNormals

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5281 · function

```
void FMeshUtilities::CalculateNormals(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutNormals) const
```

AST · строки 5281–5289

```
5283 Объявляет — const float ComparisonThreshold = (InTangentOptions & ETangentOptions::IgnoreDegenerateTriangles ) ? THRESH_POINTS_ARE_SAME : 0.0f;
5285 Объявляет — FOverlappingCorners OverlappingCorners;
5286 Вызывает FindOverlappingCorners(OverlappingCorners, InVertices, InIndices, ComparisonThreshold)
5288 Вызывает ComputeNormals(InVertices, InIndices, InUVs, InSmoothingGroupIndices, OverlappingCorners, OutNormals, InTangentOptions)
```

<a id="sym-958300"></a>

## FMeshUtilities::CalculateOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5291 · function

```
void FMeshUtilities::CalculateOverlappingCorners(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,bool bIgnoreDegenerateTriangles,FOverlappingCorners & OutOverlappingCorners) const
```

AST · строки 5291–5295

```
5293 Объявляет — const float ComparisonThreshold = bIgnoreDegenerateTriangles ? THRESH_POINTS_ARE_SAME : 0.f;
5294 Вызывает FindOverlappingCorners(OutOverlappingCorners, InVertices, InIndices, ComparisonThreshold)
```

<a id="sym-958301"></a>

## FHashableSkinWeight::FHashableSkinWeight

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5300 · prototype

```
FHashableSkinWeight::FHashableSkinWeight()
```

Явное объявление · строки 5300–5300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958302"></a>

## FHashableSkinWeight::FHashableSkinWeight

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5301 · prototype

```
FHashableSkinWeight::FHashableSkinWeight(const FHashableSkinWeight &)
```

Явное объявление · строки 5301–5301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958303"></a>

## FHashableSkinWeight::FHashableSkinWeight

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5302 · prototype

```
FHashableSkinWeight::FHashableSkinWeight(FHashableSkinWeight &&)
```

Явное объявление · строки 5302–5302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958304"></a>

## FHashableSkinWeight::FHashableSkinWeight

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5303 · function

```
FHashableSkinWeight::FHashableSkinWeight(const FRawSkinWeight & InRawWeight,const int32 InNumInfluences)
```

AST · строки 5303–5308

```
5303 Инициализирует — : NumInfluences(InNumInfluences), InfluenceBones(InRawWeight.InfluenceBones), InfluenceWeights(InRawWeight.InfluenceWeights)
5307 Пустое тело функции.
```

<a id="sym-958305"></a>

## FHashableSkinWeightKeyFuncs::GetSetKey

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5317 · function

```
const FHashableSkinWeight & FHashableSkinWeightKeyFuncs::GetSetKey(const TPair<FHashableSkinWeight,int32> & Element)
```

Границы Ctags · строки 5317–5320

```
5319 Возвращает Element.Key
```

<a id="sym-958306"></a>

## FHashableSkinWeightKeyFuncs::Matches

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5322 · function

```
bool FHashableSkinWeightKeyFuncs::Matches(const FHashableSkinWeight & A,const FHashableSkinWeight & B)
```

AST · строки 5322–5333

```
5324 Цикл — for (int32 Index = 0; Index < A.NumInfluences; Index++)
5326   Если (A.InfluenceBones[Index] != B.InfluenceBones[Index] || A.InfluenceWeights[Index] != B.InfluenceWeights[Index])
5329     Возвращает false
5332 Возвращает true
```

<a id="sym-958307"></a>

## FHashableSkinWeightKeyFuncs::GetKeyHash

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5335 · function

```
uint32 FHashableSkinWeightKeyFuncs::GetKeyHash(const FHashableSkinWeight & Key)
```

AST · строки 5335–5344

```
5337 Объявляет — uint32 Hash = GetTypeHash(Key.NumInfluences);
5338 Цикл — for (int32 Index = 0; Index < Key.NumInfluences; Index++)
5340   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Key.InfluenceBones[Index]))
5341   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Key.InfluenceWeights[Index]))
5343 Возвращает Hash
```

<a id="sym-958308"></a>

## FMeshUtilities::GenerateRuntimeSkinWeightData

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5348 · function

```
void FMeshUtilities::GenerateRuntimeSkinWeightData(const FSkeletalMeshLODModel * ImportedModel,const TArray<FRawSkinWeight> & InRawSkinWeights,bool bInUseHighPrecisionWeights,FRuntimeSkinWeightProfileData & InOutSkinWeightOverrideData,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices) const
```

AST · строки 5348–5488

```
5355 Объявляет — const FSkeletalMeshLODModel& TargetLODModel = *ImportedModel;
5358 Если (InRawSkinWeights.Num() == TargetLODModel.NumVertices)
5361   Объявляет — TArray<FSoftSkinVertex> TargetVertices;
5362   Вызывает TargetLODModel.GetVertices(TargetVertices, UnifiedBoneIndices)
5365   Объявляет — const int32 NumInfluences = TargetLODModel.GetMaxBoneInfluences();
5366   Записывает в InOutSkinWeightOverrideData.NumWeightsPerVertex значение NumInfluences
5368   Объявляет — const bool b16BitBoneIndices = (UnifiedBoneIndices && UnifiedBoneIndices->GetNumUnifiedBones() > 256) || TargetLODModel.DoSectionsUse16BitBoneIndex();
5369   Записывает в InOutSkinWeightOverrideData.b16BitBoneIndices значение b16BitBoneIndices
5371   Объявляет — TMap<FHashableSkinWeight, int32, FDefaultSetAllocator, FHashableSkinWeightKeyFuncs> UniqueWeights;
5372   Объявляет — int32 OverrideCount = 0;
5374   Цикл — for (int32 VertexIndex = 0; VertexIndex < TargetVertices.Num(); ++VertexIndex)
5377     Объявляет — const FRawSkinWeight& SourceSkinWeight = InRawSkinWeights[VertexIndex];
5378     Объявляет — const FSoftSkinVertex& TargetVertex = TargetVertices[VertexIndex];
5380     Объявляет — bool bIsDifferent = false;
5384     Операция — struct FInfluence { uint16 BoneIndex = 0; uint16 Weight = 0; bool operator < (const FInfluence& Other) const { if (Weight == Other.Weight) { return BoneIndex < Other.BoneIndex; } return Weight > Other.Weight; } bool operator == (const FInfluence& Other) const = default; }
5403     Объявляет — TArray<FInfluence, TInlineAllocator<MAX_TOTAL_INFLUENCES>> SourceWeightArray;
5404     Объявляет — TArray<FInfluence, TInlineAllocator<MAX_TOTAL_INFLUENCES>> TargetWeightArray;
5406     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
5408       Вызывает SourceWeightArray.Add({SourceSkinWeight.InfluenceBones[InfluenceIndex], SourceSkinWeight.InfluenceWeights[InfluenceIndex]})
5409       Вызывает TargetWeightArray.Add({TargetVertex.InfluenceBones[InfluenceIndex], TargetVertex.InfluenceWeights[InfluenceIndex]})
5412     Вызывает Algo::Sort(SourceWeightArray)
5413     Вызывает Algo::Sort(TargetWeightArray)
5416     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
5418       Если (SourceWeightArray[InfluenceIndex] != TargetWeightArray[InfluenceIndex])
5420         Записывает в bIsDifferent значение true
5421         Выходит из ближайшего цикла или switch — break;
5426     Если (bIsDifferent)
5428       Объявляет — const int32* OverrideIndexPtr = UniqueWeights.Find({SourceSkinWeight, NumInfluences});
5431       Объявляет — int32 OverrideIndex;
5432       Если (OverrideIndexPtr == nullptr)
5437         Объявляет — const int32 FirstWeightOffset = InOutSkinWeightOverrideData.BoneWeights.Num();
5438         Объявляет — int32 Accumulated8BitDeviation = 255;
5441         Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
5443           Объявляет — const FBoneIndexType Index = SourceSkinWeight.InfluenceBones[InfluenceIndex];
5444           Объявляет — const uint16 Weight = SourceSkinWeight.InfluenceWeights[InfluenceIndex];
5445           Объявляет — TArray<uint8> &BoneIDs = InOutSkinWeightOverrideData.BoneIDs;
5446           Объявляет — TArray<uint8> &BoneWeights = InOutSkinWeightOverrideData.BoneWeights;
5448           Если (b16BitBoneIndices)
5450             Вызывает BoneIDs.AddZeroed(2)
5451             Записывает в *reinterpret_cast<FBoneIndexType*>(&BoneIDs[BoneIDs.Num() - 2]) значение Index
5453           Иначе
5455             Вызывает InOutSkinWeightOverrideData.BoneIDs.Add(static_cast<uint8>(Index))
5458           Если (bInUseHighPrecisionWeights)
5460             Вызывает BoneWeights.AddZeroed(2)
5461             Записывает в *reinterpret_cast<uint16*>(&BoneWeights[BoneWeights.Num() - 2]) значение Weight
5463           Иначе
5465             Вызывает BoneWeights.Add(static_cast<uint8>(Weight >> 8))
5466             Обновляет Accumulated8BitDeviation операцией -= с BoneWeights.Last()
5470         Записывает в OverrideIndex значение OverrideCount
5471         Вызывает UniqueWeights.Add({SourceSkinWeight, NumInfluences}, OverrideCount)
5472         Операция — OverrideCount++
5474         Если (!bInUseHighPrecisionWeights)
5476           Обновляет InOutSkinWeightOverrideData.BoneWeights[FirstWeightOffset] операцией += с Accumulated8BitDeviation
5479       Иначе
5481         Записывает в OverrideIndex значение *OverrideIndexPtr
5484       Вызывает InOutSkinWeightOverrideData.VertexIndexToInfluenceOffset.Add(VertexIndex, OverrideIndex)
```

<a id="sym-958309"></a>

## FMeshUtilities::GenerateRuntimeSkinWeightData::FInfluence::operator <

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5389 · function

```
bool FMeshUtilities::GenerateRuntimeSkinWeightData::FInfluence::operator <(const FInfluence & Other) const
```

AST · строки 5389–5397

```
5391 Если (Weight == Other.Weight)
5393   Возвращает BoneIndex < Other.BoneIndex
5396 Возвращает Weight > Other.Weight
```

<a id="sym-958310"></a>

## FMeshUtilities::GenerateRuntimeSkinWeightData::FInfluence::operator ==

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5399 · prototype

```
bool FMeshUtilities::GenerateRuntimeSkinWeightData::FInfluence::operator ==(const FInfluence & Other) const
```

Явное объявление · строки 5399–5399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958311"></a>

## FMeshUtilities::CreateImportDataFromLODModel

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5490 · function

```
void FMeshUtilities::CreateImportDataFromLODModel(USkeletalMesh * SkeletalMesh,bool bInResetReductionAsNeeded) const
```

AST с фрагментами · строки 5490–5805

```
5492 Вызывает check(IsInGameThread())
5494 Цикл — for (int32 LodIndex = 0; LodIndex < SkeletalMesh->GetLODNum(); LodIndex++)
5496   Объявляет — FSkeletalMeshLODInfo* ThisLODInfo = SkeletalMesh->GetLODInfo(LodIndex);
5498   Вызывает check(ThisLODInfo)
5499   Если (SkeletalMesh->HasMeshDescription(LodIndex))
5502     Переходит к следующей итерации — continue;
5507   Объявляет — const bool bReductionActive = SkeletalMesh->IsReductionActive(LodIndex);
5508   Объявляет — const bool bInlineReduction = (ThisLODInfo->ReductionSettings.BaseLOD == LodIndex);
5509   Если (bReductionActive && !bInlineReduction)
5512     Переходит к следующей итерации — continue;
5516   Если (SkeletalMesh->GetImportedModel()->OriginalReductionSourceMeshData_DEPRECATED.IsValidIndex(LodIndex))
5518     Объявляет — FSkeletalMeshLODModel TempLODModel;
5519     Объявляет — TMap<FString, TArray<FMorphTargetDelta>> LODMorphTargetData;
5522     Вызывает SkeletalMesh->GetImportedModel()->OriginalReductionSourceMeshData_DEPRECATED[LodIndex]->LoadReductionData(TempLODModel, LODMorphTargetData, SkeletalMesh)
5524     Если (TempLODModel.NumVertices > 0)
5526       Объявляет — FSkeletalMeshLODModel& ToUpdateLODModel = SkeletalMesh->GetImportedModel()->LODModels[LodIndex];
5529       Объявляет — TArray<ClothingAssetUtils::FClothingAssetMeshBinding> ClothingBindings;
5530       Вызывает FLODUtilities::UnbindClothingAndBackup(SkeletalMesh, ClothingBindings, LodIndex)
5533       Вызывает FSkeletalMeshLODModel::CopyStructure(&ToUpdateLODModel, &TempLODModel)
5536       Вызывает FLODUtilities::RestoreClothingFromBackup(SkeletalMesh, ClothingBindings, LodIndex)
5539       Вызывает SkeletalMesh->ValidateAllLodMaterialIndexes()
5541       Объявляет — TArray<UMorphTarget*> OriginalMorphTargets;
5542       Вызывает OriginalMorphTargets.Reserve(LODMorphTargetData.Num())
5543       Перебор — for (const TPair<FString, TArray<FMorphTargetDelta>>& MorphTargetChannel : LODMorphTargetData)
5545         Объявляет — UMorphTarget* ExistingMorphTarget = nullptr;
5546         Перебор — for (UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
5548           Если (MorphTarget->GetName() == MorphTargetChannel.Key)
5550             Записывает в ExistingMorphTarget значение MorphTarget
5553         Если (!ExistingMorphTarget)
5555           Объявляет — FName MorphTargetName = *(MorphTargetChannel.Key);
5556           Записывает в ExistingMorphTarget значение NewObject<UMorphTarget>(SkeletalMesh, MorphTargetName)
5557           Вызывает check(ExistingMorphTarget)
5560         Объявляет — const TArray<FMorphTargetDelta>& MorphTargetDeltas = MorphTargetChannel.Value;
5561         Вызывает ExistingMorphTarget->PopulateDeltas(MorphTargetDeltas, LodIndex, ToUpdateLODModel.Sections, ThisLODInfo->BuildSettings.bRecomputeNormals, false, ThisLODInfo->BuildSettings.MorphThresholdPosition)
5567     Записывает в bInResetReductionAsNeeded значение false
5570   Объявляет — FSkeletalMeshLODModel* LODModel = &(SkeletalMesh->GetImportedModel()->LODModels[LodIndex]);
5573   Если (SkeletalMesh->GetImportedModel()->InlineReductionCacheDatas.IsValidIndex(LodIndex))
5575     Вызывает SkeletalMesh->GetImportedModel()->InlineReductionCacheDatas[LodIndex].SetCacheGeometryInfo(*LODModel)
5578   Объявляет — FSkeletalMeshImportData ImportData;
5579   Записывает в ImportData.bHasNormals значение true
5580   Записывает в ImportData.bHasTangents значение true
5581   Записывает в ImportData.bHasVertexColors значение SkeletalMesh->GetHasVertexColors()
5583   Объявляет — TArray<FSkeletalMaterial>& SKMaterials = SkeletalMesh->GetMaterials();
5584   Вызывает ImportData.Materials.Reserve(SkeletalMesh->GetMaterials().Num())
5585   Объявляет — TArray<FName> UniqueMaterialNames;
5586   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SKMaterials.Num(); ++MaterialIndex)
5588     Объявляет — SkeletalMeshImportData::FMaterial& Material = ImportData.Materials.AddZeroed_GetRef();
5589     Записывает в Material.Material значение SKMaterials[MaterialIndex].MaterialInterface
5591     Если (SKMaterials[MaterialIndex].ImportedMaterialSlotName == NAME_None)
5593       Если (SKMaterials[MaterialIndex].MaterialInterface)
5595         Записывает в SKMaterials[MaterialIndex].ImportedMaterialSlotName значение SKMaterials[MaterialIndex].MaterialInterface->GetFName()
5597       Иначе
5597         Если (SKMaterials[MaterialIndex].MaterialSlotName != NAME_None)
5599           Записывает в SKMaterials[MaterialIndex].ImportedMaterialSlotName значение SKMaterials[MaterialIndex].MaterialSlotName
5601         Иначе
5604           Вызывает UE_ASSET_LOG(LogSkeletalMesh, Display, SkeletalMesh, TEXT("FMeshUtilities::CreateImportDataFromLODModel: Cannot assign valid slotname to material slot"))
5605           Записывает в SKMaterials[MaterialIndex].ImportedMaterialSlotName значение NAME_None
5608       Цикл с условием — while (UniqueMaterialNames.Contains(SKMaterials[MaterialIndex].ImportedMaterialSlotName))
5610         Объявляет — const int32 NameUniqueNumber = SKMaterials[MaterialIndex].ImportedMaterialSlotName.GetNumber() + 1;
5611         Вызывает SKMaterials[MaterialIndex].ImportedMaterialSlotName.SetNumber(NameUniqueNumber)
5614     Если (SKMaterials[MaterialIndex].MaterialSlotName == NAME_None)
5616       Записывает в SKMaterials[MaterialIndex].MaterialSlotName значение SKMaterials[MaterialIndex].ImportedMaterialSlotName
5618     Вызывает UniqueMaterialNames.Add(SKMaterials[MaterialIndex].ImportedMaterialSlotName)
5620     Записывает в Material.MaterialImportName значение SKMaterials[MaterialIndex].ImportedMaterialSlotName.ToString()
5623   Записывает в ImportData.NumTexCoords значение FMath::Min(LODModel->NumTexCoords, static_cast<uint32>(MAX_TEXCOORDS))
5625   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
5626   Цикл — for (int32 BoneIndex = 0; BoneIndex < ReferenceSkeleton.GetRawBoneNum(); ++BoneIndex)
5628     Объявляет — SkeletalMeshImportData::FBone& RefBone = ImportData.RefBonesBinary.AddZeroed_GetRef();
5629     Объявляет — const FMeshBoneInfo& MeshBoneInfo = ReferenceSkeleton.GetRawRefBoneInfo()[BoneIndex];
5630     Объявляет — const FTransform& MeshBonePose = ReferenceSkeleton.GetRawRefBonePose()[BoneIndex];
5631     Записывает в RefBone.Name значение MeshBoneInfo.ExportName
5632     Записывает в RefBone.BonePos.Transform значение FTransform3f(MeshBonePose)
5633     Записывает в RefBone.ParentIndex значение MeshBoneInfo.ParentIndex
5634     Записывает в RefBone.NumChildren значение 0
5635     Если (ImportData.RefBonesBinary.IsValidIndex(RefBone.ParentIndex))
5637       Объявляет — SkeletalMeshImportData::FBone& ParentBone = ImportData.RefBonesBinary[RefBone.ParentIndex];
5638       Операция — ParentBone.NumChildren++
5642   Объявляет — TArray<FSoftSkinVertex> Vertices;
5643   Вызывает LODModel->GetVertices(Vertices)
5644   Объявляет — const int32 VertexCount = Vertices.Num();
5645   Объявляет — const int32 TriangleCount = LODModel->IndexBuffer.Num() / 3;
5646   Вызывает ImportData.Points.Reserve(VertexCount)
5647   Вызывает ImportData.PointToRawMap.Reserve(VertexCount)
5648   Вызывает ImportData.Wedges.Reserve(VertexCount)
5649   Вызывает ImportData.Faces.Reserve(TriangleCount)
5651   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel->Sections.Num(); ++SectionIndex)
5653     Объявляет — const FSkelMeshSection& Section = LODModel->Sections[SectionIndex];
5654     Объявляет — int32 VerticeIndexStart = Section.BaseVertexIndex;
5655     Объявляет — int32 VerticeIndexEnd = VerticeIndexStart + Section.GetNumVertices();
5656     Объявляет — int32 MaterialIndex = Section.MaterialIndex;
5657     Записывает в ImportData.MaxMaterialIndex значение FMath::Max(ImportData.MaxMaterialIndex, static_cast<uint32>(MaterialIndex))
5658     Цикл — for (int32 VerticeIndex = VerticeIndexStart; VerticeIndex < VerticeIndexEnd; ++VerticeIndex)
5660       Объявляет — const FSoftSkinVertex& Vertex = Vertices[VerticeIndex];
5661       Объявляет — int32 PointIndex = ImportData.Points.Add(Vertex.Position);
5662       Вызывает ImportData.PointToRawMap.Add(PointIndex)
5664       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
5667         Если (Vertex.InfluenceWeights[InfluenceIndex] == 0)
5669           Выходит из ближайшего цикла или switch — break;
5671         Объявляет — SkeletalMeshImportData::FRawBoneInfluence& Influence = ImportData.Influences.AddZeroed_GetRef();
5672         Записывает в Influence.VertexIndex значение PointIndex
5673         Записывает в Influence.BoneIndex значение Section.BoneMap[Vertex.InfluenceBones[InfluenceIndex]]
5674         Записывает в Influence.Weight значение static_cast<float>(Vertex.InfluenceWeights[InfluenceIndex]) / 65535.0f
5679   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
5681     Объявляет — SkeletalMeshImportData::FTriangle& Face = ImportData.Faces.AddZeroed_GetRef();
5682     Объявляет — int32 IndexBufferIndex = TriangleIndex * 3;
5683     Объявляет — int32 SectionIndex;
5684     Объявляет — int32 VerticeIndex[3];
5685     Объявляет — int32 SectionVertexIndex[3];
5686     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
5688       Объявляет — const int32 WedgeIndex = ImportData.Wedges.Num();
5689       Записывает в VerticeIndex[Corner] значение LODModel->IndexBuffer[IndexBufferIndex + Corner]
5690       Объявляет — int32 NextEdgeCornerIndex = (Corner + 1) % 3;
5691       Вызывает LODModel->GetSectionFromVertexIndex(VerticeIndex[Corner], SectionIndex, SectionVertexIndex[Corner])
5692       Объявляет — const FSoftSkinVertex& Vertex = Vertices[VerticeIndex[Corner]];
5693       Объявляет — SkeletalMeshImportData::FVertex& Wedge = ImportData.Wedges.AddZeroed_GetRef();
5694       Записывает в Wedge.Color значение Vertex.Color
5695       Цикл — for (int32 UVIndex = 0; UVIndex < static_cast<int32>(ImportData.NumTexCoords); ++UVIndex)
5697         Записывает в Wedge.UVs[UVIndex] значение Vertex.UVs[UVIndex]
5699       Записывает в Wedge.VertexIndex значение VerticeIndex[Corner]
5700       Записывает в Wedge.MatIndex значение LODModel->Sections[SectionIndex].MaterialIndex
5702       Записывает в Face.WedgeIndex[Corner] значение WedgeIndex
5703       Записывает в Face.TangentX[Corner] значение Vertex.TangentX
5704       Записывает в Face.TangentY[Corner] значение Vertex.TangentY
5705       Записывает в Face.TangentZ[Corner] значение Vertex.TangentZ
5707     Записывает в Face.MatIndex значение LODModel->Sections[SectionIndex].MaterialIndex
5709     Записывает в Face.SmoothingGroups значение 0x0
5713   Вызывает ImportData.ComputeSmoothGroupFromNormals()
5715   Объявляет — const int32 SrcMorphTargetNum = SkeletalMesh->GetMorphTargets().Num();
5716   Вызывает ImportData.MorphTargetNames.Reserve(SrcMorphTargetNum)
5717   Вызывает ImportData.MorphTargetModifiedPoints.Reserve(SrcMorphTargetNum)
5718   Вызывает ImportData.MorphTargets.Reserve(SrcMorphTargetNum)
5719   Перебор — for (UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
5721     Если (!MorphTarget->HasDataForLOD(LodIndex))
5723       Переходит к следующей итерации — continue;
5725     Вызывает ImportData.MorphTargetNames.Add(MorphTarget->GetName())
5726     Объявляет — const FMorphTargetLODModel& BaseMorphModel = MorphTarget->GetMorphLODModels()[LodIndex];
5727     Объявляет — FSkeletalMeshImportData& MorphImportShape = ImportData.MorphTargets.AddDefaulted_GetRef();
5728     Объявляет — TSet<uint32>& ModifiedPoints = ImportData.MorphTargetModifiedPoints.AddDefaulted_GetRef();
5730     Перебор — for (const FMorphTargetDelta& MorphTargetDelta : BaseMorphModel.Vertices)
5732       Вызывает ModifiedPoints.Add(MorphTargetDelta.SourceIdx)
5733       Вызывает MorphImportShape.Points.Add(MorphTargetDelta.PositionDelta + Vertices[MorphTargetDelta.SourceIdx].Position)
5737   Если (LODModel->SkinWeightProfiles.Num() > 0)
5739     Объявляет — FSkeletalMeshImportData ReferenceCopy;
5740     Записывает в ReferenceCopy значение ImportData
5741     Вызывает ReferenceCopy.KeepAlternateSkinningBuildDataOnly()
5742     Вызывает ReferenceCopy.Influences.Empty()
5743     Перебор — for (TPair<FName, FImportedSkinWeightProfileData>& SkinWeightProfile : LODModel->SkinWeightProfiles)
5745       Объявляет — FString ProfileName = SkinWeightProfile.Key.ToString();
5746       Объявляет — FImportedSkinWeightProfileData& ImportedSkinWeightProfileData = SkinWeightProfile.Value;
5747       Если (!ensure(VertexCount == ImportedSkinWeightProfileData.SkinWeights.Num()))
5749         Вызывает UE_ASSET_LOG(LogSkeletalMesh, Log, SkeletalMesh, TEXT("Cannot convert alternate skin weight profile [%s]"), *ProfileName)
5750         Переходит к следующей итерации — continue;
5752       Вызывает ImportData.AlternateInfluenceProfileNames.Add(ProfileName)
5753       Объявляет — FSkeletalMeshImportData& AlternateInfluence = ImportData.AlternateInfluences.AddDefaulted_GetRef();
5754       Записывает в AlternateInfluence значение ReferenceCopy
5755       Вызывает AlternateInfluence.Influences.Empty(VertexCount* MAX_TOTAL_INFLUENCES)
5756       Вызывает ImportedSkinWeightProfileData.SourceModelInfluences.Empty(VertexCount * MAX_TOTAL_INFLUENCES)
5757       Цикл — for (int32 VerticeIndex = 0; VerticeIndex < VertexCount; ++VerticeIndex)
5759         Объявляет — int32 OutSectionIndex = INDEX_NONE;
5760         Объявляет — int32 OutSectionVertexIndex = INDEX_NONE;
5761         Вызывает LODModel->GetSectionFromVertexIndex(VerticeIndex, OutSectionIndex, OutSectionVertexIndex)
5762         Объявляет — const FSkelMeshSection& Section = LODModel->Sections[OutSectionIndex];
5763         Объявляет — const FRawSkinWeight& SkinWeight = ImportedSkinWeightProfileData.SkinWeights[VerticeIndex];
5764         Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
5766           Объявляет — const uint16 RawWeight = SkinWeight.InfluenceWeights[InfluenceIndex];
5767           Если (RawWeight == 0)
5769             Выходит из ближайшего цикла или switch — break;
5771           Объявляет — const float Weight = static_cast<float>(RawWeight) / 65535.0f;
5772           Объявляет — SkeletalMeshImportData::FRawBoneInfluence& Influence = AlternateInfluence.Influences.AddZeroed_GetRef();
5773           Записывает в Influence.VertexIndex значение VerticeIndex
5774           Записывает в Influence.BoneIndex значение Section.BoneMap[SkinWeight.InfluenceBones[InfluenceIndex]]
5775           Записывает в Influence.Weight значение Weight
5776           Объявляет — SkeletalMeshImportData::FVertInfluence& SourceModelInfluence = ImportedSkinWeightProfileData.SourceModelInfluences.AddZeroed_GetRef();
5777           Записывает в SourceModelInfluence.VertIndex значение VerticeIndex
5778           Записывает в SourceModelInfluence.BoneIndex значение SkinWeight.InfluenceBones[InfluenceIndex]
5779           Записывает в SourceModelInfluence.Weight значение Weight
5782       Вызывает AlternateInfluence.KeepAlternateSkinningBuildDataOnly()
5786   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkeletalMesh->SaveLODImportedData(LodIndex, ImportData);
5788   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5803   Вызывает UE_ASSET_LOG(LogSkeletalMesh, Display, SkeletalMesh, TEXT("Import data converted for LOD %d"), LodIndex)
```

<a id="sym-958312"></a>

## FMeshUtilities::AddMakeStaticMeshEntryToToolMenu

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5807 · function

```
void FMeshUtilities::AddMakeStaticMeshEntryToToolMenu(FName InToolMenuName)
```

AST · строки 5807–5832

```
5809 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
5811 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(InToolMenuName);
5812 Объявляет — FToolMenuSection& SkeletalMeshSection = ToolMenu->AddSection("SkeletalMesh", LOCTEXT("SkeletalMeshSection", "Skeletal Mesh"));
5814 Вызывает SkeletalMeshSection.AddEntry(FToolMenuEntry::InitToolBarButton( "MakeStaticMesh", FToolUIActionChoice( FToolUIAction(FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if(UPersonaToolMenuContext* MenuContext = InContext.FindContext<UPersonaToolMenuContext>()) { if(UDebugSkelMeshComponent* MeshComponent = MenuContext->GetPreviewMeshComponent()) { ConvertMeshesToStaticMesh(TArray<UMeshComponent*>({ MeshComponent }), MeshComponent->GetComponentToWorld()); } } })) ), LOCTEXT("MakeStaticMesh", "Make Static Mesh"), LOCTEXT("MakeStaticMeshTooltip", "Make a new static mesh out of the preview's current pose."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ConvertToStaticMesh")) )
```

<a id="sym-958313"></a>

## FMeshUtilities::AddMakeStaticMeshEntryToToolMenu::__anon756388d60602

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5818 · function

```
FMeshUtilities::AddMakeStaticMeshEntryToToolMenu::__anon756388d60602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 5818–5826

```
5817 Захват лямбды — [this]
5819 Если (UPersonaToolMenuContext* MenuContext = InContext.FindContext<UPersonaToolMenuContext>())
5821   Если (UDebugSkelMeshComponent* MeshComponent = MenuContext->GetPreviewMeshComponent())
5823     Вызывает ConvertMeshesToStaticMesh(TArray<UMeshComponent*>({ MeshComponent }), MeshComponent->GetComponentToWorld())
```

<a id="sym-958314"></a>

## FMeshUtilities::AddLevelViewportMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5834 · function

```
void FMeshUtilities::AddLevelViewportMenuExtender()
```

AST · строки 5834–5841

```
5836 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
5837 Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
5839 Вызывает MenuExtenders.Add(FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FMeshUtilities::GetLevelViewportContextMenuExtender))
5840 Записывает в LevelViewportExtenderHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-958315"></a>

## FMeshUtilities::RemoveLevelViewportMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5843 · function

```
void FMeshUtilities::RemoveLevelViewportMenuExtender()
```

AST · строки 5843–5854

```
5845 Если (LevelViewportExtenderHandle.IsValid())
5847   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor");
5848   Если (LevelEditorModule)
5850     Операция — typedef FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors DelegateType;
5851     Вызывает LevelEditorModule->GetAllLevelViewportContextMenuExtenders().RemoveAll([this](const DelegateType& In) { return In.GetHandle() == LevelViewportExtenderHandle; })
```

<a id="sym-958316"></a>

## FMeshUtilities::RemoveLevelViewportMenuExtender::__anon756388d60702

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5851 · function

```
FMeshUtilities::RemoveLevelViewportMenuExtender::__anon756388d60702(const DelegateType& In)
```

Лямбда AST · строки 5851–5851

```
5851 Захват лямбды — [this]
5851 Возвращает In.GetHandle() == LevelViewportExtenderHandle
```

<a id="sym-958317"></a>

## GetSkinnedAndStaticMeshComponentsFromActors

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5857 · function

```
void GetSkinnedAndStaticMeshComponentsFromActors(const TArray<AActor * > InActors,TArray<UMeshComponent * > & OutMeshComponents)
```

AST · строки 5857–5886

```
5859 Перебор — for (AActor* Actor : InActors)
5862   Объявляет — TInlineComponentArray<UMeshComponent*> ActorComponents(Actor);
5863   Перебор — for (UMeshComponent* ActorComponent : ActorComponents)
5865     Если (ActorComponent->IsA(USkinnedMeshComponent::StaticClass()) || ActorComponent->IsA(UStaticMeshComponent::StaticClass()))
5867       Вызывает OutMeshComponents.AddUnique(ActorComponent)
5872   Объявляет — TArray<AActor*> AttachedActors;
5873   Вызывает Actor->GetAttachedActors(AttachedActors)
5874   Перебор — for (AActor* AttachedActor : AttachedActors)
5876     Объявляет — TInlineComponentArray<UMeshComponent*> AttachedActorComponents(AttachedActor);
5877     Перебор — for (UMeshComponent* AttachedActorComponent : AttachedActorComponents)
5879       Если (AttachedActorComponent->IsA(USkinnedMeshComponent::StaticClass()) || AttachedActorComponent->IsA(UStaticMeshComponent::StaticClass()))
5881         Вызывает OutMeshComponents.AddUnique(AttachedActorComponent)
```

<a id="sym-958318"></a>

## FMeshUtilities::GetLevelViewportContextMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5888 · function

```
TSharedRef<FExtender> FMeshUtilities::GetLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

AST · строки 5888–5920

```
5890 Объявляет — TSharedRef<FExtender> Extender = MakeShareable(new FExtender);
5892 Если (InActors.Num() > 0)
5894   Объявляет — FText ActorName = InActors.Num() == 1 ? FText::Format(LOCTEXT("ActorNameSingular", "\"{0}\""), FText::FromString(InActors[0]->GetActorLabel())) : LOCTEXT("ActorNamePlural", "Actors");
5896   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
5897   Объявляет — TSharedRef<FUICommandList> LevelEditorCommandBindings = LevelEditor.GetGlobalLevelEditorActions();
5900   Вызывает Extender->AddMenuExtension("ActorConvert", EExtensionHook::After, LevelEditorCommandBindings, FMenuExtensionDelegate::CreateLambda( [this, ActorName, InActors](FMenuBuilder& MenuBuilder) { TArray<UMeshComponent*> Components; GetSkinnedAndStaticMeshComponentsFromActors(InActors, Components); const bool bCanExecute = Components.Num() > 0; MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ConvertSelectedActorsToStaticMeshText", "Convert {0} To Static Mesh"), ActorName), LOCTEXT("ConvertSelectedActorsToStaticMeshTooltip", "Convert the selected actor's meshes to a new Static Mesh asset. Supports static and skeletal meshes."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateRaw(this, &FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction, InActors), FCanExecuteAction::CreateLambda([bCanExecute]() { return bCanExecute; })) ); }))
5919 Возвращает Extender
```

<a id="sym-958319"></a>

## FMeshUtilities::GetLevelViewportContextMenuExtender::__anon756388d60802

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5901 · function

```
FMeshUtilities::GetLevelViewportContextMenuExtender::__anon756388d60802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 5901–5916

```
5901 Захват лямбды — [this, ActorName, InActors]
5903 Объявляет — TArray<UMeshComponent*> Components;
5904 Вызывает GetSkinnedAndStaticMeshComponentsFromActors(InActors, Components)
5906 Объявляет — const bool bCanExecute = Components.Num() > 0;
5908 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ConvertSelectedActorsToStaticMeshText", "Convert {0} To Static Mesh"), ActorName), LOCTEXT("ConvertSelectedActorsToStaticMeshTooltip", "Convert the selected actor's meshes to a new Static Mesh asset. Supports static and skeletal meshes."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateRaw(this, &FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction, InActors), FCanExecuteAction::CreateLambda([bCanExecute]() { return bCanExecute; })) )
```

<a id="sym-958320"></a>

## FMeshUtilities::GetLevelViewportContextMenuExtender::__anon756388d60802::__anon756388d60902

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5914 · function

```
FMeshUtilities::GetLevelViewportContextMenuExtender::__anon756388d60802::__anon756388d60902()
```

Лямбда AST · строки 5914–5914

```
5914 Захват лямбды — [bCanExecute]
5914 Возвращает bCanExecute
```

<a id="sym-958321"></a>

## FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5922 · function

```
void FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction(const TArray<AActor * > InActors)
```

AST · строки 5922–5976

```
5924 Объявляет — TArray<UMeshComponent*> MeshComponents;
5926 Вызывает GetSkinnedAndStaticMeshComponentsFromActors(InActors, MeshComponents)
5928 Объявляет — auto GetActorRootTransform = [](AActor* InActor) { FTransform RootTransform(FTransform::Identity); if (ACharacter* Character = Cast<ACharacter>(InActor)) { RootTransform = Character->GetTransform(); RootTransform.SetLocation(RootTransform.GetLocation() - FVector(0.0f, 0.0f, Character->GetCapsuleComponent()->GetScaledCapsuleHalfHeight())); } else { // otherwise just use the actor's origin RootTransform = InActor->GetTransform(); } return RootTransform; };
5946 Объявляет — FTransform RootTransform(FTransform::Identity);
5947 Если (InActors.Num() == 1)
5949   Записывает в RootTransform значение GetActorRootTransform(InActors[0])
5951 Иначе
5954   Объявляет — FVector Location(FVector::ZeroVector);
5955   Объявляет — double MinZ = DBL_MAX;
5956   Перебор — for (AActor* Actor : InActors)
5958     Объявляет — FTransform ActorTransform(GetActorRootTransform(Actor));
5959     Обновляет Location операцией += с ActorTransform.GetLocation()
5960     Записывает в MinZ значение FMath::Min(ActorTransform.GetLocation().Z, MinZ)
5962   Обновляет Location операцией /= с (float)InActors.Num()
5963   Записывает в Location.Z значение MinZ
5965   Вызывает RootTransform.SetLocation(Location)
5968 Объявляет — UStaticMesh* StaticMesh = ConvertMeshesToStaticMesh(MeshComponents, RootTransform);
5971 Если (StaticMesh != nullptr)
5973   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
5974   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ StaticMesh }), true)
```

<a id="sym-958322"></a>

## FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction::__anon756388d60a02

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5929 · function

```
FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction::__anon756388d60a02(AActor* InActor)
```

Лямбда AST · строки 5929–5943

```
5928 Захват лямбды — []
5930 Объявляет — FTransform RootTransform(FTransform::Identity);
5931 Если (ACharacter* Character = Cast<ACharacter>(InActor))
5933   Записывает в RootTransform значение Character->GetTransform()
5934   Вызывает RootTransform.SetLocation(RootTransform.GetLocation() - FVector(0.0f, 0.0f, Character->GetCapsuleComponent()->GetScaledCapsuleHalfHeight()))
5936 Иначе
5939   Записывает в RootTransform значение InActor->GetTransform()
5942 Возвращает RootTransform
```

<a id="sym-958323"></a>

## FMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 5978 · function

```
bool FMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2f> & OutTexCoords) const
```

AST · строки 5978–6078

```
5981 Объявляет — FRawMesh TempMesh;
5982 Записывает в TempMesh.VertexPositions значение RawMesh.VertexPositions
5985 Объявляет — const int32 NumFaces = RawMesh.FaceMaterialIndices.Num();
5986 Объявляет — TArray<int32> DuplicateFaceRecords;
5988 Если (bMergeIdenticalMaterials)
5990   Объявляет — TArray<int32> UniqueFaceIndices;
5991   Вызывает UniqueFaceIndices.Reserve(NumFaces)
5992   Вызывает DuplicateFaceRecords.SetNum(NumFaces)
5994   Вызывает TempMesh.WedgeTexCoords[0].Reserve(RawMesh.WedgeTexCoords[0].Num())
5995   Вызывает TempMesh.WedgeIndices.Reserve(RawMesh.WedgeIndices.Num())
5998   Цикл — for(int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
6000     Объявляет — bool bFound = false;
6001     Объявляет — int32 UniqueFaceIndex = 0;
6002     Цикл — for( ; UniqueFaceIndex < UniqueFaceIndices.Num(); ++UniqueFaceIndex)
6004       Объявляет — int32 TestIndex = UniqueFaceIndices[UniqueFaceIndex];
6006       Если (TestIndex != FaceIndex && RawMesh.FaceMaterialIndices[FaceIndex] == RawMesh.FaceMaterialIndices[TestIndex] && RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 0] == RawMesh.WedgeTexCoords[0][(TestIndex * 3) + 0] && RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 1] == RawMesh.WedgeTexCoords[0][(TestIndex * 3) + 1] && RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 2] == RawMesh.WedgeTexCoords[0][(TestIndex * 3) + 2])
6012         Записывает в bFound значение true
6013         Выходит из ближайшего цикла или switch — break;
6017     Если (!bFound)
6019       Вызывает UniqueFaceIndices.Add(FaceIndex)
6020       Вызывает TempMesh.WedgeTexCoords[0].Add(RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 0])
6021       Вызывает TempMesh.WedgeTexCoords[0].Add(RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 1])
6022       Вызывает TempMesh.WedgeTexCoords[0].Add(RawMesh.WedgeTexCoords[0][(FaceIndex * 3) + 2])
6023       Вызывает TempMesh.WedgeIndices.Add(RawMesh.WedgeIndices[(FaceIndex * 3) + 0])
6024       Вызывает TempMesh.WedgeIndices.Add(RawMesh.WedgeIndices[(FaceIndex * 3) + 1])
6025       Вызывает TempMesh.WedgeIndices.Add(RawMesh.WedgeIndices[(FaceIndex * 3) + 2])
6027       Записывает в DuplicateFaceRecords[FaceIndex] значение UniqueFaceIndices.Num() - 1
6029     Иначе
6031       Записывает в DuplicateFaceRecords[FaceIndex] значение UniqueFaceIndex
6035 Иначе
6037   Записывает в TempMesh.WedgeTexCoords[0] значение RawMesh.WedgeTexCoords[0]
6038   Записывает в TempMesh.WedgeIndices значение RawMesh.WedgeIndices
6043 Объявляет — FOverlappingCorners OverlappingCorners;
6044 Вызывает FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities").FindOverlappingCorners(OverlappingCorners, TempMesh.VertexPositions, TempMesh.WedgeIndices, THRESH_POINTS_ARE_SAME)
6047 Объявляет — FLayoutUVRawMeshView TempMeshView(TempMesh, 0, 1);
6048 Объявляет — FLayoutUV Packer(TempMeshView);
6049 Вызывает Packer.FindCharts(OverlappingCorners)
6051 Объявляет — bool bPackSuccess = Packer.FindBestPacking(FMath::Clamp(TextureResolution / 4, 32, 512));
6052 Если (bPackSuccess)
6054   Вызывает Packer.CommitPackedUVs()
6056   Если (bMergeIdenticalMaterials)
6059     Вызывает OutTexCoords.SetNum(RawMesh.WedgeTexCoords[0].Num())
6061     Цикл — for(int32 FaceIndex = 0; FaceIndex < DuplicateFaceRecords.Num(); ++FaceIndex)
6063       Объявляет — int32 SourceFaceIndex = DuplicateFaceRecords[FaceIndex];
6065       Записывает в OutTexCoords[(FaceIndex * 3) + 0] значение TempMesh.WedgeTexCoords[1][(SourceFaceIndex * 3) + 0]
6066       Записывает в OutTexCoords[(FaceIndex * 3) + 1] значение TempMesh.WedgeTexCoords[1][(SourceFaceIndex * 3) + 1]
6067       Записывает в OutTexCoords[(FaceIndex * 3) + 2] значение TempMesh.WedgeTexCoords[1][(SourceFaceIndex * 3) + 2]
6070   Иначе
6073     Записывает в OutTexCoords значение TempMesh.WedgeTexCoords[1]
6077 Возвращает bPackSuccess
```

<a id="sym-958324"></a>

## FMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilities.cpp, строка 6080 · function

```
bool FMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

Возвращает результат GenerateUniqueUVsForStaticMesh с аргументами RawMesh, TextureResolution, false, OutTexCoords. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6080–6083

```
6082 Возвращает GenerateUniqueUVsForStaticMesh(RawMesh, TextureResolution, false, OutTexCoords)
```

<a id="sym-958325"></a>

## FMeshUtilities::GetVersionString

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 29 · function

```
const FString & FMeshUtilities::GetVersionString() const
```

Границы Ctags · строки 29–32

```
31 Возвращает VersionString
```

<a id="sym-958326"></a>

## FMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 34 · prototype

```
void FMeshUtilities::FixupMaterialSlotNames(UStaticMesh * StaticMesh) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958230)

<a id="sym-958327"></a>

## FMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 36 · prototype

```
void FMeshUtilities::FixupMaterialSlotNames(USkeletalMesh * SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958231)

<a id="sym-958328"></a>

## FMeshUtilities::BuildStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 38 · prototype

```
bool FMeshUtilities::BuildStaticMesh(FStaticMeshRenderData & OutRenderData,UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup)
```

[Разбор связанной реализации](symbols-0959.md#sym-958232)

<a id="sym-958329"></a>

## FMeshUtilities::BuildStaticMeshVertexAndIndexBuffers

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 44 · prototype

```
void FMeshUtilities::BuildStaticMeshVertexAndIndexBuffers(TArray<FStaticMeshBuildVertex> & OutVertices,TArray<TArray<uint32>> & OutPerSectionIndices,TArray<int32> & OutWedgeMap,const FRawMesh & RawMesh,const FOverlappingCorners & OverlappingCorners,const TMap<uint32,uint32> & MaterialToSectionMapping,float ComparisonThreshold,FVector3f BuildScale,int32 ImportVersion)
```

[Разбор связанной реализации](symbols-0959.md#sym-958215)

<a id="sym-958330"></a>

## FMeshUtilities::GenerateStaticMeshLODs

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 56 · prototype

```
bool FMeshUtilities::GenerateStaticMeshLODs(UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup)
```

[Разбор связанной реализации](symbols-0959.md#sym-958233)

<a id="sym-958331"></a>

## FMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 59 · prototype

```
int64_t FMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData(const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale)
```

[Разбор связанной реализации](symbols-0959.md#sym-958125)

<a id="sym-958332"></a>

## FMeshUtilities::GenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 65 · prototype

```
void FMeshUtilities::GenerateSignedDistanceFieldVolumeData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided,class FDistanceFieldVolumeData & OutData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0959.md#sym-958128) · [вариант 2](symbols-0959.md#sym-958129)

Комментарий исходника

```
Builds a signed distance field volume for the given mesh.
```

<a id="sym-958333"></a>

## FMeshUtilities::MemoryForGenerateMeshCardRepresentation

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 72 · prototype

```
int64 FMeshUtilities::MemoryForGenerateMeshCardRepresentation(uint64_t IndexCount)
```

[Разбор связанной реализации](symbols-0959.md#sym-958117)

<a id="sym-958334"></a>

## FMeshUtilities::GenerateCardRepresentationData

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 74 · prototype

```
bool FMeshUtilities::GenerateCardRepresentationData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,const FDistanceFieldVolumeData * DistanceFieldVolumeData,int32 MaxLumenMeshCards,bool bGenerateAsIfTwoSided,class FCardRepresentationData & OutData)
```

[Разбор связанной реализации](symbols-0959.md#sym-958118)

<a id="sym-958335"></a>

## FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 82 · prototype

```
void FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,FRawMesh & OutRawMesh) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958265)

<a id="sym-958336"></a>

## FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 83 · prototype

```
void FMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,const FOverlappingCorners & InOverlappingCorners,FRawMesh & OutRawMesh) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958266)

<a id="sym-958337"></a>

## FMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 85 · prototype

```
bool FMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958324)

<a id="sym-958338"></a>

## FMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 86 · prototype

```
bool FMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2f> & OutTexCoords) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958323)

<a id="sym-958339"></a>

## FMeshUtilities::BuildSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 88 · prototype

```
bool FMeshUtilities::BuildSkeletalMesh(FSkeletalMeshLODModel & LODModel,const FString & SkeletalMeshName,const FReferenceSkeleton & RefSkeleton,const TArray<SkeletalMeshImportData::FVertInfluence> & Influences,const TArray<SkeletalMeshImportData::FMeshWedge> & Wedges,const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FVector3f> & Points,const TArray<int32> & PointToOriginalMap,const MeshBuildOptions & BuildOptions=MeshBuildOptions (),TArray<FText> * OutWarningMessages=nullptr,TArray<FName> * OutWarningNames=nullptr)
```

[Разбор связанной реализации](symbols-0959.md#sym-958261)

<a id="sym-958340"></a>

## FMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 90 · prototype

```
void FMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint16> & Indices)
```

[Разбор связанной реализации](symbols-0959.md#sym-958160)

<a id="sym-958341"></a>

## FMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 91 · prototype

```
void FMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint32> & Indices)
```

[Разбор связанной реализации](symbols-0959.md#sym-958161)

<a id="sym-958342"></a>

## FMeshUtilities::CacheOptimizeVertexAndIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 92 · prototype

```
void FMeshUtilities::CacheOptimizeVertexAndIndexBuffer(TArray<FStaticMeshBuildVertex> & Vertices,TArray<TArray<uint32>> & PerSectionIndices,TArray<int32> & WedgeMap)
```

[Разбор связанной реализации](symbols-0959.md#sym-958216)

<a id="sym-958343"></a>

## FMeshUtilities::BuildSkeletalAdjacencyIndexBuffer

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 94 · prototype

```
void FMeshUtilities::BuildSkeletalAdjacencyIndexBuffer(const TArray<FSoftSkinVertex> & VertexBuffer,const uint32 TexCoordCount,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

[Разбор связанной реализации](symbols-0959.md#sym-958162)

<a id="sym-958344"></a>

## FMeshUtilities::CalculateTriangleTangent

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 112 · prototype

```
void FMeshUtilities::CalculateTriangleTangent(const FSoftSkinVertex & VertexA,const FSoftSkinVertex & VertexB,const FSoftSkinVertex & VertexC,TArray<FVector3f> & OutTangents,float CompareThreshold)
```

[Разбор связанной реализации](symbols-0959.md#sym-958164)

Комментарий исходника

```
Calculate The tangent bi normal and normal for the triangle define by the tree SoftSkinVertex.

 @note The function will always fill properly the OutTangents array with 3 FVector. If the triangle is degenerated the OutTangent will contain zeroed vectors.

 @param VertexA - First triangle vertex.
 @param VertexB - Second triangle vertex.
 @param VertexC - Third triangle vertex.
 @param OutTangents - The function allocate the TArray with 3 FVector, to represent the triangle tangent, bi normal and normal.
 @param CompareThreshold - The threshold use to compare a tangent vector with zero.
```

<a id="sym-958345"></a>

## FMeshUtilities::CalcBoneVertInfos

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 114 · prototype

```
void FMeshUtilities::CalcBoneVertInfos(USkeletalMesh * SkeletalMesh,TArray<FBoneVertInfo> & Infos,bool bOnlyDominant,int32 LodIndex=0)
```

[Разбор связанной реализации](symbols-0959.md#sym-958165)

<a id="sym-958346"></a>

## FMeshUtilities::ConvertMeshesToStaticMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 123 · prototype

```
UStaticMesh * FMeshUtilities::ConvertMeshesToStaticMesh(const TArray<UMeshComponent * > & InMeshComponents,const FTransform & InRootTransform=FTransform::Identity,const FString & InPackageName=FString ())
```

[Разбор связанной реализации](symbols-0959.md#sym-958174)

Комментарий исходника

```
Convert a set of mesh components in their current pose to a static mesh. 
@param	InMeshComponents		The mesh components we want to convert
@param	InRootTransform			The transform of the root of the mesh we want to output
@param	InPackageName			The package name to create the static mesh in. If this is empty then a dialog will be displayed to pick the mesh.
@return a new static mesh (specified by the user)
```

<a id="sym-958347"></a>

## FMeshUtilities::BuildSkeletalModelFromChunks

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 133 · prototype

```
void FMeshUtilities::BuildSkeletalModelFromChunks(FSkeletalMeshLODModel & LODModel,const FReferenceSkeleton & RefSkeleton,TArray<FSkinnedMeshChunk * > & Chunks,const TArray<int32> & PointToOriginalMap,bool bCacheOptimize=true)
```

[Разбор связанной реализации](symbols-0959.md#sym-958176)

Комментарий исходника

```
Builds a renderable skeletal mesh LOD model. Note that the array of chunks
will be destroyed during this process!
@param LODModel				Upon return contains a renderable skeletal mesh LOD model.
@param RefSkeleton			The reference skeleton associated with the model.
@param Chunks				Skinned mesh chunks from which to build the renderable model.
@param PointToOriginalMap	Maps a vertex's RawPointIdx to its index at import time.
```

<a id="sym-958348"></a>

## FMeshUtilities::FindOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 135 · prototype

```
void FMeshUtilities::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,float ComparisonThreshold) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958189)

<a id="sym-958349"></a>

## FMeshUtilities::FindOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 137 · prototype

```
void FMeshUtilities::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,FRawMesh const & RawMesh,float ComparisonThreshold) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958190)

<a id="sym-958350"></a>

## FMeshUtilities::StartupModule

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 139 · prototype

```
void FMeshUtilities::StartupModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958292)

Комментарий исходника

```
IModuleInterface interface.
```

<a id="sym-958351"></a>

## FMeshUtilities::ShutdownModule

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 140 · prototype

```
void FMeshUtilities::ShutdownModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958294)

<a id="sym-958352"></a>

## FMeshUtilities::ExtractMeshDataForGeometryCache

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 142 · prototype

```
void FMeshUtilities::ExtractMeshDataForGeometryCache(FRawMesh & RawMesh,const FMeshBuildSettings & BuildSettings,TArray<FStaticMeshBuildVertex> & OutVertices,TArray<TArray<uint32>> & OutPerSectionIndices,int32 ImportVersion)
```

[Разбор связанной реализации](symbols-0959.md#sym-958267)

<a id="sym-958353"></a>

## FMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 144 · prototype

```
void FMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,TArray<FBox2D> & OutBounds) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958268)

<a id="sym-958354"></a>

## FMeshUtilities::GenerateUniqueUVsForSkeletalMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 146 · prototype

```
bool FMeshUtilities::GenerateUniqueUVsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958296)

<a id="sym-958355"></a>

## FMeshUtilities::RemoveBonesFromMesh

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 148 · prototype

```
bool FMeshUtilities::RemoveBonesFromMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex,const TArray<FName> * BoneNamesToRemove) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958269)

<a id="sym-958356"></a>

## FMeshUtilities::GetBoneReductionData

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 149 · prototype

```
bool FMeshUtilities::GetBoneReductionData(const USkeletalMesh * SkeletalMesh,int32 LODIndex,TMap<uint16,uint16> & OutBonesToReplace) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958270)

<a id="sym-958357"></a>

## FMeshUtilities::CalculateTangents

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 151 · prototype

```
void FMeshUtilities::CalculateTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutNormals) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958297)

<a id="sym-958358"></a>

## FMeshUtilities::CalculateMikkTSpaceTangents

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 152 · prototype

```
void FMeshUtilities::CalculateMikkTSpaceTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<FVector3f> & InNormals,bool bIgnoreDegenerateTriangles,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958298)

<a id="sym-958359"></a>

## FMeshUtilities::CalculateNormals

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 153 · prototype

```
void FMeshUtilities::CalculateNormals(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutNormals) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958299)

<a id="sym-958360"></a>

## FMeshUtilities::CalculateOverlappingCorners

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 154 · prototype

```
void FMeshUtilities::CalculateOverlappingCorners(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,bool bIgnoreDegenerateTriangles,FOverlappingCorners & OutOverlappingCorners) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958300)

<a id="sym-958361"></a>

## FMeshUtilities::GenerateRuntimeSkinWeightData

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 156 · prototype

```
void FMeshUtilities::GenerateRuntimeSkinWeightData(const FSkeletalMeshLODModel * ImportedModel,const TArray<FRawSkinWeight> & InRawSkinWeights,bool bInUseHighPrecisionWeights,FRuntimeSkinWeightProfileData & InOutSkinWeightOverrideData,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices=nullptr) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958308)

<a id="sym-958362"></a>

## FMeshUtilities::CreateImportDataFromLODModel

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 158 · prototype

```
void FMeshUtilities::CreateImportDataFromLODModel(USkeletalMesh * SkeletalMesh,bool bInResetReductionAsNeeded) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958311)

<a id="sym-958363"></a>

## FMeshUtilities::RegisterMenus

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 160 · prototype

```
void FMeshUtilities::RegisterMenus()
```

[Разбор связанной реализации](symbols-0959.md#sym-958295)

<a id="sym-958364"></a>

## FMeshUtilities::AddMakeStaticMeshEntryToToolMenu

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 166 · prototype

```
void FMeshUtilities::AddMakeStaticMeshEntryToToolMenu(FName InToolbarName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958312)

<a id="sym-958365"></a>

## FMeshUtilities::AddLevelViewportMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 168 · prototype

```
void FMeshUtilities::AddLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0959.md#sym-958314)

<a id="sym-958366"></a>

## FMeshUtilities::RemoveLevelViewportMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 170 · prototype

```
void FMeshUtilities::RemoveLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0959.md#sym-958315)

<a id="sym-958367"></a>

## FMeshUtilities::GetLevelViewportContextMenuExtender

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 172 · prototype

```
TSharedRef<FExtender> FMeshUtilities::GetLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

[Разбор связанной реализации](symbols-0959.md#sym-958318)

<a id="sym-958368"></a>

## FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 174 · prototype

```
void FMeshUtilities::ConvertActorMeshesToStaticMeshUIAction(const TArray<AActor * > InActors)
```

[Разбор связанной реализации](symbols-0959.md#sym-958321)

<a id="sym-958369"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 183 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshUtilities,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-958370"></a>

## MeshUtilities::GenerateStratifiedUniformHemisphereSamples

Source/Developer/MeshUtilities/Private/MeshUtilitiesPrivate.h, строка 187 · prototype

```
void MeshUtilities::GenerateStratifiedUniformHemisphereSamples(int32 NumSamples,FRandomStream & RandomStream,TArray<FVector3f> & Samples)
```

[Разбор связанной реализации](symbols-0959.md#sym-958131)

Комментарий исходника

```
Generates unit length, stratified and uniformly distributed direction samples in a hemisphere.
```

<a id="sym-958371"></a>

## SkeletalMeshTools::AreSkelMeshVerticesEqual

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 20 · function

```
bool SkeletalMeshTools::AreSkelMeshVerticesEqual(const FSoftSkinBuildVertex & V1,const FSoftSkinBuildVertex & V2,const FOverlappingThresholds & OverlappingThresholds)
```

AST · строки 20–72

```
22 Если (!PointsEqual(V1.Position, V2.Position, OverlappingThresholds))
24   Возвращает false
27 Цикл — for(int32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
29   Если (!UVsEqual(V1.UVs[UVIdx], V2.UVs[UVIdx], OverlappingThresholds))
31     Возвращает false
35 Если (!NormalsEqual(V1.TangentX, V2.TangentX, OverlappingThresholds))
37   Возвращает false
40 Если (!NormalsEqual(V1.TangentY, V2.TangentY, OverlappingThresholds))
42   Возвращает false
45 Если (!NormalsEqual(V1.TangentZ, V2.TangentZ, OverlappingThresholds))
47   Возвращает false
50 Объявляет — bool InfluencesMatch = 1;
51 Цикл — for(uint32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
53   Если (V1.InfluenceBones[InfluenceIndex] != V2.InfluenceBones[InfluenceIndex] || V1.InfluenceWeights[InfluenceIndex] != V2.InfluenceWeights[InfluenceIndex])
56     Записывает в InfluencesMatch значение 0
57     Выходит из ближайшего цикла или switch — break;
61 Если (V1.Color != V2.Color)
63   Возвращает false
66 Если (!InfluencesMatch)
68   Возвращает false
71 Возвращает true
```

<a id="sym-958372"></a>

## SkeletalMeshTools::BuildSkeletalMeshChunks

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 74 · function

```
void SkeletalMeshTools::BuildSkeletalMeshChunks(const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FSoftSkinBuildVertex> & RawVertices,TArray<FSkeletalMeshVertIndexAndZ> & RawVertIndexAndZ,const FOverlappingThresholds & OverlappingThresholds,TArray<FSkinnedMeshChunk * > & OutChunks,bool & bOutTooManyVerts)
```

AST с фрагментами · строки 74–189

```
76 Объявляет — FOverlappingCorners OverlappingCorners;
77 Вызывает OverlappingCorners.Init(RawVertIndexAndZ.Num())
81 Операция — struct FCompareFSkeletalMeshVertIndexAndZ { FORCEINLINE bool operator()(const FSkeletalMeshVertIndexAndZ& A, const FSkeletalMeshVertIndexAndZ& B) const { return A.Z < B.Z; } }
90 Вызывает RawVertIndexAndZ.Sort(FCompareFSkeletalMeshVertIndexAndZ())
93 Цикл — for(int32 i = 0; i < RawVertIndexAndZ.Num(); i++)
96   Цикл — for(int32 j = i + 1; j < RawVertIndexAndZ.Num(); j++)
98     Если (FMath::Abs(RawVertIndexAndZ[j].Z - RawVertIndexAndZ[i].Z) > OverlappingThresholds.ThresholdPosition)
101       Выходит из ближайшего цикла или switch — break;
105     Если (PointsEqual( RawVertices[RawVertIndexAndZ[i].Index].Position, RawVertices[RawVertIndexAndZ[j].Index].Position, OverlappingThresholds))
109       Вызывает OverlappingCorners.Add(RawVertIndexAndZ[i].Index, RawVertIndexAndZ[j].Index)
114 Вызывает OverlappingCorners.FinishAdding()
116 Объявляет — TMap<FSkinnedMeshChunk* , TMap<int32, int32> > ChunkToFinalVerts;
119 Объявляет — uint32 TriangleIndices[3];
120 Цикл — for(int32 FaceIndex = 0; FaceIndex < Faces.Num(); FaceIndex++)
122   Объявляет — const SkeletalMeshImportData::FMeshFace& Face = Faces[FaceIndex];
125   Объявляет — FSkinnedMeshChunk* Chunk = NULL;
126   Цикл — for(int32 i = 0; i < OutChunks.Num(); ++i)
128     Если (OutChunks[i]->MaterialIndex == Face.MeshMaterialIndex)
130       Записывает в Chunk значение OutChunks[i]
131       Выходит из ближайшего цикла или switch — break;
134   Если (Chunk == NULL)
136     Записывает в Chunk значение new FSkinnedMeshChunk()
137     Записывает в Chunk->MaterialIndex значение Face.MeshMaterialIndex
138     Записывает в Chunk->OriginalSectionIndex значение OutChunks.Num()
139     Вызывает OutChunks.Add(Chunk)
142   Объявляет — TMap<int32, int32>& FinalVerts = ChunkToFinalVerts.FindOrAdd( Chunk );
144   Цикл — for(int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
146     Объявляет — int32 WedgeIndex = FaceIndex * 3 + VertexIndex;
147     Объявляет — const FSoftSkinBuildVertex& Vertex = RawVertices[WedgeIndex];
149     Объявляет — int32 FinalVertIndex = INDEX_NONE;
150     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(WedgeIndex);
152     Цикл — for(int32 k = 0; k < DupVerts.Num(); k++)
154       Если (DupVerts[k] >= WedgeIndex)
157         Выходит из ближайшего цикла или switch — break;
160       Объявляет — int32 *Location = FinalVerts.Find(DupVerts[k]);
161       Если (Location != NULL)
163         Если (SkeletalMeshTools::AreSkelMeshVerticesEqual(Vertex, Chunk->Vertices[*Location], OverlappingThresholds))
165           Записывает в FinalVertIndex значение *Location
166           Выходит из ближайшего цикла или switch — break;
170     Если (FinalVertIndex == INDEX_NONE)
172       Записывает в FinalVertIndex значение Chunk->Vertices.Add(Vertex)
173       Вызывает FinalVerts.Add(WedgeIndex, FinalVertIndex)
178     Записывает в TriangleIndices[VertexIndex] значение (uint32)FinalVertIndex
181   Если (TriangleIndices[0] != TriangleIndices[1] && TriangleIndices[0] != TriangleIndices[2] && TriangleIndices[1] != TriangleIndices[2])
183     Цикл — for(uint32 VertexIndex = 0; VertexIndex < 3; VertexIndex++)
185       Вызывает Chunk->Indices.Add(TriangleIndices[VertexIndex])
```

<a id="sym-958373"></a>

## SkeletalMeshTools::BuildSkeletalMeshChunks::FCompareFSkeletalMeshVertIndexAndZ::operator ()

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 83 · function

```
bool SkeletalMeshTools::BuildSkeletalMeshChunks::FCompareFSkeletalMeshVertIndexAndZ::operator ()(const FSkeletalMeshVertIndexAndZ & A,const FSkeletalMeshVertIndexAndZ & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 83–86

```
85 Возвращает A.Z < B.Z
```

<a id="sym-958374"></a>

## SkeletalMeshTools::PolygonShellsHelper::AddAdjacentFace

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 204 · function

```
void SkeletalMeshTools::PolygonShellsHelper::AddAdjacentFace(const TArray<uint32> & Indices,const TArray<FSoftSkinBuildVertex> & Vertices,TBitArray<> & FaceAdded,const TMap<int32,TArray<int32>> & VertexIndexToAdjacentFaces,const int32 FaceIndex,TArray<int32> & TriangleQueue,const bool bConnectByEdge)
```

AST · строки 204–272

```
206 Объявляет — int32 NumFaces = Indices.Num()/3;
207 Вызывает check(FaceAdded.Num() == NumFaces)
209 Объявляет — TMap<int32, int32> AdjacentFaceCommonVertices;
210 Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
212   Объявляет — int32 IndiceIndex = FaceIndex * 3 + Corner;
213   Вызывает checkSlow(Indices.IsValidIndex(IndiceIndex))
214   Объявляет — int32 VertexIndex = Indices[IndiceIndex];
215   Вызывает checkSlow(Vertices.IsValidIndex(VertexIndex))
216   Объявляет — const FSoftSkinBuildVertex& SoftSkinVertRef = Vertices[VertexIndex];
217   Объявляет — const FVector& PositionRef = (FVector)SoftSkinVertRef.Position;
218   Объявляет — const FVector& TangentXRef = (FVector)SoftSkinVertRef.TangentX;
219   Объявляет — const FVector& TangentYRef = (FVector)SoftSkinVertRef.TangentY;
220   Объявляет — const FVector& TangentZRef = (FVector)SoftSkinVertRef.TangentZ;
221   Объявляет — const FVector2f& UVRef = SoftSkinVertRef.UVs[0];
222   Объявляет — const FColor& ColorRef = SoftSkinVertRef.Color;
223   Объявляет — const TArray<int32>& AdjacentFaces = VertexIndexToAdjacentFaces.FindChecked(VertexIndex);
224   Цикл — for (int32 AdjacentFaceArrayIndex = 0; AdjacentFaceArrayIndex < AdjacentFaces.Num(); ++AdjacentFaceArrayIndex)
226     Объявляет — const int32 AdjacentFaceIndex = AdjacentFaces[AdjacentFaceArrayIndex];
227     Если (!FaceAdded[AdjacentFaceIndex] && AdjacentFaceIndex != FaceIndex)
230       Объявляет — bool bRealConnection = false;
231       Цикл — for (int32 AdjCorner = 0; AdjCorner < 3; AdjCorner++)
233         Объявляет — const int32 IndiceIndexAdj = AdjacentFaceIndex * 3 + AdjCorner;
234         Вызывает checkSlow(Indices.IsValidIndex(IndiceIndexAdj))
235         Объявляет — const int32 VertexIndexAdj = Indices[IndiceIndexAdj];
236         Вызывает checkSlow(Vertices.IsValidIndex(VertexIndexAdj))
237         Объявляет — const FSoftSkinBuildVertex& SoftSkinVertAdj = Vertices[VertexIndexAdj];
238         Если (PositionRef.Equals((FVector)SoftSkinVertAdj.Position, SMALL_NUMBER) && TangentXRef.Equals((FVector)SoftSkinVertAdj.TangentX, SMALL_NUMBER) && TangentYRef.Equals((FVector)SoftSkinVertAdj.TangentY, SMALL_NUMBER) && TangentZRef.Equals((FVector)SoftSkinVertAdj.TangentZ, SMALL_NUMBER) && UVRef.Equals(SoftSkinVertAdj.UVs[0], KINDA_SMALL_NUMBER) && ColorRef == SoftSkinVertAdj.Color)
245           Записывает в bRealConnection значение true
246           Выходит из ближайшего цикла или switch — break;
249       Если (!bRealConnection)
251         Переходит к следующей итерации — continue;
254       Объявляет — bool bAddConnected = !bConnectByEdge;
255       Если (bConnectByEdge)
257         Объявляет — int32& AdjacentFaceCommonVerticeCount = AdjacentFaceCommonVertices.FindOrAdd(AdjacentFaceIndex);
258         Операция — AdjacentFaceCommonVerticeCount++
260         Записывает в bAddConnected значение AdjacentFaceCommonVerticeCount > 1
263       Если (bAddConnected)
265         Вызывает TriangleQueue.Add(AdjacentFaceIndex)
267         Записывает в FaceAdded[AdjacentFaceIndex] значение true
```

<a id="sym-958375"></a>

## SkeletalMeshTools::PolygonShellsHelper::FillPolygonPatch

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 278 · function

```
void SkeletalMeshTools::PolygonShellsHelper::FillPolygonPatch(const TArray<uint32> & Indices,const TArray<FSoftSkinBuildVertex> & Vertices,const TMap<uint32,TArray<FBoneIndexType>> & AlternateBoneIDs,TArray<FPatchAndBoneInfluence> & PatchData,TArray<TArray<uint32>> & PatchIndexToIndices,TMap<int32,TArray<FBoneIndexType>> & BonesPerFace,const int32 MaxBonesPerChunk,const bool bConnectByEdge)
```

AST · строки 278–374

```
280 Объявляет — const int32 NumIndice = Indices.Num();
281 Объявляет — const int32 NumFace = NumIndice / 3;
282 Объявляет — int32 PatchIndex = 0;
285 Объявляет — TMap<int32, TArray<int32>> VertexIndexToAdjacentFaces;
286 Вызывает VertexIndexToAdjacentFaces.Reserve(Vertices.Num())
288 Вызывает BonesPerFace.Reserve(NumFace)
289 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFace; ++FaceIndex)
291   Объявляет — const int32 IndiceOffset = FaceIndex * 3;
292   Объявляет — TArray<FBoneIndexType>& FaceInfluenceBones = BonesPerFace.FindOrAdd(FaceIndex);
293   Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
295     Объявляет — const int32 IndiceIndex = IndiceOffset + Corner;
296     Вызывает checkSlow(Indices.IsValidIndex(IndiceIndex))
297     Объявляет — int32 VertexIndex = Indices[IndiceIndex];
298     Объявляет — TArray<int32>& AdjacentFaces = VertexIndexToAdjacentFaces.FindOrAdd(VertexIndex);
299     Вызывает AdjacentFaces.AddUnique(FaceIndex)
300     Объявляет — const FSoftSkinBuildVertex& SoftSkinVertex = Vertices[VertexIndex];
301     Цикл — for (int32 BoneIndex = 0; BoneIndex < MAX_TOTAL_INFLUENCES; ++BoneIndex)
303       Если (SoftSkinVertex.InfluenceWeights[BoneIndex] > 0)
305         Вызывает FaceInfluenceBones.AddUnique(SoftSkinVertex.InfluenceBones[BoneIndex])
309     Объявляет — const TArray<FBoneIndexType>* AlternateBones = AlternateBoneIDs.Find(SoftSkinVertex.PointWedgeIdx);
310     Если (AlternateBones)
312       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < AlternateBones->Num(); InfluenceIndex++)
314         Вызывает FaceInfluenceBones.AddUnique((*AlternateBones)[InfluenceIndex])
321 Объявляет — TBitArray<> FaceAdded;
322 Вызывает FaceAdded.Init(false, NumFace)
324 Объявляет — TArray<int32> TriangleQueue;
325 Вызывает TriangleQueue.Reserve(100)
328 Объявляет — TArray<uint32> AllocatedPatchIndexToIndices;
329 Вызывает AllocatedPatchIndexToIndices.Reserve(NumIndice)
330 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFace; ++FaceIndex)
333   Если (FaceAdded[FaceIndex])
335     Переходит к следующей итерации — continue;
337   Вызывает AllocatedPatchIndexToIndices.Reset()
340   Вызывает TriangleQueue.Reset()
341   Вызывает TriangleQueue.Add(FaceIndex)
342   Записывает в FaceAdded[FaceIndex] значение true
343   Цикл с условием — while (TriangleQueue.Num() > 0)
345     Объявляет — int32 CurrentTriangleIndex = TriangleQueue.Pop(EAllowShrinking::No);
346     Объявляет — TArray<FBoneIndexType> BonesToAdd = BonesPerFace[CurrentTriangleIndex];
347     Перебор — for (const FBoneIndexType BoneIndex : BonesToAdd)
349       Если (!PatchData.IsValidIndex(PatchIndex))
351         Вызывает PatchData.AddDefaulted(PatchData.Num() - PatchIndex + 1)
353       Вызывает PatchData[PatchIndex].UniqueBones.AddUnique(BoneIndex)
355     Объявляет — int32 IndiceOffset = CurrentTriangleIndex * 3;
356     Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
358       Объявляет — const int32 IndiceIndex = IndiceOffset + Corner;
359       Вызывает AllocatedPatchIndexToIndices.Add(IndiceIndex)
362     Вызывает checkSlow(PatchData.IsValidIndex(PatchIndex))
364     Вызывает AddAdjacentFace(Indices, Vertices, FaceAdded, VertexIndexToAdjacentFaces, CurrentTriangleIndex, TriangleQueue, bConnectByEdge)
368   Вызывает check(!PatchIndexToIndices.IsValidIndex(PatchIndex))
369   Вызывает PatchIndexToIndices.AddDefaulted()
370   Вызывает check(PatchIndexToIndices.IsValidIndex(PatchIndex))
371   Вызывает PatchIndexToIndices[PatchIndex].Append(AllocatedPatchIndexToIndices)
372   Операция — PatchIndex++
```

<a id="sym-958376"></a>

## SkeletalMeshTools::PolygonShellsHelper::RecursiveFillRemapIndices

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 376 · function

```
void SkeletalMeshTools::PolygonShellsHelper::RecursiveFillRemapIndices(const TArray<FPatchAndBoneInfluence> & PatchData,const int32 PatchIndex,const TArray<TArray<uint32>> & PatchIndexToIndices,TArray<uint32> & SrcChunkRemapIndicesIndex)
```

AST · строки 376–385

```
378 Вызывает SrcChunkRemapIndicesIndex.Append(PatchIndexToIndices[PatchIndex])
379 Вызывает checkSlow(PatchData.IsValidIndex(PatchIndex))
381 Цикл — for (int32 SubPatchIndex = 0; SubPatchIndex < PatchData[PatchIndex].PatchToChunkWith.Num(); ++SubPatchIndex)
383   Вызывает RecursiveFillRemapIndices(PatchData, PatchData[PatchIndex].PatchToChunkWith[SubPatchIndex], PatchIndexToIndices, SrcChunkRemapIndicesIndex)
```

<a id="sym-958377"></a>

## SkeletalMeshTools::PolygonShellsHelper::GatherShellUsingSameBones

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 388 · function

```
void SkeletalMeshTools::PolygonShellsHelper::GatherShellUsingSameBones(const int32 ParentPatchIndex,TArray<FPatchAndBoneInfluence> & PatchData,TBitArray<> & PatchConsumed,const int32 MaxBonesPerChunk)
```

AST · строки 388–422

```
390 Вызывает checkSlow(PatchData.IsValidIndex(ParentPatchIndex))
391 Объявляет — TArray<FBoneIndexType> UniqueBones = PatchData[ParentPatchIndex].UniqueBones;
392 Записывает в PatchData[ParentPatchIndex].bIsParent значение true
393 Если (UniqueBones.Num() > MaxBonesPerChunk)
395   Завершает вызов без значения
397 Цикл — for (int32 PatchIndex = ParentPatchIndex + 1; PatchIndex < PatchData.Num(); ++PatchIndex)
399   Если (PatchConsumed[PatchIndex])
401     Переходит к следующей итерации — continue;
404   Объявляет — TArray<FBoneIndexType> AddedBones;
405   Цикл — for (int32 BoneIndex = 0; BoneIndex < PatchData[PatchIndex].UniqueBones.Num(); ++BoneIndex)
407     Объявляет — FBoneIndexType BoneIndexType = PatchData[PatchIndex].UniqueBones[BoneIndex];
408     Если (!UniqueBones.Contains(BoneIndexType))
410       Вызывает AddedBones.AddUnique(BoneIndexType)
413   Если (AddedBones.Num() + UniqueBones.Num() <= MaxBonesPerChunk)
415     Вызывает UniqueBones.Append(AddedBones)
416     Записывает в PatchConsumed[PatchIndex] значение true
418     Вызывает checkSlow(!PatchData[PatchIndex].bIsParent)
419     Вызывает PatchData[ParentPatchIndex].PatchToChunkWith.Add(PatchIndex)
```

<a id="sym-958378"></a>

## SkeletalMeshTools::ChunkSkinnedVertices

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 425 · function

```
void SkeletalMeshTools::ChunkSkinnedVertices(TArray<FSkinnedMeshChunk * > & Chunks,TMap<uint32,TArray<FBoneIndexType>> & AlternateBoneIDs,int32 MaxBonesPerChunk)
```

AST с фрагментами · строки 425–613

```
427 Ветка препроцессора — #if WITH_EDITORONLY_DATA
429   Объявляет — bool bUseExperimentalChunking = GUseSkeletalMeshExperimentalChunking != 0;
432   Объявляет — TArray<FSkinnedMeshChunk*> SrcChunks;
433   Вызывает Exchange(Chunks,SrcChunks)
436   Операция — struct FCompareSkinnedMeshChunk { FORCEINLINE bool operator()(const FSkinnedMeshChunk& A,const FSkinnedMeshChunk& B) const { return A.MaterialIndex < B.MaterialIndex; } }
443   Вызывает SrcChunks.Sort(FCompareSkinnedMeshChunk())
445   Объявляет — TMap<int32, TArray<PolygonShellsHelper::FPatchAndBoneInfluence>> PatchDataPerSrcChunk;
446   Объявляет — TMap<int32, TArray<TArray<uint32>>> PatchIndexToIndicesPerSrcChunk;
447   Объявляет — TMap<int32, TMap<int32, TArray<FBoneIndexType>>> PatchIndexToBonesPerFace;
450   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < SrcChunks.Num(); ++ChunkIndex)
452     Объявляет — FSkinnedMeshChunk* ChunkToShell = SrcChunks[ChunkIndex];
453     Объявляет — TArray<uint32>& Indices = ChunkToShell->Indices;
454     Объявляет — TArray<FSoftSkinBuildVertex>& Vertices = ChunkToShell->Vertices;
455     Объявляет — TArray<PolygonShellsHelper::FPatchAndBoneInfluence>& PatchData = PatchDataPerSrcChunk.Add(ChunkIndex);
456     Объявляет — TArray<TArray<uint32>>& PatchIndexToIndices = PatchIndexToIndicesPerSrcChunk.Add(ChunkIndex);
457     Объявляет — TMap<int32, TArray<FBoneIndexType>>& BonesPerFace = PatchIndexToBonesPerFace.Add(ChunkIndex);
459     Объявляет — const bool bConnectByEdge = true;
460     Вызывает PolygonShellsHelper::FillPolygonPatch(Indices, Vertices, AlternateBoneIDs, PatchData, PatchIndexToIndices, BonesPerFace, MaxBonesPerChunk, bConnectByEdge)
463   Цикл — for (int32 SrcChunkIndex = 0; SrcChunkIndex < SrcChunks.Num(); ++SrcChunkIndex)
465     Объявляет — TArray<PolygonShellsHelper::FPatchAndBoneInfluence>& PatchData = PatchDataPerSrcChunk[SrcChunkIndex];
466     Объявляет — TBitArray<> PatchConsumed;
467     Вызывает PatchConsumed.Init(false, PatchData.Num())
469     Цикл — for (int32 PatchIndex = 0; PatchIndex < PatchData.Num(); ++PatchIndex)
471       Если (PatchConsumed[PatchIndex])
473         Переходит к следующей итерации — continue;
475       Записывает в PatchConsumed[PatchIndex] значение true
476       Вызывает PolygonShellsHelper::GatherShellUsingSameBones(PatchIndex, PatchData, PatchConsumed, MaxBonesPerChunk)
481   Объявляет — TIndirectArray<TArray<int32> > IndexMaps;
482   Цикл — for (int32 SrcChunkIndex = 0; SrcChunkIndex < SrcChunks.Num(); ++SrcChunkIndex)
484     Объявляет — FSkinnedMeshChunk* SrcChunk = SrcChunks[SrcChunkIndex];
485     Записывает в SrcChunk->OriginalSectionIndex значение SrcChunkIndex
486     Объявляет — int32 FirstChunkIndex = Chunks.Num();
488     Объявляет — TArray<uint32> SrcChunkRemapIndicesIndex;
489     Вызывает SrcChunkRemapIndicesIndex.Reserve(SrcChunk->Indices.Num())
490     Объявляет — TArray<PolygonShellsHelper::FPatchAndBoneInfluence>& PatchData = PatchDataPerSrcChunk[SrcChunkIndex];
491     Объявляет — const TArray<TArray<uint32>>& PatchIndexToIndices = PatchIndexToIndicesPerSrcChunk[SrcChunkIndex];
492     Объявляет — const TMap<int32, TArray<FBoneIndexType>>& BonesPerFace = PatchIndexToBonesPerFace[SrcChunkIndex];
494     Цикл — for (int32 PatchIndex = 0; PatchIndex < PatchData.Num(); ++PatchIndex)
496       Если (!PatchData[PatchIndex].bIsParent)
498         Переходит к следующей итерации — continue;
500       Вызывает SrcChunkRemapIndicesIndex.Reset()
501       Вызывает PolygonShellsHelper::RecursiveFillRemapIndices(PatchData, PatchIndex, PatchIndexToIndices, SrcChunkRemapIndicesIndex)
504       Объявляет — int32 LastCreatedChunkIndex = FirstChunkIndex;
505       Объявляет — const int32 PatchInitialChunkIndex = Chunks.Num();
507       Объявляет — auto CreateChunk = [&SrcChunk, &FirstChunkIndex, &LastCreatedChunkIndex, &Chunks, &IndexMaps](FSkinnedMeshChunk** DestinationChunk) { (*DestinationChunk) = new FSkinnedMeshChunk(); LastCreatedChunkIndex = Chunks.Add(*DestinationChunk); (*DestinationChunk)->MaterialIndex = SrcChunk->MaterialIndex; (*DestinationChunk)->OriginalSectionIndex = SrcChunk->OriginalSectionIndex; (*DestinationChunk)->ParentChunkSectionIndex = LastCreatedChunkIndex == FirstChunkIndex ? INDEX_NONE : FirstChunkIndex; TArray<int32>& IndexMap = *new TArray<int32>(); IndexMaps.Add(&IndexMap); IndexMap.AddUninitialized(SrcChunk->Vertices.Num()); FMemory::Memset(IndexMap.GetData(), 0xff, IndexMap.GetTypeSize()*IndexMap.Num()); };
522       Объявляет — FSkinnedMeshChunk* DestChunk = NULL;
523       Вызывает CreateChunk(&DestChunk)
527       Цикл — for (int32 i = 0; i < SrcChunkRemapIndicesIndex.Num(); i += 3)
530         Объявляет — int32 IndiceIndex = SrcChunkRemapIndicesIndex[i];
532         Объявляет — const int32 FaceIndex = (IndiceIndex / 3);
533         Объявляет — const TArray<FBoneIndexType>& UniqueBones = BonesPerFace.FindChecked(FaceIndex);
536         Объявляет — FSkinnedMeshChunk* DestChunk = NULL;
537         Объявляет — int32 DestChunkIndex = bUseExperimentalChunking ? PatchInitialChunkIndex : LastCreatedChunkIndex;
538         Объявляет — int32 SmallestNumBoneToAdd = MAX_int32;
539         Цикл — for (int32 ChunkIndex = DestChunkIndex; ChunkIndex < Chunks.Num(); ++ChunkIndex)
541           Объявляет — const TArray<FBoneIndexType>& BoneMap = Chunks[ChunkIndex]->BoneMap;
542           Объявляет — int32 NumUniqueBones = 0;
543           Цикл — for (int32 j = 0; j < UniqueBones.Num(); ++j)
545             Обновляет NumUniqueBones операцией += с (BoneMap.Contains(UniqueBones[j]) ? 0 : 1)
546             Если (NumUniqueBones == SmallestNumBoneToAdd)
549               Выходит из ближайшего цикла или switch — break;
552           Если (NumUniqueBones + BoneMap.Num() <= MaxBonesPerChunk && NumUniqueBones < SmallestNumBoneToAdd)
555             Записывает в SmallestNumBoneToAdd значение NumUniqueBones
556             Записывает в DestChunkIndex значение ChunkIndex
557             Записывает в DestChunk значение Chunks[ChunkIndex]
558             Если (SmallestNumBoneToAdd == 0)
561               Выходит из ближайшего цикла или switch — break;
567         Если (DestChunk == NULL)
569           Вызывает CreateChunk(&DestChunk)
572           Записывает в DestChunkIndex значение LastCreatedChunkIndex
574         Объявляет — TArray<int32>& IndexMap = IndexMaps[DestChunkIndex];
577         Цикл — for (int32 j = 0; j < UniqueBones.Num(); ++j)
579           Вызывает DestChunk->BoneMap.AddUnique(UniqueBones[j])
583         Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
585           Объявляет — int32 VertexIndex = SrcChunk->Indices[IndiceIndex + Corner];
586           Объявляет — int32 DestIndex = IndexMap[VertexIndex];
587           Если (DestIndex == INDEX_NONE)
589             Записывает в DestIndex значение DestChunk->Vertices.Add(SrcChunk->Vertices[VertexIndex])
590             Объявляет — FSoftSkinBuildVertex& V = DestChunk->Vertices[DestIndex];
591             Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
593               Если (V.InfluenceWeights[InfluenceIndex] > 0)
595                 Объявляет — int32 MappedIndex = DestChunk->BoneMap.Find(V.InfluenceBones[InfluenceIndex]);
596                 Вызывает checkSlow(DestChunk->BoneMap.IsValidIndex(MappedIndex))
597                 Записывает в V.InfluenceBones[InfluenceIndex] значение MappedIndex
600             Записывает в IndexMap[VertexIndex] значение DestIndex
602           Вызывает DestChunk->Indices.Add(DestIndex)
609     Операция — delete SrcChunks[SrcChunkIndex]
610     Записывает в SrcChunks[SrcChunkIndex] значение NULL
```

<a id="sym-958379"></a>

## SkeletalMeshTools::ChunkSkinnedVertices::FCompareSkinnedMeshChunk::operator ()

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 438 · function

```
bool SkeletalMeshTools::ChunkSkinnedVertices::FCompareSkinnedMeshChunk::operator ()(const FSkinnedMeshChunk & A,const FSkinnedMeshChunk & B) const
```

Результат определяет оператор < для левого операнда A.MaterialIndex и правого операнда B.MaterialIndex.

AST · строки 438–441

```
440 Возвращает A.MaterialIndex < B.MaterialIndex
```

<a id="sym-958380"></a>

## SkeletalMeshTools::ChunkSkinnedVertices::__anon137eacc00102

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.cpp, строка 508 · function

```
SkeletalMeshTools::ChunkSkinnedVertices::__anon137eacc00102(FSkinnedMeshChunk** DestinationChunk)
```

Лямбда AST · строки 508–518

```
507 Захват лямбды — [&SrcChunk, &FirstChunkIndex, &LastCreatedChunkIndex, &Chunks, &IndexMaps]
509 Записывает в (*DestinationChunk) значение new FSkinnedMeshChunk()
510 Записывает в LastCreatedChunkIndex значение Chunks.Add(*DestinationChunk)
511 Записывает в (*DestinationChunk)->MaterialIndex значение SrcChunk->MaterialIndex
512 Записывает в (*DestinationChunk)->OriginalSectionIndex значение SrcChunk->OriginalSectionIndex
513 Записывает в (*DestinationChunk)->ParentChunkSectionIndex значение LastCreatedChunkIndex == FirstChunkIndex ? INDEX_NONE : FirstChunkIndex
514 Объявляет — TArray<int32>& IndexMap = *new TArray<int32>();
515 Вызывает IndexMaps.Add(&IndexMap)
516 Вызывает IndexMap.AddUninitialized(SrcChunk->Vertices.Num())
517 Вызывает FMemory::Memset(IndexMap.GetData(), 0xff, IndexMap.GetTypeSize()*IndexMap.Num())
```

<a id="sym-958381"></a>

## SkeletalMeshTools::SkeletalMesh_UVsEqual

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.h, строка 81 · function

```
bool SkeletalMeshTools::SkeletalMesh_UVsEqual(const SkeletalMeshImportData::FMeshWedge & V1,const SkeletalMeshImportData::FMeshWedge & V2,const FOverlappingThresholds & OverlappingThresholds,const int32 UVIndex=0)
```

AST · строки 81–93

```
83 Объявляет — const FVector2f& UV1 = V1.UVs[UVIndex];
84 Объявляет — const FVector2f& UV2 = V2.UVs[UVIndex];
86 Если (FMath::Abs(UV1.X - UV2.X) > OverlappingThresholds.ThresholdUV)
87   Возвращает 0
89 Если (FMath::Abs(UV1.Y - UV2.Y) > OverlappingThresholds.ThresholdUV)
90   Возвращает 0
92 Возвращает 1
```

<a id="sym-958382"></a>

## SkeletalMeshTools::AreSkelMeshVerticesEqual

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.h, строка 96 · prototype

```
bool SkeletalMeshTools::AreSkelMeshVerticesEqual(const FSoftSkinBuildVertex & V1,const FSoftSkinBuildVertex & V2,const FOverlappingThresholds & OverlappingThresholds)
```

[Разбор связанной реализации](symbols-0959.md#sym-958371)

Комментарий исходника

```
@return true if V1 and V2 are equal
```

<a id="sym-958383"></a>

## SkeletalMeshTools::BuildSkeletalMeshChunks

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.h, строка 107 · prototype

```
void SkeletalMeshTools::BuildSkeletalMeshChunks(const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FSoftSkinBuildVertex> & RawVertices,TArray<FSkeletalMeshVertIndexAndZ> & RawVertIndexAndZ,const FOverlappingThresholds & OverlappingThresholds,TArray<FSkinnedMeshChunk * > & OutChunks,bool & bOutTooManyVerts)
```

[Разбор связанной реализации](symbols-0959.md#sym-958372)

Комментарий исходника

```
Creates chunks and populates the vertex and index arrays inside each chunk

@param Faces						List of raw faces
@param RawVertices				List of raw created, unordered, unwelded vertices
@param RawVertIndexAndZ			List of indices into the RawVertices array and each raw vertex Z position.  This is used for fast lookup of overlapping vertices
@param OverlappingThresholds		The thresholds to use to compute overlap vertex instance
@param OutChunks					Created array of chunks
```

<a id="sym-958384"></a>

## SkeletalMeshTools::ChunkSkinnedVertices

Source/Developer/MeshUtilities/Private/SkeletalMeshTools.h, строка 114 · prototype

```
void SkeletalMeshTools::ChunkSkinnedVertices(TArray<FSkinnedMeshChunk * > & Chunks,TMap<uint32,TArray<FBoneIndexType>> & AlternateBoneIDs,int32 MaxBonesPerChunk)
```

[Разбор связанной реализации](symbols-0959.md#sym-958378)

Комментарий исходника

```
Splits chunks to satisfy the requested maximum number of bones per chunk
@param Chunks			Chunks to split. Upon return contains the results of splitting chunks.
@param MaxBonesPerChunk	The maximum number of bones a chunk may reference.
```

<a id="sym-958385"></a>

## IMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 87 · prototype

```
bool IMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958386"></a>

## IMeshUtilities::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 88 · prototype

```
bool IMeshUtilities::GenerateUniqueUVsForStaticMesh(const FRawMesh & RawMesh,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2f> & OutTexCoords) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958387"></a>

## IMeshUtilities::GetVersionString

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 92 · prototype

```
const FString & IMeshUtilities::GetVersionString() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958388"></a>

## IMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 99 · prototype

```
void IMeshUtilities::FixupMaterialSlotNames(UStaticMesh * StaticMesh) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958389"></a>

## IMeshUtilities::FixupMaterialSlotNames

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 106 · prototype

```
void IMeshUtilities::FixupMaterialSlotNames(USkeletalMesh * SkeletalMesh) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958390"></a>

## IMeshUtilities::BuildStaticMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 112 · prototype

```
bool IMeshUtilities::BuildStaticMesh(class FStaticMeshRenderData & OutRenderData,UStaticMesh * StaticMesh,const class FStaticMeshLODGroup & LODGroup)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958391"></a>

## IMeshUtilities::BuildStaticMeshVertexAndIndexBuffers

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 118 · prototype

```
void IMeshUtilities::BuildStaticMeshVertexAndIndexBuffers(TArray<FStaticMeshBuildVertex> & OutVertices,TArray<TArray<uint32>> & OutPerSectionIndices,TArray<int32> & OutWedgeMap,const FRawMesh & RawMesh,const FOverlappingCorners & OverlappingCorners,const TMap<uint32,uint32> & MaterialToSectionMapping,float ComparisonThreshold,FVector3f BuildScale,int32 ImportVersion)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958392"></a>

## IMeshUtilities::GenerateStaticMeshLODs

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 135 · prototype

```
bool IMeshUtilities::GenerateStaticMeshLODs(UStaticMesh * StaticMesh,const class FStaticMeshLODGroup & LODGroup)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958393"></a>

## IMeshUtilities::GenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 141 · prototype

```
void IMeshUtilities::GenerateSignedDistanceFieldVolumeData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided,class FDistanceFieldVolumeData & OutData)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958394"></a>

## IMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 148 · prototype

```
int64_t IMeshUtilities::MemoryForGenerateSignedDistanceFieldVolumeData(const FMeshDataForDerivedDataTask & MeshData,float DistanceFieldResolutionScale)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958395"></a>

## IMeshUtilities::GenerateSignedDistanceFieldVolumeData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 154 · function

```
void IMeshUtilities::GenerateSignedDistanceFieldVolumeData(FString MeshName,const FSourceMeshDataForDerivedDataTask & SourceMeshData,const FStaticMeshLODResources & LODModel,class FQueuedThreadPool & ThreadPool,const TArray<FSignedDistanceFieldBuildSectionData> & SectionData,const FBoxSphereBounds3f & Bounds,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided,class FDistanceFieldVolumeData & OutData)
```

AST · строки 154–172

```
165 Объявляет — FMeshDataForDerivedDataTask MeshData;
166 Записывает в MeshData.SourceMeshData значение &SourceMeshData
167 Записывает в MeshData.LODModel значение &LODModel
168 Записывает в MeshData.SectionData значение SectionData
169 Записывает в MeshData.Bounds значение Bounds
171 Вызывает GenerateSignedDistanceFieldVolumeData(MeshName, MeshData, DistanceFieldResolutionScale, bGenerateAsIfTwoSided, OutData)
```

<a id="sym-958396"></a>

## IMeshUtilities::MemoryForGenerateMeshCardRepresentation

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 174 · prototype

```
int64 IMeshUtilities::MemoryForGenerateMeshCardRepresentation(uint64_t IndexCount)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958397"></a>

## IMeshUtilities::GenerateCardRepresentationData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 176 · prototype

```
bool IMeshUtilities::GenerateCardRepresentationData(FString MeshName,const FMeshDataForDerivedDataTask & MeshData,const class FDistanceFieldVolumeData * DistanceFieldVolumeData,int32 MaxLumenMeshCards,bool bGenerateAsIfTwoSided,class FCardRepresentationData & OutData)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958398"></a>

## IMeshUtilities::GenerateCardRepresentationData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 185 · function

```
bool IMeshUtilities::GenerateCardRepresentationData(FString MeshName,const FSourceMeshDataForDerivedDataTask & SourceMeshData,const FStaticMeshLODResources & LODModel,class FQueuedThreadPool & ThreadPool,const TArray<FSignedDistanceFieldBuildSectionData> & SectionData,const FBoxSphereBounds & Bounds,const class FDistanceFieldVolumeData * DistanceFieldVolumeData,int32 MaxLumenMeshCards,bool bGenerateAsIfTwoSided,class FCardRepresentationData & OutData)
```

AST · строки 185–204

```
197 Объявляет — FMeshDataForDerivedDataTask MeshData;
198 Записывает в MeshData.SourceMeshData значение &SourceMeshData
199 Записывает в MeshData.LODModel значение &LODModel
200 Записывает в MeshData.SectionData значение SectionData
201 Записывает в MeshData.Bounds значение (FBoxSphereBounds3f)Bounds
203 Возвращает GenerateCardRepresentationData(MeshName, MeshData, DistanceFieldVolumeData, MaxLumenMeshCards, bGenerateAsIfTwoSided, OutData)
```

<a id="sym-958399"></a>

## IMeshUtilities::MeshBuildOptions::MeshBuildOptions

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 209 · function

```
IMeshUtilities::MeshBuildOptions::MeshBuildOptions()
```

AST · строки 209–219

```
210 Инициализирует — : BoneInfluenceLimit(0) , bRemoveDegenerateTriangles(false) , bComputeNormals(true) , bComputeTangents(true) , bUseMikkTSpace(false) , bComputeWeightedNormals(false) , bCacheOptimize(true) , TargetPlatform(nullptr)
218 Пустое тело функции.
```

<a id="sym-958400"></a>

## IMeshUtilities::MeshBuildOptions::FillOptions

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 231 · function

```
void IMeshUtilities::MeshBuildOptions::FillOptions(const FSkeletalMeshBuildSettings & SkeletalMeshBuildSettings)
```

AST · строки 231–243

```
233 Записывает в OverlappingThresholds.ThresholdPosition значение SkeletalMeshBuildSettings.ThresholdPosition
234 Записывает в OverlappingThresholds.ThresholdTangentNormal значение SkeletalMeshBuildSettings.ThresholdTangentNormal
235 Записывает в OverlappingThresholds.ThresholdUV значение SkeletalMeshBuildSettings.ThresholdUV
236 Записывает в OverlappingThresholds.MorphThresholdPosition значение SkeletalMeshBuildSettings.MorphThresholdPosition
237 Записывает в BoneInfluenceLimit значение SkeletalMeshBuildSettings.BoneInfluenceLimit
238 Записывает в bComputeNormals значение SkeletalMeshBuildSettings.bRecomputeNormals
239 Записывает в bComputeTangents значение SkeletalMeshBuildSettings.bRecomputeTangents
240 Записывает в bUseMikkTSpace значение SkeletalMeshBuildSettings.bUseMikkTSpace
241 Записывает в bComputeWeightedNormals значение SkeletalMeshBuildSettings.bComputeWeightedNormals
242 Записывает в bRemoveDegenerateTriangles значение SkeletalMeshBuildSettings.bRemoveDegenerates
```

<a id="sym-958401"></a>

## IMeshUtilities::BuildSkeletalMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 250 · prototype

```
bool IMeshUtilities::BuildSkeletalMesh(FSkeletalMeshLODModel & LODModel,const FString & SkeletalMeshName,const FReferenceSkeleton & RefSkeleton,const TArray<SkeletalMeshImportData::FVertInfluence> & Influences,const TArray<SkeletalMeshImportData::FMeshWedge> & Wedges,const TArray<SkeletalMeshImportData::FMeshFace> & Faces,const TArray<FVector3f> & Points,const TArray<int32> & PointToOriginalMap,const MeshBuildOptions & BuildOptions=MeshBuildOptions (),TArray<FText> * OutWarningMessages=NULL,TArray<FName> * OutWarningNames=NULL)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958402"></a>

## IMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 266 · prototype

```
void IMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint16> & Indices)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958403"></a>

## IMeshUtilities::CacheOptimizeIndexBuffer

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 269 · prototype

```
void IMeshUtilities::CacheOptimizeIndexBuffer(TArray<uint32> & Indices)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958404"></a>

## IMeshUtilities::BuildSkeletalAdjacencyIndexBuffer

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 272 · prototype

```
void IMeshUtilities::BuildSkeletalAdjacencyIndexBuffer(const TArray<struct FSoftSkinVertex> & VertexBuffer,const uint32 TexCoordCount,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958405"></a>

## IMeshUtilities::CalculateTriangleTangent

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 290 · prototype

```
void IMeshUtilities::CalculateTriangleTangent(const FSoftSkinVertex & VertexA,const FSoftSkinVertex & VertexB,const FSoftSkinVertex & VertexC,TArray<FVector3f> & OutTangents,float CompareThreshold)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958406"></a>

## IMeshUtilities::CalcBoneVertInfos

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 300 · prototype

```
void IMeshUtilities::CalcBoneVertInfos(USkeletalMesh * SkeletalMesh,TArray<FBoneVertInfo> & Infos,bool bOnlyDominant,int32 LodIndex=0)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958407"></a>

## IMeshUtilities::ConvertMeshesToStaticMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 309 · prototype

```
UStaticMesh * IMeshUtilities::ConvertMeshesToStaticMesh(const TArray<UMeshComponent * > & InMeshComponents,const FTransform & InRootTransform=FTransform::Identity,const FString & InPackageName=FString ())
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958408"></a>

## IMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 317 · prototype

```
void IMeshUtilities::CalculateTextureCoordinateBoundsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,TArray<FBox2D> & OutBounds) const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958409"></a>

## IMeshUtilities::GenerateUniqueUVsForSkeletalMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 326 · prototype

```
bool IMeshUtilities::GenerateUniqueUVsForSkeletalMesh(const FSkeletalMeshLODModel & LODModel,int32 TextureResolution,TArray<FVector2f> & OutTexCoords) const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958410"></a>

## IMeshUtilities::RemoveBonesFromMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 337 · prototype

```
bool IMeshUtilities::RemoveBonesFromMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex,const TArray<FName> * BoneNamesToRemove) const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958411"></a>

## IMeshUtilities::GetBoneReductionData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 350 · prototype

```
bool IMeshUtilities::GetBoneReductionData(const USkeletalMesh * SkeletalMesh,int32 LODIndex,TMap<uint16,uint16> & OutBonesToReplace) const
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958412"></a>

## IMeshUtilities::CalculateTangents

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 364 · prototype

```
void IMeshUtilities::CalculateTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY,TArray<FVector3f> & OutNormals) const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958413"></a>

## IMeshUtilities::CalculateMikkTSpaceTangents

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 377 · prototype

```
void IMeshUtilities::CalculateMikkTSpaceTangents(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<FVector3f> & InNormals,bool bIgnoreDegenerateTriangles,TArray<FVector3f> & OutTangentX,TArray<FVector3f> & OutTangentY) const
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958414"></a>

## IMeshUtilities::CalculateNormals

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 389 · prototype

```
void IMeshUtilities::CalculateNormals(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,const TArray<FVector2f> & InUVs,const TArray<uint32> & InSmoothingGroupIndices,const uint32 InTangentOptions,TArray<FVector3f> & OutNormals) const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958415"></a>

## IMeshUtilities::CalculateOverlappingCorners

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 399 · prototype

```
void IMeshUtilities::CalculateOverlappingCorners(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,bool bIgnoreDegenerateTriangles,FOverlappingCorners & OutOverlappingCorners) const
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958416"></a>

## IMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 401 · prototype

```
void IMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,FRawMesh & OutRawMesh) const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958417"></a>

## IMeshUtilities::RecomputeTangentsAndNormalsForRawMesh

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 402 · prototype

```
void IMeshUtilities::RecomputeTangentsAndNormalsForRawMesh(bool bRecomputeTangents,bool bRecomputeNormals,const FMeshBuildSettings & InBuildSettings,const FOverlappingCorners & InOverlappingCorners,FRawMesh & OutRawMesh) const
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958418"></a>

## IMeshUtilities::FindOverlappingCorners

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 404 · prototype

```
void IMeshUtilities::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,float ComparisonThreshold) const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958419"></a>

## IMeshUtilities::GenerateRuntimeSkinWeightData

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 407 · prototype

```
void IMeshUtilities::GenerateRuntimeSkinWeightData(const FSkeletalMeshLODModel * ImportedModel,const TArray<FRawSkinWeight> & InRawSkinWeights,bool bInUseHighPrecisionWeights,struct FRuntimeSkinWeightProfileData & InOutSkinWeightOverrideData,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices=nullptr) const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958420"></a>

## IMeshUtilities::CreateImportDataFromLODModel

Source/Developer/MeshUtilities/Public/MeshUtilities.h, строка 420 · prototype

```
void IMeshUtilities::CreateImportDataFromLODModel(USkeletalMesh * InSkeletalMesh,bool bInResetReductionAsNeeded=false) const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958421"></a>

## GetDominantBoneIndex

Source/Developer/MeshUtilitiesEngine/Private/MeshUtilitiesEngine.cpp, строка 11 · function

```
FBoneIndexType GetDominantBoneIndex(const FSkinWeightInfo & VertexInfluences)
```

AST · строки 11–25

```
13 Объявляет — FBoneIndexType MaxWeightBone = 0;
14 Объявляет — uint16 MaxWeightWeight = 0;
15 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
17   Если (VertexInfluences.InfluenceWeights[InfluenceIndex] > MaxWeightWeight)
19     Записывает в MaxWeightWeight значение VertexInfluences.InfluenceWeights[InfluenceIndex]
20     Записывает в MaxWeightBone значение VertexInfluences.InfluenceBones[InfluenceIndex]
24 Возвращает MaxWeightBone
```

<a id="sym-958422"></a>

## FMeshUtilitiesEngine::CalcBoneVertInfos

Source/Developer/MeshUtilitiesEngine/Private/MeshUtilitiesEngine.cpp, строка 27 · function

```
void FMeshUtilitiesEngine::CalcBoneVertInfos(USkeletalMesh * SkeletalMesh,TArray<FBoneVertInfo> & Infos,bool bOnlyDominant,int32 SourceLodIndex)
```

AST · строки 27–94

```
30 Объявляет — const int32 LodIndex = SkeletalMesh->IsValidLODIndex(SourceLodIndex) ? SourceLodIndex : 0;
32 Вызывает SkeletalMesh->CalculateInvRefMatrices()
33 Вызывает check(SkeletalMesh->GetRefSkeleton().GetRawBoneNum() == SkeletalMesh->GetRefBasesInvMatrix().Num())
35 Вызывает Infos.Empty()
37 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
38 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LodIndex))
40   Завершает вызов без значения
43 Объявляет — const FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LodIndex];
44 Если (!LODRenderData.StaticVertexBuffers.PositionVertexBuffer.GetAllowCPUAccess() || !LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() || !LODRenderData.SkinWeightVertexBuffer.GetNeedsCPUAccess())
48   Завершает вызов без значения
51 Объявляет — const FPositionVertexBuffer& PositionBuffer = LODRenderData.StaticVertexBuffers.PositionVertexBuffer;
52 Объявляет — const FStaticMeshVertexBuffer& TangentBuffer = LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer;
54 Вызывает Infos.AddZeroed(SkeletalMesh->GetRefSkeleton().GetRawBoneNum())
56 Объявляет — TArray<FSkinWeightInfo> SkinWeights;
57 Вызывает LODRenderData.SkinWeightVertexBuffer.GetSkinWeights(SkinWeights)
59 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODRenderData.RenderSections.Num(); SectionIndex++)
61   Объявляет — const FSkelMeshRenderSection& RenderSection = LODRenderData.RenderSections[SectionIndex];
62   Цикл — for (int32 SectionVertexIndex = 0; SectionVertexIndex < static_cast<int32>(RenderSection.NumVertices); SectionVertexIndex++)
64     Объявляет — const int32 VertexIndex = SectionVertexIndex + RenderSection.BaseVertexIndex;
65     Если (bOnlyDominant)
67       Объявляет — const int32 BoneIndex = RenderSection.BoneMap[GetDominantBoneIndex(SkinWeights[VertexIndex])];
69       Объявляет — FVector3f LocalPos = SkeletalMesh->GetRefBasesInvMatrix()[BoneIndex].TransformPosition(PositionBuffer.VertexPosition(VertexIndex));
70       Вызывает Infos[BoneIndex].Positions.Add(LocalPos)
72       Объявляет — FVector3f LocalNormal = SkeletalMesh->GetRefBasesInvMatrix()[BoneIndex].TransformVector(TangentBuffer.VertexTangentZ(VertexIndex));
73       Вызывает Infos[BoneIndex].Normals.Add(LocalNormal)
75     Иначе
77       Объявляет — const FSkinWeightInfo& BoneWeightInfo = SkinWeights[VertexIndex];
78       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
80         Если (BoneWeightInfo.InfluenceWeights[InfluenceIndex] > 0)
82           Объявляет — int32 BoneIndex = RenderSection.BoneMap[BoneWeightInfo.InfluenceBones[InfluenceIndex]];
84           Объявляет — FVector3f LocalPos = SkeletalMesh->GetRefBasesInvMatrix()[BoneIndex].TransformPosition(PositionBuffer.VertexPosition(VertexIndex));
85           Вызывает Infos[BoneIndex].Positions.Add(LocalPos)
87           Объявляет — FVector3f LocalNormal = SkeletalMesh->GetRefBasesInvMatrix()[BoneIndex].TransformVector(TangentBuffer.VertexTangentZ(VertexIndex));
88           Вызывает Infos[BoneIndex].Normals.Add(LocalNormal)
```

<a id="sym-958423"></a>

## FMeshUtilitiesEngine::CalcBoneVertInfos

Source/Developer/MeshUtilitiesEngine/Public/MeshUtilitiesEngine.h, строка 24 · prototype

```
UE_API void FMeshUtilitiesEngine::CalcBoneVertInfos(USkeletalMesh * SkeletalMesh,TArray<FBoneVertInfo> & Infos,bool bOnlyDominant,int32 SourceLodIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958422)

Комментарий исходника

```
Calculate the verts associated weighted to each bone of the skeleton.
The vertices returned are in the local space of the bone.

@param	SkeletalMesh	The target skeletal mesh.
@param	Infos			The output array of vertices associated with each bone.
@param	bOnlyDominant	Controls whether a vertex is added to the info for a bone if it is most controlled by that bone, or if that bone has ANY influence on that vert.
@param	SourceLodIndex	Use the specified LOD index to query the bone vert info.
```

<a id="sym-958424"></a>

## FMessageFilter::OnMouseButtonUp

Source/Developer/MessageLog/Private/MessageFilter.cpp, строка 6 · function

```
FReply FMessageFilter::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 6–10

```
8 Вызывает RefreshCallback.Broadcast()
9 Возвращает FReply::Handled()
```

<a id="sym-958425"></a>

## FMessageFilter::OnGetDisplayCheckState

Source/Developer/MessageLog/Private/MessageFilter.cpp, строка 12 · function

```
ECheckBoxState FMessageFilter::OnGetDisplayCheckState() const
```

Выбирает возвращаемое выражение по условию Display. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 12–15

```
14 Возвращает Display ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-958426"></a>

## FMessageFilter::OnDisplayCheckStateChanged

Source/Developer/MessageLog/Private/MessageFilter.cpp, строка 17 · function

```
void FMessageFilter::OnDisplayCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 17–21

```
19 Записывает в Display значение InNewState == ECheckBoxState::Checked
20 Вызывает RefreshCallback.Broadcast()
```

<a id="sym-958427"></a>

## FMessageFilter::FMessageFilter

Source/Developer/MessageLog/Private/MessageFilter.h, строка 17 · function

```
FMessageFilter::FMessageFilter(const FText & InName,const FSlateIcon & InIcon)
```

AST · строки 17–21

```
18 Инициализирует — : Name(InName) , Icon(InIcon) , Display(true)
21 Пустое тело функции.
```

<a id="sym-958428"></a>

## FMessageFilter::~FMessageFilter

Source/Developer/MessageLog/Private/MessageFilter.h, строка 23 · prototype

```
FMessageFilter::~FMessageFilter()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958429"></a>

## FMessageFilter::OnMouseButtonUp

Source/Developer/MessageLog/Private/MessageFilter.h, строка 26 · prototype

```
FReply FMessageFilter::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0959.md#sym-958424)

Комментарий исходника

```
Fires a callback when the mouse is released on an option (not linked to states)
```

<a id="sym-958430"></a>

## FMessageFilter::OnGetDisplayCheckState

Source/Developer/MessageLog/Private/MessageFilter.h, строка 29 · prototype

```
ECheckBoxState FMessageFilter::OnGetDisplayCheckState() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958425)

Комментарий исходника

```
Gets the display state to send to a display filter check box
```

<a id="sym-958431"></a>

## FMessageFilter::OnDisplayCheckStateChanged

Source/Developer/MessageLog/Private/MessageFilter.h, строка 32 · prototype

```
void FMessageFilter::OnDisplayCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0959.md#sym-958426)

Комментарий исходника

```
Sets the display state from a display filter check box
```

<a id="sym-958432"></a>

## FMessageFilter::OnFilterChanged

Source/Developer/MessageLog/Private/MessageFilter.h, строка 39 · function

```
FSimpleMulticastDelegate & FMessageFilter::OnFilterChanged()
```

Границы Ctags · строки 39–42

```
41 Возвращает RefreshCallback
```

<a id="sym-958433"></a>

## FMessageFilter::GetName

Source/Developer/MessageLog/Private/MessageFilter.h, строка 45 · function

```
const FText & FMessageFilter::GetName() const
```

Границы Ctags · строки 45–45

```
45 Возвращает Name
```

<a id="sym-958434"></a>

## FMessageFilter::GetIcon

Source/Developer/MessageLog/Private/MessageFilter.h, строка 46 · function

```
const FSlateIcon & FMessageFilter::GetIcon() const
```

Границы Ctags · строки 46–46

```
46 Возвращает Icon
```

<a id="sym-958435"></a>

## FMessageFilter::GetDisplay

Source/Developer/MessageLog/Private/MessageFilter.h, строка 47 · function

```
const bool FMessageFilter::GetDisplay() const
```

AST · строки 47–47

```
47 Возвращает Display
```

<a id="sym-958436"></a>

## IMPLEMENT_MODULE

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FMessageLogModule,MessageLog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-958437"></a>

## SpawnMessageLog

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 36 · function

```
TSharedRef<SDockTab> SpawnMessageLog(const FSpawnTabArgs & Args,TSharedRef<FMessageLogViewModel> MessageLogViewModel)
```

AST · строки 36–44

```
38 Вызывает LLM_SCOPE(ELLMTag::UI)
39 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMessageLog, MessageLogViewModel) ]
```

<a id="sym-958438"></a>

## GetLog

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 46 · function

```
TSharedRef<IMessageLog> GetLog(const FName & LogName)
```

AST · строки 46–50

```
48 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
49 Возвращает MessageLogModule.GetLogListing(LogName)
```

<a id="sym-958439"></a>

## FMessageLogModule::FMessageLogModule

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 52 · function

```
FMessageLogModule::FMessageLogModule()
```

AST · строки 52–55

```
53 Инициализирует — : bCanDisplayMessageLog(false)
54 Пустое тело функции.
```

<a id="sym-958440"></a>

## FMessageLogModule::StartupModule

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 57 · function

```
void FMessageLogModule::StartupModule()
```

AST · строки 57–78

```
59 Записывает в MessageLogViewModel значение MakeShareable(new FMessageLogViewModel(MakeShareable(new FMessageLogModel())))
60 Вызывает MessageLogViewModel->Initialize()
62 Ветка препроцессора — #if WITH_EDITOR
63   Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddLambda( [this](FName InModuleName, EModuleChangeReason InReason) { if (InReason == EModuleChangeReason::ModuleLoaded && InModuleName == "LevelEditor") { this->RegisterMessageLogSpawner(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsLogCategory()); } })
73 Если (!IsRunningCommandlet())
76   Вызывает FMessageLog::OnGetLog().BindStatic(&GetLog)
```

<a id="sym-958441"></a>

## FMessageLogModule::StartupModule::__anone80416580102

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 65 · function

```
FMessageLogModule::StartupModule::__anone80416580102(FName InModuleName, EModuleChangeReason InReason)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [this]
66 Если (InReason == EModuleChangeReason::ModuleLoaded && InModuleName == "LevelEditor")
68   Вызывает this->RegisterMessageLogSpawner(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsLogCategory())
```

<a id="sym-958442"></a>

## FMessageLogModule::ShutdownModule

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 80 · function

```
void FMessageLogModule::ShutdownModule()
```

AST · строки 80–94

```
82 Ветка препроцессора — #if WITH_EDITOR
83   Если (FSlateApplication::IsInitialized())
85     Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("MessageLog")
87   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
90 Если (!IsRunningCommandlet())
92   Вызывает FMessageLog::OnGetLog().Unbind()
```

<a id="sym-958443"></a>

## FMessageLogModule::GetLogListing

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 96 · function

```
TSharedRef<IMessageLogListing> FMessageLogModule::GetLogListing(const FName & LogName)
```

AST · строки 96–100

```
98 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
99 Возвращает MessageLogViewModel->GetLogListingViewModel(LogName)
```

<a id="sym-958444"></a>

## FMessageLogModule::RegisterLogListing

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 102 · function

```
void FMessageLogModule::RegisterLogListing(const FName & LogName,const FText & LogLabel,const FMessageLogInitializationOptions & InitializationOptions)
```

AST · строки 102–106

```
104 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
105 Вызывает MessageLogViewModel->RegisterLogListingViewModel(LogName, LogLabel, InitializationOptions)
```

<a id="sym-958445"></a>

## FMessageLogModule::UnregisterLogListing

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 108 · function

```
bool FMessageLogModule::UnregisterLogListing(const FName & LogName)
```

AST · строки 108–112

```
110 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
111 Возвращает MessageLogViewModel->UnregisterLogListingViewModel(LogName)
```

<a id="sym-958446"></a>

## FMessageLogModule::IsRegisteredLogListing

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 114 · function

```
bool FMessageLogModule::IsRegisteredLogListing(const FName & LogName) const
```

Возвращает результат MessageLogViewModel->IsRegisteredLogListingViewModel с аргументами LogName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает MessageLogViewModel->IsRegisteredLogListingViewModel(LogName)
```

<a id="sym-958447"></a>

## FMessageLogModule::CreateLogListing

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 119 · function

```
TSharedRef<IMessageLogListing> FMessageLogModule::CreateLogListing(const FName & InLogName,const FMessageLogInitializationOptions & InitializationOptions)
```

AST · строки 119–124

```
121 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
122 Объявляет — TSharedRef<FMessageLogListingModel> MessageLogListingModel = FMessageLogListingModel::Create( InLogName );
123 Возвращает FMessageLogListingViewModel::Create( MessageLogListingModel, FText(), InitializationOptions )
```

<a id="sym-958448"></a>

## FMessageLogModule::CreateLogListingWidget

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 126 · function

```
TSharedRef<SWidget> FMessageLogModule::CreateLogListingWidget(const TSharedRef<IMessageLogListing> & InMessageLogListing)
```

AST · строки 126–130

```
128 Вызывает LLM_SCOPE(ELLMTag::UI)
129 Возвращает SNew(SMessageLogListing, InMessageLogListing)
```

<a id="sym-958449"></a>

## FMessageLogModule::OpenMessageLog

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 132 · function

```
void FMessageLogModule::OpenMessageLog(const FName & LogName)
```

AST с фрагментами · строки 132–148

```
134 Если (GDisableMessageLogPopup)
136   Завершает вызов без значения
139 Если (bCanDisplayMessageLog #if !PLATFORM_MAC && FGlobalTabmanager::Get()->GetRootWindow().IsValid() #endif )
145   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("MessageLog"))
146   Вызывает MessageLogViewModel->ChangeCurrentListingViewModel(LogName)
```

<a id="sym-958450"></a>

## FMessageLogModule::EnableMessageLogDisplay

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 150 · function

```
void FMessageLogModule::EnableMessageLogDisplay(bool bInCanDisplayMessageLog)
```

Выполняет присваивание bCanDisplayMessageLog из bInCanDisplayMessageLog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в bCanDisplayMessageLog значение bInCanDisplayMessageLog
```

<a id="sym-958451"></a>

## FMessageLogModule::RegisterMessageLogSpawner

Source/Developer/MessageLog/Private/MessageLogModule.cpp, строка 155 · function

```
void FMessageLogModule::RegisterMessageLogSpawner(const TSharedRef<FWorkspaceItem> & InGroup)
```

AST · строки 155–163

```
157 Вызывает LLM_SCOPE(ELLMTag::UI)
158 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("MessageLog", FOnSpawnTab::CreateStatic(&SpawnMessageLog, MessageLogViewModel.ToSharedRef())) .SetDisplayName(NSLOCTEXT("UnrealEditor", "MessageLogTab", "Message Log")) .SetTooltipText(NSLOCTEXT("UnrealEditor", "MessageLogTooltipText", "Open the Message Log tab.")) .SetGroup(InGroup) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MessageLog.TabIcon"))
```

<a id="sym-958452"></a>

## TestMessages

Source/Developer/MessageLog/Private/MessageTesting.cpp, строка 7 · function

```
void TestMessages()
```

AST · строки 7–13

```
9 Объявляет — FMessageLog PIELogger = FMessageLog(FName("SlateStyleLog"));
10 Вызывает PIELogger.Message(EMessageSeverity::Type::Warning, FText::FromString("This is a Warning Message"))
11 Вызывает PIELogger.Message(EMessageSeverity::Type::Error, FText::FromString("This is an Error Message"))
12 Вызывает PIELogger.Message(EMessageSeverity::Type::Info, FText::FromString("This is an Info Message"))
```

<a id="sym-958453"></a>

## FMessageLogListingModel::GetMessageIterator

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 9 · function

```
MessageContainer::TConstIterator FMessageLogListingModel::GetMessageIterator(const uint32 PageIndex) const
```

AST · строки 9–12

```
11 Возвращает PageAtIndex(PageIndex)->Messages.CreateConstIterator()
```

<a id="sym-958454"></a>

## FMessageLogListingModel::GetMessageAtIndex

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 14 · function

```
const TSharedPtr<FTokenizedMessage> FMessageLogListingModel::GetMessageAtIndex(const uint32 PageIndex,const int32 MessageIndex) const
```

AST · строки 14–23

```
16 Объявляет — TSharedPtr<FTokenizedMessage> FoundMessage = nullptr;
17 Объявляет — FPage* Page = PageAtIndex(PageIndex);
18 Если ( Page->Messages.IsValidIndex( MessageIndex ) )
20   Записывает в FoundMessage значение Page->Messages[MessageIndex]
22 Возвращает FoundMessage
```

<a id="sym-958455"></a>

## FMessageLogListingModel::GetAllMessagesAsString

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 25 · function

```
FString FMessageLogListingModel::GetAllMessagesAsString(const uint32 PageIndex) const
```

AST · строки 25–36

```
28 Объявляет — FPage* Page = PageAtIndex(PageIndex);
29 Объявляет — TArray<FString> AllLines;
30 Цикл — for( int32 MessageID = 0; MessageID < Page->Messages.Num(); MessageID++ )
32   Вызывает AllLines.Add(Page->Messages[ MessageID ]->ToText().ToString())
35 Возвращает FString::Join(AllLines, TEXT("\n"))
```

<a id="sym-958456"></a>

## FMessageLogListingModel::AddMessageInternal

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 38 · function

```
void FMessageLogListingModel::AddMessageInternal(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog,bool bDiscardDuplicates)
```

AST · строки 38–72

```
40 Если (bIsPrintingToOutputLog)
42   Завершает вызов без значения
45 Если (bDiscardDuplicates)
47   Объявляет — bool bIsAlreadyInSet;
48   Вызывает CurrentPage().MessagesHashes.Add(GetTypeHash(NewMessage->ToText().ToString()), &bIsAlreadyInSet)
49   Если (bIsAlreadyInSet)
51     Завершает вызов без значения
55 Вызывает CurrentPage().Messages.Add( NewMessage )
57 Если (bMirrorToOutputLog)
60   Объявляет — TGuardValue<bool> PrintToOutputLogBool(bIsPrintingToOutputLog, true);
62   Объявляет — const TCHAR* const LogColor = FMessageLog::GetLogColor(NewMessage->GetSeverity());
63   Если (LogColor)
65     Вызывает SET_WARN_COLOR(LogColor)
68   Вызывает FMsg::Logf(__FILE__, __LINE__, UE_FNAME_TO_LOG_CATEGORY_NAME(LogName), FMessageLog::GetLogVerbosity(NewMessage->GetSeverity()), TEXT("%s"), *NewMessage->ToText().ToString())
70   Вызывает CLEAR_WARN_COLOR()
```

<a id="sym-958457"></a>

## FMessageLogListingModel::AddMessage

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 74 · function

```
void FMessageLogListingModel::AddMessage(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog,bool bDiscardDuplicates)
```

AST · строки 74–81

```
76 Вызывает CreateNewPageIfRequired()
78 Вызывает AddMessageInternal( NewMessage, bMirrorToOutputLog, bDiscardDuplicates )
80 Вызывает Notify()
```

<a id="sym-958458"></a>

## FMessageLogListingModel::AddMessages

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 83 · function

```
void FMessageLogListingModel::AddMessages(const TArray<TSharedRef<class FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog,bool bDiscardDuplicates)
```

AST · строки 83–92

```
85 Вызывает CreateNewPageIfRequired()
87 Цикл — for( int32 MessageIdx = 0; MessageIdx < NewMessages.Num(); MessageIdx++ )
89   Вызывает AddMessageInternal( NewMessages[MessageIdx], bMirrorToOutputLog, bDiscardDuplicates )
91 Вызывает Notify()
```

<a id="sym-958459"></a>

## FMessageLogListingModel::ClearMessages

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 94 · function

```
void FMessageLogListingModel::ClearMessages()
```

AST · строки 94–99

```
96 Вызывает CurrentPage().Messages.Empty()
97 Вызывает CurrentPage().MessagesHashes.Empty()
98 Вызывает Notify()
```

<a id="sym-958460"></a>

## FMessageLogListingModel::NewPage

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 101 · function

```
void FMessageLogListingModel::NewPage(const FText & InTitle,uint32 InMaxPages)
```

AST · строки 101–112

```
104 Записывает в PendingPageName значение InTitle
105 Записывает в MaxPages значение InMaxPages
108 Если ( CurrentPage().Messages.Num() > 0 )
110   Вызывает CreateNewPageIfRequired()
```

<a id="sym-958461"></a>

## FMessageLogListingModel::SetCurrentPage

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 114 · function

```
bool FMessageLogListingModel::SetCurrentPage(const FText & InTitle,uint32 InMaxPages)
```

AST · строки 114–139

```
116 Если (CurrentPage().Title.CompareTo(InTitle) == 0)
118   Возвращает false
121 Цикл — for (TDoubleLinkedList<FPage>::TIterator it = begin(Pages); it != end(Pages); ++it)
123   Если (it.GetNode()->GetValue().Title.CompareTo(InTitle) == 0)
125     Объявляет — TDoubleLinkedList<FPage>::TDoubleLinkedListNode* SelectedNode = it.GetNode();
126     Вызывает Pages.RemoveNode(SelectedNode, false)
127     Вызывает Pages.AddHead(SelectedNode)
130     Записывает в CachedPage значение nullptr
131     Возвращает true
136 Вызывает NewPage(InTitle, InMaxPages)
138 Возвращает true
```

<a id="sym-958462"></a>

## FMessageLogListingModel::SetCurrentPage

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 141 · function

```
bool FMessageLogListingModel::SetCurrentPage(const uint32 InOldPageIndex)
```

AST · строки 141–155

```
143 Если (InOldPageIndex == 0)
145   Возвращает false
148 Если (InOldPageIndex >= NumPages())
150   Возвращает false
153 Объявляет — FPage* PageToSwitch = PageAtIndex(InOldPageIndex);
154 Возвращает SetCurrentPage(PageToSwitch->Title, MaxPages)
```

<a id="sym-958463"></a>

## FMessageLogListingModel::NumPages

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 157 · function

```
uint32 FMessageLogListingModel::NumPages() const
```

Возвращает результат Pages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Pages.Num()
```

<a id="sym-958464"></a>

## FMessageLogListingModel::NumMessages

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 162 · function

```
uint32 FMessageLogListingModel::NumMessages(uint32 PageIndex) const
```

AST · строки 162–165

```
164 Возвращает PageAtIndex(PageIndex)->Messages.Num()
```

<a id="sym-958465"></a>

## FMessageLogListingModel::CurrentPage

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 167 · function

```
FMessageLogListingModel::FPage & FMessageLogListingModel::CurrentPage() const
```

Границы Ctags · строки 167–171

```
169 Вызывает check(Pages.Num() > 0)
170 Возвращает Pages.GetHead()->GetValue()
```

<a id="sym-958466"></a>

## FMessageLogListingModel::PageAtIndex

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 173 · function

```
FMessageLogListingModel::FPage * FMessageLogListingModel::PageAtIndex(const uint32 PageIndex) const
```

AST · строки 173–197

```
175 Вызывает check(PageIndex < (uint32)Pages.Num())
176 Если (CachedPage != nullptr && CachedPageIndex == PageIndex)
178   Возвращает CachedPage
180 Иначе
182   Объявляет — uint32 CurrentIndex = 0;
183   Цикл — for(auto Node = Pages.GetHead(); Node; Node = Node->GetNextNode())
185     Если (CurrentIndex == PageIndex)
187       Записывает в CachedPage значение &Node->GetValue()
188       Записывает в CachedPageIndex значение CurrentIndex
189       Возвращает CachedPage
191     Операция — CurrentIndex++
195 Вызывает check(false)
196 Возвращает nullptr
```

<a id="sym-958467"></a>

## FMessageLogListingModel::GetPageTitle

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 199 · function

```
const FText & FMessageLogListingModel::GetPageTitle(const uint32 PageIndex) const
```

Границы Ctags · строки 199–202

```
201 Возвращает PageAtIndex(PageIndex)->Title
```

<a id="sym-958468"></a>

## FMessageLogListingModel::CreateNewPageIfRequired

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 204 · function

```
void FMessageLogListingModel::CreateNewPageIfRequired()
```

AST · строки 204–228

```
206 Если (!PendingPageName.IsEmpty())
209   Если (CurrentPage().Messages.Num() != 0)
212     Цикл с условием — while(Pages.Num() >= (int32)MaxPages)
214       Вызывает Pages.RemoveNode(Pages.GetTail())
216     Вызывает Pages.AddHead(FPage(PendingPageName))
219     Записывает в CachedPage значение nullptr
221   Иначе
223     Записывает в CurrentPage().Title значение PendingPageName
226   Записывает в PendingPageName значение FText::GetEmpty()
```

<a id="sym-958469"></a>

## FMessageLogListingModel::AreMessagesEqual

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 230 · function

```
bool FMessageLogListingModel::AreMessagesEqual(const TSharedRef<FTokenizedMessage> & MessageA,const TSharedRef<FTokenizedMessage> & MessageB)
```

AST · строки 230–250

```
232 Если (MessageA->GetMessageTokens().Num() == MessageB->GetMessageTokens().Num())
234   Объявляет — auto TokenItA(MessageA->GetMessageTokens().CreateConstIterator());
235   Объявляет — auto TokenItB(MessageB->GetMessageTokens().CreateConstIterator());
236   Цикл — for( ; TokenItA && TokenItB; ++TokenItA, ++TokenItB)
238     Объявляет — TSharedRef<IMessageToken> TokenA = *TokenItA;
239     Объявляет — TSharedRef<IMessageToken> TokenB = *TokenItB;
240     Если ( TokenA->GetType() != TokenB->GetType() || !TokenA->ToText().EqualTo( TokenB->ToText() ) )
242       Возвращает false
246   Возвращает true
249 Возвращает false
```

<a id="sym-958470"></a>

## FTokenizedMessageKeyFunc::GetSetKey

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 260 · function

```
KeyInitType FTokenizedMessageKeyFunc::GetSetKey(ElementInitType Element)
```

AST · строки 260–263

```
262 Возвращает Element
```

<a id="sym-958471"></a>

## FTokenizedMessageKeyFunc::Matches

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 265 · function

```
bool FTokenizedMessageKeyFunc::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат FMessageLogListingModel::AreMessagesEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает FMessageLogListingModel::AreMessagesEqual(A, B)
```

<a id="sym-958472"></a>

## FTokenizedMessageKeyFunc::GetKeyHash

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 270 · function

```
uint32 FTokenizedMessageKeyFunc::GetKeyHash(KeyInitType Key)
```

AST · строки 270–273

```
272 Возвращает GetTypeHash(Key->ToText().ToString())
```

<a id="sym-958473"></a>

## FMessageLogListingModel::RemoveDuplicates

Source/Developer/MessageLog/Private/Model/MessageLogListingModel.cpp, строка 276 · function

```
void FMessageLogListingModel::RemoveDuplicates(uint32 PageIndex)
```

AST · строки 276–293

```
278 Объявляет — FPage* Page = PageAtIndex(PageIndex);
280 Если (Page != nullptr && Page->Messages.Num() > 0)
282   Объявляет — TSet<TSharedRef<FTokenizedMessage>, FTokenizedMessageKeyFunc> MessageSet(Page->Messages);
283   Записывает в Page->Messages значение MessageSet.Array()
286   Вызывает Page->MessagesHashes.Empty(Page->Messages.Num())
287   Цикл — for(int32 MessageID = 0; MessageID < Page->Messages.Num(); MessageID++)
289     Объявляет — const TSharedPtr< FTokenizedMessage > Message = Page->Messages[MessageID];
290     Вызывает Page->MessagesHashes.Add(GetTypeHash(Message->ToText().ToString()))
```

<a id="sym-958474"></a>

## FMessageLogModel::~FMessageLogModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 5 · function

```
FMessageLogModel::~FMessageLogModel()
```

AST · строки 5–12

```
7 Если (!NameToModelMap.IsEmpty())
9   Вызывает NameToModelMap.Empty()
10   Вызывает Notify()
```

<a id="sym-958475"></a>

## FMessageLogModel::RegisterOrGetLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 14 · function

```
TSharedRef<FMessageLogListingModel> FMessageLogModel::RegisterOrGetLogListingModel(const FName & LogName)
```

AST · строки 14–26

```
16 Вызывает check( LogName != NAME_None )
18 Объявляет — TSharedPtr< FMessageLogListingModel > LogListingModel = FindLogListingModel( LogName );
19 Если ( !LogListingModel.IsValid() )
21   Записывает в LogListingModel значение FMessageLogListingModel::Create( LogName )
22   Вызывает NameToModelMap.Add( LogName, LogListingModel )
25 Возвращает LogListingModel.ToSharedRef()
```

<a id="sym-958476"></a>

## FMessageLogModel::UnregisterLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 28 · function

```
bool FMessageLogModel::UnregisterLogListingModel(const FName & LogName)
```

AST · строки 28–40

```
30 Вызывает check( LogName != NAME_None )
32 Объявляет — int32 RemovedModel = NameToModelMap.Remove( LogName );
33 Если (RemovedModel > 0)
35   Вызывает Notify()
36   Возвращает true
39 Возвращает false
```

<a id="sym-958477"></a>

## FMessageLogModel::IsRegisteredLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 42 · function

```
bool FMessageLogModel::IsRegisteredLogListingModel(const FName & LogName) const
```

AST · строки 42–46

```
44 Вызывает check( LogName != NAME_None )
45 Возвращает NameToModelMap.Find(LogName) != NULL
```

<a id="sym-958478"></a>

## FMessageLogModel::FindLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 48 · function

```
TSharedPtr<FMessageLogListingModel> FMessageLogModel::FindLogListingModel(const FName & LogName) const
```

AST · строки 48–58

```
50 Вызывает check( LogName != NAME_None )
52 Объявляет — const TSharedPtr<FMessageLogListingModel>* Model = NameToModelMap.Find(LogName);
53 Если (Model != NULL)
55   Возвращает *Model
57 Возвращает NULL
```

<a id="sym-958479"></a>

## FMessageLogModel::GetLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.cpp, строка 60 · function

```
TSharedRef<FMessageLogListingModel> FMessageLogModel::GetLogListingModel(const FName & LogName)
```

AST · строки 60–64

```
62 Вызывает check( LogName != NAME_None )
63 Возвращает RegisterOrGetLogListingModel( LogName )
```

<a id="sym-958480"></a>

## FMessageLogModel::~FMessageLogModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 16 · prototype

```
FMessageLogModel::~FMessageLogModel()
```

[Разбор связанной реализации](symbols-0959.md#sym-958474)

Комментарий исходника

```
Destructor
```

<a id="sym-958481"></a>

## FMessageLogModel::UnregisterLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 19 · prototype

```
bool FMessageLogModel::UnregisterLogListingModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958476)

Комментарий исходника

```
Unregisters a log listing with the message log system, true if successful
```

<a id="sym-958482"></a>

## FMessageLogModel::IsRegisteredLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 22 · prototype

```
bool FMessageLogModel::IsRegisteredLogListingModel(const FName & LogName) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958477)

Комментарий исходника

```
Checks to see if a log listing is already registered with the system
```

<a id="sym-958483"></a>

## FMessageLogModel::GetLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 25 · prototype

```
TSharedRef<class FMessageLogListingModel> FMessageLogModel::GetLogListingModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958479)

Комментарий исходника

```
Gets a log listing, if it does not exist it is created.
```

<a id="sym-958484"></a>

## FMessageLogModel::DECLARE_EVENT

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 28 · function

```
FMessageLogModel::DECLARE_EVENT(FMessageLogModel,FChangedEvent)
```

Границы Ctags · строки 28–29

```
29 Возвращает ChangedEvent
```

<a id="sym-958485"></a>

## FMessageLogModel::Notify

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 33 · function

```
void FMessageLogModel::Notify()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-958486"></a>

## FMessageLogModel::RegisterOrGetLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 38 · prototype

```
TSharedRef<class FMessageLogListingModel> FMessageLogModel::RegisterOrGetLogListingModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958475)

Комментарий исходника

```
Registers a log listing with the message log system, true if successful
```

<a id="sym-958487"></a>

## FMessageLogModel::FindLogListingModel

Source/Developer/MessageLog/Private/Model/MessageLogModel.h, строка 41 · prototype

```
TSharedPtr<class FMessageLogListingModel> FMessageLogModel::FindLogListingModel(const FName & LogName) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958478)

Комментарий исходника

```
Finds the LogListing Model, given its name.  Returns null if not found.
```

<a id="sym-958488"></a>

## FMessageLogListingViewModel::FMessageLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 14 · prototype

```
FMessageLogListingViewModel::FMessageLogListingViewModel()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958489"></a>

## FMessageLogListingViewModel::~FMessageLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 16 · function

```
FMessageLogListingViewModel::~FMessageLogListingViewModel()
```

AST · строки 16–29

```
18 Вызывает check(MessageLogListingModel.IsValid())
19 Вызывает MessageLogListingModel->OnChanged().RemoveAll(this)
21 Цикл — for( auto It = MessageFilters.CreateConstIterator(); It; ++It)
23   Объявляет — const TSharedPtr<FMessageFilter> Filter = *It;
24   Если (Filter.IsValid())
26     Вызывает Filter->OnFilterChanged().RemoveAll(this)
```

<a id="sym-958490"></a>

## FMessageLogListingViewModel::Initialize

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 31 · function

```
void FMessageLogListingViewModel::Initialize()
```

AST · строки 31–53

```
33 Вызывает check(MessageLogListingModel.IsValid())
36 Вызывает MessageLogListingModel->OnChanged().AddSP(this, &FMessageLogListingViewModel::OnChanged)
39 Вызывает MessageFilters.Add(MakeShareable(new FMessageFilter(LOCTEXT("CriticalErrors", "Critical Errors"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ErrorWithColor"))))
40 Вызывает MessageFilters.Add(MakeShareable(new FMessageFilter(LOCTEXT("Errors", "Errors"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ErrorWithColor"))))
41 Вызывает MessageFilters.Add(MakeShareable(new FMessageFilter(LOCTEXT("PerformanceWarnings", "Performance Warnings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.WarningWithColor"))))
42 Вызывает MessageFilters.Add(MakeShareable(new FMessageFilter(LOCTEXT("Warnings", "Warnings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.WarningWithColor"))))
43 Вызывает MessageFilters.Add(MakeShareable(new FMessageFilter(LOCTEXT("Info", "Info"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BulletPoint"))))
45 Цикл — for( auto It = MessageFilters.CreateConstIterator(); It; ++It)
47   Объявляет — const TSharedPtr<FMessageFilter> Filter = *It;
48   Если (Filter.IsValid())
50     Вызывает Filter->OnFilterChanged().AddRaw(this, &FMessageLogListingViewModel::OnFilterChanged)
```

<a id="sym-958491"></a>

## FMessageLogListingViewModel::OnFilterChanged

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 55 · function

```
void FMessageLogListingViewModel::OnFilterChanged()
```

Передаёт управление RefreshFilteredMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает RefreshFilteredMessages()
```

<a id="sym-958492"></a>

## FMessageLogListingViewModel::OnChanged

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 60 · function

```
void FMessageLogListingViewModel::OnChanged()
```

AST · строки 60–68

```
62 Вызывает check( !bIsRefreshing )
63 Записывает в bIsRefreshing значение true
65 Вызывает RefreshFilteredMessages()
67 Записывает в bIsRefreshing значение false
```

<a id="sym-958493"></a>

## FMessageLogListingViewModel::GetFilteredMessageIterator

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 70 · function

```
MessageContainer::TConstIterator FMessageLogListingViewModel::GetFilteredMessageIterator() const
```

Возвращает результат FilteredMessages.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FilteredMessages.CreateConstIterator()
```

<a id="sym-958494"></a>

## FMessageLogListingViewModel::GetSelectedMessageIterator

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 75 · function

```
MessageContainer::TConstIterator FMessageLogListingViewModel::GetSelectedMessageIterator() const
```

Возвращает результат SelectedFilteredMessages.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает SelectedFilteredMessages.CreateConstIterator()
```

<a id="sym-958495"></a>

## FMessageLogListingViewModel::GetMessageAtIndex

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 80 · function

```
const TSharedPtr<FTokenizedMessage> FMessageLogListingViewModel::GetMessageAtIndex(const int32 MessageIndex) const
```

AST · строки 80–88

```
82 Объявляет — TSharedPtr<FTokenizedMessage> FoundMessage = NULL;
83 Если (FilteredMessages.IsValidIndex(MessageIndex))
85   Записывает в FoundMessage значение FilteredMessages[MessageIndex]
87 Возвращает FoundMessage
```

<a id="sym-958496"></a>

## FMessageLogListingViewModel::GetMessageFilters

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 90 · function

```
const TArray<TSharedRef<FMessageFilter>> & FMessageLogListingViewModel::GetMessageFilters() const
```

Границы Ctags · строки 90–93

```
92 Возвращает MessageFilters
```

<a id="sym-958497"></a>

## FMessageLogListingViewModel::DismissNotification

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 95 · function

```
void FMessageLogListingViewModel::DismissNotification(int32 NotificationId)
```

AST · строки 95–109

```
97 Объявляет — int32 NotificationIndex = OpenNotifications.IndexOfByPredicate([NotificationId](const FOpenNotification& N) { return N.NotificationId == NotificationId; });
98 Если (NotificationIndex != INDEX_NONE)
100   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = OpenNotifications[NotificationIndex].NotificationItem.Pin();
101   Если (NotificationItem.IsValid())
103     Вызывает NotificationItem->SetExpireDuration(0.0f)
104     Вызывает NotificationItem->ExpireAndFadeout()
107   Вызывает OpenNotifications.RemoveAtSwap(NotificationIndex)
```

<a id="sym-958498"></a>

## FMessageLogListingViewModel::DismissNotification::__anon10bfab230102

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 97 · function

```
FMessageLogListingViewModel::DismissNotification::__anon10bfab230102(const FOpenNotification& N)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [NotificationId]
97 Возвращает N.NotificationId == NotificationId
```

<a id="sym-958499"></a>

## FMessageLogListingViewModel::OpenMessageLogFromNotification

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 111 · function

```
void FMessageLogListingViewModel::OpenMessageLogFromNotification(int32 NotificationId)
```

AST · строки 111–115

```
113 Вызывает DismissNotification(NotificationId)
114 Вызывает OpenMessageLog()
```

<a id="sym-958500"></a>

## FMessageLogListingViewModel::OpenMessageLog

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 117 · function

```
void FMessageLogListingViewModel::OpenMessageLog()
```

AST · строки 117–121

```
119 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
120 Вызывает MessageLogModule.OpenMessageLog(GetName())
```

<a id="sym-958501"></a>

## FMessageLogListingViewModel::NumMessagesPresent

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 123 · function

```
int32 FMessageLogListingViewModel::NumMessagesPresent(uint32 PageIndex,EMessageSeverity::Type InSeverity) const
```

AST · строки 123–136

```
125 Объявляет — int32 Count = 0;
126 Цикл — for(MessageContainer::TConstIterator It(MessageLogListingModel->GetMessageIterator(PageIndex)); It; ++It)
128   Объявляет — const TSharedRef<FTokenizedMessage> Message = *It;
129   Если (Message->GetSeverity() <= InSeverity)
131     Операция — Count++
135 Возвращает Count
```

<a id="sym-958502"></a>

## FMessageLogListingViewModel::HighestSeverityPresent

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 138 · function

```
EMessageSeverity::Type FMessageLogListingViewModel::HighestSeverityPresent(uint32 PageIndex) const
```

AST · строки 138–151

```
140 Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
141 Цикл — for(MessageContainer::TConstIterator It(MessageLogListingModel->GetMessageIterator(PageIndex)); It; ++It)
143   Объявляет — const TSharedRef<FTokenizedMessage> Message = *It;
144   Если (Message->GetSeverity() < Severity)
146     Записывает в Severity значение Message->GetSeverity()
150 Возвращает Severity
```

<a id="sym-958503"></a>

## FMessageLogListingViewModel::AddMessage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 153 · function

```
void FMessageLogListingViewModel::AddMessage(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog)
```

Передаёт управление MessageLogListingModel->AddMessage с аргументами NewMessage, bMirrorToOutputLog, bDiscardDuplicates. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает MessageLogListingModel->AddMessage(NewMessage, bMirrorToOutputLog, bDiscardDuplicates)
```

<a id="sym-958504"></a>

## FMessageLogListingViewModel::AddMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 158 · function

```
void FMessageLogListingViewModel::AddMessages(const TArray<TSharedRef<FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog)
```

Передаёт управление MessageLogListingModel->AddMessages с аргументами NewMessages, bMirrorToOutputLog, bDiscardDuplicates. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает MessageLogListingModel->AddMessages(NewMessages, bMirrorToOutputLog, bDiscardDuplicates)
```

<a id="sym-958505"></a>

## FMessageLogListingViewModel::ClearMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 163 · function

```
void FMessageLogListingViewModel::ClearMessages()
```

AST · строки 163–171

```
165 Если (CurrentPageIndex != 0)
167   Вызывает SetCurrentPage(CurrentPageIndex)
170 Вызывает MessageLogListingModel->ClearMessages()
```

<a id="sym-958506"></a>

## FMessageLogListingViewModel::SelectMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 173 · function

```
void FMessageLogListingViewModel::SelectMessages(const TArray<TSharedRef<FTokenizedMessage>> & InSelectedMessages)
```

AST · строки 173–178

```
175 Вызывает SelectedFilteredMessages.Empty()
176 Вызывает SelectedFilteredMessages.Append(InSelectedMessages)
177 Вызывает SelectionChangedEvent.Broadcast()
```

<a id="sym-958507"></a>

## FMessageLogListingViewModel::GetSelectedMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 180 · function

```
const TArray<TSharedRef<FTokenizedMessage>> & FMessageLogListingViewModel::GetSelectedMessages() const
```

Границы Ctags · строки 180–183

```
182 Возвращает SelectedFilteredMessages
```

<a id="sym-958508"></a>

## FMessageLogListingViewModel::GetFilteredMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 185 · function

```
const TArray<TSharedRef<FTokenizedMessage>> & FMessageLogListingViewModel::GetFilteredMessages() const
```

Границы Ctags · строки 185–188

```
187 Возвращает FilteredMessages
```

<a id="sym-958509"></a>

## FMessageLogListingViewModel::SelectMessage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 190 · function

```
void FMessageLogListingViewModel::SelectMessage(const TSharedRef<FTokenizedMessage> & Message,bool bSelected)
```

AST · строки 190–208

```
192 Объявляет — bool bIsAlreadySelected = INDEX_NONE != SelectedFilteredMessages.Find( Message );
194 Если (bSelected && !bIsAlreadySelected)
196   Объявляет — bool bIsInFilteredList = INDEX_NONE != FilteredMessages.Find(Message);
197   Если (bIsInFilteredList)
199     Вызывает SelectedFilteredMessages.Add( Message )
200     Вызывает SelectionChangedEvent.Broadcast()
203 Иначе
203   Если (!bSelected && bIsAlreadySelected)
205     Вызывает SelectedFilteredMessages.Remove( Message )
206     Вызывает SelectionChangedEvent.Broadcast()
```

<a id="sym-958510"></a>

## FMessageLogListingViewModel::IsMessageSelected

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 210 · function

```
bool FMessageLogListingViewModel::IsMessageSelected(const TSharedRef<FTokenizedMessage> & Message) const
```

AST · строки 210–213

```
212 Возвращает INDEX_NONE != SelectedFilteredMessages.Find(Message)
```

<a id="sym-958511"></a>

## FMessageLogListingViewModel::ClearSelectedMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 215 · function

```
void FMessageLogListingViewModel::ClearSelectedMessages()
```

AST · строки 215–219

```
217 Вызывает SelectedFilteredMessages.Empty()
218 Вызывает SelectionChangedEvent.Broadcast()
```

<a id="sym-958512"></a>

## FMessageLogListingViewModel::InvertSelectedMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 221 · function

```
void FMessageLogListingViewModel::InvertSelectedMessages()
```

AST · строки 221–230

```
223 Цикл — for(MessageContainer::TConstIterator It(GetFilteredMessageIterator()); It; ++It)
225   Объявляет — const TSharedRef<FTokenizedMessage> Message = *It;
226   Объявляет — const bool bSelected = IsMessageSelected(Message);
227   Вызывает SelectMessage(Message, !bSelected)
229 Вызывает SelectionChangedEvent.Broadcast()
```

<a id="sym-958513"></a>

## FMessageLogListingViewModel::GetSelectedMessagesAsString

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 232 · function

```
FString FMessageLogListingViewModel::GetSelectedMessagesAsString() const
```

AST · строки 232–243

```
235 Объявляет — TArray< TSharedRef< FTokenizedMessage > > Selection = GetSelectedMessages();
236 Объявляет — TArray<FString> SelectedLines;
237 Цикл — for( int32 MessageID = 0; MessageID < Selection.Num(); MessageID++ )
239   Вызывает SelectedLines.Add(Selection[MessageID]->ToText().ToString())
242 Возвращает FString::Join(SelectedLines, TEXT("\n"))
```

<a id="sym-958514"></a>

## FMessageLogListingViewModel::GetAllMessagesAsString

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 245 · function

```
FString FMessageLogListingViewModel::GetAllMessagesAsString() const
```

Возвращает результат MessageLogListingModel->GetAllMessagesAsString с аргументами CurrentPageIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает MessageLogListingModel->GetAllMessagesAsString(CurrentPageIndex)
```

<a id="sym-958515"></a>

## FMessageLogListingViewModel::GetName

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 250 · function

```
const FName & FMessageLogListingViewModel::GetName() const
```

Возвращает результат MessageLogListingModel->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает MessageLogListingModel->GetName()
```

<a id="sym-958516"></a>

## FMessageLogListingViewModel::SetLabel

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 255 · function

```
void FMessageLogListingViewModel::SetLabel(const FText & InLogLabel)
```

Выполняет присваивание LogLabel из InLogLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в LogLabel значение InLogLabel
```

<a id="sym-958517"></a>

## FMessageLogListingViewModel::GetLabel

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 260 · function

```
const FText & FMessageLogListingViewModel::GetLabel() const
```

Границы Ctags · строки 260–263

```
262 Возвращает LogLabel
```

<a id="sym-958518"></a>

## FMessageLogListingViewModel::ExecuteToken

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 265 · function

```
void FMessageLogListingViewModel::ExecuteToken(const TSharedRef<IMessageToken> & Token) const
```

Передаёт управление TokenClickedEvent.Broadcast с аргументами  Token . Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает TokenClickedEvent.Broadcast( Token )
```

<a id="sym-958519"></a>

## FMessageLogListingViewModel::NewPage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 270 · function

```
void FMessageLogListingViewModel::NewPage(const FText & Title)
```

AST · строки 270–281

```
273 Записывает в bShowPages значение true
276 Записывает в CurrentPageIndex значение 0
279 Вызывает MessageLogListingModel->NewPage( Title, MaxPageCount )
280 Вызывает RefreshFilteredMessages()
```

<a id="sym-958520"></a>

## FMessageLogListingViewModel::SetCurrentPage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 283 · function

```
void FMessageLogListingViewModel::SetCurrentPage(const FText & Title)
```

AST · строки 283–293

```
286 Записывает в bShowPages значение true
289 Вызывает MessageLogListingModel->SetCurrentPage( Title, MaxPageCount )
292 Вызывает SetCurrentPageIndex(0)
```

<a id="sym-958521"></a>

## FMessageLogListingViewModel::SetCurrentPage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 295 · function

```
void FMessageLogListingViewModel::SetCurrentPage(const uint32 InOldPageIndex)
```

AST · строки 295–305

```
298 Записывает в bShowPages значение true
301 Вызывает MessageLogListingModel->SetCurrentPage( InOldPageIndex )
304 Вызывает SetCurrentPageIndex(0)
```

<a id="sym-958522"></a>

## FMessageLogListingViewModel::NotifyIfAnyMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 307 · function

```
void FMessageLogListingViewModel::NotifyIfAnyMessages(const FText & Message,EMessageSeverity::Type SeverityFilter,bool bForce)
```

AST · строки 307–380

```
313 Объявляет — EMessageSeverity::Type HigherSeverity = ( EMessageSeverity::Type )( FMath::Max(SeverityFilter - 1, 0) );
315 Если ( bForce || NumMessagesPresent(0, HigherSeverity) > 0 )
317   Объявляет — FText NotificationMessage;
318   Если (Message.IsEmpty())
320     Если (MessageLogListingModel->NumMessages(0) > 0)
323       Объявляет — FFormatNamedArguments Args;
324       Вызывает Args.Add( TEXT("LogLabel"), LogLabel )
325       Вызывает Args.Add( TEXT("LastMessage"), MessageLogListingModel->GetMessageAtIndex(0, MessageLogListingModel->NumMessages(0) - 1)->ToText() )
326       Записывает в NotificationMessage значение FText::Format( LOCTEXT("DefaultNoMessageToLastMessage", "{LogLabel}: {LastMessage}"), Args )
328     Иначе
331       Записывает в NotificationMessage значение LogLabel
334   Иначе
336     Записывает в NotificationMessage значение Message
339   Объявляет — FNotificationInfo ErrorNotification(NotificationMessage);
341   Если (NumMessagesPresent(0, EMessageSeverity::Error) > 0)
344     Объявляет — const FOpenNotification* ExistingNotification = OpenNotifications.FindByPredicate([NotificationMessage](const FOpenNotification& Notification) { return Notification.NotificationMessage.CompareTo(NotificationMessage) == 0; });
348     Если (ExistingNotification != nullptr)
350       Вызывает DismissNotification(ExistingNotification->NotificationId)
353     Объявляет — int32 NotificationId = NextNotificationId++;
355     Записывает в ErrorNotification.bFireAndForget значение true
356     Записывает в ErrorNotification.bUseThrobber значение false
357     Записывает в ErrorNotification.FadeOutDuration значение 0.f
358     Записывает в ErrorNotification.ExpireDuration значение 15.f
359     Вызывает ErrorNotification.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("DismissMessageButton", "Dismiss"), FText(), FSimpleDelegate::CreateSP(this, &FMessageLogListingViewModel::DismissNotification, NotificationId), SNotificationItem::CS_Fail))
360     Вызывает ErrorNotification.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("ShowMessageLogButton", "Show Message Log"), FText(), FSimpleDelegate::CreateSP(this, &FMessageLogListingViewModel::OpenMessageLogFromNotification, NotificationId), SNotificationItem::CS_Fail))
362     Объявляет — TSharedPtr<SNotificationItem> NewNotificationItem = FSlateNotificationManager::Get().AddNotification(ErrorNotification);
363     Если (NewNotificationItem.IsValid())
365       Вызывает NewNotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
366       Вызывает OpenNotifications.Emplace(NotificationId, NewNotificationItem, NotificationMessage)
369   Иначе
371     Записывает в ErrorNotification.bFireAndForget значение true
372     Записывает в ErrorNotification.Hyperlink значение FSimpleDelegate::CreateSP(this, &FMessageLogListingViewModel::OpenMessageLog)
373     Записывает в ErrorNotification.HyperlinkText значение LOCTEXT("ShowMessageLogHyperlink", "Show Message Log")
374     Записывает в ErrorNotification.ExpireDuration значение 14.0f
375     Записывает в ErrorNotification.bUseThrobber значение true
377     Вызывает FSlateNotificationManager::Get().AddNotification(ErrorNotification)
```

<a id="sym-958523"></a>

## FMessageLogListingViewModel::NotifyIfAnyMessages::__anon10bfab230202

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 345 · function

```
FMessageLogListingViewModel::NotifyIfAnyMessages::__anon10bfab230202(const FOpenNotification& Notification)
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [NotificationMessage]
346 Возвращает Notification.NotificationMessage.CompareTo(NotificationMessage) == 0
```

<a id="sym-958524"></a>

## FMessageLogListingViewModel::NumMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 382 · function

```
int32 FMessageLogListingViewModel::NumMessages(EMessageSeverity::Type SeverityFilter)
```

Возвращает результат NumMessagesPresent с аргументами 0, SeverityFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает NumMessagesPresent(0, SeverityFilter)
```

<a id="sym-958525"></a>

## FMessageLogListingViewModel::Open

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 387 · function

```
void FMessageLogListingViewModel::Open()
```

Передаёт управление OpenMessageLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает OpenMessageLog()
```

<a id="sym-958526"></a>

## FMessageLogListingViewModel::RefreshFilteredMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 392 · function

```
void FMessageLogListingViewModel::RefreshFilteredMessages()
```

AST · строки 392–414

```
394 Вызывает FilteredMessages.Empty()
395 Цикл — for(MessageContainer::TConstIterator It(MessageLogListingModel->GetMessageIterator(CurrentPageIndex)); It; ++It)
397   Объявляет — const TSharedRef<FTokenizedMessage> Message = *It;
399   Если (MessageFilters.Num() > 0)
401     Если ( !MessageFilters.IsValidIndex(Message->GetSeverity()) || MessageFilters[Message->GetSeverity()]->GetDisplay() )
403       Вызывает FilteredMessages.Add(Message)
406   Иначе
408     Вызывает FilteredMessages.Add(Message)
413 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-958527"></a>

## FMessageLogListingViewModel::SetShowFilters

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 416 · function

```
void FMessageLogListingViewModel::SetShowFilters(bool bInShowFilters)
```

Выполняет присваивание bShowFilters из bInShowFilters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в bShowFilters значение bInShowFilters
```

<a id="sym-958528"></a>

## FMessageLogListingViewModel::GetShowFilters

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 421 · function

```
bool FMessageLogListingViewModel::GetShowFilters() const
```

AST · строки 421–424

```
423 Возвращает bShowFilters
```

<a id="sym-958529"></a>

## FMessageLogListingViewModel::SetShowPages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 426 · function

```
void FMessageLogListingViewModel::SetShowPages(bool bInShowPages)
```

Выполняет присваивание bShowPages из bInShowPages. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 426–429

```
428 Записывает в bShowPages значение bInShowPages
```

<a id="sym-958530"></a>

## FMessageLogListingViewModel::GetShowPages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 431 · function

```
bool FMessageLogListingViewModel::GetShowPages() const
```

AST · строки 431–434

```
433 Возвращает bShowPages
```

<a id="sym-958531"></a>

## FMessageLogListingViewModel::SetScrollToBottom

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 436 · function

```
void FMessageLogListingViewModel::SetScrollToBottom(bool bInScrollToBottom)
```

Выполняет присваивание bScrollToBottom из bInScrollToBottom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–439

```
438 Записывает в bScrollToBottom значение bInScrollToBottom
```

<a id="sym-958532"></a>

## FMessageLogListingViewModel::GetScrollToBottom

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 441 · function

```
bool FMessageLogListingViewModel::GetScrollToBottom() const
```

AST · строки 441–444

```
443 Возвращает bScrollToBottom
```

<a id="sym-958533"></a>

## FMessageLogListingViewModel::SetAllowClear

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 446 · function

```
void FMessageLogListingViewModel::SetAllowClear(bool bInAllowClear)
```

Выполняет присваивание bAllowClear из bInAllowClear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–449

```
448 Записывает в bAllowClear значение bInAllowClear
```

<a id="sym-958534"></a>

## FMessageLogListingViewModel::GetAllowClear

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 451 · function

```
bool FMessageLogListingViewModel::GetAllowClear() const
```

AST · строки 451–454

```
453 Возвращает bAllowClear
```

<a id="sym-958535"></a>

## FMessageLogListingViewModel::SetDiscardDuplicates

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 456 · function

```
void FMessageLogListingViewModel::SetDiscardDuplicates(bool bInDiscardDuplicates)
```

AST · строки 456–467

```
458 Объявляет — bool bOldDiscardDuplicates = bDiscardDuplicates;
459 Записывает в bDiscardDuplicates значение bInDiscardDuplicates
460 Если (bDiscardDuplicates && bOldDiscardDuplicates != bDiscardDuplicates)
464   Вызывает MessageLogListingModel->RemoveDuplicates(0)
465   Вызывает RefreshFilteredMessages()
```

<a id="sym-958536"></a>

## FMessageLogListingViewModel::GetDiscardDuplicates

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 469 · function

```
bool FMessageLogListingViewModel::GetDiscardDuplicates() const
```

AST · строки 469–472

```
471 Возвращает bDiscardDuplicates
```

<a id="sym-958537"></a>

## FMessageLogListingViewModel::SetMaxPageCount

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 474 · function

```
void FMessageLogListingViewModel::SetMaxPageCount(uint32 InMaxPageCount)
```

Выполняет присваивание MaxPageCount из InMaxPageCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–477

```
476 Записывает в MaxPageCount значение InMaxPageCount
```

<a id="sym-958538"></a>

## FMessageLogListingViewModel::GetMaxPageCount

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 479 · function

```
uint32 FMessageLogListingViewModel::GetMaxPageCount() const
```

AST · строки 479–482

```
481 Возвращает MaxPageCount
```

<a id="sym-958539"></a>

## FMessageLogListingViewModel::GetPageCount

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 484 · function

```
uint32 FMessageLogListingViewModel::GetPageCount() const
```

Возвращает результат MessageLogListingModel->NumPages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает MessageLogListingModel->NumPages()
```

<a id="sym-958540"></a>

## FMessageLogListingViewModel::GetCurrentPageIndex

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 489 · function

```
uint32 FMessageLogListingViewModel::GetCurrentPageIndex() const
```

AST · строки 489–492

```
491 Возвращает CurrentPageIndex
```

<a id="sym-958541"></a>

## FMessageLogListingViewModel::SetCurrentPageIndex

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 494 · function

```
void FMessageLogListingViewModel::SetCurrentPageIndex(uint32 InCurrentPageIndex)
```

AST · строки 494–499

```
496 Записывает в CurrentPageIndex значение InCurrentPageIndex
497 Вызывает PageSelectionChangedEvent.Broadcast()
498 Вызывает RefreshFilteredMessages()
```

<a id="sym-958542"></a>

## FMessageLogListingViewModel::NextPage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 501 · function

```
void FMessageLogListingViewModel::NextPage()
```

AST · строки 501–506

```
503 Записывает в CurrentPageIndex значение CurrentPageIndex == 0 ? MessageLogListingModel->NumPages() - 1 : CurrentPageIndex - 1
504 Вызывает PageSelectionChangedEvent.Broadcast()
505 Вызывает RefreshFilteredMessages()
```

<a id="sym-958543"></a>

## FMessageLogListingViewModel::PrevPage

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 508 · function

```
void FMessageLogListingViewModel::PrevPage()
```

AST · строки 508–513

```
510 Записывает в CurrentPageIndex значение CurrentPageIndex == MessageLogListingModel->NumPages() - 1 ? 0 : CurrentPageIndex + 1
511 Вызывает PageSelectionChangedEvent.Broadcast()
512 Вызывает RefreshFilteredMessages()
```

<a id="sym-958544"></a>

## FMessageLogListingViewModel::GetPageTitle

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 515 · function

```
const FText & FMessageLogListingViewModel::GetPageTitle(const uint32 PageIndex) const
```

Возвращает результат MessageLogListingModel->GetPageTitle с аргументами PageIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 515–518

```
517 Возвращает MessageLogListingModel->GetPageTitle(PageIndex)
```

<a id="sym-958545"></a>

## FMessageLogListingViewModel::NumMessages

Source/Developer/MessageLog/Private/Presentation/MessageLogListingViewModel.cpp, строка 520 · function

```
uint32 FMessageLogListingViewModel::NumMessages() const
```

Возвращает результат MessageLogListingModel->NumMessages с аргументами CurrentPageIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает MessageLogListingModel->NumMessages(CurrentPageIndex)
```

<a id="sym-958546"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMessageLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-958547"></a>

## FMessageLogViewModel::FMessageLogViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 11 · function

```
FMessageLogViewModel::FMessageLogViewModel(const TSharedPtr<FMessageLogModel> & InMessageLogModel)
```

AST · строки 11–15

```
12 Инициализирует — : MessageLogModel( InMessageLogModel ) , SelectedLogListingViewModel( NULL )
14 Пустое тело функции.
```

<a id="sym-958548"></a>

## FMessageLogViewModel::~FMessageLogViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 17 · function

```
FMessageLogViewModel::~FMessageLogViewModel()
```

AST · строки 17–21

```
19 Вызывает check(MessageLogModel.IsValid())
20 Вызывает MessageLogModel->OnChanged().RemoveAll( this )
```

<a id="sym-958549"></a>

## FMessageLogViewModel::Initialize

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 23 · function

```
void FMessageLogViewModel::Initialize()
```

AST · строки 23–29

```
25 Вызывает check( MessageLogModel.IsValid() )
28 Вызывает MessageLogModel->OnChanged().AddSP( this, &FMessageLogViewModel::Update )
```

<a id="sym-958550"></a>

## FMessageLogViewModel::Update

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 31 · function

```
void FMessageLogViewModel::Update()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-958551"></a>

## FMessageLogViewModel::ChangeCurrentListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 37 · function

```
void FMessageLogViewModel::ChangeCurrentListingViewModel(const FName & LogName)
```

AST · строки 37–49

```
39 Объявляет — TSharedPtr<FMessageLogListingViewModel> LogListingViewModel = FindLogListingViewModel( LogName );
40 Если ( LogListingViewModel.IsValid() )
42   Если ( FPaths::FileExists(GEditorPerProjectIni) )
44     Вызывает GConfig->SetString( TEXT("MessageLog"), TEXT("LastLogListing"), *LogName.ToString(), GEditorPerProjectIni )
46   Записывает в SelectedLogListingViewModel значение LogListingViewModel
47   Вызывает SelectionChangedEvent.Broadcast()
```

<a id="sym-958552"></a>

## FMessageLogViewModel::GetCurrentListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 51 · function

```
TSharedPtr<FMessageLogListingViewModel> FMessageLogViewModel::GetCurrentListingViewModel() const
```

AST · строки 51–54

```
53 Возвращает SelectedLogListingViewModel
```

<a id="sym-958553"></a>

## FMessageLogViewModel::GetCurrentListingName

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 56 · function

```
FName FMessageLogViewModel::GetCurrentListingName() const
```

AST · строки 56–63

```
58 Если ( SelectedLogListingViewModel.IsValid() )
60   Возвращает SelectedLogListingViewModel->GetName()
62 Возвращает FName()
```

<a id="sym-958554"></a>

## FMessageLogViewModel::GetCurrentListingLabel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 65 · function

```
FString FMessageLogViewModel::GetCurrentListingLabel() const
```

AST · строки 65–72

```
67 Если ( SelectedLogListingViewModel.IsValid() )
69   Возвращает SelectedLogListingViewModel->GetLabel().ToString()
71 Возвращает FString()
```

<a id="sym-958555"></a>

## FMessageLogViewModel::RegisterLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 74 · function

```
TSharedRef<FMessageLogListingViewModel> FMessageLogViewModel::RegisterLogListingViewModel(const FName & LogName,const FText & LogLabel,const FMessageLogInitializationOptions & InitializationOptions)
```

AST · строки 74–97

```
76 Вызывает check( LogName != NAME_None )
78 Объявляет — TSharedPtr< FMessageLogListingViewModel > LogListingViewModel = FindLogListingViewModel( LogName );
79 Если ( !LogListingViewModel.IsValid() )
81   Записывает в LogListingViewModel значение FMessageLogListingViewModel::Create( MessageLogModel->GetLogListingModel(LogName), LogLabel, InitializationOptions )
82   Вызывает NameToViewModelMap.Add( LogName, LogListingViewModel )
83   Вызывает UpdateListingViewModelArray()
85 Иначе
89   Вызывает LogListingViewModel->SetLabel(LogLabel)
90   Вызывает LogListingViewModel->SetShowFilters(InitializationOptions.bShowFilters)
91   Вызывает LogListingViewModel->SetShowPages(InitializationOptions.bShowPages)
92   Вызывает LogListingViewModel->SetDiscardDuplicates(InitializationOptions.bDiscardDuplicates)
93   Вызывает LogListingViewModel->SetMaxPageCount(InitializationOptions.MaxPageCount)
96 Возвращает LogListingViewModel.ToSharedRef()
```

<a id="sym-958556"></a>

## FMessageLogViewModel::UnregisterLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 99 · function

```
bool FMessageLogViewModel::UnregisterLogListingViewModel(const FName & LogName)
```

AST · строки 99–103

```
101 Вызывает check( LogName != NAME_None )
102 Возвращает NameToViewModelMap.Remove( LogName ) > 0
```

<a id="sym-958557"></a>

## FMessageLogViewModel::IsRegisteredLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 105 · function

```
bool FMessageLogViewModel::IsRegisteredLogListingViewModel(const FName & LogName) const
```

AST · строки 105–109

```
107 Вызывает check( LogName != NAME_None )
108 Возвращает NameToViewModelMap.Find(LogName) != NULL
```

<a id="sym-958558"></a>

## FMessageLogViewModel::FindLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 111 · function

```
TSharedPtr<FMessageLogListingViewModel> FMessageLogViewModel::FindLogListingViewModel(const FName & LogName) const
```

AST · строки 111–121

```
113 Вызывает check( LogName != NAME_None )
115 Объявляет — const TSharedPtr<FMessageLogListingViewModel>* ViewModel = NameToViewModelMap.Find(LogName);
116 Если (ViewModel != NULL)
118   Возвращает *ViewModel
120 Возвращает NULL
```

<a id="sym-958559"></a>

## FMessageLogViewModel::GetLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 123 · function

```
TSharedRef<FMessageLogListingViewModel> FMessageLogViewModel::GetLogListingViewModel(const FName & LogName)
```

AST · строки 123–135

```
125 Вызывает check( LogName != NAME_None )
126 Объявляет — TSharedPtr< FMessageLogListingViewModel > LogListingViewModel = FindLogListingViewModel( LogName );
127 Если ( !LogListingViewModel.IsValid() )
129   Записывает в LogListingViewModel значение FMessageLogListingViewModel::Create( MessageLogModel->GetLogListingModel(LogName), FText() )
130   Вызывает NameToViewModelMap.Add( LogName, LogListingViewModel )
131   Вызывает UpdateListingViewModelArray()
134 Возвращает LogListingViewModel.ToSharedRef()
```

<a id="sym-958560"></a>

## FMessageLogViewModel::UpdateListingViewModelArray

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 137 · function

```
void FMessageLogViewModel::UpdateListingViewModelArray()
```

AST · строки 137–154

```
139 Вызывает ViewModelArray.Empty()
141 Цикл — for(auto It = NameToViewModelMap.CreateConstIterator(); It; ++It)
143   Если (It.Value()->ShouldShowInLogWindow())
145     Вызывает ViewModelArray.Add(It.Value())
149 Вызывает ViewModelArray.Sort([](const IMessageLogListingPtr& lhs, const IMessageLogListingPtr& rhs) { return lhs->GetLabel().CompareTo(rhs->GetLabel()) <= 0; })
153 Вызывает Update()
```

<a id="sym-958561"></a>

## FMessageLogViewModel::UpdateListingViewModelArray::__anonf6109fe90102

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.cpp, строка 149 · function

```
FMessageLogViewModel::UpdateListingViewModelArray::__anonf6109fe90102(const IMessageLogListingPtr& lhs, const IMessageLogListingPtr& rhs)
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — []
150 Возвращает lhs->GetLabel().CompareTo(rhs->GetLabel()) <= 0
```

<a id="sym-958562"></a>

## FMessageLogViewModel::DECLARE_EVENT

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 16 · function

```
FMessageLogViewModel::DECLARE_EVENT(FMessageLogViewModel,FChangedEvent)
```

Границы Ctags · строки 16–17

```
17 Возвращает ChangedEvent
```

<a id="sym-958563"></a>

## FMessageLogViewModel::DECLARE_EVENT

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 20 · function

```
FMessageLogViewModel::DECLARE_EVENT(FMessageLogViewModel,FOnSelectionChangedEvent)
```

Границы Ctags · строки 20–21

```
21 Возвращает SelectionChangedEvent
```

<a id="sym-958564"></a>

## FMessageLogViewModel::FMessageLogViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 26 · prototype

```
FMessageLogViewModel::FMessageLogViewModel(const TSharedPtr<class FMessageLogModel> & InMessageLogModel)
```

[Разбор связанной реализации](symbols-0959.md#sym-958547)

Комментарий исходника

```
Constructor
```

<a id="sym-958565"></a>

## FMessageLogViewModel::~FMessageLogViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 29 · prototype

```
FMessageLogViewModel::~FMessageLogViewModel()
```

[Разбор связанной реализации](symbols-0959.md#sym-958548)

Комментарий исходника

```
Destructor
```

<a id="sym-958566"></a>

## FMessageLogViewModel::Initialize

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 32 · prototype

```
void FMessageLogViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0959.md#sym-958549)

Комментарий исходника

```
Initializes the FMessageLogViewModel for use
```

<a id="sym-958567"></a>

## FMessageLogViewModel::Update

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 35 · prototype

```
void FMessageLogViewModel::Update()
```

[Разбор связанной реализации](symbols-0959.md#sym-958550)

Комментарий исходника

```
Called when data is changed changed/updated in the model
```

<a id="sym-958568"></a>

## FMessageLogViewModel::RegisterLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 46 · prototype

```
TSharedRef<class FMessageLogListingViewModel> FMessageLogViewModel::RegisterLogListingViewModel(const FName & LogName,const FText & LogLabel,const struct FMessageLogInitializationOptions & InitializationOptions)
```

[Разбор связанной реализации](symbols-0959.md#sym-958555)

Комментарий исходника

```
Registers a log listing view model.
It is not necessary to call this function before outputting to a log via AddMessage etc. This call simply
registers a UI to view the log data.

@param	LogName					The name of the log to register
@param	LogLabel				The label to display for the log
@param	InitializationOptions	Initialization options for this message log
```

<a id="sym-958569"></a>

## FMessageLogViewModel::UnregisterLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 54 · prototype

```
bool FMessageLogViewModel::UnregisterLogListingViewModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958556)

Комментарий исходника

```
Unregisters a log listing view model.

@param	LogName		The name of the log to unregister.
@returns true if successful.
```

<a id="sym-958570"></a>

## FMessageLogViewModel::IsRegisteredLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 62 · prototype

```
bool FMessageLogViewModel::IsRegisteredLogListingViewModel(const FName & LogName) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958557)

Комментарий исходника

```
Checks to see if a log listing view model is already registered

@param	LogName		The name of the log to check.
@returns true if the log listing is already registered.
```

<a id="sym-958571"></a>

## FMessageLogViewModel::FindLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 65 · prototype

```
TSharedPtr<class FMessageLogListingViewModel> FMessageLogViewModel::FindLogListingViewModel(const FName & LogName) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958558)

Комментарий исходника

```
Finds the LogListing ViewModel, given its name. Returns null if not found.
```

<a id="sym-958572"></a>

## FMessageLogViewModel::GetLogListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 68 · prototype

```
TSharedRef<class FMessageLogListingViewModel> FMessageLogViewModel::GetLogListingViewModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958559)

Комментарий исходника

```
Gets a log listing ViewModel, if it does not exist it is created.
```

<a id="sym-958573"></a>

## FMessageLogViewModel::ChangeCurrentListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 71 · prototype

```
void FMessageLogViewModel::ChangeCurrentListingViewModel(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958551)

Комментарий исходника

```
Changes the currently selected log listing
```

<a id="sym-958574"></a>

## FMessageLogViewModel::GetCurrentListingViewModel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 74 · prototype

```
TSharedPtr<class FMessageLogListingViewModel> FMessageLogViewModel::GetCurrentListingViewModel() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958552)

Комментарий исходника

```
Gets the currently selected log listing
```

<a id="sym-958575"></a>

## FMessageLogViewModel::GetCurrentListingName

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 77 · prototype

```
FName FMessageLogViewModel::GetCurrentListingName() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958553)

Комментарий исходника

```
Gets the currently selected log listing's name
```

<a id="sym-958576"></a>

## FMessageLogViewModel::GetCurrentListingLabel

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 80 · prototype

```
FString FMessageLogViewModel::GetCurrentListingLabel() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958554)

Комментарий исходника

```
Gets the currently selected log listing's label
```

<a id="sym-958577"></a>

## FMessageLogViewModel::GetLogListingViewModels

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 83 · function

```
const TArray<IMessageLogListingPtr> & FMessageLogViewModel::GetLogListingViewModels() const
```

Границы Ctags · строки 83–83

```
83 Возвращает ViewModelArray
```

<a id="sym-958578"></a>

## FMessageLogViewModel::UpdateListingViewModelArray

Source/Developer/MessageLog/Private/Presentation/MessageLogViewModel.h, строка 88 · prototype

```
void FMessageLogViewModel::UpdateListingViewModelArray()
```

[Разбор связанной реализации](symbols-0959.md#sym-958560)

Комментарий исходника

```
Updates the linearized array of ViewModels
```

<a id="sym-958579"></a>

## SMessageLog::~SMessageLog

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 19 · function

```
SMessageLog::~SMessageLog()
```

AST · строки 19–22

```
21 Вызывает ViewModel->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-958580"></a>

## SMessageLog::Construct

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 26 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessageLog::Construct(const FArguments & InArgs,const TSharedRef<FMessageLogViewModel> & InViewModel)
```

AST · строки 26–104

```
28 Записывает в ViewModel значение InViewModel
30 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(20.0f, 13.97f, 16.f, 16.f)) [ SNew(SSplitter) .Orientation(Orient_Horizontal) .Style(FAppStyle::Get(), "SplitterPanel") .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(0.28f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(16.f, 8.f, 0, 0)) [ // log categories list SAssignNew(CategoriesListView, SListView<IMessageLogListingPtr>) .ListItemsSource(&ViewModel->GetLogListingViewModels()) .OnGenerateRow(this, &SMessageLog::HandleCategoriesListGenerateRow) .OnSelectionChanged(this, &SMessageLog::HandleCategoriesListSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("CategoriesListNameColumnHeader", "Category")) .FillWidth(1.0) ) ] ] + SSplitter::Slot() .Value(0.72f) [ SAssignNew(CurrentListingDisplay, SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0.0f) ] ] ]
78 Объявляет — const TArray<IMessageLogListingPtr>& ViewModels = ViewModel->GetLogListingViewModels();
80 Если (ViewModels.Num() > 0)
82   Объявляет — IMessageLogListingPtr DefaultViewModel = ViewModels[0];
84   Если (FPaths::FileExists(GEditorPerProjectIni))
86     Объявляет — FString LogName;
88     Если (GConfig->GetString(TEXT("MessageLog"), TEXT("LastLogListing"), LogName, GEditorPerProjectIni))
90       Объявляет — IMessageLogListingPtr LoadedViewModel = ViewModel->FindLogListingViewModel(FName(*LogName));
92       Если (LoadedViewModel.IsValid())
94         Записывает в DefaultViewModel значение LoadedViewModel
99   Вызывает CategoriesListView->SetSelection(DefaultViewModel, ESelectInfo::Direct)
102 Вызывает ViewModel->OnSelectionChanged().AddSP(this, &SMessageLog::HandleSelectionUpdated)
103 Вызывает ViewModel->OnChanged().AddSP(this, &SMessageLog::RefreshCategoryList)
```

<a id="sym-958581"></a>

## SMessageLog::HandleSelectionUpdated

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 107 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessageLog::HandleSelectionUpdated()
```

AST · строки 107–118

```
109 Объявляет — TSharedPtr<FMessageLogListingViewModel> LogListingViewModel = ViewModel->GetCurrentListingViewModel();
111 Если ( LogListingViewModel.IsValid() )
113   Если ( !CategoriesListView->IsItemSelected(LogListingViewModel) )
115     Вызывает CategoriesListView->SetSelection(LogListingViewModel, ESelectInfo::Direct)
```

<a id="sym-958582"></a>

## SMessageLog::RefreshCategoryList

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 120 · function

```
void SMessageLog::RefreshCategoryList()
```

Передаёт управление CategoriesListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает CategoriesListView->RequestListRefresh()
```

<a id="sym-958583"></a>

## SMessageLog::OnKeyDown

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 128 · function

```
FReply SMessageLog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 128–138

```
130 Если (LogListing.IsValid())
132   Возвращает LogListing->GetCommandList()->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
137 Возвращает FReply::Unhandled()
```

<a id="sym-958584"></a>

## SMessageLog::HandleCategoriesListGenerateRow

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 144 · function

```
TSharedRef<ITableRow> SMessageLog::HandleCategoriesListGenerateRow(IMessageLogListingPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 144–147

```
146 Возвращает SNew(SMessageLogCategoryListRow, Item.ToSharedRef(), OwnerTable)
```

<a id="sym-958585"></a>

## SMessageLog::HandleCategoriesListSelectionChanged

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.cpp, строка 150 · function

```
void SMessageLog::HandleCategoriesListSelectionChanged(IMessageLogListingPtr Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 150–160

```
152 Если (Selection.IsValid())
154   Вызывает CurrentListingDisplay->SetContent(SAssignNew(LogListing, SMessageLogListing, Selection.ToSharedRef()))
156 Иначе
158   Вызывает CurrentListingDisplay->SetContent(SNullWidget::NullWidget)
```

<a id="sym-958586"></a>

## SMessageLog::SLATE_BEGIN_ARGS

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 26 · function

```
SMessageLog::SLATE_BEGIN_ARGS(SMessageLog)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-958587"></a>

## SMessageLog::SLATE_END_ARGS

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 27 · prototype

```
SMessageLog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-958588"></a>

## SMessageLog::~SMessageLog

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 32 · prototype

```
SMessageLog::~SMessageLog()
```

[Разбор связанной реализации](symbols-0959.md#sym-958579)

Комментарий исходника

```
Destructor.
```

<a id="sym-958589"></a>

## SMessageLog::Construct

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 40 · prototype

```
void SMessageLog::Construct(const FArguments & InArgs,const TSharedRef<class FMessageLogViewModel> & InViewModel)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
```

<a id="sym-958590"></a>

## SMessageLog::OnKeyDown

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 46 · prototype

```
FReply SMessageLog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0959.md#sym-958583)

<a id="sym-958591"></a>

## SMessageLog::HandleCategoriesListGenerateRow

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 51 · prototype

```
TSharedRef<ITableRow> SMessageLog::HandleCategoriesListGenerateRow(IMessageLogListingPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0959.md#sym-958584)

Комментарий исходника

```
Callback for generating a row in the categories list.
```

<a id="sym-958592"></a>

## SMessageLog::HandleCategoriesListSelectionChanged

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 54 · prototype

```
void SMessageLog::HandleCategoriesListSelectionChanged(IMessageLogListingPtr Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0959.md#sym-958585)

Комментарий исходника

```
Callback for changing the selected item in the categories list.
```

<a id="sym-958593"></a>

## SMessageLog::HandleSelectionUpdated

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 57 · prototype

```
void SMessageLog::HandleSelectionUpdated()
```

Комментарий исходника

```
Handles the broadcast message sent when the current log listing selection is changed
```

<a id="sym-958594"></a>

## SMessageLog::RefreshCategoryList

Source/Developer/MessageLog/Private/UserInterface/SMessageLog.h, строка 60 · prototype

```
void SMessageLog::RefreshCategoryList()
```

[Разбор связанной реализации](symbols-0959.md#sym-958582)

Комментарий исходника

```
Handles the broadcast message sent when the current log listing is updated
```

<a id="sym-958595"></a>

## SMessageLogCategoryListRow::SLATE_BEGIN_ARGS

Source/Developer/MessageLog/Private/UserInterface/SMessageLogCategoryListRow.h, строка 29 · function

```
SMessageLogCategoryListRow::SLATE_BEGIN_ARGS(SMessageLogCategoryListRow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-958596"></a>

## SMessageLogCategoryListRow::Construct

Source/Developer/MessageLog/Private/UserInterface/SMessageLogCategoryListRow.h, строка 39 · function

```
void SMessageLogCategoryListRow::Construct(const FArguments & InArgs,const IMessageLogListingRef & InLogListing,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 39–44

```
41 Записывает в LogListing значение InLogListing
43 Вызывает SMultiColumnTableRow<IMessageLogListingPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-958597"></a>

## SMessageLogCategoryListRow::GenerateWidgetForColumn

Source/Developer/MessageLog/Private/UserInterface/SMessageLogCategoryListRow.h, строка 55 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessageLogCategoryListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 55–70

```
57 Если (ColumnName == TEXT("Name"))
59   Возвращает SNew(SBox) .Padding(FMargin(4.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessageLogCategoryListRow::HandleTextColorAndOpacity) .Text(this, &SMessageLogCategoryListRow::HandleNameColumnText) ]
69 Возвращает SNullWidget::NullWidget
```

<a id="sym-958598"></a>

## SMessageLogCategoryListRow::HandleNameColumnText

Source/Developer/MessageLog/Private/UserInterface/SMessageLogCategoryListRow.h, строка 76 · function

```
FText SMessageLogCategoryListRow::HandleNameColumnText() const
```

AST · строки 76–86

```
78 Объявляет — int32 NumMessages = LogListing->GetFilteredMessages().Num();
80 Если (NumMessages == 0)
82   Возвращает LogListing->GetLabel()
85 Возвращает FText::Format(LOCTEXT("ColumnNameCountFormat", "{0} ({1})"), LogListing->GetLabel(), FText::AsNumber(NumMessages))
```

<a id="sym-958599"></a>

## SMessageLogCategoryListRow::HandleTextColorAndOpacity

Source/Developer/MessageLog/Private/UserInterface/SMessageLogCategoryListRow.h, строка 89 · function

```
FSlateColor SMessageLogCategoryListRow::HandleTextColorAndOpacity() const
```

AST · строки 89–97

```
91 Если (true)
93   Возвращает FSlateColor::UseForeground()
96 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-958600"></a>

## SMessageLogListing::SMessageLogListing

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 25 · function

```
SMessageLogListing::SMessageLogListing()
```

AST · строки 25–28

```
26 Инициализирует — : UICommandList( MakeShareable( new FUICommandList ) ) , bUpdatingSelection( false )
28 Пустое тело функции.
```

<a id="sym-958601"></a>

## SMessageLogListing::~SMessageLogListing

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 31 · function

```
SMessageLogListing::~SMessageLogListing()
```

AST · строки 31–35

```
33 Вызывает MessageLogListingViewModel->OnDataChanged().RemoveAll( this )
34 Вызывает MessageLogListingViewModel->OnSelectionChanged().RemoveAll( this )
```

<a id="sym-958602"></a>

## SMessageLogListing::Construct

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 38 · function

```
void SMessageLogListing::Construct(const FArguments & InArgs,const TSharedRef<IMessageLogListing> & InModelView)
```

AST · строки 38–172

```
40 Записывает в MessageLogListingViewModel значение StaticCastSharedRef<FMessageLogListingViewModel>(InModelView)
42 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox = NULL;
43 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = NULL;
45 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar);
47 Записывает в MessageListView значение SNew(SListView<TSharedRef<FTokenizedMessage>>) .ListItemsSource(&MessageLogListingViewModel->GetFilteredMessages()) .OnGenerateRow(this, &SMessageLogListing::MakeMessageLogListItemWidget) .OnSelectionChanged(this, &SMessageLogListing::OnLineSelectionChanged) .ExternalScrollbar(ScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnContextMenuOpening(this, &SMessageLogListing::ContextMenuOpening)
55 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(6.0f) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.0f) [ SNew(SScrollBorder, MessageListView.ToSharedRef()) [ MessageListView.ToSharedRef() ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(FOptionalSize(16)) [ ScrollBar ] ] ] ] ]
95 Если (MessageLogListingViewModel->GetShowFilters() || MessageLogListingViewModel->GetShowPages() || MessageLogListingViewModel->GetAllowClear() )
99   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(FMargin(6, 6, 0, 0)) [ SAssignNew(HorizontalBox, SHorizontalBox) ]
106   Если (MessageLogListingViewModel->GetShowFilters())
108     Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FStyleColors::White) .OnGetMenuContent(this, &SMessageLogListing::OnGetFilterMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("Show", "SHOW")) .ToolTipText(LOCTEXT("ShowToolTip", "Only show messages of the selected types")) ] ]
125   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SComboButton) .IsEnabled(this, &SMessageLogListing::IsPageWidgetEnabled) .Visibility(this, &SMessageLogListing::GetPageWidgetVisibility) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FStyleColors::White) .OnGetMenuContent(this, &SMessageLogListing::OnGetPageMenuContent) .ButtonColorAndOpacity(FStyleColors::White) .ButtonContent() [ SNew(STextBlock) .Text(this, &SMessageLogListing::OnGetPageMenuLabel) .ToolTipText(LOCTEXT("PageToolTip", "Choose the log page to view")) ] ]
144   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SMessageLogListing::OnClear) .IsEnabled(this, &SMessageLogListing::IsClearWidgetEnabled) .Visibility(this, &SMessageLogListing::GetClearWidgetVisibility) .ForegroundColor(FStyleColors::White) .ContentPadding(FMargin(6.5, 2)) [ SNew(STextBlock) .Text(LOCTEXT("ClearMessageLog", "CLEAR")) .ToolTipText(LOCTEXT("ClearMessageLog_ToolTip", "Clear the messages in this log")) ] ]
163 Вызывает MessageLogListingViewModel->OnDataChanged().AddSP( this, &SMessageLogListing::OnChanged )
164 Вызывает MessageLogListingViewModel->OnSelectionChanged().AddSP( this, &SMessageLogListing::OnSelectionChanged )
166 Если (FGenericCommands::IsRegistered())
168   Вызывает UICommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SMessageLogListing::CopySelectedToClipboard), FCanExecuteAction())
```

<a id="sym-958603"></a>

## SMessageLogListing::OnChanged

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 175 · function

```
void SMessageLogListing::OnChanged()
```

AST · строки 175–179

```
177 Вызывает ClearSelectedMessages()
178 Вызывает RefreshVisibility()
```

<a id="sym-958604"></a>

## SMessageLogListing::OnSelectionChanged

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 182 · function

```
void SMessageLogListing::OnSelectionChanged()
```

AST · строки 182–202

```
184 Если ( bUpdatingSelection )
186   Завершает вызов без значения
189 Записывает в bUpdatingSelection значение true
190 Объявляет — const auto& SelectedMessages = MessageLogListingViewModel->GetSelectedMessages();
191 Вызывает MessageListView->ClearSelection()
192 Цикл — for( auto It = SelectedMessages.CreateConstIterator(); It; ++It )
194   Вызывает MessageListView->SetItemSelection( *It, true )
197 Если ( SelectedMessages.Num() > 0 )
199   Вызывает ScrollToMessage( SelectedMessages[0] )
201 Записывает в bUpdatingSelection значение false
```

<a id="sym-958605"></a>

## SMessageLogListing::RefreshVisibility

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 205 · function

```
void SMessageLogListing::RefreshVisibility()
```

AST · строки 205–221

```
207 Объявляет — const TArray< TSharedRef<FTokenizedMessage> >& Messages = MessageLogListingViewModel->GetFilteredMessages();
208 Если (Messages.Num() > 0)
210   Если (MessageLogListingViewModel->GetScrollToBottom())
212     Вызывает ScrollToMessage( Messages.Last() )
214   Иначе
216     Вызывает ScrollToMessage( Messages[0] )
220 Вызывает MessageListView->RequestListRefresh()
```

<a id="sym-958606"></a>

## SMessageLogListing::BroadcastMessageTokenClicked

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 224 · function

```
void SMessageLogListing::BroadcastMessageTokenClicked(TSharedPtr<FTokenizedMessage> Message,const TSharedRef<IMessageToken> & Token)
```

AST · строки 224–229

```
226 Вызывает ClearSelectedMessages()
227 Вызывает SelectMessage( Message.ToSharedRef(), true )
228 Вызывает MessageLogListingViewModel->ExecuteToken(Token)
```

<a id="sym-958607"></a>

## SMessageLogListing::BroadcastMessageDoubleClicked

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 231 · function

```
void SMessageLogListing::BroadcastMessageDoubleClicked(TSharedPtr<class FTokenizedMessage> Message)
```

AST · строки 231–241

```
233 Если (Message->GetMessageTokens().Num() > 0)
235   Объявляет — TSharedPtr<IMessageToken> MessageLink = Message->GetMessageLink();
236   Если (MessageLink.IsValid())
238     Вызывает MessageLogListingViewModel->ExecuteToken(MessageLink->AsShared())
```

<a id="sym-958608"></a>

## SMessageLogListing::GetSelectedMessages

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 243 · function

```
const TArray<TSharedRef<FTokenizedMessage>> SMessageLogListing::GetSelectedMessages() const
```

Возвращает результат MessageLogListingViewModel->GetSelectedMessages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает MessageLogListingViewModel->GetSelectedMessages()
```

<a id="sym-958609"></a>

## SMessageLogListing::SelectMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 249 · function

```
void SMessageLogListing::SelectMessage(const TSharedRef<class FTokenizedMessage> & Message,bool bSelected) const
```

Передаёт управление MessageLogListingViewModel->SelectMessage с аргументами  Message, bSelected . Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает MessageLogListingViewModel->SelectMessage( Message, bSelected )
```

<a id="sym-958610"></a>

## SMessageLogListing::IsMessageSelected

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 255 · function

```
bool SMessageLogListing::IsMessageSelected(const TSharedRef<class FTokenizedMessage> & Message) const
```

Возвращает результат MessageLogListingViewModel->IsMessageSelected с аргументами  Message . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает MessageLogListingViewModel->IsMessageSelected( Message )
```

<a id="sym-958611"></a>

## SMessageLogListing::ScrollToMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 261 · function

```
void SMessageLogListing::ScrollToMessage(const TSharedRef<class FTokenizedMessage> & Message) const
```

AST · строки 261–267

```
263 Если (!MessageListView->IsItemVisible(Message))
265   Вызывает MessageListView->RequestScrollIntoView( Message )
```

<a id="sym-958612"></a>

## SMessageLogListing::ClearSelectedMessages

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 270 · function

```
void SMessageLogListing::ClearSelectedMessages() const
```

Передаёт управление MessageLogListingViewModel->ClearSelectedMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает MessageLogListingViewModel->ClearSelectedMessages()
```

<a id="sym-958613"></a>

## SMessageLogListing::InvertSelectedMessages

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 276 · function

```
void SMessageLogListing::InvertSelectedMessages() const
```

Передаёт управление MessageLogListingViewModel->InvertSelectedMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает MessageLogListingViewModel->InvertSelectedMessages()
```

<a id="sym-958614"></a>

## SMessageLogListing::GetSelectedMessagesAsString

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 282 · function

```
FString SMessageLogListing::GetSelectedMessagesAsString() const
```

Возвращает результат MessageLogListingViewModel->GetSelectedMessagesAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает MessageLogListingViewModel->GetSelectedMessagesAsString()
```

<a id="sym-958615"></a>

## SMessageLogListing::GetAllMessagesAsString

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 288 · function

```
FString SMessageLogListing::GetAllMessagesAsString() const
```

Возвращает результат MessageLogListingViewModel->GetAllMessagesAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает MessageLogListingViewModel->GetAllMessagesAsString()
```

<a id="sym-958616"></a>

## SMessageLogListing::MakeMessageLogListItemWidget

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 294 · function

```
TSharedRef<ITableRow> SMessageLogListing::MakeMessageLogListItemWidget(TSharedRef<FTokenizedMessage> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 294–301

```
296 Возвращает SNew(SMessageLogMessageListRow, OwnerTable) .Message(Message) .OnTokenClicked( this, &SMessageLogListing::BroadcastMessageTokenClicked ) .OnMessageDoubleClicked( this, &SMessageLogListing::BroadcastMessageDoubleClicked )
```

<a id="sym-958617"></a>

## CanMessageTokenBeActor

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 303 · function

```
bool CanMessageTokenBeActor(EMessageToken::Type TokenType)
```

AST · строки 303–306

```
305 Возвращает (TokenType == EMessageToken::Actor || TokenType == EMessageToken::Object || TokenType == EMessageToken::AssetData)
```

<a id="sym-958618"></a>

## ActivateMessageToken

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 308 · function

```
void ActivateMessageToken(const TSharedRef<FTokenizedMessage> & Message)
```

AST · строки 308–323

```
310 Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageTokens = Message->GetMessageTokens();
311 Перебор — for (const TSharedRef<IMessageToken>& Token : MessageTokens)
313   Если (CanMessageTokenBeActor(Token->GetType()))
315     Объявляет — const FOnMessageTokenActivated& ActivateDelegate = Token->GetOnMessageTokenActivated();
316     Если (ActivateDelegate.IsBound())
318       Вызывает ActivateDelegate.Execute(Token)
319       Завершает вызов без значения
```

<a id="sym-958619"></a>

## GetSourceStringFromMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 327 · function

```
FString GetSourceStringFromMessage(const TArray<TSharedRef<IMessageToken>> & MessageTokens,const TCHAR * FormatKey,FString & OutFormatValue)
```

AST · строки 327–354

```
329 Вызывает OutFormatValue.Empty()
331 Объявляет — const TSharedRef<IMessageToken>* TextToken = MessageTokens.FindByPredicate([](const TSharedRef<IMessageToken>& Token) { return Token->GetType() == EMessageToken::Text; });
332 Если (TextToken)
334   Объявляет — const FText& Text = (*TextToken)->ToText();
335   Объявляет — TArray<FHistoricTextFormatData> TextHistory;
336   Вызывает FTextInspector::GetHistoricFormatData(Text, TextHistory)
338   Если (TextHistory.Num() > 0)
340     Если (FormatKey)
342       Объявляет — const FFormatArgumentValue* FoundValue = TextHistory[0].Arguments.Find(FormatKey);
343       Если (FoundValue)
345         Записывает в OutFormatValue значение FoundValue->GetTextValue().ToString()
349     Возвращает TextHistory[0].SourceFmt.GetSourceString()
353 Возвращает FString()
```

<a id="sym-958620"></a>

## GetSourceStringFromMessage::__anonc6ffeb9e0102

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 331 · function

```
GetSourceStringFromMessage::__anonc6ffeb9e0102(const TSharedRef<IMessageToken>& Token)
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — []
331 Возвращает Token->GetType() == EMessageToken::Text
```

<a id="sym-958621"></a>

## SMessageLogListing::ContextMenuSelect

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 356 · function

```
void SMessageLogListing::ContextMenuSelect() const
```

AST · строки 356–365

```
358 Вызывает FMessageLog::OnMultiSelectActorBegin().ExecuteIfBound()
359 Объявляет — TArray<TSharedRef<FTokenizedMessage>> SelectedMessages = GetSelectedMessages();
360 Перебор — for (TSharedRef<FTokenizedMessage>& Message : SelectedMessages)
362   Вызывает ActivateMessageToken(Message)
364 Вызывает FMessageLog::OnMultiSelectActorEnd().ExecuteIfBound()
```

<a id="sym-958622"></a>

## SMessageLogListing::ContextMenuSelectByMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 368 · function

```
void SMessageLogListing::ContextMenuSelectByMessage(const TCHAR * FormatKey) const
```

AST · строки 368–396

```
370 Объявляет — TArray<TSharedRef<FTokenizedMessage>> SelectedMessages = GetSelectedMessages();
371 Если (SelectedMessages.Num() == 1)
373   Объявляет — TSharedRef<FTokenizedMessage>& SelectedMessage = SelectedMessages[0];
374   Объявляет — const TArray<TSharedRef<IMessageToken>>& SelectedMessageTokens = SelectedMessage->GetMessageTokens();
375   Объявляет — FString SelectedFormatValue;
376   Объявляет — FString SelectedSourceString = GetSourceStringFromMessage(SelectedMessageTokens, FormatKey, SelectedFormatValue);
378   Если (!SelectedSourceString.IsEmpty() && (FormatKey == nullptr || !SelectedFormatValue.IsEmpty()) && SelectedMessageTokens.ContainsByPredicate([](const TSharedRef<IMessageToken>& Token) { return CanMessageTokenBeActor(Token->GetType()); }))
381     Вызывает FMessageLog::OnMultiSelectActorBegin().ExecuteIfBound()
382     Перебор — for (const TSharedRef<FTokenizedMessage>& MessageItem : MessageListView->GetItems())
384       Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageItemTokens = MessageItem->GetMessageTokens();
385       Объявляет — FString MessageItemFormatValue;
386       Объявляет — FString MessageItemSourceString = GetSourceStringFromMessage(MessageItemTokens, FormatKey, MessageItemFormatValue);
388       Если (MessageItemSourceString == SelectedSourceString && MessageItemFormatValue == SelectedFormatValue)
390         Вызывает ActivateMessageToken(MessageItem)
393     Вызывает FMessageLog::OnMultiSelectActorEnd().ExecuteIfBound()
```

<a id="sym-958623"></a>

## SMessageLogListing::ContextMenuSelectByMessage::__anonc6ffeb9e0202

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 379 · function

```
SMessageLogListing::ContextMenuSelectByMessage::__anonc6ffeb9e0202(const TSharedRef<IMessageToken>& Token)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — []
379 Возвращает CanMessageTokenBeActor(Token->GetType())
```

<a id="sym-958624"></a>

## SMessageLogListing::ContextMenuOpening

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 398 · function

```
TSharedPtr<SWidget> SMessageLogListing::ContextMenuOpening()
```

AST · строки 398–451

```
401 Если (MessageLogListingViewModel->GetLabel().BuildSourceString() == TEXT("Map Check"))
404   Объявляет — TArray<TSharedRef<FTokenizedMessage>> SelectedMessages = GetSelectedMessages();
405   Перебор — for (TSharedRef<FTokenizedMessage>& Message : SelectedMessages)
407     Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageTokens = Message->GetMessageTokens();
408     Если (MessageTokens.ContainsByPredicate([](const TSharedRef<IMessageToken>& Token) { return CanMessageTokenBeActor(Token->GetType()); }))
411       Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
414       Если (SelectedMessages.Num() == 1)
416         Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SelectActor", "Select actor"), LOCTEXT("SelectActorTooltip", "Select actor referenced by message"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SMessageLogListing::ContextMenuSelect)))
419         Объявляет — const TSharedRef<IMessageToken>* TextToken = MessageTokens.FindByPredicate([](const TSharedRef<IMessageToken>& Token) { return Token->GetType() == EMessageToken::Text; });
420         Если (TextToken)
422           Объявляет — const FText& Text = (*TextToken)->ToText();
423           Объявляет — TArray<FHistoricTextFormatData> TextHistory;
424           Вызывает FTextInspector::GetHistoricFormatData(Text, TextHistory)
426           Если (TextHistory.Num() > 0)
428             Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SelectActorsByMessage", "Select actors by message"), LOCTEXT("SelectActorsByMessageTooltip", "Select actors with the same map check message"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SMessageLogListing::ContextMenuSelectByMessage, (const TCHAR*)nullptr)))
431             Если (TextHistory[0].Arguments.Contains(TEXT("MeshName")))
433               Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SelectActorsByMessageAndMesh", "Select actors by message / mesh"), LOCTEXT("SelectActorsByMessageAndMeshTooltip", "Select actors with the same map check message and mesh"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SMessageLogListing::ContextMenuSelectByMessage, (const TCHAR*)TEXT("MeshName"))))
439       Иначе
441         Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SelectActors", "Select actors"), LOCTEXT("SelectActorsTooltip", "Select actors referenced by all selected messages"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SMessageLogListing::ContextMenuSelect)))
445       Возвращает MenuBuilder.MakeWidget()
450 Возвращает nullptr
```

<a id="sym-958625"></a>

## SMessageLogListing::ContextMenuOpening::__anonc6ffeb9e0302

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 408 · function

```
SMessageLogListing::ContextMenuOpening::__anonc6ffeb9e0302(const TSharedRef<IMessageToken>& Token)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — []
408 Возвращает CanMessageTokenBeActor(Token->GetType())
```

<a id="sym-958626"></a>

## SMessageLogListing::ContextMenuOpening::__anonc6ffeb9e0402

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 419 · function

```
SMessageLogListing::ContextMenuOpening::__anonc6ffeb9e0402(const TSharedRef<IMessageToken>& Token)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — []
419 Возвращает Token->GetType() == EMessageToken::Text
```

<a id="sym-958627"></a>

## SMessageLogListing::OnLineSelectionChanged

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 453 · function

```
void SMessageLogListing::OnLineSelectionChanged(TSharedPtr<FTokenizedMessage> Selection,ESelectInfo::Type)
```

AST · строки 453–465

```
455 Если (bUpdatingSelection)
457   Завершает вызов без значения
460 Записывает в bUpdatingSelection значение true
462 Вызывает MessageLogListingViewModel->SelectMessages(MessageListView->GetSelectedItems())
464 Записывает в bUpdatingSelection значение false
```

<a id="sym-958628"></a>

## SMessageLogListing::CopySelectedToClipboard

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 468 · function

```
void SMessageLogListing::CopySelectedToClipboard() const
```

Передаёт управление CopyLogOutput с аргументами  true, true . Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает CopyLogOutput( true, true )
```

<a id="sym-958629"></a>

## SMessageLogListing::CopyLogOutput

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 474 · function

```
FString SMessageLogListing::CopyLogOutput(bool bSelected,bool bClipboard) const
```

AST · строки 474–495

```
476 Объявляет — FString CombinedString;
478 Если ( bSelected )
481   Записывает в CombinedString значение GetSelectedMessagesAsString()
483 Иначе
486   Записывает в CombinedString значение GetAllMessagesAsString()
488 Если ( bClipboard )
491   Вызывает FPlatformApplicationMisc::ClipboardCopy( *CombinedString )
494 Возвращает CombinedString
```

<a id="sym-958630"></a>

## SMessageLogListing::GetCommandList

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 498 · function

```
const TSharedRef<const FUICommandList> SMessageLogListing::GetCommandList() const
```

AST · строки 498–501

```
500 Возвращает UICommandList
```

<a id="sym-958631"></a>

## SMessageLogListing::OnKeyDown

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 504 · function

```
FReply SMessageLogListing::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 504–507

```
506 Возвращает UICommandList->ProcessCommandBindings( InKeyEvent ) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-958632"></a>

## SMessageLogListing::GetFilterMenuVisibility

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 510 · function

```
EVisibility SMessageLogListing::GetFilterMenuVisibility()
```

AST · строки 510–518

```
512 Если ( MessageLogListingViewModel->GetShowFilters() )
514   Возвращает EVisibility::Visible
517 Возвращает EVisibility::Hidden
```

<a id="sym-958633"></a>

## SMessageLogListing::MakeShowWidget

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 521 · function

```
TSharedRef<ITableRow> SMessageLogListing::MakeShowWidget(TSharedRef<FMessageFilter> Selection,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 521–550

```
523 Возвращает SNew(STableRow< TSharedRef<FMessageFilter> >, OwnerTable) [ SNew(SCheckBox) .IsChecked(Selection, &FMessageFilter::OnGetDisplayCheckState) .OnCheckStateChanged(Selection, &FMessageFilter::OnDisplayCheckStateChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .Image(Selection->GetIcon().GetIcon()) ] ] +SHorizontalBox::Slot().AutoWidth() [ SNew(STextBlock) .Text(Selection->GetName()) ] ] ]
```

<a id="sym-958634"></a>

## SMessageLogListing::OnGetFilterMenuContent

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 553 · function

```
TSharedRef<SWidget> SMessageLogListing::OnGetFilterMenuContent()
```

AST · строки 553–559

```
555 Возвращает SNew( SListView< TSharedRef<FMessageFilter> >) .ListItemsSource(&MessageLogListingViewModel->GetMessageFilters()) .OnGenerateRow(this, &SMessageLogListing::MakeShowWidget)
```

<a id="sym-958635"></a>

## SMessageLogListing::OnGetPageMenuLabel

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 562 · function

```
FText SMessageLogListing::OnGetPageMenuLabel() const
```

AST · строки 562–572

```
564 Если (MessageLogListingViewModel->GetPageCount() > 1)
566   Возвращает MessageLogListingViewModel->GetPageTitle(MessageLogListingViewModel->GetCurrentPageIndex())
568 Иначе
570   Возвращает LOCTEXT("PageMenuLabel", "PAGE")
```

<a id="sym-958636"></a>

## SMessageLogListing::OnGetPageMenuContent

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 575 · function

```
TSharedRef<SWidget> SMessageLogListing::OnGetPageMenuContent() const
```

AST · строки 575–595

```
577 Если (MessageLogListingViewModel->GetPageCount() > 1)
579   Объявляет — FMenuBuilder MenuBuilder(true, NULL);
580   Цикл — for(uint32 PageIndex = 0; PageIndex < MessageLogListingViewModel->GetPageCount(); PageIndex++)
582     Объявляет — FFormatNamedArguments Arguments;
583     Вызывает Arguments.Add(TEXT("PageName"), MessageLogListingViewModel->GetPageTitle(PageIndex))
584     Вызывает MenuBuilder.AddMenuEntry( MessageLogListingViewModel->GetPageTitle(PageIndex), FText::Format(LOCTEXT("PageMenuEntry_Tooltip", "View page: {PageName}"), Arguments), FSlateIcon(), FExecuteAction::CreateSP(const_cast<SMessageLogListing*>(this), &SMessageLogListing::OnPageSelected, PageIndex))
591   Возвращает MenuBuilder.MakeWidget()
594 Возвращает SNullWidget::NullWidget
```

<a id="sym-958637"></a>

## SMessageLogListing::OnPageSelected

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 598 · function

```
void SMessageLogListing::OnPageSelected(uint32 PageIndex)
```

Передаёт управление MessageLogListingViewModel->SetCurrentPageIndex с аргументами PageIndex. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает MessageLogListingViewModel->SetCurrentPageIndex(PageIndex)
```

<a id="sym-958638"></a>

## SMessageLogListing::IsPageWidgetEnabled

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 604 · function

```
bool SMessageLogListing::IsPageWidgetEnabled() const
```

AST · строки 604–607

```
606 Возвращает MessageLogListingViewModel->GetPageCount() > 1
```

<a id="sym-958639"></a>

## SMessageLogListing::GetPageWidgetVisibility

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 610 · function

```
EVisibility SMessageLogListing::GetPageWidgetVisibility() const
```

AST · строки 610–620

```
612 Если (MessageLogListingViewModel->GetShowPages())
614   Возвращает EVisibility::Visible
616 Иначе
618   Возвращает EVisibility::Collapsed
```

<a id="sym-958640"></a>

## SMessageLogListing::IsClearWidgetEnabled

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 623 · function

```
bool SMessageLogListing::IsClearWidgetEnabled() const
```

AST · строки 623–626

```
625 Возвращает MessageLogListingViewModel->NumMessages() > 0
```

<a id="sym-958641"></a>

## SMessageLogListing::GetClearWidgetVisibility

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 629 · function

```
EVisibility SMessageLogListing::GetClearWidgetVisibility() const
```

AST · строки 629–639

```
631 Если (MessageLogListingViewModel->GetAllowClear())
633   Возвращает EVisibility::Visible
635 Иначе
637   Возвращает EVisibility::Collapsed
```

<a id="sym-958642"></a>

## SMessageLogListing::OnClear

Source/Developer/MessageLog/Private/UserInterface/SMessageLogListing.cpp, строка 642 · function

```
FReply SMessageLogListing::OnClear()
```

AST · строки 642–646

```
644 Вызывает MessageLogListingViewModel->ClearMessages()
645 Возвращает FReply::Handled()
```

<a id="sym-958643"></a>

## SMessageLogMessageListRow::CreateHyperlink

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 24 · function

```
TSharedRef<SWidget> SMessageLogMessageListRow::CreateHyperlink(const TSharedRef<IMessageToken> & InMessageToken,const FText & InToolTip)
```

AST · строки 24–31

```
26 Возвращает SNew(SHyperlink) .Text(InMessageToken->ToText()) .ToolTipText(InToolTip) .TextStyle(FAppStyle::Get(), "MessageLog") .OnNavigate(this, &SMessageLogMessageListRow::HandleHyperlinkNavigate, InMessageToken)
```

<a id="sym-958644"></a>

## SMessageLogMessageListRow::Construct

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 33 · function

```
void SMessageLogMessageListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 33–48

```
35 Записывает в this->OnTokenClicked значение InArgs._OnTokenClicked
36 Записывает в this->OnMessageDoubleClicked значение InArgs._OnMessageDoubleClicked
38 Записывает в Message значение InArgs._Message.Get()
40 Вызывает STableRow<TSharedPtr<FTokenizedMessage>>::Construct( STableRow<TSharedPtr<FTokenizedMessage>>::FArguments() .Content() [ GenerateWidget() ], InOwnerTableView )
```

<a id="sym-958645"></a>

## SMessageLogMessageListRow::GenerateWidget

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 50 · function

```
TSharedRef<SWidget> SMessageLogMessageListRow::GenerateWidget()
```

AST · строки 50–174

```
53 Объявляет — const TArray<TSharedRef<IMessageToken>>& MessageTokens = Message->GetMessageTokens();
56 Объявляет — TSharedRef<SHorizontalBox> MessageBox = SNew(SHorizontalBox);
57 Объявляет — TSharedRef<SHorizontalBox> LinkBox = SNew(SHorizontalBox);
58 Объявляет — TSharedRef<SVerticalBox> FixBox = SNew(SVerticalBox);
59 Объявляет — FName SeverityImageName = NAME_None;
60 Объявляет — bool HasLinks = false;
61 Объявляет — bool bHasFixes = false;
64 Цикл — for (auto TokenIt = MessageTokens.CreateConstIterator(); TokenIt; ++TokenIt)
66   Объявляет — const TSharedRef<IMessageToken>& Token = *TokenIt;
68   Выбор ветви — switch (Token->GetType())
70     Ветка EMessageToken::Severity
72       Если (SeverityImageName == NAME_None)
74         Объявляет — const TSharedRef<FSeverityToken> SeverityToken = StaticCastSharedRef<FSeverityToken>(Token);
75         Записывает в SeverityImageName значение FTokenizedMessage::GetSeverityIconName(SeverityToken->GetSeverity())
78       Выходит из ближайшего цикла или switch — break;
80     Ветка EMessageToken::Documentation
81     Ветка EMessageToken::Tutorial
83       Вызывает CreateMessage(LinkBox, Token, 10.0f)
84       Записывает в HasLinks значение true
86       Выходит из ближайшего цикла или switch — break;
88     Ветка EMessageToken::Fix
90       Объявляет — TSharedRef<SHorizontalBox> RowWrapper = SNew(SHorizontalBox);
91       Вызывает CreateMessage(RowWrapper, Token, 2.0f)
92       Операция — FixBox->AddSlot() .AutoHeight() .Padding(24.0f, 0.0f, 0.0f, 0.0f) [ RowWrapper ]
98       Записывает в bHasFixes значение true
100       Выходит из ближайшего цикла или switch — break;
102     Ветка default
103       Вызывает CreateMessage(MessageBox, Token, 2.0f)
104       Выходит из ближайшего цикла или switch — break;
108 Объявляет — TSharedRef<SHorizontalBox> FullMessageBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SBox) .Padding((Message->GetIndentationLevel() * 20.f) + 2.f, 2.f, 2.f, 2.f) [ (SeverityImageName == NAME_None) ? SNullWidget::NullWidget : static_cast<TSharedRef<SWidget>>( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(SeverityImageName)) ]) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ MessageBox ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(1.0f) [ !HasLinks ? SNullWidget::NullWidget : static_cast<TSharedRef<SWidget>>(SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0.0f, 1.0f, 10.0f, 1.0f)) [ LinkBox ]) ];
155 Если (bHasFixes)
157   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ FullMessageBox ] + SVerticalBox::Slot() .AutoHeight() [ FixBox ]
169 Иначе
171   Возвращает FullMessageBox
```

<a id="sym-958646"></a>

## SMessageLogMessageListRow::CreateMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 176 · function

```
void SMessageLogMessageListRow::CreateMessage(const TSharedRef<SHorizontalBox> & InHorzBox,const TSharedRef<IMessageToken> & InMessageToken,float Padding)
```

AST · строки 176–520

```
178 Объявляет — TSharedPtr<SWidget> RowContent;
179 Объявляет — FName IconBrushName;
181 Объявляет — TAttribute<EVisibility> TokenContentVisbility;
183 Выбор ветви — switch (InMessageToken->GetType())
185   Ветка EMessageToken::Image
187     Объявляет — const TSharedRef<FImageToken> ImageToken = StaticCastSharedRef<FImageToken>(InMessageToken);
189     Если (ImageToken->GetImageName() != NAME_None)
191       Если (InMessageToken->GetOnMessageTokenActivated().IsBound())
193         Записывает в RowContent значение SNew(SButton) .OnClicked(this, &SMessageLogMessageListRow::HandleTokenButtonClicked, InMessageToken) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(ImageToken->GetImageName())) ]
201       Иначе
203         Записывает в RowContent значение SNew(SImage) .Image(FAppStyle::Get().GetBrush(ImageToken->GetImageName()))
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EMessageToken::AssetData
212     Объявляет — const TSharedRef<FAssetDataToken> AssetDataToken = StaticCastSharedRef<FAssetDataToken>(InMessageToken);
214     Записывает в IconBrushName значение FName("Icons.Search")
215     Записывает в RowContent значение CreateHyperlink(InMessageToken, FAssetDataToken::DefaultOnGetAssetDisplayName().IsBound() ? FAssetDataToken::DefaultOnGetAssetDisplayName().Execute(AssetDataToken->GetAssetData(), true) : InMessageToken->ToText())
219     Выходит из ближайшего цикла или switch — break;
220   Ветка EMessageToken::Object
222     Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(InMessageToken);
224     Записывает в IconBrushName значение FName("Icons.Search")
226     Объявляет — UObject* Object = nullptr;
230     Если (UObjectToken->GetObject().IsValid())
232       Если (!UObjectToken->ToText().ToString().Equals(UObjectToken->GetObject().Get()->GetName()))
234         Записывает в Object значение FindObject<UObject>(nullptr, *UObjectToken->GetOriginalObjectPathName())
236       Иначе
238         Записывает в Object значение const_cast<UObject*>(UObjectToken->GetObject().Get())
241     Иначе
244       Записывает в Object значение FindObject<UObject>(nullptr, *UObjectToken->GetOriginalObjectPathName())
247     Записывает в RowContent значение CreateHyperlink(InMessageToken, FUObjectToken::DefaultOnGetObjectDisplayName().IsBound() ? FUObjectToken::DefaultOnGetObjectDisplayName().Execute(Object, true) : UObjectToken->ToText())
251     Выходит из ближайшего цикла или switch — break;
253   Ветка EMessageToken::URL
255     Объявляет — const TSharedRef<FURLToken> URLToken = StaticCastSharedRef<FURLToken>(InMessageToken);
257     Записывает в IconBrushName значение FName("MessageLog.Url")
258     Записывает в RowContent значение CreateHyperlink(InMessageToken, FText::FromString(URLToken->GetURL()))
260     Выходит из ближайшего цикла или switch — break;
261   Ветка EMessageToken::EdGraph
263     Записывает в IconBrushName значение FName("Icons.Search")
264     Записывает в RowContent значение CreateHyperlink(InMessageToken, InMessageToken->ToText())
266     Выходит из ближайшего цикла или switch — break;
267   Ветка EMessageToken::Action
269     Объявляет — const TSharedRef<FActionToken> ActionToken = StaticCastSharedRef<FActionToken>(InMessageToken);
271     Записывает в IconBrushName значение FName("MessageLog.Action")
272     Записывает в RowContent значение SNew(SHyperlink) .Text(InMessageToken->ToText()) .ToolTipText(ActionToken->GetActionDescription()) .TextStyle(FAppStyle::Get(), "MessageLog") .IsEnabled_Raw(this, &SMessageLogMessageListRow::GetActionLinkEnable, ActionToken) .OnNavigate(this, &SMessageLogMessageListRow::HandleActionHyperlinkNavigate, ActionToken)
279     Записывает в TokenContentVisbility значение TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateRaw(this, &SMessageLogMessageListRow::GetActionLinkVisibility, ActionToken))
281     Выходит из ближайшего цикла или switch — break;
283   Ветка EMessageToken::AssetName
285     Объявляет — const TSharedRef<FAssetNameToken> AssetNameToken = StaticCastSharedRef<FAssetNameToken>(InMessageToken);
287     Записывает в IconBrushName значение FName("Icons.Search")
288     Записывает в RowContent значение CreateHyperlink(InMessageToken, AssetNameToken->ToText())
290     Выходит из ближайшего цикла или switch — break;
292   Ветка EMessageToken::DynamicText
294     Объявляет — const TSharedRef<FDynamicTextToken> TextToken = StaticCastSharedRef<FDynamicTextToken>(InMessageToken);
295     Записывает в RowContent значение SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(TextToken->GetTextAttribute())
299     Выходит из ближайшего цикла или switch — break;
301   Ветка EMessageToken::Text
303     Если (InMessageToken->GetOnMessageTokenActivated().IsBound())
305       Записывает в RowContent значение CreateHyperlink(InMessageToken, InMessageToken->ToText())
307     Иначе
309       Объявляет — FString MessageString = InMessageToken->ToText().ToString();
310       Объявляет — const TSharedRef<FTextToken> TextToken = StaticCastSharedRef<FTextToken>(InMessageToken);
314       Объявляет — FRegexPattern FileAndLinePattern(TEXT("^((?:[\\w]\\:|\\\\)(?:(?:\\\\[A-Za-z_\\-\\s0-9\\.]+)+)\\.(?:cpp|h))\\((\\d+)\\)"));
315       Если (!TextToken->IsSourceLinkOnLeft())
317         Записывает в FileAndLinePattern значение FRegexPattern(TEXT("((?:[\\w]\\:|\\\\)(?:(?:\\\\[A-Za-z_\\-\\s0-9\\.]+)+)\\.(?:cpp|h))\\((\\d+)\\)$"))
320       Объявляет — FRegexMatcher FileAndLineRegexMatcher(FileAndLinePattern, MessageString);
322       Объявляет — TSharedRef<SWidget> SourceLink = SNullWidget::NullWidget;
324       Если ( FileAndLineRegexMatcher.FindNext() )
326         Объявляет — FString FileName = FileAndLineRegexMatcher.GetCaptureGroup(1);
327         Объявляет — int32 LineNumber = FCString::Atoi(*FileAndLineRegexMatcher.GetCaptureGroup(2));
330         Если (TextToken->IsSourceLinkOnLeft())
332           Вызывает MessageString.RightChopInline(FileAndLineRegexMatcher.GetMatchEnding(), EAllowShrinking::No)
334         Иначе
336           Вызывает MessageString.LeftChopInline(FileAndLineRegexMatcher.GetCaptureGroup(0).Len(), EAllowShrinking::No)
339         Записывает в SourceLink значение SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .TextStyle(FAppStyle::Get(), "MessageLog") .OnNavigate_Lambda([=] { FSlateApplication::Get().GotoLineInSource(FileName, LineNumber); }) .Text(FText::FromString(FileAndLineRegexMatcher.GetCaptureGroup(0)))
346       Если (TextToken->IsSourceLinkOnLeft())
348         Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0) [ SourceLink ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 4.f)) [ SNew(STextBlock) .Text(FText::FromString(MessageString)) .ColorAndOpacity(FSlateColor::UseForeground()) .TextStyle(FAppStyle::Get(), "MessageLog") ]
365       Иначе
367         Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 4.f)) [ SNew(STextBlock) .Text(FText::FromString(MessageString)) .ColorAndOpacity(FSlateColor::UseForeground()) .TextStyle(FAppStyle::Get(), "MessageLog") ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0) [ SourceLink ]
387     Выходит из ближайшего цикла или switch — break;
389   Ветка препроцессора — #if WITH_EDITOR
390     Ветка EMessageToken::Documentation
392       Объявляет — const TSharedRef<FDocumentationToken> DocumentationToken = StaticCastSharedRef<FDocumentationToken>(InMessageToken);
394       Записывает в IconBrushName значение FName("MessageLog.Docs")
395       Записывает в RowContent значение SNew(SHyperlink) .Text(LOCTEXT("DocsLabel", "Docs")) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("DocumentationTokenToolTip", "Click to open documentation"), NULL, DocumentationToken->GetPreviewExcerptLink(), DocumentationToken->GetPreviewExcerptName()) ) .TextStyle(FAppStyle::Get(), "MessageLog") .OnNavigate(this, &SMessageLogMessageListRow::HandleDocsHyperlinkNavigate, DocumentationToken->GetDocumentationLink())
406       Выходит из ближайшего цикла или switch — break;
408     Ветка EMessageToken::Tutorial
410       Объявляет — const TSharedRef<FTutorialToken> TutorialToken = StaticCastSharedRef<FTutorialToken>(InMessageToken);
412       Записывает в IconBrushName значение FName("MessageLog.Tutorial")
413       Записывает в RowContent значение SNew(SHyperlink) .Text(LOCTEXT("TutorialLabel", "Tutorial")) .ToolTipText(LOCTEXT("TutorialTokenToolTip", "Click to open tutorial")) .TextStyle(FAppStyle::Get(), "MessageLog") .OnNavigate(this, &SMessageLogMessageListRow::HandleTutorialHyperlinkNavigate, TutorialToken->GetTutorialAssetName())
419       Выходит из ближайшего цикла или switch — break;
422   Ветка EMessageToken::Actor
424     Объявляет — const TSharedRef<FActorToken> ActorToken = StaticCastSharedRef<FActorToken>(InMessageToken);
426     Записывает в IconBrushName значение FName("Icons.Search")
427     Записывает в RowContent значение CreateHyperlink(InMessageToken, ActorToken->ToText())
429     Выходит из ближайшего цикла или switch — break;
431   Ветка EMessageToken::Fix
433     Объявляет — TSharedRef<FFixToken> FixToken = StaticCastSharedRef<FFixToken>(InMessageToken);
435     Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 4.0f, 2.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([FixToken] { switch (FixToken->GetFixer()->GetApplicability(FixToken->GetFixIndex())) { case EFixApplicability::CanBeApplied: return FAppStyle::Get().GetBrush("MessageLog.Fix"); case EFixApplicability::Applied: return FAppStyle::Get().GetBrush("Icons.Check"); default: return FAppStyle::Get().GetBrush("Icons.BulletPoint16"); } }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(InMessageToken->ToText()) .TextStyle(FAppStyle::Get(), "MessageLog") .IsEnabled_Lambda( [FixToken] { return FixToken->GetFixer()->GetApplicability(FixToken->GetFixIndex()) == EFixApplicability::CanBeApplied; } ) .OnNavigate(FSimpleDelegate::CreateSPLambda( AsShared(), [this, FixToken] { FFixResult Result = FixToken->GetFixer()->ApplyFix(FixToken->GetFixIndex()); FNotificationInfo NotificationInfo( Result.bIsSuccess ? LOCTEXT("FixAppliedSuccessfully", "Fix applied successfully") : LOCTEXT("FailedToApplyFix", "Failed to apply fix") ); NotificationInfo.SubText = Result.Message; NotificationInfo.bUseThrobber = false; FSlateNotificationManager::Get() .AddNotification(NotificationInfo) ->SetCompletionState( Result.bIsSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail ); } )) ]
487     Выходит из ближайшего цикла или switch — break;
490 Если (RowContent.IsValid())
492   Операция — InHorzBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(Padding, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(TokenContentVisbility.IsBound() ? TokenContentVisbility : EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ (IconBrushName == NAME_None) ? SNullWidget::NullWidget : static_cast<TSharedRef<SWidget>>(SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(IconBrushName))) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ RowContent.ToSharedRef() ] ]
```

<a id="sym-958647"></a>

## SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0102

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 342 · function

```
SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0102
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [=]
342 Вызывает FSlateApplication::Get().GotoLineInSource(FileName, LineNumber)
```

<a id="sym-958648"></a>

## SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0202

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 444 · function

```
SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0202
```

Лямбда AST · строки 444–454

```
443 Захват лямбды — [FixToken]
445 Выбор ветви — switch (FixToken->GetFixer()->GetApplicability(FixToken->GetFixIndex()))
447   Ветка EFixApplicability::CanBeApplied
448     Возвращает FAppStyle::Get().GetBrush("MessageLog.Fix")
449   Ветка EFixApplicability::Applied
450     Возвращает FAppStyle::Get().GetBrush("Icons.Check")
451   Ветка default
452     Возвращает FAppStyle::Get().GetBrush("Icons.BulletPoint16")
```

<a id="sym-958649"></a>

## SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0302

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 465 · function

```
SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0302
```

Лямбда AST · строки 465–465

```
464 Захват лямбды — [FixToken]
465 Возвращает FixToken->GetFixer()->GetApplicability(FixToken->GetFixIndex()) == EFixApplicability::CanBeApplied
```

<a id="sym-958650"></a>

## SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0402

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.cpp, строка 470 · function

```
SMessageLogMessageListRow::CreateMessage::__anon6441ffdd0402
```

Лямбда AST · строки 470–483

```
469 Захват лямбды — [this, FixToken]
471 Объявляет — FFixResult Result = FixToken->GetFixer()->ApplyFix(FixToken->GetFixIndex());
472 Объявляет — FNotificationInfo NotificationInfo( Result.bIsSuccess ? LOCTEXT("FixAppliedSuccessfully", "Fix applied successfully") : LOCTEXT("FailedToApplyFix", "Failed to apply fix") );
476 Записывает в NotificationInfo.SubText значение Result.Message
477 Записывает в NotificationInfo.bUseThrobber значение false
478 Вызывает FSlateNotificationManager::Get() .AddNotification(NotificationInfo) ->SetCompletionState( Result.bIsSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail )
```

<a id="sym-958651"></a>

## SMessageLogMessageListRow::DECLARE_DELEGATE_TwoParams

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 29 · prototype

```
SMessageLogMessageListRow::DECLARE_DELEGATE_TwoParams(FOnTokenClicked,TSharedPtr<FTokenizedMessage>,const TSharedRef<class IMessageToken> &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTokenClicked,TSharedPtr<FTokenizedMessage>,const TSharedRef<class IMessageToken> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-958652"></a>

## SMessageLogMessageListRow::DECLARE_DELEGATE_OneParam

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 30 · prototype

```
SMessageLogMessageListRow::DECLARE_DELEGATE_OneParam(FOnMessageClicked,TSharedPtr<FTokenizedMessage>)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMessageClicked,TSharedPtr<FTokenizedMessage>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-958653"></a>

## SMessageLogMessageListRow::SLATE_BEGIN_ARGS

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 34 · function

```
SMessageLogMessageListRow::SLATE_BEGIN_ARGS(SMessageLogMessageListRow)
```

AST · строки 34–38

```
35 Инициализирует — : _Message() , _OnTokenClicked() , _OnMessageDoubleClicked()
38 Пустое тело функции.
```

<a id="sym-958654"></a>

## SMessageLogMessageListRow::SLATE_ATTRIBUTE

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 39 · prototype

```
SMessageLogMessageListRow::SLATE_ATTRIBUTE(TSharedPtr<FTokenizedMessage>,Message)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-958655"></a>

## SMessageLogMessageListRow::GenerateWidget

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 54 · prototype

```
TSharedRef<SWidget> SMessageLogMessageListRow::GenerateWidget()
```

[Разбор связанной реализации](symbols-0959.md#sym-958645)

Комментарий исходника

```
@return Widget for this log listing item
```

<a id="sym-958656"></a>

## SMessageLogMessageListRow::OnMouseButtonDoubleClick

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 56 · function

```
FReply SMessageLogMessageListRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 56–66

```
58 Объявляет — FReply HandledReply = STableRow<TSharedPtr<FTokenizedMessage>>::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent);
60 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
62   Вызывает OnMessageDoubleClicked.ExecuteIfBound(Message)
63   Записывает в HandledReply значение FReply::Handled()
65 Возвращает HandledReply
```

<a id="sym-958657"></a>

## SMessageLogMessageListRow::CreateHyperlink

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 70 · prototype

```
TSharedRef<SWidget> SMessageLogMessageListRow::CreateHyperlink(const TSharedRef<IMessageToken> & InMessageToken,const FText & InToolTip=FText ())
```

[Разбор связанной реализации](symbols-0959.md#sym-958643)

<a id="sym-958658"></a>

## SMessageLogMessageListRow::CreateMessage

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 72 · prototype

```
void SMessageLogMessageListRow::CreateMessage(const TSharedRef<SHorizontalBox> & InHorzBox,const TSharedRef<IMessageToken> & InMessageToken,float Padding)
```

[Разбор связанной реализации](symbols-0959.md#sym-958646)

<a id="sym-958659"></a>

## SMessageLogMessageListRow::GetActionLinkVisibility

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 76 · function

```
EVisibility SMessageLogMessageListRow::GetActionLinkVisibility(TSharedRef<FActionToken> ActionToken) const
```

AST · строки 76–79

```
78 Возвращает ActionToken->IsValidAction() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-958660"></a>

## SMessageLogMessageListRow::GetActionLinkEnable

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 81 · function

```
bool SMessageLogMessageListRow::GetActionLinkEnable(TSharedRef<FActionToken> ActionToken) const
```

Возвращает результат ActionToken->CanExecuteAction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ActionToken->CanExecuteAction()
```

<a id="sym-958661"></a>

## SMessageLogMessageListRow::HandleActionHyperlinkNavigate

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 86 · function

```
void SMessageLogMessageListRow::HandleActionHyperlinkNavigate(TSharedRef<FActionToken> ActionToken)
```

Передаёт управление ActionToken->ExecuteAction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает ActionToken->ExecuteAction()
```

<a id="sym-958662"></a>

## SMessageLogMessageListRow::HandleHyperlinkNavigate

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 91 · function

```
void SMessageLogMessageListRow::HandleHyperlinkNavigate(TSharedRef<IMessageToken> InMessageToken)
```

AST · строки 91–95

```
93 Вызывает InMessageToken->GetOnMessageTokenActivated().ExecuteIfBound(InMessageToken)
94 Вызывает OnTokenClicked.ExecuteIfBound(Message, InMessageToken)
```

<a id="sym-958663"></a>

## SMessageLogMessageListRow::HandleTokenButtonClicked

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 97 · function

```
FReply SMessageLogMessageListRow::HandleTokenButtonClicked(TSharedRef<IMessageToken> InMessageToken)
```

AST · строки 97–102

```
99 Вызывает InMessageToken->GetOnMessageTokenActivated().ExecuteIfBound(InMessageToken)
100 Вызывает OnTokenClicked.ExecuteIfBound(Message, InMessageToken)
101 Возвращает FReply::Handled()
```

<a id="sym-958664"></a>

## SMessageLogMessageListRow::HandleDocsHyperlinkNavigate

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 105 · function

```
void SMessageLogMessageListRow::HandleDocsHyperlinkNavigate(FString DocumentationLink)
```

AST · строки 105–108

```
107 Вызывает IDocumentation::Get()->Open(DocumentationLink, FDocumentationSourceInfo(TEXT("msg_log")))
```

<a id="sym-958665"></a>

## SMessageLogMessageListRow::HandleTutorialHyperlinkNavigate

Source/Developer/MessageLog/Private/UserInterface/SMessageLogMessageListRow.h, строка 110 · function

```
void SMessageLogMessageListRow::HandleTutorialHyperlinkNavigate(FString TutorialAssetName)
```

AST · строки 110–114

```
112 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
113 Вызывает MainFrameModule.BroadcastMainFrameRequestResource("Tutorial", TutorialAssetName)
```

<a id="sym-958666"></a>

## IMessageLogListing::ClearMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 26 · prototype

```
void IMessageLogListing::ClearMessages()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958667"></a>

## IMessageLogListing::GetSelectedMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 33 · prototype

```
const TArray<TSharedRef<class FTokenizedMessage>> & IMessageLogListing::GetSelectedMessages() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958668"></a>

## IMessageLogListing::SelectMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 40 · prototype

```
void IMessageLogListing::SelectMessages(const TArray<TSharedRef<class FTokenizedMessage>> & InSelectedMessages)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958669"></a>

## IMessageLogListing::GetFilteredMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 47 · prototype

```
const TArray<TSharedRef<class FTokenizedMessage>> & IMessageLogListing::GetFilteredMessages() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958670"></a>

## IMessageLogListing::SelectMessage

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 55 · prototype

```
void IMessageLogListing::SelectMessage(const TSharedRef<class FTokenizedMessage> & Message,bool bSelected)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958671"></a>

## IMessageLogListing::IsMessageSelected

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 63 · prototype

```
bool IMessageLogListing::IsMessageSelected(const TSharedRef<class FTokenizedMessage> & Message) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958672"></a>

## IMessageLogListing::ClearSelectedMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 66 · prototype

```
void IMessageLogListing::ClearSelectedMessages()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958673"></a>

## IMessageLogListing::InvertSelectedMessages

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 69 · prototype

```
void IMessageLogListing::InvertSelectedMessages()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958674"></a>

## IMessageLogListing::GetSelectedMessagesAsString

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 76 · prototype

```
FString IMessageLogListing::GetSelectedMessagesAsString() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958675"></a>

## IMessageLogListing::GetAllMessagesAsString

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 83 · prototype

```
FString IMessageLogListing::GetAllMessagesAsString() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958676"></a>

## IMessageLogListing::GetName

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 90 · prototype

```
const FName & IMessageLogListing::GetName() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958677"></a>

## IMessageLogListing::SetLabel

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 97 · prototype

```
void IMessageLogListing::SetLabel(const FText & InLogLabel)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958678"></a>

## IMessageLogListing::GetLabel

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 104 · prototype

```
const FText & IMessageLogListing::GetLabel() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958679"></a>

## IMessageLogListing::GetMessageFilters

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 111 · prototype

```
const TArray<TSharedRef<class FMessageFilter>> & IMessageLogListing::GetMessageFilters() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958680"></a>

## IMessageLogListing::ExecuteToken

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 118 · prototype

```
void IMessageLogListing::ExecuteToken(const TSharedRef<class IMessageToken> & Token) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958681"></a>

## IMessageLogListing::DECLARE_EVENT_OneParam

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 121 · prototype

```
IMessageLogListing::DECLARE_EVENT_OneParam(IMessageLogListing,IMessageTokenClickedEvent,const TSharedRef<class IMessageToken> &)
```

Явное объявление · строки 121–121

```
Объявляет событие. Аргументы объявления — (IMessageLogListing,IMessageTokenClickedEvent,const TSharedRef<class IMessageToken> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-958682"></a>

## IMessageLogListing::OnMessageTokenClicked

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 122 · prototype

```
IMessageTokenClickedEvent & IMessageLogListing::OnMessageTokenClicked()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958683"></a>

## IMessageLogListing::DECLARE_EVENT

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 125 · prototype

```
IMessageLogListing::DECLARE_EVENT(IMessageLogListing,FChangedEvent)
```

Явное объявление · строки 125–125

```
Объявляет событие. Аргументы объявления — (IMessageLogListing,FChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-958684"></a>

## IMessageLogListing::DECLARE_EVENT

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 129 · prototype

```
IMessageLogListing::DECLARE_EVENT(IMessageLogListing,FOnSelectionChangedEvent)
```

Явное объявление · строки 129–129

```
Объявляет событие. Аргументы объявления — (IMessageLogListing,FOnSelectionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-958685"></a>

## IMessageLogListing::DECLARE_EVENT

Source/Developer/MessageLog/Public/IMessageLogListing.h, строка 133 · prototype

```
IMessageLogListing::DECLARE_EVENT(IMessageLogListing,FOnPageSelectionChangedEvent)
```

Явное объявление · строки 133–133

```
Объявляет событие. Аргументы объявления — (IMessageLogListing,FOnPageSelectionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-958686"></a>

## FMessageLogInitializationOptions::FMessageLogInitializationOptions

Source/Developer/MessageLog/Public/MessageLogInitializationOptions.h, строка 12 · function

```
FMessageLogInitializationOptions::FMessageLogInitializationOptions()
```

AST · строки 12–20

```
13 Инициализирует — : bShowFilters(true) , bShowPages(false) , bAllowClear(true) , bDiscardDuplicates(false) , MaxPageCount(20) , bShowInLogWindow(true) , bScrollToBottom(false)
20 Пустое тело функции.
```

<a id="sym-958687"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanShowMessageLog)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanShowMessageLog). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-958688"></a>

## FMessageLogModule::FMessageLogModule

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 17 · prototype

```
FMessageLogModule::FMessageLogModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958439)

<a id="sym-958689"></a>

## FMessageLogModule::StartupModule

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 20 · prototype

```
void FMessageLogModule::StartupModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958440)

Комментарий исходника

```
Begin IModuleInterface interface
```

<a id="sym-958690"></a>

## FMessageLogModule::ShutdownModule

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 21 · prototype

```
void FMessageLogModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0959.md#sym-958442)

<a id="sym-958691"></a>

## FMessageLogModule::RegisterLogListing

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 33 · prototype

```
void FMessageLogModule::RegisterLogListing(const FName & LogName,const FText & LogLabel,const FMessageLogInitializationOptions & InitializationOptions=FMessageLogInitializationOptions ())
```

[Разбор связанной реализации](symbols-0959.md#sym-958444)

Комментарий исходника

```
Registers a log listing with the message log widget. This log is displayed in the global Message Log window by default, but this can be disabled in InitializationOptions.
It is not necessary to call this function before outputting to a log via AddMessage etc. This call simply
registers a UI to view the log data.

@param	LogName					The name of the log to register
@param	LogLabel				The label to display for the log
@param	InitializationOptions	Initialization options for this message log
```

<a id="sym-958692"></a>

## FMessageLogModule::UnregisterLogListing

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 41 · prototype

```
bool FMessageLogModule::UnregisterLogListing(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958445)

Комментарий исходника

```
Unregisters a log listing with the message log widget.

@param	LogName		The name of the log to unregister.
@returns true if successful.
```

<a id="sym-958693"></a>

## FMessageLogModule::IsRegisteredLogListing

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 49 · prototype

```
bool FMessageLogModule::IsRegisteredLogListing(const FName & LogName) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958446)

Комментарий исходника

```
Checks to see if a log listing is already registered with the system 

@param	LogName		The name of the log to check.
@returns true if the log listing is already registered.
```

<a id="sym-958694"></a>

## FMessageLogModule::GetLogListing

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 57 · prototype

```
TSharedRef<class IMessageLogListing> FMessageLogModule::GetLogListing(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958443)

Комментарий исходника

```
Get a message log listing registered with the message log. If it does not exist it will created.

@param	LogName		The name of the log to retrieve
@returns the log listing.
```

<a id="sym-958695"></a>

## FMessageLogModule::OpenMessageLog

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 64 · prototype

```
void FMessageLogModule::OpenMessageLog(const FName & LogName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958449)

Комментарий исходника

```
Opens up the message log to a certain log listing 

@param	LogName		The name of the log to open
```

<a id="sym-958696"></a>

## FMessageLogModule::CreateLogListing

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 73 · prototype

```
TSharedRef<class IMessageLogListing> FMessageLogModule::CreateLogListing(const FName & InLogName,const FMessageLogInitializationOptions & InitializationOptions=FMessageLogInitializationOptions ())
```

[Разбор связанной реализации](symbols-0959.md#sym-958447)

Комментарий исходника

```
Creates a new log listing for use outside of the global MessageLog window.

@param	LogName					The name of the log to create
@param	InitializationOptions	Initialization options for this message log
@returns a new log listing.
```

<a id="sym-958697"></a>

## FMessageLogModule::CreateLogListingWidget

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 81 · prototype

```
TSharedRef<class SWidget> FMessageLogModule::CreateLogListingWidget(const TSharedRef<class IMessageLogListing> & InMessageLogListing)
```

[Разбор связанной реализации](symbols-0959.md#sym-958448)

Комментарий исходника

```
Creates a log listing widget to view data from the passed-in listing.

@param	InMessageLogListing	The log listing created via CreateLogListing().
@returns the log listing widget.
```

<a id="sym-958698"></a>

## FMessageLogModule::EnableMessageLogDisplay

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 86 · prototype

```
void FMessageLogModule::EnableMessageLogDisplay(bool bInCanDisplayMessageLog)
```

[Разбор связанной реализации](symbols-0959.md#sym-958450)

Комментарий исходника

```
Setting this to true will allow the message log to be displayed when OpenMessageLog is called.
```

<a id="sym-958699"></a>

## FMessageLogModule::RegisterMessageLogSpawner

Source/Developer/MessageLog/Public/MessageLogModule.h, строка 92 · prototype

```
void FMessageLogModule::RegisterMessageLogSpawner(const TSharedRef<FWorkspaceItem> & InGroup)
```

[Разбор связанной реализации](symbols-0959.md#sym-958451)

Комментарий исходника

```
Registers the Message Log spawner.
@param InGroup The Workspace group used to register the MessageLogSpawner.
```

<a id="sym-958700"></a>

## FMessageLogListingModel::FPage::FPage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 20 · function

```
FMessageLogListingModel::FPage::FPage(const FText & InTitle)
```

AST · строки 20–23

```
21 Инициализирует — : Title( InTitle )
22 Пустое тело функции.
```

<a id="sym-958701"></a>

## FMessageLogListingModel::~FMessageLogListingModel

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 36 · prototype

```
FMessageLogListingModel::~FMessageLogListingModel()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-958702"></a>

## FMessageLogListingModel::Create

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 43 · function

```
TSharedRef<FMessageLogListingModel> FMessageLogListingModel::Create(const FName & InLogName)
```

AST · строки 43–47

```
45 Объявляет — TSharedRef< FMessageLogListingModel > NewLogListing( new FMessageLogListingModel( InLogName ) );
46 Возвращает NewLogListing
```

<a id="sym-958703"></a>

## FMessageLogListingModel::DECLARE_EVENT

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 50 · function

```
FMessageLogListingModel::DECLARE_EVENT(FMessageLogListingModel,FChangedEvent)
```

Границы Ctags · строки 50–51

```
51 Возвращает ChangedEvent
```

<a id="sym-958704"></a>

## FMessageLogListingModel::GetName

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 54 · function

```
const FName & FMessageLogListingModel::GetName() const
```

Границы Ctags · строки 54–54

```
54 Возвращает LogName
```

<a id="sym-958705"></a>

## FMessageLogListingModel::GetMessageAtIndex

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 57 · prototype

```
UE_API const TSharedPtr<FTokenizedMessage> FMessageLogListingModel::GetMessageAtIndex(const uint32 PageIndex,const int32 MessageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958454)

Комментарий исходника

```
Returns the message at the specified index
```

<a id="sym-958706"></a>

## FMessageLogListingModel::GetAllMessagesAsString

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 60 · prototype

```
UE_API FString FMessageLogListingModel::GetAllMessagesAsString(const uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958455)

Комментарий исходника

```
Gets all messages as a string
```

<a id="sym-958707"></a>

## FMessageLogListingModel::GetMessageIterator

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 63 · prototype

```
UE_API MessageContainer::TConstIterator FMessageLogListingModel::GetMessageIterator(uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958453)

Комментарий исходника

```
Obtains a const iterator to the message data structure
```

<a id="sym-958708"></a>

## FMessageLogListingModel::ReplaceMessage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 66 · prototype

```
UE_API int32 FMessageLogListingModel::ReplaceMessage(const TSharedRef<FTokenizedMessage> & NewMessage,const uint32 PageIndex,const int32 MessageIndex)
```

Комментарий исходника

```
Replaces the message at the given index
```

<a id="sym-958709"></a>

## FMessageLogListingModel::AddMessage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 69 · prototype

```
UE_API void FMessageLogListingModel::AddMessage(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog=true,bool bDiscardDuplicates=false)
```

[Разбор связанной реализации](symbols-0959.md#sym-958457)

Комментарий исходника

```
Appends a message
```

<a id="sym-958710"></a>

## FMessageLogListingModel::AddMessages

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 72 · prototype

```
UE_API void FMessageLogListingModel::AddMessages(const TArray<TSharedRef<FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog=true,bool bDiscardDuplicates=false)
```

[Разбор связанной реализации](symbols-0959.md#sym-958458)

Комментарий исходника

```
Appends multiple messages
```

<a id="sym-958711"></a>

## FMessageLogListingModel::ClearMessages

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 75 · prototype

```
UE_API void FMessageLogListingModel::ClearMessages()
```

[Разбор связанной реализации](symbols-0959.md#sym-958459)

Комментарий исходника

```
Clears all messages
```

<a id="sym-958712"></a>

## FMessageLogListingModel::NewPage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 84 · prototype

```
UE_API void FMessageLogListingModel::NewPage(const FText & InTitle,uint32 InMaxPages)
```

[Разбор связанной реализации](symbols-0959.md#sym-958460)

Комментарий исходника

```
Add a new page. Old pages are only kept around if they contain messages, so if the current
page is empty, this call does nothing.
@param	InTitle		The title that will be displayed for this page.
@param	InMaxPages	The maximum number of pages we keep around. If the count is exceeded, 
					we discard the oldest page.
```

<a id="sym-958713"></a>

## FMessageLogListingModel::SetCurrentPage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 93 · prototype

```
UE_API bool FMessageLogListingModel::SetCurrentPage(const FText & InTitle,uint32 InMaxPages)
```

[Разбор связанной реализации](symbols-0959.md#sym-958461)

Комментарий исходника

```
Sets the current page to the one specified by the title. If the page does not exist, creates a new page.
@param	InTitle		The title of the page to search for, or create
@param	InMaxPages	The maximum number of pages we keep around. If the count is exceeded, 
					we discard the oldest page.
@returns true if the page has changed (either switched or created a new one).
```

<a id="sym-958714"></a>

## FMessageLogListingModel::SetCurrentPage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 103 · prototype

```
UE_API bool FMessageLogListingModel::SetCurrentPage(const uint32 InOldPageIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958462)

Комментарий исходника

```
Sets the current page to the one specified by the index. If the page does not exist, creates a new page.
The page will move to index 0.
@param	InTitle		The title of the page to search for, or create
@param	InMaxPages	The maximum number of pages we keep around. If the count is exceeded, 
					we discard the oldest page.
@returns true if the page has changed (either switched or created a new one).
```

<a id="sym-958715"></a>

## FMessageLogListingModel::NumPages

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 106 · prototype

```
UE_API uint32 FMessageLogListingModel::NumPages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958463)

Комментарий исходника

```
Get the number of pages contained in this log
```

<a id="sym-958716"></a>

## FMessageLogListingModel::NumMessages

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 109 · prototype

```
UE_API uint32 FMessageLogListingModel::NumMessages(uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958464)

Комментарий исходника

```
Get the number of messages on the passed-in page
```

<a id="sym-958717"></a>

## FMessageLogListingModel::GetPageTitle

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 115 · prototype

```
UE_API const FText & FMessageLogListingModel::GetPageTitle(const uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958467)

Комментарий исходника

```
Get the title of the page at the specified index
@param	PageIndex	The index of the page
```

<a id="sym-958718"></a>

## FMessageLogListingModel::AreMessagesEqual

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 118 · prototype

```
UE_API bool FMessageLogListingModel::AreMessagesEqual(const TSharedRef<FTokenizedMessage> & Message0,const TSharedRef<FTokenizedMessage> & Message1)
```

[Разбор связанной реализации](symbols-0959.md#sym-958469)

Комментарий исходника

```
Helper function for RemoveDuplicates(), exposed so the ViewModel can use it too
```

<a id="sym-958719"></a>

## FMessageLogListingModel::RemoveDuplicates

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 121 · prototype

```
UE_API void FMessageLogListingModel::RemoveDuplicates(uint32 PageIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958473)

Комментарий исходника

```
Remove any messages that are duplicates of one another - O(n)
```

<a id="sym-958720"></a>

## FMessageLogListingModel::Notify

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 126 · function

```
void FMessageLogListingModel::Notify()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-958721"></a>

## FMessageLogListingModel::CurrentPage

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 129 · prototype

```
UE_API FPage & FMessageLogListingModel::CurrentPage() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958465)

Комментарий исходника

```
Access the current page (we only add messages to this page
```

<a id="sym-958722"></a>

## FMessageLogListingModel::PageAtIndex

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 132 · prototype

```
UE_API FPage * FMessageLogListingModel::PageAtIndex(const uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958466)

Комментарий исходника

```
Get a page by index - uses cache to speed up linked list access
```

<a id="sym-958723"></a>

## FMessageLogListingModel::CreateNewPageIfRequired

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 135 · prototype

```
UE_API void FMessageLogListingModel::CreateNewPageIfRequired()
```

[Разбор связанной реализации](symbols-0959.md#sym-958468)

Комментарий исходника

```
Create a new page if we have one pending
```

<a id="sym-958724"></a>

## FMessageLogListingModel::FMessageLogListingModel

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 143 · function

```
FMessageLogListingModel::FMessageLogListingModel(const FName & InLogName)
```

AST · строки 143–153

```
144 Инициализирует — : LogName( InLogName ) , bIsPrintingToOutputLog( false )
147 Вызывает check( LogName != NAME_None )
150 Вызывает Pages.AddTail(FPage(FText::FromName(LogName)))
151 Записывает в CachedPage значение &Pages.GetTail()->GetValue()
152 Записывает в CachedPageIndex значение 0
```

<a id="sym-958725"></a>

## FMessageLogListingModel::AddMessageInternal

Source/Developer/MessageLog/Public/Model/MessageLogListingModel.h, строка 156 · prototype

```
UE_API void FMessageLogListingModel::AddMessageInternal(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog,bool bDiscardDuplicates)
```

[Разбор связанной реализации](symbols-0959.md#sym-958456)

Комментарий исходника

```
Helper function for AddMessage and AddMessages
```

<a id="sym-958726"></a>

## FMessageLogListingViewModel::Create

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 31 · function

```
TSharedRef<FMessageLogListingViewModel> FMessageLogListingViewModel::Create(const TSharedRef<FMessageLogListingModel> & InMessageLogListingModel,const FText & InLogLabel,const FMessageLogInitializationOptions & InitializationOptions=FMessageLogInitializationOptions ())
```

AST · строки 31–37

```
33 Объявляет — TSharedRef< FMessageLogListingViewModel > NewLogListingView( new FMessageLogListingViewModel( InMessageLogListingModel, InLogLabel, InitializationOptions ) );
34 Вызывает NewLogListingView->Initialize()
36 Возвращает NewLogListingView
```

<a id="sym-958727"></a>

## FMessageLogListingViewModel::FMessageLogListingViewModel

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 40 · prototype

```
UE_API FMessageLogListingViewModel::FMessageLogListingViewModel()
```

[Разбор связанной реализации](symbols-0959.md#sym-958488)

<a id="sym-958728"></a>

## FMessageLogListingViewModel::~FMessageLogListingViewModel

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 41 · prototype

```
UE_API FMessageLogListingViewModel::~FMessageLogListingViewModel()
```

[Разбор связанной реализации](symbols-0959.md#sym-958489)

<a id="sym-958729"></a>

## FMessageLogListingViewModel::AddMessage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 44 · prototype

```
UE_API void FMessageLogListingViewModel::AddMessage(const TSharedRef<class FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog)
```

[Разбор связанной реализации](symbols-0959.md#sym-958503)

Комментарий исходника

```
Begin IMessageLogListing interface
```

<a id="sym-958730"></a>

## FMessageLogListingViewModel::AddMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 45 · prototype

```
UE_API void FMessageLogListingViewModel::AddMessages(const TArray<TSharedRef<class FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog)
```

[Разбор связанной реализации](symbols-0959.md#sym-958504)

<a id="sym-958731"></a>

## FMessageLogListingViewModel::ClearMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 46 · prototype

```
UE_API void FMessageLogListingViewModel::ClearMessages()
```

[Разбор связанной реализации](symbols-0959.md#sym-958505)

<a id="sym-958732"></a>

## FMessageLogListingViewModel::GetSelectedMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 47 · prototype

```
UE_API const TArray<TSharedRef<class FTokenizedMessage>> & FMessageLogListingViewModel::GetSelectedMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958507)

<a id="sym-958733"></a>

## FMessageLogListingViewModel::SelectMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 48 · prototype

```
UE_API void FMessageLogListingViewModel::SelectMessages(const TArray<TSharedRef<class FTokenizedMessage>> & InSelectedMessages)
```

[Разбор связанной реализации](symbols-0959.md#sym-958506)

<a id="sym-958734"></a>

## FMessageLogListingViewModel::GetFilteredMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 49 · prototype

```
UE_API const TArray<TSharedRef<class FTokenizedMessage>> & FMessageLogListingViewModel::GetFilteredMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958508)

<a id="sym-958735"></a>

## FMessageLogListingViewModel::SelectMessage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 50 · prototype

```
UE_API void FMessageLogListingViewModel::SelectMessage(const TSharedRef<class FTokenizedMessage> & Message,bool bSelected)
```

[Разбор связанной реализации](symbols-0959.md#sym-958509)

<a id="sym-958736"></a>

## FMessageLogListingViewModel::IsMessageSelected

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 51 · prototype

```
UE_API bool FMessageLogListingViewModel::IsMessageSelected(const TSharedRef<class FTokenizedMessage> & Message) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958510)

<a id="sym-958737"></a>

## FMessageLogListingViewModel::ClearSelectedMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 52 · prototype

```
UE_API void FMessageLogListingViewModel::ClearSelectedMessages()
```

[Разбор связанной реализации](symbols-0959.md#sym-958511)

<a id="sym-958738"></a>

## FMessageLogListingViewModel::InvertSelectedMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 53 · prototype

```
UE_API void FMessageLogListingViewModel::InvertSelectedMessages()
```

[Разбор связанной реализации](symbols-0959.md#sym-958512)

<a id="sym-958739"></a>

## FMessageLogListingViewModel::GetSelectedMessagesAsString

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 54 · prototype

```
UE_API FString FMessageLogListingViewModel::GetSelectedMessagesAsString() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958513)

<a id="sym-958740"></a>

## FMessageLogListingViewModel::GetAllMessagesAsString

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 55 · prototype

```
UE_API FString FMessageLogListingViewModel::GetAllMessagesAsString() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958514)

<a id="sym-958741"></a>

## FMessageLogListingViewModel::GetName

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 56 · prototype

```
UE_API const FName & FMessageLogListingViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958515)

<a id="sym-958742"></a>

## FMessageLogListingViewModel::SetLabel

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 57 · prototype

```
UE_API void FMessageLogListingViewModel::SetLabel(const FText & InLogLabel)
```

[Разбор связанной реализации](symbols-0959.md#sym-958516)

<a id="sym-958743"></a>

## FMessageLogListingViewModel::GetLabel

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 58 · prototype

```
UE_API const FText & FMessageLogListingViewModel::GetLabel() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958517)

<a id="sym-958744"></a>

## FMessageLogListingViewModel::GetMessageFilters

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 59 · prototype

```
UE_API const TArray<TSharedRef<FMessageFilter>> & FMessageLogListingViewModel::GetMessageFilters() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958496)

<a id="sym-958745"></a>

## FMessageLogListingViewModel::ExecuteToken

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 60 · prototype

```
UE_API void FMessageLogListingViewModel::ExecuteToken(const TSharedRef<class IMessageToken> & Token) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958518)

<a id="sym-958746"></a>

## FMessageLogListingViewModel::NewPage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 61 · prototype

```
UE_API void FMessageLogListingViewModel::NewPage(const FText & Title)
```

[Разбор связанной реализации](symbols-0959.md#sym-958519)

<a id="sym-958747"></a>

## FMessageLogListingViewModel::SetCurrentPage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 62 · prototype

```
UE_API void FMessageLogListingViewModel::SetCurrentPage(const FText & Title)
```

[Разбор связанной реализации](symbols-0959.md#sym-958520)

<a id="sym-958748"></a>

## FMessageLogListingViewModel::SetCurrentPage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 63 · prototype

```
UE_API void FMessageLogListingViewModel::SetCurrentPage(const uint32 InOldPageIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958521)

<a id="sym-958749"></a>

## FMessageLogListingViewModel::NotifyIfAnyMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 64 · prototype

```
UE_API void FMessageLogListingViewModel::NotifyIfAnyMessages(const FText & Message,EMessageSeverity::Type SeverityFilter=EMessageSeverity::Info,bool bForce=false)
```

[Разбор связанной реализации](symbols-0959.md#sym-958522)

<a id="sym-958750"></a>

## FMessageLogListingViewModel::Open

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 65 · prototype

```
UE_API void FMessageLogListingViewModel::Open()
```

[Разбор связанной реализации](symbols-0959.md#sym-958525)

<a id="sym-958751"></a>

## FMessageLogListingViewModel::NumMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 66 · prototype

```
UE_API int32 FMessageLogListingViewModel::NumMessages(EMessageSeverity::Type SeverityFilter)
```

[Разбор связанной реализации](symbols-0959.md#sym-958524)

<a id="sym-958752"></a>

## FMessageLogListingViewModel::DECLARE_DERIVED_EVENT

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 68 · function

```
FMessageLogListingViewModel::DECLARE_DERIVED_EVENT(FMessageLogListingViewModel,IMessageLogListing::IMessageTokenClickedEvent,IMessageTokenClickedEvent)
```

Границы Ctags · строки 68–69

```
69 Возвращает TokenClickedEvent
```

<a id="sym-958753"></a>

## FMessageLogListingViewModel::DECLARE_DERIVED_EVENT

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 71 · function

```
FMessageLogListingViewModel::DECLARE_DERIVED_EVENT(FMessageLogListingViewModel,IMessageLogListing::FChangedEvent,FChangedEvent)
```

Границы Ctags · строки 71–72

```
72 Возвращает ChangedEvent
```

<a id="sym-958754"></a>

## FMessageLogListingViewModel::DECLARE_DERIVED_EVENT

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 74 · function

```
FMessageLogListingViewModel::DECLARE_DERIVED_EVENT(FMessageLogListingViewModel,IMessageLogListing::FOnSelectionChangedEvent,FOnSelectionChangedEvent)
```

Границы Ctags · строки 74–75

```
75 Возвращает SelectionChangedEvent
```

<a id="sym-958755"></a>

## FMessageLogListingViewModel::DECLARE_DERIVED_EVENT

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 77 · function

```
FMessageLogListingViewModel::DECLARE_DERIVED_EVENT(FMessageLogListingViewModel,IMessageLogListing::FOnPageSelectionChangedEvent,FOnPageSelectionChangedEvent)
```

Границы Ctags · строки 77–78

```
78 Возвращает PageSelectionChangedEvent
```

<a id="sym-958756"></a>

## FMessageLogListingViewModel::Initialize

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 82 · prototype

```
UE_API void FMessageLogListingViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0959.md#sym-958490)

Комментарий исходника

```
Initializes the FMessageLogListingViewModel for use
```

<a id="sym-958757"></a>

## FMessageLogListingViewModel::OnFilterChanged

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 85 · prototype

```
UE_API void FMessageLogListingViewModel::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0959.md#sym-958491)

Комментарий исходника

```
Handles updating the viewmodel when one of its filters changes
```

<a id="sym-958758"></a>

## FMessageLogListingViewModel::OnChanged

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 88 · prototype

```
UE_API void FMessageLogListingViewModel::OnChanged()
```

[Разбор связанной реализации](symbols-0959.md#sym-958492)

Комментарий исходника

```
Called when data is changed changed/updated in the model
```

<a id="sym-958759"></a>

## FMessageLogListingViewModel::GetFilteredMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 91 · function

```
const TArray<TSharedRef<FTokenizedMessage>> & FMessageLogListingViewModel::GetFilteredMessages()
```

Границы Ctags · строки 91–91

```
91 Возвращает FilteredMessages
```

<a id="sym-958760"></a>

## FMessageLogListingViewModel::GetFilteredMessageIterator

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 94 · prototype

```
UE_API MessageContainer::TConstIterator FMessageLogListingViewModel::GetFilteredMessageIterator() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958493)

Комментарий исходника

```
Obtains a const iterator to the filtered messages
```

<a id="sym-958761"></a>

## FMessageLogListingViewModel::GetSelectedMessageIterator

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 97 · prototype

```
UE_API MessageContainer::TConstIterator FMessageLogListingViewModel::GetSelectedMessageIterator() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958494)

Комментарий исходника

```
Obtains a const iterator to the selected filtered messages list
```

<a id="sym-958762"></a>

## FMessageLogListingViewModel::GetMessageAtIndex

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 100 · prototype

```
UE_API const TSharedPtr<FTokenizedMessage> FMessageLogListingViewModel::GetMessageAtIndex(const int32 MessageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958495)

Комментарий исходника

```
Returns the message at the specified index in the filtered list
```

<a id="sym-958763"></a>

## FMessageLogListingViewModel::SetShowFilters

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 103 · prototype

```
UE_API void FMessageLogListingViewModel::SetShowFilters(bool bInShowFilters)
```

[Разбор связанной реализации](symbols-0959.md#sym-958527)

Комментарий исходника

```
Set whether we should show filters or not
```

<a id="sym-958764"></a>

## FMessageLogListingViewModel::GetShowFilters

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 106 · prototype

```
UE_API bool FMessageLogListingViewModel::GetShowFilters() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958528)

Комментарий исходника

```
Get whether we should show filters or not
```

<a id="sym-958765"></a>

## FMessageLogListingViewModel::SetShowPages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 109 · prototype

```
UE_API void FMessageLogListingViewModel::SetShowPages(bool bInShowPages)
```

[Разбор связанной реализации](symbols-0959.md#sym-958529)

Комментарий исходника

```
Set whether we should show pages or not
```

<a id="sym-958766"></a>

## FMessageLogListingViewModel::GetShowPages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 112 · prototype

```
UE_API bool FMessageLogListingViewModel::GetShowPages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958530)

Комментарий исходника

```
Get whether we should show pages or not
```

<a id="sym-958767"></a>

## FMessageLogListingViewModel::SetScrollToBottom

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 115 · prototype

```
UE_API void FMessageLogListingViewModel::SetScrollToBottom(bool bInScrollToBottom)
```

[Разбор связанной реализации](symbols-0959.md#sym-958531)

Комментарий исходника

```
Set whether we should scroll to the bottom when messages are added
```

<a id="sym-958768"></a>

## FMessageLogListingViewModel::GetScrollToBottom

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 118 · prototype

```
UE_API bool FMessageLogListingViewModel::GetScrollToBottom() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958532)

Комментарий исходника

```
Get whether we should scroll to the bottom when messages are added
```

<a id="sym-958769"></a>

## FMessageLogListingViewModel::SetAllowClear

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 121 · prototype

```
UE_API void FMessageLogListingViewModel::SetAllowClear(bool bInAllowClear)
```

[Разбор связанной реализации](symbols-0959.md#sym-958533)

Комментарий исходника

```
Set whether we should show allow the user to clear the log.
```

<a id="sym-958770"></a>

## FMessageLogListingViewModel::GetAllowClear

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 124 · prototype

```
UE_API bool FMessageLogListingViewModel::GetAllowClear() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958534)

Комментарий исходника

```
Get whether we should show allow the user to clear the log.
```

<a id="sym-958771"></a>

## FMessageLogListingViewModel::SetDiscardDuplicates

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 127 · prototype

```
UE_API void FMessageLogListingViewModel::SetDiscardDuplicates(bool bInDiscardDuplicates)
```

[Разбор связанной реализации](symbols-0959.md#sym-958535)

Комментарий исходника

```
Set whether we should discard duplicates or not
```

<a id="sym-958772"></a>

## FMessageLogListingViewModel::GetDiscardDuplicates

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 130 · prototype

```
UE_API bool FMessageLogListingViewModel::GetDiscardDuplicates() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958536)

Комментарий исходника

```
Get whether we should discard duplicates or not
```

<a id="sym-958773"></a>

## FMessageLogListingViewModel::SetMaxPageCount

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 133 · prototype

```
UE_API void FMessageLogListingViewModel::SetMaxPageCount(uint32 InMaxPageCount)
```

[Разбор связанной реализации](symbols-0959.md#sym-958537)

Комментарий исходника

```
Set the maximum page count this log can hold
```

<a id="sym-958774"></a>

## FMessageLogListingViewModel::GetMaxPageCount

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 136 · prototype

```
UE_API uint32 FMessageLogListingViewModel::GetMaxPageCount() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958538)

Комментарий исходника

```
Get the maximum page count this log can hold
```

<a id="sym-958775"></a>

## FMessageLogListingViewModel::GetPageCount

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 139 · prototype

```
UE_API uint32 FMessageLogListingViewModel::GetPageCount() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958539)

Комментарий исходника

```
Get the number of pages we can view
```

<a id="sym-958776"></a>

## FMessageLogListingViewModel::GetCurrentPageIndex

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 142 · prototype

```
UE_API uint32 FMessageLogListingViewModel::GetCurrentPageIndex() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958540)

Комментарий исходника

```
Get the current page index we are viewing
```

<a id="sym-958777"></a>

## FMessageLogListingViewModel::SetCurrentPageIndex

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 145 · prototype

```
UE_API void FMessageLogListingViewModel::SetCurrentPageIndex(uint32 InCurrentPageIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958541)

Комментарий исходника

```
Set the current page index we are viewing
```

<a id="sym-958778"></a>

## FMessageLogListingViewModel::NextPage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 148 · prototype

```
UE_API void FMessageLogListingViewModel::NextPage()
```

[Разбор связанной реализации](symbols-0959.md#sym-958542)

Комментарий исходника

```
Go to the page at the index after the current
```

<a id="sym-958779"></a>

## FMessageLogListingViewModel::PrevPage

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 151 · prototype

```
UE_API void FMessageLogListingViewModel::PrevPage()
```

[Разбор связанной реализации](symbols-0959.md#sym-958543)

Комментарий исходника

```
Go to the page at the index before the current
```

<a id="sym-958780"></a>

## FMessageLogListingViewModel::GetPageTitle

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 157 · prototype

```
UE_API const FText & FMessageLogListingViewModel::GetPageTitle(const uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958544)

Комментарий исходника

```
Get the title of the page at the specified index
@param	PageIndex	The index of the page
```

<a id="sym-958781"></a>

## FMessageLogListingViewModel::NumMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 160 · prototype

```
UE_API uint32 FMessageLogListingViewModel::NumMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958545)

Комментарий исходника

```
Gets the number of messages in the current log page
```

<a id="sym-958782"></a>

## FMessageLogListingViewModel::ShouldShowInLogWindow

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 163 · function

```
bool FMessageLogListingViewModel::ShouldShowInLogWindow() const
```

AST · строки 163–163

```
163 Возвращает bShowInLogWindow
```

<a id="sym-958783"></a>

## FMessageLogListingViewModel::FMessageLogListingViewModel

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 166 · function

```
FMessageLogListingViewModel::FMessageLogListingViewModel(TSharedPtr<FMessageLogListingModel> InMessageLogListingModel,const FText & InLogLabel,const FMessageLogInitializationOptions & InitializationOptions)
```

AST · строки 166–178

```
167 Инициализирует — : bShowFilters( InitializationOptions.bShowFilters ) , bShowPages( InitializationOptions.bShowPages ) , bAllowClear( InitializationOptions.bAllowClear ) , bDiscardDuplicates( InitializationOptions.bDiscardDuplicates ) , bScrollToBottom( InitializationOptions.bScrollToBottom ) , MaxPageCount( InitializationOptions.MaxPageCount ) , bShowInLogWindow( InitializationOptions.bShowInLogWindow ) , CurrentPageIndex( 0 ) , bIsRefreshing( false ) , LogLabel( InLogLabel ) , MessageLogListingModel( InMessageLogListingModel )
178 Пустое тело функции.
```

<a id="sym-958784"></a>

## FMessageLogListingViewModel::RefreshFilteredMessages

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 181 · prototype

```
UE_API void FMessageLogListingViewModel::RefreshFilteredMessages()
```

[Разбор связанной реализации](symbols-0959.md#sym-958526)

Комментарий исходника

```
Rebuilds the list of filtered messages
```

<a id="sym-958785"></a>

## FMessageLogListingViewModel::DismissNotification

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 184 · prototype

```
UE_API void FMessageLogListingViewModel::DismissNotification(int32 NotificationId)
```

[Разбор связанной реализации](symbols-0959.md#sym-958497)

Комментарий исходника

```
Dismisses a notification that was previously shown.
```

<a id="sym-958786"></a>

## FMessageLogListingViewModel::OpenMessageLogFromNotification

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 187 · prototype

```
UE_API void FMessageLogListingViewModel::OpenMessageLogFromNotification(int32 NotificationId)
```

[Разбор связанной реализации](symbols-0959.md#sym-958499)

Комментарий исходника

```
Opens the message log from a notification that was previously shown.
```

<a id="sym-958787"></a>

## FMessageLogListingViewModel::OpenMessageLog

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 190 · prototype

```
UE_API void FMessageLogListingViewModel::OpenMessageLog()
```

[Разбор связанной реализации](symbols-0959.md#sym-958500)

Комментарий исходника

```
Helper function for opening this message log from a notification
```

<a id="sym-958788"></a>

## FMessageLogListingViewModel::NumMessagesPresent

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 193 · prototype

```
UE_API int32 FMessageLogListingViewModel::NumMessagesPresent(uint32 PageIndex,EMessageSeverity::Type InSeverity) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958501)

Комментарий исходника

```
Helper function to check if this log contains messages above a certain severity
```

<a id="sym-958789"></a>

## FMessageLogListingViewModel::HighestSeverityPresent

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 196 · prototype

```
UE_API EMessageSeverity::Type FMessageLogListingViewModel::HighestSeverityPresent(uint32 PageIndex) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958502)

Комментарий исходника

```
Helper function to check the worst severity contained in this log page
```

<a id="sym-958790"></a>

## FMessageLogListingViewModel::FOpenNotification::FOpenNotification

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 261 · function

```
FMessageLogListingViewModel::FOpenNotification::FOpenNotification(int32 InNotificationId,const TWeakPtr<class SNotificationItem> & InNotificationItem,const FText InNotificationMessage)
```

AST · строки 261–268

```
264 Инициализирует — : NotificationId(InNotificationId) , NotificationItem(InNotificationItem) , NotificationMessage( InNotificationMessage)
267 Пустое тело функции.
```

<a id="sym-958791"></a>

## FMessageLogListingViewModel::FOpenNotification::FOpenNotification

Source/Developer/MessageLog/Public/Presentation/MessageLogListingViewModel.h, строка 269 · function

```
FMessageLogListingViewModel::FOpenNotification::FOpenNotification()
```

AST · строки 269–269

```
269 Инициализирует — : NotificationId(INDEX_NONE)
269 Пустое тело функции.
```

<a id="sym-958792"></a>

## SMessageLogListing::SLATE_BEGIN_ARGS

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 28 · function

```
SMessageLogListing::SLATE_BEGIN_ARGS(SMessageLogListing)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-958793"></a>

## SMessageLogListing::SLATE_END_ARGS

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 31 · prototype

```
SMessageLogListing::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-958794"></a>

## SMessageLogListing::~SMessageLogListing

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 35 · prototype

```
UE_API SMessageLogListing::~SMessageLogListing()
```

[Разбор связанной реализации](symbols-0959.md#sym-958601)

<a id="sym-958795"></a>

## SMessageLogListing::Construct

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 37 · prototype

```
UE_API void SMessageLogListing::Construct(const FArguments & InArgs,const TSharedRef<class IMessageLogListing> & InModelView)
```

[Разбор связанной реализации](symbols-0959.md#sym-958602)

<a id="sym-958796"></a>

## SMessageLogListing::RefreshVisibility

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 40 · prototype

```
UE_API void SMessageLogListing::RefreshVisibility()
```

[Разбор связанной реализации](symbols-0959.md#sym-958605)

Комментарий исходника

```
Refreshes the log messages, reapplying any filtering
```

<a id="sym-958797"></a>

## SMessageLogListing::BroadcastMessageTokenClicked

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 43 · prototype

```
UE_API void SMessageLogListing::BroadcastMessageTokenClicked(TSharedPtr<class FTokenizedMessage> Message,const TSharedRef<class IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-0959.md#sym-958606)

Комментарий исходника

```
Used to execute the 'on clicked token' delegate
```

<a id="sym-958798"></a>

## SMessageLogListing::BroadcastMessageDoubleClicked

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 45 · prototype

```
UE_API void SMessageLogListing::BroadcastMessageDoubleClicked(TSharedPtr<class FTokenizedMessage> Message)
```

[Разбор связанной реализации](symbols-0959.md#sym-958607)

Комментарий исходника

```
Used to execute a message's featured action (a token associated with the entire message)
```

<a id="sym-958799"></a>

## SMessageLogListing::GetSelectedMessages

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 48 · prototype

```
UE_API const TArray<TSharedRef<class FTokenizedMessage>> SMessageLogListing::GetSelectedMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958608)

Комментарий исходника

```
Gets a list of the selected messages
```

<a id="sym-958800"></a>

## SMessageLogListing::SelectMessage

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 51 · prototype

```
UE_API void SMessageLogListing::SelectMessage(const TSharedRef<class FTokenizedMessage> & Message,bool bSelected) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958609)

Комментарий исходника

```
Set the message selection state
```

<a id="sym-958801"></a>

## SMessageLogListing::IsMessageSelected

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 54 · prototype

```
UE_API bool SMessageLogListing::IsMessageSelected(const TSharedRef<class FTokenizedMessage> & Message) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958610)

Комментарий исходника

```
Get the message selection state
```

<a id="sym-958802"></a>

## SMessageLogListing::ScrollToMessage

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 57 · prototype

```
UE_API void SMessageLogListing::ScrollToMessage(const TSharedRef<class FTokenizedMessage> & Message) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958611)

Комментарий исходника

```
Scrolls the message into view
```

<a id="sym-958803"></a>

## SMessageLogListing::ClearSelectedMessages

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 60 · prototype

```
UE_API void SMessageLogListing::ClearSelectedMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958612)

Комментарий исходника

```
Clears the message selection
```

<a id="sym-958804"></a>

## SMessageLogListing::InvertSelectedMessages

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 63 · prototype

```
UE_API void SMessageLogListing::InvertSelectedMessages() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958613)

Комментарий исходника

```
Inverts the message selection
```

<a id="sym-958805"></a>

## SMessageLogListing::GetSelectedMessagesAsString

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 66 · prototype

```
UE_API FString SMessageLogListing::GetSelectedMessagesAsString() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958614)

Комментарий исходника

```
Compiles the selected messages into a single string.
```

<a id="sym-958806"></a>

## SMessageLogListing::GetAllMessagesAsString

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 69 · prototype

```
UE_API FString SMessageLogListing::GetAllMessagesAsString() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958615)

Комментарий исходника

```
Compiles all the messages into a single string.
```

<a id="sym-958807"></a>

## SMessageLogListing::GetName

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 72 · function

```
const FName & SMessageLogListing::GetName() const
```

Возвращает результат MessageLogListingViewModel->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает MessageLogListingViewModel->GetName()
```

<a id="sym-958808"></a>

## SMessageLogListing::GetLabel

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 75 · function

```
const FText & SMessageLogListing::GetLabel() const
```

Возвращает результат MessageLogListingViewModel->GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает MessageLogListingViewModel->GetLabel()
```

<a id="sym-958809"></a>

## SMessageLogListing::GetMessageFilters

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 78 · function

```
const TArray<TSharedRef<class FMessageFilter>> & SMessageLogListing::GetMessageFilters() const
```

Возвращает результат MessageLogListingViewModel->GetMessageFilters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает MessageLogListingViewModel->GetMessageFilters()
```

<a id="sym-958810"></a>

## SMessageLogListing::OnChanged

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 81 · prototype

```
UE_API void SMessageLogListing::OnChanged()
```

[Разбор связанной реализации](symbols-0959.md#sym-958603)

Комментарий исходника

```
Called when data is changed changed/updated in the model
```

<a id="sym-958811"></a>

## SMessageLogListing::OnSelectionChanged

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 84 · prototype

```
UE_API void SMessageLogListing::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0959.md#sym-958604)

Комментарий исходника

```
Called whenever the viewmodel selection changes
```

<a id="sym-958812"></a>

## SMessageLogListing::CopySelectedToClipboard

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 89 · prototype

```
UE_API void SMessageLogListing::CopySelectedToClipboard() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958628)

Комментарий исходника

```
Copies the selected messages to the clipboard
```

<a id="sym-958813"></a>

## SMessageLogListing::CopyLogOutput

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 94 · prototype

```
UE_API FString SMessageLogListing::CopyLogOutput(bool bSelected,bool bClipboard) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958629)

Комментарий исходника

```
Copies log output (selected/all), optionally to the clipboard
```

<a id="sym-958814"></a>

## SMessageLogListing::GetCommandList

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 97 · prototype

```
UE_API const TSharedRef<const FUICommandList> SMessageLogListing::GetCommandList() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958630)

Комментарий исходника

```
@return	The UICommandList supported by the MessageLogView
```

<a id="sym-958815"></a>

## SMessageLogListing::OnKeyDown

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 106 · prototype

```
UE_API FReply SMessageLogListing::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0959.md#sym-958631)

Комментарий исходника

```
Called after a key is pressed when this widget has focus

@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-958816"></a>

## SMessageLogListing::GetPageText

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 109 · prototype

```
UE_API FString SMessageLogListing::GetPageText() const
```

Комментарий исходника

```
Delegate supplying a label for the page-flipper widget
```

<a id="sym-958817"></a>

## SMessageLogListing::OnClickedPrevPage

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 112 · prototype

```
UE_API FReply SMessageLogListing::OnClickedPrevPage()
```

Комментарий исходника

```
Delegate to display the previous page
```

<a id="sym-958818"></a>

## SMessageLogListing::OnClickedNextPage

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 115 · prototype

```
UE_API FReply SMessageLogListing::OnClickedNextPage()
```

Комментарий исходника

```
Delegate to display the next page
```

<a id="sym-958819"></a>

## SMessageLogListing::GetFilterMenuVisibility

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 118 · prototype

```
UE_API EVisibility SMessageLogListing::GetFilterMenuVisibility()
```

[Разбор связанной реализации](symbols-0959.md#sym-958632)

Комментарий исходника

```
Delegate to get the display visibility of the show filter combobox
```

<a id="sym-958820"></a>

## SMessageLogListing::MakeShowWidget

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 121 · prototype

```
UE_API TSharedRef<ITableRow> SMessageLogListing::MakeShowWidget(TSharedRef<FMessageFilter> Selection,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0959.md#sym-958633)

Комментарий исходника

```
Generates the widgets for show filtering
```

<a id="sym-958821"></a>

## SMessageLogListing::OnGetFilterMenuContent

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 124 · prototype

```
UE_API TSharedRef<SWidget> SMessageLogListing::OnGetFilterMenuContent()
```

[Разбор связанной реализации](symbols-0959.md#sym-958634)

Комментарий исходника

```
Generates the menu content for filtering log content
```

<a id="sym-958822"></a>

## SMessageLogListing::IsPageWidgetEnabled

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 127 · prototype

```
UE_API bool SMessageLogListing::IsPageWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958638)

Комментарий исходника

```
Delegate for enabling & disabling the page widget depending on the number of pages
```

<a id="sym-958823"></a>

## SMessageLogListing::GetPageWidgetVisibility

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 130 · prototype

```
UE_API EVisibility SMessageLogListing::GetPageWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958639)

Комментарий исходника

```
Delegate for showing & hiding the page widget depending on whether this log uses pages or not
```

<a id="sym-958824"></a>

## SMessageLogListing::IsClearWidgetEnabled

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 133 · prototype

```
UE_API bool SMessageLogListing::IsClearWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958640)

Комментарий исходника

```
Delegate for enabling & disabling the clear button depending on the number of messages
```

<a id="sym-958825"></a>

## SMessageLogListing::GetClearWidgetVisibility

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 136 · prototype

```
UE_API EVisibility SMessageLogListing::GetClearWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958641)

Комментарий исходника

```
Delegate for showing & hiding the clear button depending on whether this log uses pages or not
```

<a id="sym-958826"></a>

## SMessageLogListing::OnGetPageMenuLabel

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 139 · prototype

```
UE_API FText SMessageLogListing::OnGetPageMenuLabel() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958635)

Комментарий исходника

```
Delegate to generate the label for the page combobox
```

<a id="sym-958827"></a>

## SMessageLogListing::OnGetPageMenuContent

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 142 · prototype

```
UE_API TSharedRef<SWidget> SMessageLogListing::OnGetPageMenuContent() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958636)

Комментарий исходника

```
Delegate to generate the menu content for the page combobox
```

<a id="sym-958828"></a>

## SMessageLogListing::OnPageSelected

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 145 · prototype

```
UE_API void SMessageLogListing::OnPageSelected(uint32 PageIndex)
```

[Разбор связанной реализации](symbols-0959.md#sym-958637)

Комментарий исходника

```
Delegate called when a page is selected from the page menu
```

<a id="sym-958829"></a>

## SMessageLogListing::OnClear

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 148 · prototype

```
UE_API FReply SMessageLogListing::OnClear()
```

[Разбор связанной реализации](symbols-0959.md#sym-958642)

Комментарий исходника

```
Delegate for Clear button
```

<a id="sym-958830"></a>

## SMessageLogListing::MakeMessageLogListItemWidget

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 152 · prototype

```
UE_API TSharedRef<ITableRow> SMessageLogListing::MakeMessageLogListItemWidget(TSharedRef<class FTokenizedMessage> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0959.md#sym-958616)

Комментарий исходника

```
Makes the message log line widgets for populating the listing
```

<a id="sym-958831"></a>

## SMessageLogListing::OnLineSelectionChanged

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 155 · prototype

```
UE_API void SMessageLogListing::OnLineSelectionChanged(TSharedPtr<class FTokenizedMessage> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0959.md#sym-958627)

Комментарий исходника

```
Called when map check message line selection has changed
```

<a id="sym-958832"></a>

## SMessageLogListing::ContextMenuSelect

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 157 · prototype

```
void SMessageLogListing::ContextMenuSelect() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958621)

<a id="sym-958833"></a>

## SMessageLogListing::ContextMenuSelectByMessage

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 158 · prototype

```
void SMessageLogListing::ContextMenuSelectByMessage(const TCHAR * FormatKey) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958622)

<a id="sym-958834"></a>

## SMessageLogListing::ContextMenuOpening

Source/Developer/MessageLog/Public/UserInterface/SMessageLogListing.h, строка 159 · prototype

```
TSharedPtr<SWidget> SMessageLogListing::ContextMenuOpening()
```

[Разбор связанной реализации](symbols-0959.md#sym-958624)

<a id="sym-958835"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGDKPlatform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-958836"></a>

## FGDKPlatformEditorModule::StartupModule

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 33 · function

```
void FGDKPlatformEditorModule::StartupModule()
```

AST · строки 33–45

```
36 Объявляет — static FName PropertyEditor("PropertyEditor");
37 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(PropertyEditor);
39 Если (PropertyModule != nullptr)
42   Объявляет — static FName GDKPackageStringResources("GDKPackageStringResources");
43   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(GDKPackageStringResources, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGDKCultureResourceDetails::MakeInstance))
```

<a id="sym-958837"></a>

## FGDKPlatformEditorModule::ShutdownModule

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 47 · function

```
void FGDKPlatformEditorModule::ShutdownModule()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-958838"></a>

## FGDKPlatformEditorModule::PartnerCenterError

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 52 · function

```
void FGDKPlatformEditorModule::PartnerCenterError(const FText & Message)
```

AST · строки 52–60

```
54 Объявляет — TSharedRef<SMessageDialog> Dialog = SNew(SMessageDialog) .Title(LOCTEXT("PartnerCenterErrorTitle","Partner Center")) .Message(Message) .Buttons({SMessageDialog::FButton(LOCTEXT("OK","OK"))}) ;
59 Вызывает Dialog->ShowModal()
```

<a id="sym-958839"></a>

## FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 62 · function

```
void FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync(TFunction<void (bool)> OnComplete)
```

AST · строки 62–101

```
64 Объявляет — FScopeLock Lock(&PartnerCenterToolProcessCS);
67 Если (PartnerCenterToolProcess.IsValid())
69   Вызывает OnComplete(false)
70   Завершает вызов без значения
74 Объявляет — FString PartnerCenterTool = FPaths::Combine( FPaths::EngineDir(), TEXT("Binaries\\DotNET\\Microsoft\\PartnerCenterTool\\PartnerCenterTool.exe"));
75 Если (!FPaths::FileExists(PartnerCenterTool))
77   Вызывает PartnerCenterError( FText::Format( LOCTEXT("PartnerCenterToolNotFoundFmt","{0} - file not found"), FText::FromString(PartnerCenterTool) ))
78   Вызывает OnComplete(false)
79   Завершает вызов без значения
83 Записывает в PartnerCenterToolProcess значение MakeShared<FMonitoredProcess>(PartnerCenterTool, TEXT("products"), true )
84 Вызывает PartnerCenterToolProcess->OnCompleted().BindLambda( [this, OnComplete = MoveTemp(OnComplete)](int32) mutable { // defer one tick so we can read the process output AsyncTask( ENamedThreads::GameThread, [this, OnComplete = MoveTemp(OnComplete)]() mutable { bool bResult = ParsePartnerCenterQueryResults(); OnComplete(bResult); PartnerCenterToolProcess.Reset(); }); })
94 Если (!PartnerCenterToolProcess->Launch())
96   Вызывает PartnerCenterError( FText::Format( LOCTEXT("PartnerCenterToolLaunchFail","{0} - launch failed"), FText::FromString(PartnerCenterTool) ))
97   Вызывает OnComplete(false)
98   Вызывает PartnerCenterToolProcess.Reset()
99   Завершает вызов без значения
```

<a id="sym-958840"></a>

## FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync::__anoned0d3ed30102

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 85 · function

```
FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync::__anoned0d3ed30102(int32)
```

Лямбда AST · строки 85–93

```
84 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
87 Вызывает AsyncTask( ENamedThreads::GameThread, [this, OnComplete = MoveTemp(OnComplete)]() mutable { bool bResult = ParsePartnerCenterQueryResults(); OnComplete(bResult); PartnerCenterToolProcess.Reset(); })
```

<a id="sym-958841"></a>

## FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync::__anoned0d3ed30102::__anoned0d3ed30202

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 88 · function

```
FGDKPlatformEditorModule::PartnerCenterQueryProductsAsync::__anoned0d3ed30102::__anoned0d3ed30202()
```

Лямбда AST · строки 88–92

```
87 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
89 Объявляет — bool bResult = ParsePartnerCenterQueryResults();
90 Вызывает OnComplete(bResult)
91 Вызывает PartnerCenterToolProcess.Reset()
```

<a id="sym-958842"></a>

## FGDKPlatformEditorModule::ParsePartnerCenterQueryResults

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 103 · function

```
bool FGDKPlatformEditorModule::ParsePartnerCenterQueryResults()
```

AST · строки 103–149

```
105 Объявляет — FScopeLock Lock(&PartnerCenterToolProcessCS);
107 Если (!PartnerCenterToolProcess.IsValid())
109   Возвращает false
112 Объявляет — const FString& FullOutput = PartnerCenterToolProcess->GetFullOutputWithoutDelegate();
113 Если (!FullOutput.IsEmpty())
116   Объявляет — FXmlFile XmlFile( FullOutput, EConstructMethod::ConstructFromBuffer );
117   Если (XmlFile.IsValid() && XmlFile.GetRootNode() != nullptr)
119     Вызывает PartnerCenterProducts.Reset()
120     Перебор — for (FXmlNode* ProductNode : XmlFile.GetRootNode()->GetChildrenNodes() )
122       Объявляет — TSharedPtr<IGDKPlatformEditorModule::FPartnerCenterProduct> Product = MakeShared<IGDKPlatformEditorModule::FPartnerCenterProduct>();
123       Вызывает PartnerCenterProducts.Add(Product)
126       Вызывает Product->Add(TEXT("PackageDisplayName"), TEXT("(unnamed product)"))
127       Вызывает Product->Add(TEXT("PackageName"), TEXT("(invalid package name)"))
130       Перебор — for (FXmlNode* DataNode : ProductNode->GetChildrenNodes())
132         Вызывает Product->Add(DataNode->GetTag(), DataNode->GetContent())
137     Вызывает PartnerCenterProducts.Sort( []( const TSharedPtr<FPartnerCenterProduct> A, const TSharedPtr<FPartnerCenterProduct> B ) { const TCHAR* SortKey = TEXT("PackageDisplayName"); return A->FindRef(SortKey) < B->FindRef(SortKey); })
143     Возвращает true
147 Вызывает PartnerCenterError( FText::Format( LOCTEXT("PartnerCenterToolFailFmt", "Could not retrieve titles from Partner Center\n{0}"), FText::FromString(FullOutput) ))
148 Возвращает false
```

<a id="sym-958843"></a>

## FGDKPlatformEditorModule::ParsePartnerCenterQueryResults::__anoned0d3ed30302

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 138 · function

```
FGDKPlatformEditorModule::ParsePartnerCenterQueryResults::__anoned0d3ed30302( const TSharedPtr<FPartnerCenterProduct> A, const TSharedPtr<FPartnerCenterProduct> B )
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — []
139 Объявляет — const TCHAR* SortKey = TEXT("PackageDisplayName");
140 Возвращает A->FindRef(SortKey) < B->FindRef(SortKey)
```

<a id="sym-958844"></a>

## FGDKPlatformEditorModule::GetPartnerCenterProducts

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 151 · function

```
const TArray<TSharedPtr<FPartnerCenterProduct>> * FGDKPlatformEditorModule::GetPartnerCenterProducts()
```

Применяет унарный оператор & к PartnerCenterProducts и возвращает результат.

AST · строки 151–154

```
153 Возвращает &PartnerCenterProducts
```

<a id="sym-958845"></a>

## FGDKPlatformEditorModule::IsQueryingPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 156 · function

```
bool FGDKPlatformEditorModule::IsQueryingPartnerCenter() const
```

AST · строки 156–160

```
158 Объявляет — FScopeLock Lock(&PartnerCenterToolProcessCS);
159 Возвращает PartnerCenterToolProcess.IsValid()
```

<a id="sym-958846"></a>

## FGDKPlatformEditorModule::CancelQueryPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 162 · function

```
void FGDKPlatformEditorModule::CancelQueryPartnerCenter()
```

AST · строки 162–171

```
164 Объявляет — FScopeLock Lock(&PartnerCenterToolProcessCS);
166 Если (PartnerCenterToolProcess.IsValid())
168   Вызывает PartnerCenterToolProcess->Cancel()
169   Вызывает PartnerCenterToolProcess.Reset()
```

<a id="sym-958847"></a>

## IMPLEMENT_MODULE

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKPlatformEditorModule.cpp, строка 179 · prototype

```
IMPLEMENT_MODULE(FGDKPlatformEditorModule,GDKPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-958848"></a>

## UGDKTargetSettings::UGDKTargetSettings

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 9 · function

```
UGDKTargetSettings::UGDKTargetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-958849"></a>

## UGDKTargetSettings::GetKnownDeviceTypes

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 15 · function

```
TArray<FString> UGDKTargetSettings::GetKnownDeviceTypes()
```

AST · строки 15–18

```
17 Возвращает TArray<FString>()
```

<a id="sym-958850"></a>

## UGDKTargetSettings::GetKnownIntelligentDeliveryFeatures

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 20 · function

```
TArray<FString> UGDKTargetSettings::GetKnownIntelligentDeliveryFeatures()
```

AST · строки 20–30

```
22 Объявляет — TArray<FString> KnownFeatures;
23 Перебор — for ( const FGDKIntelligentDeliveryFeature& Feature : IntelligentDeliveryFeatures )
25   Вызывает KnownFeatures.AddUnique(Feature.Id)
28 Вызывает KnownFeatures.Sort()
29 Возвращает KnownFeatures
```

<a id="sym-958851"></a>

## UGDKTargetSettings::GetKnownCultureStageIds

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 32 · function

```
TArray<FString> UGDKTargetSettings::GetKnownCultureStageIds()
```

AST · строки 32–35

```
34 Возвращает GetDefault<UProjectPackagingSettings>()->CulturesToStage
```

<a id="sym-958852"></a>

## UGDKTargetSettings::GetKnownDLCPlugins

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 37 · function

```
TArray<FString> UGDKTargetSettings::GetKnownDLCPlugins()
```

AST · строки 37–52

```
39 Объявляет — TArray<FString> KnownDLC;
41 Перебор — for (TSharedRef<IPlugin> Plugin : IPluginManager::Get().GetDiscoveredPlugins())
44   Если (Plugin->CanContainContent() && Plugin->GetType() == EPluginType::Project && Plugin->GetLoadedFrom() == EPluginLoadedFrom::Project && Plugin->GetDescriptor().bExplicitlyLoaded && Plugin->GetDescriptor().SupportsTargetPlatform(GetPlatformName()) )
46     Объявляет — FString DLCName = Plugin->GetName();
47     Вызывает KnownDLC.Add(DLCName)
51 Возвращает KnownDLC
```

<a id="sym-958853"></a>

## UGDKTargetSettings::GetKnownDLCNames

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 54 · function

```
TArray<FString> UGDKTargetSettings::GetKnownDLCNames()
```

AST · строки 54–64

```
56 Объявляет — TArray<FString> DLCNames;
58 Перебор — for (const FGDKDLCPackage& DLCPackage : DLCPackages)
60   Вызывает DLCNames.Add(DLCPackage.DLCName)
63 Возвращает DLCNames
```

<a id="sym-958854"></a>

## UGDKTargetSettings::CanEditProductId

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettings.cpp, строка 67 · function

```
bool UGDKTargetSettings::CanEditProductId() const
```

Возвращает результат StoreId.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает StoreId.IsEmpty()
```

<a id="sym-958855"></a>

## FGDKTargetSettingsDetails::FGDKTargetSettingsDetails

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 48 · function

```
FGDKTargetSettingsDetails::FGDKTargetSettingsDetails(const TCHAR * InPlatformName)
```

AST · строки 48–51

```
49 Инициализирует — : PlatformName(InPlatformName)
50 Пустое тело функции.
```

<a id="sym-958856"></a>

## FGDKTargetSettingsDetails::CustomizeDetails

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 54 · function

```
void FGDKTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 54–180

```
56 Объявляет — IDetailCategoryBuilder& PartnerCenterCategory = DetailBuilder.EditCategory("PartnerCenter", FText::GetEmpty(), ECategoryPriority::Important);
57 Объявляет — IDetailCategoryBuilder& RecipesCategory = DetailBuilder.EditCategory("Chunk Install", FText::GetEmpty(), ECategoryPriority::Uncommon);
58 Объявляет — const TSharedRef<IPropertyUtilities> PropertyUtilities = DetailBuilder.GetPropertyUtilities();
61 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
62 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
64 Объявляет — TWeakObjectPtr<UGDKTargetSettings> GDKTargetSettings = nullptr;
65 Перебор — for (auto Itr : ObjectsBeingCustomized)
67   Записывает в GDKTargetSettings значение Cast<UGDKTargetSettings>(Itr.Get())
68   Если (GDKTargetSettings.IsValid())
70     Выходит из ближайшего цикла или switch — break;
76 Объявляет — TSharedPtr<SHorizontalBox> PartnerCenterBox;
77 Операция — PartnerCenterCategory.AddCustomRow(FText::GetEmpty(), false) .WholeRowWidget [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(PartnerCenterBox, SHorizontalBox) ] ]
88 Вызывает AddGettingStartedItems(GDKTargetSettings, PartnerCenterBox, PropertyUtilities)
92 Объявляет — auto PartnerCenterURL = [GDKTargetSettings]() { FString Result(TEXT("https://partner.microsoft.com/dashboard/")); if (GDKTargetSettings.IsValid() && GDKTargetSettings->StoreId.Len() == 12 ) { Result += FString::Printf(TEXT("products/%s/"), *GDKTargetSettings->StoreId); } return Result; };
101 Операция — PartnerCenterBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8,4) [ SNew(SHyperlink) .Text(LOCTEXT("PartnerCenterHyperLink", "Open Partner Center")) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .ToolTipText_Lambda([=]() { return FText::FromString(*PartnerCenterURL()); }) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*PartnerCenterURL(), nullptr, nullptr); }) ]
114 Объявляет — auto XboxStoreURL = [GDKTargetSettings]() { return GDKTargetSettings.IsValid() ? FString::Printf(TEXT("msxbox://game/?productid=%s"), *GDKTargetSettings->StoreId) : TEXT(""); };
118 Объявляет — auto WindowsStoreURL = [GDKTargetSettings]() { return GDKTargetSettings.IsValid() ? FString::Printf(TEXT("ms-windows-store://pdp/?productid=%s"), *GDKTargetSettings->StoreId) : TEXT(""); };
122 Объявляет — auto HasValidStoreId = [GDKTargetSettings]() { return (GDKTargetSettings.IsValid() && GDKTargetSettings->StoreId.Len() == 12 ) ? EVisibility::Visible : EVisibility::Collapsed; };
126 Операция — PartnerCenterBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8,4) [ SNew(SHyperlink) .Text(LOCTEXT("XboxPCStoreHyperLink", "Show In Xbox PC App")) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .ToolTipText(LOCTEXT("XboxPCStoreHyperLinkTip", "Open this title in the Xbox PC App. The title must already have been published to the current sandbox.")) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*XboxStoreURL(), nullptr, nullptr); }) .Visibility(TAttribute<EVisibility>::Create(HasValidStoreId)) ]
138 Операция — PartnerCenterBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8,4) [ SNew(SHyperlink) .Text(LOCTEXT("WindowsStoreHyperLink", "Show In Windows Store")) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .ToolTipText(LOCTEXT("WindowsStoreHyperLinkTip", "Open this title in the Windows Store. The title must already have been published to the current sandbox.")) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*WindowsStoreURL(), nullptr, nullptr); }) .Visibility(TAttribute<EVisibility>::Create(HasValidStoreId)) ]
152 Вызывает AddAdditionalPlatformItems(PartnerCenterBox, GDKTargetSettings)
156 Операция — PartnerCenterBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8,4) [ SNew(SButton) .Text(LOCTEXT("UpdateFromPartnerCenterLabel", "Update Partner Center Association")) .ToolTipText(LOCTEXT("UpdateFromPartnerCenterTooltip", "Connect to Partner Center to display a list of products, and select one to associate with this game")) .ButtonStyle(FAppStyle::Get(), "Button") .Visibility_Lambda([this, GDKTargetSettings]() { return !IsGDKConfigured(GDKTargetSettings.Get()) ? EVisibility::Collapsed : EVisibility::Visible; }) .IsEnabled_Lambda([this]() { return !PartnerCenterProductWindow.IsValid() && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter(); } ) .OnClicked_Lambda([this, GDKTargetSettings, PropertyUtilities]() { OnClickUpdateFromPartnerCenter(GDKTargetSettings.Get(), PropertyUtilities); return FReply::Handled(); }) ]
175 Объявляет — TSharedPtr<IPlugin> GDKDLCPlugin = IPluginManager::Get().FindPlugin(TEXT("GDKPlatformDLC"));
176 Если (!GDKDLCPlugin.IsValid() || !GDKDLCPlugin->IsEnabled())
178   Вызывает DetailBuilder.HideCategory("DLC")
```

<a id="sym-958857"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0102

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 93 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0102()
```

Лямбда AST · строки 93–100

```
92 Захват лямбды — [GDKTargetSettings]
94 Объявляет — FString Result(TEXT("https://partner.microsoft.com/dashboard/"));
95 Если (GDKTargetSettings.IsValid() && GDKTargetSettings->StoreId.Len() == 12 )
97   Обновляет Result операцией += с FString::Printf(TEXT("products/%s/"), *GDKTargetSettings->StoreId)
99 Возвращает Result
```

<a id="sym-958858"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0202

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 109 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0202()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [=]
109 Возвращает FText::FromString(*PartnerCenterURL())
```

<a id="sym-958859"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0302

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 110 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0302()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [=]
110 Вызывает FPlatformProcess::LaunchURL(*PartnerCenterURL(), nullptr, nullptr)
```

<a id="sym-958860"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0402

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 115 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0402()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [GDKTargetSettings]
116 Возвращает GDKTargetSettings.IsValid() ? FString::Printf(TEXT("msxbox://game/?productid=%s"), *GDKTargetSettings->StoreId) : TEXT("")
```

<a id="sym-958861"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0502

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 119 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0502()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [GDKTargetSettings]
120 Возвращает GDKTargetSettings.IsValid() ? FString::Printf(TEXT("ms-windows-store://pdp/?productid=%s"), *GDKTargetSettings->StoreId) : TEXT("")
```

<a id="sym-958862"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0602

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 123 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0602()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [GDKTargetSettings]
124 Возвращает (GDKTargetSettings.IsValid() && GDKTargetSettings->StoreId.Len() == 12 ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-958863"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0702

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 135 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0702()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [=]
135 Вызывает FPlatformProcess::LaunchURL(*XboxStoreURL(), nullptr, nullptr)
```

<a id="sym-958864"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0802

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 147 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0802()
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [=]
147 Вызывает FPlatformProcess::LaunchURL(*WindowsStoreURL(), nullptr, nullptr)
```

<a id="sym-958865"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0902

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 165 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0902()
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this, GDKTargetSettings]
165 Возвращает !IsGDKConfigured(GDKTargetSettings.Get()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-958866"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0a02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 166 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0a02()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [this]
166 Возвращает !PartnerCenterProductWindow.IsValid() && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter()
```

<a id="sym-958867"></a>

## FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0b02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 168 · function

```
FGDKTargetSettingsDetails::CustomizeDetails::__anond85d365f0b02()
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this, GDKTargetSettings, PropertyUtilities]
169 Вызывает OnClickUpdateFromPartnerCenter(GDKTargetSettings.Get(), PropertyUtilities)
170 Возвращает FReply::Handled()
```

<a id="sym-958868"></a>

## FGDKTargetSettingsDetails::AddGettingStartedItems

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 184 · function

```
void FGDKTargetSettingsDetails::AddGettingStartedItems(TWeakObjectPtr<UGDKTargetSettings> GDKTargetSettings,TSharedPtr<SHorizontalBox> PartnerCenterBox,const TSharedRef<IPropertyUtilities> PropertyUtilities)
```

AST · строки 184–243

```
186 Объявляет — TSharedPtr<SHorizontalBox> GettingStartedBox;
188 Операция — PartnerCenterBox->AddSlot() [ SNew(SBorder) .BorderBackgroundColor(FColorList::SteelBlue) .BorderImage(FAppStyle::GetBrush("ToolPanel.LightGroupBorder")) .Visibility_Lambda([this, GDKTargetSettings]() { return IsGDKConfigured(GDKTargetSettings.Get()) ? EVisibility::Collapsed : EVisibility::Visible; }) .Padding(8.0f) [ SAssignNew(GettingStartedBox, SHorizontalBox) // Status icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.WarningIcon")) ] // Notice + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(16.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("NotConfiguredLabel", "This project has not been configured for this platform yet. You can associate your game with Partner Center to get started.")) ] // Store Association Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ImportFromPartnerCenterLabel", "Associate With Partner Center")) .ToolTipText(LOCTEXT("ImportFromPartnerCenterTooltip", "Connect to Partner Center to display a list of products, and select one to associate with this game")) .ButtonStyle(FAppStyle::Get(), "Button") .IsEnabled_Lambda([this]() { return !PartnerCenterProductWindow.IsValid() && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter(); } ) .OnClicked_Lambda([this, GDKTargetSettings, PropertyUtilities]() { OnClickUpdateFromPartnerCenter(GDKTargetSettings.Get(), PropertyUtilities); return FReply::Handled(); }) ] ] ]
239 Если (GettingStartedBox.IsValid())
241   Вызывает AddAdditionalGettingStartedItems(GettingStartedBox, GDKTargetSettings, PropertyUtilities)
```

<a id="sym-958869"></a>

## FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0c02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 193 · function

```
FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0c02()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this, GDKTargetSettings]
193 Возвращает IsGDKConfigured(GDKTargetSettings.Get()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-958870"></a>

## FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0d02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 229 · function

```
FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0d02()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [this]
229 Возвращает !PartnerCenterProductWindow.IsValid() && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter()
```

<a id="sym-958871"></a>

## FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0e02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 231 · function

```
FGDKTargetSettingsDetails::AddGettingStartedItems::__anond85d365f0e02()
```

Лямбда AST · строки 231–234

```
230 Захват лямбды — [this, GDKTargetSettings, PropertyUtilities]
232 Вызывает OnClickUpdateFromPartnerCenter(GDKTargetSettings.Get(), PropertyUtilities)
233 Возвращает FReply::Handled()
```

<a id="sym-958872"></a>

## FGDKTargetSettingsDetails::IsGDKConfigured

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 246 · function

```
bool FGDKTargetSettingsDetails::IsGDKConfigured(UGDKTargetSettings * GDKTargetSettings) const
```

AST · строки 246–249

```
248 Возвращает (GDKTargetSettings == nullptr || GDKTargetSettings->TitleId.Len() > 0 || GDKTargetSettings->PrimaryServiceConfigId.Len() > 0 || GDKTargetSettings->StoreId.Len() > 0 || GDKTargetSettings->PackageName.Len() > 0)
```

<a id="sym-958873"></a>

## FGDKTargetSettingsDetails::NotifyPropertyChanged

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 251 · function

```
void FGDKTargetSettingsDetails::NotifyPropertyChanged(FProperty * Property,UObject * OwnerObject,const TSharedRef<class IPropertyUtilities> PropertyUtilities) const
```

AST · строки 251–266

```
254 Объявляет — FNotifyHook* NotifyHook = PropertyUtilities->GetNotifyHook();
255 Если (NotifyHook != nullptr)
257   Объявляет — TArray<const UObject*> NotifyTopLevelObjects;
258   Вызывает NotifyTopLevelObjects.Add(OwnerObject)
260   Объявляет — FEditPropertyChain PropertyChain;
261   Вызывает PropertyChain.AddHead(Property)
263   Объявляет — FPropertyChangedEvent ChangeEvent(Property, EPropertyChangeType::ValueSet, MakeArrayView(NotifyTopLevelObjects));
264   Вызывает NotifyHook->NotifyPostChange(ChangeEvent, &PropertyChain)
```

<a id="sym-958874"></a>

## FGDKTargetSettingsDetails::NotifyPropertyChanged

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 268 · function

```
void FGDKTargetSettingsDetails::NotifyPropertyChanged(FName PropertyName,UObject * OwnerObject,const TSharedRef<class IPropertyUtilities> PropertyUtilities) const
```

AST · строки 268–275

```
270 Объявляет — FProperty* Property = FindFProperty<FProperty>( OwnerObject->GetClass(), PropertyName );
271 Если (Property != nullptr)
273   Вызывает NotifyPropertyChanged(Property, OwnerObject, PropertyUtilities)
```

<a id="sym-958875"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 294 · function

```
void FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter(UGDKTargetSettings * GDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

AST · строки 294–473

```
296 Если (IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter())
298   Завершает вызов без значения
300 Вызывает check(!PartnerCenterProductWindow.IsValid())
303 Операция — typedef TSharedPtr<IGDKPlatformEditorModule::FPartnerCenterProduct> FProductPtr;
304 Операция — typedef SListView<FProductPtr> SProductListView;
307 Объявляет — auto OnGenerateRow = []( FProductPtr Product, const TSharedRef<STableViewBase>& OwnerTable ) { const FString DisplayName = Product->FindRef(TEXT("PackageDisplayName")); const FString PackageName = Product->FindRef(TEXT("PackageName")); return SNew(STableRow<FProductPtr>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.4) [ SNew(STextBlock).Text(FText::FromString(DisplayName)) ] +SHorizontalBox::Slot() .FillWidth(0.6) [ SNew(STextBlock).Text(FText::FromString(PackageName)) ] ]; };
330 Записывает в PartnerCenterProductWindow значение SNew(SWindow) .Title( LOCTEXT("PartnerCenterAssociate","Partner Center Association")) .ClientSize(FVector2D(500,600)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::UserSized )
337 Вызывает PartnerCenterProductWindow->GetOnWindowClosedEvent().AddLambda( [this](const TSharedRef<SWindow>&) { IGDKPlatformEditorModule::Get().CancelQueryPartnerCenter(); PartnerCenterProductWindow.Reset(); })
345 Объявляет — TSharedPtr<SProductListView> ListView;
346 Объявляет — TSharedPtr<SWidgetSwitcher> WidgetSwitcher;
348 Вызывает PartnerCenterProductWindow->SetContent( SNew(SBorder) .Padding(FMargin(8.0f, 8.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0) [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) // progress spinner +SWidgetSwitcher::Slot() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SThrobber) ] ] // product selection listbox +SWidgetSwitcher::Slot() [ SAssignNew(ListView, SProductListView) .ListItemsSource( IGDKPlatformEditorModule::Get().GetPartnerCenterProducts() ) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow_Lambda(OnGenerateRow) ] ] // button area +SVerticalBox::Slot() .Padding(8,4) .AutoHeight() [ // ok button SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("OkButtonLabel", "Ok")) .IsEnabled_Lambda( [ListView]() { return (ListView->GetNumItemsSelected() != 0) && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter(); } ) .OnClicked_Lambda( [=, this]() { const FProductPtr Product = ListView->GetSelectedItems()[0]; UpdatePartnerCenterData( GDKTargetSettings, *Product, PropertyUtilities ); PartnerCenterProductWindow->RequestDestroyWindow(); PartnerCenterProductWindow.Reset(); return FReply::Handled(); }) ] // cancel button +SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { PartnerCenterProductWindow->RequestDestroyWindow(); PartnerCenterProductWindow.Reset(); return FReply::Handled(); }) ] ] ] )
430 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>( "MainFrame" );
431 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
432 Если ( ParentWindow.IsValid() )
434   Вызывает FSlateApplication::Get().AddModalWindow(PartnerCenterProductWindow.ToSharedRef(), ParentWindow.ToSharedRef(), true)
435   Вызывает PartnerCenterProductWindow->ShowWindow()
437 Иначе
439   Вызывает FSlateApplication::Get().AddWindow(PartnerCenterProductWindow.ToSharedRef())
443 Объявляет — auto OnPartnerCenterQueryComplete = [this,GDKTargetSettings,ListView,WidgetSwitcher](bool bSuccess) { // show the list view and refresh it WidgetSwitcher->SetActiveWidgetIndex(1); ListView->RequestListRefresh(); if (bSuccess) { // find the currently selected item const FProductPtr* CurrentProduct = IGDKPlatformEditorModule::Get().GetPartnerCenterProducts()->FindByPredicate( [GDKTargetSettings]( const FProductPtr Product ) { const FString* StoreId = Product->Find(TEXT("StoreId")); return (StoreId != nullptr) && StoreId->Equals(GDKTargetSettings->StoreId); }); if (CurrentProduct && CurrentProduct->IsValid()) { ListView->SetSelection( *CurrentProduct ); } } else { // close the window PartnerCenterProductWindow->RequestDestroyWindow(); PartnerCenterProductWindow.Reset(); } };
471 Вызывает WidgetSwitcher->SetActiveWidgetIndex(0)
472 Вызывает IGDKPlatformEditorModule::Get().PartnerCenterQueryProductsAsync(OnPartnerCenterQueryComplete)
```

<a id="sym-958876"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f0f02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 308 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f0f02( FProductPtr Product, const TSharedRef<STableViewBase>& OwnerTable )
```

Лямбда AST · строки 308–326

```
307 Захват лямбды — []
309 Объявляет — const FString DisplayName = Product->FindRef(TEXT("PackageDisplayName"));
310 Объявляет — const FString PackageName = Product->FindRef(TEXT("PackageName"));
311 Возвращает SNew(STableRow<FProductPtr>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.4) [ SNew(STextBlock).Text(FText::FromString(DisplayName)) ] +SHorizontalBox::Slot() .FillWidth(0.6) [ SNew(STextBlock).Text(FText::FromString(PackageName)) ] ]
```

<a id="sym-958877"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1002

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 338 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1002(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 338–342

```
337 Захват лямбды — [this]
339 Вызывает IGDKPlatformEditorModule::Get().CancelQueryPartnerCenter()
340 Вызывает PartnerCenterProductWindow.Reset()
```

<a id="sym-958878"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1102

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 396 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1102()
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — [ListView]
396 Возвращает (ListView->GetNumItemsSelected() != 0) && !IGDKPlatformEditorModule::Get().IsQueryingPartnerCenter()
```

<a id="sym-958879"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1202

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 398 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1202()
```

Лямбда AST · строки 398–404

```
397 Захват лямбды — [=, this]
399 Объявляет — const FProductPtr Product = ListView->GetSelectedItems()[0];
400 Вызывает UpdatePartnerCenterData( GDKTargetSettings, *Product, PropertyUtilities )
401 Вызывает PartnerCenterProductWindow->RequestDestroyWindow()
402 Вызывает PartnerCenterProductWindow.Reset()
403 Возвращает FReply::Handled()
```

<a id="sym-958880"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1302

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 419 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1302()
```

Лямбда AST · строки 419–423

```
418 Захват лямбды — [this]
420 Вызывает PartnerCenterProductWindow->RequestDestroyWindow()
421 Вызывает PartnerCenterProductWindow.Reset()
422 Возвращает FReply::Handled()
```

<a id="sym-958881"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1402

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 444 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1402(bool bSuccess)
```

Лямбда AST · строки 444–468

```
443 Захват лямбды — [this,GDKTargetSettings,ListView,WidgetSwitcher]
446 Вызывает WidgetSwitcher->SetActiveWidgetIndex(1)
447 Вызывает ListView->RequestListRefresh()
449 Если (bSuccess)
452   Объявляет — const FProductPtr* CurrentProduct = IGDKPlatformEditorModule::Get().GetPartnerCenterProducts()->FindByPredicate( [GDKTargetSettings]( const FProductPtr Product ) { const FString* StoreId = Product->Find(TEXT("StoreId")); return (StoreId != nullptr) && StoreId->Equals(GDKTargetSettings->StoreId); });
457   Если (CurrentProduct && CurrentProduct->IsValid())
459     Вызывает ListView->SetSelection( *CurrentProduct )
462 Иначе
465   Вызывает PartnerCenterProductWindow->RequestDestroyWindow()
466   Вызывает PartnerCenterProductWindow.Reset()
```

<a id="sym-958882"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1402::__anond85d365f1502

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 453 · function

```
FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter::__anond85d365f1402::__anond85d365f1502( const FProductPtr Product )
```

Лямбда AST · строки 453–456

```
452 Захват лямбды — [GDKTargetSettings]
454 Объявляет — const FString* StoreId = Product->Find(TEXT("StoreId"));
455 Возвращает (StoreId != nullptr) && StoreId->Equals(GDKTargetSettings->StoreId)
```

<a id="sym-958883"></a>

## FGDKTargetSettingsDetails::UpdatePartnerCenterData

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 477 · function

```
void FGDKTargetSettingsDetails::UpdatePartnerCenterData(UGDKTargetSettings * GDKTargetSettings,const IGDKPlatformEditorModule::FPartnerCenterProduct & Product,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

AST · строки 477–499

```
479 Объявляет — auto UpdateProperty = [this, Product, GDKTargetSettings, PropertyUtilities]( FString& Property, const FString& Key, FName MemberName ) { const FString* Value = Product.Find(Key); if (Value && !Value->IsEmpty() && !Value->Equals(Property)) { Property = *Value; NotifyPropertyChanged(MemberName, GDKTargetSettings, PropertyUtilities); } };
489 Вызывает UpdateProperty( GDKTargetSettings->TitleId, TEXT("TitleId"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, TitleId) )
490 Вызывает UpdateProperty( GDKTargetSettings->MSAAppId, TEXT("MSAAppId"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, MSAAppId) )
491 Вызывает UpdateProperty( GDKTargetSettings->StoreId, TEXT("StoreId"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, StoreId) )
492 Вызывает UpdateProperty( GDKTargetSettings->PackageName, TEXT("PackageName"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, PackageName) )
493 Вызывает UpdateProperty( GDKTargetSettings->PrimaryServiceConfigId, TEXT("PrimaryServiceConfigId"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, PrimaryServiceConfigId) )
494 Вызывает UpdateProperty( GDKTargetSettings->PublisherName, TEXT("PublisherName"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, PublisherName) )
495 Вызывает UpdateProperty( GDKTargetSettings->DefaultDisplayName, TEXT("PackageDisplayName"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, DefaultDisplayName) )
496 Вызывает UpdateProperty( GDKTargetSettings->ProductId, TEXT("ProductId"), GET_MEMBER_NAME_CHECKED(UGDKTargetSettings, ProductId) )
498 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-958884"></a>

## FGDKTargetSettingsDetails::UpdatePartnerCenterData::__anond85d365f1602

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 480 · function

```
FGDKTargetSettingsDetails::UpdatePartnerCenterData::__anond85d365f1602( FString& Property, const FString& Key, FName MemberName )
```

Лямбда AST · строки 480–487

```
479 Захват лямбды — [this, Product, GDKTargetSettings, PropertyUtilities]
481 Объявляет — const FString* Value = Product.Find(Key);
482 Если (Value && !Value->IsEmpty() && !Value->Equals(Property))
484   Записывает в Property значение *Value
485   Вызывает NotifyPropertyChanged(MemberName, GDKTargetSettings, PropertyUtilities)
```

<a id="sym-958885"></a>

## FGDKCultureResourceDetails::GetPickerPath

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 508 · function

```
FString FGDKCultureResourceDetails::GetPickerPath()
```

AST · строки 508–511

```
510 Возвращает FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)
```

<a id="sym-958886"></a>

## FGDKCultureResourceDetails::HandlePostExternalIconCopy

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 513 · function

```
bool FGDKCultureResourceDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

AST · строки 513–517

```
515 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InChosenImage))
516 Возвращает true
```

<a id="sym-958887"></a>

## FGDKCultureResourceDetails::GetDLCNameProperty

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 519 · function

```
TSharedPtr<IPropertyHandle> FGDKCultureResourceDetails::GetDLCNameProperty(TSharedPtr<IPropertyHandle> InStructPropertyHandle) const
```

AST · строки 519–543

```
521 Объявляет — TSharedPtr<IPropertyHandle> ParentPropertyHandle = InStructPropertyHandle->GetParentHandle();
524 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ParentPropertyHandle->GetChildHandle("DLCName", false);
525 Если (ChildHandle.IsValid())
527   Возвращает ChildHandle
531 Записывает в ParentPropertyHandle значение ParentPropertyHandle->GetParentHandle()
532 Записывает в ParentPropertyHandle значение ParentPropertyHandle.IsValid() ? ParentPropertyHandle->GetParentHandle() : nullptr
533 Если (ParentPropertyHandle.IsValid())
535   Записывает в ChildHandle значение ParentPropertyHandle->GetChildHandle("DLCName", false)
536   Если (ChildHandle.IsValid())
538     Возвращает ChildHandle
542 Возвращает nullptr
```

<a id="sym-958888"></a>

## FGDKCultureResourceDetails::CustomizeChildren

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 545 · function

```
void FGDKCultureResourceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 545–604

```
548 Объявляет — uint32 NumChildren;
549 Если (InStructPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
551   Цикл — for (uint32 Index = 0; Index < NumChildren; Index++)
553     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = InStructPropertyHandle->GetChildHandle(Index);
554     Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
559 Объявляет — TSharedPtr<IPropertyHandle> ParentPropertyHandle = InStructPropertyHandle->GetParentHandle();
560 Объявляет — TSharedPtr<IPropertyHandle> DLCNameHandle = GetDLCNameProperty(InStructPropertyHandle);
561 Объявляет — TSharedPtr<IPropertyHandle> StageIdHandle = ParentPropertyHandle->GetChildHandle("StageId", false);
562 Объявляет — FText PickImgLabel = StageIdHandle.IsValid() ? LOCTEXT("PickLocImgsLabel", "Application Images") : LOCTEXT("PickDefImgsLabel", "Application Images");
563 Объявляет — FText PickImgToolTip = StageIdHandle.IsValid() ? LOCTEXT("PickLocImgsTip", "Configure the language-specific images for the package") : LOCTEXT("PickDefImgsTip", "Configure the default images for the package");
565 Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .NameWidget [ SNew(STextBlock) .Text(PickImgLabel) .Font(StructCustomizationUtils.GetRegularFont()) .ToolTipText(PickImgToolTip) ] .ValueWidget [ SNew(SButton) .Text(LOCTEXT("PickAppImgBtnLabel","Configure...")) .ToolTipText(PickImgToolTip) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked_Lambda([this, InStructPropertyHandle]() { OnClickConfigureImages(InStructPropertyHandle); return FReply::Handled(); }) .IsEnabled_Lambda([=]() { // if these images belong to DLC, cannot click until the DLC name is selected FString DLCName; if (DLCNameHandle.IsValid() && (DLCNameHandle->GetValue(DLCName) == FPropertyAccess::Result::Success) && DLCName.IsEmpty()) { return false; } // default culture always clickable if (!StageIdHandle.IsValid()) { return true; } // otherwise, we must have stage id before this can be clicked FString StageId; return (StageIdHandle->GetValue(StageId) == FPropertyAccess::Result::Success) && !StageId.IsEmpty(); }) ]
```

<a id="sym-958889"></a>

## FGDKCultureResourceDetails::CustomizeChildren::__anond85d365f1702

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 580 · function

```
FGDKCultureResourceDetails::CustomizeChildren::__anond85d365f1702()
```

Лямбда AST · строки 580–583

```
579 Захват лямбды — [this, InStructPropertyHandle]
581 Вызывает OnClickConfigureImages(InStructPropertyHandle)
582 Возвращает FReply::Handled()
```

<a id="sym-958890"></a>

## FGDKCultureResourceDetails::CustomizeChildren::__anond85d365f1802

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 585 · function

```
FGDKCultureResourceDetails::CustomizeChildren::__anond85d365f1802()
```

Лямбда AST · строки 585–602

```
584 Захват лямбды — [=]
587 Объявляет — FString DLCName;
588 Если (DLCNameHandle.IsValid() && (DLCNameHandle->GetValue(DLCName) == FPropertyAccess::Result::Success) && DLCName.IsEmpty())
590   Возвращает false
594 Если (!StageIdHandle.IsValid())
596   Возвращает true
600 Объявляет — FString StageId;
601 Возвращает (StageIdHandle->GetValue(StageId) == FPropertyAccess::Result::Success) && !StageId.IsEmpty()
```

<a id="sym-958891"></a>

## FGDKCultureResourceDetails::OnClickConfigureImages

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 606 · function

```
void FGDKCultureResourceDetails::OnClickConfigureImages(TSharedRef<IPropertyHandle> InStructPropertyHandle)
```

AST · строки 606–848

```
609 Объявляет — const TCHAR* PlatformName = nullptr;
610 Объявляет — UGDKTargetSettings* TargetSettings = nullptr;
611 Объявляет — TArray<UObject*> OuterObjects;
612 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
613 Перебор — for (UObject* OuterObject : OuterObjects)
615   Записывает в TargetSettings значение Cast<UGDKTargetSettings>(OuterObject)
616   Если (TargetSettings != nullptr)
618     Записывает в PlatformName значение TargetSettings->GetPlatformName()
619     Выходит из ближайшего цикла или switch — break;
622 Если (PlatformName == nullptr)
624   Завершает вызов без значения
627 Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(FName(PlatformName));
628 Объявляет — bool bPlatformExtension = PlatformInfo.bIsConfidential;
629 Объявляет — FString IniPlatformName = PlatformInfo.IniPlatformName.ToString();
632 Объявляет — TSharedPtr<IPropertyHandle> ParentPropertyHandle = InStructPropertyHandle->GetParentHandle();
633 Объявляет — TSharedPtr<IPropertyHandle> StageIdHandle = ParentPropertyHandle->GetChildHandle("StageId", false);
635 Объявляет — FString OwnerName;
636 Объявляет — FString CultureId;
637 Объявляет — bool bIsDefaultCulture = true;
638 Если (StageIdHandle.IsValid())
640   Объявляет — FString StageId;
641   Если ((StageIdHandle->GetValue(StageId) == FPropertyAccess::Result::Success) && !StageId.IsEmpty())
644     Объявляет — const FString* CultureIdPtr = TargetSettings->StageIdOverrides.Find(StageId);
645     Записывает в CultureId значение CultureIdPtr ? *CultureIdPtr : StageId
646     Записывает в bIsDefaultCulture значение false
648   Иначе
651     Завершает вызов без значения
657 Объявляет — TSharedPtr<IPlugin> DLCPlugin;
658 Объявляет — TSharedPtr<IPropertyHandle> DLCNameHandle = GetDLCNameProperty(InStructPropertyHandle);
659 Если (DLCNameHandle.IsValid())
661   Объявляет — FString DLCName;
662   Если ((DLCNameHandle->GetValue(DLCName) == FPropertyAccess::Result::Success) && !DLCName.IsEmpty())
664     Записывает в DLCPlugin значение IPluginManager::Get().FindPlugin(DLCName)
668   Если (!DLCPlugin.IsValid())
670     Вызывает UE_LOGF(LogTemp, Error, "Plugin not found or not specified. %ls", *DLCName)
671     Завершает вызов без значения
676 Объявляет — FString MSGamingSupportResourcePath = FPaths::EngineDir() / GDKTargetSettingsDetailsConstants::EngineResourcePath;
677 Объявляет — TSharedPtr<IPlugin> MSGamingSupportPlugin = IPluginManager::Get().FindPlugin(TEXT("MSGamingSupport"));
678 Если (MSGamingSupportPlugin.IsValid())
680   Объявляет — FString PluginBaseDir = FPaths::GetPath(MSGamingSupportPlugin->GetDescriptorFileName());
681   Записывает в MSGamingSupportResourcePath значение PluginBaseDir / GDKTargetSettingsDetailsConstants::EngineResourcePath
685 Объявляет — FString DefaultResourcePath = "";
686 Если (bIsDefaultCulture)
688   Если (bPlatformExtension)
690     Записывает в DefaultResourcePath значение FPaths::EnginePlatformExtensionDir(PlatformName) / GDKTargetSettingsDetailsConstants::EngineResourcePath
692   Иначе
694     Записывает в DefaultResourcePath значение MSGamingSupportResourcePath
697 Иначе
699   Если (bPlatformExtension)
701     Записывает в DefaultResourcePath значение FPaths::ProjectPlatformExtensionDir(PlatformName) / GDKTargetSettingsDetailsConstants::BuildResourcePath
703   Иначе
705     Записывает в DefaultResourcePath значение FPaths::ProjectDir() / TEXT("Build") / IniPlatformName / TEXT("MSGaming/Resources")
708 Записывает в DefaultResourcePath значение FPaths::ConvertRelativePathToFull(DefaultResourcePath)
711 Объявляет — FString TargetResourcePath = "";
712 Если (DLCPlugin.IsValid())
714   Если (bPlatformExtension)
716     Записывает в TargetResourcePath значение DLCPlugin->GetBaseDir() / TEXT("Platforms") / PlatformName / GDKTargetSettingsDetailsConstants::BuildResourcePath
718   Иначе
720     Записывает в TargetResourcePath значение DLCPlugin->GetBaseDir() / TEXT("Build") / IniPlatformName / TEXT("MSGaming/Resources")
723 Иначе
725   Если (bPlatformExtension)
727     Записывает в TargetResourcePath значение FPaths::ProjectPlatformExtensionDir(PlatformName) / GDKTargetSettingsDetailsConstants::BuildResourcePath
729   Иначе
731     Записывает в TargetResourcePath значение FPaths::ProjectDir() / TEXT("Build") / IniPlatformName / TEXT("MSGaming/Resources")
735 Если (!bIsDefaultCulture)
737   Обновляет TargetResourcePath операцией /= с CultureId
739 Записывает в TargetResourcePath значение FPaths::ConvertRelativePathToFull(TargetResourcePath)
744 Объявляет — FText WindowTitle = LOCTEXT("PickAppImgDefault", "Default Packaging Images");
745 Если (!bIsDefaultCulture)
747   Объявляет — const FText CultureIdText = FText::FromString(CultureId);
748   Записывает в WindowTitle значение FText::Format(LOCTEXT("PickAppImgLocale", "Packaging Images For Locale \"{0}\""), CultureIdText)
752 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(600,800)) .SizingRule(ESizingRule::UserSized);
757 Объявляет — TSharedPtr<SScrollBox> ImagesBox;
758 Вызывает Window->SetContent( SNew(SBorder) .Padding(FMargin(8.0f, 8.0f)) [ // product selection listbox SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0) .Padding(5, 5) [ SAssignNew(ImagesBox, SScrollBox) ] // button area +SVerticalBox::Slot() .Padding(8,4) .AutoHeight() [ SNew(SHorizontalBox) // open resource images folder +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SHyperlink) .Text(LOCTEXT("OpenFolder", "Open Folder")) .ToolTipText(FText::FromString(TargetResourcePath)) .OnNavigate_Lambda( [TargetResourcePath]() { IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*TargetResourcePath); FPlatformProcess::ExploreFolder(*TargetResourcePath); }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("Close", "Close")) .OnClicked_Lambda( [=]() { Window->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] )
807 Объявляет — const FText AppSmLogoDesc(LOCTEXT("AppSmLogoLabel", "Application 44x44 Small Logo"));
808 Объявляет — const FString AppSmLogo_TargetImagePath(TargetResourcePath / "SmallLogo.png");
809 Объявляет — const FString AppSmLogo_DefaultImagePath(DefaultResourcePath / "SmallLogo.png");
810 Вызывает AddImagePickerRow(ImagesBox, AppSmLogoDesc, AppSmLogo_DefaultImagePath, AppSmLogo_TargetImagePath, 44, 44)
813 Объявляет — const FText StoreLogoDesc(LOCTEXT("StoreLogoLabel", "Store 100x100 Logo"));
814 Объявляет — const FString StoreLogo_TargetImagePath(TargetResourcePath / "StoreLogo.png");
815 Объявляет — const FString StoreLogo_DefaultImagePath(DefaultResourcePath / "StoreLogo.png");
816 Вызывает AddImagePickerRow(ImagesBox, StoreLogoDesc, StoreLogo_DefaultImagePath, StoreLogo_TargetImagePath, 100, 100)
819 Объявляет — const FText AppLogoDesc(LOCTEXT("AppLogoLabel", "Application 150x150 Logo"));
820 Объявляет — const FString AppLogo_TargetImagePath(TargetResourcePath / "Logo.png");
821 Объявляет — const FString AppLogo_DefaultImagePath(DefaultResourcePath / "Logo.png");
822 Вызывает AddImagePickerRow(ImagesBox, AppLogoDesc, AppLogo_DefaultImagePath, AppLogo_TargetImagePath, 150, 150)
825 Объявляет — const FText AppLgLogoDesc(LOCTEXT("AppLargeLogoLabel", "Application 480x480 Large Logo"));
826 Объявляет — const FString AppLgLogo_TargetImagePath(TargetResourcePath / "Square480x480Logo.png");
827 Объявляет — const FString AppLgLogo_DefaultImagePath(DefaultResourcePath / "Square480x480Logo.png");
828 Вызывает AddImagePickerRow(ImagesBox, AppLgLogoDesc, AppLgLogo_DefaultImagePath, AppLgLogo_TargetImagePath, 480, 480)
831 Объявляет — const FText AppSplashDesc(LOCTEXT("AppSplashLabel", "Application 1920x1080 Splash Screen"));
832 Объявляет — const FString AppSplash_TargetImagePath(TargetResourcePath / "SplashScreen.png");
833 Объявляет — const FString AppSplash_DefaultImagePath(DefaultResourcePath / "SplashScreen.png");
834 Вызывает AddImagePickerRow(ImagesBox, AppSplashDesc, AppSplash_DefaultImagePath, AppSplash_TargetImagePath, 1920, 1080)
838 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
839 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
840 Если (ParentWindow.IsValid())
842   Вызывает FSlateApplication::Get().AddModalWindow(Window.ToSharedRef(), ParentWindow.ToSharedRef())
844 Иначе
846   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
```

<a id="sym-958892"></a>

## FGDKCultureResourceDetails::OnClickConfigureImages::__anond85d365f1902

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 786 · function

```
FGDKCultureResourceDetails::OnClickConfigureImages::__anond85d365f1902()
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [TargetResourcePath]
786 Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*TargetResourcePath)
786 Вызывает FPlatformProcess::ExploreFolder(*TargetResourcePath)
```

<a id="sym-958893"></a>

## FGDKCultureResourceDetails::OnClickConfigureImages::__anond85d365f1a02

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 796 · function

```
FGDKCultureResourceDetails::OnClickConfigureImages::__anond85d365f1a02()
```

Лямбда AST · строки 796–799

```
795 Захват лямбды — [=]
797 Вызывает Window->RequestDestroyWindow()
798 Возвращает FReply::Handled()
```

<a id="sym-958894"></a>

## FGDKCultureResourceDetails::AddImagePickerRow

Source/Developer/Microsoft/GDKPlatformEditor/Private/GDKTargetSettingsDetails.cpp, строка 853 · function

```
void FGDKCultureResourceDetails::AddImagePickerRow(TSharedPtr<class SScrollBox> ImagesBox,const FText & ImageDescription,const FString & DefaultImagePath,const FString & TargetImagePath,int32 ImageWidth,int32 ImageHeight)
```

AST · строки 853–876

```
855 Объявляет — TArray<FString> ImageExtensions;
856 Вызывает ImageExtensions.Add(TEXT("png"))
858 Операция — ImagesBox->AddSlot() [ SNew(STextBlock) .Text(ImageDescription) ]
864 Операция — ImagesBox->AddSlot() .Padding(4,0,4,16) [ SNew(SExternalImageReference, DefaultImagePath, TargetImagePath) .FileDescription(ImageDescription) .RequiredSize(FIntPoint(ImageWidth, ImageHeight)) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FGDKCultureResourceDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FGDKCultureResourceDetails::HandlePostExternalIconCopy)) .DeleteTargetWhenDefaultChosen(true) .FileExtensions(ImageExtensions) .DeletePreviousTargetWhenExtensionChanges(true) ]
```

<a id="sym-958895"></a>

## IGDKPlatformEditorModule::Get

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKPlatformEditorModule.h, строка 15 · function

```
IGDKPlatformEditorModule & IGDKPlatformEditorModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<IGDKPlatformEditorModule>("GDKPlatformEditor")
```

<a id="sym-958896"></a>

## IGDKPlatformEditorModule::PartnerCenterQueryProductsAsync

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKPlatformEditorModule.h, строка 22 · prototype

```
void IGDKPlatformEditorModule::PartnerCenterQueryProductsAsync(TFunction<void (bool)> OnComplete)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958897"></a>

## IGDKPlatformEditorModule::GetPartnerCenterProducts

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKPlatformEditorModule.h, строка 23 · prototype

```
const TArray<TSharedPtr<FPartnerCenterProduct>> * IGDKPlatformEditorModule::GetPartnerCenterProducts()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958898"></a>

## IGDKPlatformEditorModule::IsQueryingPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKPlatformEditorModule.h, строка 25 · prototype

```
bool IGDKPlatformEditorModule::IsQueryingPartnerCenter() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958899"></a>

## IGDKPlatformEditorModule::CancelQueryPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKPlatformEditorModule.h, строка 26 · prototype

```
void IGDKPlatformEditorModule::CancelQueryPartnerCenter()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-958900"></a>

## FGDKPackageStringResources::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 29 · prototype

```
FGDKPackageStringResources::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958901"></a>

## FGDKLocalizedPackageResources::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 47 · prototype

```
FGDKLocalizedPackageResources::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958902"></a>

## FGDKCustomChunkMapping::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 76 · prototype

```
FGDKCustomChunkMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958903"></a>

## FGDKIntelligentDeliveryChunk::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 96 · prototype

```
FGDKIntelligentDeliveryChunk::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958904"></a>

## FGDKLocalizedIntelligentDeliveryFeatureResource::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 123 · prototype

```
FGDKLocalizedIntelligentDeliveryFeatureResource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958905"></a>

## FGDKIntelligentDeliveryFeature::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 138 · prototype

```
FGDKIntelligentDeliveryFeature::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958906"></a>

## FGDKIntelligentDeliveryRecipe::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 164 · prototype

```
FGDKIntelligentDeliveryRecipe::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958907"></a>

## FGDKDLCPackageStringResources::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 185 · prototype

```
FGDKDLCPackageStringResources::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958908"></a>

## FGDKDLCPackage::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 200 · prototype

```
FGDKDLCPackage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958909"></a>

## FGDKDLCChunk::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 235 · prototype

```
FGDKDLCChunk::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958910"></a>

## FGDKDLCPlugins::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 249 · prototype

```
FGDKDLCPlugins::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958911"></a>

## FGDKUriActivationProtocol::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 264 · prototype

```
FGDKUriActivationProtocol::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958912"></a>

## FGDKCustomInstallCommand::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 294 · prototype

```
FGDKCustomInstallCommand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958913"></a>

## FGDKCustomInstallAction::GENERATED_USTRUCT_BODY

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 308 · prototype

```
FGDKCustomInstallAction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-958914"></a>

## UGDKTargetSettings::GetPlatformName

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 341 · prototype

```
const TCHAR * UGDKTargetSettings::GetPlatformName() const
```

Явное объявление · строки 341–341

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-958915"></a>

## UGDKTargetSettings::CanEditProductId

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 411 · prototype

```
UE_API bool UGDKTargetSettings::CanEditProductId() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958854)

<a id="sym-958916"></a>

## UGDKTargetSettings::GetKnownDeviceTypes

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 449 · prototype

```
UE_API TArray<FString> UGDKTargetSettings::GetKnownDeviceTypes()
```

[Разбор связанной реализации](symbols-0959.md#sym-958849)

Комментарий исходника

```
UI helper functions to get the list of known devices, used by FGDKIntelligentDeliveryRecipe & FGDKIntelligentDeliveryChunk
```

<a id="sym-958917"></a>

## UGDKTargetSettings::GetKnownIntelligentDeliveryFeatures

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 453 · prototype

```
UE_API TArray<FString> UGDKTargetSettings::GetKnownIntelligentDeliveryFeatures()
```

[Разбор связанной реализации](symbols-0959.md#sym-958850)

Комментарий исходника

```
UI helper function to get the list of known features, used by FGDKIntelligentDeliveryRecipe
```

<a id="sym-958918"></a>

## UGDKTargetSettings::GetKnownCultureStageIds

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 457 · prototype

```
UE_API TArray<FString> UGDKTargetSettings::GetKnownCultureStageIds()
```

[Разбор связанной реализации](symbols-0959.md#sym-958851)

Комментарий исходника

```
UI helper function to get the list of known culture StageIDs, used by FGDKIntelligentDeliveryChunk
```

<a id="sym-958919"></a>

## UGDKTargetSettings::GetKnownDLCNames

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 461 · prototype

```
UE_API TArray<FString> UGDKTargetSettings::GetKnownDLCNames()
```

[Разбор связанной реализации](symbols-0959.md#sym-958853)

Комментарий исходника

```
UI helper function to get the list of DLC packages
```

<a id="sym-958920"></a>

## UGDKTargetSettings::GetKnownDLCPlugins

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettings.h, строка 465 · prototype

```
UE_API TArray<FString> UGDKTargetSettings::GetKnownDLCPlugins()
```

[Разбор связанной реализации](symbols-0959.md#sym-958852)

Комментарий исходника

```
UI helper function to get the list of known DLC plugins
```

<a id="sym-958921"></a>

## FGDKTargetSettingsDetails::FGDKTargetSettingsDetails

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 19 · prototype

```
UE_API FGDKTargetSettingsDetails::FGDKTargetSettingsDetails(const TCHAR * InPlatformName)
```

[Разбор связанной реализации](symbols-0959.md#sym-958855)

<a id="sym-958922"></a>

## FGDKTargetSettingsDetails::CustomizeDetails

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 22 · prototype

```
UE_API void FGDKTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0959.md#sym-958856)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-958923"></a>

## FGDKTargetSettingsDetails::NotifyPropertyChanged

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 25 · prototype

```
UE_API void FGDKTargetSettingsDetails::NotifyPropertyChanged(FProperty * Property,UObject * OwnerObject,const TSharedRef<class IPropertyUtilities> PropertyUtilities) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958873)

<a id="sym-958924"></a>

## FGDKTargetSettingsDetails::NotifyPropertyChanged

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 26 · prototype

```
UE_API void FGDKTargetSettingsDetails::NotifyPropertyChanged(FName PropertyName,UObject * OwnerObject,const TSharedRef<class IPropertyUtilities> PropertyUtilities) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958874)

<a id="sym-958925"></a>

## FGDKTargetSettingsDetails::AddAdditionalPlatformItems

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 28 · function

```
void FGDKTargetSettingsDetails::AddAdditionalPlatformItems(TSharedPtr<class SHorizontalBox> PartnerCenterBox,TWeakObjectPtr<class UGDKTargetSettings> GDKTargetSettings)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-958926"></a>

## FGDKTargetSettingsDetails::AddAdditionalGettingStartedItems

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 29 · function

```
void FGDKTargetSettingsDetails::AddAdditionalGettingStartedItems(TSharedPtr<class SHorizontalBox> GettingStartedBox,TWeakObjectPtr<class UGDKTargetSettings> GDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-958927"></a>

## FGDKTargetSettingsDetails::IsGDKConfigured

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 31 · prototype

```
UE_API bool FGDKTargetSettingsDetails::IsGDKConfigured(class UGDKTargetSettings * GDKTargetSettings) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958872)

<a id="sym-958928"></a>

## FGDKTargetSettingsDetails::AddGettingStartedItems

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 36 · prototype

```
UE_API void FGDKTargetSettingsDetails::AddGettingStartedItems(TWeakObjectPtr<class UGDKTargetSettings> GDKTargetSettings,TSharedPtr<class SHorizontalBox> PartnerCenterBox,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0959.md#sym-958868)

<a id="sym-958929"></a>

## FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 37 · prototype

```
UE_API void FGDKTargetSettingsDetails::OnClickUpdateFromPartnerCenter(UGDKTargetSettings * GDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0959.md#sym-958875)

<a id="sym-958930"></a>

## FGDKTargetSettingsDetails::UpdatePartnerCenterData

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 38 · prototype

```
UE_API void FGDKTargetSettingsDetails::UpdatePartnerCenterData(class UGDKTargetSettings * GDKTargetSettings,const IGDKPlatformEditorModule::FPartnerCenterProduct & Product,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0959.md#sym-958883)

<a id="sym-958931"></a>

## FGDKCultureResourceDetails::MakeInstance

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 46 · function

```
TSharedRef<IPropertyTypeCustomization> FGDKCultureResourceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGDKCultureResourceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает MakeShareable(new FGDKCultureResourceDetails)
```

<a id="sym-958932"></a>

## FGDKCultureResourceDetails::CustomizeHeader

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 52 · function

```
void FGDKCultureResourceDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-958933"></a>

## FGDKCultureResourceDetails::CustomizeChildren

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 55 · prototype

```
void FGDKCultureResourceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0959.md#sym-958888)

Комментарий исходника

```
Overridden display image customization options for packaging
```

<a id="sym-958934"></a>

## FGDKCultureResourceDetails::OnClickConfigureImages

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 59 · prototype

```
void FGDKCultureResourceDetails::OnClickConfigureImages(TSharedRef<IPropertyHandle> InStructPropertyHandle)
```

[Разбор связанной реализации](symbols-0959.md#sym-958891)

Комментарий исходника

```
Displays a dialog to set up the images for the given culture
```

<a id="sym-958935"></a>

## FGDKCultureResourceDetails::AddImagePickerRow

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 62 · prototype

```
void FGDKCultureResourceDetails::AddImagePickerRow(TSharedPtr<class SScrollBox> ImagesBox,const FText & ImageDescription,const FString & DefaultImagePath,const FString & TargetImagePath,int32 ImageWidth,int32 ImageHeight)
```

[Разбор связанной реализации](symbols-0959.md#sym-958894)

Комментарий исходника

```
Creates a packaging image picker
```

<a id="sym-958936"></a>

## FGDKCultureResourceDetails::GetDLCNameProperty

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 65 · prototype

```
TSharedPtr<IPropertyHandle> FGDKCultureResourceDetails::GetDLCNameProperty(TSharedPtr<IPropertyHandle> InStructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958887)

<a id="sym-958937"></a>

## FGDKCultureResourceDetails::GetPickerPath

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 67 · prototype

```
FString FGDKCultureResourceDetails::GetPickerPath()
```

[Разбор связанной реализации](symbols-0959.md#sym-958885)

Комментарий исходника

```
Delegate handler to get the path to start picking from
```

<a id="sym-958938"></a>

## FGDKCultureResourceDetails::HandlePostExternalIconCopy

Source/Developer/Microsoft/GDKPlatformEditor/Public/GDKTargetSettingsDetails.h, строка 70 · prototype

```
bool FGDKCultureResourceDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-0959.md#sym-958886)

Комментарий исходника

```
Delegate handler to set the path to start picking from
```

<a id="sym-958939"></a>

## FBVHCluster::FBVHCluster

Source/Developer/NaniteBuilder/Private/BVHCluster.cpp, строка 5 · function

```
FBVHCluster::FBVHCluster(uint32 InNumElements,uint32 InMinPartitionSize,uint32 InMaxPartitionSize)
```

AST · строки 5–17

```
6 Инициализирует — : NumElements( InNumElements ) , MinPartitionSize( InMinPartitionSize ) , MaxPartitionSize( InMaxPartitionSize )
10 Вызывает Indexes.AddUninitialized( NumElements )
11 Цикл — for( uint32 i = 0; i < NumElements; i++ )
12   Записывает в Indexes[i] значение i
14 Вызывает SortedTo.AddUninitialized( NumElements )
15 Вызывает CostLeft.AddUninitialized( NumElements )
16 Вызывает CostRight.AddUninitialized( NumElements )
```

<a id="sym-958940"></a>

## FBVHCluster::FBVHCluster

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 12 · prototype

```
FBVHCluster::FBVHCluster(uint32 InNumElements,uint32 InMinPartitionSize,uint32 InMaxPartitionSize)
```

[Разбор связанной реализации](symbols-0959.md#sym-958939)

<a id="sym-958941"></a>

## FBVHCluster::Build

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 15 · prototype

```
void FBVHCluster::Build(const FGetBounds & GetBounds)
```

[Разбор связанной реализации](symbols-0959.md#sym-958945)

<a id="sym-958942"></a>

## FBVHCluster::Build

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 23 · prototype

```
void FBVHCluster::Build(uint32 Offset,uint32 Num,const FGetBounds & GetBounds)
```

[Разбор связанной реализации](symbols-0959.md#sym-958946)

<a id="sym-958943"></a>

## FBVHCluster::Split

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 25 · prototype

```
uint32 FBVHCluster::Split(uint32 Offset,uint32 Num,const FGetBounds & GetBounds)
```

[Разбор связанной реализации](symbols-0959.md#sym-958947)

<a id="sym-958944"></a>

## FBVHCluster::Sort

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 27 · prototype

```
void FBVHCluster::Sort(uint32 * RESTRICT Dst,uint32 * RESTRICT Src,uint32 Num,int32 Dim,const FGetBounds & GetBounds)
```

[Разбор связанной реализации](symbols-0959.md#sym-958948)

<a id="sym-958945"></a>

## FBVHCluster::Build

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 38 · function

```
void FBVHCluster::Build(const FGetBounds & GetBounds)
```

AST · строки 38–44

```
40 Вызывает Build( 0, NumElements, GetBounds )
42 Цикл — for( uint32 i = 0; i < NumElements; i++ )
43   Записывает в SortedTo[ Indexes[i] ] значение i
```

<a id="sym-958946"></a>

## FBVHCluster::Build

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 47 · function

```
void FBVHCluster::Build(uint32 Offset,uint32 Num,const FGetBounds & GetBounds)
```

AST · строки 47–63

```
49 Если ( Num <= MaxPartitionSize )
51   Вызывает Ranges.Add( { Offset, Offset + Num } )
52   Завершает вызов без значения
55 Объявляет — uint32 SplitIndex = Split( Offset, Num, GetBounds );
57 Объявляет — uint32 Num0 = SplitIndex + 1;
58 Объявляет — uint32 Num1 = Num - Num0;
59 Вызывает check( Num1 > 0 )
61 Вызывает Build( Offset, Num0, GetBounds )
62 Вызывает Build( Offset + Num0, Num1, GetBounds )
```

<a id="sym-958947"></a>

## FBVHCluster::Split

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 66 · function

```
uint32 FBVHCluster::Split(uint32 Offset,uint32 Num,const FGetBounds & GetBounds)
```

AST · строки 66–141

```
68 Объявляет — FVector3f LeastCost( MAX_flt );
69 Объявляет — FIntVector LeastCostSplit( -1 );
71 Объявляет — uint32* Unsorted = &Indexes[ Offset ];
72 Объявляет — uint32* Sorted = &SortedTo[ Offset ];
74 Цикл — for( int32 Dim = 0; Dim < 3; Dim++ )
76   Вызывает Sort( Sorted, Unsorted, Num, Dim, GetBounds )
78   Объявляет — FBounds3f Bounds;
81   Цикл — for( uint32 i = 0; i < Num; i++ )
83     Обновляет Bounds операцией += с GetBounds( Sorted[i] )
85     Объявляет — FVector3f Size = Bounds.Max - Bounds.Min;
86     Объявляет — float HalfSurfaceArea = Size.X * Size.Y + Size.X * Size.Z + Size.Y * Size.Z;
88     Объявляет — int32 Count = i + 1;
90     Записывает в CostLeft[ Offset + i ] значение (float)Count * Size.SizeSquared()
93   Записывает в Bounds значение FBounds3f()
96   Цикл — for( int32 i = Num - 1; i >= 0; i-- )
98     Обновляет Bounds операцией += с GetBounds( Sorted[i] )
100     Объявляет — FVector3f Size = Bounds.Max - Bounds.Min;
101     Объявляет — float HalfSurfaceArea = Size.X * Size.Y + Size.X * Size.Z + Size.Y * Size.Z;
103     Объявляет — int32 Count = Num - i - 1;
105     Записывает в CostRight[ Offset + i ] значение (float)Count * Size.SizeSquared()
108   Объявляет — uint32 NumPartitions = FMath::DivideAndRoundUp( Num, MaxPartitionSize );
111   Цикл — for( uint32 i = 0; i < Num - 1; i++ )
113     Объявляет — uint32 Num0 = i + 1;
114     Объявляет — uint32 Num1 = Num - Num0;
116     Объявляет — uint32 NumPartitions0 = FMath::DivideAndRoundUp( Num0, MaxPartitionSize );
117     Объявляет — uint32 NumPartitions1 = FMath::DivideAndRoundUp( Num1, MaxPartitionSize );
119     Если ( NumPartitions0 + NumPartitions1 == NumPartitions )
121       Объявляет — float Cost = CostLeft[ Offset + i ] + CostRight[ Offset + i + 1 ];
122       Если ( Cost < LeastCost[ Dim ] )
124         Записывает в LeastCost[ Dim ] значение Cost
125         Записывает в LeastCostSplit[ Dim ] значение i
130   Вызывает Swap( Sorted, Unsorted )
133 Объявляет — uint32 BestDim = FMath::Min3Index( LeastCost[0], LeastCost[1], LeastCost[2] );
134 Вызывает check( LeastCost[ BestDim ] > 0.0f )
136 Вызывает Sort( Sorted, Unsorted, Num, BestDim, GetBounds )
140 Возвращает LeastCostSplit[ BestDim ]
```

<a id="sym-958948"></a>

## FBVHCluster::Sort

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 144 · function

```
void FBVHCluster::Sort(uint32 * RESTRICT Dst,uint32 * RESTRICT Src,uint32 Num,int32 Dim,const FGetBounds & GetBounds)
```

Границы Ctags · строки 144–157

```
146 Вызывает RadixSort32( Dst, Src, Num, [ this, &GetBounds, Dim ]( uint32 Index ) { FBounds3f Bounds = GetBounds( Index ); union { float f; uint32 i; } Center; Center.f = 0.5f * ( Bounds.Min[ Dim ] + Bounds.Max[ Dim ] ); uint32 Mask = -int32( Center.i >> 31 ) | 0x80000000; return Center.i ^ Mask; } )
```

<a id="sym-958949"></a>

## FBVHCluster::Sort::__anon889ea5110102

Source/Developer/NaniteBuilder/Private/BVHCluster.h, строка 148 · function

```
FBVHCluster::Sort::__anon889ea5110102( uint32 Index )
```

Лямбда AST · строки 148–156

```
147 Захват лямбды — [ this, &GetBounds, Dim ]
149 Объявляет — FBounds3f Bounds = GetBounds( Index );
151 Объявляет — union { float f; uint32 i; } Center;
152 Записывает в Center.f значение 0.5f * ( Bounds.Min[ Dim ] + Bounds.Max[ Dim ] )
154 Объявляет — uint32 Mask = -int32( Center.i >> 31 ) | 0x80000000;
155 Возвращает Center.i ^ Mask
```

<a id="sym-958950"></a>

## Nanite::CorrectAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 18 · function

```
void Nanite::CorrectAttributes(float * Attributes)
```

AST · строки 18–51

```
20 Объявляет — float* AttributesPtr = Attributes;
22 Объявляет — FVector3f& Normal = *reinterpret_cast< FVector3f* >( AttributesPtr );
23 Вызывает Normal.Normalize()
24 Обновляет AttributesPtr операцией += с 3
26 Если ( bHasTangents )
28   Объявляет — FVector3f& TangentX = *reinterpret_cast< FVector3f* >( AttributesPtr );
29   Обновляет AttributesPtr операцией += с 3
31   Обновляет TangentX операцией -= с ( TangentX | Normal ) * Normal
32   Вызывает TangentX.Normalize()
34   Объявляет — float& TangentYSign = *AttributesPtr++;
35   Записывает в TangentYSign значение TangentYSign < 0.0f ? -1.0f : 1.0f
38 Если ( bHasCurveRadius )
40   Объявляет — float& CurveRadius = *reinterpret_cast< float* >( AttributesPtr );
41   Обновляет AttributesPtr операцией += с 1
44 Если ( bHasColors )
46   Объявляет — FLinearColor& Color = *reinterpret_cast< FLinearColor* >( AttributesPtr );
47   Обновляет AttributesPtr операцией += с 3
49   Записывает в Color значение Color.GetClamped()
```

<a id="sym-958951"></a>

## Nanite::CopyVertices

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 67 · function

```
void Nanite::CopyVertices(const FConstMeshBuildVertexView & InVerts,FVertexArray & OutVerts,int32 NewIndex,int32 OldIndex)
```

AST · строки 67–111

```
73 Записывает в OutVerts.GetPosition( NewIndex ) значение InVerts.Position[OldIndex]
74 Записывает в OutVerts.GetNormal( NewIndex ) значение InVerts.TangentZ[OldIndex]
76 Если ( OutVerts.Format.bHasTangents )
78   Объявляет — const float TangentYSign = ((InVerts.TangentZ[OldIndex] ^ InVerts.TangentX[OldIndex]) | InVerts.TangentY[OldIndex]);
79   Записывает в OutVerts.GetTangentX( NewIndex ) значение InVerts.TangentX[OldIndex]
80   Записывает в OutVerts.GetTangentYSign( NewIndex ) значение TangentYSign < 0.0f ? -1.0f : 1.0f
83 Если ( OutVerts.Format.bHasCurveRadius )
85   Записывает в OutVerts.GetCurveRadius( NewIndex ) значение InVerts.CurveRadius[OldIndex]
88 Если ( OutVerts.Format.bHasColors )
90   Записывает в OutVerts.GetColor( NewIndex ) значение InVerts.Color[OldIndex].ReinterpretAsLinear()
93 Если ( OutVerts.Format.NumTexCoords > 0 )
95   Объявляет — FVector2f* UVs = OutVerts.GetUVs( NewIndex );
96   Цикл — for( uint32 UVIndex = 0; UVIndex < OutVerts.Format.NumTexCoords; UVIndex++ )
98     Записывает в UVs[UVIndex] значение InVerts.UVs[UVIndex][OldIndex]
102 Если ( OutVerts.Format.NumBoneInfluences > 0 )
104   Объявляет — FVector2f* BoneInfluences = OutVerts.GetBoneInfluences(NewIndex);
105   Цикл — for (uint32 Influence = 0; Influence < OutVerts.Format.NumBoneInfluences; Influence++)
107     Записывает в BoneInfluences[Influence].X значение InVerts.BoneIndices[Influence][OldIndex]
108     Записывает в BoneInfluences[Influence].Y значение InVerts.BoneWeights[Influence][OldIndex]
```

<a id="sym-958952"></a>

## Nanite::SanitizeAndCorrectAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 113 · function

```
void Nanite::SanitizeAndCorrectAttributes(FVertexArray & OutVerts)
```

AST · строки 113–122

```
115 Вызывает OutVerts.Sanitize()
117 Цикл — for( uint32 VertIndex = 0; VertIndex < OutVerts.Num(); VertIndex++ )
120   Вызывает CorrectAttributesFunctions[ OutVerts.Format.bHasTangents ][ OutVerts.Format.bHasCurveRadius ][ OutVerts.Format.bHasColors ]( OutVerts.GetAttributes( VertIndex ) )
```

<a id="sym-958953"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 125 · function

```
Nanite::FCluster::FCluster(const FConstMeshBuildVertexView & InVerts,TArrayView<const FCurveIndex> InCurveIndexes,TArrayView<const int32> InMaterialIndexes,const FVertexFormat & InFormat,uint32 Begin,uint32 End,TArrayView<const uint32> SortedCurveIndexes)
```

AST с фрагментами · строки 125–187

```
133 Записывает в Verts.Format значение InFormat
134 Вызывает Verts.InitFormat()
136 Записывает в GUID значение (uint64(Begin) << 32) | End
138 Записывает в NumTris значение 0
139 Записывает в NumCurves значение End - Begin
141 Вызывает Verts.Reserve( FCluster::MaxNumSegmentPerCluster )
142 Вызывает CurveIndexes.Reserve( NumCurves )
143 Вызывает MaterialIndexes.Reserve( NumCurves )
144 Вызывает ExternalEdges.Empty()
145 Записывает в NumExternalEdges значение 0
147 Вызывает check(InMaterialIndexes.Num() == InCurveIndexes.Num())
149 Объявляет — TMap< uint32, uint32 > OldToNewIndex;
150 Вызывает OldToNewIndex.Reserve( NumCurves )
154 Объявляет — const FClusterCurveStats Stats = GetClusterCurveStats(InCurveIndexes, SortedCurveIndexes, Begin, End);
155 Вызывает check(Stats.MinPointPerCurve == Stats.MaxPointPerCurve)
156 Вызывает check(Stats.MinPointPerCurve >= 2)
158 Цикл — for( uint32 i = Begin; i < End; i++ )
160   Объявляет — const uint32 SortedCurveIndex = SortedCurveIndexes[i];
161   Объявляет — const FCurveIndex OldCurveIndex = InCurveIndexes[SortedCurveIndex];
163   Объявляет — uint32 NewCurveOffset = 0;
164   Цикл — for (uint32 VertIt=0;VertIt<OldCurveIndex.Count; ++VertIt)
166     Объявляет — const uint32 OldIndex = OldCurveIndex.Offset + VertIt;
167     Объявляет — const uint32 NewIndex = Verts.AddUninitialized();
168     Если (VertIt == 0)
170       Записывает в NewCurveOffset значение NewIndex
173     Вызывает CopyVertices(InVerts, Verts, NewIndex, OldIndex)
175   Объявляет — FCurveIndex NewCurveIndex;
176   Записывает в NewCurveIndex.Offset значение NewCurveOffset
177   Записывает в NewCurveIndex.Count значение OldCurveIndex.Count
179   Вызывает CurveIndexes.Add(NewCurveIndex)
180   Вызывает MaterialIndexes.Add(InMaterialIndexes[SortedCurveIndex])
183 Вызывает SanitizeAndCorrectAttributes(Verts)
184 Вызывает Bound()
186 Вызывает check(Verts.Num() <= FCluster::MaxNumSegmentPerCluster)
```

<a id="sym-958954"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 190 · function

```
Nanite::FCluster::FCluster(const FConstMeshBuildVertexView & InVerts,TArrayView<const uint32> InIndexes,TArrayView<const int32> InMaterialIndexes,const FVertexFormat & InFormat,uint32 Begin,uint32 End,TArrayView<const uint32> SortedIndexes,TArrayView<const uint32> SortedTo,const FAdjacency & Adjacency)
```

AST · строки 190–259

```
200 Записывает в Verts.Format значение InFormat
201 Вызывает Verts.InitFormat()
203 Записывает в GUID значение (uint64(Begin) << 32) | End
205 Записывает в NumTris значение End - Begin
206 Записывает в NumCurves значение 0
208 Вызывает Verts.Reserve( NumTris )
209 Вызывает Indexes.Reserve( 3 * NumTris )
210 Вызывает MaterialIndexes.Reserve( NumTris )
211 Вызывает ExternalEdges.Reserve( 3 * NumTris )
212 Записывает в NumExternalEdges значение 0
214 Вызывает check(InMaterialIndexes.Num() * 3 == InIndexes.Num())
216 Объявляет — TMap< uint32, uint32 > OldToNewIndex;
217 Вызывает OldToNewIndex.Reserve( NumTris )
219 Цикл — for( uint32 i = Begin; i < End; i++ )
221   Объявляет — uint32 TriIndex = SortedIndexes[i];
223   Цикл — for( uint32 k = 0; k < 3; k++ )
225     Объявляет — uint32 OldIndex = InIndexes[ TriIndex * 3 + k ];
226     Объявляет — uint32* NewIndexPtr = OldToNewIndex.Find( OldIndex );
227     Объявляет — uint32 NewIndex = NewIndexPtr ? *NewIndexPtr : ~0u;
229     Если ( NewIndex == ~0u )
231       Записывает в NewIndex значение Verts.AddUninitialized()
232       Вызывает OldToNewIndex.Add( OldIndex, NewIndex )
234       Вызывает CopyVertices(InVerts, Verts, NewIndex, OldIndex)
237     Вызывает Indexes.Add( NewIndex )
239     Объявляет — int32 EdgeIndex = TriIndex * 3 + k;
240     Объявляет — int32 AdjCount = 0;
242     Вызывает Adjacency.ForAll( EdgeIndex, [ &AdjCount, Begin, End, &SortedTo ]( int32 EdgeIndex, int32 AdjIndex ) { uint32 AdjTri = SortedTo[ AdjIndex / 3 ]; if( AdjTri < Begin || AdjTri >= End ) AdjCount++; } )
250     Вызывает ExternalEdges.Add( (uint8)FMath::Min<int32>(AdjCount, MAX_uint8) )
251     Обновляет NumExternalEdges операцией += с AdjCount != 0 ? 1 : 0
254   Вызывает MaterialIndexes.Add( InMaterialIndexes[ TriIndex ] )
257 Вызывает SanitizeAndCorrectAttributes(Verts)
258 Вызывает Bound()
```

<a id="sym-958955"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0102

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 244 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0102( int32 EdgeIndex, int32 AdjIndex )
```

Лямбда AST · строки 244–248

```
243 Захват лямбды — [ &AdjCount, Begin, End, &SortedTo ]
245 Объявляет — uint32 AdjTri = SortedTo[ AdjIndex / 3 ];
246 Если ( AdjTri < Begin || AdjTri >= End )
247   Операция — AdjCount++
```

<a id="sym-958956"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 262 · function

```
Nanite::FCluster::FCluster(FCluster & SrcCluster,uint32 Begin,uint32 End,TArrayView<const uint32> SortedIndexes,TArrayView<const uint32> SortedTo,const FAdjacency & Adjacency)
```

AST · строки 262–395

```
268 Инициализирует — : MipLevel( SrcCluster.MipLevel )
270 Записывает в GUID значение Murmur64( { SrcCluster.GUID, (uint64)Begin, (uint64)End } )
272 Объявляет — uint32 NumElements = End - Begin;
273 Вызывает check( NumElements <= ClusterSize )
275 Записывает в Verts.Format значение SrcCluster.Verts.Format
276 Вызывает Verts.InitFormat()
279 Если ( SrcCluster.NumTris )
281   Записывает в NumTris значение NumElements
283   Вызывает Verts.Reserve( NumElements )
284   Вызывает Indexes.Reserve( 3 * NumElements )
285   Вызывает MaterialIndexes.Reserve( NumElements )
286   Вызывает ExternalEdges.Reserve( 3 * NumElements )
287   Записывает в NumExternalEdges значение 0
289   Объявляет — TMap< uint32, uint32 > OldToNewIndex;
290   Вызывает OldToNewIndex.Reserve( NumTris )
292   Цикл — for( uint32 i = Begin; i < End; i++ )
294     Объявляет — uint32 TriIndex = SortedIndexes[i];
296     Цикл — for( uint32 k = 0; k < 3; k++ )
298       Объявляет — uint32 OldIndex = SrcCluster.Indexes[ TriIndex * 3 + k ];
299       Объявляет — uint32* NewIndexPtr = OldToNewIndex.Find( OldIndex );
300       Объявляет — uint32 NewIndex = NewIndexPtr ? *NewIndexPtr : ~0u;
302       Если ( NewIndex == ~0u )
304         Записывает в NewIndex значение Verts.Add( &SrcCluster.Verts.GetPosition( OldIndex ) )
305         Вызывает OldToNewIndex.Add( OldIndex, NewIndex )
308       Вызывает Indexes.Add( NewIndex )
310       Объявляет — int32 EdgeIndex = TriIndex * 3 + k;
311       Объявляет — int32 AdjCount = SrcCluster.ExternalEdges[ EdgeIndex ];
313       Вызывает Adjacency.ForAll( EdgeIndex, [ &AdjCount, Begin, End, &SortedTo ]( int32 EdgeIndex, int32 AdjIndex ) { uint32 AdjTri = SortedTo[ AdjIndex / 3 ]; if( AdjTri < Begin || AdjTri >= End ) AdjCount++; } )
321       Вызывает ExternalEdges.Add( (uint8)FMath::Min<int32>(AdjCount, MAX_uint8) )
322       Обновляет NumExternalEdges операцией += с AdjCount != 0 ? 1 : 0
325     Вызывает MaterialIndexes.Add( SrcCluster.MaterialIndexes[ TriIndex ] )
329 Иначе
329   Если (SrcCluster.NumCurves)
331     Вызывает check(SortedIndexes.Num() > 0)
332     Вызывает check(Adjacency.Direct.Num() == 0)
333     Вызывает check(SortedTo.Num() == 0)
334     Записывает в NumTris значение 0
335     Записывает в NumCurves значение NumElements
337     Вызывает Verts.Reserve( NumElements * 32u )
338     Вызывает CurveIndexes.Reserve( NumElements )
339     Вызывает MaterialIndexes.Reserve( NumElements )
340     Вызывает Indexes.Empty()
341     Вызывает ExternalEdges.Empty()
342     Записывает в NumExternalEdges значение 0
344     Цикл — for( uint32 i = Begin; i < End; i++ )
346       Объявляет — const uint32 SortedOldCurveIndex = SortedIndexes[i];
347       Объявляет — const FCurveIndex OldCurveIndex = SrcCluster.CurveIndexes[SortedOldCurveIndex];
349       Объявляет — uint32 NewCurveOffset = 0;
350       Цикл — for (uint32 VertIt = 0; VertIt < OldCurveIndex.Count; ++VertIt)
352         Объявляет — const uint32 OldIndex = OldCurveIndex.Offset + VertIt;
353         Объявляет — const uint32 NewIndex = Verts.Add( &SrcCluster.Verts.GetPosition( OldIndex ) );
354         Если (VertIt == 0)
356           Записывает в NewCurveOffset значение NewIndex
359       Объявляет — FCurveIndex NewCurveIndex;
360       Записывает в NewCurveIndex.Offset значение NewCurveOffset
361       Записывает в NewCurveIndex.Count значение OldCurveIndex.Count
362       Вызывает CurveIndexes.Add(NewCurveIndex)
364       Вызывает MaterialIndexes.Add( SrcCluster.MaterialIndexes[ SortedOldCurveIndex ] )
368     Объявляет — const FClusterCurveStats Stats = GetClusterCurveStats(CurveIndexes);
369     Вызывает check(Stats.MinPointPerCurve == Stats.MaxPointPerCurve)
370     Вызывает check(Stats.MinPointPerCurve >= 2)
373   Иначе
375     Вызывает Verts.Reserve( NumElements )
376     Вызывает MaterialIndexes.Reserve( NumElements )
378     Цикл — for( uint32 i = Begin; i < End; i++ )
380       Объявляет — uint32 BrickIndex = SortedIndexes[i];
382       Объявляет — FBrick Brick = SrcCluster.Bricks[ BrickIndex ];
383       Объявляет — uint32 NumVoxels = FMath::CountBits64( Brick.VoxelMask );
385       Объявляет — uint32 OldIndex = Brick.VertOffset;
386       Объявляет — uint32 NewIndex = Brick.VertOffset = Verts.Add( &SrcCluster.Verts.GetPosition( OldIndex ), NumVoxels );
388       Вызывает Bricks.Add( Brick )
389       Вызывает MaterialIndexes.Add( SrcCluster.MaterialIndexes[ BrickIndex ] )
393 Вызывает Bound()
394 Вызывает check( MaterialIndexes.Num() > 0 )
```

<a id="sym-958957"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0202

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 315 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0202( int32 EdgeIndex, int32 AdjIndex )
```

Лямбда AST · строки 315–319

```
314 Захват лямбды — [ &AdjCount, Begin, End, &SortedTo ]
316 Объявляет — uint32 AdjTri = SortedTo[ AdjIndex / 3 ];
317 Если ( AdjTri < Begin || AdjTri >= End )
318   Операция — AdjCount++
```

<a id="sym-958958"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 398 · function

```
Nanite::FCluster::FCluster(const FClusterDAG & DAG,TArrayView<const FClusterRef> Children)
```

AST · строки 398–770

```
400 Объявляет — uint32 NumVertsGuess = 0;
401 Перебор — for( FClusterRef ChildRef : Children )
403   Объявляет — const FCluster& Child = ChildRef.GetCluster( DAG );
405   Объявляет — const uint8 NumBoneInfluences = ChildRef.IsInstance() ? uint8(DAG.AssemblyInstanceData[ ChildRef.InstanceIndex ].NumBoneInfluences) : Child.Verts.Format.NumBoneInfluences;
409   Записывает в Verts.Format.NumTexCoords значение FMath::Max( Verts.Format.NumTexCoords, Child.Verts.Format.NumTexCoords )
410   Записывает в Verts.Format.NumBoneInfluences значение FMath::Max( Verts.Format.NumBoneInfluences, NumBoneInfluences )
411   Обновляет Verts.Format.bHasTangents операцией |= с Child.Verts.Format.bHasTangents
412   Обновляет Verts.Format.bHasCurveRadius операцией |= с Child.Verts.Format.bHasCurveRadius
413   Обновляет Verts.Format.bHasColors операцией |= с Child.Verts.Format.bHasColors
415   Если (Child.IsVoxel())
419     Обновляет NumVertsGuess операцией += с 3 * Child.Bricks.Num()
420     Обновляет NumTris операцией += с Child.Bricks.Num()
422     Если ( Child.Bricks.Num() > 0 )
424       Записывает в bHasVoxelTriangles значение true
427   Иначе
429     Обновляет NumVertsGuess операцией += с Child.Verts.Num()
430     Обновляет NumTris операцией += с Child.NumTris
431     Обновляет NumCurves операцией += с Child.NumCurves
435   Записывает в MipLevel значение FMath::Max( MipLevel, Child.MipLevel + 1 )
437   Записывает в GUID значение Murmur64( { GUID, Child.GUID } )
439 Если ( IsVoxel())
440   Завершает вызов без значения
442 Вызывает Verts.InitFormat()
444 Вызывает Verts.Reserve( NumVertsGuess )
445 Вызывает Indexes.Reserve( 3 * NumTris )
446 Вызывает MaterialIndexes.Reserve( FMath::Max(NumTris, NumCurves) )
447 Вызывает ExternalEdges.Reserve( 3 * NumTris )
449 Вызывает VoxelTriangle.Init( false, NumTris )
451 Объявляет — uint32 TriangleIndex = 0;
452 Объявляет — uint32 CurveIndex = 0;
454 Объявляет — FHashTable VertHashTable( 1 << FMath::FloorLog2( NumVertsGuess ), NumVertsGuess );
456 Объявляет — uint32 VoxelSeed = 0;
457 Объявляет — const bool bAllowVoxels = DAG.Settings.ShapePreservation == ENaniteShapePreservation::Voxelize;
459 Перебор — for( FClusterRef ChildRef : Children )
461   Объявляет — const FCluster& Child = ChildRef.GetCluster( DAG );
465   Объявляет — auto BrickToTriangle = [&]( uint32 BrickIndex ) { const FBrick& Brick = Child.Bricks[ BrickIndex ]; const uint32 NumVoxels = FMath::CountBits64( Brick.VoxelMask ); FVector3f AvgPosition( 0.0f ); for( uint32 VertIndex = Brick.VertOffset; VertIndex < Brick.VertOffset + NumVoxels; VertIndex++ ) { AvgPosition += Child.Verts.GetPosition( VertIndex ); } AvgPosition /= float(NumVoxels); // pick random voxel from brick const uint32 VertIndex = Brick.VertOffset + EvolveSobolSeed(VoxelSeed) % NumVoxels; uint32 NewIndex = Verts.AddUninitialized(3); Verts.GetPosition( NewIndex ) = Child.Verts.GetPosition( VertIndex ); CopyAttributes( NewIndex, VertIndex, Child ); FMemory::Memcpy( &Verts.GetPosition( NewIndex + 1 ), &Verts.GetPosition( NewIndex ), Verts.GetVertSize() * sizeof( float ) ); FMemory::Memcpy( &Verts.GetPosition( NewIndex + 2 ), &Verts.GetPosition( NewIndex ), Verts.GetVertSize() * sizeof( float ) ); FVector3f N = Verts.GetNormal( NewIndex ); if( DAG.Settings.bVoxelNDF ) { uint32 NormalSeed = 0; // It would nice to sample the NDF instead of VNDF but don't have a way for getting unweighted samples for that. FVector3f V = UniformSampleSphere( SobolSampler( BrickIndex, NormalSeed ) ); float NDF = Verts.GetColor( NewIndex ).A; FVector3f Alpha; if( NDF > 0.5f ) Alpha = FVector3f( 1.0f, 1.0f, 2.0f - 2.0f * NDF ); else Alpha = FVector3f( 2.0f * NDF, 2.0f * NDF, 1.0f ); FMatrix44f TangentToWorld = GetTangentBasisFrisvad( Verts.GetNormal( NewIndex ) ); FVector3f TangentV = TangentToWorld.GetTransposed().TransformVector( V ); FVector3f SphereV = ( TangentV * Alpha ).GetSafeNormal(); FVector3f SphereN = ( V + UniformSampleSphere( SobolSampler( BrickIndex, NormalSeed ) ) ).GetSafeNormal(); FVector3f TangentN = ( SphereN * Alpha ).GetSafeNormal(); N = TangentToWorld.GetTransposed().TransformVector( TangentN ); } FMatrix44f TriBasis = GetTangentBasisFrisvad( N ); // Random spin float E = ( EvolveSobolSeed( VoxelSeed ) >> 8 ) * 5.96046447754e-08f; // * 2^-24 float Theta = 2.0f * PI * E; float SinTheta, CosTheta; FMath::SinCos( &SinTheta, &CosTheta, Theta ); FVector3f X = TriBasis.TransformVector( FVector3f( CosTheta, SinTheta, 0.0f ) ); FVector3f Y = TriBasis.TransformVector( FVector3f( -SinTheta, CosTheta, 0.0f ) ); float TriArea = 4.0f * float(NumVoxels); // inverse average projected area float TriScale = Child.LODError * FMath::Sqrt( TriArea ); X *= TriScale; Y *= TriScale; Verts.GetPosition( NewIndex + 0 ) = AvgPosition - (1.0f / 3.0f) * X - (1.0f / 3.0f) * Y; Verts.GetPosition( NewIndex + 1 ) = AvgPosition - (1.0f / 3.0f) * X + (2.0f / 3.0f) * Y; Verts.GetPosition( NewIndex + 2 ) = AvgPosition + (2.0f / 3.0f) * X - (1.0f / 3.0f) * Y; Indexes.Add( NewIndex + 0 ); Indexes.Add( NewIndex + 1 ); Indexes.Add( NewIndex + 2 ); MaterialIndexes.Add( Child.MaterialIndexes[ BrickIndex ] ); VoxelTriangle[ TriangleIndex++ ] = true; return NewIndex; };
545   Если ( ChildRef.IsInstance() )
547     Объявляет — const FMatrix44f& Transform = ChildRef.GetTransform( DAG );
548     Объявляет — const FMatrix44f NormalTransform = Transform.GetMatrixWithoutScale();
551     Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
552     Обновляет Bounds операцией += с Child.Bounds.TransformBy( Transform )
553     Обновляет SurfaceArea операцией += с Child.SurfaceArea * FMath::Square(MaxScale)
555     Объявляет — auto TransformVert = [&]( uint32 VertIndex ) { FVector3f& Position = Verts.GetPosition( VertIndex ); Position = Transform.TransformPosition( Position ); FVector3f& Normal = Verts.GetNormal( VertIndex ); Normal = NormalTransform.TransformVector( Normal ); if( Verts.Format.bHasTangents ) { FVector3f& TangentX = Verts.GetTangentX( VertIndex ); TangentX = NormalTransform.TransformVector( TangentX ); // ASSEMBLYTODO GetTangentYSign needs to negate if transform determinent is <0 } if( Verts.Format.bHasCurveRadius ) { float& CurveRadius = Verts.GetCurveRadius(VertIndex); CurveRadius *= Transform.GetMaximumAxisScale(); } // Instanced clusters' verts receive their assembly part's influences when being transformed to local const FAssemblyInstanceData& InstanceData = DAG.AssemblyInstanceData[ ChildRef.InstanceIndex ]; if (InstanceData.NumBoneInfluences > 0) { check( Verts.Format.NumBoneInfluences >= InstanceData.NumBoneInfluences ); FMemory::Memcpy( Verts.GetBoneInfluences( VertIndex ), &DAG.AssemblyBoneInfluences[ InstanceData.FirstBoneInfluence ], InstanceData.NumBoneInfluences * sizeof( FVector2f )); } FMemory::Memzero( Verts.GetBoneInfluences( VertIndex ) + InstanceData.NumBoneInfluences, (Verts.Format.NumBoneInfluences - InstanceData.NumBoneInfluences) * sizeof( FVector2f ) ); CorrectAttributesFunctions[ Verts.Format.bHasTangents ][ Verts.Format.bHasCurveRadius ][ Verts.Format.bHasColors ]( Verts.GetAttributes( VertIndex ) ); };
591     Если ( bAllowVoxels && Child.IsVoxel() )
593       Цикл — for( int32 BrickIndex = 0; BrickIndex < Child.Bricks.Num(); BrickIndex++ )
595         Объявляет — uint32 NewIndex = BrickToTriangle( BrickIndex );
597         Вызывает TransformVert( NewIndex + 0 )
598         Вызывает TransformVert( NewIndex + 1 )
599         Вызывает TransformVert( NewIndex + 2 )
602     Иначе
605       Цикл — for( int32 i = 0; i < Child.Indexes.Num(); i++ )
607         Объявляет — uint32 NewIndex = AddVertMismatched( Child.Indexes[i], Child, VertHashTable, TransformVert );
609         Вызывает Indexes.Add( NewIndex )
613       Перебор — for( FCurveIndex CurveIt : Child.CurveIndexes)
615         Объявляет — FCurveIndex& NewCurveIt = CurveIndexes.AddDefaulted_GetRef();
616         Записывает в NewCurveIt.Count значение CurveIt.Count
617         Цикл — for (uint32 PointIt = 0; PointIt < CurveIt.Count; PointIt++)
619           Объявляет — uint32 NewIndex = AddVertMismatched( CurveIt.Offset + PointIt, Child, VertHashTable, TransformVert );
620           Если (PointIt == 0)
622             Записывает в NewCurveIt.Offset значение NewIndex
628     Обновляет TriangleIndex операцией += с Child.NumTris
629     Обновляет CurveIndex операцией += с Child.NumCurves
631   Иначе
633     Обновляет Bounds операцией += с Child.Bounds
634     Обновляет SurfaceArea операцией += с Child.SurfaceArea
636     Если ( bAllowVoxels && Child.IsVoxel() )
638       Цикл — for( int32 BrickIndex = 0; BrickIndex < Child.Bricks.Num(); BrickIndex++ )
640         Вызывает BrickToTriangle( BrickIndex )
643     Иначе
643       Если ( Verts.Format.Matches( Child.Verts.Format ) )
646         Цикл — for( int32 i = 0; i < Child.Indexes.Num(); i++ )
648           Объявляет — const float* ChildVert = (float*)&Child.Verts.GetPosition( Child.Indexes[i] );
650           Объявляет — uint32 NewIndex = Verts.FindOrAddHash( ChildVert, Verts.Num(), VertHashTable );
651           Если ( NewIndex == Verts.Num() )
653             Вызывает Verts.Add( ChildVert )
656           Вызывает Indexes.Add( NewIndex )
660         Перебор — for(const FCurveIndex& CurveIt : Child.CurveIndexes)
663           Объявляет — const float* ChildVert0 = (float*)&Child.Verts.GetPosition(CurveIt.Offset + 0/*PointIt*/);
664           Объявляет — uint32 NewIndex = Verts.FindOrAddHash(ChildVert0, Verts.Num(), VertHashTable);
665           Если (NewIndex == Verts.Num())
667             Вызывает Verts.Add(ChildVert0)
669             Объявляет — FCurveIndex& NewCurveIt = CurveIndexes.AddDefaulted_GetRef();
670             Записывает в NewCurveIt.Count значение CurveIt.Count
671             Записывает в NewCurveIt.Offset значение NewIndex
672             Цикл — for (uint32 PointIt = 1; PointIt < CurveIt.Count; PointIt++)
674               Объявляет — const float* ChildVert = (float*)&Child.Verts.GetPosition(CurveIt.Offset + PointIt);
675               Записывает в NewIndex значение Verts.FindOrAddHash(ChildVert, Verts.Num(), VertHashTable)
676               Вызывает check(NewIndex == Verts.Num())
678               Вызывает Verts.Add(ChildVert)
681           Иначе
683             Вызывает check(false)
687       Иначе
690         Цикл — for( int32 i = 0; i < Child.Indexes.Num(); i++ )
692           Объявляет — uint32 NewIndex = AddVertMismatched( Child.Indexes[i], Child, VertHashTable, [&]( uint32 NewIndex ){} );
694           Вызывает Indexes.Add( NewIndex )
698         Перебор — for( FCurveIndex CurveIt : Child.CurveIndexes)
700           Объявляет — FCurveIndex& NewCurveIt = CurveIndexes.AddDefaulted_GetRef();
701           Записывает в NewCurveIt.Count значение CurveIt.Count
702           Цикл — for (uint32 PointIt = 0; PointIt < CurveIt.Count; PointIt++)
704             Объявляет — uint32 NewIndex = AddVertMismatched( CurveIt.Offset + PointIt, Child, VertHashTable, [&]( uint32 NewIndex ){} );
705             Если (PointIt == 0)
707               Записывает в NewCurveIt.Offset значение NewIndex
713     Обновляет TriangleIndex операцией += с Child.NumTris
714     Обновляет CurveIndex операцией += с Child.NumCurves
717   Вызывает ExternalEdges.Append( Child.ExternalEdges )
719   Если ( Child.NumTris > 0 || Child.NumCurves > 0)
721     Вызывает MaterialIndexes.Append( Child.MaterialIndexes )
726 Объявляет — FAdjacency Adjacency = BuildAdjacency();
728 Объявляет — int32 ChildIndex = 0;
729 Объявляет — int32 MinIndex = 0;
730 Объявляет — int32 MaxIndex = Children[0].GetCluster( DAG ).ExternalEdges.Num();
732 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < ExternalEdges.Num(); EdgeIndex++ )
734   Если ( EdgeIndex >= MaxIndex )
736     Операция — ChildIndex++
737     Записывает в MinIndex значение MaxIndex
738     Обновляет MaxIndex операцией += с Children[ ChildIndex ].GetCluster( DAG ).ExternalEdges.Num()
741   Объявляет — int32 AdjCount = ExternalEdges[ EdgeIndex ];
743   Вызывает Adjacency.ForAll( EdgeIndex, [ &AdjCount, MinIndex, MaxIndex ]( int32 EdgeIndex, int32 AdjIndex ) { if( AdjIndex < MinIndex || AdjIndex >= MaxIndex ) AdjCount--; } )
753   Записывает в AdjCount значение FMath::Max( AdjCount, 0 )
755   Записывает в ExternalEdges[ EdgeIndex ] значение (uint8)FMath::Min<int32>(AdjCount, MAX_uint8)
756   Обновляет NumExternalEdges операцией += с AdjCount != 0 ? 1 : 0
759 Вызывает ensure( NumTris == Indexes.Num() / 3 )
760 Вызывает ensure( NumCurves == CurveIndexes.Num())
761 Вызывает check( MaterialIndexes.Num() > 0 )
764 Если (CurveIndexes.Num())
766   Объявляет — const FClusterCurveStats Stats = GetClusterCurveStats(CurveIndexes);
767   Вызывает check(Stats.MinPointPerCurve == Stats.MaxPointPerCurve)
768   Вызывает check(Stats.MinPointPerCurve >= 2)
```

<a id="sym-958959"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0302

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 466 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0302( uint32 BrickIndex )
```

Лямбда AST · строки 466–543

```
465 Захват лямбды — [&]
467 Объявляет — const FBrick& Brick = Child.Bricks[ BrickIndex ];
469 Объявляет — const uint32 NumVoxels = FMath::CountBits64( Brick.VoxelMask );
471 Объявляет — FVector3f AvgPosition( 0.0f );
472 Цикл — for( uint32 VertIndex = Brick.VertOffset; VertIndex < Brick.VertOffset + NumVoxels; VertIndex++ )
474   Обновляет AvgPosition операцией += с Child.Verts.GetPosition( VertIndex )
476 Обновляет AvgPosition операцией /= с float(NumVoxels)
479 Объявляет — const uint32 VertIndex = Brick.VertOffset + EvolveSobolSeed(VoxelSeed) % NumVoxels;
481 Объявляет — uint32 NewIndex = Verts.AddUninitialized(3);
482 Записывает в Verts.GetPosition( NewIndex ) значение Child.Verts.GetPosition( VertIndex )
483 Вызывает CopyAttributes( NewIndex, VertIndex, Child )
485 Вызывает FMemory::Memcpy( &Verts.GetPosition( NewIndex + 1 ), &Verts.GetPosition( NewIndex ), Verts.GetVertSize() * sizeof( float ) )
486 Вызывает FMemory::Memcpy( &Verts.GetPosition( NewIndex + 2 ), &Verts.GetPosition( NewIndex ), Verts.GetVertSize() * sizeof( float ) )
488 Объявляет — FVector3f N = Verts.GetNormal( NewIndex );
490 Если ( DAG.Settings.bVoxelNDF )
492   Объявляет — uint32 NormalSeed = 0;
495   Объявляет — FVector3f V = UniformSampleSphere( SobolSampler( BrickIndex, NormalSeed ) );
497   Объявляет — float NDF = Verts.GetColor( NewIndex ).A;
499   Объявляет — FVector3f Alpha;
500   Если ( NDF > 0.5f )
501     Записывает в Alpha значение FVector3f( 1.0f, 1.0f, 2.0f - 2.0f * NDF )
502   Иначе
503     Записывает в Alpha значение FVector3f( 2.0f * NDF, 2.0f * NDF, 1.0f )
505   Объявляет — FMatrix44f TangentToWorld = GetTangentBasisFrisvad( Verts.GetNormal( NewIndex ) );
507   Объявляет — FVector3f TangentV = TangentToWorld.GetTransposed().TransformVector( V );
508   Объявляет — FVector3f SphereV = ( TangentV * Alpha ).GetSafeNormal();
509   Объявляет — FVector3f SphereN = ( V + UniformSampleSphere( SobolSampler( BrickIndex, NormalSeed ) ) ).GetSafeNormal();
510   Объявляет — FVector3f TangentN = ( SphereN * Alpha ).GetSafeNormal();
511   Записывает в N значение TangentToWorld.GetTransposed().TransformVector( TangentN )
514 Объявляет — FMatrix44f TriBasis = GetTangentBasisFrisvad( N );
517 Объявляет — float E = ( EvolveSobolSeed( VoxelSeed ) >> 8 ) * 5.96046447754e-08f;
518 Объявляет — float Theta = 2.0f * PI * E;
519 Объявляет — float SinTheta, CosTheta;
520 Вызывает FMath::SinCos( &SinTheta, &CosTheta, Theta )
522 Объявляет — FVector3f X = TriBasis.TransformVector( FVector3f( CosTheta, SinTheta, 0.0f ) );
523 Объявляет — FVector3f Y = TriBasis.TransformVector( FVector3f( -SinTheta, CosTheta, 0.0f ) );
525 Объявляет — float TriArea = 4.0f * float(NumVoxels);
526 Объявляет — float TriScale = Child.LODError * FMath::Sqrt( TriArea );
527 Обновляет X операцией *= с TriScale
528 Обновляет Y операцией *= с TriScale
530 Записывает в Verts.GetPosition( NewIndex + 0 ) значение AvgPosition - (1.0f / 3.0f) * X - (1.0f / 3.0f) * Y
531 Записывает в Verts.GetPosition( NewIndex + 1 ) значение AvgPosition - (1.0f / 3.0f) * X + (2.0f / 3.0f) * Y
532 Записывает в Verts.GetPosition( NewIndex + 2 ) значение AvgPosition + (2.0f / 3.0f) * X - (1.0f / 3.0f) * Y
534 Вызывает Indexes.Add( NewIndex + 0 )
535 Вызывает Indexes.Add( NewIndex + 1 )
536 Вызывает Indexes.Add( NewIndex + 2 )
538 Вызывает MaterialIndexes.Add( Child.MaterialIndexes[ BrickIndex ] )
540 Записывает в VoxelTriangle[ TriangleIndex++ ] значение true
542 Возвращает NewIndex
```

<a id="sym-958960"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0402

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 556 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0402( uint32 VertIndex )
```

Лямбда AST · строки 556–589

```
555 Захват лямбды — [&]
557 Объявляет — FVector3f& Position = Verts.GetPosition( VertIndex );
558 Записывает в Position значение Transform.TransformPosition( Position )
560 Объявляет — FVector3f& Normal = Verts.GetNormal( VertIndex );
561 Записывает в Normal значение NormalTransform.TransformVector( Normal )
562 Если ( Verts.Format.bHasTangents )
564   Объявляет — FVector3f& TangentX = Verts.GetTangentX( VertIndex );
565   Записывает в TangentX значение NormalTransform.TransformVector( TangentX )
568 Если ( Verts.Format.bHasCurveRadius )
570   Объявляет — float& CurveRadius = Verts.GetCurveRadius(VertIndex);
571   Обновляет CurveRadius операцией *= с Transform.GetMaximumAxisScale()
575 Объявляет — const FAssemblyInstanceData& InstanceData = DAG.AssemblyInstanceData[ ChildRef.InstanceIndex ];
576 Если (InstanceData.NumBoneInfluences > 0)
578   Вызывает check( Verts.Format.NumBoneInfluences >= InstanceData.NumBoneInfluences )
579   Вызывает FMemory::Memcpy( Verts.GetBoneInfluences( VertIndex ), &DAG.AssemblyBoneInfluences[ InstanceData.FirstBoneInfluence ], InstanceData.NumBoneInfluences * sizeof( FVector2f ))
584 Вызывает FMemory::Memzero( Verts.GetBoneInfluences( VertIndex ) + InstanceData.NumBoneInfluences, (Verts.Format.NumBoneInfluences - InstanceData.NumBoneInfluences) * sizeof( FVector2f ) )
588 Вызывает CorrectAttributesFunctions[ Verts.Format.bHasTangents ][ Verts.Format.bHasCurveRadius ][ Verts.Format.bHasColors ]( Verts.GetAttributes( VertIndex ) )
```

<a id="sym-958961"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0502

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 692 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0502( uint32 NewIndex )
```

Лямбда AST · строки 692–692

```
692 Захват лямбды — [&]
692 Пустое тело функции.
```

<a id="sym-958962"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0602

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 704 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0602( uint32 NewIndex )
```

Лямбда AST · строки 704–704

```
704 Захват лямбды — [&]
704 Пустое тело функции.
```

<a id="sym-958963"></a>

## Nanite::FCluster::FCluster::__anonbc5c016c0702

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 745 · function

```
Nanite::FCluster::FCluster::__anonbc5c016c0702( int32 EdgeIndex, int32 AdjIndex )
```

Лямбда AST · строки 745–748

```
744 Захват лямбды — [ &AdjCount, MinIndex, MaxIndex ]
746 Если ( AdjIndex < MinIndex || AdjIndex >= MaxIndex )
747   Операция — AdjCount--
```

<a id="sym-958964"></a>

## Nanite::FCluster::SimplifyCurves

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 772 · function

```
float Nanite::FCluster::SimplifyCurves(const FClusterDAG & DAG,uint32 TargetNumCurves,uint32 TargetNumSegments,float TargetError,uint32 LimitNumCurves,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings)
```

AST · строки 772–909

```
774 Если ( ( TargetNumCurves >= NumCurves && TargetNumSegments >= Verts.Num() && TargetError == 0.0f) || LimitNumCurves >= NumCurves)
776   Возвращает 0.0f
779 Объявляет — TArray<FVector3f> Roots;
780 Вызывает Roots.Reserve(NumCurves)
781 Перебор — for (const FCurveIndex& CurveIt : CurveIndexes)
783   Вызывает Roots.Add(Verts.GetPosition(CurveIt.Offset))
787 Операция — struct FDistancePair { float Dist2; uint32 i; uint32 j; }
793 Объявляет — auto ComputeDistancePairs = [Roots](const TBitArray<>& InActiveCurves, TArray<FDistancePair>& Out) { const uint32 NumRoots = Roots.Num(); Out.Reserve(NumRoots * NumRoots / 2); for (uint32 i = 0; i < NumRoots; i++) { if (InActiveCurves[i]) { for (uint32 j = 0; j < i; j++) { if (InActiveCurves[j]) { FDistancePair& Pair = Out.AddDefaulted_GetRef(); Pair.Dist2 = FVector3f::DistSquared(Roots[i], Roots[j]); Pair.i = i; Pair.j = j; } } } } Out.Sort([](const FDistancePair& A, const FDistancePair& B) { return A.Dist2 < B.Dist2; }); };
822 Объявляет — TBitArray<> ActiveCurves;
823 Вызывает ActiveCurves.Init(true, NumCurves)
824 Объявляет — uint32 NumActiveCurves = NumCurves;
825 Объявляет — uint32 NumActiveSegments = Verts.Num();
828 Объявляет — float MaxDist2 = 0;
829 Цикл с условием — while (NumActiveCurves > TargetNumCurves || NumActiveSegments > TargetNumSegments)
831   Объявляет — TArray<FDistancePair> DistancePairs;
832   Вызывает ComputeDistancePairs(ActiveCurves, DistancePairs)
834   Объявляет — uint32 TrimCount = 0;
835   Перебор — for (const FDistancePair& D : DistancePairs)
837     Если (ActiveCurves[D.i] && ActiveCurves[D.j])
839       Записывает в MaxDist2 значение FMath::Max(MaxDist2, D.Dist2)
840       Записывает в ActiveCurves[D.j] значение false
842       Записывает в NumActiveSegments значение NumActiveSegments - CurveIndexes[D.j].Count
843       Операция — ++TrimCount
844       Операция — --NumActiveCurves
847     Если (TrimCount == 32 || (NumActiveCurves <= TargetNumCurves && NumActiveSegments <= TargetNumSegments))
849       Выходит из ближайшего цикла или switch — break;
855 Объявляет — uint32 RemainingNumVerts = 0;
856 Объявляет — TArray<FCurveIndex> RemainingSrcCurves;
857 Вызывает RemainingSrcCurves.Reserve(TargetNumCurves)
858 Объявляет — TArray< int32 > RemainingMaterialIndexes;
859 Вызывает RemainingMaterialIndexes.Reserve(TargetNumCurves)
860 Цикл — for (uint32 CurveIt = 0; CurveIt < NumCurves; ++CurveIt)
862   Если (ActiveCurves[CurveIt])
864     Вызывает RemainingSrcCurves.Add(CurveIndexes[CurveIt])
865     Вызывает RemainingMaterialIndexes.Add(MaterialIndexes[CurveIt])
866     Обновляет RemainingNumVerts операцией += с CurveIndexes[CurveIt].Count
869 Вызывает check(uint32(RemainingSrcCurves.Num()) <= TargetNumCurves)
870 Вызывает check(RemainingNumVerts <= TargetNumSegments)
873 Объявляет — float MaxErrorSqr = MaxDist2;
876 Объявляет — FVertexArray RemainingVerts(Verts.Format);
877 Вызывает RemainingVerts.AddUninitialized(RemainingNumVerts)
878 Объявляет — uint32 DstVertIndex = 0;
879 Вызывает CurveIndexes.Empty(RemainingSrcCurves.Num())
880 Перебор — for (const FCurveIndex& CurveIt : RemainingSrcCurves)
882   Объявляет — FCurveIndex& DstCurveIndex = CurveIndexes.AddDefaulted_GetRef();
883   Записывает в DstCurveIndex.Offset значение DstVertIndex
884   Записывает в DstCurveIndex.Count значение CurveIt.Count
885   Цикл — for (uint32 PointIt = 0; PointIt < CurveIt.Count; ++PointIt)
887     Объявляет — const uint32 SrcVertIndex = CurveIt.Offset + PointIt;
888     Записывает в RemainingVerts.GetPosition(DstVertIndex) значение Verts.GetPosition(SrcVertIndex)
889     Вызывает RemainingVerts.CopyAttributes(DstVertIndex, SrcVertIndex, Verts)
890     Операция — ++DstVertIndex
894 Записывает в Verts значение RemainingVerts
895 Записывает в MaterialIndexes значение RemainingMaterialIndexes
896 Записывает в NumCurves значение CurveIndexes.Num()
898 Записывает в NumTris значение 0
899 Вызывает Indexes.Empty()
900 Записывает в NumExternalEdges значение 0
901 Вызывает ExternalEdges.Empty()
903 Цикл — for( uint32 i = 0; i < Verts.Num(); i++ )
905   Обновляет Bounds операцией += с Verts.GetPosition(i)
908 Возвращает FMath::Sqrt( MaxErrorSqr )
```

<a id="sym-958965"></a>

## Nanite::FCluster::SimplifyCurves::__anonbc5c016c0802

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 794 · function

```
Nanite::FCluster::SimplifyCurves::__anonbc5c016c0802(const TBitArray<>& InActiveCurves, TArray<FDistancePair>& Out)
```

Лямбда AST · строки 794–818

```
793 Захват лямбды — [Roots]
795 Объявляет — const uint32 NumRoots = Roots.Num();
796 Вызывает Out.Reserve(NumRoots * NumRoots / 2)
798 Цикл — for (uint32 i = 0; i < NumRoots; i++)
800   Если (InActiveCurves[i])
802     Цикл — for (uint32 j = 0; j < i; j++)
804       Если (InActiveCurves[j])
806         Объявляет — FDistancePair& Pair = Out.AddDefaulted_GetRef();
807         Записывает в Pair.Dist2 значение FVector3f::DistSquared(Roots[i], Roots[j])
808         Записывает в Pair.i значение i
809         Записывает в Pair.j значение j
814 Вызывает Out.Sort([](const FDistancePair& A, const FDistancePair& B) { return A.Dist2 < B.Dist2; })
```

<a id="sym-958966"></a>

## Nanite::FCluster::SimplifyCurves::__anonbc5c016c0802::__anonbc5c016c0902

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 815 · function

```
Nanite::FCluster::SimplifyCurves::__anonbc5c016c0802::__anonbc5c016c0902(const FDistancePair& A, const FDistancePair& B)
```

Лямбда AST · строки 815–817

```
814 Захват лямбды — []
816 Возвращает A.Dist2 < B.Dist2
```

<a id="sym-958967"></a>

## Nanite::FCluster::SimplifyTriangles

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 911 · function

```
float Nanite::FCluster::SimplifyTriangles(const FClusterDAG & DAG,uint32 TargetNumTris,float TargetError,uint32 LimitNumTris,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings)
```

AST · строки 911–1108

```
913 Если ( ( TargetNumTris >= NumTris && TargetError == 0.0f ) || LimitNumTris >= NumTris )
915   Возвращает 0.0f
918 Объявляет — float UVArea[ MAX_STATIC_TEXCOORDS ] = { 0.0f };
919 Если ( Verts.Format.NumTexCoords > 0 )
921   Цикл — for( uint32 TriIndex = 0; TriIndex < NumTris; TriIndex++ )
923     Объявляет — uint32 Index0 = Indexes[ TriIndex * 3 + 0 ];
924     Объявляет — uint32 Index1 = Indexes[ TriIndex * 3 + 1 ];
925     Объявляет — uint32 Index2 = Indexes[ TriIndex * 3 + 2 ];
927     Объявляет — FVector2f* UV0 = Verts.GetUVs( Index0 );
928     Объявляет — FVector2f* UV1 = Verts.GetUVs( Index1 );
929     Объявляет — FVector2f* UV2 = Verts.GetUVs( Index2 );
931     Цикл — for( uint32 UVIndex = 0; UVIndex < Verts.Format.NumTexCoords; UVIndex++ )
933       Объявляет — FVector2f EdgeUV1 = UV1[ UVIndex ] - UV0[ UVIndex ];
934       Объявляет — FVector2f EdgeUV2 = UV2[ UVIndex ] - UV0[ UVIndex ];
935       Объявляет — float SignedArea = 0.5f * ( EdgeUV1 ^ EdgeUV2 );
936       Обновляет UVArea[ UVIndex ] операцией += с FMath::Abs( SignedArea )
940       Обновляет MaterialIndexes[ TriIndex ] операцией |= с ( SignedArea >= 0.0f ? 1 : 0 ) << ( UVIndex + 24 )
945 Объявляет — float TriangleSize = FMath::Sqrt( SurfaceArea / (float)NumTris );
947 Объявляет — FFloat32 CurrentSize( FMath::Max( TriangleSize, THRESH_POINTS_ARE_SAME ) );
948 Объявляет — FFloat32 DesiredSize( 0.25f );
949 Объявляет — FFloat32 FloatScale( 1.0f );
952 Объявляет — int32 Exponent = FMath::Clamp( (int)DesiredSize.Components.Exponent - (int)CurrentSize.Components.Exponent, -126, 127 );
953 Записывает в FloatScale.Components.Exponent значение Exponent + 127
955 Объявляет — float PositionScale = FloatScale.FloatValue;
957 Цикл — for( uint32 i = 0; i < Verts.Num(); i++ )
959   Обновляет Verts.GetPosition(i) операцией *= с PositionScale
961 Обновляет TargetError операцией *= с PositionScale
963 Объявляет — uint32 NumAttributes = Verts.GetVertSize() - 3;
964 Объявляет — float* AttributeWeights = (float*)FMemory_Alloca( NumAttributes * sizeof( float ) );
965 Объявляет — float* WeightsPtr = AttributeWeights;
968 Записывает в *WeightsPtr++ значение 1.0f
969 Записывает в *WeightsPtr++ значение 1.0f
970 Записывает в *WeightsPtr++ значение 1.0f
972 Если ( Verts.Format.bHasTangents )
975   Записывает в *WeightsPtr++ значение 0.0625f
976   Записывает в *WeightsPtr++ значение 0.0625f
977   Записывает в *WeightsPtr++ значение 0.0625f
980   Записывает в *WeightsPtr++ значение 0.5f
984 Вызывает check(!Verts.Format.bHasCurveRadius)
986 Если ( Verts.Format.bHasColors )
988   Записывает в *WeightsPtr++ значение 0.0625f
989   Записывает в *WeightsPtr++ значение 0.0625f
990   Записывает в *WeightsPtr++ значение 0.0625f
991   Записывает в *WeightsPtr++ значение 0.0625f
995 Цикл — for( uint32 UVIndex = 0; UVIndex < Verts.Format.NumTexCoords; UVIndex++ )
997   Объявляет — float UVWeight = 0.0f;
998   Если ( DAG.Settings.bLerpUVs )
1000     Объявляет — float TriangleUVSize = FMath::Sqrt( UVArea[UVIndex] / (float)NumTris );
1001     Записывает в TriangleUVSize значение FMath::Max( TriangleUVSize, THRESH_UVS_ARE_SAME )
1002     Записывает в UVWeight значение 1.0f / ( 128.0f * TriangleUVSize )
1004   Записывает в *WeightsPtr++ значение UVWeight
1005   Записывает в *WeightsPtr++ значение UVWeight
1008 Цикл — for (uint32 Influence = 0; Influence < Verts.Format.NumBoneInfluences; Influence++)
1013   Объявляет — float InfluenceWeight = 0.0f;
1015   Записывает в *WeightsPtr++ значение InfluenceWeight
1016   Записывает в *WeightsPtr++ значение InfluenceWeight
1019 Вызывает check( ( WeightsPtr - AttributeWeights ) == NumAttributes )
1021 Объявляет — FMeshSimplifier Simplifier( Verts.Array.GetData(), Verts.Num(), Indexes.GetData(), Indexes.Num(), MaterialIndexes.GetData(), NumAttributes );
1023 Объявляет — TMap< TTuple< FVector3f, FVector3f >, uint8 > LockedEdges;
1025 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < ExternalEdges.Num(); EdgeIndex++ )
1027   Если ( ExternalEdges[ EdgeIndex ] )
1029     Объявляет — uint32 VertIndex0 = Indexes[ EdgeIndex ];
1030     Объявляет — uint32 VertIndex1 = Indexes[ Cycle3( EdgeIndex ) ];
1032     Объявляет — const FVector3f& Position0 = Verts.GetPosition( VertIndex0 );
1033     Объявляет — const FVector3f& Position1 = Verts.GetPosition( VertIndex1 );
1035     Вызывает Simplifier.LockPosition( Position0 )
1036     Вызывает Simplifier.LockPosition( Position1 )
1038     Вызывает LockedEdges.Add( MakeTuple( Position0, Position1 ), ExternalEdges[ EdgeIndex ] )
1042 Вызывает Simplifier.SetAttributeWeights( AttributeWeights )
1043 Вызывает Simplifier.SetCorrectAttributes( CorrectAttributesFunctions[ Verts.Format.bHasTangents ][ Verts.Format.bHasCurveRadius ][ Verts.Format.bHasColors ] )
1044 Вызывает Simplifier.SetEdgeWeight( 2.0f )
1045 Вызывает Simplifier.SetMaxEdgeLengthFactor( DAG.Settings.MaxEdgeLengthFactor )
1047 Объявляет — float MaxErrorSqr = Simplifier.Simplify( Verts.Num(), TargetNumTris, FMath::Square( TargetError ), 0, LimitNumTris, MAX_flt );
1051 Вызывает check( Simplifier.GetRemainingNumVerts() > 0 )
1052 Вызывает check( Simplifier.GetRemainingNumTris() > 0 )
1054 Если ( RayTracingFallbackBuildSettings && RayTracingFallbackBuildSettings->FoliageOverOcclusionBias > 0.0f )
1056   Если ( bHasVoxelTriangles )
1058     Вызывает Simplifier.ShrinkVoxelTriangles( RayTracingFallbackBuildSettings->FoliageOverOcclusionBias, VoxelTriangle )
1060   Иначе
1062     Вызывает Simplifier.ShrinkTriGroupWithMostSurfaceAreaLoss( RayTracingFallbackBuildSettings->FoliageOverOcclusionBias )
1065 Иначе
1065   Если ( DAG.Settings.ShapePreservation == ENaniteShapePreservation::PreserveArea )
1067     Вызывает Simplifier.PreserveSurfaceArea()
1070 Вызывает Simplifier.Compact()
1072 Вызывает Verts.SetNum( Simplifier.GetRemainingNumVerts() )
1073 Вызывает Indexes.SetNum( Simplifier.GetRemainingNumTris() * 3 )
1074 Вызывает MaterialIndexes.SetNum( Simplifier.GetRemainingNumTris() )
1075 Вызывает ExternalEdges.Init( 0, Simplifier.GetRemainingNumTris() * 3 )
1077 Записывает в NumTris значение Simplifier.GetRemainingNumTris()
1079 Записывает в NumExternalEdges значение 0
1080 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < ExternalEdges.Num(); EdgeIndex++ )
1082   Объявляет — auto Edge = MakeTuple( Verts.GetPosition( Indexes[ EdgeIndex ] ), Verts.GetPosition( Indexes[ Cycle3( EdgeIndex ) ] ) );
1086   Объявляет — uint8* AdjCount = LockedEdges.Find( Edge );
1087   Если ( AdjCount )
1089     Записывает в ExternalEdges[ EdgeIndex ] значение *AdjCount
1090     Операция — NumExternalEdges++
1094 Объявляет — float InvScale = 1.0f / PositionScale;
1095 Цикл — for( uint32 i = 0; i < Verts.Num(); i++ )
1097   Обновляет Verts.GetPosition(i) операцией *= с InvScale
1098   Обновляет Bounds операцией += с Verts.GetPosition(i)
1101 Цикл — for( uint32 TriIndex = 0; TriIndex < NumTris; TriIndex++ )
1104   Обновляет MaterialIndexes[ TriIndex ] операцией &= с 0xffffff
1107 Возвращает FMath::Sqrt( MaxErrorSqr ) * InvScale
```

<a id="sym-958968"></a>

## Nanite::FCluster::Split

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1110 · function

```
void Nanite::FCluster::Split(FGraphPartitioner & Partitioner,const FAdjacency & Adjacency) const
```

AST с фрагментами · строки 1110–1157

```
1112 Объявляет — FDisjointSet DisjointSet( NumTris );
1113 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < Indexes.Num(); EdgeIndex++ )
1115   Вызывает Adjacency.ForAll( EdgeIndex, [ &DisjointSet ]( int32 EdgeIndex0, int32 EdgeIndex1 ) { if( EdgeIndex0 > EdgeIndex1 ) DisjointSet.UnionSequential( EdgeIndex0 / 3, EdgeIndex1 / 3 ); } )
1123 Объявляет — auto GetCenter = [ this ]( uint32 TriIndex ) { FVector3f Center; Center = Verts.GetPosition( Indexes[ TriIndex * 3 + 0 ] ); Center += Verts.GetPosition( Indexes[ TriIndex * 3 + 1 ] ); Center += Verts.GetPosition( Indexes[ TriIndex * 3 + 2 ] ); return Center * (1.0f / 3.0f); };
1132 Вызывает Partitioner.BuildLocalityLinks( DisjointSet, Bounds, MaterialIndexes, GetCenter )
1134 Объявляет — auto* RESTRICT Graph = Partitioner.NewGraph( NumTris * 3 );
1136 Цикл — for( uint32 i = 0; i < NumTris; i++ )
1138   Записывает в Graph->AdjacencyOffset[i] значение Graph->Adjacency.Num()
1140   Объявляет — uint32 TriIndex = Partitioner.Indexes[i];
1143   Цикл — for( int k = 0; k < 3; k++ )
1145     Вызывает Adjacency.ForAll( 3 * TriIndex + k, [ &Partitioner, Graph ]( int32 EdgeIndex, int32 AdjIndex ) { Partitioner.AddAdjacency( Graph, AdjIndex / 3, 4 * 65 ); } )
1152   Вызывает Partitioner.AddLocalityLinks( Graph, TriIndex, 1 )
1154 Записывает в Graph->AdjacencyOffset[ NumTris ] значение Graph->Adjacency.Num()
1156 Вызывает Partitioner.PartitionStrict( Graph, false )
```

<a id="sym-958969"></a>

## Nanite::FCluster::Split::__anonbc5c016c0a02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1117 · function

```
Nanite::FCluster::Split::__anonbc5c016c0a02( int32 EdgeIndex0, int32 EdgeIndex1 )
```

Лямбда AST · строки 1117–1120

```
1116 Захват лямбды — [ &DisjointSet ]
1118 Если ( EdgeIndex0 > EdgeIndex1 )
1119   Вызывает DisjointSet.UnionSequential( EdgeIndex0 / 3, EdgeIndex1 / 3 )
```

<a id="sym-958970"></a>

## Nanite::FCluster::Split::__anonbc5c016c0b02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1124 · function

```
Nanite::FCluster::Split::__anonbc5c016c0b02( uint32 TriIndex )
```

Лямбда AST · строки 1124–1130

```
1123 Захват лямбды — [ this ]
1125 Объявляет — FVector3f Center;
1126 Записывает в Center значение Verts.GetPosition( Indexes[ TriIndex * 3 + 0 ] )
1127 Обновляет Center операцией += с Verts.GetPosition( Indexes[ TriIndex * 3 + 1 ] )
1128 Обновляет Center операцией += с Verts.GetPosition( Indexes[ TriIndex * 3 + 2 ] )
1129 Возвращает Center * (1.0f / 3.0f)
```

<a id="sym-958971"></a>

## Nanite::FCluster::Split::__anonbc5c016c0c02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1147 · function

```
Nanite::FCluster::Split::__anonbc5c016c0c02( int32 EdgeIndex, int32 AdjIndex )
```

Лямбда AST · строки 1147–1149

```
1146 Захват лямбды — [ &Partitioner, Graph ]
1148 Вызывает Partitioner.AddAdjacency( Graph, AdjIndex / 3, 4 * 65 )
```

<a id="sym-958972"></a>

## Nanite::FCluster::BuildAdjacency

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1159 · function

```
FAdjacency Nanite::FCluster::BuildAdjacency() const
```

AST · строки 1159–1180

```
1161 Объявляет — FAdjacency Adjacency( Indexes.Num() );
1162 Объявляет — FEdgeHash EdgeHash( Indexes.Num() );
1164 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < Indexes.Num(); EdgeIndex++ )
1166   Записывает в Adjacency.Direct[ EdgeIndex ] значение -1
1168   Вызывает EdgeHash.ForAllMatching( EdgeIndex, true, [ this ]( int32 CornerIndex ) { return Verts.GetPosition( Indexes[ CornerIndex ] ); }, [&]( int32 EdgeIndex, int32 OtherEdgeIndex ) { Adjacency.Link( EdgeIndex, OtherEdgeIndex ); } )
1179 Возвращает Adjacency
```

<a id="sym-958973"></a>

## Nanite::FCluster::BuildAdjacency::__anonbc5c016c0d02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1170 · function

```
Nanite::FCluster::BuildAdjacency::__anonbc5c016c0d02( int32 CornerIndex )
```

Лямбда AST · строки 1170–1172

```
1169 Захват лямбды — [ this ]
1171 Возвращает Verts.GetPosition( Indexes[ CornerIndex ] )
```

<a id="sym-958974"></a>

## Nanite::FCluster::BuildAdjacency::__anonbc5c016c0e02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1174 · function

```
Nanite::FCluster::BuildAdjacency::__anonbc5c016c0e02( int32 EdgeIndex, int32 OtherEdgeIndex )
```

Лямбда AST · строки 1174–1176

```
1173 Захват лямбды — [&]
1175 Вызывает Adjacency.Link( EdgeIndex, OtherEdgeIndex )
```

<a id="sym-958975"></a>

## Nanite::FVertexArray::FindOrAddHash

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1182 · function

```
uint32 Nanite::FVertexArray::FindOrAddHash(const float * Vert,uint32 VertIndex,FHashTable & HashTable) const
```

AST · строки 1182–1206

```
1184 Объявляет — const FVector3f& Position = *reinterpret_cast< const FVector3f* >( Vert );
1186 Объявляет — uint32 Hash = HashPosition( Position );
1187 Объявляет — uint32 NewIndex;
1188 Цикл — for( NewIndex = HashTable.First( Hash ); HashTable.IsValid( NewIndex ); NewIndex = HashTable.Next( NewIndex ) )
1190   Объявляет — uint32 i;
1191   Цикл — for( i = 0; i < VertSize; i++ )
1193     Если ( Vert[i] != Array[ NewIndex * VertSize + i ] )
1194       Выходит из ближайшего цикла или switch — break;
1196   Если ( i == VertSize )
1197     Выходит из ближайшего цикла или switch — break;
1199 Если ( !HashTable.IsValid( NewIndex ) )
1201   Записывает в NewIndex значение VertIndex
1202   Вызывает HashTable.Add( Hash, NewIndex )
1205 Возвращает NewIndex
```

<a id="sym-958976"></a>

## Nanite::FCluster::AddVertMismatched

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1209 · function

```
uint32 Nanite::FCluster::AddVertMismatched(uint32 SrcVertIndex,const FCluster & SrcCluster,FHashTable & HashTable,TTransformFunc && TransformFunc)
```

AST · строки 1209–1231

```
1216 Объявляет — const uint32 TempIndex = Verts.Num();
1217 Вызывает Verts.AddUninitialized()
1218 Записывает в Verts.GetPosition( TempIndex ) значение SrcCluster.Verts.GetPosition( SrcVertIndex )
1219 Вызывает CopyAttributes( TempIndex, SrcVertIndex, SrcCluster )
1221 Вызывает TransformFunc( TempIndex )
1223 Объявляет — uint32 NewIndex = Verts.FindOrAddHash( (float*)&Verts.GetPosition( TempIndex ), TempIndex, HashTable );
1224 Если ( NewIndex != TempIndex )
1227   Вызывает Verts.RemoveAt( TempIndex )
1230 Возвращает NewIndex
```

<a id="sym-958977"></a>

## Nanite::FCluster::CopyAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1233 · function

```
void Nanite::FCluster::CopyAttributes(uint32 DstVertIndex,uint32 SrcVertIndex,const FCluster & SrcCluster)
```

Передаёт управление Verts.CopyAttributes с аргументами  DstVertIndex, SrcVertIndex, SrcCluster.Verts . Сам вызов записан как отдельная инструкция.

AST · строки 1233–1239

```
1238 Вызывает Verts.CopyAttributes( DstVertIndex, SrcVertIndex, SrcCluster.Verts )
```

<a id="sym-958978"></a>

## Nanite::FCluster::LerpAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1241 · function

```
void Nanite::FCluster::LerpAttributes(uint32 DstVertIndex,uint32 SrcTriIndex,const FCluster & SrcCluster,const FVector3f & Barycentrics)
```

AST · строки 1241–1253

```
1247 Объявляет — FUintVector3 SrcVertIndexes( SrcCluster.Indexes[ SrcTriIndex * 3 + 0 ], SrcCluster.Indexes[ SrcTriIndex * 3 + 1 ], SrcCluster.Indexes[ SrcTriIndex * 3 + 2 ] );
1252 Вызывает Verts.LerpAttributes( DstVertIndex, SrcVertIndexes, SrcCluster.Verts, Barycentrics )
```

<a id="sym-958979"></a>

## Nanite::FVertexArray::CopyAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1256 · function

```
void Nanite::FVertexArray::CopyAttributes(uint32 DstVertIndex,uint32 SrcVertIndex,const FVertexArray & SrcVerts)
```

AST · строки 1256–1296

```
1261 Если ( Format.Matches( SrcVerts.Format ) )
1263   Объявляет — uint32 AttrSize = VertSize - 3;
1264   Вызывает FMemory::Memcpy( GetAttributes( DstVertIndex ), SrcVerts.GetAttributes( SrcVertIndex ), AttrSize * sizeof( float ) )
1265   Завершает вызов без значения
1268 Записывает в GetNormal( DstVertIndex ) значение SrcVerts.GetNormal( SrcVertIndex )
1270 Если ( Format.bHasTangents )
1272   Записывает в GetTangentX( DstVertIndex ) значение SrcVerts.Format.bHasTangents ? SrcVerts.GetTangentX( SrcVertIndex ) : FVector3f(0.0f)
1273   Записывает в GetTangentYSign( DstVertIndex ) значение SrcVerts.Format.bHasTangents ? SrcVerts.GetTangentYSign( SrcVertIndex ) : 1.0f
1276 Если ( Format.bHasCurveRadius )
1278   Записывает в GetCurveRadius(DstVertIndex) значение SrcVerts.Format.bHasCurveRadius ? SrcVerts.GetCurveRadius(SrcVertIndex) : 0.f
1281 Если ( Format.bHasColors )
1283   Записывает в GetColor( DstVertIndex ) значение SrcVerts.Format.bHasColors ? SrcVerts.GetColor( SrcVertIndex ) : FLinearColor::White
1286 Объявляет — const uint32 NumUVsToCopy = FMath::Min( Format.NumTexCoords, SrcVerts.Format.NumTexCoords );
1287 Вызывает FMemory::Memcpy( GetUVs( DstVertIndex ), SrcVerts.GetUVs( SrcVertIndex ), NumUVsToCopy * sizeof( FVector2f ) )
1288 Если ( Format.NumTexCoords > NumUVsToCopy )
1289   Вызывает FMemory::Memzero( GetUVs( DstVertIndex ) + NumUVsToCopy, ( Format.NumTexCoords - NumUVsToCopy ) * sizeof( FVector2f ) )
1291 Объявляет — const uint32 NumInfluencesToCopy = FMath::Min( Format.NumBoneInfluences, SrcVerts.Format.NumBoneInfluences );
1292 Если ( NumInfluencesToCopy > 0 )
1293   Вызывает FMemory::Memcpy( GetBoneInfluences( DstVertIndex ), SrcVerts.GetBoneInfluences( SrcVertIndex ), NumInfluencesToCopy * sizeof( FVector2f ) )
1294 Если ( Format.NumBoneInfluences > NumInfluencesToCopy )
1295   Вызывает FMemory::Memzero( GetBoneInfluences( DstVertIndex ) + NumInfluencesToCopy, ( Format.NumBoneInfluences - NumInfluencesToCopy ) * sizeof( FVector2f ) )
```

<a id="sym-958980"></a>

## Nanite::FVertexArray::LerpAttributes

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1298 · function

```
void Nanite::FVertexArray::LerpAttributes(uint32 DstVertIndex,const FUintVector3 & SrcVertIndexes,const FVertexArray & SrcVerts,const FVector3f & Barycentrics)
```

AST · строки 1298–1398

```
1304 Вызывает check( Format.NumTexCoords >= SrcVerts.Format.NumTexCoords )
1305 Вызывает check( Format.NumBoneInfluences >= SrcVerts.Format.NumBoneInfluences )
1307 Если ( Format.Matches( SrcVerts.Format ) )
1309   Объявляет — const float* SrcAttributes0 = SrcVerts.GetAttributes( SrcVertIndexes[0] );
1310   Объявляет — const float* SrcAttributes1 = SrcVerts.GetAttributes( SrcVertIndexes[1] );
1311   Объявляет — const float* SrcAttributes2 = SrcVerts.GetAttributes( SrcVertIndexes[2] );
1313   Объявляет — float* DstAttributes = GetAttributes( DstVertIndex );
1314   Объявляет — uint32 AttrSize = Format.GetBoneInfluenceOffset() - 3;
1315   Цикл — for( uint32 i = 0; i < AttrSize; i++ )
1317     Записывает в DstAttributes[i] значение SrcAttributes0[i] * Barycentrics[0] + SrcAttributes1[i] * Barycentrics[1] + SrcAttributes2[i] * Barycentrics[2]
1323 Иначе
1325   Записывает в GetNormal( DstVertIndex ) значение SrcVerts.GetNormal( SrcVertIndexes[0] ) * Barycentrics[0] + SrcVerts.GetNormal( SrcVertIndexes[1] ) * Barycentrics[1] + SrcVerts.GetNormal( SrcVertIndexes[2] ) * Barycentrics[2]
1330   Если ( Format.bHasTangents )
1332     Если ( SrcVerts.Format.bHasTangents )
1334       Записывает в GetTangentX( DstVertIndex ) значение SrcVerts.GetTangentX( SrcVertIndexes[0] ) * Barycentrics[0] + SrcVerts.GetTangentX( SrcVertIndexes[1] ) * Barycentrics[1] + SrcVerts.GetTangentX( SrcVertIndexes[2] ) * Barycentrics[2]
1340       Записывает в GetTangentYSign( DstVertIndex ) значение SrcVerts.GetTangentYSign( SrcVertIndexes[0] ) * Barycentrics[0] + SrcVerts.GetTangentYSign( SrcVertIndexes[1] ) * Barycentrics[1] + SrcVerts.GetTangentYSign( SrcVertIndexes[2] ) * Barycentrics[2]
1345     Иначе
1348       Записывает в GetTangentX( DstVertIndex ) значение FVector3f(0.0f)
1349       Записывает в GetTangentYSign( DstVertIndex ) значение 1.0f
1353   Если ( Format.bHasCurveRadius )
1355     Если ( SrcVerts.Format.bHasCurveRadius )
1358       Записывает в GetCurveRadius( DstVertIndex ) значение SrcVerts.GetCurveRadius( SrcVertIndexes[0] ) * Barycentrics[0] + SrcVerts.GetCurveRadius( SrcVertIndexes[1] ) * Barycentrics[1]
1362     Иначе
1364       Записывает в GetCurveRadius( DstVertIndex ) значение 0.f
1367   Если ( Format.bHasColors )
1369     Если ( SrcVerts.Format.bHasColors )
1371       Записывает в GetColor( DstVertIndex ) значение SrcVerts.GetColor( SrcVertIndexes[0] ) * Barycentrics[0] + SrcVerts.GetColor( SrcVertIndexes[1] ) * Barycentrics[1] + SrcVerts.GetColor( SrcVertIndexes[2] ) * Barycentrics[2]
1376     Иначе
1377       Записывает в GetColor( DstVertIndex ) значение FLinearColor::White
1380   Цикл — for( uint32 UVIndex = 0; UVIndex < SrcVerts.Format.NumTexCoords; UVIndex++ )
1382     Записывает в GetUVs( DstVertIndex )[ UVIndex ] значение SrcVerts.GetUVs( SrcVertIndexes[0] )[ UVIndex ] * Barycentrics[0] + SrcVerts.GetUVs( SrcVertIndexes[1] )[ UVIndex ] * Barycentrics[1] + SrcVerts.GetUVs( SrcVertIndexes[2] )[ UVIndex ] * Barycentrics[2]
1387   Вызывает FMemory::Memzero( GetUVs( DstVertIndex ) + SrcVerts.Format.NumTexCoords, ( Format.NumTexCoords - SrcVerts.Format.NumTexCoords ) * sizeof( FVector2f ) )
1390 Если ( SrcVerts.Format.NumBoneInfluences > 0 )
1393   Объявляет — int32 DomCorner = FMath::Max3Index( Barycentrics[0], Barycentrics[1], Barycentrics[2] );
1394   Объявляет — uint32 DomIndex = SrcVertIndexes[ DomCorner ];
1395   Вызывает FMemory::Memcpy( GetBoneInfluences( DstVertIndex ), SrcVerts.GetBoneInfluences( DomIndex ), SrcVerts.Format.NumBoneInfluences * sizeof( FVector2f ) )
1396   Вызывает FMemory::Memzero( GetBoneInfluences( DstVertIndex ) + SrcVerts.Format.NumBoneInfluences, ( Format.NumBoneInfluences - SrcVerts.Format.NumBoneInfluences ) * sizeof( FVector2f ) )
```

<a id="sym-958981"></a>

## Nanite::FCluster::Bound

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1400 · function

```
void Nanite::FCluster::Bound()
```

AST · строки 1400–1462

```
1402 Записывает в Bounds значение FBounds3f()
1403 Записывает в SurfaceArea значение 0.0f
1405 Объявляет — TArray< FVector3f, TInlineAllocator<128> > Positions;
1406 Вызывает Positions.SetNum( Verts.Num(), EAllowShrinking::No )
1408 Цикл — for( uint32 i = 0; i < Verts.Num(); i++ )
1410   Записывает в Positions[i] значение Verts.GetPosition(i)
1411   Обновляет Bounds операцией += с Positions[i]
1413 Записывает в SphereBounds значение FSphere3f( Positions.GetData(), Positions.Num() )
1414 Записывает в LODBounds значение SphereBounds
1416 Объявляет — float MaxEdgeLength2 = 0.0f;
1419 Цикл — for( int i = 0; i < Indexes.Num(); i += 3 )
1421   Объявляет — FVector3f v[3];
1422   Записывает в v[0] значение Verts.GetPosition( Indexes[ i + 0 ] )
1423   Записывает в v[1] значение Verts.GetPosition( Indexes[ i + 1 ] )
1424   Записывает в v[2] значение Verts.GetPosition( Indexes[ i + 2 ] )
1426   Объявляет — FVector3f Edge01 = v[1] - v[0];
1427   Объявляет — FVector3f Edge12 = v[2] - v[1];
1428   Объявляет — FVector3f Edge20 = v[0] - v[2];
1430   Записывает в MaxEdgeLength2 значение FMath::Max( MaxEdgeLength2, Edge01.SizeSquared() )
1431   Записывает в MaxEdgeLength2 значение FMath::Max( MaxEdgeLength2, Edge12.SizeSquared() )
1432   Записывает в MaxEdgeLength2 значение FMath::Max( MaxEdgeLength2, Edge20.SizeSquared() )
1434   Объявляет — float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size();
1435   Обновляет SurfaceArea операцией += с TriArea
1439 Перебор — for (const FCurveIndex& CurveIndex : CurveIndexes)
1441   Если (CurveIndex.Count >= 2)
1443     Цикл — for (uint32 PointIt = 0; PointIt < CurveIndex.Count-1u; ++PointIt)
1445       Объявляет — const FVector3f P0 = Verts.GetPosition(CurveIndex.Offset + PointIt + 0);
1446       Объявляет — const FVector3f P1 = Verts.GetPosition(CurveIndex.Offset + PointIt + 1);
1447       Объявляет — const float R0 = Verts.GetCurveRadius(CurveIndex.Offset + PointIt + 0);
1448       Объявляет — const float R1 = Verts.GetCurveRadius(CurveIndex.Offset + PointIt + 1);
1450       Объявляет — const FVector3f Edge = P1 - P0;
1451       Объявляет — const float EdgeRadius = (R0 + R1) * 0.5f;
1453       Записывает в MaxEdgeLength2 значение FMath::Max( MaxEdgeLength2, Edge.SizeSquared() )
1455       Объявляет — const float SegmentArea = Edge.Length() * EdgeRadius;
1456       Обновляет SurfaceArea операцией += с SegmentArea
1461 Записывает в EdgeLength значение FMath::Sqrt( MaxEdgeLength2 )
```

<a id="sym-958982"></a>

## Nanite::GenerateRay

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1488 · function

```
void Nanite::GenerateRay(uint32 SampleIndex,uint32 & Seed,FVector3f VoxelCenter,float VoxelSize,FVector3f & Origin,FVector3f & Direction,FVector2f & Time)
```

AST · строки 1488–1525

```
1490 Тело цикла — do
1492   Записывает в Direction значение UniformSampleSphere( SobolSampler( SampleIndex, Seed ) )
1495   Объявляет — const float Sign = Direction.Z >= 0.0f ? 1.0f : -1.0f;
1496   Объявляет — const float a = -1.0f / ( Sign + Direction.Z );
1497   Объявляет — const float b = Direction.X * Direction.Y * a;
1499   Объявляет — FVector3f TangentX( 1.0f + Sign * a * FMath::Square( Direction.X ), Sign * b, -Sign * Direction.X );
1500   Объявляет — FVector3f TangentY( b, Sign + a * FMath::Square( Direction.Y ), -Direction.Y );
1502   Объявляет — FVector2f Disk = UniformSampleDisk( SobolSampler( SampleIndex, Seed ) );
1503   Обновляет Disk операцией *= с VoxelSize * 0.5f * UE_SQRT_3
1505   Записывает в Origin значение TangentX * Disk.X
1506   Обновляет Origin операцией += с TangentY * Disk.Y
1509   Объявляет — const FVector3f InvDir = 1.0f / Direction;
1510   Объявляет — const FVector3f Center = -Origin * InvDir;
1511   Объявляет — const FVector3f Extent = InvDir.GetAbs() * ( VoxelSize * 0.5f );
1512   Объявляет — const FVector3f MinIntersection = Center - Extent;
1513   Объявляет — const FVector3f MaxIntersection = Center + Extent;
1515   Записывает в Time[0] значение MinIntersection.GetMax()
1516   Записывает в Time[1] значение MaxIntersection.GetMin()
1490 Условие продолжения — ( Time[0] >= Time[1] )
1519 Обновляет Origin операцией += с VoxelCenter
1522 Обновляет Origin операцией += с Direction * Time[0]
1523 Обновляет Time[1] операцией -= с Time[0]
1524 Записывает в Time[0] значение 0.0f
```

<a id="sym-958983"></a>

## Nanite::GenerateRay

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1529 · function

```
void Nanite::GenerateRay(uint32 SampleIndex,uint32 & Seed,FVector3f VoxelCenter,float VoxelSize,FVector3f & Origin,FVector3f & Direction,FVector2f & Time)
```

AST · строки 1529–1553

```
1533 Записывает в Direction значение UniformSampleSphere( SobolSampler( SampleIndex, Seed ) )
1536 Объявляет — const float Sign = Direction.Z >= 0.0f ? 1.0f : -1.0f;
1537 Объявляет — const float a = -1.0f / ( Sign + Direction.Z );
1538 Объявляет — const float b = Direction.X * Direction.Y * a;
1540 Объявляет — FVector3f TangentX( 1.0f + Sign * a * FMath::Square( Direction.X ), Sign * b, -Sign * Direction.X );
1541 Объявляет — FVector3f TangentY( b, Sign + a * FMath::Square( Direction.Y ), -Direction.Y );
1544 Объявляет — FVector2f Disk = GaussianSampleDisk( SobolSampler( SampleIndex, Seed ), 0.5f, 1.0f );
1545 Обновляет Disk операцией *= с VoxelSize
1547 Записывает в Origin значение VoxelCenter
1548 Обновляет Origin операцией += с TangentX * Disk.X
1549 Обновляет Origin операцией += с TangentY * Disk.Y
1551 Записывает в Time[0] значение -0.5f * VoxelSize
1552 Записывает в Time[1] значение +0.5f * VoxelSize
```

<a id="sym-958984"></a>

## Nanite::GenerateRayAligned

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1557 · function

```
void Nanite::GenerateRayAligned(uint32 SampleIndex,uint32 & Seed,FVector3f VoxelCenter,float VoxelSize,FVector3f & Origin,FVector3f & Direction,FVector2f & Time)
```

AST · строки 1557–1580

```
1559 Объявляет — uint32 RandIndex = SampleIndex + EvolveSobolSeed( Seed );
1560 Объявляет — uint32 Face = RandIndex % 6;
1561 Объявляет — float Sign = (Face & 1) ? 1.0f : -1.0f;
1563 Объявляет — const int32 SwizzleZ = Face >> 1;
1564 Объявляет — const int32 SwizzleX = ( 1 << SwizzleZ ) & 3;
1565 Объявляет — const int32 SwizzleY = ( 1 << SwizzleX ) & 3;
1567 Объявляет — FVector2f Sobol = SobolSampler( SampleIndex, Seed );
1569 Записывает в Origin значение VoxelCenter
1570 Обновляет Origin[ SwizzleX ] операцией += с VoxelSize * ( Sobol.X - 1.0f )
1571 Обновляет Origin[ SwizzleY ] операцией += с VoxelSize * ( Sobol.Y - 1.0f )
1572 Обновляет Origin[ SwizzleZ ] операцией -= с VoxelSize * 0.5f * Sign
1574 Записывает в Direction[ SwizzleX ] значение 0.0f
1575 Записывает в Direction[ SwizzleY ] значение 0.0f
1576 Записывает в Direction[ SwizzleZ ] значение Sign
1578 Записывает в Time[0] значение 0.0f
1579 Записывает в Time[1] значение VoxelSize
```

<a id="sym-958985"></a>

## Nanite::TestCrosshair

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1582 · function

```
bool Nanite::TestCrosshair(const FRayTracingScene & RayTracingScene,const FVector3f & VoxelCenter,float VoxelSize,uint32 & HitInstanceIndex,uint32 & HitClusterIndex,uint32 & HitTriIndex,FVector3f & HitBarycentrics)
```

AST · строки 1582–1601

```
1584 Объявляет — FVector2f Time( 0.0f, VoxelSize );
1585 Цикл — for( int j = 0; j < 3; j++ )
1587   Объявляет — FVector3f Origin = VoxelCenter;
1588   Обновляет Origin[j] операцией -= с 0.5f * VoxelSize
1589   Объявляет — FVector3f Direction( 0.0f );
1590   Записывает в Direction[j] значение 1.0f
1593   Объявляет — FRay1 Ray = {};
1594   Вызывает Ray.SetRay( Origin, Direction, Time )
1596   Вызывает RayTracingScene.Intersect1( Ray )
1597   Если ( RayTracingScene.GetHit( Ray, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) )
1598     Возвращает true
1600 Возвращает false
```

<a id="sym-958986"></a>

## Nanite::FCluster::Voxelize

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1604 · function

```
void Nanite::FCluster::Voxelize(FClusterDAG & DAG,TArrayView<const FClusterRef> Children,float VoxelSize)
```

AST · строки 1604–2155

```
1606 Если ( DAG.Settings.bVoxelNDF || ( DAG.Settings.bVoxelOpacity && DAG.Settings.NumRays > 1 ) )
1607   Записывает в Verts.Format.bHasColors значение true
1609 Перебор — for( FClusterRef ChildRef : Children )
1611   Объявляет — const FCluster& Child = ChildRef.GetCluster( DAG );
1613   Объявляет — const uint8 NumBoneInfluences = ChildRef.IsInstance() ? uint8(DAG.AssemblyInstanceData[ ChildRef.InstanceIndex ].NumBoneInfluences) : Child.Verts.Format.NumBoneInfluences;
1617   Записывает в Verts.Format.NumTexCoords значение FMath::Max( Verts.Format.NumTexCoords, Child.Verts.Format.NumTexCoords )
1618   Записывает в Verts.Format.NumBoneInfluences значение FMath::Max( Verts.Format.NumBoneInfluences, NumBoneInfluences )
1619   Обновляет Verts.Format.bHasTangents операцией |= с Child.Verts.Format.bHasTangents
1620   Обновляет Verts.Format.bHasCurveRadius операцией |= с Child.Verts.Format.bHasCurveRadius
1621   Обновляет Verts.Format.bHasColors операцией |= с Child.Verts.Format.bHasColors
1624   Записывает в MipLevel значение FMath::Max( MipLevel, Child.MipLevel + 1 )
1626   Записывает в GUID значение Murmur64( { GUID, Child.GUID } )
1629 Ветка препроцессора — #if RAY_TRACE_VOXELS
1631   Записывает в Verts.Format.NumTexCoords значение FMath::Max( Verts.Format.NumTexCoords, DAG.MaxTexCoords )
1632   Записывает в Verts.Format.NumBoneInfluences значение FMath::Max( Verts.Format.NumBoneInfluences, DAG.MaxBoneInfluences )
1633   Обновляет Verts.Format.bHasTangents операцией |= с DAG.bHasTangents
1634   Обновляет Verts.Format.bHasCurveRadius операцией |= с DAG.bHasCurveRadius
1635   Обновляет Verts.Format.bHasColors операцией |= с DAG.bHasColors
1638 Вызывает Verts.InitFormat()
1640 Объявляет — TSparseMap< FIntVector3, uint32 > VoxelMap;
1642 Вызывает check( VoxelSize > 0.0f )
1643 Объявляет — const float RcpVoxelSize = 1.0f / VoxelSize;
1645 Перебор — for( FClusterRef ChildRef : Children )
1647   Объявляет — const FCluster& Child = ChildRef.GetCluster( DAG );
1649   Объявляет — FMatrix44f Transform = FMatrix44f::Identity;
1650   Объявляет — bool bTransform = ChildRef.IsInstance();
1651   Если ( bTransform )
1653     Записывает в Transform значение ChildRef.GetTransform( DAG )
1656   Если ( Child.NumTris )
1658     Цикл — for( uint32 TriIndex = 0; TriIndex < Child.NumTris; TriIndex++ )
1660       Объявляет — FVector3f Triangle[3];
1661       Цикл — for( int k = 0; k < 3; k++ )
1663         Записывает в Triangle[k] значение Child.Verts.GetPosition( Child.Indexes[ TriIndex * 3 + k ] )
1664         Если ( bTransform )
1665           Записывает в Triangle[k] значение Transform.TransformPosition( Triangle[k] )
1666         Обновляет Triangle[k] операцией *= с RcpVoxelSize
1669       Вызывает VoxelizeTri26( Triangle, [&]( const FIntVector3& Voxel, const FVector3f& Barycentrics ) { VoxelMap.FindOrAdd( Voxel, VoxelMap.Num() ); } )
1676   Иначе
1678     Объявляет — auto AddVoxels = [&]( const FVector3f& Center, float Extent ) { FBounds3f VoxelBounds = { Center - Extent, Center + Extent }; if( bTransform ) VoxelBounds = VoxelBounds.TransformBy( Transform ); const FIntVector3 MinVoxel = FloorToInt( FVector3f( VoxelBounds.Min ) * RcpVoxelSize ); const FIntVector3 MaxVoxel = FloorToInt( FVector3f( VoxelBounds.Max ) * RcpVoxelSize ); for( int32 z = MinVoxel.Z; z <= MaxVoxel.Z; z++ ) { for( int32 y = MinVoxel.Y; y <= MaxVoxel.Y; y++ ) { for( int32 x = MinVoxel.X; x <= MaxVoxel.X; x++ ) { VoxelMap.FindOrAdd( FIntVector3(x,y,z), VoxelMap.Num() ); } } } };
1699     Цикл — for( int32 BrickIndex = 0; BrickIndex < Child.Bricks.Num(); BrickIndex++ )
1701       Объявляет — int32 MaterialIndex = Child.MaterialIndexes[ BrickIndex ];
1703       Объявляет — uint32 NumVoxels = FMath::CountBits64( Child.Bricks[ BrickIndex ].VoxelMask );
1704       Цикл — for( uint32 i = 0; i < NumVoxels; i++ )
1706         Объявляет — uint32 VertIndex = Child.Bricks[ BrickIndex ].VertOffset + i;
1708         Вызывает AddVoxels( Child.Verts.GetPosition( VertIndex ), Child.LODError * 0.5f )
1712     Ветка препроцессора — #if RAY_TRACE_VOXELS
1713       Перебор — for( const FIntVector3& Voxel : Child.ExtraVoxels )
1715         Вызывает AddVoxels( ( Voxel + 0.5f ) * Child.LODError, Child.LODError * 0.5f )
1721 Ветка препроцессора — #if RAY_TRACE_VOXELS
1722   Объявляет — const FRayTracingScene& RayTracingScene = DAG.RayTracingScene;
1724   Вызывает check( ExtraVoxels.Num() == 0 )
1726   Объявляет — const float RayBackUp = VoxelSize * DAG.Settings.RayBackUp;
1728   Объявляет — const uint32 NumRayPackets = FMath::DivideAndRoundUp( DAG.Settings.NumRays, 16u );
1729   Объявляет — const uint32 NumRayVariations = 64;
1731   Объявляет — TArray< FRay16 > Rays;
1732   Если ( DAG.Settings.NumRays > 1 )
1734     Вызывает Rays.AddZeroed( NumRayPackets * NumRayVariations )
1736     Цикл — for( int32 i = 0; i < Rays.Num(); i++ )
1738       Цикл — for( uint32 j = 0; j < 16; j++ )
1740         Объявляет — uint32 SampleIndex = ReverseBits( 16 * i + j );
1741         Объявляет — uint32 Seed = 0;
1743         Объявляет — FVector3f Origin;
1744         Объявляет — FVector3f Direction;
1745         Объявляет — FVector2f Time;
1746         Если ( DAG.Settings.bSeparable )
1748           Вызывает GenerateRayAligned( SampleIndex, Seed, FVector3f( 0.0f ), VoxelSize, Origin, Direction, Time )
1750           Обновляет Origin операцией -= с Direction * VoxelSize
1751           Обновляет Time[1] операцией += с VoxelSize * 2.0f
1753         Иначе
1755           Вызывает GenerateRay( SampleIndex, Seed, FVector3f( 0.0f ), VoxelSize, Origin, Direction, Time )
1757           Обновляет Origin операцией -= с Direction * RayBackUp
1758           Обновляет Time[1] операцией += с RayBackUp
1761         Вызывает Rays[i].SetRay( j, Origin, Direction, Time )
1766   Операция — static_assert( NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS <= 25 );
1767   Операция — struct FSampledVoxel { float Coverage; //TEMP TSGGX< float > NDF; uint32 ClusterIndex; uint32 InstanceIndex : NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS; uint32 TriIndex : 32 - NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS; uint16 Barycentrics[2]; }
1778   Объявляет — TArray< FSampledVoxel > SampledVoxels;
1779   Вызывает SampledVoxels.AddZeroed( VoxelMap.Num() )
1781   Вызывает ParallelFor( TEXT("Nanite.VoxelizeTrace.PF"), VoxelMap.Num(), 4, [&]( int32 VoxelIndex ) { FIntVector3 Voxel = VoxelMap.Get( FSetElementId::FromInteger( VoxelIndex ) ).Key; FVector3f VoxelCenter = ( Voxel + 0.5f ) * VoxelSize; FSampledVoxel& SampledVoxel = SampledVoxels[ VoxelIndex ]; uint32 HitInstanceIndex = 0; uint32 HitClusterIndex = 0; uint32 HitTriIndex = 0; FVector3f HitBarycentrics; uint16 HitCount = 0; uint16 RayCount = 0; if( DAG.Settings.NumRays > 1 ) { uint32 HitCountDim[3] = {}; uint32 RayCountDim[3] = {}; int32 VaritationIndex = VoxelIndex & ( NumRayVariations - 1 ); for( uint32 PacketIndex = 0; PacketIndex < NumRayPackets; PacketIndex++ ) { FRay16 Ray16 = Rays[ PacketIndex + VaritationIndex * NumRayPackets ]; for( int j = 0; j < 16; j++ ) { Ray16.ray.org_x[j] += VoxelCenter.X; Ray16.ray.org_y[j] += VoxelCenter.Y; Ray16.ray.org_z[j] += VoxelCenter.Z; } RayTracingScene.Intersect16( Ray16 ); RayCount += 16; for( int j = 0; j < 16; j++ ) { uint32 Dim = FMath::Max3Index( FMath::Abs( Ray16.ray.dir_x[j] ), FMath::Abs( Ray16.ray.dir_y[j] ), FMath::Abs( Ray16.ray.dir_z[j] ) ); RayCountDim[ Dim ]++; if( RayTracingScene.GetHit( Ray16, j, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) ) { if( DAG.Settings.bSeparable ) { if( Ray16.ray.tfar[j] < VoxelSize || Ray16.ray.tfar[j] > VoxelSize * 2.0f ) { RayCount--; RayCountDim[ Dim ]--; continue; } } else if( Ray16.ray.tfar[j] < RayBackUp ) { RayCount--; continue; } HitCount++; HitCountDim[ Dim ]++; // Sample attributes from hit triangle FCluster& HitCluster = DAG.Clusters[ HitClusterIndex ]; FVector3f HitNormal = HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 0 ] ) * HitBarycentrics[0] + HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 1 ] ) * HitBarycentrics[1] + HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 2 ] ) * HitBarycentrics[2]; if( HitInstanceIndex != ~0u ) { const FMatrix44f& Transform = DAG.AssemblyInstanceData[ HitInstanceIndex ].Transform; HitNormal = Transform.GetMatrixWithoutScale().TransformVector( HitNormal ); } HitNormal.Normalize(); SampledVoxel.NDF += HitNormal; } } } if( DAG.Settings.bSeparable ) { // Force covered if all rays along 1 axis hit something if( ( RayCountDim[0] && RayCountDim[0] == HitCountDim[0] ) || ( RayCountDim[1] && RayCountDim[1] == HitCountDim[1] ) || ( RayCountDim[2] && RayCountDim[2] == HitCountDim[2] ) ) { uint32 Dummy1, Dummy2, Dummy3; FVector3f Dummy4; if( TestCrosshair( RayTracingScene, VoxelCenter, VoxelSize, Dummy1, Dummy2, Dummy3, Dummy4 ) ) RayCount = HitCount; } } } else { if( DAG.Settings.bSeparable ) { RayCount++; if( TestCrosshair( RayTracingScene, VoxelCenter, VoxelSize, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) ) HitCount++; } else { uint32 TileID; TileID = FMath::MortonCode3( Voxel.X & 1023 ); TileID |= FMath::MortonCode3( Voxel.Y & 1023 ) << 1; TileID |= FMath::MortonCode3( Voxel.Z & 1023 ) << 2; FRay1 Ray = {}; { uint32 SampleIndex = ReverseBits( TileID ); uint32 Seed = 0; FVector3f Origin; FVector3f Direction; FVector2f Time; GenerateRay( SampleIndex, Seed, VoxelCenter, VoxelSize, Origin, Direction, Time ); Ray.SetRay( Origin, Direction, Time ); } RayTracingScene.Intersect1( Ray ); RayCount++; if( RayTracingScene.GetHit( Ray, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) ) HitCount++; } } if( RayCount > 0 ) { SampledVoxel.NDF /= RayCount; SampledVoxel.Coverage = (float)HitCount / RayCount; } if( HitCount > 0 ) { SampledVoxel.ClusterIndex = HitClusterIndex; SampledVoxel.InstanceIndex = HitInstanceIndex; SampledVoxel.TriIndex = HitTriIndex; SampledVoxel.Barycentrics[0] = (uint16)FMath::RoundToInt32( HitBarycentrics[0] * 65535.0f ); SampledVoxel.Barycentrics[1] = (uint16)FMath::RoundToInt32( HitBarycentrics[1] * 65535.0f ); SampledVoxel.Barycentrics[1] = FMath::Min< uint16 >( SampledVoxel.Barycentrics[1], 65535 - SampledVoxel.Barycentrics[0] ); } }, EParallelForFlags::Unbalanced )
1928   Объявляет — uint32 Seed = 0;
1929   Если ( DAG.Settings.NumRays > 1 && !DAG.Settings.bVoxelOpacity )
1931     Объявляет — FBinaryHeap< float > CoverageHeap( VoxelMap.Num(), VoxelMap.GetMaxIndex() );
1932     Объявляет — float CoverageSum = 0.0f;
1934     Цикл — for( auto It = VoxelMap.CreateIterator(); It; ++It )
1936       Объявляет — FSampledVoxel& SampledVoxel = SampledVoxels[ It.Value() ];
1938       Если ( SampledVoxel.Coverage > 0.0f )
1940         Вызывает CoverageHeap.Add( SampledVoxel.Coverage, It.GetId().AsInteger() )
1941         Обновляет CoverageSum операцией += с SampledVoxel.Coverage
1943       Иначе
1946         Если ( DAG.Settings.NumRays < 32 )
1947           Вызывает ExtraVoxels.Add( It.Key() )
1949         Вызывает It.RemoveCurrent()
1953     Цикл с условием — while( (float)CoverageHeap.Num() > CoverageSum )
1955       Объявляет — uint32 VoxelIndex = CoverageHeap.Top();
1956       Объявляет — float Coverage = CoverageHeap.GetKey( VoxelIndex );
1957       Вызывает CoverageHeap.Pop()
1959       Объявляет — FSetElementId VoxelId = FSetElementId::FromInteger( VoxelIndex );
1961       Объявляет — FIntVector3 Voxel = VoxelMap.Get( VoxelId ).Key;
1962       Вызывает VoxelMap.Remove( VoxelId )
1965       Вызывает ExtraVoxels.Add( Voxel )
1967       Объявляет — FSampledVoxel& SelfData = SampledVoxels[ VoxelIndex ];
1969       Объявляет — float TotalWeight = 0.0f;
1972       Операция — struct FNeighbor { FSetElementId Id; float Weight; }
1977       Объявляет — TArray< FNeighbor, TFixedAllocator<27> > Neighbors;
1978       Цикл — for( int32 z = -1; z <= 1; z++ )
1980         Цикл — for( int32 y = -1; y <= 1; y++ )
1982           Цикл — for( int32 x = -1; x <= 1; x++ )
1984             Объявляет — FSetElementId NeighborId = VoxelMap.FindId( Voxel + FIntVector3(x,y,z) );
1985             Если ( NeighborId.IsValidId() )
1987               Объявляет — FVector3f Direction( FIntVector3(x,y,z) );
1988               Вызывает Direction.Normalize()
1990               Объявляет — FSampledVoxel& NeighborData = SampledVoxels[ VoxelMap.Get( NeighborId ).Value ];
1992               Объявляет — float Weight = SelfData.NDF.ProjectedArea( Direction );
1994               Если (Weight > 0.0f)
1996                 Вызывает Neighbors.Add( { NeighborId, Weight } )
1997                 Обновляет TotalWeight операцией += с Weight
2004       Перебор — for( FNeighbor& Neighbor : Neighbors )
2006         Объявляет — uint32 AdjIndex = Neighbor.Id.AsInteger();
2008         Объявляет — FSampledVoxel& NeighborData = SampledVoxels[ VoxelMap.Get( Neighbor.Id ).Value ];
2010         Объявляет — float SrcCoverage = Coverage * Neighbor.Weight / TotalWeight;
2011         Объявляет — float DstCoverage = CoverageHeap.GetKey( AdjIndex );
2014         Объявляет — float SrcBlend = 1.0f - 0.5f * DstCoverage;
2015         Объявляет — float DstBlend = 1.0f - 0.5f * SrcCoverage;
2018         Объявляет — float Rand = ( EvolveSobolSeed( Seed ) >> 8 ) * 5.96046447754e-08f;
2019         Если ( SrcCoverage * SrcBlend > ( SrcCoverage * SrcBlend + DstCoverage * DstBlend ) * Rand )
2021           Записывает в NeighborData.ClusterIndex значение SelfData.ClusterIndex
2022           Записывает в NeighborData.InstanceIndex значение SelfData.InstanceIndex
2023           Записывает в NeighborData.TriIndex значение SelfData.TriIndex
2024           Записывает в NeighborData.Barycentrics[0] значение SelfData.Barycentrics[0]
2025           Записывает в NeighborData.Barycentrics[1] значение SelfData.Barycentrics[1]
2028         Обновляет SrcBlend операцией *= с Neighbor.Weight / TotalWeight
2030         Записывает в NeighborData.NDF значение SrcBlend * SelfData.NDF + DstBlend * NeighborData.NDF
2034         Записывает в NeighborData.Coverage значение SrcCoverage + DstCoverage - SrcCoverage * DstCoverage
2036         Вызывает CoverageHeap.Update( NeighborData.Coverage, AdjIndex )
2040   Иначе
2042     Цикл — for( auto It = VoxelMap.CreateIterator(); It; ++It )
2044       Объявляет — FSampledVoxel& SampledVoxel = SampledVoxels[ It.Value() ];
2046       Если ( SampledVoxel.Coverage == 0.0f )
2049         Если ( DAG.Settings.NumRays < 32 )
2050           Вызывает ExtraVoxels.Add( It.Key() )
2052         Вызывает It.RemoveCurrent()
2058   Перебор — for( auto& Voxel : VoxelMap )
2060     Объявляет — uint32 OldIndex = Voxel.Value;
2061     Объявляет — uint32 NewIndex = Voxel.Value = Verts.AddUninitialized();
2063     Объявляет — FSampledVoxel& SampledVoxel = SampledVoxels[ OldIndex ];
2065     Объявляет — const FCluster& Cluster = DAG.Clusters[ SampledVoxel.ClusterIndex ];
2067     Вызывает MaterialIndexes.Add( Cluster.MaterialIndexes[ SampledVoxel.TriIndex ] )
2069     Записывает в Verts.GetPosition( NewIndex ) значение ( Voxel.Key + 0.5f ) * VoxelSize
2071     Объявляет — FVector3f Barycentrics;
2072     Записывает в Barycentrics[0] значение SampledVoxel.Barycentrics[0] / 65535.0f
2073     Записывает в Barycentrics[1] значение SampledVoxel.Barycentrics[1] / 65535.0f
2074     Записывает в Barycentrics[2] значение 1.0f - Barycentrics[0] - Barycentrics[1]
2076     Вызывает LerpAttributes( NewIndex, SampledVoxel.TriIndex, Cluster, Barycentrics )
2078     Если ( SampledVoxel.InstanceIndex != NANITE_MAX_ASSEMBLY_TRANSFORMS )
2080       Объявляет — const FAssemblyInstanceData& InstanceData = DAG.AssemblyInstanceData[ SampledVoxel.InstanceIndex ];
2082       Если ( Verts.Format.bHasTangents )
2084         Объявляет — FVector3f& TangentX = Verts.GetTangentX( NewIndex );
2085         Записывает в TangentX значение InstanceData.Transform.GetMatrixWithoutScale().TransformVector( TangentX )
2089       Если ( Verts.Format.bHasCurveRadius )
2091         Объявляет — float& CurveRadius = Verts.GetCurveRadius( NewIndex );
2092         Обновляет CurveRadius операцией *= с InstanceData.Transform.GetMaximumAxisScale()
2096       Если ( InstanceData.NumBoneInfluences > 0 )
2098         Вызывает check( Verts.Format.NumBoneInfluences >= InstanceData.NumBoneInfluences )
2099         Вызывает FMemory::Memcpy( Verts.GetBoneInfluences( NewIndex ), &DAG.AssemblyBoneInfluences[ InstanceData.FirstBoneInfluence ], InstanceData.NumBoneInfluences * sizeof( FVector2f ) )
2104       Вызывает FMemory::Memzero( Verts.GetBoneInfluences( NewIndex ) + InstanceData.NumBoneInfluences, (Verts.Format.NumBoneInfluences - InstanceData.NumBoneInfluences) * sizeof( FVector2f ) )
2109     Если ( DAG.Settings.bVoxelNDF )
2111       Объявляет — FVector3f AvgNormal;
2112       Объявляет — FVector2f Alpha;
2113       Вызывает SampledVoxel.NDF.FitIsotropic( AvgNormal, Alpha )
2115       Записывает в Verts.GetNormal( NewIndex ) значение AvgNormal
2117       Если ( Alpha.X > Alpha.Y )
2118         Записывает в Verts.GetColor( NewIndex ).A значение 1.0f - 0.5f * Alpha.Y / Alpha.X
2119       Иначе
2120         Записывает в Verts.GetColor( NewIndex ).A значение 0.5f * Alpha.X / Alpha.Y
2123     Если ( DAG.Settings.bVoxelOpacity )
2125       Записывает в Verts.GetColor( NewIndex ).B значение SampledVoxel.Coverage
2128     Вызывает CorrectAttributesFunctions[ Verts.Format.bHasTangents ][ Verts.Format.bHasCurveRadius ][ Verts.Format.bHasColors ]( Verts.GetAttributes( NewIndex ) )
2131   Если ( VoxelMap.Num() == 0 )
2136     Объявляет — const FCluster& FirstChild = Children[0].GetCluster( DAG );
2138     Объявляет — const FVector3f Center = FirstChild.Verts.GetPosition( 0 ) * RcpVoxelSize;
2139     Объявляет — const FIntVector3 Voxel = FloorToInt( Center );
2141     Вызывает VoxelMap.Add( Voxel, 0 )
2143     Вызывает Verts.AddUninitialized()
2144     Вызывает MaterialIndexes.Add( FirstChild.MaterialIndexes[ 0 ] )
2146     Записывает в Verts.GetPosition( 0 ) значение ( Voxel + 0.5f ) * VoxelSize
2148     Вызывает CopyAttributes( 0, 0, FirstChild )
2152 Вызывает check( MaterialIndexes.Num() > 0 )
2154 Вызывает VoxelsToBricks( VoxelMap )
```

<a id="sym-958987"></a>

## Nanite::FCluster::Voxelize::__anonbc5c016c0f02

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1671 · function

```
Nanite::FCluster::Voxelize::__anonbc5c016c0f02( const FIntVector3& Voxel, const FVector3f& Barycentrics )
```

Лямбда AST · строки 1671–1673

```
1670 Захват лямбды — [&]
1672 Вызывает VoxelMap.FindOrAdd( Voxel, VoxelMap.Num() )
```

<a id="sym-958988"></a>

## Nanite::FCluster::Voxelize::__anonbc5c016c1002

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1679 · function

```
Nanite::FCluster::Voxelize::__anonbc5c016c1002( const FVector3f& Center, float Extent )
```

Лямбда AST · строки 1679–1697

```
1678 Захват лямбды — [&]
1680 Объявляет — FBounds3f VoxelBounds = { Center - Extent, Center + Extent };
1681 Если ( bTransform )
1682   Записывает в VoxelBounds значение VoxelBounds.TransformBy( Transform )
1684 Объявляет — const FIntVector3 MinVoxel = FloorToInt( FVector3f( VoxelBounds.Min ) * RcpVoxelSize );
1685 Объявляет — const FIntVector3 MaxVoxel = FloorToInt( FVector3f( VoxelBounds.Max ) * RcpVoxelSize );
1687 Цикл — for( int32 z = MinVoxel.Z; z <= MaxVoxel.Z; z++ )
1689   Цикл — for( int32 y = MinVoxel.Y; y <= MaxVoxel.Y; y++ )
1691     Цикл — for( int32 x = MinVoxel.X; x <= MaxVoxel.X; x++ )
1693       Вызывает VoxelMap.FindOrAdd( FIntVector3(x,y,z), VoxelMap.Num() )
```

<a id="sym-958989"></a>

## Nanite::FCluster::Voxelize::__anonbc5c016c1102

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 1783 · function

```
Nanite::FCluster::Voxelize::__anonbc5c016c1102( int32 VoxelIndex )
```

Лямбда AST · строки 1783–1925

```
1782 Захват лямбды — [&]
1784 Объявляет — FIntVector3 Voxel = VoxelMap.Get( FSetElementId::FromInteger( VoxelIndex ) ).Key;
1786 Объявляет — FVector3f VoxelCenter = ( Voxel + 0.5f ) * VoxelSize;
1788 Объявляет — FSampledVoxel& SampledVoxel = SampledVoxels[ VoxelIndex ];
1790 Объявляет — uint32 HitInstanceIndex = 0;
1791 Объявляет — uint32 HitClusterIndex = 0;
1792 Объявляет — uint32 HitTriIndex = 0;
1793 Объявляет — FVector3f HitBarycentrics;
1794 Объявляет — uint16 HitCount = 0;
1795 Объявляет — uint16 RayCount = 0;
1796 Если ( DAG.Settings.NumRays > 1 )
1798   Объявляет — uint32 HitCountDim[3] = {};
1799   Объявляет — uint32 RayCountDim[3] = {};
1801   Объявляет — int32 VaritationIndex = VoxelIndex & ( NumRayVariations - 1 );
1802   Цикл — for( uint32 PacketIndex = 0; PacketIndex < NumRayPackets; PacketIndex++ )
1804     Объявляет — FRay16 Ray16 = Rays[ PacketIndex + VaritationIndex * NumRayPackets ];
1805     Цикл — for( int j = 0; j < 16; j++ )
1807       Обновляет Ray16.ray.org_x[j] операцией += с VoxelCenter.X
1808       Обновляет Ray16.ray.org_y[j] операцией += с VoxelCenter.Y
1809       Обновляет Ray16.ray.org_z[j] операцией += с VoxelCenter.Z
1812     Вызывает RayTracingScene.Intersect16( Ray16 )
1813     Обновляет RayCount операцией += с 16
1815     Цикл — for( int j = 0; j < 16; j++ )
1817       Объявляет — uint32 Dim = FMath::Max3Index( FMath::Abs( Ray16.ray.dir_x[j] ), FMath::Abs( Ray16.ray.dir_y[j] ), FMath::Abs( Ray16.ray.dir_z[j] ) );
1818       Операция — RayCountDim[ Dim ]++
1820       Если ( RayTracingScene.GetHit( Ray16, j, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) )
1822         Если ( DAG.Settings.bSeparable )
1824           Если ( Ray16.ray.tfar[j] < VoxelSize || Ray16.ray.tfar[j] > VoxelSize * 2.0f )
1827             Операция — RayCount--
1828             Операция — RayCountDim[ Dim ]--
1829             Переходит к следующей итерации — continue;
1832         Иначе
1832           Если ( Ray16.ray.tfar[j] < RayBackUp )
1834             Операция — RayCount--
1835             Переходит к следующей итерации — continue;
1838         Операция — HitCount++
1839         Операция — HitCountDim[ Dim ]++
1842         Объявляет — FCluster& HitCluster = DAG.Clusters[ HitClusterIndex ];
1844         Объявляет — FVector3f HitNormal = HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 0 ] ) * HitBarycentrics[0] + HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 1 ] ) * HitBarycentrics[1] + HitCluster.Verts.GetNormal( HitCluster.Indexes[ HitTriIndex * 3 + 2 ] ) * HitBarycentrics[2];
1849         Если ( HitInstanceIndex != ~0u )
1851           Объявляет — const FMatrix44f& Transform = DAG.AssemblyInstanceData[ HitInstanceIndex ].Transform;
1852           Записывает в HitNormal значение Transform.GetMatrixWithoutScale().TransformVector( HitNormal )
1855         Вызывает HitNormal.Normalize()
1856         Обновляет SampledVoxel.NDF операцией += с HitNormal
1861   Если ( DAG.Settings.bSeparable )
1864     Если ( ( RayCountDim[0] && RayCountDim[0] == HitCountDim[0] ) || ( RayCountDim[1] && RayCountDim[1] == HitCountDim[1] ) || ( RayCountDim[2] && RayCountDim[2] == HitCountDim[2] ) )
1868       Объявляет — uint32 Dummy1, Dummy2, Dummy3;
1869       Объявляет — FVector3f Dummy4;
1870       Если ( TestCrosshair( RayTracingScene, VoxelCenter, VoxelSize, Dummy1, Dummy2, Dummy3, Dummy4 ) )
1871         Записывает в RayCount значение HitCount
1875 Иначе
1877   Если ( DAG.Settings.bSeparable )
1879     Операция — RayCount++
1880     Если ( TestCrosshair( RayTracingScene, VoxelCenter, VoxelSize, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) )
1881       Операция — HitCount++
1883   Иначе
1885     Объявляет — uint32 TileID;
1886     Записывает в TileID значение FMath::MortonCode3( Voxel.X & 1023 )
1887     Обновляет TileID операцией |= с FMath::MortonCode3( Voxel.Y & 1023 ) << 1
1888     Обновляет TileID операцией |= с FMath::MortonCode3( Voxel.Z & 1023 ) << 2
1890     Объявляет — FRay1 Ray = {};
1892     Объявляет — uint32 SampleIndex = ReverseBits( TileID );
1893     Объявляет — uint32 Seed = 0;
1895     Объявляет — FVector3f Origin;
1896     Объявляет — FVector3f Direction;
1897     Объявляет — FVector2f Time;
1898     Вызывает GenerateRay( SampleIndex, Seed, VoxelCenter, VoxelSize, Origin, Direction, Time )
1899     Вызывает Ray.SetRay( Origin, Direction, Time )
1902     Вызывает RayTracingScene.Intersect1( Ray )
1903     Операция — RayCount++
1905     Если ( RayTracingScene.GetHit( Ray, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics ) )
1906       Операция — HitCount++
1910 Если ( RayCount > 0 )
1912   Обновляет SampledVoxel.NDF операцией /= с RayCount
1913   Записывает в SampledVoxel.Coverage значение (float)HitCount / RayCount
1916 Если ( HitCount > 0 )
1918   Записывает в SampledVoxel.ClusterIndex значение HitClusterIndex
1919   Записывает в SampledVoxel.InstanceIndex значение HitInstanceIndex
1920   Записывает в SampledVoxel.TriIndex значение HitTriIndex
1921   Записывает в SampledVoxel.Barycentrics[0] значение (uint16)FMath::RoundToInt32( HitBarycentrics[0] * 65535.0f )
1922   Записывает в SampledVoxel.Barycentrics[1] значение (uint16)FMath::RoundToInt32( HitBarycentrics[1] * 65535.0f )
1923   Записывает в SampledVoxel.Barycentrics[1] значение FMath::Min< uint16 >( SampledVoxel.Barycentrics[1], 65535 - SampledVoxel.Barycentrics[0] )
```

<a id="sym-958990"></a>

## Nanite::FCluster::VoxelsToBricks

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2157 · function

```
void Nanite::FCluster::VoxelsToBricks(TSparseMap<FIntVector3,uint32> & VoxelMap)
```

AST · строки 2157–2243

```
2159 Вызывает check( Bricks.IsEmpty() )
2161 Объявляет — FVertexArray NewVerts( Verts.Format );
2162 Объявляет — TArray< int32 > NewMaterialIndexes;
2164 Объявляет — TSet< FIntVector4 > BrickSet;
2165 Перебор — for( auto& Voxel : VoxelMap )
2166   Вызывает BrickSet.FindOrAdd( FIntVector4( Voxel.Key & ~3, MaterialIndexes[ Voxel.Value ] ) )
2168 Объявляет — TArray< FIntVector4 > SortedBricks = BrickSet.Array();
2169 Вызывает SortedBricks.Sort( []( const FIntVector4& A, const FIntVector4& B ) { if( A.W != B.W ) return A.W < B.W; else if( A.Z != B.Z ) return A.Z < B.Z; else if( A.Y != B.Y ) return A.Y < B.Y; else return A.X < B.X; } )
2182 Перебор — for( FIntVector4& Candidate : SortedBricks )
2184   Объявляет — FBrick Brick;
2185   Записывает в Brick.VoxelMask значение 0
2186   Записывает в Brick.Position значение FIntVector3( Candidate )
2187   Записывает в Brick.VertOffset значение NewVerts.Num()
2189   Объявляет — FIntVector3 BrickMin( MAX_int32 );
2190   Объявляет — bool bBrickValid = false;
2191   Цикл — for( uint32 z = 0; z < 4; z++ )
2193     Цикл — for( uint32 y = 0; y < 4; y++ )
2195       Цикл — for( uint32 x = 0; x < 4; x++ )
2197         Объявляет — FIntVector3 Voxel = Brick.Position + FIntVector3(x,y,z);
2198         Объявляет — uint32* VertIndex = VoxelMap.Find( Voxel );
2199         Если ( VertIndex && MaterialIndexes[ *VertIndex ] == Candidate.W )
2201           Записывает в BrickMin значение BrickMin.ComponentMin( Voxel )
2202           Записывает в bBrickValid значение true
2208   Если ( !bBrickValid )
2209     Переходит к следующей итерации — continue;
2211   Записывает в Brick.Position значение BrickMin
2213   Объявляет — uint32 VoxelIndex = 0;
2214   Цикл — for( uint32 z = 0; z < 4; z++ )
2216     Цикл — for( uint32 y = 0; y < 4; y++ )
2218       Цикл — for( uint32 x = 0; x < 4; x++ )
2220         Объявляет — FIntVector3 Voxel = Brick.Position + FIntVector3(x,y,z);
2221         Объявляет — uint32* VertIndex = VoxelMap.Find( Voxel );
2222         Если ( VertIndex && MaterialIndexes[ *VertIndex ] == Candidate.W )
2224           Обновляет Brick.VoxelMask операцией |= с 1ull << VoxelIndex
2225           Вызывает VoxelMap.Remove( Voxel )
2227           Объявляет — uint32 OldIndex = *VertIndex;
2228           Объявляет — uint32 NewIndex = NewVerts.Add( &Verts.GetPosition( OldIndex ) );
2231         Операция — VoxelIndex++
2236   Вызывает Bricks.Add( Brick )
2237   Вызывает NewMaterialIndexes.Add( Candidate.W )
2239 Вызывает check( VoxelMap.IsEmpty() )
2241 Вызывает Swap( Verts, NewVerts )
2242 Вызывает Swap( MaterialIndexes, NewMaterialIndexes )
```

<a id="sym-958991"></a>

## Nanite::FCluster::VoxelsToBricks::__anonbc5c016c1202

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2171 · function

```
Nanite::FCluster::VoxelsToBricks::__anonbc5c016c1202( const FIntVector4& A, const FIntVector4& B )
```

Лямбда AST · строки 2171–2180

```
2170 Захват лямбды — []
2172 Если ( A.W != B.W )
2173   Возвращает A.W < B.W
2174 Иначе
2174   Если ( A.Z != B.Z )
2175     Возвращает A.Z < B.Z
2176   Иначе
2176     Если ( A.Y != B.Y )
2177       Возвращает A.Y < B.Y
2178     Иначе
2179       Возвращает A.X < B.X
```

<a id="sym-958992"></a>

## Nanite::FCluster::BuildMaterialRanges

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2245 · function

```
void Nanite::FCluster::BuildMaterialRanges()
```

AST · строки 2245–2379

```
2247 Вызывает check( MaterialRanges.Num() == 0 )
2248 Вызывает check( NumTris * 3 == Indexes.Num() )
2249 Вызывает check( NumCurves == CurveIndexes.Num() )
2251 Объявляет — TArray< int32, TInlineAllocator<128> > MaterialElements;
2252 Объявляет — TArray< int32, TInlineAllocator<64> > MaterialCounts;
2254 Вызывает MaterialElements.AddUninitialized( MaterialIndexes.Num() )
2255 Вызывает MaterialCounts.AddZeroed( NANITE_MAX_CLUSTER_MATERIALS )
2258 Цикл — for( int32 i = 0; i < MaterialIndexes.Num(); i++ )
2260   Записывает в MaterialElements[i] значение i
2261   Операция — MaterialCounts[ MaterialIndexes[i] ]++
2268 Вызывает MaterialElements.Sort( [&]( int32 A, int32 B ) { int32 IndexA = MaterialIndexes[A]; int32 IndexB = MaterialIndexes[B]; int32 CountA = MaterialCounts[ IndexA ]; int32 CountB = MaterialCounts[ IndexB ]; if( CountA != CountB ) return CountA > CountB; if( IndexA != IndexB ) return IndexA < IndexB; return A < B; } )
2285 Объявляет — FMaterialRange CurrentRange;
2286 Записывает в CurrentRange.RangeStart значение 0
2287 Записывает в CurrentRange.RangeLength значение 0
2288 Записывает в CurrentRange.MaterialIndex значение MaterialElements.Num() > 0 ? MaterialIndexes[ MaterialElements[0] ] : 0
2290 Цикл — for( int32 i = 0; i < MaterialElements.Num(); i++ )
2292   Объявляет — int32 MaterialIndex = MaterialIndexes[ MaterialElements[i] ];
2295   Если (CurrentRange.RangeLength > 0 && MaterialIndex != CurrentRange.MaterialIndex)
2297     Вызывает MaterialRanges.Add(CurrentRange)
2299     Записывает в CurrentRange.RangeStart значение i
2300     Записывает в CurrentRange.RangeLength значение 1
2301     Записывает в CurrentRange.MaterialIndex значение MaterialIndex
2303   Иначе
2305     Операция — ++CurrentRange.RangeLength
2310 Если (CurrentRange.RangeLength > 0)
2312   Вызывает MaterialRanges.Add(CurrentRange)
2315 Если ( NumTris )
2317   Объявляет — TArray< uint32 > NewIndexes;
2318   Объявляет — TArray< int32 > NewMaterialIndexes;
2320   Вызывает NewIndexes.AddUninitialized( Indexes.Num() )
2321   Вызывает NewMaterialIndexes.AddUninitialized( MaterialIndexes.Num() )
2323   Цикл — for( uint32 NewIndex = 0; NewIndex < NumTris; NewIndex++ )
2325     Объявляет — uint32 OldIndex = MaterialElements[ NewIndex ];
2326     Записывает в NewIndexes[ NewIndex * 3 + 0 ] значение Indexes[ OldIndex * 3 + 0 ]
2327     Записывает в NewIndexes[ NewIndex * 3 + 1 ] значение Indexes[ OldIndex * 3 + 1 ]
2328     Записывает в NewIndexes[ NewIndex * 3 + 2 ] значение Indexes[ OldIndex * 3 + 2 ]
2329     Записывает в NewMaterialIndexes[ NewIndex ] значение MaterialIndexes[ OldIndex ]
2331   Вызывает Swap( Indexes, NewIndexes )
2332   Вызывает Swap( MaterialIndexes, NewMaterialIndexes )
2334 Иначе
2334   Если (NumCurves)
2336     Объявляет — TArray<FCurveIndex> NewCurveIndexes;
2337     Объявляет — TArray< int32 > NewMaterialIndexes;
2339     Вызывает NewCurveIndexes.AddUninitialized( CurveIndexes.Num() )
2340     Вызывает NewMaterialIndexes.AddUninitialized( MaterialIndexes.Num() )
2342     Цикл — for( uint32 NewIndex = 0; NewIndex < NumCurves; NewIndex++ )
2344       Объявляет — uint32 OldIndex = MaterialElements[ NewIndex ];
2345       Записывает в NewCurveIndexes[ NewIndex] значение CurveIndexes[ OldIndex]
2346       Записывает в NewMaterialIndexes[ NewIndex ] значение MaterialIndexes[ OldIndex ]
2348     Вызывает Swap( CurveIndexes, NewCurveIndexes )
2349     Вызывает Swap( MaterialIndexes, NewMaterialIndexes )
2351   Иначе
2353     Объявляет — FVertexArray NewVerts( Verts.Format );
2354     Объявляет — TArray< int32 > NewMaterialIndexes;
2355     Объявляет — TArray< FBrick > NewBricks;
2357     Вызывает NewVerts.Reserve( Verts.Num() )
2358     Вызывает NewMaterialIndexes.AddUninitialized( MaterialIndexes.Num() )
2359     Вызывает NewBricks.AddUninitialized( Bricks.Num() )
2361     Цикл — for( int32 NewIndex = 0; NewIndex < MaterialElements.Num(); NewIndex++ )
2363       Объявляет — int32 OldIndex = MaterialElements[ NewIndex ];
2365       Записывает в NewMaterialIndexes[ NewIndex ] значение MaterialIndexes[ OldIndex ]
2367       Объявляет — FBrick& OldBrick = Bricks[ OldIndex ];
2368       Объявляет — FBrick& NewBrick = NewBricks[ NewIndex ];
2370       Объявляет — uint32 NumVoxels = FMath::CountBits64( OldBrick.VoxelMask );
2372       Записывает в NewBrick значение OldBrick
2373       Записывает в NewBrick.VertOffset значение NewVerts.Add( &Verts.GetPosition( OldBrick.VertOffset ), NumVoxels )
2375     Вызывает Swap( Verts, NewVerts )
2376     Вызывает Swap( MaterialIndexes, NewMaterialIndexes )
2377     Вызывает Swap( Bricks, NewBricks )
```

<a id="sym-958993"></a>

## Nanite::FCluster::BuildMaterialRanges::__anonbc5c016c1302

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2270 · function

```
Nanite::FCluster::BuildMaterialRanges::__anonbc5c016c1302( int32 A, int32 B )
```

Лямбда AST · строки 2270–2283

```
2269 Захват лямбды — [&]
2271 Объявляет — int32 IndexA = MaterialIndexes[A];
2272 Объявляет — int32 IndexB = MaterialIndexes[B];
2273 Объявляет — int32 CountA = MaterialCounts[ IndexA ];
2274 Объявляет — int32 CountB = MaterialCounts[ IndexB ];
2276 Если ( CountA != CountB )
2277   Возвращает CountA > CountB
2279 Если ( IndexA != IndexB )
2280   Возвращает IndexA < IndexB
2282 Возвращает A < B
```

<a id="sym-958994"></a>

## Nanite::SanitizeFloat

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2381 · function

```
void Nanite::SanitizeFloat(float & X,float MinValue,float MaxValue,float DefaultValue)
```

AST · строки 2381–2391

```
2383 Если ( X >= MinValue && X <= MaxValue )
2384   Операция — ;
2385 Иначе
2385   Если ( X < MinValue )
2386     Записывает в X значение MinValue
2387   Иначе
2387     Если ( X > MaxValue )
2388       Записывает в X значение MaxValue
2389     Иначе
2390       Записывает в X значение DefaultValue
```

<a id="sym-958995"></a>

## Nanite::SanitizeVector

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2393 · function

```
void Nanite::SanitizeVector(FVector3f & V,float MaxValue,FVector3f DefaultValue)
```

AST · строки 2393–2401

```
2395 Если ( !( V.X >= -MaxValue && V.X <= MaxValue && V.Y >= -MaxValue && V.Y <= MaxValue && V.Z >= -MaxValue && V.Z <= MaxValue ) )
2399   Записывает в V значение DefaultValue
```

<a id="sym-958996"></a>

## Nanite::FVertexArray::Sanitize

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2403 · function

```
void Nanite::FVertexArray::Sanitize()
```

AST · строки 2403–2461

```
2405 Объявляет — const float FltThreshold = NANITE_MAX_COORDINATE_VALUE;
2407 Цикл — for( uint32 VertexIndex = 0; VertexIndex < NumVerts; VertexIndex++ )
2409   Объявляет — FVector3f& Position = GetPosition( VertexIndex );
2410   Вызывает SanitizeFloat( Position.X, -FltThreshold, FltThreshold, 0.0f )
2411   Вызывает SanitizeFloat( Position.Y, -FltThreshold, FltThreshold, 0.0f )
2412   Вызывает SanitizeFloat( Position.Z, -FltThreshold, FltThreshold, 0.0f )
2414   Объявляет — FVector3f& Normal = GetNormal( VertexIndex );
2415   Вызывает SanitizeVector( Normal, FltThreshold, FVector3f::UpVector )
2417   Если ( Format.bHasTangents )
2419     Объявляет — FVector3f& TangentX = GetTangentX( VertexIndex );
2420     Вызывает SanitizeVector( TangentX, FltThreshold, FVector3f::ForwardVector )
2422     Объявляет — float& TangentYSign = GetTangentYSign( VertexIndex );
2423     Записывает в TangentYSign значение TangentYSign < 0.0f ? -1.0f : 1.0f
2426   Если ( Format.bHasCurveRadius )
2428     Объявляет — float& CurveRadius = GetCurveRadius( VertexIndex );
2429     Вызывает SanitizeFloat( CurveRadius, 0.0f, 10000.0f, 0.0f )
2432   Если ( Format.bHasColors )
2434     Объявляет — FLinearColor& Color = GetColor( VertexIndex );
2435     Вызывает SanitizeFloat( Color.R, 0.0f, 1.0f, 1.0f )
2436     Вызывает SanitizeFloat( Color.G, 0.0f, 1.0f, 1.0f )
2437     Вызывает SanitizeFloat( Color.B, 0.0f, 1.0f, 1.0f )
2438     Вызывает SanitizeFloat( Color.A, 0.0f, 1.0f, 1.0f )
2441   Если ( Format.NumTexCoords > 0 )
2443     Объявляет — FVector2f* UVs = GetUVs( VertexIndex );
2444     Цикл — for( uint32 UVIndex = 0; UVIndex < Format.NumTexCoords; UVIndex++ )
2446       Вызывает SanitizeFloat( UVs[ UVIndex ].X, -FltThreshold, FltThreshold, 0.0f )
2447       Вызывает SanitizeFloat( UVs[ UVIndex ].Y, -FltThreshold, FltThreshold, 0.0f )
2451   Если ( Format.NumBoneInfluences > 0 )
2453     Объявляет — FVector2f* BoneInfluences = GetBoneInfluences( VertexIndex );
2454     Цикл — for( uint32 Influence = 0; Influence < Format.NumBoneInfluences; Influence++ )
2456       Вызывает SanitizeFloat( BoneInfluences[Influence].X, 0.0f, FltThreshold, 0.0f )
2457       Вызывает SanitizeFloat( BoneInfluences[Influence].Y, 0.0f, FltThreshold, 0.0f )
```

<a id="sym-958997"></a>

## Nanite::operator <<

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2463 · function

```
FArchive & Nanite::operator <<(FArchive & Ar,FMaterialRange & Range)
```

Границы Ctags · строки 2463–2470

```
2465 Операция — Ar << Range.RangeStart
2466 Операция — Ar << Range.RangeLength
2467 Операция — Ar << Range.MaterialIndex
2468 Операция — Ar << Range.BatchTriCounts
2469 Возвращает Ar
```

<a id="sym-958998"></a>

## Nanite::operator <<

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2472 · function

```
FArchive & Nanite::operator <<(FArchive & Ar,FStripDesc & Desc)
```

Границы Ctags · строки 2472–2484

```
2474 Цикл — for (uint32 i = 0; i < 4; i++)
2476   Цикл — for (uint32 j = 0; j < 3; j++)
2478     Операция — Ar << Desc.Bitmasks[i][j]
2481 Операция — Ar << Desc.NumPrevRefVerticesBeforeDwords
2482 Операция — Ar << Desc.NumPrevNewVerticesBeforeDwords
2483 Возвращает Ar
```

<a id="sym-958999"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::FClusterAreaWeightedTriangleSampler

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2486 · function

```
Nanite::FClusterAreaWeightedTriangleSampler::FClusterAreaWeightedTriangleSampler()
```

AST · строки 2486–2489

```
2487 Инициализирует — : Cluster(nullptr)
2488 Пустое тело функции.
```

<a id="sym-959000"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::Init

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2491 · function

```
void Nanite::FClusterAreaWeightedTriangleSampler::Init(const FCluster * InCluster)
```

AST · строки 2491–2495

```
2493 Записывает в Cluster значение InCluster
2494 Вызывает Initialize()
```

