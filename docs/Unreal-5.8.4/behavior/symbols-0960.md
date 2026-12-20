# Записи 959001–960000

[По модулям](README.md) · [Предыдущий том](symbols-0959.md) · [Следующий том](symbols-0961.md)

<a id="sym-959001"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::GetWeights

Source/Developer/NaniteBuilder/Private/Cluster.cpp, строка 2497 · function

```
float Nanite::FClusterAreaWeightedTriangleSampler::GetWeights(TArray<float> & OutWeights)
```

AST · строки 2497–2520

```
2500 Вызывает check(Cluster)
2502 Объявляет — TConstArrayView<uint32> Indexes = Cluster->Indexes;
2504 Объявляет — float Total = 0.0f;
2505 Вызывает OutWeights.Empty(Cluster->NumTris)
2507 Объявляет — int32 First = 0;
2508 Объявляет — int32 Last = Cluster->NumTris;
2509 Цикл — for (int32 i = First; i < Last; i += 3)
2511   Объявляет — FVector3f V0 = Cluster->Verts.GetPosition(Indexes[i + 0]);
2512   Объявляет — FVector3f V1 = Cluster->Verts.GetPosition(Indexes[i + 1]);
2513   Объявляет — FVector3f V2 = Cluster->Verts.GetPosition(Indexes[i + 2]);
2515   Объявляет — float Area = ((V1 - V0) ^ (V2 - V0)).Size() * 0.5f;
2516   Вызывает OutWeights.Add(Area)
2517   Обновляет Total операцией += с Area
2519 Возвращает Total
```

<a id="sym-959002"></a>

## Nanite::FClusterRef::FClusterRef

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 30 · function

```
Nanite::FClusterRef::FClusterRef(uint32 InClusterIndex)
```

AST · строки 30–33

```
31 Инициализирует — : InstanceIndex( MAX_uint32 ) , ClusterIndex( InClusterIndex )
33 Пустое тело функции.
```

<a id="sym-959003"></a>

## Nanite::FClusterRef::FClusterRef

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 34 · function

```
Nanite::FClusterRef::FClusterRef(uint32 InInstanceIndex,uint32 InClusterIndex)
```

AST · строки 34–37

```
35 Инициализирует — : InstanceIndex( InInstanceIndex ) , ClusterIndex( InClusterIndex )
37 Пустое тело функции.
```

<a id="sym-959004"></a>

## Nanite::FClusterRef::IsInstance

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 39 · function

```
bool Nanite::FClusterRef::IsInstance() const
```

Результат определяет оператор != для левого операнда InstanceIndex и правого операнда MAX_uint32.

AST · строки 39–39

```
39 Возвращает InstanceIndex != MAX_uint32
```

<a id="sym-959005"></a>

## Nanite::FClusterRef::GetCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 41 · prototype

```
FCluster & Nanite::FClusterRef::GetCluster(FClusterDAG & DAG) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959135)

<a id="sym-959006"></a>

## Nanite::FClusterRef::GetCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 42 · prototype

```
const FCluster & Nanite::FClusterRef::GetCluster(const FClusterDAG & DAG) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959136)

<a id="sym-959007"></a>

## Nanite::FClusterRef::GetTransform

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 43 · prototype

```
const FMatrix44f & Nanite::FClusterRef::GetTransform(const FClusterDAG & DAG) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959137)

<a id="sym-959008"></a>

## Nanite::FVertexFormat::Matches

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 54 · function

```
bool Nanite::FVertexFormat::Matches(const FVertexFormat & Other) const
```

AST · строки 54–62

```
56 Возвращает NumTexCoords == Other.NumTexCoords && NumBoneInfluences == Other.NumBoneInfluences && bHasTangents == Other.bHasTangents && bHasCurveRadius == Other.bHasCurveRadius && bHasColors == Other.bHasColors
```

<a id="sym-959009"></a>

## Nanite::FVertexFormat::GetCurveRadiusOffset

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 64 · function

```
uint8 Nanite::FVertexFormat::GetCurveRadiusOffset() const
```

AST · строки 64–67

```
66 Возвращает 6 + ( bHasTangents ? 4 : 0 )
```

<a id="sym-959010"></a>

## Nanite::FVertexFormat::GetColorOffset

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 69 · function

```
uint8 Nanite::FVertexFormat::GetColorOffset() const
```

AST · строки 69–72

```
71 Возвращает GetCurveRadiusOffset() + ( bHasCurveRadius ? 4 : 0 )
```

<a id="sym-959011"></a>

## Nanite::FVertexFormat::GetUVOffset

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 74 · function

```
uint8 Nanite::FVertexFormat::GetUVOffset() const
```

AST · строки 74–77

```
76 Возвращает GetColorOffset() + ( bHasColors ? 4 : 0 )
```

<a id="sym-959012"></a>

## Nanite::FVertexFormat::GetBoneInfluenceOffset

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 79 · function

```
uint8 Nanite::FVertexFormat::GetBoneInfluenceOffset() const
```

AST · строки 79–82

```
81 Возвращает GetUVOffset() + (NumTexCoords * 2)
```

<a id="sym-959013"></a>

## Nanite::FVertexFormat::GetVertSize

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 84 · function

```
uint8 Nanite::FVertexFormat::GetVertSize() const
```

AST · строки 84–87

```
86 Возвращает GetBoneInfluenceOffset() + (NumBoneInfluences * 2)
```

<a id="sym-959014"></a>

## Nanite::FVertexArray::FVertexArray

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 105 · prototype

```
Nanite::FVertexArray::FVertexArray()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-959015"></a>

## Nanite::FVertexArray::FVertexArray

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 106 · prototype

```
Nanite::FVertexArray::FVertexArray(const FVertexFormat & InFormat)
```

[Разбор связанной реализации](symbols-0960.md#sym-959048)

<a id="sym-959016"></a>

## Nanite::FVertexArray::InitFormat

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 108 · prototype

```
void Nanite::FVertexArray::InitFormat()
```

[Разбор связанной реализации](symbols-0960.md#sym-959049)

<a id="sym-959017"></a>

## Nanite::FVertexArray::CopyAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 109 · prototype

```
void Nanite::FVertexArray::CopyAttributes(uint32 DstVertIndex,uint32 SrcVertIndex,const FVertexArray & SrcVerts)
```

[Разбор связанной реализации](symbols-0959.md#sym-958979)

<a id="sym-959018"></a>

## Nanite::FVertexArray::LerpAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 110 · prototype

```
void Nanite::FVertexArray::LerpAttributes(uint32 DstVertIndex,const FUintVector3 & SrcVertIndexes,const FVertexArray & SrcVerts,const FVector3f & Barycentrics)
```

[Разбор связанной реализации](symbols-0959.md#sym-958980)

<a id="sym-959019"></a>

## Nanite::FVertexArray::FindOrAddHash

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 111 · prototype

```
uint32 Nanite::FVertexArray::FindOrAddHash(const float * Vert,uint32 VertIndex,FHashTable & HashTable) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958975)

<a id="sym-959020"></a>

## Nanite::FVertexArray::Sanitize

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 112 · prototype

```
void Nanite::FVertexArray::Sanitize()
```

[Разбор связанной реализации](symbols-0959.md#sym-958996)

<a id="sym-959021"></a>

## Nanite::FVertexArray::AddUninitialized

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 114 · prototype

```
uint32 Nanite::FVertexArray::AddUninitialized(uint32 Count=1)
```

[Разбор связанной реализации](symbols-0960.md#sym-959050)

<a id="sym-959022"></a>

## Nanite::FVertexArray::Add

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 115 · prototype

```
uint32 Nanite::FVertexArray::Add(const void * Vert,uint32 Count=1)
```

[Разбор связанной реализации](symbols-0960.md#sym-959051)

<a id="sym-959023"></a>

## Nanite::FVertexArray::RemoveAt

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 116 · prototype

```
void Nanite::FVertexArray::RemoveAt(uint32 VertIndex,uint32 Count=1)
```

[Разбор связанной реализации](symbols-0960.md#sym-959052)

<a id="sym-959024"></a>

## Nanite::FVertexArray::GetVertSize

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 118 · function

```
uint8 Nanite::FVertexArray::GetVertSize() const
```

AST · строки 118–118

```
118 Возвращает VertSize
```

<a id="sym-959025"></a>

## Nanite::FVertexArray::Num

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 119 · function

```
uint32 Nanite::FVertexArray::Num() const
```

AST · строки 119–119

```
119 Возвращает NumVerts
```

<a id="sym-959026"></a>

## Nanite::FVertexArray::Reserve

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 120 · function

```
void Nanite::FVertexArray::Reserve(uint32 Count)
```

Передаёт управление Array.Reserve с аргументами  Count * VertSize . Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает Array.Reserve( Count * VertSize )
```

<a id="sym-959027"></a>

## Nanite::FVertexArray::SetNum

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 121 · function

```
void Nanite::FVertexArray::SetNum(uint32 Count)
```

AST · строки 121–121

```
121 Вызывает Array.SetNum( Count * VertSize )
121 Записывает в NumVerts значение Count
```

<a id="sym-959028"></a>

## Nanite::FVertexArray::GetPosition

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 123 · function

```
FVector3f & Nanite::FVertexArray::GetPosition(uint32 VertIndex)
```

Границы Ctags · строки 123–123

```
123 Возвращает *Fetch< FVector3f >( VertIndex, 0 )
```

<a id="sym-959029"></a>

## Nanite::FVertexArray::GetAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 124 · function

```
float * Nanite::FVertexArray::GetAttributes(uint32 VertIndex)
```

AST · строки 124–124

```
124 Возвращает Fetch< float >( VertIndex, 3 )
```

<a id="sym-959030"></a>

## Nanite::FVertexArray::GetNormal

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 125 · function

```
FVector3f & Nanite::FVertexArray::GetNormal(uint32 VertIndex)
```

Границы Ctags · строки 125–125

```
125 Возвращает *Fetch< FVector3f >( VertIndex, 3 )
```

<a id="sym-959031"></a>

## Nanite::FVertexArray::GetTangentX

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 126 · function

```
FVector3f & Nanite::FVertexArray::GetTangentX(uint32 VertIndex)
```

Границы Ctags · строки 126–126

```
126 Возвращает *Fetch< FVector3f >( VertIndex, 6 )
```

<a id="sym-959032"></a>

## Nanite::FVertexArray::GetTangentYSign

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 127 · function

```
float & Nanite::FVertexArray::GetTangentYSign(uint32 VertIndex)
```

Границы Ctags · строки 127–127

```
127 Возвращает *Fetch< float >( VertIndex, 9 )
```

<a id="sym-959033"></a>

## Nanite::FVertexArray::GetCurveRadius

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 128 · function

```
float & Nanite::FVertexArray::GetCurveRadius(uint32 VertIndex)
```

Границы Ctags · строки 128–128

```
128 Возвращает *Fetch< float >( VertIndex, CurveRadiusOffset)
```

<a id="sym-959034"></a>

## Nanite::FVertexArray::GetColor

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 129 · function

```
FLinearColor & Nanite::FVertexArray::GetColor(uint32 VertIndex)
```

Границы Ctags · строки 129–129

```
129 Возвращает *Fetch< FLinearColor >( VertIndex, ColorOffset )
```

<a id="sym-959035"></a>

## Nanite::FVertexArray::GetUVs

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 130 · function

```
FVector2f * Nanite::FVertexArray::GetUVs(uint32 VertIndex)
```

AST · строки 130–130

```
130 Возвращает Fetch< FVector2f >( VertIndex, UVOffset )
```

<a id="sym-959036"></a>

## Nanite::FVertexArray::GetBoneInfluences

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 131 · function

```
FVector2f * Nanite::FVertexArray::GetBoneInfluences(uint32 VertIndex)
```

AST · строки 131–131

```
131 Возвращает Fetch< FVector2f >( VertIndex, BoneInfluenceOffset )
```

<a id="sym-959037"></a>

## Nanite::FVertexArray::GetPosition

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 133 · function

```
const FVector3f & Nanite::FVertexArray::GetPosition(uint32 VertIndex) const
```

Границы Ctags · строки 133–133

```
133 Возвращает *Fetch< FVector3f >( VertIndex, 0 )
```

<a id="sym-959038"></a>

## Nanite::FVertexArray::GetAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 134 · function

```
const float * Nanite::FVertexArray::GetAttributes(uint32 VertIndex) const
```

AST · строки 134–134

```
134 Возвращает Fetch< float >( VertIndex, 3 )
```

<a id="sym-959039"></a>

## Nanite::FVertexArray::GetNormal

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 135 · function

```
const FVector3f & Nanite::FVertexArray::GetNormal(uint32 VertIndex) const
```

Границы Ctags · строки 135–135

```
135 Возвращает *Fetch< FVector3f >( VertIndex, 3 )
```

<a id="sym-959040"></a>

## Nanite::FVertexArray::GetTangentX

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 136 · function

```
const FVector3f & Nanite::FVertexArray::GetTangentX(uint32 VertIndex) const
```

Границы Ctags · строки 136–136

```
136 Возвращает *Fetch< FVector3f >( VertIndex, 6 )
```

<a id="sym-959041"></a>

## Nanite::FVertexArray::GetTangentYSign

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 137 · function

```
const float & Nanite::FVertexArray::GetTangentYSign(uint32 VertIndex) const
```

Границы Ctags · строки 137–137

```
137 Возвращает *Fetch< float >( VertIndex, 9 )
```

<a id="sym-959042"></a>

## Nanite::FVertexArray::GetCurveRadius

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 138 · function

```
const float & Nanite::FVertexArray::GetCurveRadius(uint32 VertIndex) const
```

Границы Ctags · строки 138–138

```
138 Возвращает *Fetch< float >( VertIndex, CurveRadiusOffset)
```

<a id="sym-959043"></a>

## Nanite::FVertexArray::GetColor

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 139 · function

```
const FLinearColor & Nanite::FVertexArray::GetColor(uint32 VertIndex) const
```

Границы Ctags · строки 139–139

```
139 Возвращает *Fetch< FLinearColor >( VertIndex, ColorOffset )
```

<a id="sym-959044"></a>

## Nanite::FVertexArray::GetUVs

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 140 · function

```
const FVector2f * Nanite::FVertexArray::GetUVs(uint32 VertIndex) const
```

AST · строки 140–140

```
140 Возвращает Fetch< FVector2f >( VertIndex, UVOffset )
```

<a id="sym-959045"></a>

## Nanite::FVertexArray::GetBoneInfluences

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 141 · function

```
const FVector2f * Nanite::FVertexArray::GetBoneInfluences(uint32 VertIndex) const
```

AST · строки 141–141

```
141 Возвращает Fetch< FVector2f >( VertIndex, BoneInfluenceOffset )
```

<a id="sym-959046"></a>

## Nanite::FVertexArray::Fetch

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 145 · function

```
T * Nanite::FVertexArray::Fetch(uint32 VertIndex,uint32 Offset)
```

AST · строки 145–148

```
147 Возвращает reinterpret_cast< T* >( Array.GetData() + VertIndex * VertSize + Offset )
```

<a id="sym-959047"></a>

## Nanite::FVertexArray::Fetch

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 151 · function

```
const T * Nanite::FVertexArray::Fetch(uint32 VertIndex,uint32 Offset) const
```

AST · строки 151–154

```
153 Возвращает reinterpret_cast< const T* >( Array.GetData() + VertIndex * VertSize + Offset )
```

<a id="sym-959048"></a>

## Nanite::FVertexArray::FVertexArray

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 157 · function

```
Nanite::FVertexArray::FVertexArray(const FVertexFormat & InFormat)
```

Передаёт управление InitFormat без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 157–161

```
160 Вызывает InitFormat()
```

<a id="sym-959049"></a>

## Nanite::FVertexArray::InitFormat

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 163 · function

```
void Nanite::FVertexArray::InitFormat()
```

AST · строки 163–170

```
165 Записывает в CurveRadiusOffset значение Format.GetCurveRadiusOffset()
166 Записывает в ColorOffset значение Format.GetColorOffset()
167 Записывает в UVOffset значение Format.GetUVOffset()
168 Записывает в BoneInfluenceOffset значение Format.GetBoneInfluenceOffset()
169 Записывает в VertSize значение Format.GetVertSize()
```

<a id="sym-959050"></a>

## Nanite::FVertexArray::AddUninitialized

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 172 · function

```
uint32 Nanite::FVertexArray::AddUninitialized(uint32 Count)
```

AST · строки 172–178

```
174 Объявляет — uint32 NewIndex = NumVerts;
175 Вызывает Array.AddUninitialized( Count * VertSize )
176 Обновляет NumVerts операцией += с Count
177 Возвращает NewIndex
```

<a id="sym-959051"></a>

## Nanite::FVertexArray::Add

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 180 · function

```
uint32 Nanite::FVertexArray::Add(const void * Verts,uint32 Count)
```

AST · строки 180–185

```
182 Объявляет — uint32 NewIndex = AddUninitialized( Count );
183 Вызывает FMemory::Memcpy( Array.GetData() + NewIndex * VertSize, Verts, Count * VertSize * sizeof( float ) )
184 Возвращает NewIndex
```

<a id="sym-959052"></a>

## Nanite::FVertexArray::RemoveAt

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 187 · function

```
void Nanite::FVertexArray::RemoveAt(uint32 VertIndex,uint32 Count)
```

AST · строки 187–191

```
189 Вызывает Array.RemoveAt( VertIndex * VertSize, Count * VertSize, EAllowShrinking::No )
190 Обновляет NumVerts операцией -= с Count
```

<a id="sym-959053"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 216 · function

```
Nanite::FCluster::FCluster()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-959054"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 219 · prototype

```
Nanite::FCluster::FCluster(const FConstMeshBuildVertexView & InVerts,TArrayView<const uint32> InIndexes,TArrayView<const int32> InMaterialIndexes,const FVertexFormat & InFormat,uint32 Begin,uint32 End,TArrayView<const uint32> SortedIndexes,TArrayView<const uint32> SortedTo,const FAdjacency & Adjacency)
```

[Разбор связанной реализации](symbols-0959.md#sym-958954)

Комментарий исходника

```
Triangle
```

<a id="sym-959055"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 229 · prototype

```
Nanite::FCluster::FCluster(FCluster & SrcCluster,uint32 Begin,uint32 End,TArrayView<const uint32> SortedIndexes,TArrayView<const uint32> SortedTo,const FAdjacency & Adjacency)
```

[Разбор связанной реализации](symbols-0959.md#sym-958956)

<a id="sym-959056"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 236 · prototype

```
Nanite::FCluster::FCluster(const FClusterDAG & DAG,TArrayView<const FClusterRef> Children)
```

[Разбор связанной реализации](symbols-0959.md#sym-958958)

<a id="sym-959057"></a>

## Nanite::FCluster::FCluster

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 239 · prototype

```
Nanite::FCluster::FCluster(const FConstMeshBuildVertexView & InVerts,TArrayView<const FCurveIndex> InCurveIndexes,TArrayView<const int32> InMaterialIndexes,const FVertexFormat & InFormat,uint32 Begin,uint32 End,TArrayView<const uint32> SortedCurveIndexes)
```

[Разбор связанной реализации](symbols-0959.md#sym-958953)

Комментарий исходника

```
Curve
```

<a id="sym-959058"></a>

## Nanite::FCluster::SimplifyTriangles

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 247 · prototype

```
float Nanite::FCluster::SimplifyTriangles(const FClusterDAG & DAG,uint32 TargetNumTris,float TargetError=0.0f,uint32 LimitNumTris=0,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings=nullptr)
```

[Разбор связанной реализации](symbols-0959.md#sym-958967)

<a id="sym-959059"></a>

## Nanite::FCluster::SimplifyCurves

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 248 · prototype

```
float Nanite::FCluster::SimplifyCurves(const FClusterDAG & DAG,uint32 TargetNumCurves,uint32 TargetNumSegments,float TargetError=0.0f,uint32 LimitNumCurves=0,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings=nullptr)
```

[Разбор связанной реализации](symbols-0959.md#sym-958964)

<a id="sym-959060"></a>

## Nanite::FCluster::BuildAdjacency

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 249 · prototype

```
FAdjacency Nanite::FCluster::BuildAdjacency() const
```

[Разбор связанной реализации](symbols-0959.md#sym-958972)

<a id="sym-959061"></a>

## Nanite::FCluster::Split

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 250 · prototype

```
void Nanite::FCluster::Split(FGraphPartitioner & Partitioner,const FAdjacency & Adjacency) const
```

[Разбор связанной реализации](symbols-0959.md#sym-958968)

<a id="sym-959062"></a>

## Nanite::FCluster::Bound

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 251 · prototype

```
void Nanite::FCluster::Bound()
```

[Разбор связанной реализации](symbols-0959.md#sym-958981)

<a id="sym-959063"></a>

## Nanite::FCluster::Voxelize

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 252 · prototype

```
void Nanite::FCluster::Voxelize(FClusterDAG & DAG,TArrayView<const FClusterRef> Children,float VoxelSize)
```

[Разбор связанной реализации](symbols-0959.md#sym-958986)

<a id="sym-959064"></a>

## Nanite::FCluster::BuildMaterialRanges

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 253 · prototype

```
void Nanite::FCluster::BuildMaterialRanges()
```

[Разбор связанной реализации](symbols-0959.md#sym-958992)

<a id="sym-959065"></a>

## Nanite::FCluster::IsVoxel

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 255 · function

```
bool Nanite::FCluster::IsVoxel() const
```

AST · строки 255–255

```
255 Возвращает NumTris == 0 && NumCurves == 0
```

<a id="sym-959066"></a>

## Nanite::FCluster::IsCurve

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 256 · function

```
bool Nanite::FCluster::IsCurve() const
```

AST · строки 256–256

```
256 Возвращает NumTris == 0 && NumCurves > 0
```

<a id="sym-959067"></a>

## Nanite::FCluster::AddVertMismatched

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 260 · prototype

```
uint32 Nanite::FCluster::AddVertMismatched(uint32 SrcVertIndex,const FCluster & SrcCluster,FHashTable & HashTable,TTransformFunc && TransformFunc)
```

[Разбор связанной реализации](symbols-0959.md#sym-958976)

<a id="sym-959068"></a>

## Nanite::FCluster::CopyAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 262 · prototype

```
void Nanite::FCluster::CopyAttributes(uint32 DstVertIndex,uint32 SrcVertIndex,const FCluster & SrcCluster)
```

[Разбор связанной реализации](symbols-0959.md#sym-958977)

<a id="sym-959069"></a>

## Nanite::FCluster::LerpAttributes

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 263 · prototype

```
void Nanite::FCluster::LerpAttributes(uint32 DstVertIndex,uint32 SrcTriIndex,const FCluster & SrcCluster,const FVector3f & Barycentrics)
```

[Разбор связанной реализации](symbols-0959.md#sym-958978)

<a id="sym-959070"></a>

## Nanite::FCluster::VoxelsToBricks

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 264 · prototype

```
void Nanite::FCluster::VoxelsToBricks(TSparseMap<FIntVector3,uint32> & VoxelMap)
```

[Разбор связанной реализации](symbols-0959.md#sym-958990)

<a id="sym-959071"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::FClusterAreaWeightedTriangleSampler

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 333 · prototype

```
Nanite::FClusterAreaWeightedTriangleSampler::FClusterAreaWeightedTriangleSampler()
```

[Разбор связанной реализации](symbols-0959.md#sym-958999)

<a id="sym-959072"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::Init

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 334 · prototype

```
void Nanite::FClusterAreaWeightedTriangleSampler::Init(const FCluster * InCluster)
```

[Разбор связанной реализации](symbols-0959.md#sym-959000)

<a id="sym-959073"></a>

## Nanite::FClusterAreaWeightedTriangleSampler::GetWeights

Source/Developer/NaniteBuilder/Private/Cluster.h, строка 338 · prototype

```
float Nanite::FClusterAreaWeightedTriangleSampler::GetWeights(TArray<float> & OutWeights)
```

[Разбор связанной реализации](symbols-0960.md#sym-959001)

<a id="sym-959074"></a>

## Nanite::FClusterDAG::AddMesh

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 18 · function

```
void Nanite::FClusterDAG::AddMesh(const FConstMeshBuildVertexView & Verts,TArrayView<const uint32> Indexes,TArrayView<const int32> MaterialIndexes,const FBounds3f & VertexBounds,const FVertexFormat & VertexFormat)
```

AST с фрагментами · строки 18–228

```
25 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::ClusterTriangles)
27 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
29 Вызывает LOG_CRC( Verts )
30 Вызывает LOG_CRC( Indexes )
32 Записывает в MaxTexCoords значение FMath::Max(MaxTexCoords, VertexFormat.NumTexCoords)
33 Записывает в MaxBoneInfluences значение FMath::Max(MaxBoneInfluences, VertexFormat.NumBoneInfluences)
35 Обновляет bHasSkinning операцией |= с VertexFormat.NumBoneInfluences > 0
36 Обновляет bHasTangents операцией |= с VertexFormat.bHasTangents
37 Обновляет bHasCurveRadius операцией |= с VertexFormat.bHasCurveRadius
38 Обновляет bHasColors операцией |= с VertexFormat.bHasColors
40 Объявляет — uint32 NumTriangles = Indexes.Num() / 3;
42 Объявляет — FAdjacency Adjacency( Indexes.Num() );
43 Объявляет — FEdgeHash EdgeHash( Indexes.Num() );
45 Объявляет — auto GetPosition = [ &Verts, &Indexes ]( uint32 EdgeIndex ) { return Verts.Position[ Indexes[ EdgeIndex ] ]; };
50 Вызывает ParallelFor( TEXT("Nanite.ClusterTriangles.PF"), Indexes.Num(), 4096, [&]( int32 EdgeIndex ) { EdgeHash.Add_Concurrent( EdgeIndex, GetPosition ); } )
56 Вызывает ParallelFor( TEXT("Nanite.ClusterTriangles.PF"), Indexes.Num(), 1024, [&]( int32 EdgeIndex ) { int32 AdjIndex = -1; int32 AdjCount = 0; EdgeHash.ForAllMatching( EdgeIndex, false, GetPosition, [&]( int32 EdgeIndex, int32 OtherEdgeIndex ) { AdjIndex = OtherEdgeIndex; AdjCount++; } ); if( AdjCount > 1 ) AdjIndex = -2; Adjacency.Direct[ EdgeIndex ] = AdjIndex; } )
74 Объявляет — FDisjointSet DisjointSet( NumTriangles );
76 Цикл — for( uint32 EdgeIndex = 0, Num = Indexes.Num(); EdgeIndex < Num; EdgeIndex++ )
78   Если ( Adjacency.Direct[ EdgeIndex ] == -2 )
83     Объявляет — TArray< TPair< int32, int32 >, TInlineAllocator< 16 > > Edges;
84     Вызывает EdgeHash.ForAllMatching( EdgeIndex, false, GetPosition, [&]( int32 EdgeIndex0, int32 EdgeIndex1 ) { Edges.Emplace( EdgeIndex0, EdgeIndex1 ); } )
89     Вызывает Edges.Sort()
91     Перебор — for( const TPair< int32, int32 >& Edge : Edges )
93       Вызывает Adjacency.Link( Edge.Key, Edge.Value )
97   Вызывает Adjacency.ForAll( EdgeIndex, [&]( int32 EdgeIndex0, int32 EdgeIndex1 ) { if( EdgeIndex0 > EdgeIndex1 ) DisjointSet.UnionSequential( EdgeIndex0 / 3, EdgeIndex1 / 3 ); } )
105 Объявляет — uint32 BoundaryTime = FPlatformTime::Cycles();
106 Вызывает UE_LOGF( LogStaticMesh, Log, "Adjacency [%.2fs], tris: %i, UVs %i%ls%ls%ls", FPlatformTime::ToMilliseconds( BoundaryTime - Time0 ) / 1000.0f, Indexes.Num() / 3, VertexFormat.NumTexCoords, VertexFormat.bHasTangents ? TEXT(", Tangents") : TEXT(""), VertexFormat.bHasCurveRadius ? TEXT(", CurveRadius") : TEXT(""), VertexFormat.bHasColors ? TEXT(", Color") : TEXT("") )
115 Ветка препроцессора — #if 0//NANITE_VOXEL_DATA
116   Объявляет — FBVHCluster Partitioner( NumTriangles, FCluster::ClusterSize - 4, FCluster::ClusterSize );
118   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::PartitionGraph)
120   Вызывает Partitioner.Build( [ &Verts, &Indexes ]( uint32 TriIndex ) { FBounds3f Bounds; Bounds = Verts.Position[ Indexes[ TriIndex * 3 + 0 ] ]; Bounds += Verts.Position[ Indexes[ TriIndex * 3 + 1 ] ]; Bounds += Verts.Position[ Indexes[ TriIndex * 3 + 2 ] ]; return Bounds; } )
130   Вызывает check( Partitioner.Ranges.Num() )
132   Вызывает LOG_CRC( Partitioner.Ranges )
134   Ветка препроцессора — #else
135     Объявляет — FGraphPartitioner Partitioner( NumTriangles, FCluster::ClusterSize - 4, FCluster::ClusterSize );
138     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::PartitionGraph)
140     Объявляет — auto GetCenter = [ &Verts, &Indexes ]( uint32 TriIndex ) { FVector3f Center; Center = Verts.Position[ Indexes[ TriIndex * 3 + 0 ] ]; Center += Verts.Position[ Indexes[ TriIndex * 3 + 1 ] ]; Center += Verts.Position[ Indexes[ TriIndex * 3 + 2 ] ]; return Center * (1.0f / 3.0f); };
148     Вызывает Partitioner.BuildLocalityLinks( DisjointSet, VertexBounds, MaterialIndexes, GetCenter )
150     Объявляет — auto* RESTRICT Graph = Partitioner.NewGraph( NumTriangles * 3 );
152     Цикл — for( uint32 i = 0; i < NumTriangles; i++ )
154       Записывает в Graph->AdjacencyOffset[i] значение Graph->Adjacency.Num()
156       Объявляет — uint32 TriIndex = Partitioner.Indexes[i];
158       Цикл — for( int k = 0; k < 3; k++ )
160         Вызывает Adjacency.ForAll( 3 * TriIndex + k, [ &Partitioner, Graph ]( int32 EdgeIndex, int32 AdjIndex ) { Partitioner.AddAdjacency( Graph, AdjIndex / 3, 4 * 65 ); } )
167       Вызывает Partitioner.AddLocalityLinks( Graph, TriIndex, 1 )
169     Записывает в Graph->AdjacencyOffset[ NumTriangles ] значение Graph->Adjacency.Num()
171     Объявляет — bool bSingleThreaded = NumTriangles < 5000;
173     Вызывает Partitioner.PartitionStrict( Graph, !bSingleThreaded )
174     Вызывает check( Partitioner.Ranges.Num() )
176     Вызывает LOG_CRC( Partitioner.Ranges )
180 Объявляет — const uint32 OptimalNumClusters = FMath::DivideAndRoundUp< int32 >( Indexes.Num(), FCluster::ClusterSize * 3 );
182 Объявляет — uint32 ClusterTime = FPlatformTime::Cycles();
183 Вызывает UE_LOGF( LogStaticMesh, Log, "Clustering [%.2fs]. Ratio: %f", FPlatformTime::ToMilliseconds( ClusterTime - BoundaryTime ) / 1000.0f, (float)Partitioner.Ranges.Num() / (float)OptimalNumClusters )
185 Объявляет — const uint32 BaseCluster = Clusters.Num();
186 Вызывает Clusters.AddDefaulted( Partitioner.Ranges.Num() )
188 Объявляет — const uint32 MeshIndex = MeshInput.AddDefaulted();
189 Вызывает MeshInput[ MeshIndex ].AddUninitialized( Partitioner.Ranges.Num() )
192 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildClusters)
193 Вызывает ParallelFor( TEXT("Nanite.BuildClusters.PF"), Partitioner.Ranges.Num(), 1024, [&]( int32 Index ) { auto& Range = Partitioner.Ranges[ Index ]; uint32 ClusterIndex = BaseCluster + Index; Clusters[ ClusterIndex ] = FCluster( Verts, Indexes, MaterialIndexes, VertexFormat, Range.Begin, Range.End, Partitioner.Indexes, Partitioner.SortedTo, Adjacency ); // Negative notes it's a leaf Clusters[ ClusterIndex ].EdgeLength *= -1.0f; MeshInput[ MeshIndex ][ Index ] = FClusterRef( ClusterIndex ); })
215 Перебор — for( FCluster& Cluster : Clusters )
216   Обновляет SurfaceArea операцией += с Cluster.SurfaceArea
218 Ветка препроцессора — #if RAY_TRACE_VOXELS
219   Если ( Settings.ShapePreservation == ENaniteShapePreservation::Voxelize )
221     Перебор — for( FCluster& Cluster : Clusters )
222       Вызывает RayTracingScene.AddCluster( Cluster )
226 Объявляет — uint32 LeavesTime = FPlatformTime::Cycles();
227 Вызывает UE_LOGF( LogStaticMesh, Log, "Leaves [%.2fs]", FPlatformTime::ToMilliseconds( LeavesTime - ClusterTime ) / 1000.0f )
```

<a id="sym-959075"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780102

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 46 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780102( uint32 EdgeIndex )
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [ &Verts, &Indexes ]
47 Возвращает Verts.Position[ Indexes[ EdgeIndex ] ]
```

<a id="sym-959076"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780202

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 52 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780202( int32 EdgeIndex )
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&]
53 Вызывает EdgeHash.Add_Concurrent( EdgeIndex, GetPosition )
```

<a id="sym-959077"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780302

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 58 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780302( int32 EdgeIndex )
```

Лямбда AST · строки 58–72

```
57 Захват лямбды — [&]
59 Объявляет — int32 AdjIndex = -1;
60 Объявляет — int32 AdjCount = 0;
61 Вызывает EdgeHash.ForAllMatching( EdgeIndex, false, GetPosition, [&]( int32 EdgeIndex, int32 OtherEdgeIndex ) { AdjIndex = OtherEdgeIndex; AdjCount++; } )
68 Если ( AdjCount > 1 )
69   Записывает в AdjIndex значение -2
71 Записывает в Adjacency.Direct[ EdgeIndex ] значение AdjIndex
```

<a id="sym-959078"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780302::__anonfacd03780402

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 63 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780302::__anonfacd03780402( int32 EdgeIndex, int32 OtherEdgeIndex )
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [&]
64 Записывает в AdjIndex значение OtherEdgeIndex
65 Операция — AdjCount++
```

<a id="sym-959079"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780502

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 86 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780502( int32 EdgeIndex0, int32 EdgeIndex1 )
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&]
87 Вызывает Edges.Emplace( EdgeIndex0, EdgeIndex1 )
```

<a id="sym-959080"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780602

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 99 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780602( int32 EdgeIndex0, int32 EdgeIndex1 )
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [&]
100 Если ( EdgeIndex0 > EdgeIndex1 )
101   Вызывает DisjointSet.UnionSequential( EdgeIndex0 / 3, EdgeIndex1 / 3 )
```

<a id="sym-959081"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780702

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 141 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780702( uint32 TriIndex )
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — [ &Verts, &Indexes ]
142 Объявляет — FVector3f Center;
143 Записывает в Center значение Verts.Position[ Indexes[ TriIndex * 3 + 0 ] ]
144 Обновляет Center операцией += с Verts.Position[ Indexes[ TriIndex * 3 + 1 ] ]
145 Обновляет Center операцией += с Verts.Position[ Indexes[ TriIndex * 3 + 2 ] ]
146 Возвращает Center * (1.0f / 3.0f)
```

<a id="sym-959082"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780802

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 162 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780802( int32 EdgeIndex, int32 AdjIndex )
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [ &Partitioner, Graph ]
163 Вызывает Partitioner.AddAdjacency( Graph, AdjIndex / 3, 4 * 65 )
```

<a id="sym-959083"></a>

## Nanite::FClusterDAG::AddMesh::__anonfacd03780902

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 195 · function

```
Nanite::FClusterDAG::AddMesh::__anonfacd03780902( int32 Index )
```

Лямбда AST · строки 195–212

```
194 Захват лямбды — [&]
196 Объявляет — auto& Range = Partitioner.Ranges[ Index ];
198 Объявляет — uint32 ClusterIndex = BaseCluster + Index;
200 Записывает в Clusters[ ClusterIndex ] значение FCluster( Verts, Indexes, MaterialIndexes, VertexFormat, Range.Begin, Range.End, Partitioner.Indexes, Partitioner.SortedTo, Adjacency )
209 Обновляет Clusters[ ClusterIndex ].EdgeLength операцией *= с -1.0f
211 Записывает в MeshInput[ MeshIndex ][ Index ] значение FClusterRef( ClusterIndex )
```

<a id="sym-959084"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 230 · function

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArrayView<const FCurveIndex> & CurveIndexes)
```

AST · строки 230–242

```
232 Объявляет — FClusterCurveStats Out;
233 Записывает в Out.MinPointPerCurve значение ~0u
234 Перебор — for (const FCurveIndex& CurveIndex : CurveIndexes)
236   Обновляет Out.TotalPointCount операцией += с CurveIndex.Count
237   Записывает в Out.MinPointPerCurve значение FMath::Min(Out.MinPointPerCurve, CurveIndex.Count)
238   Записывает в Out.MaxPointPerCurve значение FMath::Max(Out.MaxPointPerCurve, CurveIndex.Count)
240 Записывает в Out.AvgPointPerCurve значение FMath::Max(1u, FMath::DivideAndRoundDown(Out.TotalPointCount, uint32(CurveIndexes.Num())))
241 Возвращает Out
```

<a id="sym-959085"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 244 · function

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArray<int32> & CurveIndices,const TArrayView<const FCurveIndex> & CurvePointRanges)
```

AST · строки 244–257

```
246 Объявляет — FClusterCurveStats Out;
247 Записывает в Out.MinPointPerCurve значение ~0u
248 Перебор — for (const int32& CurveIndex : CurveIndices)
250   Объявляет — const uint32 Count = CurvePointRanges[CurveIndex].Count;
251   Обновляет Out.TotalPointCount операцией += с Count
252   Записывает в Out.MinPointPerCurve значение FMath::Min(Out.MinPointPerCurve, Count)
253   Записывает в Out.MaxPointPerCurve значение FMath::Max(Out.MaxPointPerCurve, Count)
255 Записывает в Out.AvgPointPerCurve значение FMath::Max(1u, FMath::DivideAndRoundDown(Out.TotalPointCount, uint32(CurveIndices.Num())))
256 Возвращает Out
```

<a id="sym-959086"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 259 · function

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArrayView<const FCurveIndex> & InCurveIndexes,const TArrayView<const uint32> & SortedCurveIndexes,uint32 Begin,uint32 End)
```

AST · строки 259–272

```
261 Объявляет — FClusterCurveStats Out;
262 Записывает в Out.MinPointPerCurve значение ~0u
263 Цикл — for (uint32 i = Begin; i < End; i++)
265   Объявляет — const FCurveIndex CurveIndex = InCurveIndexes[SortedCurveIndexes[i]];
266   Обновляет Out.TotalPointCount операцией += с CurveIndex.Count
267   Записывает в Out.MinPointPerCurve значение FMath::Min(Out.MinPointPerCurve, CurveIndex.Count)
268   Записывает в Out.MaxPointPerCurve значение FMath::Max(Out.MaxPointPerCurve, CurveIndex.Count)
270 Записывает в Out.AvgPointPerCurve значение FMath::Max(1u, FMath::DivideAndRoundDown(Out.TotalPointCount, uint32(End - Begin)))
271 Возвращает Out
```

<a id="sym-959087"></a>

## Nanite::InternalGetClusterCurveTargetMetric

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 274 · function

```
void Nanite::InternalGetClusterCurveTargetMetric(const FClusterCurveStats & InStats,const uint32 InNumPoints,const uint32 InNumCurves,uint32 InNumParents,uint32 InTargetClusterSize,uint32 & OutTargetNumCurves,uint32 & OutTargetNumSegments)
```

AST · строки 274–278

```
276 Записывает в OutTargetNumCurves значение InNumParents * (InStats.MaxPointPerCurve > 0 ? (uint32)FMath::Max(1, (int32)FMath::FloorToInt(float(InTargetClusterSize) / float(InStats.MaxPointPerCurve))) : 0u)
277 Записывает в OutTargetNumSegments значение InNumParents * InTargetClusterSize
```

<a id="sym-959088"></a>

## Nanite::GetClusterCurveTargetMetric

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 280 · function

```
void Nanite::GetClusterCurveTargetMetric(const FCluster & In,uint32 InNumParents,uint32 InTargetClusterSize,uint32 & OutTargetNumCurves,uint32 & OutTargetNumSegments)
```

AST · строки 280–283

```
282 Вызывает InternalGetClusterCurveTargetMetric(GetClusterCurveStats(In.CurveIndexes), In.Verts.Num(), In.CurveIndexes.Num(), InNumParents, InTargetClusterSize, OutTargetNumCurves, OutTargetNumSegments)
```

<a id="sym-959089"></a>

## Nanite::GetClusterCurveTargetMetric

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 285 · function

```
void Nanite::GetClusterCurveTargetMetric(const TArrayView<const FCurveIndex> & InCurveIndexes,uint32 InNumParents,uint32 InTargetClusterSize,uint32 & OutTargetNumCurves,uint32 & OutTargetNumSegments)
```

AST · строки 285–289

```
287 Объявляет — const FClusterCurveStats Stats = GetClusterCurveStats(InCurveIndexes);
288 Вызывает InternalGetClusterCurveTargetMetric(Stats, Stats.TotalPointCount, InCurveIndexes.Num(), InNumParents, InTargetClusterSize, OutTargetNumCurves, OutTargetNumSegments)
```

<a id="sym-959090"></a>

## Nanite::InternalClusterizeCurves

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 291 · function

```
uint32 Nanite::InternalClusterizeCurves(const TArray<FVector3f> & RootPoints,TArrayView<const FCurveIndex> CurveIndexes,TArray<uint32> & OutClusteredCurveIndices,TArray<FRange> & OutClusteredCurveRanges,uint32 MaxNumClusters)
```

AST · строки 291–495

```
298 Объявляет — uint32 NumCurvePerCluster, NumSegmentsPerCluster;
299 Вызывает GetClusterCurveTargetMetric(CurveIndexes, 1u, FCluster::MaxNumSegmentPerCluster, NumCurvePerCluster, NumSegmentsPerCluster)
302 Объявляет — uint32 OptimalNumClusters = 0;
303 Если (MaxNumClusters > 0)
305   Записывает в OptimalNumClusters значение MaxNumClusters
306   Объявляет — const uint32 TotalNumSegments = GetClusterCurveStats(CurveIndexes).TotalPointCount;
307   Вызывает check(TotalNumSegments <= FCluster::MaxNumSegmentPerCluster * MaxNumClusters)
309 Иначе
311   Записывает в OptimalNumClusters значение FMath::DivideAndRoundUp((uint32)CurveIndexes.Num(), NumCurvePerCluster )
314 Вызывает OutClusteredCurveIndices.Empty()
315 Вызывает OutClusteredCurveRanges.Empty()
318 Если (OptimalNumClusters == 1)
320   Объявляет — uint32 Idx = 0;
321   Вызывает OutClusteredCurveIndices.Reserve(CurveIndexes.Num())
322   Объявляет — uint32 OutClusterNumSegments = 0;
323   Перебор — for (const FCurveIndex& CurveIndex : CurveIndexes)
325     Обновляет OutClusterNumSegments операцией += с CurveIndex.Count
326     Вызывает OutClusteredCurveIndices.Add(Idx++)
328   Вызывает check(OutClusterNumSegments < FCluster::MaxNumSegmentPerCluster)
329   Объявляет — FRange& Range = OutClusteredCurveRanges.AddDefaulted_GetRef();
330   Записывает в Range.Begin значение 0
331   Записывает в Range.End значение Idx
332   Возвращает OutClusterNumSegments
338 Объявляет — TArray<TArray<int32>> ClusterIndices;
340 Объявляет — UE::Geometry::FClusterKMeans Cluster;
341 Объявляет — int32 NumInitialPoints = RootPoints.Num();
342 Объявляет — int32 NumClusters = OptimalNumClusters;
344 Объявляет — TArray<FVector3f> Centers;
345 Вызывает Cluster.GetUniformSpacedInitialCenters<FVector3f>(RootPoints, NumClusters, Centers)
346 Объявляет — int32 FoundClusters = Cluster.ComputeClusters<FVector3f, true/*bParallel*/>(RootPoints, NumClusters, Centers);
349 Вызывает check(Cluster.ClusterSizes.Num() == FoundClusters)
350 Вызывает Cluster.GetClusters(ClusterIndices)
351 Вызывает check(ClusterIndices.Num() == FoundClusters)
360 Объявляет — TArray<TArray<int32>> ClustersToSplit;
361 Цикл — for (int32 ClusterIt = ClusterIndices.Num()-1; ClusterIt >= 0; --ClusterIt)
363   Объявляет — const TArray<int32>& Curves = ClusterIndices[ClusterIt];
364   Если (uint32(Curves.Num()) > NumCurvePerCluster || GetClusterCurveStats(Curves, CurveIndexes).TotalPointCount > FCluster::MaxNumSegmentPerCluster)
366     Вызывает ClustersToSplit.Add(Curves)
367     Вызывает ClusterIndices.RemoveAtSwap(ClusterIt)
372 Перебор — for (const TArray<int32>& ClusterToSplit : ClustersToSplit)
374   Объявляет — int32 NumClusters = FMath::DivideAndRoundUp((uint32)ClusterToSplit.Num(), NumCurvePerCluster);
375   Объявляет — TArray<int32> CurrentCluster;
376   Вызывает CurrentCluster.Reserve(NumCurvePerCluster)
377   Перебор — for (int32 CurveIt : ClusterToSplit)
379     Вызывает CurrentCluster.Add(CurveIt)
380     Если (CurrentCluster.Num() == NumCurvePerCluster)
382       Объявляет — const uint32 ClusterNumSegments = GetClusterCurveStats(CurrentCluster, CurveIndexes).TotalPointCount;
383       Вызывает check(ClusterNumSegments <= FCluster::MaxNumSegmentPerCluster)
384       Вызывает ClusterIndices.Add(CurrentCluster)
385       Вызывает CurrentCluster.Empty()
386       Вызывает CurrentCluster.Reserve(NumCurvePerCluster)
396 Если (MaxNumClusters > 0 && uint32(ClusterIndices.Num()) > MaxNumClusters)
398   Операция — struct FSortedCluster { uint32 ClusterIndex; uint32 NumCurve; uint32 NumSegments; }
404   Объявляет — TArray<FSortedCluster> SortedClusters;
405   Вызывает SortedClusters.Reserve(ClusterIndices.Num())
406   Объявляет — uint32 GlobalIndex = 0;
407   Перебор — for (const TArray<int32>& Cluster : ClusterIndices)
409     Объявляет — FSortedCluster& C = SortedClusters.AddDefaulted_GetRef();
410     Записывает в C.ClusterIndex значение GlobalIndex++
411     Записывает в C.NumCurve значение Cluster.Num()
412     Записывает в C.NumSegments значение GetClusterCurveStats(Cluster, CurveIndexes).TotalPointCount
414   Вызывает SortedClusters.Sort([](const FSortedCluster& A, const FSortedCluster& B) { return A.NumCurve < B.NumCurve; })
416   Объявляет — int32 i = 0;
417   Объявляет — int32 j = SortedClusters.Num()-1;
418   Цикл с условием — while (i < j)
420     Объявляет — const uint32 Si = SortedClusters[i].ClusterIndex;
421     Объявляет — const uint32 Sj = SortedClusters[j].ClusterIndex;
423     Объявляет — uint32 SiNumSegmentLastCurve = FCluster::MaxNumSegmentPerCluster;
424     Если (ClusterIndices[Si].Num() > 0)
426       Объявляет — const uint32 SiLastCurveIndex = ClusterIndices[Si].Last();
427       Записывает в SiNumSegmentLastCurve значение CurveIndexes[SiLastCurveIndex].Count
431     Если (SortedClusters[i].NumSegments + SortedClusters[j].NumSegments <= FCluster::MaxNumSegmentPerCluster)
433       Вызывает ClusterIndices[Sj].Append(ClusterIndices[Si])
434       Обновляет SortedClusters[j].NumCurve операцией += с SortedClusters[i].NumCurve
435       Обновляет SortedClusters[j].NumSegments операцией += с SortedClusters[i].NumSegments
436       Записывает в SortedClusters[i].NumCurve значение 0
437       Записывает в SortedClusters[i].NumSegments значение 0
438       Вызывает ClusterIndices[Si].Empty()
439       Операция — i++
442     Иначе
442       Если (SiNumSegmentLastCurve + SortedClusters[j].NumSegments <= FCluster::MaxNumSegmentPerCluster)
445         Вызывает ClusterIndices[Sj].Add(ClusterIndices[Si].Last())
446         Обновляет SortedClusters[j].NumCurve операцией += с 1
447         Обновляет SortedClusters[j].NumSegments операцией += с SiNumSegmentLastCurve
448         Обновляет SortedClusters[i].NumCurve операцией -= с 1
449         Обновляет SortedClusters[i].NumSegments операцией -= с SiNumSegmentLastCurve
450         Вызывает ClusterIndices[Si].RemoveAtSwap(ClusterIndices[Si].Num()-1)
451         Если (ClusterIndices[Si].IsEmpty())
453           Операция — i++
456       Иначе
458         Операция — j--
462   Цикл — for (int32 ClusterIt=ClusterIndices.Num()-1;ClusterIt>=0;--ClusterIt)
464     Если (ClusterIndices[ClusterIt].IsEmpty())
466       Вызывает ClusterIndices.RemoveAtSwap(ClusterIt)
470   Вызывает check(uint32(ClusterIndices.Num()) <= MaxNumClusters)
474 Объявляет — uint32 OutClusterMaxNumSegments = 0;
475 Вызывает OutClusteredCurveIndices.Reserve(CurveIndexes.Num())
476 Вызывает OutClusteredCurveRanges.Reserve(ClusterIndices.Num())
477 Перебор — for (const TArray<int32>& Curves : ClusterIndices)
479   Объявляет — FRange& ClusterRange = OutClusteredCurveRanges.AddDefaulted_GetRef();
480   Записывает в ClusterRange.Begin значение OutClusteredCurveIndices.Num()
481   Объявляет — uint32 ClusterNumSegments = 0;
482   Перебор — for (int32 CurveIndex : Curves)
484     Вызывает check(CurveIndex != INDEX_NONE)
485     Вызывает OutClusteredCurveIndices.Add(CurveIndex)
486     Обновляет ClusterNumSegments операцией += с CurveIndexes[CurveIndex].Count
488   Записывает в ClusterRange.End значение OutClusteredCurveIndices.Num()
489   Записывает в OutClusterMaxNumSegments значение FMath::Max(OutClusterMaxNumSegments, ClusterNumSegments)
492 Вызывает check(OutClusterMaxNumSegments <= FCluster::MaxNumSegmentPerCluster)
493 Возвращает OutClusterMaxNumSegments
```

<a id="sym-959091"></a>

## Nanite::InternalClusterizeCurves::__anonfacd03780a02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 414 · function

```
Nanite::InternalClusterizeCurves::__anonfacd03780a02(const FSortedCluster& A, const FSortedCluster& B)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — []
414 Возвращает A.NumCurve < B.NumCurve
```

<a id="sym-959092"></a>

## Nanite::ClusterizeCurves

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 497 · function

```
void Nanite::ClusterizeCurves(const FConstMeshBuildVertexView & Verts,TArrayView<const FCurveIndex> CurveIndexes,TArray<uint32> & OutClusteredCurveIndices,TArray<FRange> & OutClusteredCurveRanges,uint32 MaxNumClusters=0)
```

AST · строки 497–512

```
505 Объявляет — TArray<FVector3f> RootPoints;
506 Вызывает RootPoints.Reserve(CurveIndexes.Num())
507 Перебор — for (const FCurveIndex& CurveIndex : CurveIndexes)
509   Вызывает RootPoints.Add(Verts.Position[CurveIndex.Offset])
511 Вызывает InternalClusterizeCurves(RootPoints, CurveIndexes, OutClusteredCurveIndices, OutClusteredCurveRanges, MaxNumClusters)
```

<a id="sym-959093"></a>

## Nanite::ClusterizeCurves

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 514 · function

```
void Nanite::ClusterizeCurves(const FVertexArray & Verts,TArrayView<const FCurveIndex> CurveIndexes,TArray<uint32> & OutClusteredCurveIndices,TArray<FRange> & OutClusteredCurveRanges,uint32 MaxNumClusters=0)
```

AST · строки 514–529

```
522 Объявляет — TArray<FVector3f> RootPoints;
523 Вызывает RootPoints.Reserve(CurveIndexes.Num())
524 Перебор — for (const FCurveIndex& CurveIndex : CurveIndexes)
526   Вызывает RootPoints.Add(Verts.GetPosition(CurveIndex.Offset))
528 Вызывает InternalClusterizeCurves(RootPoints, CurveIndexes, OutClusteredCurveIndices, OutClusteredCurveRanges, MaxNumClusters)
```

<a id="sym-959094"></a>

## Nanite::FClusterDAG::AddCurves

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 531 · function

```
void Nanite::FClusterDAG::AddCurves(const FConstMeshBuildVertexView & Verts,TArrayView<const FCurveIndex> CurveIndexes,TArrayView<const int32> MaterialIndexes,const FBounds3f & VertexBounds,const FVertexFormat & VertexFormat)
```

AST · строки 531–591

```
538 Записывает в MaxTexCoords значение FMath::Max(MaxTexCoords, VertexFormat.NumTexCoords)
539 Обновляет bHasTangents операцией |= с VertexFormat.bHasTangents
540 Обновляет bHasCurveRadius операцией |= с VertexFormat.bHasCurveRadius
541 Обновляет bHasColors операцией |= с VertexFormat.bHasColors
547 Объявляет — uint32 ClusterTime = FPlatformTime::Cycles();
550 Объявляет — TArray<uint32> ClusteredCurveIndices;
551 Объявляет — TArray<FRange> ClusteredCurveRanges;
552 Вызывает ClusterizeCurves(Verts, CurveIndexes, ClusteredCurveIndices, ClusteredCurveRanges)
554 Объявляет — const uint32 NumClusters = ClusteredCurveRanges.Num();
555 Объявляет — const uint32 BaseCluster = Clusters.Num();
556 Вызывает Clusters.AddDefaulted( NumClusters )
558 Объявляет — const uint32 MeshIndex = MeshInput.AddDefaulted();
559 Вызывает MeshInput[ MeshIndex ].AddUninitialized( NumClusters )
562 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildClusters)
563 Вызывает ParallelFor( TEXT("Nanite.BuildClusters.PF"), NumClusters, 1024, [&]( int32 Index ) { uint32 ClusterIndex = BaseCluster + Index; Clusters[ ClusterIndex ] = FCluster( Verts, CurveIndexes, MaterialIndexes, VertexFormat, ClusteredCurveRanges[Index].Begin, ClusteredCurveRanges[Index].End, ClusteredCurveIndices /*Sorted indices*/); // Negative notes it's a leaf Clusters[ ClusterIndex ].EdgeLength *= -1.0f; MeshInput[ MeshIndex ][ Index ] = FClusterRef( ClusterIndex ); })
584 Цикл — for (uint32 ClusterIndex = BaseCluster, TotalClusterCount = BaseCluster+NumClusters; ClusterIndex < TotalClusterCount; ++ClusterIndex)
586   Обновляет SurfaceArea операцией += с Clusters[ClusterIndex].SurfaceArea
589 Объявляет — uint32 LeavesTime = FPlatformTime::Cycles();
590 Вызывает UE_LOG( LogStaticMesh, Log, TEXT("Leaves [%.2fs]"), FPlatformTime::ToMilliseconds( LeavesTime - ClusterTime ) / 1000.0f )
```

<a id="sym-959095"></a>

## Nanite::FClusterDAG::AddCurves::__anonfacd03780b02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 565 · function

```
Nanite::FClusterDAG::AddCurves::__anonfacd03780b02( int32 Index )
```

Лямбда AST · строки 565–580

```
564 Захват лямбды — [&]
566 Объявляет — uint32 ClusterIndex = BaseCluster + Index;
568 Записывает в Clusters[ ClusterIndex ] значение FCluster( Verts, CurveIndexes, MaterialIndexes, VertexFormat, ClusteredCurveRanges[Index].Begin, ClusteredCurveRanges[Index].End, ClusteredCurveIndices /*Sorted indices*/)
577 Обновляет Clusters[ ClusterIndex ].EdgeLength операцией *= с -1.0f
579 Записывает в MeshInput[ MeshIndex ][ Index ] значение FClusterRef( ClusterIndex )
```

<a id="sym-959096"></a>

## Nanite::FClusterDAG::FindAdjacentClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 593 · function

```
uint32 Nanite::FClusterDAG::FindAdjacentClusters(TArray<TMap<uint32,uint32>> & OutAdjacency,TArrayView<const FClusterRef> LevelClusters,uint32 NumExternalEdges)
```

AST · строки 593–725

```
598 Операция — struct FExternalEdge { uint32 ClusterRefIndex; int32 EdgeIndex; }
603 Объявляет — TArray< FExternalEdge > ExternalEdges;
604 Объявляет — FHashTable ExternalEdgeHash;
605 Объявляет — TAtomic< uint32 > ExternalEdgeOffset(0);
607 Вызывает OutAdjacency.AddDefaulted( LevelClusters.Num() )
610 Вызывает ExternalEdges.AddUninitialized( NumExternalEdges )
611 Вызывает ExternalEdgeHash.Clear( 1 << FMath::FloorLog2( NumExternalEdges ), NumExternalEdges )
614 Вызывает ParallelFor( TEXT("Nanite.EdgeHashAdd.PF"), LevelClusters.Num(), 32, [&]( uint32 ClusterRefIndex ) { FCluster& Cluster = LevelClusters[ ClusterRefIndex ].GetCluster( *this ); for( int32 EdgeIndex = 0; EdgeIndex < Cluster.ExternalEdges.Num(); EdgeIndex++ ) { if( Cluster.ExternalEdges[ EdgeIndex ] ) { uint32 VertIndex0 = Cluster.Indexes[ EdgeIndex ]; uint32 VertIndex1 = Cluster.Indexes[ Cycle3( EdgeIndex ) ]; const FVector3f& Position0 = Cluster.Verts.GetPosition( VertIndex0 ); const FVector3f& Position1 = Cluster.Verts.GetPosition( VertIndex1 ); uint32 Hash0 = HashPosition( Position0 ); uint32 Hash1 = HashPosition( Position1 ); uint32 Hash = Murmur32( { Hash0, Hash1 } ); uint32 ExternalEdgeIndex = ExternalEdgeOffset++; ExternalEdges[ ExternalEdgeIndex ] = { ClusterRefIndex, EdgeIndex }; ExternalEdgeHash.Add_Concurrent( Hash, ExternalEdgeIndex ); } } } )
640 Вызывает check( ExternalEdgeOffset == ExternalEdges.Num() )
642 Объявляет — std::atomic< uint32 > NumAdjacency(0);
645 Вызывает ParallelFor( TEXT("Nanite.FindMatchingEdge.PF"), LevelClusters.Num(), 32, [&]( uint32 ClusterRefIndex ) { FCluster& Cluster = LevelClusters[ ClusterRefIndex ].GetCluster( *this ); TMap< uint32, uint32 >& AdjacentClusters = OutAdjacency[ ClusterRefIndex ]; for( int32 EdgeIndex = 0; EdgeIndex < Cluster.ExternalEdges.Num(); EdgeIndex++ ) { uint32 AdjCount = 0; if( Cluster.ExternalEdges[ EdgeIndex ] ) { uint32 VertIndex0 = Cluster.Indexes[ EdgeIndex ]; uint32 VertIndex1 = Cluster.Indexes[ Cycle3( EdgeIndex ) ]; const FVector3f& Position0 = Cluster.Verts.GetPosition( VertIndex0 ); const FVector3f& Position1 = Cluster.Verts.GetPosition( VertIndex1 ); uint32 Hash0 = HashPosition( Position0 ); uint32 Hash1 = HashPosition( Position1 ); uint32 Hash = Murmur32( { Hash1, Hash0 } ); for( uint32 ExternalEdgeIndex = ExternalEdgeHash.First( Hash ); ExternalEdgeHash.IsValid( ExternalEdgeIndex ); ExternalEdgeIndex = ExternalEdgeHash.Next( ExternalEdgeIndex ) ) { FExternalEdge ExternalEdge = ExternalEdges[ ExternalEdgeIndex ]; FCluster& OtherCluster = LevelClusters[ ExternalEdge.ClusterRefIndex ].GetCluster( *this ); uint32 OtherVertIndex0 = OtherCluster.Indexes[ ExternalEdge.EdgeIndex ]; uint32 OtherVertIndex1 = OtherCluster.Indexes[ Cycle3( ExternalEdge.EdgeIndex ) ]; if( Position0 == OtherCluster.Verts.GetPosition( OtherVertIndex1 ) && Position1 == OtherCluster.Verts.GetPosition( OtherVertIndex0 ) ) { if( ClusterRefIndex != ExternalEdge.ClusterRefIndex ) { // Increase its count AdjacentClusters.FindOrAdd( ExternalEdge.ClusterRefIndex, 0 )++; AdjCount++; // Can't break or a triple edge might be non-deterministically connected.
								// Need to find all matching, not just first.
							}
						}
					}

					// Update external edges based on current connectivity.
					// This is important to prevent 'leaking' of external edges, resulting in reduced quality. if (AdjCount == 0) { Cluster.NumExternalEdges--; } Cluster.ExternalEdges[EdgeIndex] = (int8)FMath::Min(AdjCount, 127u); } } NumAdjacency += AdjacentClusters.Num(); // Force deterministic order of adjacency. AdjacentClusters.KeySort( [&]( uint32 A, uint32 B ) { return LevelClusters[A].GetCluster( *this ).GUID < LevelClusters[B].GetCluster( *this ).GUID; } ); } )
709 Ветка препроцессора — #if VALIDATE_CLUSTER_ADJACENCY
712   Цикл — for( int32 i = 0; i < LevelClusters.Num(); ++i )
714     Вызывает check( OutAdjacency[ i ].Num() == 0 || !LevelClusters[ i ].IsInstance() )
715     Перебор — for( const auto& KeyValue : OutAdjacency[ i ] )
717       Вызывает check( KeyValue.Value > 0 )
718       Вызывает check( KeyValue.Value == OutAdjacency[ KeyValue.Key ].FindChecked( i ))
719       Вызывает check( !LevelClusters[ KeyValue.Key ].IsInstance() )
724 Возвращает NumAdjacency
```

<a id="sym-959097"></a>

## Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780c02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 616 · function

```
Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780c02( uint32 ClusterRefIndex )
```

Лямбда AST · строки 616–638

```
615 Захват лямбды — [&]
617 Объявляет — FCluster& Cluster = LevelClusters[ ClusterRefIndex ].GetCluster( *this );
619 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < Cluster.ExternalEdges.Num(); EdgeIndex++ )
621   Если ( Cluster.ExternalEdges[ EdgeIndex ] )
623     Объявляет — uint32 VertIndex0 = Cluster.Indexes[ EdgeIndex ];
624     Объявляет — uint32 VertIndex1 = Cluster.Indexes[ Cycle3( EdgeIndex ) ];
626     Объявляет — const FVector3f& Position0 = Cluster.Verts.GetPosition( VertIndex0 );
627     Объявляет — const FVector3f& Position1 = Cluster.Verts.GetPosition( VertIndex1 );
629     Объявляет — uint32 Hash0 = HashPosition( Position0 );
630     Объявляет — uint32 Hash1 = HashPosition( Position1 );
631     Объявляет — uint32 Hash = Murmur32( { Hash0, Hash1 } );
633     Объявляет — uint32 ExternalEdgeIndex = ExternalEdgeOffset++;
634     Записывает в ExternalEdges[ ExternalEdgeIndex ] значение { ClusterRefIndex, EdgeIndex }
635     Вызывает ExternalEdgeHash.Add_Concurrent( Hash, ExternalEdgeIndex )
```

<a id="sym-959098"></a>

## Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780d02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 647 · function

```
Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780d02( uint32 ClusterRefIndex )
```

Лямбда AST · строки 647–707

```
646 Захват лямбды — [&]
648 Объявляет — FCluster& Cluster = LevelClusters[ ClusterRefIndex ].GetCluster( *this );
649 Объявляет — TMap< uint32, uint32 >& AdjacentClusters = OutAdjacency[ ClusterRefIndex ];
651 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < Cluster.ExternalEdges.Num(); EdgeIndex++ )
653   Объявляет — uint32 AdjCount = 0;
654   Если ( Cluster.ExternalEdges[ EdgeIndex ] )
656     Объявляет — uint32 VertIndex0 = Cluster.Indexes[ EdgeIndex ];
657     Объявляет — uint32 VertIndex1 = Cluster.Indexes[ Cycle3( EdgeIndex ) ];
659     Объявляет — const FVector3f& Position0 = Cluster.Verts.GetPosition( VertIndex0 );
660     Объявляет — const FVector3f& Position1 = Cluster.Verts.GetPosition( VertIndex1 );
662     Объявляет — uint32 Hash0 = HashPosition( Position0 );
663     Объявляет — uint32 Hash1 = HashPosition( Position1 );
664     Объявляет — uint32 Hash = Murmur32( { Hash1, Hash0 } );
666     Цикл — for( uint32 ExternalEdgeIndex = ExternalEdgeHash.First( Hash ); ExternalEdgeHash.IsValid( ExternalEdgeIndex ); ExternalEdgeIndex = ExternalEdgeHash.Next( ExternalEdgeIndex ) )
668       Объявляет — FExternalEdge ExternalEdge = ExternalEdges[ ExternalEdgeIndex ];
670       Объявляет — FCluster& OtherCluster = LevelClusters[ ExternalEdge.ClusterRefIndex ].GetCluster( *this );
672       Объявляет — uint32 OtherVertIndex0 = OtherCluster.Indexes[ ExternalEdge.EdgeIndex ];
673       Объявляет — uint32 OtherVertIndex1 = OtherCluster.Indexes[ Cycle3( ExternalEdge.EdgeIndex ) ];
675       Если ( Position0 == OtherCluster.Verts.GetPosition( OtherVertIndex1 ) && Position1 == OtherCluster.Verts.GetPosition( OtherVertIndex0 ) )
678         Если ( ClusterRefIndex != ExternalEdge.ClusterRefIndex )
681           Операция — AdjacentClusters.FindOrAdd( ExternalEdge.ClusterRefIndex, 0 )++
682           Операция — AdjCount++
692     Если (AdjCount == 0)
694       Операция — Cluster.NumExternalEdges--
696     Записывает в Cluster.ExternalEdges[EdgeIndex] значение (int8)FMath::Min(AdjCount, 127u)
699 Обновляет NumAdjacency операцией += с AdjacentClusters.Num()
702 Вызывает AdjacentClusters.KeySort( [&]( uint32 A, uint32 B ) { return LevelClusters[A].GetCluster( *this ).GUID < LevelClusters[B].GetCluster( *this ).GUID; } )
```

<a id="sym-959099"></a>

## Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780d02::__anonfacd03780e02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 704 · function

```
Nanite::FClusterDAG::FindAdjacentClusters::__anonfacd03780d02::__anonfacd03780e02( uint32 A, uint32 B )
```

Лямбда AST · строки 704–706

```
703 Захват лямбды — [&]
705 Возвращает LevelClusters[A].GetCluster( *this ).GUID < LevelClusters[B].GetCluster( *this ).GUID
```

<a id="sym-959100"></a>

## Nanite::GetMaxParents

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 730 · function

```
uint32 Nanite::GetMaxParents(const FClusterGroup & Group,FClusterDAG & DAG,uint32 MaxClusterSize)
```

AST · строки 730–748

```
732 Объявляет — uint32 NumGroupElements = 0;
733 Перебор — for( FClusterRef Child : Group.Children )
735   Объявляет — const FCluster& Cluster = Child.GetCluster(DAG);
736   Если (Cluster.IsCurve())
738     Объявляет — const uint32 NumPointPerCurve = Cluster.CurveIndexes.Num() > 0 ? FMath::DivideAndRoundUp(Cluster.Verts.Num(), uint32(Cluster.CurveIndexes.Num())) : 0u;
739     Объявляет — const uint32 NumCurvePerCluster = NumPointPerCurve > 0 ? FMath::Max(1, (int32)FMath::FloorToInt(float(MaxClusterSize) / float(NumPointPerCurve))) : 0u;
740     Обновляет NumGroupElements операцией += с NumCurvePerCluster * NumPointPerCurve
742   Иначе
744     Обновляет NumGroupElements операцией += с Cluster.MaterialIndexes.Num()
747 Возвращает FMath::DivideAndRoundUp(NumGroupElements, MaxClusterSize * 2)
```

<a id="sym-959101"></a>

## Nanite::FClusterDAG::GroupTriangleClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 750 · function

```
void Nanite::FClusterDAG::GroupTriangleClusters(TArrayView<const FClusterRef> LevelClusters,uint32 NumExternalEdges)
```

AST с фрагментами · строки 750–837

```
752 Если ( LevelClusters.IsEmpty() )
753   Завершает вызов без значения
755 Если ( LevelClusters.Num() <= MaxGroupSize )
757   Объявляет — FClusterGroup& Group = Groups.AddDefaulted_GetRef();
758   Вызывает Group.Children.Append( LevelClusters )
759   Завершает вызов без значения
762 Объявляет — TArray< TMap< uint32, uint32 > > Adjacency;
763 Объявляет — const uint32 NumAdjacency = FindAdjacentClusters( Adjacency, LevelClusters, NumExternalEdges );
765 Объявляет — FDisjointSet DisjointSet( LevelClusters.Num() );
767 Цикл — for( uint32 ClusterRefIndex = 0; ClusterRefIndex < (uint32)LevelClusters.Num(); ClusterRefIndex++ )
769   Перебор — for( const auto& Pair : Adjacency[ ClusterRefIndex ] )
771     Объявляет — const uint32 OtherClusterRefIndex = Pair.Key;
772     Если ( ClusterRefIndex > OtherClusterRefIndex )
774       Вызывает DisjointSet.UnionSequential( ClusterRefIndex, OtherClusterRefIndex )
779 Объявляет — FGraphPartitioner Partitioner( LevelClusters.Num(), MinGroupSize, MaxGroupSize );
782 Объявляет — auto GetCenter = [&]( uint32 ClusterRefIndex ) { FClusterRef ClusterRef = LevelClusters[ ClusterRefIndex ]; FBounds3f& Bounds = ClusterRef.GetCluster( *this ).Bounds; FVector3f Center = 0.5f * ( Bounds.Min + Bounds.Max ); if( ClusterRef.IsInstance() ) Center = ClusterRef.GetTransform( *this ).TransformPosition( Center ); return Center; };
793 Вызывает Partitioner.BuildLocalityLinks( DisjointSet, TotalBounds, TArrayView< const int32 >(), GetCenter )
795 Объявляет — auto* RESTRICT Graph = Partitioner.NewGraph( NumAdjacency );
797 Цикл — for( int32 i = 0; i < LevelClusters.Num(); i++ )
799   Записывает в Graph->AdjacencyOffset[i] значение Graph->Adjacency.Num()
801   Объявляет — uint32 ClusterRefIndex = Partitioner.Indexes[i];
803   Объявляет — const FCluster& Cluster = LevelClusters[ ClusterRefIndex ].GetCluster( *this );
804   Перебор — for( const auto& Pair : Adjacency[ ClusterRefIndex ] )
806     Объявляет — uint32 OtherClusterRefIndex = Pair.Key;
807     Объявляет — uint32 NumSharedEdges = Pair.Value;
809     Объявляет — const FCluster& OtherCluster = LevelClusters[ OtherClusterRefIndex ].GetCluster( *this );
811     Объявляет — bool bSiblings = Cluster.GeneratingGroupIndex != MAX_uint32 && Cluster.GeneratingGroupIndex == OtherCluster.GeneratingGroupIndex;
813     Вызывает Partitioner.AddAdjacency( Graph, OtherClusterRefIndex, NumSharedEdges * ( bSiblings ? 12 : 16 ) + 4 )
816   Вызывает Partitioner.AddLocalityLinks( Graph, ClusterRefIndex, 1 )
818 Записывает в Graph->AdjacencyOffset[ Graph->Num ] значение Graph->Adjacency.Num()
820 Вызывает LOG_CRC( Graph->Adjacency )
821 Вызывает LOG_CRC( Graph->AdjacencyCost )
822 Вызывает LOG_CRC( Graph->AdjacencyOffset )
824 Объявляет — bool bSingleThreaded = LevelClusters.Num() <= 32;
826 Вызывает Partitioner.PartitionStrict( Graph, !bSingleThreaded )
828 Вызывает LOG_CRC( Partitioner.Ranges )
830 Перебор — for( auto& Range : Partitioner.Ranges )
832   Объявляет — FClusterGroup& Group = Groups.AddDefaulted_GetRef();
834   Цикл — for( uint32 i = Range.Begin; i < Range.End; i++ )
835     Вызывает Group.Children.Add( LevelClusters[ Partitioner.Indexes[i] ] )
```

<a id="sym-959102"></a>

## Nanite::FClusterDAG::GroupTriangleClusters::__anonfacd03780f02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 783 · function

```
Nanite::FClusterDAG::GroupTriangleClusters::__anonfacd03780f02( uint32 ClusterRefIndex )
```

Лямбда AST · строки 783–792

```
782 Захват лямбды — [&]
784 Объявляет — FClusterRef ClusterRef = LevelClusters[ ClusterRefIndex ];
785 Объявляет — FBounds3f& Bounds = ClusterRef.GetCluster( *this ).Bounds;
786 Объявляет — FVector3f Center = 0.5f * ( Bounds.Min + Bounds.Max );
788 Если ( ClusterRef.IsInstance() )
789   Записывает в Center значение ClusterRef.GetTransform( *this ).TransformPosition( Center )
791 Возвращает Center
```

<a id="sym-959103"></a>

## Nanite::FClusterDAG::GroupCurveClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 839 · function

```
void Nanite::FClusterDAG::GroupCurveClusters(TArrayView<const FClusterRef> LevelClusters)
```

AST · строки 839–882

```
841 Если ( LevelClusters.IsEmpty() )
842   Завершает вызов без значения
844 Если ( LevelClusters.Num() <= MaxGroupSize )
846   Объявляет — FClusterGroup& Group = Groups.AddDefaulted_GetRef();
847   Вызывает Group.Children.Append( LevelClusters )
848   Завершает вызов без значения
852 Объявляет — TArray<FVector3f> ClusterCenters;
853 Вызывает ClusterCenters.Reserve(LevelClusters.Num())
854 Перебор — for (const FClusterRef& LevelCluster : LevelClusters)
856   Вызывает ClusterCenters.Add(LevelCluster.GetCluster(*this).SphereBounds.Center)
859 Объявляет — const uint32 TargetNumGroup = FMath::DivideAndRoundUp((uint32)LevelClusters.Num(), MinGroupSize);
860 Объявляет — UE::Geometry::FClusterKMeans KMeans;
861 Объявляет — TArray<FVector3f> Centers;
862 Вызывает KMeans.GetUniformSpacedInitialCenters<FVector3f>(ClusterCenters, TargetNumGroup, Centers)
863 Объявляет — int32 FoundClusters = KMeans.ComputeClusters<FVector3f, false/*bParallel*/>(ClusterCenters, TargetNumGroup, Centers);
866 Объявляет — TArray<TArray<int32>> GroupOfClusterIndices;
867 Вызывает KMeans.GetClusters(GroupOfClusterIndices)
868 Вызывает check(GroupOfClusterIndices.Num() == FoundClusters)
871 Вызывает Groups.Reserve(Groups.Num() + GroupOfClusterIndices.Num())
872 Перебор — for(const TArray<int32>& ClusterIndices : GroupOfClusterIndices )
874   Вызывает check(ClusterIndices.Num() <= MaxGroupSize)
876   Объявляет — FClusterGroup& Group = Groups.AddDefaulted_GetRef();
877   Перебор — for (int32 ClusterIndex : ClusterIndices)
879     Вызывает Group.Children.Add(LevelClusters[ClusterIndex])
```

<a id="sym-959104"></a>

## Nanite::FClusterDAG::GroupVoxelClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 884 · function

```
void Nanite::FClusterDAG::GroupVoxelClusters(TArrayView<const FClusterRef> LevelClusters)
```

AST · строки 884–1065

```
886 Если ( LevelClusters.IsEmpty() )
887   Завершает вызов без значения
890 Вызывает LevelClusters.Sort( [&]( FClusterRef A, FClusterRef B ) { if( !A.IsInstance() || !B.IsInstance() || A.InstanceIndex == B.InstanceIndex ) return A.GetCluster( *this ).GeneratingGroupIndex < B.GetCluster( *this ).GeneratingGroupIndex; else return A.InstanceIndex < B.InstanceIndex; } )
899 Объявляет — int32 GroupOffset = Groups.Num();
902 Объявляет — uint32 RunInstanceIndex = ~0u;
903 Объявляет — uint32 RunGroupIndex = ~0u;
904 Перебор — for( FClusterRef ClusterRef : LevelClusters )
906   Объявляет — uint32 InstanceIndex = ClusterRef.IsInstance() ? ClusterRef.InstanceIndex : ~0u;
907   Объявляет — uint32 GroupIndex = ClusterRef.GetCluster( *this ).GeneratingGroupIndex;
908   Если ( RunInstanceIndex != InstanceIndex || RunGroupIndex != GroupIndex )
911     Записывает в RunInstanceIndex значение InstanceIndex
912     Записывает в RunGroupIndex значение GroupIndex
914     Объявляет — FClusterGroup& Group = Groups.AddDefaulted_GetRef();
915     Объявляет — FClusterGroup& GeneratingGroup = Groups[ GroupIndex ];
917     Записывает в Group.Bounds значение GeneratingGroup.Bounds
918     Записывает в Group.ParentLODError значение GeneratingGroup.ParentLODError
920     Если ( ClusterRef.IsInstance() )
922       Объявляет — const FMatrix44f& Transform = ClusterRef.GetTransform( *this );
923       Записывает в Group.Bounds.Center значение Transform.TransformPosition( Group.Bounds.Center )
925       Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
926       Обновляет Group.Bounds.W операцией *= с MaxScale
927       Обновляет Group.ParentLODError операцией *= с MaxScale
931   Вызывает Groups.Last().Children.Add( ClusterRef )
933   Вызывает check( Groups.Last().Children.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP_TARGET )
937 Объявляет — TArrayView< FClusterGroup > LevelGroups( Groups.GetData() + GroupOffset, Groups.Num() - GroupOffset );
939 Объявляет — TArray< uint32 > SortKeys;
940 Объявляет — TArray< int32 > Input, Output;
941 Вызывает SortKeys.AddUninitialized( LevelGroups.Num() )
942 Вызывает Input.AddUninitialized( LevelGroups.Num() )
943 Вызывает Output.AddUninitialized( LevelGroups.Num() )
945 Вызывает ParallelFor( TEXT("GroupVoxelClusters.SortKeys.PF"), LevelGroups.Num(), 4096, [&]( int32 Index ) { FVector3f Center = LevelGroups[ Index ].Bounds.Center; FVector3f CenterLocal = ( Center - TotalBounds.Min ) / FVector3f( TotalBounds.Max - TotalBounds.Min ).GetMax(); uint32 Morton; Morton = FMath::MortonCode3( uint32( CenterLocal.X * 1023 ) ); Morton |= FMath::MortonCode3( uint32( CenterLocal.Y * 1023 ) ) << 1; Morton |= FMath::MortonCode3( uint32( CenterLocal.Z * 1023 ) ) << 2; SortKeys[ Index ] = Morton; Input[ Index ] = Index; } )
959 Вызывает RadixSort32( Output.GetData(), Input.GetData(), Input.Num(), [&]( int32 Index ) { return SortKeys[ Index ]; } )
965 Объявляет — TArrayView< int32 > MergeIndex( (int32*)SortKeys.GetData(), SortKeys.Num() );
967 Цикл с условием — while( Output.Num() > 1 )
969   Вызывает Swap( Input, Output )
970   Вызывает Output.Reset()
972   Объявляет — const int32 SearchRadius = 16;
973   Объявляет — uint32 PossibleMerges = 0;
976   Вызывает ParallelFor( TEXT("GroupVoxelClusters.LeastCostIndex.PF"), Input.Num(), 4096, [&]( int32 i ) { const FClusterGroup& Group0 = LevelGroups[ Input[i] ]; float LeastCost = MAX_flt; int32 LeastCostIndex = -1; int32 SearchMin = FMath::Max( i - SearchRadius, 0 ); int32 SearchMax = FMath::Min( i + SearchRadius + 1, Input.Num() ); for( int32 NeighborIndex = SearchMin; NeighborIndex < SearchMax; NeighborIndex++ ) { if( NeighborIndex == i ) continue; const FClusterGroup& Group1 = LevelGroups[ Input[ NeighborIndex ] ]; bool bTooSmall = Group0.Children.Num() < MinGroupSize || Group1.Children.Num() < MinGroupSize; bool bTooLarge = Group0.Children.Num() + Group1.Children.Num() > MaxGroupSize; if( bTooSmall && !bTooLarge ) { float Cost = ( Group0.Bounds + Group1.Bounds ).W; // TODO include difference in error if( Cost < LeastCost ) { LeastCost = Cost; LeastCostIndex = NeighborIndex; PossibleMerges = 1; } } } MergeIndex[i] = LeastCostIndex; } )
1015   Если ( PossibleMerges == 0 )
1017     Вызывает Swap( Input, Output )
1018     Выходит из ближайшего цикла или switch — break;
1022   Цикл — for( int32 i = 0; i < Input.Num(); i++ )
1024     Объявляет — int32 Merge1 = MergeIndex[i];
1025     Объявляет — int32 Merge0 = Merge1 >= 0 ? MergeIndex[ Merge1 ] : -1;
1026     Если ( i == Merge0 )
1029       Если ( i < Merge1 )
1032         Объявляет — FClusterGroup& Group0 = LevelGroups[ Input[i] ];
1033         Объявляет — FClusterGroup& Group1 = LevelGroups[ Input[ Merge1 ] ];
1035         Вызывает Group0.Children.Append( Group1.Children )
1036         Вызывает Group1.Children.Empty()
1038         Обновляет Group0.Bounds операцией += с Group1.Bounds
1040         Вызывает check( Group0.Children.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP_TARGET )
1042         Вызывает Output.Add( Input[i] )
1044       Иначе
1049     Иначе
1052       Вызывает Output.Add( Input[i] )
1058 Цикл — for( int32 i = GroupOffset; i < Groups.Num(); )
1060   Если ( Groups[i].Children.IsEmpty() )
1061     Вызывает Groups.RemoveAtSwap( i, EAllowShrinking::No )
1062   Иначе
1063     Операция — i++
```

<a id="sym-959105"></a>

## Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781002

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 892 · function

```
Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781002( FClusterRef A, FClusterRef B )
```

Лямбда AST · строки 892–897

```
891 Захват лямбды — [&]
893 Если ( !A.IsInstance() || !B.IsInstance() || A.InstanceIndex == B.InstanceIndex )
894   Возвращает A.GetCluster( *this ).GeneratingGroupIndex < B.GetCluster( *this ).GeneratingGroupIndex
895 Иначе
896   Возвращает A.InstanceIndex < B.InstanceIndex
```

<a id="sym-959106"></a>

## Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781102

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 947 · function

```
Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781102( int32 Index )
```

Лямбда AST · строки 947–957

```
946 Захват лямбды — [&]
948 Объявляет — FVector3f Center = LevelGroups[ Index ].Bounds.Center;
949 Объявляет — FVector3f CenterLocal = ( Center - TotalBounds.Min ) / FVector3f( TotalBounds.Max - TotalBounds.Min ).GetMax();
951 Объявляет — uint32 Morton;
952 Записывает в Morton значение FMath::MortonCode3( uint32( CenterLocal.X * 1023 ) )
953 Обновляет Morton операцией |= с FMath::MortonCode3( uint32( CenterLocal.Y * 1023 ) ) << 1
954 Обновляет Morton операцией |= с FMath::MortonCode3( uint32( CenterLocal.Z * 1023 ) ) << 2
955 Записывает в SortKeys[ Index ] значение Morton
956 Записывает в Input[ Index ] значение Index
```

<a id="sym-959107"></a>

## Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781202

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 961 · function

```
Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781202( int32 Index )
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [&]
962 Возвращает SortKeys[ Index ]
```

<a id="sym-959108"></a>

## Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781302

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 978 · function

```
Nanite::FClusterDAG::GroupVoxelClusters::__anonfacd03781302( int32 i )
```

Лямбда AST · строки 978–1013

```
977 Захват лямбды — [&]
979 Объявляет — const FClusterGroup& Group0 = LevelGroups[ Input[i] ];
981 Объявляет — float LeastCost = MAX_flt;
982 Объявляет — int32 LeastCostIndex = -1;
984 Объявляет — int32 SearchMin = FMath::Max( i - SearchRadius, 0 );
985 Объявляет — int32 SearchMax = FMath::Min( i + SearchRadius + 1, Input.Num() );
986 Цикл — for( int32 NeighborIndex = SearchMin; NeighborIndex < SearchMax; NeighborIndex++ )
988   Если ( NeighborIndex == i )
989     Переходит к следующей итерации — continue;
991   Объявляет — const FClusterGroup& Group1 = LevelGroups[ Input[ NeighborIndex ] ];
993   Объявляет — bool bTooSmall = Group0.Children.Num() < MinGroupSize || Group1.Children.Num() < MinGroupSize;
996   Объявляет — bool bTooLarge = Group0.Children.Num() + Group1.Children.Num() > MaxGroupSize;
998   Если ( bTooSmall && !bTooLarge )
1000     Объявляет — float Cost = ( Group0.Bounds + Group1.Bounds ).W;
1003     Если ( Cost < LeastCost )
1005       Записывает в LeastCost значение Cost
1006       Записывает в LeastCostIndex значение NeighborIndex
1007       Записывает в PossibleMerges значение 1
1012 Записывает в MergeIndex[i] значение LeastCostIndex
```

<a id="sym-959109"></a>

## Nanite::FClusterDAG::ReduceMesh

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1067 · function

```
void Nanite::FClusterDAG::ReduceMesh(uint32 MeshIndex)
```

AST с фрагментами · строки 1067–1304

```
1069 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::DAG.ReduceMesh)
1071 Если ( MeshInput[ MeshIndex ].IsEmpty() )
1072   Завершает вызов без значения
1074 Ветка препроцессора — #if RAY_TRACE_VOXELS
1075   Если ( Settings.ShapePreservation == ENaniteShapePreservation::Voxelize )
1076     Вызывает rtcCommitScene( RayTracingScene.Scene )
1079 Объявляет — std::atomic< int32 > NumClusters( Clusters.Num() );
1081 Объявляет — UE::Tasks::FCancellationToken* CancellationToken = UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken();
1082 Цикл с условием — while( true )
1084   Если (CancellationToken && CancellationToken->IsCanceled())
1086     Завершает вызов без значения
1089   Объявляет — TArrayView< FClusterRef > LevelClusters = MeshInput[ MeshIndex ];
1091   Объявляет — int32 ClusterOffset = Clusters.Num();
1092   Объявляет — int32 GroupOffset = Groups.Num();
1094   Объявляет — uint32 NumExternalEdges = 0;
1096   Объявляет — float MinError = +MAX_flt;
1097   Объявляет — float MaxError = -MAX_flt;
1098   Объявляет — float AvgError = 0.0f;
1100   Перебор — for( FClusterRef ClusterRef : LevelClusters )
1102     Объявляет — const FCluster& Cluster = ClusterRef.GetCluster( *this );
1104     Объявляет — FBounds3f Bounds = Cluster.Bounds;
1105     Объявляет — float LODError = Cluster.LODError;
1107     Если ( ClusterRef.IsInstance() )
1109       Объявляет — const FMatrix44f& Transform = ClusterRef.GetTransform( *this );
1110       Записывает в Bounds значение Bounds.TransformBy( Transform )
1111       Обновляет LODError операцией *= с Transform.GetScaleVector().GetMax()
1114     Обновляет NumExternalEdges операцией += с Cluster.NumExternalEdges
1115     Обновляет TotalBounds операцией += с Bounds
1117     Записывает в MinError значение FMath::Min( MinError, LODError )
1118     Записывает в MaxError значение FMath::Max( MaxError, LODError )
1119     Обновляет AvgError операцией += с LODError
1121   Обновляет AvgError операцией /= с (float)LevelClusters.Num()
1123   Вызывает UE_LOGF( LogStaticMesh, Verbose, "Num clusters %i. Error %.4f, %.4f, %.4f", LevelClusters.Num(), MinError, AvgError, MaxError )
1125   Объявляет — uint32 MaxClusterSize = FCluster::ClusterSize;
1126   Если ( LevelClusters.Num() == 1 )
1128     Объявляет — const FCluster& Cluster = LevelClusters[0].GetCluster( *this );
1130     Если ( Cluster.NumTris )
1131       Выходит из ближайшего цикла или switch — break;
1132     Иначе
1132       Если (Cluster.IsCurve())
1134         Записывает в MaxClusterSize значение FCluster::MaxNumSegmentPerCluster
1135         Выходит из ближайшего цикла или switch — break;
1137       Иначе
1137         Если ( Cluster.MaterialIndexes.Num() > 64 && Settings.ExtraVoxelLevels >= 1 )
1138           Записывает в MaxClusterSize значение 64
1139         Иначе
1139           Если ( Cluster.MaterialIndexes.Num() > 32 && Settings.ExtraVoxelLevels >= 2 )
1140             Записывает в MaxClusterSize значение 32
1141           Иначе
1142             Выходит из ближайшего цикла или switch — break;
1145   Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { if (CancellationToken && CancellationToken->IsCanceled()) {
1149   Завершает вызов без значения
1152 Вызывает check( ClusterOffset < NumClusters )
1155 Вызывает Clusters.SetNum( NumClusters, EAllowShrinking::No )
1157 Вызывает MeshInput[ MeshIndex ].Reset()
1158 Цикл — for( uint32 ClusterIndex = ClusterOffset; ClusterIndex < (uint32)Clusters.Num(); ClusterIndex++ )
1159   Вызывает MeshInput[ MeshIndex ].Add( FClusterRef( ClusterIndex ) )
```

<a id="sym-959110"></a>

## Nanite::FClusterDAG::ReduceMesh::__anonfacd03781402

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1178 · function

```
Nanite::FClusterDAG::ReduceMesh::__anonfacd03781402( FClusterRef ClusterRef )
```

Лямбда AST · строки 1178–1180

```
1177 Захват лямбды — [ this ]
1179 Возвращает ClusterRef.GetCluster( *this ).NumTris > 0
```

<a id="sym-959111"></a>

## Nanite::FClusterDAG::ReduceMesh::__anonfacd03781502

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1183 · function

```
Nanite::FClusterDAG::ReduceMesh::__anonfacd03781502( FClusterRef ClusterRef )
```

Лямбда AST · строки 1183–1185

```
1182 Захват лямбды — [ this ]
1184 Возвращает ClusterRef.GetCluster( *this ).NumCurves > 0
```

<a id="sym-959112"></a>

## Nanite::FClusterDAG::ReduceMesh::__anonfacd03781602

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1226 · function

```
Nanite::FClusterDAG::ReduceMesh::__anonfacd03781602( int32 i )
```

Лямбда AST · строки 1226–1235

```
1225 Захват лямбды — [&]
1227 Если (CancellationToken && CancellationToken->IsCanceled())
1229   Завершает вызов без значения
1232 Объявляет — uint32 MaxParents = GetMaxParents( LevelGroups[i], *this, MaxClusterSize );
1234 Вызывает ReduceGroup( NumClusters, MaxClusterSize, MaxParents, GroupOffset + i, MeshIndex )
```

<a id="sym-959113"></a>

## Nanite::FClusterDAG::ReduceMesh::__anonfacd03781702

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1254 · function

```
Nanite::FClusterDAG::ReduceMesh::__anonfacd03781702( const FCluster& A, const FCluster& B )
```

Лямбда AST · строки 1254–1256

```
1253 Захват лямбды — [&]
1255 Возвращает A.GUID < B.GUID
```

<a id="sym-959114"></a>

## Nanite::SplitCluster

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1307 · function

```
bool Nanite::SplitCluster(FCluster & Merged,TArray<FCluster> & Clusters,std::atomic<int32> & NumClusters,uint32 MaxClusterSize,uint32 & NumParents,uint32 & ParentStart,uint32 & ParentEnd,FPartitionFunc && PartitionFunc)
```

AST · строки 1307–1376

```
1309 Объявляет — const bool bIsSingleCluster = Merged.IsCurve() ? Merged.Verts.Num() <= MaxClusterSize : Merged.MaterialIndexes.Num() <= (int32)MaxClusterSize;
1310 Если (bIsSingleCluster)
1312   Записывает в ParentEnd значение ( NumClusters += 1 )
1313   Записывает в ParentStart значение ParentEnd - 1
1315   Записывает в Clusters[ ParentStart ] значение Merged
1316   Вызывает Clusters[ ParentStart ].Bound()
1317   Возвращает true
1319 Иначе
1319   Если ( NumParents > 1 )
1322     Если (Merged.NumCurves)
1324       Объявляет — TArray<uint32> ClusteredCurveIndices;
1325       Объявляет — TArray<FRange> ClusteredCurveRanges;
1326       Объявляет — TArrayView<const FCurveIndex> CurveIndexesView(Merged.CurveIndexes.GetData(), Merged.NumCurves);
1327       Вызывает ClusterizeCurves(Merged.Verts, CurveIndexesView, ClusteredCurveIndices, ClusteredCurveRanges, NumParents)
1329       Если (ClusteredCurveRanges.Num() <= (int32)NumParents)
1331         Записывает в NumParents значение ClusteredCurveRanges.Num()
1332         Записывает в ParentEnd значение ( NumClusters += NumParents )
1333         Записывает в ParentStart значение ParentEnd - NumParents
1335         Объявляет — const FAdjacency DummyAdjacency(0u);
1336         Объявляет — const TArrayView<const uint32> DummySortedTo;
1338         Объявляет — int32 Parent = ParentStart;
1339         Перебор — for( auto& Range : ClusteredCurveRanges )
1341           Записывает в Clusters[ Parent ] значение FCluster( Merged, Range.Begin, Range.End, ClusteredCurveIndices, DummySortedTo, DummyAdjacency)
1342           Операция — Parent++
1345         Возвращает true
1349     Иначе
1351       Вызывает check( MaxClusterSize == FCluster::ClusterSize )
1353       Объявляет — FAdjacency Adjacency = Merged.BuildAdjacency();
1354       Объявляет — FPartitioner Partitioner( Merged.MaterialIndexes.Num(), MaxClusterSize - 4, MaxClusterSize );
1355       Вызывает PartitionFunc( Partitioner, Adjacency )
1357       Если ( Partitioner.Ranges.Num() <= (int32)NumParents )
1359         Записывает в NumParents значение Partitioner.Ranges.Num()
1360         Записывает в ParentEnd значение ( NumClusters += NumParents )
1361         Записывает в ParentStart значение ParentEnd - NumParents
1363         Объявляет — int32 Parent = ParentStart;
1364         Перебор — for( auto& Range : Partitioner.Ranges )
1366           Записывает в Clusters[ Parent ] значение FCluster( Merged, Range.Begin, Range.End, Partitioner.Indexes, Partitioner.SortedTo, Adjacency )
1367           Операция — Parent++
1370         Возвращает true
1375 Возвращает false
```

<a id="sym-959115"></a>

## Nanite::FClusterDAG::ReduceGroup

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1378 · function

```
void Nanite::FClusterDAG::ReduceGroup(std::atomic<int32> & NumClusters,uint32 MaxClusterSize,uint32 NumParents,int32 GroupIndex,uint32 MeshIndex)
```

AST · строки 1378–1605

```
1380 Объявляет — FClusterGroup& Group = Groups[ GroupIndex ];
1382 Вызывает check( Group.Children.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP_TARGET )
1384 Объявляет — bool bAnyTriangles = false;
1385 Объявляет — bool bAllTriangles = true;
1387 Объявляет — bool bAnyCurves = false;
1388 Объявляет — bool bAllCurves = true;
1390 Объявляет — uint32 GroupNumVerts = 0;
1391 Объявляет — uint32 GroupNumCurves = 0;
1392 Объявляет — float GroupArea = 0.0f;
1394 Объявляет — TArray< FSphere3f, TInlineAllocator< MaxGroupSize > > Children_Bounds;
1395 Объявляет — TArray< FSphere3f, TInlineAllocator< MaxGroupSize > > Children_LODBounds;
1397 Перебор — for( FClusterRef Child : Group.Children )
1399   Объявляет — FCluster& Cluster = Child.GetCluster( *this );
1401   Обновляет GroupNumVerts операцией += с Cluster.Verts.Num()
1402   Обновляет GroupNumCurves операцией += с Cluster.CurveIndexes.Num()
1404   Записывает в bAnyTriangles значение bAnyTriangles || Cluster.NumTris > 0
1405   Записывает в bAllTriangles значение bAllTriangles && Cluster.NumTris > 0
1407   Записывает в bAnyCurves значение bAnyCurves || Cluster.NumCurves > 0
1408   Записывает в bAllCurves значение bAllCurves && Cluster.NumCurves > 0
1410   Объявляет — bool bLeaf = Cluster.EdgeLength < 0.0f;
1412   Объявляет — FSphere3f SphereBounds = Cluster.SphereBounds;
1413   Объявляет — FSphere3f LODBounds = Cluster.LODBounds;
1414   Объявляет — float LODError = Cluster.LODError;
1416   Если ( Child.IsInstance() )
1418     Объявляет — const FMatrix44f& Transform = Child.GetTransform( *this );
1420     Записывает в SphereBounds.Center значение Transform.TransformPosition( SphereBounds.Center )
1421     Записывает в LODBounds.Center значение Transform.TransformPosition( LODBounds.Center )
1423     Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
1424     Обновляет SphereBounds.W операцией *= с MaxScale
1425     Обновляет LODBounds.W операцией *= с MaxScale
1426     Обновляет LODError операцией *= с MaxScale
1428     Обновляет GroupArea операцией += с Cluster.SurfaceArea * FMath::Square( MaxScale )
1430   Иначе
1433     Записывает в Cluster.GroupIndex значение GroupIndex
1435     Обновляет GroupArea операцией += с Cluster.SurfaceArea
1439   Вызывает Children_Bounds.Add( SphereBounds )
1440   Вызывает Children_LODBounds.Add( LODBounds )
1441   Записывает в Group.ParentLODError значение FMath::Max( Group.ParentLODError, LODError )
1442   Записывает в Group.MipLevel значение FMath::Max( Group.MipLevel, Cluster.MipLevel )
1445 Записывает в Group.Bounds значение FSphere3f( Children_Bounds.GetData(), Children_Bounds.Num() )
1446 Записывает в Group.LODBounds значение FSphere3f( Children_LODBounds.GetData(), Children_LODBounds.Num() )
1447 Записывает в Group.MeshIndex значение MeshIndex
1449 Объявляет — uint32 ParentStart = 0;
1450 Объявляет — uint32 ParentEnd = 0;
1452 Объявляет — FCluster Merged;
1453 Объявляет — float SimplifyError = MAX_flt;
1455 Объявляет — bool bVoxels = false;
1456 Записывает в bVoxels значение (!bAllTriangles && !bAllCurves) || Settings.ShapePreservation == ENaniteShapePreservation::Voxelize
1459 Вызывает check (!bAnyTriangles || !bAnyCurves)
1460 Вызывает check (!bAnyCurves || (bAnyCurves && !bVoxels))
1462 Если (bAllCurves)
1464   Записывает в MaxClusterSize значение FCluster::MaxNumSegmentPerCluster
1467 Объявляет — uint32 TargetClusterSize = MaxClusterSize - 2;
1468 Если ( bAllTriangles )
1470   Объявляет — uint32 TargetNumTris = NumParents * TargetClusterSize;
1472   Если ( !bVoxels || Settings.VoxelLevel == 0 || Settings.VoxelLevel > Group.MipLevel + 1 )
1476     Записывает в Merged значение FCluster( *this, Group.Children )
1477     Записывает в SimplifyError значение Merged.SimplifyTriangles( *this, TargetNumTris )
1481 Если (bAllCurves)
1483   Записывает в Merged значение FCluster( *this, Group.Children )
1484   Объявляет — uint32 TargetNumCurves,TargetNumSegments;
1485   Вызывает GetClusterCurveTargetMetric(Merged, NumParents, TargetClusterSize, TargetNumCurves, TargetNumSegments)
1486   Записывает в SimplifyError значение Merged.SimplifyCurves( *this, TargetNumCurves, TargetNumSegments)
1489 Если ( bVoxels )
1491   Объявляет — int32 TargetNumBricks = NumParents * MaxClusterSize;
1493   Объявляет — uint32 TargetNumVoxels = FMath::Max( 1u, ( GroupNumVerts * 3 ) / 4 );
1495   Объявляет — float VoxelSize = FMath::Sqrt( GroupArea / float(TargetNumVoxels) );
1496   Обновляет VoxelSize операцией *= с 0.75f
1498   Записывает в VoxelSize значение FMath::Max( VoxelSize, Group.ParentLODError )
1500   Ветка препроцессора — #if 0
1503     Объявляет — FFloat32 VoxelSizeF( VoxelSize * UE_SQRT_2 );
1504     Записывает в VoxelSizeF.Components.Mantissa значение 0
1505     Записывает в VoxelSize значение VoxelSizeF.FloatValue
1508   Вызывает check( VoxelSize > 0.0f )
1509   Вызывает check( FMath::IsFinite( VoxelSize ) )
1511   Объявляет — float EstimatedVoxelSize = VoxelSize;
1513   Цикл с условием — while( VoxelSize < SimplifyError )
1515     Объявляет — FCluster Voxelized;
1516     Вызывает Voxelized.Voxelize( *this, Group.Children, VoxelSize )
1518     Если ( Voxelized.Verts.Num() <= TargetNumVoxels && Voxelized.Bricks.Num() <= TargetNumBricks )
1521       Объявляет — bool bSplitSuccess = SplitCluster< FBVHCluster >( Voxelized, Clusters, NumClusters, MaxClusterSize, NumParents, ParentStart, ParentEnd, [ &Voxelized ]( FBVHCluster& Partitioner, FAdjacency& Adjacency ) { Partitioner.Build( [ &Voxelized ]( uint32 VertIndex ) { FBounds3f Bounds; Bounds = FVector3f( Voxelized.Bricks[ VertIndex ].Position ); return Bounds; } ); } );
1534       Ветка препроцессора — #if RAY_TRACE_VOXELS
1535         Вызывает Clusters[ ParentStart ].ExtraVoxels.Append( Voxelized.ExtraVoxels )
1538       Вызывает check( bSplitSuccess )
1539       Выходит из ближайшего цикла или switch — break;
1542     Обновляет VoxelSize операцией *= с 1.1f
1543     Вызывает check( FMath::IsFinite( VoxelSize ) )
1546   Если ( VoxelSize < SimplifyError )
1547     Записывает в SimplifyError значение VoxelSize
1548   Иначе
1549     Записывает в bVoxels значение false
1552 Если ( !bVoxels)
1554   Вызывает check(bAllTriangles || bAllCurves)
1556   Цикл с условием — while(1)
1558     Объявляет — bool bSplitSuccess = SplitCluster< FGraphPartitioner >( Merged, Clusters, NumClusters, MaxClusterSize, NumParents, ParentStart, ParentEnd, [ &Merged ]( FGraphPartitioner& Partitioner, FAdjacency& Adjacency ) { Merged.Split( Partitioner, Adjacency ); } );
1564     Если ( bSplitSuccess )
1565       Выходит из ближайшего цикла или switch — break;
1567     Обновляет TargetClusterSize операцией -= с 2
1568     Если ( TargetClusterSize <= MaxClusterSize / 2 )
1569       Выходит из ближайшего цикла или switch — break;
1572     Записывает в Merged значение FCluster( *this, Group.Children )
1573     Если (bAllCurves)
1575       Объявляет — uint32 TargetNumCurves, TargetNumSegments;
1576       Вызывает GetClusterCurveTargetMetric(Merged, NumParents, TargetClusterSize, TargetNumCurves, TargetNumSegments)
1577       Записывает в SimplifyError значение Merged.SimplifyCurves( *this, TargetNumCurves, TargetNumSegments)
1579     Иначе
1579       Если (bAllTriangles)
1581         Объявляет — uint32 TargetNumTris = NumParents * TargetClusterSize;
1582         Записывает в SimplifyError значение Merged.SimplifyTriangles( *this, TargetNumTris )
1587 Записывает в Group.ParentLODError значение FMath::Max( Group.ParentLODError, SimplifyError )
1590 Цикл — for( uint32 Parent = ParentStart; Parent < ParentEnd; Parent++ )
1592   Записывает в Clusters[ Parent ].LODBounds значение Group.LODBounds
1593   Записывает в Clusters[ Parent ].LODError значение Group.ParentLODError
1594   Записывает в Clusters[ Parent ].GeneratingGroupIndex значение GroupIndex
1597 Перебор — for( FClusterRef Child : Group.Children )
1599   Если ( Child.IsInstance() )
1601     Записывает в AssemblyInstanceData[ Child.InstanceIndex ].LODBounds значение Group.LODBounds
1602     Записывает в AssemblyInstanceData[ Child.InstanceIndex ].ParentLODError значение Group.ParentLODError
```

<a id="sym-959116"></a>

## Nanite::FClusterDAG::ReduceGroup::__anonfacd03781802

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1523 · function

```
Nanite::FClusterDAG::ReduceGroup::__anonfacd03781802( FBVHCluster& Partitioner, FAdjacency& Adjacency )
```

Лямбда AST · строки 1523–1531

```
1522 Захват лямбды — [ &Voxelized ]
1524 Вызывает Partitioner.Build( [ &Voxelized ]( uint32 VertIndex ) { FBounds3f Bounds; Bounds = FVector3f( Voxelized.Bricks[ VertIndex ].Position ); return Bounds; } )
```

<a id="sym-959117"></a>

## Nanite::FClusterDAG::ReduceGroup::__anonfacd03781802::__anonfacd03781902

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1526 · function

```
Nanite::FClusterDAG::ReduceGroup::__anonfacd03781802::__anonfacd03781902( uint32 VertIndex )
```

Лямбда AST · строки 1526–1530

```
1525 Захват лямбды — [ &Voxelized ]
1527 Объявляет — FBounds3f Bounds;
1528 Записывает в Bounds значение FVector3f( Voxelized.Bricks[ VertIndex ].Position )
1529 Возвращает Bounds
```

<a id="sym-959118"></a>

## Nanite::FClusterDAG::ReduceGroup::__anonfacd03781a02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1560 · function

```
Nanite::FClusterDAG::ReduceGroup::__anonfacd03781a02( FGraphPartitioner& Partitioner, FAdjacency& Adjacency )
```

Лямбда AST · строки 1560–1562

```
1559 Захват лямбды — [ &Merged ]
1561 Вызывает Merged.Split( Partitioner, Adjacency )
```

<a id="sym-959119"></a>

## Nanite::FClusterDAG::FindCut

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1607 · function

```
void Nanite::FClusterDAG::FindCut(TArray<FClusterRef> & SelectedClusters,TSet<uint32> & SelectedGroups,uint32 TargetNumTris,float TargetError,uint32 TargetOvershoot) const
```

AST · строки 1607–1745

```
1618 Объявляет — TSet< uint64 > SelectedGroups2;
1620 Объявляет — bool bHitTargetBefore = false;
1621 Объявляет — uint32 NumTris = 0;
1622 Объявляет — float MinError = 0.0f;
1624 Объявляет — const FClusterGroup& RootGroup = Groups.Last();
1625 Вызывает SelectedGroups.Add( Groups.Num() - 1 )
1627 Перебор — for( FClusterRef Child : RootGroup.Children )
1629   Вызывает SelectedClusters.Add(Child)
1631   Объявляет — const FCluster& RootCluster = Child.GetCluster( *this );
1633   Объявляет — float RootLODError = RootCluster.LODError;
1635   Если (Child.IsInstance())
1637     Объявляет — const FMatrix44f& Transform = Child.GetTransform(*this);
1638     Обновляет RootLODError операцией *= с Transform.GetScaleVector().GetMax()
1641     Вызывает SelectedGroups.FindOrAdd( RootCluster.GroupIndex )
1644   Обновляет NumTris операцией += с RootCluster.NumTris
1645   Записывает в MinError значение RootLODError
1648 Объявляет — auto LargestError = [ this ]( FClusterRef A, FClusterRef B ) { const FCluster& ClusterA = A.GetCluster( *this ); const FCluster& ClusterB = B.GetCluster( *this ); float LODErrorA = ClusterA.LODError; if (A.IsInstance()) { const FMatrix44f& Transform = A.GetTransform(*this); LODErrorA *= Transform.GetScaleVector().GetMax(); } float LODErrorB = ClusterB.LODError; if (B.IsInstance()) { const FMatrix44f& Transform = B.GetTransform(*this); LODErrorB *= Transform.GetScaleVector().GetMax(); } return LODErrorA > LODErrorB; };
1672 Цикл с условием — while( true )
1675   Объявляет — const FClusterRef ClusterRef = SelectedClusters.HeapTop();
1676   Объявляет — const FCluster& Cluster = ClusterRef.GetCluster( *this );
1678   Если ( Cluster.MipLevel == 0 )
1679     Выходит из ближайшего цикла или switch — break;
1680   Если ( Cluster.GeneratingGroupIndex == MAX_uint32 )
1681     Выходит из ближайшего цикла или switch — break;
1683   Объявляет — bool bHitTarget = NumTris > TargetNumTris || MinError < TargetError;
1686   Если ( TargetOvershoot > 0 && bHitTarget && !bHitTargetBefore )
1688     Записывает в TargetNumTris значение NumTris + TargetOvershoot
1689     Записывает в bHitTarget значение false
1690     Записывает в bHitTargetBefore значение true
1693   Объявляет — float LODError = Cluster.LODError;
1695   Если (ClusterRef.IsInstance())
1697     Объявляет — const FMatrix44f& Transform = ClusterRef.GetTransform(*this);
1698     Обновляет LODError операцией *= с Transform.GetScaleVector().GetMax()
1701   Если ( bHitTarget && LODError < MinError )
1702     Выходит из ближайшего цикла или switch — break;
1704   Вызывает SelectedClusters.HeapPopDiscard( LargestError, EAllowShrinking::No )
1705   Обновляет NumTris операцией -= с Cluster.NumTris
1707   Вызывает check(LODError <= MinError )
1708   Записывает в MinError значение LODError
1710   Объявляет — bool bAlreadyAdded = false;
1711   Вызывает SelectedGroups.FindOrAdd( Cluster.GeneratingGroupIndex )
1712   Вызывает SelectedGroups2.FindOrAdd( uint64(Cluster.GeneratingGroupIndex) << 32 | ClusterRef.InstanceIndex, &bAlreadyAdded )
1714   Если ( !bAlreadyAdded )
1716     Перебор — for( FClusterRef Child : Groups[ Cluster.GeneratingGroupIndex ].Children )
1718       Объявляет — const FCluster& ChildCluster = Child.GetCluster( *this );
1720       Объявляет — float ChildLODError = ChildCluster.LODError;
1722       Если (!Child.IsInstance())
1725         Записывает в Child значение FClusterRef( ClusterRef.InstanceIndex, Child.ClusterIndex )
1728       Если (Child.IsInstance())
1730         Объявляет — const FMatrix44f& Transform = Child.GetTransform(*this);
1731         Обновляет ChildLODError операцией *= с Transform.GetScaleVector().GetMax()
1735         Вызывает SelectedGroups.FindOrAdd( ChildCluster.GroupIndex )
1738       Вызывает check( ChildCluster.MipLevel < Cluster.MipLevel )
1739       Вызывает check( ChildLODError <= MinError )
1740       Вызывает SelectedClusters.HeapPush( Child, LargestError )
1741       Обновляет NumTris операцией += с ChildCluster.NumTris
```

<a id="sym-959120"></a>

## Nanite::FClusterDAG::FindCut::__anonfacd03781b02

Source/Developer/NaniteBuilder/Private/ClusterDAG.cpp, строка 1649 · function

```
Nanite::FClusterDAG::FindCut::__anonfacd03781b02( FClusterRef A, FClusterRef B )
```

Лямбда AST · строки 1649–1670

```
1648 Захват лямбды — [ this ]
1650 Объявляет — const FCluster& ClusterA = A.GetCluster( *this );
1651 Объявляет — const FCluster& ClusterB = B.GetCluster( *this );
1653 Объявляет — float LODErrorA = ClusterA.LODError;
1655 Если (A.IsInstance())
1657   Объявляет — const FMatrix44f& Transform = A.GetTransform(*this);
1658   Обновляет LODErrorA операцией *= с Transform.GetScaleVector().GetMax()
1661 Объявляет — float LODErrorB = ClusterB.LODError;
1663 Если (B.IsInstance())
1665   Объявляет — const FMatrix44f& Transform = B.GetTransform(*this);
1666   Обновляет LODErrorB операцией *= с Transform.GetScaleVector().GetMax()
1669 Возвращает LODErrorA > LODErrorB
```

<a id="sym-959121"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 29 · prototype

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArrayView<const FCurveIndex> & CurveIndexes)
```

[Разбор связанной реализации](symbols-0960.md#sym-959084)

<a id="sym-959122"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 30 · prototype

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArray<int32> & CurveIndices,const TArrayView<const FCurveIndex> & CurvePointRanges)
```

[Разбор связанной реализации](symbols-0960.md#sym-959085)

<a id="sym-959123"></a>

## Nanite::GetClusterCurveStats

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 31 · prototype

```
FClusterCurveStats Nanite::GetClusterCurveStats(const TArrayView<const FCurveIndex> & InCurveIndexes,const TArrayView<const uint32> & SortedCurveIndexes,uint32 Begin,uint32 End)
```

[Разбор связанной реализации](symbols-0960.md#sym-959086)

<a id="sym-959124"></a>

## Nanite::FClusterDAG::FClusterDAG

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 68 · function

```
Nanite::FClusterDAG::FClusterDAG()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-959125"></a>

## Nanite::FClusterDAG::AddMesh

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 70 · prototype

```
void Nanite::FClusterDAG::AddMesh(const FConstMeshBuildVertexView & Verts,TArrayView<const uint32> Indexes,TArrayView<const int32> MaterialIndexes,const FBounds3f & VertexBounds,const FVertexFormat & VertexFormat)
```

[Разбор связанной реализации](symbols-0960.md#sym-959074)

<a id="sym-959126"></a>

## Nanite::FClusterDAG::AddCurves

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 77 · prototype

```
void Nanite::FClusterDAG::AddCurves(const FConstMeshBuildVertexView & Verts,TArrayView<const FCurveIndex> CurveIndexes,TArrayView<const int32> MaterialIndexes,const FBounds3f & VertexBounds,const FVertexFormat & VertexFormat)
```

[Разбор связанной реализации](symbols-0960.md#sym-959094)

<a id="sym-959127"></a>

## Nanite::FClusterDAG::AddEmptyMesh

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 84 · function

```
void Nanite::FClusterDAG::AddEmptyMesh()
```

Передаёт управление MeshInput.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает MeshInput.AddDefaulted()
```

<a id="sym-959128"></a>

## Nanite::FClusterDAG::ReduceMesh

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 86 · prototype

```
void Nanite::FClusterDAG::ReduceMesh(uint32 MeshIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959109)

<a id="sym-959129"></a>

## Nanite::FClusterDAG::FindCut

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 88 · prototype

```
void Nanite::FClusterDAG::FindCut(TArray<FClusterRef> & SelectedClusters,TSet<uint32> & SelectedGroups,uint32 TargetNumTris,float TargetError,uint32 TargetOvershoot) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959119)

<a id="sym-959130"></a>

## Nanite::FClusterDAG::FindAdjacentClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 136 · prototype

```
uint32 Nanite::FClusterDAG::FindAdjacentClusters(TArray<TMap<uint32,uint32>> & OutAdjacency,TArrayView<const FClusterRef> LevelClusters,uint32 NumExternalEdges)
```

[Разбор связанной реализации](symbols-0960.md#sym-959096)

<a id="sym-959131"></a>

## Nanite::FClusterDAG::GroupTriangleClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 137 · prototype

```
void Nanite::FClusterDAG::GroupTriangleClusters(TArrayView<const FClusterRef> LevelClusters,uint32 NumExternalEdges)
```

[Разбор связанной реализации](symbols-0960.md#sym-959101)

<a id="sym-959132"></a>

## Nanite::FClusterDAG::GroupVoxelClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 138 · prototype

```
void Nanite::FClusterDAG::GroupVoxelClusters(TArrayView<const FClusterRef> LevelClusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959104)

<a id="sym-959133"></a>

## Nanite::FClusterDAG::GroupCurveClusters

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 139 · prototype

```
void Nanite::FClusterDAG::GroupCurveClusters(TArrayView<const FClusterRef> LevelClusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959103)

<a id="sym-959134"></a>

## Nanite::FClusterDAG::ReduceGroup

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 142 · prototype

```
void Nanite::FClusterDAG::ReduceGroup(std::atomic<int32> & NumClusters,uint32 MaxClusterSize,uint32 NumParents,int32 GroupIndex,uint32 MeshIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959115)

<a id="sym-959135"></a>

## Nanite::FClusterRef::GetCluster

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 150 · function

```
FCluster & Nanite::FClusterRef::GetCluster(FClusterDAG & DAG) const
```

Границы Ctags · строки 150–153

```
152 Возвращает DAG.Clusters[ ClusterIndex ]
```

<a id="sym-959136"></a>

## Nanite::FClusterRef::GetCluster

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 155 · function

```
const FCluster & Nanite::FClusterRef::GetCluster(const FClusterDAG & DAG) const
```

Границы Ctags · строки 155–158

```
157 Возвращает DAG.Clusters[ ClusterIndex ]
```

<a id="sym-959137"></a>

## Nanite::FClusterRef::GetTransform

Source/Developer/NaniteBuilder/Private/ClusterDAG.h, строка 160 · function

```
const FMatrix44f & Nanite::FClusterRef::GetTransform(const FClusterDAG & DAG) const
```

Границы Ctags · строки 160–163

```
162 Возвращает DAG.AssemblyInstanceData[ InstanceIndex ].Transform
```

<a id="sym-959138"></a>

## Nanite::FPageGPUHeader::SetNumClusters

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 37 · function

```
void Nanite::FPageGPUHeader::SetNumClusters(uint32 N)
```

Передаёт управление SetBits с аргументами NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 16, 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает SetBits(NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 16, 0)
```

<a id="sym-959139"></a>

## Nanite::FPageGPUHeader::SetMaxClusterBoneInfluences

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 38 · function

```
void Nanite::FPageGPUHeader::SetMaxClusterBoneInfluences(uint32 N)
```

Передаёт управление SetBits с аргументами NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 8, 16. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает SetBits(NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 8, 16)
```

<a id="sym-959140"></a>

## Nanite::FPageGPUHeader::SetMaxVoxelBoneInfluences

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 39 · function

```
void Nanite::FPageGPUHeader::SetMaxVoxelBoneInfluences(uint32 N)
```

Передаёт управление SetBits с аргументами NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 8, 24. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает SetBits(NumClusters_MaxClusterBoneInfluences_MaxVoxelBoneInfluences, N, 8, 24)
```

<a id="sym-959141"></a>

## Nanite::PackUVHeader

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 65 · function

```
void Nanite::PackUVHeader(FPackedUVHeader & PackedUVHeader,const FUVInfo & UVInfo)
```

AST · строки 65–72

```
67 Вызывает check(UVInfo.NumBits.X <= NANITE_UV_FLOAT_MAX_BITS && UVInfo.NumBits.Y <= NANITE_UV_FLOAT_MAX_BITS)
68 Вызывает check(UVInfo.Min.X < (1u << NANITE_UV_FLOAT_MAX_BITS) && UVInfo.Min.Y < (1u << NANITE_UV_FLOAT_MAX_BITS))
70 Записывает в PackedUVHeader.Data.X значение (UVInfo.Min.X << 5) | UVInfo.NumBits.X
71 Записывает в PackedUVHeader.Data.Y значение (UVInfo.Min.Y << 5) | UVInfo.NumBits.Y
```

<a id="sym-959142"></a>

## Nanite::BlockBounds

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 75 · function

```
void Nanite::BlockBounds(uint64 BlockBits,FIntVector3 & OutMin,FIntVector3 & OutMax)
```

AST · строки 75–98

```
77 Вызывает check(BlockBits != 0)
78 Записывает в OutMin.Z значение (uint32)FMath::CountTrailingZeros64( BlockBits ) >> 4
79 Записывает в OutMax.Z значение 4u - ( (uint32)FMath::CountLeadingZeros64( BlockBits ) >> 4 )
81 Объявляет — uint32 Bits = uint32( BlockBits ) | uint32( BlockBits >> 32 );
82 Записывает в Bits значение (Bits | (Bits << 16))
83 Записывает в OutMin.Y значение (uint32)FMath::CountTrailingZeros( Bits >> 16 ) >> 2
84 Записывает в OutMax.Y значение 4u - ( (uint32)FMath::CountLeadingZeros( Bits ) >> 2 )
86 Записывает в Bits значение (Bits | (Bits << 8))
87 Записывает в Bits значение (Bits | (Bits << 4))
88 Записывает в OutMin.X значение (uint32)FMath::CountTrailingZeros( Bits >> 28 )
89 Записывает в OutMax.X значение 4u - (uint32)FMath::CountLeadingZeros( Bits )
91 Вызывает check( OutMin.X >= 0 && OutMin.X <= 3 )
92 Вызывает check( OutMin.Y >= 0 && OutMin.Y <= 3 )
93 Вызывает check( OutMin.Z >= 0 && OutMin.Z <= 3 )
95 Вызывает check( OutMax.X >= 1 && OutMax.X <= 4 )
96 Вызывает check( OutMax.Y >= 1 && OutMax.Y <= 4 )
97 Вызывает check( OutMax.Z >= 1 && OutMax.Z <= 4 )
```

<a id="sym-959143"></a>

## Nanite::PackBrick

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 100 · function

```
void Nanite::PackBrick(FPackedBrick & PackedBrick,const FCluster::FBrick & Brick,uint32 BoneIndex)
```

AST · строки 100–124

```
102 Записывает в PackedBrick значение {}
103 Записывает в PackedBrick.VoxelMask[0] значение ReverseBits( uint32( Brick.VoxelMask >> 32 ) )
104 Записывает в PackedBrick.VoxelMask[1] значение ReverseBits( uint32( Brick.VoxelMask ) )
106 Объявляет — const int PosBits = 19;
107 Объявляет — const int PosMask = (1 << PosBits) - 1;
108 Объявляет — const int PosMin = -( 1 << ( PosBits - 1 ) );
109 Объявляет — const int PosMax = ( 1 << ( PosBits - 1 ) ) - 1;
110 Вызывает check( Brick.Position.X >= PosMin && Brick.Position.X <= PosMax )
111 Вызывает check( Brick.Position.Y >= PosMin && Brick.Position.Y <= PosMax )
112 Вызывает check( Brick.Position.Z >= PosMin && Brick.Position.Z <= PosMax )
114 Объявляет — FIntVector3 BlockMin, BlockMax;
115 Вызывает BlockBounds( Brick.VoxelMask, BlockMin, BlockMax )
117 Записывает в PackedBrick.PositionAndBrickMax[0] значение ( BlockMax.X - 1 ) | ( ( BlockMax.Y - 1 ) << 2 ) | ( ( BlockMax.Z - 1 ) << 4 ) | ( ( Brick.Position.X & PosMask ) << 6 ) | ( ( Brick.Position.Y & PosMask ) << 25 )
119 Записывает в PackedBrick.PositionAndBrickMax[1] значение ( ( Brick.Position.Y & PosMask ) >> 7 ) | ( ( Brick.Position.Z & PosMask ) << 12 )
121 Вызывает check(Brick.VertOffset < 0x10000u)
122 Вызывает check(BoneIndex < 0x10000u)
123 Записывает в PackedBrick.VertOffset_BoneIndex значение Brick.VertOffset | (BoneIndex << 16)
```

<a id="sym-959144"></a>

## Nanite::PackCluster

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 127 · function

```
void Nanite::PackCluster(FPackedCluster & OutCluster,const FCluster & InCluster,const FEncodingInfo & EncodingInfo,bool bHasTangents,bool bHasCurveRadius,uint32 NumTexCoords)
```

AST · строки 127–202

```
129 Вызывает FMemory::Memzero(OutCluster)
132 Вызывает OutCluster.SetNumVerts(InCluster.Verts.Num())
133 Вызывает OutCluster.SetPositionOffset(0)
134 Вызывает OutCluster.SetNumTris(InCluster.NumTris)
135 Вызывает OutCluster.SetIndexOffset(0)
136 Записывает в OutCluster.ColorMin значение EncodingInfo.ColorMin.X | (EncodingInfo.ColorMin.Y << 8) | (EncodingInfo.ColorMin.Z << 16) | (EncodingInfo.ColorMin.W << 24)
137 Вызывает OutCluster.SetColorBitsR(EncodingInfo.ColorBits.X)
138 Вызывает OutCluster.SetColorBitsG(EncodingInfo.ColorBits.Y)
139 Вызывает OutCluster.SetColorBitsB(EncodingInfo.ColorBits.Z)
140 Вызывает OutCluster.SetColorBitsA(EncodingInfo.ColorBits.W)
141 Вызывает OutCluster.SetGroupIndex(InCluster.GroupIndex)
144 Записывает в OutCluster.PosStart значение InCluster.QuantizedPosStart
145 Вызывает OutCluster.SetBitsPerIndex(EncodingInfo.BitsPerIndex)
146 Вызывает OutCluster.SetPosPrecision(InCluster.QuantizedPosPrecision)
147 Вызывает OutCluster.SetPosBitsX(InCluster.QuantizedPosBits.X)
148 Вызывает OutCluster.SetPosBitsY(InCluster.QuantizedPosBits.Y)
149 Вызывает OutCluster.SetPosBitsZ(InCluster.QuantizedPosBits.Z)
152 Записывает в OutCluster.LODBounds значение InCluster.LODBounds
155 Записывает в OutCluster.BoxBoundsCenter значение (InCluster.Bounds.Min + InCluster.Bounds.Max) * 0.5f
156 Записывает в OutCluster.LODErrorAndEdgeLength значение FFloat16(InCluster.LODError).Encoded | (FFloat16(InCluster.EdgeLength).Encoded << 16)
159 Записывает в OutCluster.BoxBoundsExtent значение (InCluster.Bounds.Max - InCluster.Bounds.Min) * 0.5f
160 Вызывает OutCluster.SetFlags(NANITE_CLUSTER_FLAG_STREAMING_LEAF | NANITE_CLUSTER_FLAG_ROOT_LEAF)
161 Вызывает OutCluster.SetNumClusterBoneInfluences(InCluster.IsVoxel() ? EncodingInfo.BoneInfluence.VoxelBoneInfluences.Num() : EncodingInfo.BoneInfluence.ClusterBoneInfluences.Num())
165 Вызывает check(NumTexCoords <= NANITE_MAX_UVS)
166 Операция — static_assert(NANITE_MAX_UVS <= 4, "UV_Prev encoding only supports up to 4 channels");
168 Объявляет — uint32 UVBitOffsets = 0;
169 Объявляет — uint32 BitOffset = 0;
170 Цикл — for (uint32 i = 0; i < NumTexCoords; i++)
172   Вызывает check(BitOffset < 256)
173   Обновляет UVBitOffsets операцией |= с BitOffset << (i * 8)
174   Объявляет — const FUVInfo& UVInfo = EncodingInfo.UVs[i];
175   Обновляет BitOffset операцией += с UVInfo.NumBits.X + UVInfo.NumBits.Y
179 Вызывает OutCluster.SetBitsPerAttribute(EncodingInfo.BitsPerAttribute)
180 Вызывает OutCluster.SetNormalPrecision(EncodingInfo.NormalPrecision)
181 Вызывает OutCluster.SetTangentPrecision(EncodingInfo.TangentPrecision)
182 Вызывает OutCluster.SetHasTangents(bHasTangents)
183 Вызывает OutCluster.SetNumUVs(NumTexCoords)
184 Вызывает OutCluster.SetColorMode(EncodingInfo.ColorMode)
185 Записывает в OutCluster.UVBitOffsets значение UVBitOffsets
186 Записывает в OutCluster.PackedMaterialInfo значение 0
190 Если (InCluster.IsCurve())
192   Объявляет — const uint32 NumPointsPerCurve = InCluster.NumCurves ? InCluster.Verts.Num() / InCluster.NumCurves : 0u;
193   Вызывает OutCluster.SetNumCurves(InCluster.NumCurves)
194   Вызывает OutCluster.SetNumPointsPerCurve(NumPointsPerCurve)
195   Вызывает OutCluster.SetHasCurveRadius(bHasCurveRadius)
196   Вызывает OutCluster.SetCurveRadiusBits(EncodingInfo.CurveRadiusBits)
197   Вызывает OutCluster.SetCurveRadiusScale(EncodingInfo.CurveRadiusScale)
198   Вызывает OutCluster.SetCurveFadingIndex(InCluster.CurveFadingIndex)
200 Вызывает OutCluster.SetParentLODError(InCluster.ParentLODError)
201 Вызывает OutCluster.SetParentSphereBoundRadius(InCluster.ParentSphereBoundRadius)
```

<a id="sym-959145"></a>

## Nanite::CalculateQuantizedPositionsUniformGrid

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 204 · function

```
int32 Nanite::CalculateQuantizedPositionsUniformGrid(TArray<FCluster> & Clusters,const FMeshNaniteSettings & Settings)
```

AST · строки 204–358

```
207 Объявляет — const int32 MaxPositionQuantizedValue = (1 << NANITE_MAX_POSITION_QUANTIZATION_BITS) - 1;
211 Объявляет — const float MaxValue = FMath::RoundToFloat(NANITE_MAX_COORDINATE_VALUE * FMath::Exp2((float)NANITE_MIN_POSITION_PRECISION));
212 Вызывает checkf(MaxValue <= FLT_INT_MAX && int64(MaxValue) - int64(-MaxValue) <= MaxPositionQuantizedValue, TEXT("Largest cluster bounds doesn't fit in position bits"))
215 Объявляет — int32 PositionPrecision = Settings.PositionPrecision;
216 Если (PositionPrecision == MIN_int32)
222   Объявляет — double TotalLogSize = 0.0;
223   Объявляет — int32 TotalNum = 0;
224   Перебор — for (const FCluster& Cluster : Clusters)
226     Если (Cluster.MipLevel == 0 && (Cluster.NumTris != 0 || Cluster.NumCurves != 0))
228       Объявляет — float ExtentSize = Cluster.Bounds.GetExtent().Size();
229       Если (ExtentSize > 0.0)
231         Обновляет TotalLogSize операцией += с FMath::Log2(ExtentSize)
232         Операция — TotalNum++
236   Объявляет — double AvgLogSize = TotalNum > 0 ? TotalLogSize / TotalNum : 0.0;
237   Записывает в PositionPrecision значение 7 - (int32)FMath::RoundToInt(AvgLogSize)
244   Объявляет — const int32 AUTO_MIN_PRECISION = 4;
245   Записывает в PositionPrecision значение FMath::Max(PositionPrecision, AUTO_MIN_PRECISION)
248 Записывает в PositionPrecision значение FMath::Clamp(PositionPrecision, NANITE_MIN_POSITION_PRECISION, NANITE_MAX_POSITION_PRECISION)
250 Объявляет — float QuantizationScale = FMath::Exp2((float)PositionPrecision);
253 Перебор — for (const FCluster& Cluster : Clusters)
255   Если (Cluster.NumTris == 0 && Cluster.NumCurves == 0)
257     Переходит к следующей итерации — continue;
260   Объявляет — const FBounds3f& Bounds = Cluster.Bounds;
262   Объявляет — int32 Iterations = 0;
263   Цикл с условием — while (true)
265     Объявляет — float MinX = FMath::RoundToFloat(Bounds.Min.X * QuantizationScale);
266     Объявляет — float MinY = FMath::RoundToFloat(Bounds.Min.Y * QuantizationScale);
267     Объявляет — float MinZ = FMath::RoundToFloat(Bounds.Min.Z * QuantizationScale);
269     Объявляет — float MaxX = FMath::RoundToFloat(Bounds.Max.X * QuantizationScale);
270     Объявляет — float MaxY = FMath::RoundToFloat(Bounds.Max.Y * QuantizationScale);
271     Объявляет — float MaxZ = FMath::RoundToFloat(Bounds.Max.Z * QuantizationScale);
273     Если (MinX >= FLT_INT_MIN && MinY >= FLT_INT_MIN && MinZ >= FLT_INT_MIN && MaxX <= FLT_INT_MAX && MaxY <= FLT_INT_MAX && MaxZ <= FLT_INT_MAX && ((int64)MaxX - (int64)MinX) <= MaxPositionQuantizedValue && ((int64)MaxY - (int64)MinY) <= MaxPositionQuantizedValue && ((int64)MaxZ - (int64)MinZ) <= MaxPositionQuantizedValue)
277       Выходит из ближайшего цикла или switch — break;
280     Обновляет QuantizationScale операцией *= с 0.5f
281     Операция — PositionPrecision--
282     Вызывает check(PositionPrecision >= NANITE_MIN_POSITION_PRECISION)
283     Вызывает check(++Iterations < 100)
287 Объявляет — const float RcpQuantizationScale = 1.0f / QuantizationScale;
289 Вызывает ParallelFor( TEXT("NaniteEncode.QuantizeClusterPositions.PF"), Clusters.Num(), 256, [&](uint32 ClusterIndex) { FCluster& Cluster = Clusters[ClusterIndex]; if (Cluster.NumTris == 0 && Cluster.NumCurves == 0) { return; } const uint32 NumClusterVerts = Cluster.Verts.Num(); Cluster.QuantizedPositions.SetNumUninitialized(NumClusterVerts); // Quantize positions FIntVector IntClusterMax = { MIN_int32, MIN_int32, MIN_int32 }; FIntVector IntClusterMin = { MAX_int32, MAX_int32, MAX_int32 }; for (uint32 i = 0; i < NumClusterVerts; i++) { const FVector3f Position = Cluster.Verts.GetPosition(i); FIntVector& IntPosition = Cluster.QuantizedPositions[i]; float PosX = FMath::RoundToFloat(Position.X * QuantizationScale); float PosY = FMath::RoundToFloat(Position.Y * QuantizationScale); float PosZ = FMath::RoundToFloat(Position.Z * QuantizationScale); IntPosition = FIntVector((int32)PosX, (int32)PosY, (int32)PosZ); IntClusterMax.X = FMath::Max(IntClusterMax.X, IntPosition.X); IntClusterMax.Y = FMath::Max(IntClusterMax.Y, IntPosition.Y); IntClusterMax.Z = FMath::Max(IntClusterMax.Z, IntPosition.Z); IntClusterMin.X = FMath::Min(IntClusterMin.X, IntPosition.X); IntClusterMin.Y = FMath::Min(IntClusterMin.Y, IntPosition.Y); IntClusterMin.Z = FMath::Min(IntClusterMin.Z, IntPosition.Z); } // Store in minimum number of bits const uint32 NumBitsX = FMath::CeilLogTwo(IntClusterMax.X - IntClusterMin.X + 1); const uint32 NumBitsY = FMath::CeilLogTwo(IntClusterMax.Y - IntClusterMin.Y + 1); const uint32 NumBitsZ = FMath::CeilLogTwo(IntClusterMax.Z - IntClusterMin.Z + 1); check(NumBitsX <= NANITE_MAX_POSITION_QUANTIZATION_BITS); check(NumBitsY <= NANITE_MAX_POSITION_QUANTIZATION_BITS); check(NumBitsZ <= NANITE_MAX_POSITION_QUANTIZATION_BITS); for (uint32 i = 0; i < NumClusterVerts; i++) { FIntVector& IntPosition = Cluster.QuantizedPositions[i]; // Update float position with quantized data Cluster.Verts.GetPosition(i) = FVector3f((float)IntPosition.X * RcpQuantizationScale, (float)IntPosition.Y * RcpQuantizationScale, (float)IntPosition.Z * RcpQuantizationScale); IntPosition.X -= IntClusterMin.X; IntPosition.Y -= IntClusterMin.Y; IntPosition.Z -= IntClusterMin.Z; check(IntPosition.X >= 0 && IntPosition.X < (1 << NumBitsX)); check(IntPosition.Y >= 0 && IntPosition.Y < (1 << NumBitsY)); check(IntPosition.Z >= 0 && IntPosition.Z < (1 << NumBitsZ)); } // Update bounds Cluster.Bounds.Min = FVector3f((float)IntClusterMin.X * RcpQuantizationScale, (float)IntClusterMin.Y * RcpQuantizationScale, (float)IntClusterMin.Z * RcpQuantizationScale); Cluster.Bounds.Max = FVector3f((float)IntClusterMax.X * RcpQuantizationScale, (float)IntClusterMax.Y * RcpQuantizationScale, (float)IntClusterMax.Z * RcpQuantizationScale); Cluster.QuantizedPosBits = FIntVector(NumBitsX, NumBitsY, NumBitsZ); Cluster.QuantizedPosStart = IntClusterMin; Cluster.QuantizedPosPrecision = PositionPrecision; } )
357 Возвращает PositionPrecision
```

<a id="sym-959146"></a>

## Nanite::CalculateQuantizedPositionsUniformGrid::__anon53ae40f40102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 290 · function

```
Nanite::CalculateQuantizedPositionsUniformGrid::__anon53ae40f40102(uint32 ClusterIndex)
```

Лямбда AST · строки 290–356

```
289 Захват лямбды — [&]
291 Объявляет — FCluster& Cluster = Clusters[ClusterIndex];
293 Если (Cluster.NumTris == 0 && Cluster.NumCurves == 0)
295   Завершает вызов без значения
298 Объявляет — const uint32 NumClusterVerts = Cluster.Verts.Num();
299 Вызывает Cluster.QuantizedPositions.SetNumUninitialized(NumClusterVerts)
302 Объявляет — FIntVector IntClusterMax = { MIN_int32, MIN_int32, MIN_int32 };
303 Объявляет — FIntVector IntClusterMin = { MAX_int32, MAX_int32, MAX_int32 };
305 Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
307   Объявляет — const FVector3f Position = Cluster.Verts.GetPosition(i);
309   Объявляет — FIntVector& IntPosition = Cluster.QuantizedPositions[i];
310   Объявляет — float PosX = FMath::RoundToFloat(Position.X * QuantizationScale);
311   Объявляет — float PosY = FMath::RoundToFloat(Position.Y * QuantizationScale);
312   Объявляет — float PosZ = FMath::RoundToFloat(Position.Z * QuantizationScale);
314   Записывает в IntPosition значение FIntVector((int32)PosX, (int32)PosY, (int32)PosZ)
316   Записывает в IntClusterMax.X значение FMath::Max(IntClusterMax.X, IntPosition.X)
317   Записывает в IntClusterMax.Y значение FMath::Max(IntClusterMax.Y, IntPosition.Y)
318   Записывает в IntClusterMax.Z значение FMath::Max(IntClusterMax.Z, IntPosition.Z)
319   Записывает в IntClusterMin.X значение FMath::Min(IntClusterMin.X, IntPosition.X)
320   Записывает в IntClusterMin.Y значение FMath::Min(IntClusterMin.Y, IntPosition.Y)
321   Записывает в IntClusterMin.Z значение FMath::Min(IntClusterMin.Z, IntPosition.Z)
325 Объявляет — const uint32 NumBitsX = FMath::CeilLogTwo(IntClusterMax.X - IntClusterMin.X + 1);
326 Объявляет — const uint32 NumBitsY = FMath::CeilLogTwo(IntClusterMax.Y - IntClusterMin.Y + 1);
327 Объявляет — const uint32 NumBitsZ = FMath::CeilLogTwo(IntClusterMax.Z - IntClusterMin.Z + 1);
328 Вызывает check(NumBitsX <= NANITE_MAX_POSITION_QUANTIZATION_BITS)
329 Вызывает check(NumBitsY <= NANITE_MAX_POSITION_QUANTIZATION_BITS)
330 Вызывает check(NumBitsZ <= NANITE_MAX_POSITION_QUANTIZATION_BITS)
332 Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
334   Объявляет — FIntVector& IntPosition = Cluster.QuantizedPositions[i];
337   Записывает в Cluster.Verts.GetPosition(i) значение FVector3f((float)IntPosition.X * RcpQuantizationScale, (float)IntPosition.Y * RcpQuantizationScale, (float)IntPosition.Z * RcpQuantizationScale)
339   Обновляет IntPosition.X операцией -= с IntClusterMin.X
340   Обновляет IntPosition.Y операцией -= с IntClusterMin.Y
341   Обновляет IntPosition.Z операцией -= с IntClusterMin.Z
342   Вызывает check(IntPosition.X >= 0 && IntPosition.X < (1 << NumBitsX))
343   Вызывает check(IntPosition.Y >= 0 && IntPosition.Y < (1 << NumBitsY))
344   Вызывает check(IntPosition.Z >= 0 && IntPosition.Z < (1 << NumBitsZ))
349 Записывает в Cluster.Bounds.Min значение FVector3f((float)IntClusterMin.X * RcpQuantizationScale, (float)IntClusterMin.Y * RcpQuantizationScale, (float)IntClusterMin.Z * RcpQuantizationScale)
350 Записывает в Cluster.Bounds.Max значение FVector3f((float)IntClusterMax.X * RcpQuantizationScale, (float)IntClusterMax.Y * RcpQuantizationScale, (float)IntClusterMax.Z * RcpQuantizationScale)
352 Записывает в Cluster.QuantizedPosBits значение FIntVector(NumBitsX, NumBitsY, NumBitsZ)
353 Записывает в Cluster.QuantizedPosStart значение IntClusterMin
354 Записывает в Cluster.QuantizedPosPrecision значение PositionPrecision
```

<a id="sym-959147"></a>

## Nanite::CalculateMeshBounds

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 361 · function

```
void Nanite::CalculateMeshBounds(FClusterDAG & ClusterDAG,TArray<FPage> & Pages,TArray<FClusterGroupPart> & Parts,FBoxSphereBounds3f & OutFinalBounds)
```

AST · строки 361–409

```
368 Объявляет — TArray<FCluster>& Clusters = ClusterDAG.Clusters;
369 Объявляет — TArray<FClusterGroup>& ClusterGroups = ClusterDAG.Groups;
371 Записывает в OutFinalBounds.Origin значение ClusterDAG.TotalBounds.GetCenter()
372 Записывает в OutFinalBounds.BoxExtent значение ClusterDAG.TotalBounds.GetExtent()
373 Записывает в OutFinalBounds.SphereRadius значение 0.0f
376 Перебор — for (FClusterGroupPart& Part : Parts)
378   Вызывает check(Part.Clusters.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP)
379   Вызывает check(Part.PageIndex < (uint32)Pages.Num())
381   Объявляет — const FClusterGroup& Group = ClusterGroups[Part.GroupIndex];
382   Если (Group.AssemblyPartIndex == INDEX_NONE)
384     Перебор — for (uint32 ClusterIndex : Part.Clusters)
386       Объявляет — const FSphere3f SphereBounds = Clusters[ClusterIndex].SphereBounds;
387       Объявляет — const float Radius = (SphereBounds.Center - OutFinalBounds.Origin).Length() + SphereBounds.W;
388       Записывает в OutFinalBounds.SphereRadius значение FMath::Max(OutFinalBounds.SphereRadius, Radius)
391   Иначе
393     Объявляет — const FAssemblyPartData& AssemblyPart = ClusterDAG.AssemblyPartData[Group.AssemblyPartIndex];
394     Цикл — for (uint32 TransformIndex = 0; TransformIndex < AssemblyPart.NumInstances; ++TransformIndex)
397       Объявляет — const uint32 AssemblyTransformIndex = AssemblyPart.FirstInstance + TransformIndex;
398       Объявляет — const FMatrix44f& Transform = ClusterDAG.AssemblyInstanceData[AssemblyTransformIndex].Transform;
400       Перебор — for (uint32 ClusterIndex : Part.Clusters)
402         Объявляет — FSphere3f SphereBounds = Clusters[ClusterIndex].SphereBounds.TransformBy(Transform);
403         Объявляет — const float Radius = (SphereBounds.Center - OutFinalBounds.Origin).Length() + SphereBounds.W;
404         Записывает в OutFinalBounds.SphereRadius значение FMath::Max(OutFinalBounds.SphereRadius, Radius)
```

<a id="sym-959148"></a>

## Nanite::FPageWriter::FPageWriter

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 415 · function

```
Nanite::FPageWriter::FPageWriter(TArray<uint8> & InBytes)
```

AST · строки 415–418

```
415 Инициализирует — : Bytes(InBytes)
417 Пустое тело функции.
```

<a id="sym-959149"></a>

## Nanite::FPageWriter::Append_Ptr

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 421 · function

```
T * Nanite::FPageWriter::Append_Ptr(uint32 Num)
```

AST · строки 421–426

```
423 Объявляет — const uint32 SizeBefore = (uint32)Bytes.Num();
424 Вызывает Bytes.AddZeroed(Num * sizeof(T))
425 Возвращает (T*)(Bytes.GetData() + SizeBefore)
```

<a id="sym-959150"></a>

## Nanite::FPageWriter::Append_Offset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 429 · function

```
uint32 Nanite::FPageWriter::Append_Offset(uint32 Num)
```

AST · строки 429–434

```
431 Объявляет — const uint32 SizeBefore = (uint32)Bytes.Num();
432 Вызывает Bytes.AddZeroed(Num * sizeof(T))
433 Возвращает SizeBefore
```

<a id="sym-959151"></a>

## Nanite::FPageWriter::Append

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 437 · function

```
void Nanite::FPageWriter::Append(const TArray<T> & Data)
```

AST · строки 437–440

```
439 Вызывает Bytes.Append((uint8*)Data.GetData(), (uint32)Data.NumBytes())
```

<a id="sym-959152"></a>

## Nanite::FPageWriter::Offset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 442 · function

```
uint32 Nanite::FPageWriter::Offset() const
```

AST · строки 442–445

```
444 Возвращает (uint32)Bytes.Num()
```

<a id="sym-959153"></a>

## Nanite::FPageWriter::AlignRelativeToOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 447 · function

```
void Nanite::FPageWriter::AlignRelativeToOffset(uint32 StartOffset,uint32 Alignment)
```

AST · строки 447–455

```
449 Вызывает check(Offset() >= StartOffset)
450 Объявляет — const uint32 Remainder = (Offset() - StartOffset) % Alignment;
451 Если (Remainder != 0)
453   Вызывает Bytes.AddZeroed(Alignment - Remainder)
```

<a id="sym-959154"></a>

## Nanite::FPageWriter::Align

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 457 · function

```
void Nanite::FPageWriter::Align(uint32 Alignment)
```

Передаёт управление AlignRelativeToOffset с аргументами 0u, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает AlignRelativeToOffset(0u, Alignment)
```

<a id="sym-959155"></a>

## Nanite::MarkRelativeEncodingPagesRecursive

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 463 · function

```
uint32 Nanite::MarkRelativeEncodingPagesRecursive(TArray<FPage> & Pages,TArray<uint32> & PageDependentsDepth,const TArray<TArray<uint32>> & PageDependents,uint32 PageIndex)
```

AST · строки 463–489

```
465 Если (PageDependentsDepth[PageIndex] != MAX_uint32)
467   Возвращает PageDependentsDepth[PageIndex]
470 Объявляет — uint32 Depth = 0;
471 Перебор — for (const uint32 DependentPageIndex : PageDependents[PageIndex])
473   Объявляет — const uint32 DependentDepth = MarkRelativeEncodingPagesRecursive(Pages, PageDependentsDepth, PageDependents, DependentPageIndex);
474   Записывает в Depth значение FMath::Max(Depth, DependentDepth + 1u)
477 Объявляет — FPage& Page = Pages[PageIndex];
478 Записывает в Page.bRelativeEncoding значение true
480 Если (Depth >= MAX_DEPENDENCY_CHAIN_FOR_RELATIVE_ENCODING)
483   Записывает в Page.bRelativeEncoding значение false
484   Записывает в Depth значение 0
487 Записывает в PageDependentsDepth[PageIndex] значение Depth
488 Возвращает Depth
```

<a id="sym-959156"></a>

## Nanite::MarkRelativeEncodingPages

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 491 · function

```
uint32 Nanite::MarkRelativeEncodingPages(const FResources & Resources,TArray<FPage> & Pages,const TArray<FClusterGroup> & Groups)
```

AST · строки 491–554

```
493 Объявляет — const uint32 NumPages = Resources.PageStreamingStates.Num();
496 Объявляет — TArray<TArray<uint32>> PageDependents;
497 Вызывает PageDependents.SetNum(NumPages)
500 Объявляет — TArray<uint32> PageDependentsDepth;
501 Вызывает PageDependentsDepth.Init(MAX_uint32, NumPages)
503 Объявляет — TBitArray<> PageHasOnlyRootDependencies(false, NumPages);
505 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
507   Объявляет — const FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex];
509   Объявляет — bool bHasRootDependency = false;
510   Объявляет — bool bHasStreamingDependency = false;
511   Цикл — for (uint32 i = 0; i < PageStreamingState.DependenciesNum; i++)
513     Объявляет — const uint32 DependencyPageIndex = Resources.PageDependencies[PageStreamingState.DependenciesStart + i];
514     Если (Resources.IsRootPage(DependencyPageIndex))
516       Записывает в bHasRootDependency значение true
518     Иначе
520       Вызывает PageDependents[DependencyPageIndex].AddUnique(PageIndex)
521       Записывает в bHasStreamingDependency значение true
525   Записывает в PageHasOnlyRootDependencies[PageIndex] значение (bHasRootDependency && !bHasStreamingDependency)
528 Объявляет — uint32 NumRelativeEncodingPages = 0;
529 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
531   Объявляет — FPage& Page = Pages[PageIndex];
533   Вызывает MarkRelativeEncodingPagesRecursive(Pages, PageDependentsDepth, PageDependents, PageIndex)
535   Если (Resources.IsRootPage(PageIndex))
538     Записывает в Page.bRelativeEncoding значение false
540   Иначе
540     Если (PageHasOnlyRootDependencies[PageIndex])
544       Записывает в Page.bRelativeEncoding значение true
547   Если (Page.bRelativeEncoding)
549     Операция — NumRelativeEncodingPages++
553 Возвращает NumRelativeEncodingPages
```

<a id="sym-959157"></a>

## Nanite::WritePages

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 556 · function

```
void Nanite::WritePages(FResources & Resources,TArray<FPage> & Pages,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts,const TArray<FEncodingInfo> & EncodingInfos,const TArray<FPageFixups> & PageFixups,const bool bHasSkinning,uint32 * OutTotalGPUSize)
```

AST · строки 556–1081

```
566 Объявляет — const TArray<FCluster>& Clusters = ClusterDAG.Clusters;
567 Объявляет — const TArray<FClusterGroup>& Groups = ClusterDAG.Groups;
569 Объявляет — const uint32 NumPages = Pages.Num();
571 Объявляет — auto PageVertexMaps = BuildVertexMaps(Pages, Clusters, Parts);
573 Объявляет — const uint32 NumRelativeEncodingPages = MarkRelativeEncodingPages(Resources, Pages, Groups);
576 Объявляет — TArray< TArray<uint8> > PageResults;
577 Вызывает PageResults.SetNum(NumPages)
579 Объявляет — std::atomic<uint64> VoxelMaterialsMask(0);
581 Вызывает ParallelFor(TEXT("NaniteEncode.BuildPages.PF"), NumPages, 1, [&](int32 PageIndex) { const FPage& Page = Pages[PageIndex]; Resources.PageStreamingStates[PageIndex].Flags = Page.bRelativeEncoding ? NANITE_PAGE_FLAG_RELATIVE_ENCODING : 0; Resources.PageStreamingStates[PageIndex].MaxHierarchyDepth = uint8(Pages[PageIndex].MaxHierarchyDepth); TArray<uint16> CodedVerticesPerCluster; TArray<uint32> NumPageClusterPairsPerCluster; TArray<FPackedCluster> PackedClusters; TArray<FPackedBoneInfluenceHeader> PackedBoneInfluenceHeaders; FPageStreams Streams; struct FByteStreamCounters { uint32 Low = 0; uint32 Mid = 0; uint32 High = 0; }; TArray<FByteStreamCounters> ByteStreamCounters; ByteStreamCounters.SetNumUninitialized(Page.NumClusters); PackedClusters.SetNumUninitialized(Page.NumClusters); CodedVerticesPerCluster.SetNumUninitialized(Page.NumClusters); NumPageClusterPairsPerCluster.SetNumUninitialized(Page.NumClusters); if (bHasSkinning) { PackedBoneInfluenceHeaders.SetNum(Page.NumClusters); } check(IsAligned(Page.GpuSizes.GetMaterialTableOffset(), 4)); const uint32 MaterialTableStartOffsetInDwords = Page.GpuSizes.GetMaterialTableOffset() >> 2; FPageSections GpuSectionOffsets = Page.GpuSizes.GetOffsets(); TMap<FVariableVertex, uint32> UniqueVertices; uint64 PageVoxelMaterialMask = 0ull; ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; const FEncodingInfo& EncodingInfo = EncodingInfos[ClusterIndex]; const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0; FPackedCluster& PackedCluster = PackedClusters[LocalClusterIndex]; PackCluster(PackedCluster, Cluster, EncodingInfos[ClusterIndex], Cluster.Verts.Format.bHasTangents, Cluster.Verts.Format.bHasCurveRadius, Cluster.Verts.Format.NumTexCoords); check(IsAligned(GpuSectionOffsets.Index, 4)); check(IsAligned(GpuSectionOffsets.Position, 4)); check(IsAligned(GpuSectionOffsets.Attribute, 4)); PackedCluster.SetIndexOffset(GpuSectionOffsets.Index); PackedCluster.SetPositionOffset(GpuSectionOffsets.Position); PackedCluster.SetAttributeOffset(GpuSectionOffsets.Attribute); PackedCluster.SetDecodeInfoOffset(GpuSectionOffsets.DecodeInfo); PackedCluster.SetHasSkinning(bSkinnedCluster); if (bSkinnedCluster) { FPackedBoneInfluenceHeader& PackedBoneInfluenceHeader = PackedBoneInfluenceHeaders[LocalClusterIndex]; PackBoneInfluenceHeader(PackedBoneInfluenceHeader, EncodingInfo.BoneInfluence); check(IsAligned(GpuSectionOffsets.BoneInfluence, 4)); PackedBoneInfluenceHeader.SetDataOffset(GpuSectionOffsets.BoneInfluence); } if( Cluster.Bricks.Num() > 0 ) { PackedCluster.SetBrickDataOffset( GpuSectionOffsets.BrickData ); PackedCluster.SetBrickDataNum( Cluster.Bricks.Num() ); for( uint32 BrickIndex = 0; BrickIndex < (uint32)Cluster.Bricks.Num(); BrickIndex++ ) { const FCluster::FBrick& Brick = Cluster.Bricks[BrickIndex]; FPackedBrick PackedBrick; const uint32 BoneIndex = EncodingInfo.BoneInfluence.BrickBoneIndices.Num() ? EncodingInfo.BoneInfluence.BrickBoneIndices[BrickIndex] : 0u; PackBrick(PackedBrick, Brick, BoneIndex); Streams.Brick.Append( (uint8*)&PackedBrick, sizeof(PackedBrick)); } } // No effect if unused if( Cluster.ExtendedData.Num() > 0 ) { PackedCluster.SetExtendedDataOffset( GpuSectionOffsets.ExtendedData ); PackedCluster.SetExtendedDataNum( Cluster.ExtendedData.Num() ); Streams.Extended.Append( Cluster.ExtendedData ); } PackedCluster.PackedMaterialInfo = PackMaterialInfo(Cluster, Streams.MaterialRange, MaterialTableStartOffsetInDwords); if( Cluster.NumTris ) { TArray<uint32> LocalVertReuseBatchInfo; PackVertReuseBatchInfo(MakeArrayView(Cluster.MaterialRanges), LocalVertReuseBatchInfo); PackedCluster.SetVertResourceBatchInfo(LocalVertReuseBatchInfo, GpuSectionOffsets.VertReuseBatchInfo, Cluster.MaterialRanges.Num()); if (Cluster.MaterialRanges.Num() > 3) { Streams.VertReuseBatchInfo.Append(MoveTemp(LocalVertReuseBatchInfo)); } } if (Cluster.NumCurves) { // Nothing special } if( Cluster.NumTris == 0 && Cluster.NumCurves == 0) { for( const FMaterialRange& Range : Cluster.MaterialRanges ) { PageVoxelMaterialMask |= 1ull << Range.MaterialIndex; } } GpuSectionOffsets += EncodingInfo.GpuSizes; const uint32 PrevLow = Streams.LowByte.Num(); const uint32 PrevMid = Streams.MidByte.Num(); const uint32 PrevHigh = Streams.HighByte.Num(); const FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex]; const uint32 DependenciesNum = (PageStreamingState.Flags & NANITE_PAGE_FLAG_RELATIVE_ENCODING) ? PageStreamingState.DependenciesNum : 0u; const TArrayView<uint16> PageDependencies = TArrayView<uint16>(Resources.PageDependencies.GetData() + PageStreamingState.DependenciesStart, DependenciesNum); const uint32 PrevPageClusterPairs = Streams.PageClusterPair.Num(); uint32 NumCodedVertices = 0; EncodeGeometryData( LocalClusterIndex, Cluster, EncodingInfo, PageDependencies, PageVertexMaps, UniqueVertices, NumCodedVertices, Streams ); ByteStreamCounters[LocalClusterIndex].Low = Streams.LowByte.Num() - PrevLow; ByteStreamCounters[LocalClusterIndex].Mid = Streams.MidByte.Num() - PrevMid; ByteStreamCounters[LocalClusterIndex].High = Streams.HighByte.Num() - PrevHigh; NumPageClusterPairsPerCluster[LocalClusterIndex] = Streams.PageClusterPair.Num() - PrevPageClusterPairs; CodedVerticesPerCluster[LocalClusterIndex] = uint16(NumCodedVertices); }); check(GpuSectionOffsets.Cluster == Page.GpuSizes.GetClusterBoneInfluenceOffset()); check(Align(GpuSectionOffsets.MaterialTable, 16) == Page.GpuSizes.GetVertReuseBatchInfoOffset()); check(Align(GpuSectionOffsets.VertReuseBatchInfo, 16) == Page.GpuSizes.GetBoneInfluenceOffset()); check(Align(GpuSectionOffsets.BoneInfluence, 16) == Page.GpuSizes.GetBrickDataOffset()); check(Align(GpuSectionOffsets.BrickData, 16) == Page.GpuSizes.GetExtendedDataOffset()); check(Align(GpuSectionOffsets.ExtendedData, 16) == Page.GpuSizes.GetDecodeInfoOffset()); check(Align(GpuSectionOffsets.DecodeInfo, 16) == Page.GpuSizes.GetIndexOffset()); check(GpuSectionOffsets.Index == Page.GpuSizes.GetPositionOffset()); check(GpuSectionOffsets.Position == Page.GpuSizes.GetAttributeOffset()); check(GpuSectionOffsets.Attribute == Page.GpuSizes.GetTotal()); PerformPageInternalFixup(Resources, Pages, ClusterDAG, Parts, PageIndex, PackedClusters); VoxelMaterialsMask |= PageVoxelMaterialMask; // Begin page TArray<uint8>& PageResult = PageResults[PageIndex]; PageResult.Reset(NANITE_ESTIMATED_MAX_PAGE_DISK_SIZE); FPageWriter PageWriter(PageResult); // Disk header const uint32 PageDiskHeaderOffset = PageWriter.Append_Offset<FPageDiskHeader>(1); // 16-byte align material range data to make it easy to copy during GPU transcoding Streams.Index.SetNum(Align(Streams.Index.Num(), 4)); Streams.MaterialRange.SetNum(Align(Streams.MaterialRange.Num(), 4)); Streams.VertReuseBatchInfo.SetNum(Align(Streams.VertReuseBatchInfo.Num(), 4)); Streams.BoneInfluence.SetNum(Align(Streams.BoneInfluence.Num(), 16)); Streams.Brick.SetNum(Align(Streams.Brick.Num(), 16)); Streams.Extended.SetNum(Align(Streams.Extended.Num(), 4)); static_assert(sizeof(FPageGPUHeader) % 16 == 0, "sizeof(FGPUPageHeader) must be a multiple of 16"); static_assert(sizeof(FPackedCluster) % 16 == 0, "sizeof(FPackedCluster) must be a multiple of 16"); // Cluster headers const uint32 ClusterDiskHeadersOffset = PageWriter.Append_Offset<FClusterDiskHeader>(Page.NumClusters); TArray<FClusterDiskHeader> ClusterDiskHeaders; ClusterDiskHeaders.SetNum(Page.NumClusters); const uint32 RawFloat4StartOffset = PageWriter.Offset(); { // GPU page header FPageGPUHeader& GPUPageHeader = *PageWriter.Append_Ptr<FPageGPUHeader>(1); GPUPageHeader = FPageGPUHeader(); GPUPageHeader.SetNumClusters(Page.NumClusters); GPUPageHeader.SetMaxClusterBoneInfluences(Page.MaxClusterBoneInfluences); GPUPageHeader.SetMaxVoxelBoneInfluences(Page.MaxVoxelBoneInfluences); } // Write clusters in SOA layout { const uint32 NumClusterFloat4Properties = sizeof(FPackedCluster) / 16; uint8* Dst = PageWriter.Append_Ptr<uint8>(NumClusterFloat4Properties * 16 * PackedClusters.Num()); for (uint32 float4Index = 0; float4Index < NumClusterFloat4Properties; float4Index++) { for (const FPackedCluster& PackedCluster : PackedClusters) { FMemory::Memcpy(Dst, (uint8*)&PackedCluster + float4Index * 16, 16); Dst += 16; } } } // Cluster bone data in SOA layout { const uint32 ClusterBoneInfluenceOffset = PageWriter.Offset(); FClusterBoneInfluence* Ptr = PageWriter.Append_Ptr<FClusterBoneInfluence>(Page.NumClusters * Page.MaxClusterBoneInfluences); ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const TArray<FClusterBoneInfluence>& ClusterBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.ClusterBoneInfluences; const uint32 NumInfluences = FMath::Min((uint32)ClusterBoneInfluences.Num(), Page.MaxClusterBoneInfluences); for (uint32 i = 0; i < NumInfluences; i++) { Ptr[Page.NumClusters * i + LocalClusterIndex] = ClusterBoneInfluences[i]; } }); PageWriter.AlignRelativeToOffset(ClusterBoneInfluenceOffset, 16u); check(PageWriter.Offset() - ClusterBoneInfluenceOffset == Page.GpuSizes.GetClusterBoneInfluenceSize()); } // Voxel bone data in SOA layout { const uint32 VoxelBoneInfluenceOffset = PageWriter.Offset(); uint32* Ptr = PageWriter.Append_Ptr<uint32>(Page.NumClusters * Page.MaxVoxelBoneInfluences); ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const TArray<FPackedVoxelBoneInfluence>& VoxelBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.VoxelBoneInfluences; const uint32 NumInfluences = FMath::Min((uint32)VoxelBoneInfluences.Num(), Page.MaxVoxelBoneInfluences); for (uint32 k = 0; k < NumInfluences; k++) { Ptr[Page.NumClusters * k + LocalClusterIndex] = VoxelBoneInfluences[k].Weight_BoneIndex; } }); PageWriter.AlignRelativeToOffset(VoxelBoneInfluenceOffset, 16u); check(PageWriter.Offset() - VoxelBoneInfluenceOffset == Page.GpuSizes.GetVoxelBoneInfluenceSize()); } // Material table check((uint32)Streams.MaterialRange.NumBytes() == Page.GpuSizes.GetMaterialTableSize()); PageWriter.Append(Streams.MaterialRange); // Vert reuse batch info check((uint32)Streams.VertReuseBatchInfo.NumBytes() == Page.GpuSizes.GetVertReuseBatchInfoSize()); PageWriter.Append(Streams.VertReuseBatchInfo); // Bone data check((uint32)Streams.BoneInfluence.NumBytes() == Page.GpuSizes.GetBoneInfluenceSize()); PageWriter.Append(Streams.BoneInfluence); // Brick data check((uint32)Streams.Brick.NumBytes() == Page.GpuSizes.GetBrickDataSize()); PageWriter.Append(Streams.Brick); // Extended data check((uint32)Streams.Extended.NumBytes() == Page.GpuSizes.GetExtendedDataSize()); PageWriter.Append(Streams.Extended); // Decode information const uint32 DecodeInfoOffset = PageWriter.Offset(); ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0; FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex]; ClusterDiskHeader.DecodeInfoOffset = PageWriter.Offset(); FPackedUVHeader* UVHeaders = PageWriter.Append_Ptr<FPackedUVHeader>(Cluster.Verts.Format.NumTexCoords); for (uint32 i = 0; i < Cluster.Verts.Format.NumTexCoords; i++) { PackUVHeader(UVHeaders[i], EncodingInfos[ClusterIndex].UVs[i]); } if (bSkinnedCluster) { FPackedBoneInfluenceHeader* BoneInfluenceHeader = PageWriter.Append_Ptr<FPackedBoneInfluenceHeader>(1); *BoneInfluenceHeader = PackedBoneInfluenceHeaders[LocalClusterIndex]; } }); PageWriter.AlignRelativeToOffset(DecodeInfoOffset, 16u); check(PageWriter.Offset() - DecodeInfoOffset == Page.GpuSizes.GetDecodeInfoSize()); const uint32 RawFloat4EndOffset = PageWriter.Offset(); uint32 StripBitmaskOffset = 0u; // Index data { const uint32 StartOffset = PageWriter.Offset(); uint32 NextOffset = StartOffset; #if NANITE_USE_STRIP_INDICES ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex]; ClusterDiskHeader.IndexDataOffset = NextOffset; ClusterDiskHeader.NumPrevNewVerticesBeforeDwords = Cluster.StripDesc.NumPrevNewVerticesBeforeDwords; ClusterDiskHeader.NumPrevRefVerticesBeforeDwords = Cluster.StripDesc.NumPrevRefVerticesBeforeDwords; NextOffset += Cluster.StripIndexData.Num(); }); const uint32 Size = NextOffset - StartOffset; check((uint32)Streams.Index.Num() == Size); PageWriter.Append(Streams.Index); PageWriter.Align(sizeof(uint32)); StripBitmaskOffset = PageWriter.Offset(); PageWriter.Append(Streams.StripBitmask); #else for (uint32 i = 0; i < Page.NumClusters; i++) { ClusterDiskHeaders[i].IndexDataOffset = NextOffset; NextOffset += PackedClusters[i].GetNumTris() * 3; } PageWriter.Align(sizeof(uint32)); const uint32 Size = NextOffset - StartOffset; check(Size == Streams.IndexData.NumBytes()); PageWriter.Append(Streams.IndexData); #endif } // Write PageCluster Map { const uint32 StartOffset = PageWriter.Offset(); uint32 NextOffset = StartOffset; for (uint32 i = 0; i < Page.NumClusters; i++) { ClusterDiskHeaders[i].PageClusterMapOffset = NextOffset; NextOffset += NumPageClusterPairsPerCluster[i] * sizeof(uint32); } const uint32 Size = NextOffset - StartOffset; check(Streams.PageClusterPair.NumBytes() == Size); check(IsAligned(Size, 4)); PageWriter.Append(Streams.PageClusterPair); } // Write Vertex Reference Bitmask const uint32 VertexRefBitmaskOffset = PageWriter.Offset(); { check(Streams.VertexRefBitmask.NumBytes() == Page.NumClusters * (NANITE_MAX_CLUSTER_VERTICES / 8)); PageWriter.Append(Streams.VertexRefBitmask); } // Write Vertex References { const uint32 StartOffset = PageWriter.Offset(); uint32 NextOffset = StartOffset; for (uint32 i = 0; i < Page.NumClusters; i++) { const uint32 NumVertexRefs = PackedClusters[i].GetNumVerts() - CodedVerticesPerCluster[i]; ClusterDiskHeaders[i].VertexRefDataOffset = NextOffset; ClusterDiskHeaders[i].NumVertexRefs = NumVertexRefs; NextOffset += NumVertexRefs; } const uint32 Size = NextOffset - StartOffset; uint8* VertexRefs = PageWriter.Append_Ptr<uint8>(Size * 2); // * 2 to also allocate space for the high bytes that follow PageWriter.Align(sizeof(uint32)); // Split low and high bytes for better compression for (int32 i = 0; i < Streams.VertexRef.Num(); i++) { VertexRefs[i] = Streams.VertexRef[i] >> 8; VertexRefs[i + Streams.VertexRef.Num()] = Streams.VertexRef[i] & 0xFF; } } // Write low/mid/high byte streams { const uint32 StartOffset = PageWriter.Offset(); uint32 NextLowOffset = StartOffset; uint32 NextMidOffset = NextLowOffset + Streams.LowByte.Num(); uint32 NextHighOffset = NextMidOffset + Streams.MidByte.Num(); for (uint32 i = 0; i < Page.NumClusters; i++) { ClusterDiskHeaders[i].LowBytesOffset = NextLowOffset; ClusterDiskHeaders[i].MidBytesOffset = NextMidOffset; ClusterDiskHeaders[i].HighBytesOffset = NextHighOffset; NextLowOffset += ByteStreamCounters[i].Low; NextMidOffset += ByteStreamCounters[i].Mid; NextHighOffset += ByteStreamCounters[i].High; } const uint32 Size = NextHighOffset - StartOffset; check(Size == Streams.LowByte.Num() + Streams.MidByte.Num() + Streams.HighByte.Num()); PageWriter.Append(Streams.LowByte); PageWriter.Append(Streams.MidByte); PageWriter.Append(Streams.HighByte); } const uint32 NumRawFloat4Bytes = RawFloat4EndOffset - RawFloat4StartOffset; check(IsAligned(NumRawFloat4Bytes, 16)); // Write page header { FPageDiskHeader PageDiskHeader; PageDiskHeader.NumClusters = Page.NumClusters; PageDiskHeader.NumRawFloat4s = NumRawFloat4Bytes / 16u; PageDiskHeader.NumVertexRefs = Streams.VertexRef.Num(); PageDiskHeader.StripBitmaskOffset = StripBitmaskOffset; PageDiskHeader.VertexRefBitmaskOffset = VertexRefBitmaskOffset; FMemory::Memcpy(PageResult.GetData() + PageDiskHeaderOffset, &PageDiskHeader, sizeof(PageDiskHeader)); } // Write cluster headers FMemory::Memcpy(PageResult.GetData() + ClusterDiskHeadersOffset, ClusterDiskHeaders.GetData(), ClusterDiskHeaders.NumBytes()); PageWriter.Align(sizeof(uint32)); })
1005 Записывает в Resources.VoxelMaterialsMask значение VoxelMaterialsMask
1008 Объявляет — TArray< uint8 > StreamableBulkData;
1010 Объявляет — uint32 NumRootPages = 0;
1011 Объявляет — uint32 TotalRootGPUSize = 0;
1012 Объявляет — uint32 TotalRootDiskSize = 0;
1013 Объявляет — uint32 NumStreamingPages = 0;
1014 Объявляет — uint32 TotalStreamingGPUSize = 0;
1015 Объявляет — uint32 TotalStreamingDiskSize = 0;
1017 Объявляет — uint32 TotalFixupSize = 0;
1018 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
1020   Объявляет — const FPage& Page = Pages[PageIndex];
1021   Объявляет — const bool bRootPage = Resources.IsRootPage(PageIndex);
1023   Объявляет — TArray<uint8>& BulkData = bRootPage ? Resources.RootData : StreamableBulkData;
1025   Объявляет — FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex];
1026   Записывает в PageStreamingState.BulkOffset значение BulkData.Num()
1029   Объявляет — TArray<uint8> FixupChunkData;
1030   Вызывает BuildFixupChunkData(FixupChunkData, PageFixups[PageIndex], Page.NumClusters)
1031   Вызывает BulkData.Append(FixupChunkData.GetData(), FixupChunkData.Num())
1032   Обновляет TotalFixupSize операцией += с FixupChunkData.Num()
1035   Объявляет — TArray<uint8>& PageData = PageResults[PageIndex];
1036   Вызывает BulkData.Append(PageData.GetData(), PageData.Num())
1038   Если (bRootPage)
1040     Обновляет TotalRootGPUSize операцией += с Page.GpuSizes.GetTotal()
1041     Обновляет TotalRootDiskSize операцией += с PageData.Num()
1042     Операция — NumRootPages++
1044   Иначе
1046     Обновляет TotalStreamingGPUSize операцией += с Page.GpuSizes.GetTotal()
1047     Обновляет TotalStreamingDiskSize операцией += с PageData.Num()
1048     Операция — NumStreamingPages++
1051   Записывает в PageStreamingState.BulkSize значение BulkData.Num() - PageStreamingState.BulkOffset
1052   Записывает в PageStreamingState.PageSize значение PageData.Num()
1055 Объявляет — const uint32 TotalPageGPUSize = TotalRootGPUSize + TotalStreamingGPUSize;
1056 Объявляет — const uint32 TotalPageDiskSize = TotalRootDiskSize + TotalStreamingDiskSize;
1057 Вызывает UE_LOGF(LogStaticMesh, Log, "WritePages: %u", NumPages)
1058 Вызывает UE_LOGF(LogStaticMesh, Log, "  Root: GPU size: %d bytes. %d Pages. %.3f bytes per page (%.3f%% utilization).", TotalRootGPUSize, NumRootPages, (float)TotalRootGPUSize / (float)NumRootPages, (float)TotalRootGPUSize / (float(NumRootPages * NANITE_ROOT_PAGE_GPU_SIZE)) * 100.0f)
1059 Если (NumStreamingPages > 0)
1061   Вызывает UE_LOGF(LogStaticMesh, Log, "  Streaming: GPU size: %d bytes. %d Pages (%d with relative encoding). %.3f bytes per page (%.3f%% utilization).", TotalStreamingGPUSize, NumStreamingPages, NumRelativeEncodingPages, (float)TotalStreamingGPUSize / float(NumStreamingPages), (float)TotalStreamingGPUSize / (float(NumStreamingPages * NANITE_STREAMING_PAGE_GPU_SIZE)) * 100.0f)
1063 Иначе
1065   Вызывает UE_LOGF(LogStaticMesh, Log, "  Streaming: 0 bytes.")
1067 Вызывает UE_LOGF(LogStaticMesh, Log, "  Page data disk size: %d bytes. Fixup data size: %d bytes.", TotalPageDiskSize, TotalFixupSize)
1068 Вызывает UE_LOGF(LogStaticMesh, Log, "  Total GPU size: %d bytes, Total disk size: %d bytes.", TotalPageGPUSize, TotalPageDiskSize + TotalFixupSize)
1071 Вызывает Resources.StreamablePages.Lock(LOCK_READ_WRITE)
1072 Объявляет — uint8* Ptr = (uint8*)Resources.StreamablePages.Realloc(StreamableBulkData.Num());
1073 Вызывает FMemory::Memcpy(Ptr, StreamableBulkData.GetData(), StreamableBulkData.Num())
1074 Вызывает Resources.StreamablePages.Unlock()
1075 Вызывает Resources.StreamablePages.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
1077 Если (OutTotalGPUSize)
1079   Записывает в *OutTotalGPUSize значение TotalRootGPUSize + TotalStreamingGPUSize
```

<a id="sym-959158"></a>

## Nanite::WritePages::__anon53ae40f40202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 582 · function

```
Nanite::WritePages::__anon53ae40f40202(int32 PageIndex)
```

Лямбда AST · строки 582–1003

```
581 Захват лямбды — [&]
583 Объявляет — const FPage& Page = Pages[PageIndex];
585 Записывает в Resources.PageStreamingStates[PageIndex].Flags значение Page.bRelativeEncoding ? NANITE_PAGE_FLAG_RELATIVE_ENCODING : 0
586 Записывает в Resources.PageStreamingStates[PageIndex].MaxHierarchyDepth значение uint8(Pages[PageIndex].MaxHierarchyDepth)
588 Объявляет — TArray<uint16> CodedVerticesPerCluster;
589 Объявляет — TArray<uint32> NumPageClusterPairsPerCluster;
590 Объявляет — TArray<FPackedCluster> PackedClusters;
591 Объявляет — TArray<FPackedBoneInfluenceHeader> PackedBoneInfluenceHeaders;
593 Объявляет — FPageStreams Streams;
595 Операция — struct FByteStreamCounters { uint32 Low = 0; uint32 Mid = 0; uint32 High = 0; }
602 Объявляет — TArray<FByteStreamCounters> ByteStreamCounters;
603 Вызывает ByteStreamCounters.SetNumUninitialized(Page.NumClusters)
605 Вызывает PackedClusters.SetNumUninitialized(Page.NumClusters)
606 Вызывает CodedVerticesPerCluster.SetNumUninitialized(Page.NumClusters)
607 Вызывает NumPageClusterPairsPerCluster.SetNumUninitialized(Page.NumClusters)
609 Если (bHasSkinning)
611   Вызывает PackedBoneInfluenceHeaders.SetNum(Page.NumClusters)
614 Вызывает check(IsAligned(Page.GpuSizes.GetMaterialTableOffset(), 4))
615 Объявляет — const uint32 MaterialTableStartOffsetInDwords = Page.GpuSizes.GetMaterialTableOffset() >> 2;
617 Объявляет — FPageSections GpuSectionOffsets = Page.GpuSizes.GetOffsets();
618 Объявляет — TMap<FVariableVertex, uint32> UniqueVertices;
620 Объявляет — uint64 PageVoxelMaterialMask = 0ull;
622 Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; const FEncodingInfo& EncodingInfo = EncodingInfos[ClusterIndex]; const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0; FPackedCluster& PackedCluster = PackedClusters[LocalClusterIndex]; PackCluster(PackedCluster, Cluster, EncodingInfos[ClusterIndex], Cluster.Verts.Format.bHasTangents, Cluster.Verts.Format.bHasCurveRadius, Cluster.Verts.Format.NumTexCoords); check(IsAligned(GpuSectionOffsets.Index, 4)); check(IsAligned(GpuSectionOffsets.Position, 4)); check(IsAligned(GpuSectionOffsets.Attribute, 4)); PackedCluster.SetIndexOffset(GpuSectionOffsets.Index); PackedCluster.SetPositionOffset(GpuSectionOffsets.Position); PackedCluster.SetAttributeOffset(GpuSectionOffsets.Attribute); PackedCluster.SetDecodeInfoOffset(GpuSectionOffsets.DecodeInfo); PackedCluster.SetHasSkinning(bSkinnedCluster); if (bSkinnedCluster) { FPackedBoneInfluenceHeader& PackedBoneInfluenceHeader = PackedBoneInfluenceHeaders[LocalClusterIndex]; PackBoneInfluenceHeader(PackedBoneInfluenceHeader, EncodingInfo.BoneInfluence); check(IsAligned(GpuSectionOffsets.BoneInfluence, 4)); PackedBoneInfluenceHeader.SetDataOffset(GpuSectionOffsets.BoneInfluence); } if( Cluster.Bricks.Num() > 0 ) { PackedCluster.SetBrickDataOffset( GpuSectionOffsets.BrickData ); PackedCluster.SetBrickDataNum( Cluster.Bricks.Num() ); for( uint32 BrickIndex = 0; BrickIndex < (uint32)Cluster.Bricks.Num(); BrickIndex++ ) { const FCluster::FBrick& Brick = Cluster.Bricks[BrickIndex]; FPackedBrick PackedBrick; const uint32 BoneIndex = EncodingInfo.BoneInfluence.BrickBoneIndices.Num() ? EncodingInfo.BoneInfluence.BrickBoneIndices[BrickIndex] : 0u; PackBrick(PackedBrick, Brick, BoneIndex); Streams.Brick.Append( (uint8*)&PackedBrick, sizeof(PackedBrick)); } } // No effect if unused if( Cluster.ExtendedData.Num() > 0 ) { PackedCluster.SetExtendedDataOffset( GpuSectionOffsets.ExtendedData ); PackedCluster.SetExtendedDataNum( Cluster.ExtendedData.Num() ); Streams.Extended.Append( Cluster.ExtendedData ); } PackedCluster.PackedMaterialInfo = PackMaterialInfo(Cluster, Streams.MaterialRange, MaterialTableStartOffsetInDwords); if( Cluster.NumTris ) { TArray<uint32> LocalVertReuseBatchInfo; PackVertReuseBatchInfo(MakeArrayView(Cluster.MaterialRanges), LocalVertReuseBatchInfo); PackedCluster.SetVertResourceBatchInfo(LocalVertReuseBatchInfo, GpuSectionOffsets.VertReuseBatchInfo, Cluster.MaterialRanges.Num()); if (Cluster.MaterialRanges.Num() > 3) { Streams.VertReuseBatchInfo.Append(MoveTemp(LocalVertReuseBatchInfo)); } } if (Cluster.NumCurves) { // Nothing special } if( Cluster.NumTris == 0 && Cluster.NumCurves == 0) { for( const FMaterialRange& Range : Cluster.MaterialRanges ) { PageVoxelMaterialMask |= 1ull << Range.MaterialIndex; } } GpuSectionOffsets += EncodingInfo.GpuSizes; const uint32 PrevLow = Streams.LowByte.Num(); const uint32 PrevMid = Streams.MidByte.Num(); const uint32 PrevHigh = Streams.HighByte.Num(); const FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex]; const uint32 DependenciesNum = (PageStreamingState.Flags & NANITE_PAGE_FLAG_RELATIVE_ENCODING) ? PageStreamingState.DependenciesNum : 0u; const TArrayView<uint16> PageDependencies = TArrayView<uint16>(Resources.PageDependencies.GetData() + PageStreamingState.DependenciesStart, DependenciesNum); const uint32 PrevPageClusterPairs = Streams.PageClusterPair.Num(); uint32 NumCodedVertices = 0; EncodeGeometryData( LocalClusterIndex, Cluster, EncodingInfo, PageDependencies, PageVertexMaps, UniqueVertices, NumCodedVertices, Streams ); ByteStreamCounters[LocalClusterIndex].Low = Streams.LowByte.Num() - PrevLow; ByteStreamCounters[LocalClusterIndex].Mid = Streams.MidByte.Num() - PrevMid; ByteStreamCounters[LocalClusterIndex].High = Streams.HighByte.Num() - PrevHigh; NumPageClusterPairsPerCluster[LocalClusterIndex] = Streams.PageClusterPair.Num() - PrevPageClusterPairs; CodedVerticesPerCluster[LocalClusterIndex] = uint16(NumCodedVertices); })
723 Вызывает check(GpuSectionOffsets.Cluster == Page.GpuSizes.GetClusterBoneInfluenceOffset())
724 Вызывает check(Align(GpuSectionOffsets.MaterialTable, 16) == Page.GpuSizes.GetVertReuseBatchInfoOffset())
725 Вызывает check(Align(GpuSectionOffsets.VertReuseBatchInfo, 16) == Page.GpuSizes.GetBoneInfluenceOffset())
726 Вызывает check(Align(GpuSectionOffsets.BoneInfluence, 16) == Page.GpuSizes.GetBrickDataOffset())
727 Вызывает check(Align(GpuSectionOffsets.BrickData, 16) == Page.GpuSizes.GetExtendedDataOffset())
728 Вызывает check(Align(GpuSectionOffsets.ExtendedData, 16) == Page.GpuSizes.GetDecodeInfoOffset())
729 Вызывает check(Align(GpuSectionOffsets.DecodeInfo, 16) == Page.GpuSizes.GetIndexOffset())
730 Вызывает check(GpuSectionOffsets.Index == Page.GpuSizes.GetPositionOffset())
731 Вызывает check(GpuSectionOffsets.Position == Page.GpuSizes.GetAttributeOffset())
732 Вызывает check(GpuSectionOffsets.Attribute == Page.GpuSizes.GetTotal())
734 Вызывает PerformPageInternalFixup(Resources, Pages, ClusterDAG, Parts, PageIndex, PackedClusters)
736 Обновляет VoxelMaterialsMask операцией |= с PageVoxelMaterialMask
739 Объявляет — TArray<uint8>& PageResult = PageResults[PageIndex];
740 Вызывает PageResult.Reset(NANITE_ESTIMATED_MAX_PAGE_DISK_SIZE)
742 Объявляет — FPageWriter PageWriter(PageResult);
745 Объявляет — const uint32 PageDiskHeaderOffset = PageWriter.Append_Offset<FPageDiskHeader>(1);
748 Вызывает Streams.Index.SetNum(Align(Streams.Index.Num(), 4))
749 Вызывает Streams.MaterialRange.SetNum(Align(Streams.MaterialRange.Num(), 4))
750 Вызывает Streams.VertReuseBatchInfo.SetNum(Align(Streams.VertReuseBatchInfo.Num(), 4))
751 Вызывает Streams.BoneInfluence.SetNum(Align(Streams.BoneInfluence.Num(), 16))
752 Вызывает Streams.Brick.SetNum(Align(Streams.Brick.Num(), 16))
753 Вызывает Streams.Extended.SetNum(Align(Streams.Extended.Num(), 4))
755 Операция — static_assert(sizeof(FPageGPUHeader) % 16 == 0, "sizeof(FGPUPageHeader) must be a multiple of 16");
756 Операция — static_assert(sizeof(FPackedCluster) % 16 == 0, "sizeof(FPackedCluster) must be a multiple of 16");
759 Объявляет — const uint32 ClusterDiskHeadersOffset = PageWriter.Append_Offset<FClusterDiskHeader>(Page.NumClusters);
760 Объявляет — TArray<FClusterDiskHeader> ClusterDiskHeaders;
761 Вызывает ClusterDiskHeaders.SetNum(Page.NumClusters)
763 Объявляет — const uint32 RawFloat4StartOffset = PageWriter.Offset();
766 Объявляет — FPageGPUHeader& GPUPageHeader = *PageWriter.Append_Ptr<FPageGPUHeader>(1);
767 Записывает в GPUPageHeader значение FPageGPUHeader()
768 Вызывает GPUPageHeader.SetNumClusters(Page.NumClusters)
769 Вызывает GPUPageHeader.SetMaxClusterBoneInfluences(Page.MaxClusterBoneInfluences)
770 Вызывает GPUPageHeader.SetMaxVoxelBoneInfluences(Page.MaxVoxelBoneInfluences)
775 Объявляет — const uint32 NumClusterFloat4Properties = sizeof(FPackedCluster) / 16;
776 Объявляет — uint8* Dst = PageWriter.Append_Ptr<uint8>(NumClusterFloat4Properties * 16 * PackedClusters.Num());
777 Цикл — for (uint32 float4Index = 0; float4Index < NumClusterFloat4Properties; float4Index++)
779   Перебор — for (const FPackedCluster& PackedCluster : PackedClusters)
781     Вызывает FMemory::Memcpy(Dst, (uint8*)&PackedCluster + float4Index * 16, 16)
782     Обновляет Dst операцией += с 16
789 Объявляет — const uint32 ClusterBoneInfluenceOffset = PageWriter.Offset();
790 Объявляет — FClusterBoneInfluence* Ptr = PageWriter.Append_Ptr<FClusterBoneInfluence>(Page.NumClusters * Page.MaxClusterBoneInfluences);
792 Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const TArray<FClusterBoneInfluence>& ClusterBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.ClusterBoneInfluences; const uint32 NumInfluences = FMath::Min((uint32)ClusterBoneInfluences.Num(), Page.MaxClusterBoneInfluences); for (uint32 i = 0; i < NumInfluences; i++) { Ptr[Page.NumClusters * i + LocalClusterIndex] = ClusterBoneInfluences[i]; } })
803 Вызывает PageWriter.AlignRelativeToOffset(ClusterBoneInfluenceOffset, 16u)
804 Вызывает check(PageWriter.Offset() - ClusterBoneInfluenceOffset == Page.GpuSizes.GetClusterBoneInfluenceSize())
809 Объявляет — const uint32 VoxelBoneInfluenceOffset = PageWriter.Offset();
810 Объявляет — uint32* Ptr = PageWriter.Append_Ptr<uint32>(Page.NumClusters * Page.MaxVoxelBoneInfluences);
812 Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const TArray<FPackedVoxelBoneInfluence>& VoxelBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.VoxelBoneInfluences; const uint32 NumInfluences = FMath::Min((uint32)VoxelBoneInfluences.Num(), Page.MaxVoxelBoneInfluences); for (uint32 k = 0; k < NumInfluences; k++) { Ptr[Page.NumClusters * k + LocalClusterIndex] = VoxelBoneInfluences[k].Weight_BoneIndex; } })
823 Вызывает PageWriter.AlignRelativeToOffset(VoxelBoneInfluenceOffset, 16u)
824 Вызывает check(PageWriter.Offset() - VoxelBoneInfluenceOffset == Page.GpuSizes.GetVoxelBoneInfluenceSize())
828 Вызывает check((uint32)Streams.MaterialRange.NumBytes() == Page.GpuSizes.GetMaterialTableSize())
829 Вызывает PageWriter.Append(Streams.MaterialRange)
832 Вызывает check((uint32)Streams.VertReuseBatchInfo.NumBytes() == Page.GpuSizes.GetVertReuseBatchInfoSize())
833 Вызывает PageWriter.Append(Streams.VertReuseBatchInfo)
836 Вызывает check((uint32)Streams.BoneInfluence.NumBytes() == Page.GpuSizes.GetBoneInfluenceSize())
837 Вызывает PageWriter.Append(Streams.BoneInfluence)
840 Вызывает check((uint32)Streams.Brick.NumBytes() == Page.GpuSizes.GetBrickDataSize())
841 Вызывает PageWriter.Append(Streams.Brick)
844 Вызывает check((uint32)Streams.Extended.NumBytes() == Page.GpuSizes.GetExtendedDataSize())
845 Вызывает PageWriter.Append(Streams.Extended)
848 Объявляет — const uint32 DecodeInfoOffset = PageWriter.Offset();
849 Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0; FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex]; ClusterDiskHeader.DecodeInfoOffset = PageWriter.Offset(); FPackedUVHeader* UVHeaders = PageWriter.Append_Ptr<FPackedUVHeader>(Cluster.Verts.Format.NumTexCoords); for (uint32 i = 0; i < Cluster.Verts.Format.NumTexCoords; i++) { PackUVHeader(UVHeaders[i], EncodingInfos[ClusterIndex].UVs[i]); } if (bSkinnedCluster) { FPackedBoneInfluenceHeader* BoneInfluenceHeader = PageWriter.Append_Ptr<FPackedBoneInfluenceHeader>(1); *BoneInfluenceHeader = PackedBoneInfluenceHeaders[LocalClusterIndex]; } })
871 Вызывает PageWriter.AlignRelativeToOffset(DecodeInfoOffset, 16u)
872 Вызывает check(PageWriter.Offset() - DecodeInfoOffset == Page.GpuSizes.GetDecodeInfoSize())
874 Объявляет — const uint32 RawFloat4EndOffset = PageWriter.Offset();
876 Объявляет — uint32 StripBitmaskOffset = 0u;
879 Объявляет — const uint32 StartOffset = PageWriter.Offset();
880 Объявляет — uint32 NextOffset = StartOffset;
881 Ветка препроцессора — #if NANITE_USE_STRIP_INDICES
882   Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex]; ClusterDiskHeader.IndexDataOffset = NextOffset; ClusterDiskHeader.NumPrevNewVerticesBeforeDwords = Cluster.StripDesc.NumPrevNewVerticesBeforeDwords; ClusterDiskHeader.NumPrevRefVerticesBeforeDwords = Cluster.StripDesc.NumPrevRefVerticesBeforeDwords; NextOffset += Cluster.StripIndexData.Num(); })
894   Объявляет — const uint32 Size = NextOffset - StartOffset;
895   Вызывает check((uint32)Streams.Index.Num() == Size)
896   Вызывает PageWriter.Append(Streams.Index)
897   Вызывает PageWriter.Align(sizeof(uint32))
899   Записывает в StripBitmaskOffset значение PageWriter.Offset()
900   Вызывает PageWriter.Append(Streams.StripBitmask)
902   Ветка препроцессора — #else
903     Цикл — for (uint32 i = 0; i < Page.NumClusters; i++)
905       Записывает в ClusterDiskHeaders[i].IndexDataOffset значение NextOffset
906       Обновляет NextOffset операцией += с PackedClusters[i].GetNumTris() * 3
908     Вызывает PageWriter.Align(sizeof(uint32))
910     Объявляет — const uint32 Size = NextOffset - StartOffset;
911     Вызывает check(Size == Streams.IndexData.NumBytes())
912     Вызывает PageWriter.Append(Streams.IndexData)
918 Объявляет — const uint32 StartOffset = PageWriter.Offset();
919 Объявляет — uint32 NextOffset = StartOffset;
920 Цикл — for (uint32 i = 0; i < Page.NumClusters; i++)
922   Записывает в ClusterDiskHeaders[i].PageClusterMapOffset значение NextOffset
923   Обновляет NextOffset операцией += с NumPageClusterPairsPerCluster[i] * sizeof(uint32)
925 Объявляет — const uint32 Size = NextOffset - StartOffset;
926 Вызывает check(Streams.PageClusterPair.NumBytes() == Size)
927 Вызывает check(IsAligned(Size, 4))
928 Вызывает PageWriter.Append(Streams.PageClusterPair)
932 Объявляет — const uint32 VertexRefBitmaskOffset = PageWriter.Offset();
934 Вызывает check(Streams.VertexRefBitmask.NumBytes() == Page.NumClusters * (NANITE_MAX_CLUSTER_VERTICES / 8))
935 Вызывает PageWriter.Append(Streams.VertexRefBitmask)
940 Объявляет — const uint32 StartOffset = PageWriter.Offset();
941 Объявляет — uint32 NextOffset = StartOffset;
942 Цикл — for (uint32 i = 0; i < Page.NumClusters; i++)
944   Объявляет — const uint32 NumVertexRefs = PackedClusters[i].GetNumVerts() - CodedVerticesPerCluster[i];
945   Записывает в ClusterDiskHeaders[i].VertexRefDataOffset значение NextOffset
946   Записывает в ClusterDiskHeaders[i].NumVertexRefs значение NumVertexRefs
947   Обновляет NextOffset операцией += с NumVertexRefs
949 Объявляет — const uint32 Size = NextOffset - StartOffset;
950 Объявляет — uint8* VertexRefs = PageWriter.Append_Ptr<uint8>(Size * 2);
951 Вызывает PageWriter.Align(sizeof(uint32))
954 Цикл — for (int32 i = 0; i < Streams.VertexRef.Num(); i++)
956   Записывает в VertexRefs[i] значение Streams.VertexRef[i] >> 8
957   Записывает в VertexRefs[i + Streams.VertexRef.Num()] значение Streams.VertexRef[i] & 0xFF
963 Объявляет — const uint32 StartOffset = PageWriter.Offset();
964 Объявляет — uint32 NextLowOffset = StartOffset;
965 Объявляет — uint32 NextMidOffset = NextLowOffset + Streams.LowByte.Num();
966 Объявляет — uint32 NextHighOffset = NextMidOffset + Streams.MidByte.Num();
967 Цикл — for (uint32 i = 0; i < Page.NumClusters; i++)
969   Записывает в ClusterDiskHeaders[i].LowBytesOffset значение NextLowOffset
970   Записывает в ClusterDiskHeaders[i].MidBytesOffset значение NextMidOffset
971   Записывает в ClusterDiskHeaders[i].HighBytesOffset значение NextHighOffset
972   Обновляет NextLowOffset операцией += с ByteStreamCounters[i].Low
973   Обновляет NextMidOffset операцией += с ByteStreamCounters[i].Mid
974   Обновляет NextHighOffset операцией += с ByteStreamCounters[i].High
977 Объявляет — const uint32 Size = NextHighOffset - StartOffset;
978 Вызывает check(Size == Streams.LowByte.Num() + Streams.MidByte.Num() + Streams.HighByte.Num())
980 Вызывает PageWriter.Append(Streams.LowByte)
981 Вызывает PageWriter.Append(Streams.MidByte)
982 Вызывает PageWriter.Append(Streams.HighByte)
985 Объявляет — const uint32 NumRawFloat4Bytes = RawFloat4EndOffset - RawFloat4StartOffset;
986 Вызывает check(IsAligned(NumRawFloat4Bytes, 16))
990 Объявляет — FPageDiskHeader PageDiskHeader;
991 Записывает в PageDiskHeader.NumClusters значение Page.NumClusters
992 Записывает в PageDiskHeader.NumRawFloat4s значение NumRawFloat4Bytes / 16u
993 Записывает в PageDiskHeader.NumVertexRefs значение Streams.VertexRef.Num()
994 Записывает в PageDiskHeader.StripBitmaskOffset значение StripBitmaskOffset
995 Записывает в PageDiskHeader.VertexRefBitmaskOffset значение VertexRefBitmaskOffset
996 Вызывает FMemory::Memcpy(PageResult.GetData() + PageDiskHeaderOffset, &PageDiskHeader, sizeof(PageDiskHeader))
1000 Вызывает FMemory::Memcpy(PageResult.GetData() + ClusterDiskHeadersOffset, ClusterDiskHeaders.GetData(), ClusterDiskHeaders.NumBytes())
1002 Вызывает PageWriter.Align(sizeof(uint32))
```

<a id="sym-959159"></a>

## Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 623 · function

```
Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40302(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 623–722

```
622 Захват лямбды — [&]
624 Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
625 Объявляет — const FEncodingInfo& EncodingInfo = EncodingInfos[ClusterIndex];
626 Объявляет — const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0;
628 Объявляет — FPackedCluster& PackedCluster = PackedClusters[LocalClusterIndex];
629 Вызывает PackCluster(PackedCluster, Cluster, EncodingInfos[ClusterIndex], Cluster.Verts.Format.bHasTangents, Cluster.Verts.Format.bHasCurveRadius, Cluster.Verts.Format.NumTexCoords)
631 Вызывает check(IsAligned(GpuSectionOffsets.Index, 4))
632 Вызывает check(IsAligned(GpuSectionOffsets.Position, 4))
633 Вызывает check(IsAligned(GpuSectionOffsets.Attribute, 4))
634 Вызывает PackedCluster.SetIndexOffset(GpuSectionOffsets.Index)
635 Вызывает PackedCluster.SetPositionOffset(GpuSectionOffsets.Position)
636 Вызывает PackedCluster.SetAttributeOffset(GpuSectionOffsets.Attribute)
637 Вызывает PackedCluster.SetDecodeInfoOffset(GpuSectionOffsets.DecodeInfo)
638 Вызывает PackedCluster.SetHasSkinning(bSkinnedCluster)
640 Если (bSkinnedCluster)
642   Объявляет — FPackedBoneInfluenceHeader& PackedBoneInfluenceHeader = PackedBoneInfluenceHeaders[LocalClusterIndex];
643   Вызывает PackBoneInfluenceHeader(PackedBoneInfluenceHeader, EncodingInfo.BoneInfluence)
644   Вызывает check(IsAligned(GpuSectionOffsets.BoneInfluence, 4))
645   Вызывает PackedBoneInfluenceHeader.SetDataOffset(GpuSectionOffsets.BoneInfluence)
648 Если ( Cluster.Bricks.Num() > 0 )
650   Вызывает PackedCluster.SetBrickDataOffset( GpuSectionOffsets.BrickData )
651   Вызывает PackedCluster.SetBrickDataNum( Cluster.Bricks.Num() )
654   Цикл — for( uint32 BrickIndex = 0; BrickIndex < (uint32)Cluster.Bricks.Num(); BrickIndex++ )
656     Объявляет — const FCluster::FBrick& Brick = Cluster.Bricks[BrickIndex];
658     Объявляет — FPackedBrick PackedBrick;
659     Объявляет — const uint32 BoneIndex = EncodingInfo.BoneInfluence.BrickBoneIndices.Num() ? EncodingInfo.BoneInfluence.BrickBoneIndices[BrickIndex] : 0u;
660     Вызывает PackBrick(PackedBrick, Brick, BoneIndex)
661     Вызывает Streams.Brick.Append( (uint8*)&PackedBrick, sizeof(PackedBrick))
667 Если ( Cluster.ExtendedData.Num() > 0 )
669   Вызывает PackedCluster.SetExtendedDataOffset( GpuSectionOffsets.ExtendedData )
670   Вызывает PackedCluster.SetExtendedDataNum( Cluster.ExtendedData.Num() )
671   Вызывает Streams.Extended.Append( Cluster.ExtendedData )
674 Записывает в PackedCluster.PackedMaterialInfo значение PackMaterialInfo(Cluster, Streams.MaterialRange, MaterialTableStartOffsetInDwords)
676 Если ( Cluster.NumTris )
678   Объявляет — TArray<uint32> LocalVertReuseBatchInfo;
679   Вызывает PackVertReuseBatchInfo(MakeArrayView(Cluster.MaterialRanges), LocalVertReuseBatchInfo)
681   Вызывает PackedCluster.SetVertResourceBatchInfo(LocalVertReuseBatchInfo, GpuSectionOffsets.VertReuseBatchInfo, Cluster.MaterialRanges.Num())
682   Если (Cluster.MaterialRanges.Num() > 3)
684     Вызывает Streams.VertReuseBatchInfo.Append(MoveTemp(LocalVertReuseBatchInfo))
688 Если (Cluster.NumCurves)
693 Если ( Cluster.NumTris == 0 && Cluster.NumCurves == 0)
695   Перебор — for( const FMaterialRange& Range : Cluster.MaterialRanges )
697     Обновляет PageVoxelMaterialMask операцией |= с 1ull << Range.MaterialIndex
701 Обновляет GpuSectionOffsets операцией += с EncodingInfo.GpuSizes
703 Объявляет — const uint32 PrevLow = Streams.LowByte.Num();
704 Объявляет — const uint32 PrevMid = Streams.MidByte.Num();
705 Объявляет — const uint32 PrevHigh = Streams.HighByte.Num();
707 Объявляет — const FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex];
708 Объявляет — const uint32 DependenciesNum = (PageStreamingState.Flags & NANITE_PAGE_FLAG_RELATIVE_ENCODING) ? PageStreamingState.DependenciesNum : 0u;
709 Объявляет — const TArrayView<uint16> PageDependencies = TArrayView<uint16>(Resources.PageDependencies.GetData() + PageStreamingState.DependenciesStart, DependenciesNum);
710 Объявляет — const uint32 PrevPageClusterPairs = Streams.PageClusterPair.Num();
711 Объявляет — uint32 NumCodedVertices = 0;
712 Вызывает EncodeGeometryData( LocalClusterIndex, Cluster, EncodingInfo, PageDependencies, PageVertexMaps, UniqueVertices, NumCodedVertices, Streams )
716 Записывает в ByteStreamCounters[LocalClusterIndex].Low значение Streams.LowByte.Num() - PrevLow
717 Записывает в ByteStreamCounters[LocalClusterIndex].Mid значение Streams.MidByte.Num() - PrevMid
718 Записывает в ByteStreamCounters[LocalClusterIndex].High значение Streams.HighByte.Num() - PrevHigh
720 Записывает в NumPageClusterPairsPerCluster[LocalClusterIndex] значение Streams.PageClusterPair.Num() - PrevPageClusterPairs
721 Записывает в CodedVerticesPerCluster[LocalClusterIndex] значение uint16(NumCodedVertices)
```

<a id="sym-959160"></a>

## Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40402

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 793 · function

```
Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40402(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 793–801

```
792 Захват лямбды — [&]
794 Объявляет — const TArray<FClusterBoneInfluence>& ClusterBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.ClusterBoneInfluences;
796 Объявляет — const uint32 NumInfluences = FMath::Min((uint32)ClusterBoneInfluences.Num(), Page.MaxClusterBoneInfluences);
797 Цикл — for (uint32 i = 0; i < NumInfluences; i++)
799   Записывает в Ptr[Page.NumClusters * i + LocalClusterIndex] значение ClusterBoneInfluences[i]
```

<a id="sym-959161"></a>

## Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40502

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 813 · function

```
Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40502(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 813–821

```
812 Захват лямбды — [&]
814 Объявляет — const TArray<FPackedVoxelBoneInfluence>& VoxelBoneInfluences = EncodingInfos[ClusterIndex].BoneInfluence.VoxelBoneInfluences;
816 Объявляет — const uint32 NumInfluences = FMath::Min((uint32)VoxelBoneInfluences.Num(), Page.MaxVoxelBoneInfluences);
817 Цикл — for (uint32 k = 0; k < NumInfluences; k++)
819   Записывает в Ptr[Page.NumClusters * k + LocalClusterIndex] значение VoxelBoneInfluences[k].Weight_BoneIndex
```

<a id="sym-959162"></a>

## Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40602

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 850 · function

```
Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40602(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 850–869

```
849 Захват лямбды — [&]
851 Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
852 Объявляет — const bool bSkinnedCluster = bHasSkinning && Cluster.Verts.Format.NumBoneInfluences > 0;
854 Объявляет — FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex];
855 Записывает в ClusterDiskHeader.DecodeInfoOffset значение PageWriter.Offset()
857 Объявляет — FPackedUVHeader* UVHeaders = PageWriter.Append_Ptr<FPackedUVHeader>(Cluster.Verts.Format.NumTexCoords);
859 Цикл — for (uint32 i = 0; i < Cluster.Verts.Format.NumTexCoords; i++)
861   Вызывает PackUVHeader(UVHeaders[i], EncodingInfos[ClusterIndex].UVs[i])
864 Если (bSkinnedCluster)
866   Объявляет — FPackedBoneInfluenceHeader* BoneInfluenceHeader = PageWriter.Append_Ptr<FPackedBoneInfluenceHeader>(1);
867   Записывает в *BoneInfluenceHeader значение PackedBoneInfluenceHeaders[LocalClusterIndex]
```

<a id="sym-959163"></a>

## Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40702

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 883 · function

```
Nanite::WritePages::__anon53ae40f40202::__anon53ae40f40702(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 883–892

```
882 Захват лямбды — [&]
884 Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
886 Объявляет — FClusterDiskHeader& ClusterDiskHeader = ClusterDiskHeaders[LocalClusterIndex];
887 Записывает в ClusterDiskHeader.IndexDataOffset значение NextOffset
888 Записывает в ClusterDiskHeader.NumPrevNewVerticesBeforeDwords значение Cluster.StripDesc.NumPrevNewVerticesBeforeDwords
889 Записывает в ClusterDiskHeader.NumPrevRefVerticesBeforeDwords значение Cluster.StripDesc.NumPrevRefVerticesBeforeDwords
891 Обновляет NextOffset операцией += с Cluster.StripIndexData.Num()
```

<a id="sym-959164"></a>

## Nanite::RemoveDegenerateTriangles

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1084 · function

```
void Nanite::RemoveDegenerateTriangles(FCluster & Cluster)
```

AST · строки 1084–1109

```
1086 Объявляет — uint32 NumOldTriangles = Cluster.NumTris;
1087 Объявляет — uint32 NumNewTriangles = 0;
1089 Цикл — for (uint32 OldTriangleIndex = 0; OldTriangleIndex < NumOldTriangles; OldTriangleIndex++)
1091   Объявляет — uint32 i0 = Cluster.Indexes[OldTriangleIndex * 3 + 0];
1092   Объявляет — uint32 i1 = Cluster.Indexes[OldTriangleIndex * 3 + 1];
1093   Объявляет — uint32 i2 = Cluster.Indexes[OldTriangleIndex * 3 + 2];
1094   Объявляет — uint32 mi = Cluster.MaterialIndexes[OldTriangleIndex];
1096   Если (i0 != i1 && i0 != i2 && i1 != i2)
1098     Записывает в Cluster.Indexes[NumNewTriangles * 3 + 0] значение i0
1099     Записывает в Cluster.Indexes[NumNewTriangles * 3 + 1] значение i1
1100     Записывает в Cluster.Indexes[NumNewTriangles * 3 + 2] значение i2
1101     Записывает в Cluster.MaterialIndexes[NumNewTriangles] значение mi
1103     Операция — NumNewTriangles++
1106 Записывает в Cluster.NumTris значение NumNewTriangles
1107 Вызывает Cluster.Indexes.SetNum(NumNewTriangles * 3)
1108 Вызывает Cluster.MaterialIndexes.SetNum(NumNewTriangles)
```

<a id="sym-959165"></a>

## Nanite::RemoveDegenerateTriangles

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1111 · function

```
void Nanite::RemoveDegenerateTriangles(TArray<FCluster> & Clusters)
```

AST · строки 1111–1119

```
1113 Вызывает ParallelFor(TEXT("NaniteEncode.RemoveDegenerateTriangles.PF"), Clusters.Num(), 512, [&]( uint32 ClusterIndex ) { if( Clusters[ ClusterIndex ].NumTris ) RemoveDegenerateTriangles( Clusters[ ClusterIndex ] ); } )
```

<a id="sym-959166"></a>

## Nanite::RemoveDegenerateTriangles::__anon53ae40f40802

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1115 · function

```
Nanite::RemoveDegenerateTriangles::__anon53ae40f40802( uint32 ClusterIndex )
```

Лямбда AST · строки 1115–1118

```
1114 Захват лямбды — [&]
1116 Если ( Clusters[ ClusterIndex ].NumTris )
1117   Вызывает RemoveDegenerateTriangles( Clusters[ ClusterIndex ] )
```

<a id="sym-959167"></a>

## Nanite::CalculateMaxRootPages

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1121 · function

```
uint32 Nanite::CalculateMaxRootPages(uint32 TargetResidencyInKB)
```

AST · строки 1121–1125

```
1123 Объявляет — const uint64 SizeInBytes = uint64(TargetResidencyInKB) << 10;
1124 Возвращает (uint32)FMath::Clamp((SizeInBytes + NANITE_ROOT_PAGE_GPU_SIZE - 1u) >> NANITE_ROOT_PAGE_GPU_SIZE_BITS, 1llu, (uint64)MAX_uint32)
```

<a id="sym-959168"></a>

## Nanite::EncodeAssemblyData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1127 · function

```
void Nanite::EncodeAssemblyData(const FClusterDAG & ClusterDAG,FResources & Resources)
```

AST · строки 1127–1173

```
1129 Объявляет — const int32 NumTransforms = ClusterDAG.AssemblyInstanceData.Num();
1130 Если (NumTransforms > 0)
1134   Вызывает check(NumTransforms <= NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS)
1135   Вызывает Resources.AssemblyTransforms.SetNumUninitialized(NumTransforms)
1136   Цикл — for( int i = 0; i < NumTransforms; i++ )
1138     Вызывает TransposeTransform( Resources.AssemblyTransforms[i], ClusterDAG.AssemblyInstanceData[i].Transform )
1141   Если (ClusterDAG.AssemblyBoneInfluences.Num() > 0)
1144     Вызывает Resources.AssemblyBoneAttachmentData.Reserve(NumTransforms + ClusterDAG.AssemblyBoneInfluences.Num())
1145     Вызывает Resources.AssemblyBoneAttachmentData.SetNumUninitialized(NumTransforms)
1146     Цикл — for (int i = 0; i < NumTransforms; i++)
1148       Объявляет — const FAssemblyInstanceData& InstanceData = ClusterDAG.AssemblyInstanceData[i];
1150       Объявляет — uint32 PackedHeader = InstanceData.NumBoneInfluences << 24u;
1151       Если (InstanceData.NumBoneInfluences == 1)
1154         Объявляет — const FVector2f& BoneInfluence = ClusterDAG.AssemblyBoneInfluences[InstanceData.FirstBoneInfluence];
1155         Обновляет PackedHeader операцией |= с (uint32(BoneInfluence.X) & 0xFFFFFFu)
1157       Иначе
1157         Если (InstanceData.NumBoneInfluences > 1)
1159           Объявляет — const uint32 InfluenceOffset = Resources.AssemblyBoneAttachmentData.Num() - NumTransforms;
1160           Обновляет PackedHeader операцией |= с (InfluenceOffset & 0xFFFFFu)
1162           Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < InstanceData.NumBoneInfluences; ++ InfluenceIndex)
1164             Объявляет — const FVector2f& BoneInfluence = ClusterDAG.AssemblyBoneInfluences[InstanceData.FirstBoneInfluence + InfluenceIndex];
1165             Вызывает Resources.AssemblyBoneAttachmentData.Emplace((uint32(BoneInfluence.X) << 8u) | (uint32(BoneInfluence.Y) & 0xFFu))
1169       Записывает в Resources.AssemblyBoneAttachmentData[i] значение PackedHeader
```

<a id="sym-959169"></a>

## Nanite::FCachedPos::operator ==

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1179 · function

```
bool Nanite::FCachedPos::operator ==(const FCachedPos & In) const
```

Результат определяет оператор == для левого операнда In.Position и правого операнда Position.

AST · строки 1179–1179

```
1179 Возвращает In.Position == Position
```

<a id="sym-959170"></a>

## Nanite::GetTypeHash

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1182 · function

```
uint32 Nanite::GetTypeHash(const FCachedPos & In)
```

AST · строки 1182–1185

```
1184 Возвращает HashCombine(HashCombine(::GetTypeHash(In.Position.X), ::GetTypeHash(In.Position.Y)), ::GetTypeHash(In.Position.Z))
```

<a id="sym-959171"></a>

## Nanite::FPositionCache::Reserve

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1191 · function

```
void Nanite::FPositionCache::Reserve(uint32 Num)
```

Передаёт управление Positions.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 1191–1191

```
1191 Вызывает Positions.Reserve(Num)
```

<a id="sym-959172"></a>

## Nanite::FPositionCache::Add

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1192 · function

```
void Nanite::FPositionCache::Add(const FVector3f & InPos,uint32 InCIdx)
```

Передаёт управление Positions.Add с аргументами {InPos, InCIdx}. Сам вызов записан как отдельная инструкция.

AST · строки 1192–1192

```
1192 Вызывает Positions.Add({InPos, InCIdx})
```

<a id="sym-959173"></a>

## Nanite::FPositionCache::Exists

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1193 · function

```
int32 Nanite::FPositionCache::Exists(FVector3f In) const
```

AST · строки 1193–1201

```
1195 Объявляет — int32 Out = INDEX_NONE;
1196 Если (const FCachedPos* Pos = Positions.Find({In, 0}))
1198   Записывает в Out значение Pos->ClusterIndex
1200 Возвращает Out
```

<a id="sym-959174"></a>

## Nanite::BuildCurveHierarchyData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1204 · function

```
void Nanite::BuildCurveHierarchyData(FClusterDAG & ClusterDAG)
```

AST · строки 1204–1409

```
1206 Объявляет — auto IsCurve = [&ClusterDAG](const FClusterGroup& InGroup) { return InGroup.Children.Num() > 0 && InGroup.Children[0].GetCluster(ClusterDAG).IsCurve(); };
1214 Операция — struct FData { struct FMipLevelClusters { int32 MipLevel = -1; FPositionCache PositionCache; TArray<FClusterRef> ClusterRefs; }; struct FMesh { TArray<FMipLevelClusters> MipLevelClusters; }; TArray<FMesh> Meshes; }
1231 Объявляет — FData Data;
1232 Вызывает Data.Meshes.SetNum(ClusterDAG.MeshInput.Num())
1233 Перебор — for (const FClusterGroup& Group : ClusterDAG.Groups)
1235   Если (Group.bRoot && IsCurve(Group))
1237     Объявляет — FData::FMesh& Mesh = Data.Meshes[Group.MeshIndex];
1238     Вызывает Mesh.MipLevelClusters.SetNum(Group.MipLevel + 1)
1239     Цикл — for (int32 MipIt = 0; MipIt <= Group.MipLevel; ++MipIt)
1241       Объявляет — const uint32 RoughEstimateNumClusterGroupPerMip = FMath::DivideAndRoundUp(uint32(ClusterDAG.Clusters.Num()), 1u << MipIt);
1242       Вызывает Mesh.MipLevelClusters[MipIt].ClusterRefs.Reserve(RoughEstimateNumClusterGroupPerMip)
1243       Записывает в Mesh.MipLevelClusters[MipIt].MipLevel значение MipIt
1247 Перебор — for (FClusterGroup& Group : ClusterDAG.Groups)
1249   Если (IsCurve(Group))
1251     Вызывает Data.Meshes[Group.MeshIndex].MipLevelClusters[Group.MipLevel].ClusterRefs.Append(Group.Children)
1255 Операция — #define CURVE_USE_GROUP_ERROR 1
1257 Объявляет — const EParallelForFlags ParallelFlags = EParallelForFlags::None;
1258 Перебор — for (FData::FMesh& Mesh : Data.Meshes)
1261   Вызывает ParallelFor(TEXT("NaniteEncode.CurvePositionCache.PF"), Mesh.MipLevelClusters.Num(), 1, [&](int32 MipLevel) { FData::FMipLevelClusters& Group = Mesh.MipLevelClusters[MipLevel]; const uint32 RootCount = Group.ClusterRefs.Num() * 64u; // 64u curves per cluster in average Group.PositionCache.Reserve(RootCount); for (const FClusterRef& ClusterRef : Group.ClusterRefs) { const FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG); for (const FCurveIndex& CurveIndex : Cluster.CurveIndexes) { const FVector3f& P = Cluster.Verts.GetPosition(CurveIndex.Offset); Group.PositionCache.Add(P, ClusterRef.ClusterIndex); } } }, ParallelFlags)
1279   Перебор — for (FData::FMipLevelClusters& Group : Mesh.MipLevelClusters)
1281     Объявляет — const bool bIsRoot = Group.MipLevel + 1 == Mesh.MipLevelClusters.Num();
1282     Если (bIsRoot)
1284       Перебор — for (const FClusterRef& ClusterRef : Group.ClusterRefs)
1286         Объявляет — FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG);
1287         Записывает в Cluster.CurveFadingIndex значение Cluster.CurveIndexes.Num()
1288         Ветка препроцессора — #if !CURVE_USE_GROUP_ERROR
1289           Записывает в Cluster.ParentLODError значение Cluster.LODError
1290           Записывает в Cluster.ParentSphereBoundRadius значение Cluster.SphereBounds.W
1294     Иначе
1296       Вызывает ParallelFor( TEXT("NaniteEncode.CurveVisibleCurve.PF"), Group.ClusterRefs.Num(), 1, [&]( int32 ClusterRefIndex ) { const FPositionCache& Cache = Mesh.MipLevelClusters[Group.MipLevel+1].PositionCache; const FClusterRef& ClusterRef = Group.ClusterRefs[ClusterRefIndex]; FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG); const uint32 NumCurves = Cluster.CurveIndexes.Num(); // Split curves in two groups: being present or not in its parents TArray<uint32> CurveToShuffle, CurveToCopy; CurveToShuffle.Reserve(NumCurves); CurveToCopy.Reserve(NumCurves); #if !CURVE_USE_GROUP_ERROR bool bIsParentDataInitialized = false; float ParentLODError = 0; float ParentSphereBoundRadius = 0; #endif for (uint32 CurveIt = 0; CurveIt < NumCurves; ++CurveIt) { const FCurveIndex& SrcCurveIndex = Cluster.CurveIndexes[CurveIt]; const FVector3f& P = Cluster.Verts.GetPosition(SrcCurveIndex.Offset); const int32 ParentClusterIndex = Cache.Exists(P); if (ParentClusterIndex != INDEX_NONE) { CurveToCopy.Add(CurveIt); #if !CURVE_USE_GROUP_ERROR // Extract parent cluster's LOD error and sphere bound radius const FCluster& ParentCluster = ClusterDAG.Clusters[ParentClusterIndex]; ParentLODError = FMath::Max(ParentLODError, ParentCluster.LODError); ParentSphereBoundRadius = FMath::Max(ParentSphereBoundRadius, ParentCluster.SphereBounds.W); bIsParentDataInitialized = true; #endif } else { CurveToShuffle.Add(CurveIt); } } // * Insert persistent curves at the begining // * Insert faded curves at the end FVertexArray DstVerts(Cluster.Verts.Format); DstVerts.AddUninitialized(Cluster.Verts.Num()); TArray<int32> DstMaterialIndexes; DstMaterialIndexes.Reserve(NumCurves); TArray<FCurveIndex> DstCurveIndexes; DstCurveIndexes.Reserve(NumCurves); uint32 DstVertIndex = 0; auto CopyCurves = [&DstVertIndex, &DstVerts, &DstCurveIndexes, &DstMaterialIndexes, &Cluster](const TArray<uint32>& InSrcCurveIndexes) { for (uint32 SrcCurveIt : InSrcCurveIndexes) { const FCurveIndex& SrcCurveIndex = Cluster.CurveIndexes[SrcCurveIt]; FCurveIndex& DstCurveIndex = DstCurveIndexes.AddDefaulted_GetRef(); DstCurveIndex.Offset = DstVertIndex; DstCurveIndex.Count = SrcCurveIndex.Count; DstMaterialIndexes.Add(Cluster.MaterialIndexes[SrcCurveIt]); for (uint32 PointIt = 0; PointIt < SrcCurveIndex.Count; ++PointIt) { const uint32 SrcVertIndex = SrcCurveIndex.Offset + PointIt; DstVerts.GetPosition(DstVertIndex) = Cluster.Verts.GetPosition(SrcVertIndex); DstVerts.CopyAttributes(DstVertIndex, SrcVertIndex, Cluster.Verts); ++DstVertIndex; } } }; // Persistent curves CopyCurves(CurveToCopy); // Faded curves FRandomStream RandomStream; RandomStream.Initialize(0); Algo::RandomShuffle(CurveToShuffle, RandomStream); CopyCurves(CurveToShuffle); Cluster.Verts = DstVerts; Cluster.CurveIndexes = DstCurveIndexes; Cluster.CurveFadingIndex = CurveToCopy.Num(); Cluster.MaterialIndexes = DstMaterialIndexes; #if !CURVE_USE_GROUP_ERROR Cluster.ParentLODError = ParentLODError; Cluster.ParentSphereBoundRadius = ParentSphereBoundRadius; check(bIsParentDataInitialized); #endif }, ParallelFlags)
1394 Ветка препроцессора — #if CURVE_USE_GROUP_ERROR
1395   Перебор — for (FClusterGroup& Group : ClusterDAG.Groups)
1397     Если (IsCurve(Group))
1399       Перебор — for (FClusterRef& ClusterRef : Group.Children)
1401         Объявляет — FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG);
1402         Вызывает check(Cluster.LODError <= Group.ParentLODError)
1403         Записывает в Cluster.ParentLODError значение Group.ParentLODError
1404         Записывает в Cluster.ParentSphereBoundRadius значение Group.Bounds.W
```

<a id="sym-959175"></a>

## Nanite::BuildCurveHierarchyData::__anon53ae40f40902

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1207 · function

```
Nanite::BuildCurveHierarchyData::__anon53ae40f40902(const FClusterGroup& InGroup)
```

Лямбда AST · строки 1207–1209

```
1206 Захват лямбды — [&ClusterDAG]
1208 Возвращает InGroup.Children.Num() > 0 && InGroup.Children[0].GetCluster(ClusterDAG).IsCurve()
```

<a id="sym-959176"></a>

## Nanite::BuildCurveHierarchyData::__anon53ae40f40a02

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1262 · function

```
Nanite::BuildCurveHierarchyData::__anon53ae40f40a02(int32 MipLevel)
```

Лямбда AST · строки 1262–1276

```
1261 Захват лямбды — [&]
1263 Объявляет — FData::FMipLevelClusters& Group = Mesh.MipLevelClusters[MipLevel];
1264 Объявляет — const uint32 RootCount = Group.ClusterRefs.Num() * 64u;
1265 Вызывает Group.PositionCache.Reserve(RootCount)
1267 Перебор — for (const FClusterRef& ClusterRef : Group.ClusterRefs)
1269   Объявляет — const FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG);
1270   Перебор — for (const FCurveIndex& CurveIndex : Cluster.CurveIndexes)
1272     Объявляет — const FVector3f& P = Cluster.Verts.GetPosition(CurveIndex.Offset);
1273     Вызывает Group.PositionCache.Add(P, ClusterRef.ClusterIndex)
```

<a id="sym-959177"></a>

## Nanite::BuildCurveHierarchyData::__anon53ae40f40b02

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1297 · function

```
Nanite::BuildCurveHierarchyData::__anon53ae40f40b02( int32 ClusterRefIndex )
```

Лямбда AST · строки 1297–1387

```
1296 Захват лямбды — [&]
1298 Объявляет — const FPositionCache& Cache = Mesh.MipLevelClusters[Group.MipLevel+1].PositionCache;
1299 Объявляет — const FClusterRef& ClusterRef = Group.ClusterRefs[ClusterRefIndex];
1301 Объявляет — FCluster& Cluster = ClusterRef.GetCluster(ClusterDAG);
1302 Объявляет — const uint32 NumCurves = Cluster.CurveIndexes.Num();
1305 Объявляет — TArray<uint32> CurveToShuffle, CurveToCopy;
1306 Вызывает CurveToShuffle.Reserve(NumCurves)
1307 Вызывает CurveToCopy.Reserve(NumCurves)
1309 Ветка препроцессора — #if !CURVE_USE_GROUP_ERROR
1310   Объявляет — bool bIsParentDataInitialized = false;
1311   Объявляет — float ParentLODError = 0;
1312   Объявляет — float ParentSphereBoundRadius = 0;
1314 Цикл — for (uint32 CurveIt = 0; CurveIt < NumCurves; ++CurveIt)
1316   Объявляет — const FCurveIndex& SrcCurveIndex = Cluster.CurveIndexes[CurveIt];
1317   Объявляет — const FVector3f& P = Cluster.Verts.GetPosition(SrcCurveIndex.Offset);
1319   Объявляет — const int32 ParentClusterIndex = Cache.Exists(P);
1320   Если (ParentClusterIndex != INDEX_NONE)
1322     Вызывает CurveToCopy.Add(CurveIt)
1324     Ветка препроцессора — #if !CURVE_USE_GROUP_ERROR
1326       Объявляет — const FCluster& ParentCluster = ClusterDAG.Clusters[ParentClusterIndex];
1327       Записывает в ParentLODError значение FMath::Max(ParentLODError, ParentCluster.LODError)
1328       Записывает в ParentSphereBoundRadius значение FMath::Max(ParentSphereBoundRadius, ParentCluster.SphereBounds.W)
1329       Записывает в bIsParentDataInitialized значение true
1332   Иначе
1334     Вызывает CurveToShuffle.Add(CurveIt)
1340 Объявляет — FVertexArray DstVerts(Cluster.Verts.Format);
1341 Вызывает DstVerts.AddUninitialized(Cluster.Verts.Num())
1343 Объявляет — TArray<int32> DstMaterialIndexes;
1344 Вызывает DstMaterialIndexes.Reserve(NumCurves)
1346 Объявляет — TArray<FCurveIndex> DstCurveIndexes;
1347 Вызывает DstCurveIndexes.Reserve(NumCurves)
1349 Объявляет — uint32 DstVertIndex = 0;
1350 Объявляет — auto CopyCurves = [&DstVertIndex, &DstVerts, &DstCurveIndexes, &DstMaterialIndexes, &Cluster](const TArray<uint32>& InSrcCurveIndexes) { for (uint32 SrcCurveIt : InSrcCurveIndexes) { const FCurveIndex& SrcCurveIndex = Cluster.CurveIndexes[SrcCurveIt]; FCurveIndex& DstCurveIndex = DstCurveIndexes.AddDefaulted_GetRef(); DstCurveIndex.Offset = DstVertIndex; DstCurveIndex.Count = SrcCurveIndex.Count; DstMaterialIndexes.Add(Cluster.MaterialIndexes[SrcCurveIt]); for (uint32 PointIt = 0; PointIt < SrcCurveIndex.Count; ++PointIt) { const uint32 SrcVertIndex = SrcCurveIndex.Offset + PointIt; DstVerts.GetPosition(DstVertIndex) = Cluster.Verts.GetPosition(SrcVertIndex); DstVerts.CopyAttributes(DstVertIndex, SrcVertIndex, Cluster.Verts); ++DstVertIndex; } } };
1370 Вызывает CopyCurves(CurveToCopy)
1373 Объявляет — FRandomStream RandomStream;
1374 Вызывает RandomStream.Initialize(0)
1375 Вызывает Algo::RandomShuffle(CurveToShuffle, RandomStream)
1376 Вызывает CopyCurves(CurveToShuffle)
1378 Записывает в Cluster.Verts значение DstVerts
1379 Записывает в Cluster.CurveIndexes значение DstCurveIndexes
1380 Записывает в Cluster.CurveFadingIndex значение CurveToCopy.Num()
1381 Записывает в Cluster.MaterialIndexes значение DstMaterialIndexes
1382 Ветка препроцессора — #if !CURVE_USE_GROUP_ERROR
1383   Записывает в Cluster.ParentLODError значение ParentLODError
1384   Записывает в Cluster.ParentSphereBoundRadius значение ParentSphereBoundRadius
1385   Вызывает check(bIsParentDataInitialized)
```

<a id="sym-959178"></a>

## Nanite::BuildCurveHierarchyData::__anon53ae40f40b02::__anon53ae40f40c02

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1351 · function

```
Nanite::BuildCurveHierarchyData::__anon53ae40f40b02::__anon53ae40f40c02(const TArray<uint32>& InSrcCurveIndexes)
```

Лямбда AST · строки 1351–1367

```
1350 Захват лямбды — [&DstVertIndex, &DstVerts, &DstCurveIndexes, &DstMaterialIndexes, &Cluster]
1352 Перебор — for (uint32 SrcCurveIt : InSrcCurveIndexes)
1354   Объявляет — const FCurveIndex& SrcCurveIndex = Cluster.CurveIndexes[SrcCurveIt];
1355   Объявляет — FCurveIndex& DstCurveIndex = DstCurveIndexes.AddDefaulted_GetRef();
1356   Записывает в DstCurveIndex.Offset значение DstVertIndex
1357   Записывает в DstCurveIndex.Count значение SrcCurveIndex.Count
1358   Вызывает DstMaterialIndexes.Add(Cluster.MaterialIndexes[SrcCurveIt])
1359   Цикл — for (uint32 PointIt = 0; PointIt < SrcCurveIndex.Count; ++PointIt)
1361     Объявляет — const uint32 SrcVertIndex = SrcCurveIndex.Offset + PointIt;
1362     Записывает в DstVerts.GetPosition(DstVertIndex) значение Cluster.Verts.GetPosition(SrcVertIndex)
1363     Вызывает DstVerts.CopyAttributes(DstVertIndex, SrcVertIndex, Cluster.Verts)
1364     Операция — ++DstVertIndex
```

<a id="sym-959179"></a>

## Nanite::Encode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.cpp, строка 1411 · function

```
bool Nanite::Encode(FResources & Resources,FClusterDAG & ClusterDAG,const FMeshNaniteSettings & Settings,uint32 NumMeshes,uint32 * OutTotalGPUSize)
```

AST · строки 1411–1547

```
1420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::EncodeAssemblyData)
1421 Вызывает EncodeAssemblyData( ClusterDAG, Resources )
1427 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::SanitizeVertexData)
1428 Перебор — for (FCluster& Cluster : ClusterDAG.Clusters)
1430   Вызывает Cluster.Verts.Sanitize()
1435 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildCurveHierarchyData)
1436 Вызывает BuildCurveHierarchyData(ClusterDAG)
1440 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::RemoveDegenerateTriangles)
1441 Вызывает RemoveDegenerateTriangles( ClusterDAG.Clusters )
1445 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildMaterialRanges)
1446 Вызывает BuildMaterialRanges( ClusterDAG.Clusters )
1450 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::ConstrainClusters)
1451 Вызывает ConstrainClusters( ClusterDAG.Groups, ClusterDAG.Clusters )
1454 Ветка препроцессора — #if DO_CHECK
1456   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::VerifyClusterConstraints)
1457   Вызывает VerifyClusterConstraints( ClusterDAG.Clusters )
1462 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildVertReuseBatches)
1463 Вызывает BuildVertReuseBatches(ClusterDAG.Clusters)
1467 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::CalculateQuantizedPositions)
1468 Записывает в Resources.PositionPrecision значение CalculateQuantizedPositionsUniformGrid( ClusterDAG.Clusters, Settings )
1472 Объявляет — int32 BoneWeightPrecision;
1476 Записывает в Resources.NormalPrecision значение (Settings.NormalPrecision < 0) ? 8 : FMath::Clamp(Settings.NormalPrecision, 0, NANITE_MAX_NORMAL_QUANTIZATION_BITS)
1478 Если (ClusterDAG.bHasTangents)
1480   Записывает в Resources.TangentPrecision значение (Settings.TangentPrecision < 0) ? 7 : FMath::Clamp(Settings.TangentPrecision, 0, NANITE_MAX_TANGENT_QUANTIZATION_BITS)
1482 Иначе
1484   Записывает в Resources.TangentPrecision значение 0
1487 Записывает в BoneWeightPrecision значение (Settings.BoneWeightPrecision < 0) ? 8u : (int32)FMath::Clamp(Settings.BoneWeightPrecision, 0, NANITE_MAX_BLEND_WEIGHT_BITS)
1490 Если (ClusterDAG.bHasSkinning)
1492   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::QuantizeBoneWeights)
1493   Вызывает QuantizeBoneWeights(ClusterDAG.Clusters, BoneWeightPrecision)
1497 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::PrintMaterialRangeStats)
1498 Вызывает PrintMaterialRangeStats( ClusterDAG.Clusters )
1501 Объявляет — TArray<FPage> Pages;
1502 Объявляет — TArray<FClusterGroupPart> GroupParts;
1503 Объявляет — TArray<FEncodingInfo> EncodingInfos;
1504 Объявляет — TArray<FPageFixups> PageFixups;
1507 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::CalculateEncodingInfos)
1508 Вызывает CalculateEncodingInfos(EncodingInfos, ClusterDAG.Clusters, Resources.NormalPrecision, Resources.TangentPrecision, BoneWeightPrecision)
1512 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::AssignClustersToPages)
1513 Объявляет — const uint32 MaxRootPages = CalculateMaxRootPages(Settings.TargetMinimumResidencyInKB);
1514 Если (!AssignClustersToPages(ClusterDAG, Resources.PageRangeLookup, EncodingInfos, Pages, GroupParts, MaxRootPages))
1516   Возвращает false
1518 Записывает в Resources.NumRootPages значение FMath::Min((uint32)Pages.Num(), MaxRootPages)
1522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::CalculateMeshBounds)
1523 Вызывает CalculateMeshBounds(ClusterDAG, Pages, GroupParts, Resources.MeshBounds)
1527 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::BuildHierarchyNodes)
1528 Вызывает BuildHierarchies(Resources, ClusterDAG, Pages, GroupParts, EncodingInfos, NumMeshes)
1532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::WritePages)
1533 Вызывает CalculatePageDependenciesAndFixups(Resources, PageFixups, Pages, ClusterDAG, GroupParts)
1537 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::CalculateFinalPageHierarchyDepth)
1538 Вызывает CalculateFinalPageHierarchyDepth(Resources, Pages)
1542 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::WritePages)
1543 Вызывает WritePages(Resources, Pages, ClusterDAG, GroupParts, EncodingInfos, PageFixups, ClusterDAG.bHasSkinning, OutTotalGPUSize)
1546 Возвращает true
```

<a id="sym-959180"></a>

## Nanite::BuildRayTracingData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.h, строка 18 · prototype

```
void Nanite::BuildRayTracingData(FResources & Resources,TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959293)

<a id="sym-959181"></a>

## Nanite::Encode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncode.h, строка 20 · prototype

```
bool Nanite::Encode(FResources & Resources,FClusterDAG & ClusterDAG,const FMeshNaniteSettings & Settings,uint32 NumMeshes,uint32 * OutTotalGPUSize)
```

[Разбор связанной реализации](symbols-0960.md#sym-959179)

<a id="sym-959182"></a>

## Nanite::ConstrainClusterFIFO

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 27 · function

```
void Nanite::ConstrainClusterFIFO(FCluster & Cluster)
```

AST · строки 27–218

```
29 Объявляет — uint32 NumOldTriangles = Cluster.NumTris;
30 Объявляет — uint32 NumOldVertices = Cluster.Verts.Num();
32 Объявляет — const uint32 MAX_CLUSTER_TRIANGLES_IN_DWORDS = (NANITE_MAX_CLUSTER_TRIANGLES + 31 ) / 32;
34 Объявляет — uint32 VertexToTriangleMasks[NANITE_MAX_CLUSTER_TRIANGLES * 3][MAX_CLUSTER_TRIANGLES_IN_DWORDS] = {};
37 Цикл — for( uint32 i = 0; i < NumOldTriangles; i++ )
39   Объявляет — uint32 i0 = Cluster.Indexes[ i * 3 + 0 ];
40   Объявляет — uint32 i1 = Cluster.Indexes[ i * 3 + 1 ];
41   Объявляет — uint32 i2 = Cluster.Indexes[ i * 3 + 2 ];
42   Вызывает check( i0 != i1 && i1 != i2 && i2 != i0 )
44   Обновляет VertexToTriangleMasks[ i0 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
45   Обновляет VertexToTriangleMasks[ i1 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
46   Обновляет VertexToTriangleMasks[ i2 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
49 Объявляет — uint32 TrianglesEnabled[ MAX_CLUSTER_TRIANGLES_IN_DWORDS ] = {};
50 Объявляет — uint32 TrianglesTouched[ MAX_CLUSTER_TRIANGLES_IN_DWORDS ] = {};
52 Объявляет — uint16 OptimizedIndices[NANITE_MAX_CLUSTER_TRIANGLES * 3 ];
54 Объявляет — uint32 NumNewVertices = 0;
55 Объявляет — uint32 NumNewTriangles = 0;
56 Объявляет — uint16 OldToNewVertex[NANITE_MAX_CLUSTER_TRIANGLES * 3];
57 Объявляет — uint16 NewToOldVertex[NANITE_MAX_CLUSTER_TRIANGLES * 3] = {};
58 Вызывает FMemory::Memset( OldToNewVertex, -1, sizeof( OldToNewVertex ) )
60 Объявляет — auto ScoreVertex = [ &OldToNewVertex, &NumNewVertices ] ( uint32 OldVertex ) { uint16 NewIndex = OldToNewVertex[ OldVertex ]; int32 CacheScore = 0; if( NewIndex != 0xFFFF ) { uint32 CachePosition = ( NumNewVertices - 1 ) - NewIndex; if( CachePosition < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) CacheScore = CacheWeightTable[ CachePosition ]; } return CacheScore; };
75 Объявляет — uint32 RangeStart = 0;
76 Перебор — for( FMaterialRange& MaterialRange : Cluster.MaterialRanges )
78   Вызывает check( RangeStart == MaterialRange.RangeStart )
79   Объявляет — uint32 RangeLength = MaterialRange.RangeLength;
82   Цикл — for( uint32 i = 0; i < MAX_CLUSTER_TRIANGLES_IN_DWORDS; i++ )
84     Объявляет — int32 RangeStartRelativeToDword = (int32)RangeStart - (int32)i * 32;
85     Объявляет — int32 BitStart = FMath::Max( RangeStartRelativeToDword, 0 );
86     Объявляет — int32 BitEnd = FMath::Max( RangeStartRelativeToDword + (int32)RangeLength, 0 );
87     Объявляет — uint32 StartMask = BitStart < 32 ? ( ( 1u << BitStart ) - 1u ) : 0xFFFFFFFFu;
88     Объявляет — uint32 EndMask = BitEnd < 32 ? ( ( 1u << BitEnd ) - 1u ) : 0xFFFFFFFFu;
89     Обновляет TrianglesEnabled[ i ] операцией |= с StartMask ^ EndMask
92   Цикл с условием — while( true )
94     Объявляет — uint32 NextTriangleIndex = 0xFFFF;
95     Объявляет — int32 NextTriangleScore = 0;
98     Цикл — for( uint32 TriangleDwordIndex = 0; TriangleDwordIndex < MAX_CLUSTER_TRIANGLES_IN_DWORDS; TriangleDwordIndex++ )
100       Объявляет — uint32 CandidateMask = TrianglesTouched[ TriangleDwordIndex ] & TrianglesEnabled[ TriangleDwordIndex ];
101       Цикл с условием — while( CandidateMask )
103         Объявляет — uint32 TriangleDwordOffset = FMath::CountTrailingZeros( CandidateMask );
104         Обновляет CandidateMask операцией &= с CandidateMask - 1
106         Объявляет — int32 TriangleIndex = ( TriangleDwordIndex << 5 ) + TriangleDwordOffset;
108         Объявляет — int32 TriangleScore = 0;
109         Обновляет TriangleScore операцией += с ScoreVertex( Cluster.Indexes[ TriangleIndex * 3 + 0 ] )
110         Обновляет TriangleScore операцией += с ScoreVertex( Cluster.Indexes[ TriangleIndex * 3 + 1 ] )
111         Обновляет TriangleScore операцией += с ScoreVertex( Cluster.Indexes[ TriangleIndex * 3 + 2 ] )
113         Если ( TriangleScore > NextTriangleScore )
115           Записывает в NextTriangleIndex значение TriangleIndex
116           Записывает в NextTriangleScore значение TriangleScore
121     Если ( NextTriangleIndex == 0xFFFF )
124       Цикл — for( uint32 TriangleDwordIndex = 0; TriangleDwordIndex < MAX_CLUSTER_TRIANGLES_IN_DWORDS; TriangleDwordIndex++ )
126         Объявляет — uint32 EnableMask = TrianglesEnabled[ TriangleDwordIndex ];
127         Если ( EnableMask )
129           Записывает в NextTriangleIndex значение ( TriangleDwordIndex << 5 ) + FMath::CountTrailingZeros( EnableMask )
130           Выходит из ближайшего цикла или switch — break;
134       Если ( NextTriangleIndex == 0xFFFF )
135         Выходит из ближайшего цикла или switch — break;
138     Объявляет — uint32 OldIndex0 = Cluster.Indexes[ NextTriangleIndex * 3 + 0 ];
139     Объявляет — uint32 OldIndex1 = Cluster.Indexes[ NextTriangleIndex * 3 + 1 ];
140     Объявляет — uint32 OldIndex2 = Cluster.Indexes[ NextTriangleIndex * 3 + 2 ];
143     Цикл — for( uint32 i = 0; i < MAX_CLUSTER_TRIANGLES_IN_DWORDS; i++ )
145       Обновляет TrianglesTouched[ i ] операцией |= с VertexToTriangleMasks[ OldIndex0 ][ i ] | VertexToTriangleMasks[ OldIndex1 ][ i ] | VertexToTriangleMasks[ OldIndex2 ][ i ]
148     Объявляет — uint16& NewIndex0 = OldToNewVertex[OldIndex0];
149     Объявляет — uint16& NewIndex1 = OldToNewVertex[OldIndex1];
150     Объявляет — uint16& NewIndex2 = OldToNewVertex[OldIndex2];
154     Объявляет — uint32 TestNumNewVertices = NumNewVertices;
155     Обновляет TestNumNewVertices операцией += с (NewIndex0 == 0xFFFF) + (NewIndex1 == 0xFFFF) + (NewIndex2 == 0xFFFF)
157     Цикл с условием — while(true)
159       Если (NewIndex0 != 0xFFFF && TestNumNewVertices - NewIndex0 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
161         Записывает в NewIndex0 значение 0xFFFF
162         Операция — TestNumNewVertices++
163         Переходит к следующей итерации — continue;
166       Если (NewIndex1 != 0xFFFF && TestNumNewVertices - NewIndex1 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
168         Записывает в NewIndex1 значение 0xFFFF
169         Операция — TestNumNewVertices++
170         Переходит к следующей итерации — continue;
173       Если (NewIndex2 != 0xFFFF && TestNumNewVertices - NewIndex2 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
175         Записывает в NewIndex2 значение 0xFFFF
176         Операция — TestNumNewVertices++
177         Переходит к следующей итерации — continue;
179       Выходит из ближайшего цикла или switch — break;
182     Если (NewIndex0 == 0xFFFF)
182       Записывает в NewIndex0 значение uint16(NumNewVertices++)
183     Если (NewIndex1 == 0xFFFF)
183       Записывает в NewIndex1 значение uint16(NumNewVertices++)
184     Если (NewIndex2 == 0xFFFF)
184       Записывает в NewIndex2 значение uint16(NumNewVertices++)
185     Записывает в NewToOldVertex[NewIndex0] значение uint16(OldIndex0)
186     Записывает в NewToOldVertex[NewIndex1] значение uint16(OldIndex1)
187     Записывает в NewToOldVertex[NewIndex2] значение uint16(OldIndex2)
190     Записывает в OptimizedIndices[ NumNewTriangles * 3 + 0 ] значение NewIndex0
191     Записывает в OptimizedIndices[ NumNewTriangles * 3 + 1 ] значение NewIndex1
192     Записывает в OptimizedIndices[ NumNewTriangles * 3 + 2 ] значение NewIndex2
193     Операция — NumNewTriangles++
196     Обновляет TrianglesEnabled[ NextTriangleIndex >> 5 ] операцией &= с ~( 1u << ( NextTriangleIndex & 31u ) )
198   Обновляет RangeStart операцией += с RangeLength
201 Вызывает check( NumNewTriangles == NumOldTriangles )
204 Цикл — for( uint32 i = 0; i < NumNewTriangles * 3; i++ )
206   Записывает в Cluster.Indexes[ i ] значение OptimizedIndices[ i ]
210 Объявляет — FVertexArray OldVertices( Cluster.Verts.Format );
211 Вызывает Swap( OldVertices, Cluster.Verts )
213 Вызывает Cluster.Verts.Reserve( NumNewVertices )
214 Цикл — for( uint32 i = 0; i < NumNewVertices; i++ )
216   Вызывает Cluster.Verts.Add( &OldVertices.GetPosition( NewToOldVertex[i] ) )
```

<a id="sym-959183"></a>

## Nanite::ConstrainClusterFIFO::__anoncab729250102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 61 · function

```
Nanite::ConstrainClusterFIFO::__anoncab729250102( uint32 OldVertex )
```

Лямбда AST · строки 61–73

```
60 Захват лямбды — [ &OldToNewVertex, &NumNewVertices ]
62 Объявляет — uint16 NewIndex = OldToNewVertex[ OldVertex ];
64 Объявляет — int32 CacheScore = 0;
65 Если ( NewIndex != 0xFFFF )
67   Объявляет — uint32 CachePosition = ( NumNewVertices - 1 ) - NewIndex;
68   Если ( CachePosition < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
69     Записывает в CacheScore значение CacheWeightTable[ CachePosition ]
72 Возвращает CacheScore
```

<a id="sym-959184"></a>

## Nanite::BuildClusterFromClusterTriangleRange

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 220 · function

```
void Nanite::BuildClusterFromClusterTriangleRange(const FCluster & InCluster,FCluster & OutCluster,uint32 StartTriangle,uint32 NumTriangles)
```

AST · строки 220–250

```
222 Записывает в OutCluster значение InCluster
223 Вызывает OutCluster.Indexes.Empty()
224 Вызывает OutCluster.MaterialIndexes.Empty()
225 Вызывает OutCluster.MaterialRanges.Empty()
229 Вызывает OutCluster.Indexes.SetNumUninitialized( NumTriangles * 3 )
230 Вызывает OutCluster.MaterialIndexes.SetNumUninitialized( NumTriangles )
231 Цикл — for( uint32 i = 0; i < NumTriangles; i++ )
233   Объявляет — uint32 TriangleIndex = StartTriangle + i;
235   Записывает в OutCluster.MaterialIndexes[ i ] значение InCluster.MaterialIndexes[ TriangleIndex ]
236   Записывает в OutCluster.Indexes[ i * 3 + 0 ] значение InCluster.Indexes[ TriangleIndex * 3 + 0 ]
237   Записывает в OutCluster.Indexes[ i * 3 + 1 ] значение InCluster.Indexes[ TriangleIndex * 3 + 1 ]
238   Записывает в OutCluster.Indexes[ i * 3 + 2 ] значение InCluster.Indexes[ TriangleIndex * 3 + 2 ]
241 Записывает в OutCluster.NumTris значение NumTriangles
244 Вызывает OutCluster.BuildMaterialRanges()
245 Ветка препроцессора — #if NANITE_USE_STRIP_INDICES
246   Вызывает ConstrainAndStripifyCluster(OutCluster)
247   Ветка препроцессора — #else
248     Вызывает ConstrainClusterFIFO(OutCluster)
```

<a id="sym-959185"></a>

## Nanite::ConstrainClusters

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 252 · function

```
void Nanite::ConstrainClusters(TArray<FClusterGroup> & ClusterGroups,TArray<FCluster> & Clusters)
```

AST · строки 252–314

```
255 Объявляет — uint32 TotalOldTriangles = 0;
256 Объявляет — uint32 TotalOldVertices = 0;
257 Перебор — for( const FCluster& Cluster : Clusters )
259   Обновляет TotalOldTriangles операцией += с Cluster.NumTris
260   Обновляет TotalOldVertices операцией += с Cluster.Verts.Num()
263 Вызывает ParallelFor(TEXT("NaniteEncode.ConstrainClusters.PF"), Clusters.Num(), 8, [&]( uint32 i ) { if( Clusters[i].NumTris ) { #if NANITE_USE_STRIP_INDICES ConstrainAndStripifyCluster(Clusters[i]); #else ConstrainClusterFIFO(Clusters[i]); #endif } } )
276 Объявляет — uint32 TotalNewTriangles = 0;
277 Объявляет — uint32 TotalNewVertices = 0;
280 Объявляет — const uint32 NumOldClusters = Clusters.Num();
281 Цикл — for( uint32 i = 0; i < NumOldClusters; i++ )
283   Обновляет TotalNewTriangles операцией += с Clusters[ i ].NumTris
284   Обновляет TotalNewVertices операцией += с Clusters[ i ].Verts.Num()
287   Если ( Clusters[ i ].Verts.Num() > NANITE_MAX_CLUSTER_VERTICES && Clusters[i].NumTris )
289     Объявляет — FCluster ClusterA, ClusterB;
290     Объявляет — uint32 NumTrianglesA = Clusters[ i ].NumTris / 2;
291     Объявляет — uint32 NumTrianglesB = Clusters[ i ].NumTris - NumTrianglesA;
292     Вызывает BuildClusterFromClusterTriangleRange( Clusters[ i ], ClusterA, 0, NumTrianglesA )
293     Вызывает BuildClusterFromClusterTriangleRange( Clusters[ i ], ClusterB, NumTrianglesA, NumTrianglesB )
294     Записывает в Clusters[ i ] значение ClusterA
296     Вызывает ClusterGroups[ ClusterB.GroupIndex ].Children.Add( FClusterRef( Clusters.Num() ) )
297     Вызывает Clusters.Add( ClusterB )
302 Объявляет — uint32 TotalNewTrianglesWithSplits = 0;
303 Объявляет — uint32 TotalNewVerticesWithSplits = 0;
304 Перебор — for( const FCluster& Cluster : Clusters )
306   Обновляет TotalNewTrianglesWithSplits операцией += с Cluster.NumTris
307   Обновляет TotalNewVerticesWithSplits операцией += с Cluster.Verts.Num()
310 Вызывает UE_LOGF( LogStaticMesh, Log, "ConstrainClusters:" )
311 Вызывает UE_LOGF( LogStaticMesh, Log, "  Input: %d Clusters, %d Triangles and %d Vertices", NumOldClusters, TotalOldTriangles, TotalOldVertices )
312 Вызывает UE_LOGF( LogStaticMesh, Log, "  Output without splits: %d Clusters, %d Triangles and %d Vertices", NumOldClusters, TotalNewTriangles, TotalNewVertices )
313 Вызывает UE_LOGF( LogStaticMesh, Log, "  Output with splits: %d Clusters, %d Triangles and %d Vertices", Clusters.Num(), TotalNewTrianglesWithSplits, TotalNewVerticesWithSplits )
```

<a id="sym-959186"></a>

## Nanite::ConstrainClusters::__anoncab729250202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 265 · function

```
Nanite::ConstrainClusters::__anoncab729250202( uint32 i )
```

Лямбда AST · строки 265–274

```
264 Захват лямбды — [&]
266 Если ( Clusters[i].NumTris )
268   Ветка препроцессора — #if NANITE_USE_STRIP_INDICES
269     Вызывает ConstrainAndStripifyCluster(Clusters[i])
270     Ветка препроцессора — #else
271       Вызывает ConstrainClusterFIFO(Clusters[i])
```

<a id="sym-959187"></a>

## Nanite::VerifyClusterConstraints

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 316 · function

```
void Nanite::VerifyClusterConstraints(const FCluster & Cluster)
```

AST · строки 316–334

```
318 Вызывает check(Cluster.NumTris * 3 == Cluster.Indexes.Num())
319 Вызывает check(Cluster.Verts.Num() <= NANITE_MAX_CLUSTER_VERTICES || Cluster.NumTris == 0)
321 Объявляет — const uint32 NumTriangles = Cluster.NumTris;
323 Объявляет — uint32 MaxVertexIndex = 0;
324 Цикл — for (uint32 i = 0; i < NumTriangles; i++)
326   Объявляет — uint32 Index0 = Cluster.Indexes[i * 3 + 0];
327   Объявляет — uint32 Index1 = Cluster.Indexes[i * 3 + 1];
328   Объявляет — uint32 Index2 = Cluster.Indexes[i * 3 + 2];
329   Записывает в MaxVertexIndex значение FMath::Max(MaxVertexIndex, FMath::Max3(Index0, Index1, Index2))
330   Вызывает check(MaxVertexIndex - Index0 < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
331   Вызывает check(MaxVertexIndex - Index1 < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
332   Вызывает check(MaxVertexIndex - Index2 < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE)
```

<a id="sym-959188"></a>

## Nanite::VerifyClusterConstraints

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 336 · function

```
void Nanite::VerifyClusterConstraints(const TArray<FCluster> & Clusters)
```

AST · строки 336–343

```
338 Вызывает ParallelFor(TEXT("NaniteEncode.VerifyClusterConstraints.PF"), Clusters.Num(), 1024, [&]( uint32 i ) { VerifyClusterConstraints( Clusters[i] ); } )
```

<a id="sym-959189"></a>

## Nanite::VerifyClusterConstraints::__anoncab729250302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.cpp, строка 340 · function

```
Nanite::VerifyClusterConstraints::__anoncab729250302( uint32 i )
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [&]
341 Вызывает VerifyClusterConstraints( Clusters[i] )
```

<a id="sym-959190"></a>

## Nanite::ConstrainClusters

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.h, строка 13 · prototype

```
void Nanite::ConstrainClusters(TArray<FClusterGroup> & ClusterGroups,TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959185)

<a id="sym-959191"></a>

## Nanite::VerifyClusterConstraints

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeConstrain.h, строка 14 · prototype

```
void Nanite::VerifyClusterConstraints(const TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959188)

<a id="sym-959192"></a>

## Nanite::CalculatePageDependenciesAndFixups

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 16 · function

```
void Nanite::CalculatePageDependenciesAndFixups(FResources & Resources,TArray<FPageFixups> & PageFixups,const TArray<FPage> & Pages,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts)
```

AST · строки 16–230

```
24 Объявляет — const TArray<FCluster>& Clusters = ClusterDAG.Clusters;
25 Объявляет — const TArray<FClusterGroup>& Groups = ClusterDAG.Groups;
26 Объявляет — const uint32 NumPages = Pages.Num();
28 Вызывает PageFixups.SetNum(NumPages)
30 Операция — struct FPartFixupRef { uint32 PageIndex = MAX_uint32; uint32 PartFixupIndex = MAX_uint32; }
36 Объявляет — TArray<TArray<uint32, TInlineAllocator<8>>> GroupToParts;
37 Объявляет — TArray<TArray<uint32, TInlineAllocator<16>>> GroupToParentParts;
38 Объявляет — TArray<TArray<uint16, TInlineAllocator<16>>> PageDependencies;
39 Объявляет — TArray<FPartFixupRef> PartToPartFixup;
41 Вызывает GroupToParts.SetNum(Groups.Num())
42 Вызывает GroupToParentParts.SetNum(Groups.Num())
43 Вызывает PageDependencies.SetNum(Pages.Num())
44 Вызывает PartToPartFixup.SetNum(Parts.Num())
47 Цикл — for (uint32 PartIndex = 0; PartIndex < (uint32)Parts.Num(); PartIndex++)
49   Объявляет — const FClusterGroupPart& Part = Parts[PartIndex];
50   Вызывает check(Part.MinLODError >= 0.0f)
52   Вызывает GroupToParts[Part.GroupIndex].Add(PartIndex)
54   Перебор — for (uint32 ClusterIndex : Part.Clusters)
56     Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
57     Если (Cluster.GeneratingGroupIndex != MAX_uint32)
59       Вызывает GroupToParentParts[Cluster.GeneratingGroupIndex].AddUnique(PartIndex)
68 Цикл — for (uint32 GroupIndex = 0; GroupIndex < (uint32)Groups.Num(); GroupIndex++)
70   Объявляет — const FClusterGroup& Group = Groups[GroupIndex];
71   Если (Group.bTrimmed)
72     Переходит к следующей итерации — continue;
74   Объявляет — const uint32 HierarchyRootOffset = Resources.HierarchyRootOffsets[Group.MeshIndex];
77   Объявляет — uint32 LastPageIndex = 0;
78   Вызывает Resources.ForEachPage(Group.PageRangeKey, [&LastPageIndex](uint32 PageIndex) { LastPageIndex = FMath::Max(LastPageIndex, PageIndex); })
83   Вызывает Resources.ForEachPage(Group.PageRangeKey, [&](uint32 PageIndex) { check(PageIndex <= LastPageIndex); // Other pages in range reference the last page for reconsideration if (PageIndex < LastPageIndex && !Resources.IsRootPage(PageIndex)) { PageFixups[PageIndex].ReconsiderPages.AddUnique(uint16(LastPageIndex)); } // Make every page of the group depend on all pages from parent part groups for (uint32 ParentPartIndex : GroupToParentParts[GroupIndex]) { const FClusterGroup& ParentGroup = Groups[Parts[ParentPartIndex].GroupIndex]; Resources.ForEachPage(ParentGroup.PageRangeKey, [&](uint32 ParentPageIndex) { if (ParentPageIndex != PageIndex) { PageDependencies[PageIndex].AddUnique(uint16(ParentPageIndex)); } }); } })
107   Объявляет — FPageFixups& LastPageFixups = PageFixups[LastPageIndex];
108   Объявляет — FGroupFixup& GroupFixup = LastPageFixups.GroupFixups.AddDefaulted_GetRef();
109   Записывает в GroupFixup.PageDependencyRangeKey значение Group.PageRangeKey
110   Записывает в GroupFixup.Flags значение 0u
111   Записывает в GroupFixup.FirstPartFixup значение LastPageFixups.PartFixups.Num()
112   Записывает в GroupFixup.GroupIndex значение GroupIndex
115   Перебор — for (uint32 PartIndex : GroupToParts[GroupIndex])
117     Объявляет — const FClusterGroupPart& Part = Parts[PartIndex];
118     Вызывает check(Part.GroupIndex == GroupIndex)
119     Вызывает check(PartToPartFixup[PartIndex].PageIndex == MAX_uint32)
121     Записывает в PartToPartFixup[PartIndex] значение { LastPageIndex, uint32(LastPageFixups.PartFixups.Num()) }
123     Объявляет — FPartFixup& PartFixup = LastPageFixups.PartFixups.AddDefaulted_GetRef();
124     Записывает в PartFixup.PageIndex значение Part.PageIndex
125     Записывает в PartFixup.StartClusterIndex значение Part.PageClusterOffset
126     Записывает в PartFixup.LeafCounter значение 0u
127     Записывает в PartFixup.GroupIndex значение GroupIndex
130     Перебор — for (const FHierarchyNodeRef& NodeRef : Part.HierarchyNodeRefs)
132       Объявляет — const uint32 GlobalHierarchyNodeIndex = HierarchyRootOffset + NodeRef.NodeIndex;
133       Вызывает PartFixup.HierarchyLocations.Add(FHierarchyNodeRef{ GlobalHierarchyNodeIndex, NodeRef.ChildIndex })
136   Записывает в GroupFixup.NumPartFixups значение LastPageFixups.PartFixups.Num() - GroupFixup.FirstPartFixup
139 Объявляет — uint32 NumAddedPages = 0;
140 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
142   Перебор — for (FGroupFixup& GroupFixup : PageFixups[PageIndex].GroupFixups)
144     Объявляет — const uint32 GroupIndex = GroupFixup.GroupIndex;
145     Объявляет — const FClusterGroup& Group = Groups[GroupIndex];
147     Объявляет — uint32 LastPageIndex = 0;
148     Вызывает Resources.ForEachPage(Group.PageRangeKey, [&LastPageIndex](uint32 PageIndex) { LastPageIndex = FMath::Max(LastPageIndex, PageIndex); })
153     Если (!Resources.IsRootPage(LastPageIndex))
156       Перебор — for (uint32 ParentPartIndex : GroupToParentParts[GroupIndex])
158         Объявляет — const FClusterGroupPart& ParentPart = Parts[ParentPartIndex];
160         Объявляет — FParentFixup& ParentPartFixup = GroupFixup.ParentFixups.AddDefaulted_GetRef();
161         Записывает в ParentPartFixup.PageIndex значение ParentPart.PageIndex
162         Записывает в ParentPartFixup.PartFixupPageIndex значение PartToPartFixup[ParentPartIndex].PageIndex
163         Записывает в ParentPartFixup.PartFixupIndex значение PartToPartFixup[ParentPartIndex].PartFixupIndex
165         Вызывает check(ParentPartFixup.PartFixupPageIndex == PageIndex || PageDependencies[PageIndex].Contains(ParentPartFixup.PartFixupPageIndex))
167         Операция — PageFixups[ParentPartFixup.PartFixupPageIndex].PartFixups[ParentPartFixup.PartFixupIndex].LeafCounter++
170         Цикл — for (uint32 i = 0; i < (uint32)ParentPart.Clusters.Num(); i++)
172           Если (Clusters[ParentPart.Clusters[i]].GeneratingGroupIndex == GroupIndex)
174             Объявляет — const uint32 LocalClusterIndex = ParentPart.PageClusterOffset + i;
175             Вызывает check(LocalClusterIndex <= MAX_uint8)
176             Вызывает ParentPartFixup.ClusterIndices.Add(uint8(LocalClusterIndex))
179         Вызывает check(ParentPartFixup.ClusterIndices.Num())
186 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
188   Перебор — for (const FPartFixup& PartFixup : PageFixups[PageIndex].PartFixups)
190     Если (PartFixup.LeafCounter > 0)
192       Перебор — for (const FHierarchyNodeRef& NodeRef : PartFixup.HierarchyLocations)
194         Обновляет Resources.HierarchyNodes[NodeRef.NodeIndex].Misc0[NodeRef.ChildIndex].MinLODError_MaxParentLODError операцией |= с 0x80000000u
201 Вызывает Resources.PageStreamingStates.SetNum(NumPages)
202 Записывает в Resources.NumClusters значение 0
203 Цикл — for (uint32 PageIndex = 0; PageIndex < NumPages; PageIndex++)
205   Объявляет — const FPage& Page = Pages[PageIndex];
206   Обновляет Resources.NumClusters операцией += с Page.NumClusters
208   Объявляет — FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex];
209   Записывает в PageStreamingState.DependenciesStart значение Resources.PageDependencies.Num()
211   Вызывает Resources.PageDependencies.Append(PageDependencies[PageIndex])
212   Записывает в PageStreamingState.DependenciesNum значение uint16(Resources.PageDependencies.Num() - PageStreamingState.DependenciesStart)
215 Вызывает check(Resources.NumClusters <= (uint32)Clusters.Num())
217 Ветка препроцессора — #if DO_CHECK
219   Цикл — for (uint32 PageIndex = 0; PageIndex < Resources.NumRootPages; PageIndex++)
221     Объявляет — const FPageFixups& Fixups = PageFixups[PageIndex];
222     Перебор — for (const FGroupFixup& GroupFixup : Fixups.GroupFixups)
224       Вызывает check(!GroupFixup.PageDependencyRangeKey.HasStreamingPages())
226       Вызывает check(GroupFixup.ParentFixups.Num() == 0)
```

<a id="sym-959193"></a>

## Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 79 · function

```
Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00102(uint32 PageIndex)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&LastPageIndex]
80 Записывает в LastPageIndex значение FMath::Max(LastPageIndex, PageIndex)
```

<a id="sym-959194"></a>

## Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 84 · function

```
Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00202(uint32 PageIndex)
```

Лямбда AST · строки 84–105

```
83 Захват лямбды — [&]
85 Вызывает check(PageIndex <= LastPageIndex)
88 Если (PageIndex < LastPageIndex && !Resources.IsRootPage(PageIndex))
90   Вызывает PageFixups[PageIndex].ReconsiderPages.AddUnique(uint16(LastPageIndex))
94 Перебор — for (uint32 ParentPartIndex : GroupToParentParts[GroupIndex])
96   Объявляет — const FClusterGroup& ParentGroup = Groups[Parts[ParentPartIndex].GroupIndex];
97   Вызывает Resources.ForEachPage(ParentGroup.PageRangeKey, [&](uint32 ParentPageIndex) { if (ParentPageIndex != PageIndex) { PageDependencies[PageIndex].AddUnique(uint16(ParentPageIndex)); } })
```

<a id="sym-959195"></a>

## Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00202::__anon4477e5e00302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 98 · function

```
Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00202::__anon4477e5e00302(uint32 ParentPageIndex)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [&]
99 Если (ParentPageIndex != PageIndex)
101   Вызывает PageDependencies[PageIndex].AddUnique(uint16(ParentPageIndex))
```

<a id="sym-959196"></a>

## Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00402

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 149 · function

```
Nanite::CalculatePageDependenciesAndFixups::__anon4477e5e00402(uint32 PageIndex)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [&LastPageIndex]
150 Записывает в LastPageIndex значение FMath::Max(LastPageIndex, PageIndex)
```

<a id="sym-959197"></a>

## Nanite::PerformPageInternalFixup

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 232 · function

```
void Nanite::PerformPageInternalFixup(const FResources & Resources,const TArray<FPage> & Pages,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts,uint32 PageIndex,TArray<FPackedCluster> & PackedClusters)
```

AST · строки 232–298

```
240 Объявляет — const FPage& Page = Pages[PageIndex];
243 Цикл — for (uint32 LocalPartIndex = 0; LocalPartIndex < Page.PartsNum; LocalPartIndex++)
245   Объявляет — const FClusterGroupPart& Part = Parts[Page.PartsStartIndex + LocalPartIndex];
246   Объявляет — const FClusterGroup& Group = ClusterDAG.Groups[Part.GroupIndex];
247   Объявляет — const bool bRootGroup = !Group.PageRangeKey.HasStreamingPages();
249   Цикл — for (uint32 ClusterPositionInPart = 0; ClusterPositionInPart < (uint32)Part.Clusters.Num(); ClusterPositionInPart++)
251     Объявляет — const FCluster& Cluster = ClusterDAG.Clusters[Part.Clusters[ClusterPositionInPart]];
252     Объявляет — FPackedCluster& PackedCluster = PackedClusters[Part.PageClusterOffset + ClusterPositionInPart];
253     Объявляет — uint32 ClusterFlags = PackedCluster.GetFlags();
255     Если (bRootGroup)
257       Обновляет ClusterFlags операцией |= с NANITE_CLUSTER_FLAG_ROOT_GROUP
260     Если (Cluster.GeneratingGroupIndex != MAX_uint32)
262       Объявляет — const FClusterGroup& GeneratingGroup = ClusterDAG.Groups[Cluster.GeneratingGroupIndex];
264       Объявляет — bool bContainsCurrentPage = false;
265       Объявляет — bool bAllDependenciesResident = Resources.TrueForAllPages( GeneratingGroup.PageRangeKey, [&](uint32 PageIndex) { if (PageIndex == Cluster.PageIndex) { bContainsCurrentPage = true; return true; } return false; // contains a streaming page that isn't the current }, true // bStreamingPagesOnly );
279       Если (bAllDependenciesResident)
282         Обновляет ClusterFlags операцией &= с ~NANITE_CLUSTER_FLAG_STREAMING_LEAF
284         Если (!bContainsCurrentPage)
287           Обновляет ClusterFlags операцией &= с ~NANITE_CLUSTER_FLAG_ROOT_LEAF
291     Иначе
293       Обновляет ClusterFlags операцией |= с NANITE_CLUSTER_FLAG_FULL_LEAF
295     Вызывает PackedCluster.SetFlags(ClusterFlags)
```

<a id="sym-959198"></a>

## Nanite::PerformPageInternalFixup::__anon4477e5e00502

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 268 · function

```
Nanite::PerformPageInternalFixup::__anon4477e5e00502(uint32 PageIndex)
```

Лямбда AST · строки 268–275

```
267 Захват лямбды — [&]
269 Если (PageIndex == Cluster.PageIndex)
271   Записывает в bContainsCurrentPage значение true
272   Возвращает true
274 Возвращает false
```

<a id="sym-959199"></a>

## Nanite::BuildFixupChunkData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.cpp, строка 300 · function

```
void Nanite::BuildFixupChunkData(TArray<uint8> & OutData,const FPageFixups & PageFixups,uint32 NumClusters)
```

AST · строки 300–397

```
302 Объявляет — const uint32 TotalGroupFixups = (uint32)PageFixups.GroupFixups.Num();
303 Объявляет — uint32 TotalPartFixups = (uint32)PageFixups.PartFixups.Num();
304 Объявляет — uint32 TotalParentFixups = 0u;
305 Объявляет — uint32 TotalHierarchyLocations = 0u;
306 Объявляет — uint32 TotalClusterIndices = 0u;
308 Перебор — for (const FGroupFixup& GroupFixup : PageFixups.GroupFixups)
310   Обновляет TotalParentFixups операцией += с GroupFixup.ParentFixups.Num()
312   Перебор — for (const FParentFixup& ParentFixup : GroupFixup.ParentFixups)
314     Обновляет TotalClusterIndices операцией += с ParentFixup.ClusterIndices.Num()
318 Перебор — for (const FPartFixup& PartFixup : PageFixups.PartFixups)
320   Обновляет TotalHierarchyLocations операцией += с PartFixup.HierarchyLocations.Num()
323 Объявляет — const uint32 FixupChunkSize = FFixupChunk::GetSize(TotalGroupFixups, TotalPartFixups, TotalParentFixups, TotalHierarchyLocations, PageFixups.ReconsiderPages.Num(), TotalClusterIndices);
324 Вызывает OutData.Init(0x00, FixupChunkSize)
326 Объявляет — FFixupChunk& FixupChunk = *(FFixupChunk*)OutData.GetData();
327 Записывает в FixupChunk.Header.Magic значение NANITE_FIXUP_MAGIC
328 Записывает в FixupChunk.Header.NumGroupFixups значение IntCastChecked<uint16>(TotalGroupFixups)
329 Записывает в FixupChunk.Header.NumPartFixups значение IntCastChecked<uint16>(TotalPartFixups)
330 Записывает в FixupChunk.Header.NumClusters значение IntCastChecked<uint16>(NumClusters)
331 Записывает в FixupChunk.Header.NumReconsiderPages значение IntCastChecked<uint16>(PageFixups.ReconsiderPages.Num())
332 Записывает в FixupChunk.Header.NumParentFixups значение TotalParentFixups
333 Записывает в FixupChunk.Header.NumHierarchyLocations значение TotalHierarchyLocations
334 Записывает в FixupChunk.Header.NumClusterIndices значение TotalClusterIndices
336 Объявляет — uint32 NextGroupOffset = 0u;
337 Объявляет — uint32 NextPartOffset = 0u;
338 Объявляет — uint32 NextParentOffset = 0u;
339 Объявляет — uint32 NextHierarchyOffset = 0u;
340 Объявляет — uint32 NextClusterOffset = 0u;
342 Перебор — for (const FGroupFixup& SrcGroupFixup : PageFixups.GroupFixups)
344   Объявляет — FFixupChunk::FGroupFixup& GroupFixup = FixupChunk.GetGroupFixup(NextGroupOffset++);
345   Записывает в GroupFixup.PageDependencies значение SrcGroupFixup.PageDependencyRangeKey
346   Записывает в GroupFixup.Flags значение 0u
347   Записывает в GroupFixup.FirstPartFixup значение IntCastChecked<uint16>(SrcGroupFixup.FirstPartFixup)
348   Записывает в GroupFixup.NumPartFixups значение IntCastChecked<uint16>(SrcGroupFixup.NumPartFixups)
349   Записывает в GroupFixup.FirstParentFixup значение IntCastChecked<uint16>(NextParentOffset)
350   Записывает в GroupFixup.NumParentFixups значение IntCastChecked<uint16>(SrcGroupFixup.ParentFixups.Num())
352   Перебор — for (const FParentFixup& SrcParentFixup : SrcGroupFixup.ParentFixups)
354     Объявляет — FFixupChunk::FParentFixup& ParentFixup = FixupChunk.GetParentFixup(NextParentOffset++);
356     Записывает в ParentFixup.PageIndex значение IntCastChecked<uint16>(SrcParentFixup.PageIndex)
357     Записывает в ParentFixup.PartFixupPageIndex значение IntCastChecked<uint16>(SrcParentFixup.PartFixupPageIndex)
358     Записывает в ParentFixup.PartFixupIndex значение IntCastChecked<uint8>(SrcParentFixup.PartFixupIndex)
360     Записывает в ParentFixup.NumClusterIndices значение IntCastChecked<uint8>(SrcParentFixup.ClusterIndices.Num())
361     Записывает в ParentFixup.FirstClusterIndex значение IntCastChecked<uint16>(NextClusterOffset)
363     Перебор — for (uint8 ClusterIndex : SrcParentFixup.ClusterIndices)
365       Записывает в FixupChunk.GetClusterIndex(NextClusterOffset++) значение ClusterIndex
370 Перебор — for (const FPartFixup& SrcPartFixup : PageFixups.PartFixups)
372   Объявляет — FFixupChunk::FPartFixup& PartFixup = FixupChunk.GetPartFixup(NextPartOffset++);
374   Записывает в PartFixup.PageIndex значение IntCastChecked<uint16>(SrcPartFixup.PageIndex)
375   Записывает в PartFixup.StartClusterIndex значение IntCastChecked<uint8>(SrcPartFixup.StartClusterIndex)
376   Записывает в PartFixup.LeafCounter значение IntCastChecked<uint8>(SrcPartFixup.LeafCounter)
377   Записывает в PartFixup.FirstHierarchyLocation значение NextHierarchyOffset
378   Записывает в PartFixup.NumHierarchyLocations значение IntCastChecked<uint16>(SrcPartFixup.HierarchyLocations.Num())
380   Перебор — for (const FHierarchyNodeRef& NodeRef : SrcPartFixup.HierarchyLocations)
382     Записывает в FixupChunk.GetHierarchyLocation(NextHierarchyOffset++) значение FFixupChunk::FHierarchyLocation(NodeRef.NodeIndex, NodeRef.ChildIndex)
387 Цикл — for (int32 i = 0; i < PageFixups.ReconsiderPages.Num(); i++)
389   Записывает в FixupChunk.GetReconsiderPageIndex(i) значение PageFixups.ReconsiderPages[i]
392 Вызывает check(NextGroupOffset == TotalGroupFixups)
393 Вызывает check(NextPartOffset == TotalPartFixups)
394 Вызывает check(NextParentOffset == TotalParentFixups)
395 Вызывает check(NextHierarchyOffset == TotalHierarchyLocations)
396 Вызывает check(NextClusterOffset == TotalClusterIndices)
```

<a id="sym-959200"></a>

## Nanite::CalculatePageDependenciesAndFixups

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.h, строка 61 · prototype

```
void Nanite::CalculatePageDependenciesAndFixups(FResources & Resources,TArray<FPageFixups> & PageFixups,const TArray<FPage> & Pages,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts)
```

[Разбор связанной реализации](symbols-0960.md#sym-959192)

<a id="sym-959201"></a>

## Nanite::PerformPageInternalFixup

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.h, строка 68 · prototype

```
void Nanite::PerformPageInternalFixup(const FResources & Resources,const TArray<FPage> & Pages,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts,uint32 PageIndex,TArray<FPackedCluster> & PackedClusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959197)

<a id="sym-959202"></a>

## Nanite::BuildFixupChunkData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeFixup.h, строка 76 · prototype

```
void Nanite::BuildFixupChunkData(TArray<uint8> & OutData,const FPageFixups & PageFixups,uint32 NumClusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959199)

<a id="sym-959203"></a>

## Nanite::DecodeUVFloat

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 19 · function

```
float Nanite::DecodeUVFloat(uint32 EncodedValue,uint32 NumMantissaBits)
```

AST · строки 19–30

```
21 Объявляет — const uint32 ExponentAndMantissaMask = (1u << (NANITE_UV_FLOAT_NUM_EXPONENT_BITS + NumMantissaBits)) - 1u;
22 Объявляет — const bool bNeg = (EncodedValue <= ExponentAndMantissaMask);
23 Объявляет — const uint32 ExponentAndMantissa = (bNeg ? ~EncodedValue : EncodedValue) & ExponentAndMantissaMask;
25 Объявляет — const uint32 FloatBits = 0x3F000000u + (ExponentAndMantissa << (23 - NumMantissaBits));
26 Объявляет — float Result = (float&)FloatBits;
27 Записывает в Result значение FMath::Min(Result * 2.0f - 1.0f, Result)
29 Возвращает bNeg ? -Result : Result
```

<a id="sym-959204"></a>

## Nanite::VerifyUVFloatEncoding

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 32 · function

```
void Nanite::VerifyUVFloatEncoding(float Value,uint32 EncodedValue,uint32 NumMantissaBits)
```

AST · строки 32–53

```
34 Вызывает check(FMath::IsFinite(Value))
36 Объявляет — const uint32 NumValues = 1u << (1 + NumMantissaBits + NANITE_UV_FLOAT_NUM_EXPONENT_BITS);
38 Объявляет — const float DecodedValue = DecodeUVFloat(EncodedValue, NumMantissaBits);
39 Объявляет — const float Error = FMath::Abs(DecodedValue - Value);
42 Если (EncodedValue > 0u)
44   Объявляет — const float PrevValue = DecodeUVFloat(EncodedValue - 1u, NumMantissaBits);
45   Вызывает check(FMath::Abs(PrevValue - Value) >= Error)
48 Если (EncodedValue + 1u < NumValues)
50   Объявляет — const float NextValue = DecodeUVFloat(EncodedValue + 1u, NumMantissaBits);
51   Вызывает check(FMath::Abs(NextValue - Value) >= Error)
```

<a id="sym-959205"></a>

## Nanite::EncodeUVFloat

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 55 · function

```
uint32 Nanite::EncodeUVFloat(float Value,uint32 NumMantissaBits)
```

AST · строки 55–98

```
63 Вызывает checkSlow(FMath::IsFinite(Value))
65 Объявляет — const uint32 SignBitPosition = NANITE_UV_FLOAT_NUM_EXPONENT_BITS + NumMantissaBits;
66 Объявляет — const uint32 FloatUInt = (uint32&)Value;
67 Объявляет — const uint32 Exponent = (FloatUInt >> 23) & 0xFFu;
68 Объявляет — const uint32 Mantissa = FloatUInt & 0x7FFFFFu;
69 Объявляет — const uint32 AbsFloatUInt = FloatUInt & 0x7FFFFFFFu;
71 Объявляет — uint32 Result;
72 Если (AbsFloatUInt < 0x3F800000u)
77   Объявляет — const float AbsFloat = (float&)AbsFloatUInt;
78   Записывает в Result значение uint32(double(AbsFloat * float(1u << NumMantissaBits)) + 0.5)
80 Иначе
84   Объявляет — const uint32 Shift = (23 - NumMantissaBits);
85   Объявляет — const uint32 Tmp = (AbsFloatUInt - 0x3F000000u) + (1u << (Shift - 1));
86   Записывает в Result значение FMath::Min(Tmp >> Shift, (1u << SignBitPosition) - 1u)
91 Объявляет — const uint32 SignMask = (1u << SignBitPosition) - (FloatUInt >> 31u);
92 Обновляет Result операцией ^= с SignMask
94 Ветка препроцессора — #if DO_GUARD_SLOW
95   Вызывает VerifyUVFloatEncoding(Value, Result, NumMantissaBits)
97 Возвращает Result
```

<a id="sym-959206"></a>

## Nanite::ShortestWrap

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 100 · function

```
int32 Nanite::ShortestWrap(int32 Value,uint32 NumBits)
```

AST · строки 100–115

```
102 Если (NumBits == 0)
104   Вызывает check(Value == 0)
105   Возвращает 0
107 Объявляет — const int32 Shift = 32 - NumBits;
108 Объявляет — const int32 NumValues = (1u << NumBits);
109 Объявляет — const int32 MinValue = -(NumValues >> 1);
110 Объявляет — const int32 MaxValue = (NumValues >> 1) - 1;
112 Записывает в Value значение (Value << Shift) >> Shift
113 Вызывает check(Value >= MinValue && Value <= MaxValue)
114 Возвращает Value
```

<a id="sym-959207"></a>

## Nanite::EncodeZigZag

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 117 · function

```
uint32 Nanite::EncodeZigZag(int32 X)
```

AST · строки 117–120

```
119 Возвращает uint32((X << 1) ^ (X >> 31))
```

<a id="sym-959208"></a>

## Nanite::DecodeZigZag

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 122 · function

```
int32 Nanite::DecodeZigZag(uint32 X)
```

AST · строки 122–125

```
124 Возвращает int32(X >> 1) ^ -int32(X & 1)
```

<a id="sym-959209"></a>

## Nanite::OctahedronEncode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 128 · function

```
FVector2f Nanite::OctahedronEncode(FVector3f N)
```

AST · строки 128–141

```
130 Объявляет — FVector3f AbsN = N.GetAbs();
131 Обновляет N операцией /= с (AbsN.X + AbsN.Y + AbsN.Z)
133 Если (N.Z < 0.0)
135   Записывает в AbsN значение N.GetAbs()
136   Записывает в N.X значение (N.X >= 0.0f) ? (1.0f - AbsN.Y) : (AbsN.Y - 1.0f)
137   Записывает в N.Y значение (N.Y >= 0.0f) ? (1.0f - AbsN.X) : (AbsN.X - 1.0f)
140 Возвращает FVector2f(N.X, N.Y)
```

<a id="sym-959210"></a>

## Nanite::OctahedronEncode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 143 · function

```
void Nanite::OctahedronEncode(FVector3f N,int32 & X,int32 & Y,int32 QuantizationBits)
```

AST · строки 143–153

```
145 Объявляет — const int32 QuantizationMaxValue = (1 << QuantizationBits) - 1;
146 Объявляет — const float Scale = 0.5f * (float)QuantizationMaxValue;
147 Объявляет — const float Bias = 0.5f * (float)QuantizationMaxValue + 0.5f;
149 Объявляет — FVector2f Coord = OctahedronEncode(N);
151 Записывает в X значение FMath::Clamp(int32(Coord.X * Scale + Bias), 0, QuantizationMaxValue)
152 Записывает в Y значение FMath::Clamp(int32(Coord.Y * Scale + Bias), 0, QuantizationMaxValue)
```

<a id="sym-959211"></a>

## Nanite::OctahedronDecode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 155 · function

```
FVector3f Nanite::OctahedronDecode(int32 X,int32 Y,int32 QuantizationBits)
```

AST · строки 155–166

```
157 Объявляет — const int32 QuantizationMaxValue = (1 << QuantizationBits) - 1;
158 Объявляет — float fx = (float)X * (2.0f / (float)QuantizationMaxValue) - 1.0f;
159 Объявляет — float fy = (float)Y * (2.0f / (float)QuantizationMaxValue) - 1.0f;
160 Объявляет — float fz = 1.0f - FMath::Abs(fx) - FMath::Abs(fy);
161 Объявляет — float t = FMath::Clamp(-fz, 0.0f, 1.0f);
162 Обновляет fx операцией += с (fx >= 0.0f ? -t : t)
163 Обновляет fy операцией += с (fy >= 0.0f ? -t : t)
165 Возвращает FVector3f(fx, fy, fz).GetUnsafeNormal()
```

<a id="sym-959212"></a>

## Nanite::OctahedronEncodePreciseSIMD

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 168 · function

```
void Nanite::OctahedronEncodePreciseSIMD(FVector3f N,int32 & X,int32 & Y,int32 QuantizationBits)
```

AST · строки 168–210

```
170 Объявляет — const int32 QuantizationMaxValue = ( 1 << QuantizationBits ) - 1;
171 Объявляет — FVector2f ScalarCoord = OctahedronEncode( N );
173 Объявляет — const VectorRegister4f Scale = VectorSetFloat1( 0.5f * (float)QuantizationMaxValue );
174 Объявляет — const VectorRegister4f RcpScale = VectorSetFloat1( 2.0f / (float)QuantizationMaxValue );
175 Объявляет — VectorRegister4Int IntCoord = VectorFloatToInt( VectorMultiplyAdd( MakeVectorRegister( ScalarCoord.X, ScalarCoord.Y, ScalarCoord.X, ScalarCoord.Y ), Scale, Scale ) );
176 Записывает в IntCoord значение VectorIntAdd( IntCoord, MakeVectorRegisterInt( 0, 0, 1, 1 ) )
177 Объявляет — VectorRegister4f Coord = VectorMultiplyAdd( VectorIntToFloat( IntCoord ), RcpScale, GlobalVectorConstants::FloatMinusOne );
179 Объявляет — VectorRegister4f Nx = VectorSwizzle( Coord, 0, 2, 0, 2 );
180 Объявляет — VectorRegister4f Ny = VectorSwizzle( Coord, 1, 1, 3, 3 );
181 Объявляет — VectorRegister4f Nz = VectorSubtract( VectorSubtract( VectorOneFloat(), VectorAbs( Nx ) ), VectorAbs( Ny ) );
183 Объявляет — VectorRegister4f T = VectorMin( Nz, VectorZeroFloat() );
185 Объявляет — VectorRegister4f NxSign = VectorBitwiseAnd( Nx, GlobalVectorConstants::SignBit() );
186 Объявляет — VectorRegister4f NySign = VectorBitwiseAnd( Ny, GlobalVectorConstants::SignBit() );
188 Записывает в Nx значение VectorAdd(Nx, VectorBitwiseXor( T, NxSign ) )
189 Записывает в Ny значение VectorAdd(Ny, VectorBitwiseXor( T, NySign ) )
191 Объявляет — VectorRegister4f Dots = VectorMultiplyAdd(Nx, VectorSetFloat1(N.X), VectorMultiplyAdd(Ny, VectorSetFloat1(N.Y), VectorMultiply(Nz, VectorSetFloat1(N.Z))));
192 Объявляет — VectorRegister4f Lengths = VectorSqrt(VectorMultiplyAdd(Nx, Nx, VectorMultiplyAdd(Ny, Ny, VectorMultiply(Nz, Nz))));
193 Записывает в Dots значение VectorDivide(Dots, Lengths)
195 Объявляет — VectorRegister4f Mask = MakeVectorRegister( 0xFFFFFFFCu, 0xFFFFFFFCu, 0xFFFFFFFCu, 0xFFFFFFFCu );
196 Объявляет — VectorRegister4f LaneIndices = MakeVectorRegister( 0u, 1u, 2u, 3u );
197 Записывает в Dots значение VectorBitwiseOr( VectorBitwiseAnd( Dots, Mask ), LaneIndices )
200 Объявляет — VectorRegister4f MaxDot = VectorMax( Dots, VectorSwizzle( Dots, 2, 3, 0, 1 ) );
201 Записывает в MaxDot значение VectorMax( MaxDot, VectorSwizzle( MaxDot, 1, 2, 3, 0 ) )
203 Объявляет — float fIndex = VectorGetComponent( MaxDot, 0 );
204 Объявляет — uint32 Index = *(uint32*)&fIndex;
206 Объявляет — uint32 IntCoordValues[ 4 ];
207 Вызывает VectorIntStore( IntCoord, IntCoordValues )
208 Записывает в X значение FMath::Clamp((int32)(IntCoordValues[0] + ( Index & 1 )), 0, QuantizationMaxValue)
209 Записывает в Y значение FMath::Clamp((int32)(IntCoordValues[1] + ( ( Index >> 1 ) & 1 )), 0, QuantizationMaxValue)
```

<a id="sym-959213"></a>

## Nanite::OctahedronEncodePrecise

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 212 · function

```
void Nanite::OctahedronEncodePrecise(FVector3f N,int32 & X,int32 & Y,int32 QuantizationBits)
```

AST · строки 212–247

```
214 Объявляет — const int32 QuantizationMaxValue = (1 << QuantizationBits) - 1;
215 Объявляет — FVector2f Coord = OctahedronEncode(N);
217 Объявляет — const float Scale = 0.5f * (float)QuantizationMaxValue;
218 Объявляет — const float Bias = 0.5f * (float)QuantizationMaxValue;
219 Объявляет — int32 NX = FMath::Clamp(int32(Coord.X * Scale + Bias), 0, QuantizationMaxValue);
220 Объявляет — int32 NY = FMath::Clamp(int32(Coord.Y * Scale + Bias), 0, QuantizationMaxValue);
222 Объявляет — float MinError = 1.0f;
223 Объявляет — int32 BestNX = 0;
224 Объявляет — int32 BestNY = 0;
225 Цикл — for (int32 OffsetY = 0; OffsetY < 2; OffsetY++)
227   Цикл — for (int32 OffsetX = 0; OffsetX < 2; OffsetX++)
229     Объявляет — int32 TX = NX + OffsetX;
230     Объявляет — int32 TY = NY + OffsetY;
231     Если (TX <= QuantizationMaxValue && TY <= QuantizationMaxValue)
233       Объявляет — FVector3f RN = OctahedronDecode(TX, TY, QuantizationBits);
234       Объявляет — float Error = FMath::Abs(1.0f - (RN | N));
235       Если (Error < MinError)
237         Записывает в MinError значение Error
238         Записывает в BestNX значение TX
239         Записывает в BestNY значение TY
245 Записывает в X значение BestNX
246 Записывает в Y значение BestNY
```

<a id="sym-959214"></a>

## Nanite::PackNormal

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 249 · function

```
uint32 Nanite::PackNormal(FVector3f Normal,uint32 QuantizationBits)
```

AST · строки 249–266

```
251 Объявляет — int32 X, Y;
252 Вызывает OctahedronEncodePreciseSIMD(Normal, X, Y, QuantizationBits)
254 Ветка препроцессора — #if 0
256   Объявляет — int32 X2, Y2;
257   Вызывает OctahedronEncodePrecise(Normal, X2, Y2, QuantizationBits)
258   Объявляет — FVector3f N0 = OctahedronDecode( X, Y, QuantizationBits );
259   Объявляет — FVector3f N1 = OctahedronDecode( X2, Y2, QuantizationBits );
260   Объявляет — float dt0 = Normal | N0;
261   Объявляет — float dt1 = Normal | N1;
262   Вызывает check( dt0 >= dt1*0.99999f )
265 Возвращает (Y << QuantizationBits) | X
```

<a id="sym-959215"></a>

## Nanite::UnpackNormal

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 268 · function

```
FVector3f Nanite::UnpackNormal(uint32 PackedNormal,uint32 QuantizationBits)
```

AST · строки 268–281

```
270 Объявляет — const uint32 QuantizationMaxValue = (1u << QuantizationBits) - 1u;
271 Объявляет — const uint32 UX = PackedNormal & QuantizationMaxValue;
272 Объявляет — const uint32 UY = PackedNormal >> QuantizationBits;
273 Объявляет — float X = float(UX) * (2.0f / float(QuantizationMaxValue)) - 1.0f;
274 Объявляет — float Y = float(UY) * (2.0f / float(QuantizationMaxValue)) - 1.0f;
275 Объявляет — const float Z = 1.0f - FMath::Abs(X) - FMath::Abs(Y);
276 Объявляет — const float T = FMath::Clamp(-Z, 0.0f, 1.0f);
277 Обновляет X операцией += с (X >= 0.0f) ? -T : T
278 Обновляет Y операцией += с (Y >= 0.0f) ? -T : T
280 Возвращает FVector3f(X, Y, Z).GetUnsafeNormal()
```

<a id="sym-959216"></a>

## Nanite::PackTangent

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 283 · function

```
bool Nanite::PackTangent(uint32 & QuantizedTangentAngle,FVector3f TangentX,FVector3f TangentZ,uint32 NumTangentBits)
```

AST · строки 283–318

```
285 Объявляет — FVector3f LocalTangentX = TangentX;
286 Объявляет — FVector3f LocalTangentZ = TangentZ;
290 Вызывает checkSlow(TangentZ.IsNormalized())
291 Объявляет — const bool bSwapXZ = (FMath::Abs(LocalTangentZ.Z) > FMath::Abs(LocalTangentZ.X));
292 Если (bSwapXZ)
294   Вызывает Swap(LocalTangentZ.X, LocalTangentZ.Z)
295   Вызывает Swap(LocalTangentX.X, LocalTangentX.Z)
298 Объявляет — FVector3f LocalTangentRefX = FVector3f(-LocalTangentZ.Y, LocalTangentZ.X, 0.0f).GetSafeNormal();
299 Объявляет — FVector3f LocalTangentRefY = (LocalTangentZ ^ LocalTangentRefX);
301 Объявляет — const float X = LocalTangentX | LocalTangentRefX;
302 Объявляет — const float Y = LocalTangentX | LocalTangentRefY;
303 Объявляет — const float LenSq = X * X + Y * Y;
305 Если (LenSq >= 0.0001f)
307   Объявляет — float Angle = FMath::Atan2(Y, X);
308   Если (Angle < PI)
308     Обновляет Angle операцией += с 2.0f * PI
310   Объявляет — const float UnitAngle = Angle / (2.0f * PI);
312   Объявляет — int IntAngle = FMath::FloorToInt(UnitAngle * float(1 << NumTangentBits) + 0.5f);
313   Записывает в QuantizedTangentAngle значение uint32(IntAngle & ((1 << NumTangentBits) - 1))
314   Возвращает true
317 Возвращает false
```

<a id="sym-959217"></a>

## Nanite::UnpackTangent

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 320 · function

```
FVector3f Nanite::UnpackTangent(uint32 & QuantizedTangentAngle,FVector3f TangentZ,uint32 NumTangentBits)
```

AST · строки 320–342

```
322 Объявляет — FVector3f LocalTangentZ = TangentZ;
324 Объявляет — const bool bSwapXZ = (FMath::Abs(TangentZ.Z) > FMath::Abs(TangentZ.X));
325 Если (bSwapXZ)
327   Вызывает Swap(LocalTangentZ.X, LocalTangentZ.Z)
330 Объявляет — const FVector3f LocalTangentRefX = FVector3f(-LocalTangentZ.Y, LocalTangentZ.X, 0.0f).GetSafeNormal();
331 Объявляет — const FVector3f LocalTangentRefY = (LocalTangentZ ^ LocalTangentRefX);
333 Объявляет — const float UnpackedAngle = float(QuantizedTangentAngle) / float(1 << NumTangentBits) * 2.0f * PI;
334 Объявляет — FVector3f UnpackedTangentX = (LocalTangentRefX * FMath::Cos(UnpackedAngle) + LocalTangentRefY * FMath::Sin(UnpackedAngle)).GetUnsafeNormal();
336 Если (bSwapXZ)
338   Вызывает Swap(UnpackedTangentX.X, UnpackedTangentX.Z)
341 Возвращает UnpackedTangentX
```

<a id="sym-959218"></a>

## Nanite::CalculateEncodingInfo

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 344 · function

```
void Nanite::CalculateEncodingInfo(FEncodingInfo & Info,const FCluster & Cluster,int32 NormalPrecision,int32 TangentPrecision,int32 BoneWeightPrecision)
```

AST · строки 344–497

```
346 Объявляет — const uint32 NumClusterVerts = Cluster.Verts.Num();
347 Объявляет — const uint32 NumClusterTris = Cluster.NumTris;
348 Объявляет — const uint32 NumClusterCurves = Cluster.NumCurves;
349 Объявляет — const uint32 MaxBones = Cluster.Verts.Format.NumBoneInfluences;
351 Вызывает FMemory::Memzero(Info)
354 Объявляет — const uint32 BitsPerIndex = NumClusterVerts > 1 && NumClusterTris > 1 ? (FGenericPlatformMath::FloorLog2(NumClusterVerts - 1) + 1) : 1;
355 Объявляет — const uint32 BitsPerTriangle = BitsPerIndex + 2 * 5;
356 Записывает в Info.BitsPerIndex значение BitsPerIndex
358 Объявляет — FPageSections& GpuSizes = Info.GpuSizes;
359 Записывает в GpuSizes.Cluster значение sizeof(FPackedCluster)
360 Записывает в GpuSizes.MaterialTable значение CalcMaterialTableSize(Cluster) * sizeof(uint32)
361 Записывает в GpuSizes.VertReuseBatchInfo значение Cluster.NumTris && Cluster.MaterialRanges.Num() > 3 ? CalcVertReuseBatchInfoSize(Cluster.MaterialRanges) * sizeof(uint32) : 0
362 Записывает в GpuSizes.DecodeInfo значение Cluster.Verts.Format.NumTexCoords * sizeof(FPackedUVHeader) + (MaxBones > 0 ? sizeof(FPackedBoneInfluenceHeader) : 0)
363 Записывает в GpuSizes.Index значение (NumClusterTris * BitsPerTriangle + 31) / 32 * 4
365 Записывает в GpuSizes.BrickData значение Cluster.Bricks.Num() * sizeof(FPackedBrick)
367 Объявляет — const uint32 NumPositions = (Cluster.NumTris != 0 || Cluster.NumCurves != 0) ? NumClusterVerts : 0;
368 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
369   Объявляет — const uint32 AttribBytesPerVertex = (3 * sizeof(float) + (Cluster.Verts.Format.bHasTangents ? (4 * sizeof(float)) : 0) + sizeof(uint32) + Cluster.Verts.Format.NumTexCoords * 2 * sizeof(float));
371   Записывает в Info.BitsPerAttribute значение AttribBytesPerVertex * 8
372   Записывает в Info.ColorMin значение FIntVector4(0, 0, 0, 0)
373   Записывает в Info.ColorBits значение FIntVector4(8, 8, 8, 8)
374   Записывает в Info.ColorMode значение NANITE_VERTEX_COLOR_MODE_VARIABLE
375   Записывает в Info.NormalPrecision значение 0
376   Записывает в Info.TangentPrecision значение 0
377   Записывает в Info.CurveRadiusBits значение 0
378   Записывает в Info.CurveRadiusScale значение 1
382   Записывает в GpuSizes.Position значение NumPositions * 3 * sizeof(float)
383   Записывает в GpuSizes.Attribute значение NumClusterVerts * AttribBytesPerVertex
384   Ветка препроцессора — #else
385     Записывает в Info.BitsPerAttribute значение 2 * NormalPrecision
387     Если (Cluster.Verts.Format.bHasTangents)
389       Обновляет Info.BitsPerAttribute операцией += с 1 + TangentPrecision
392     Вызывает check(NumClusterVerts > 0)
393     Объявляет — const bool bIsLeaf = (Cluster.GeneratingGroupIndex == MAX_uint32);
396     Записывает в Info.NormalPrecision значение NormalPrecision
397     Записывает в Info.TangentPrecision значение TangentPrecision
400     Записывает в Info.CurveRadiusBits значение 0
401     Записывает в Info.CurveRadiusScale значение 1
402     Если (Cluster.Verts.Format.bHasCurveRadius)
404       Объявляет — float CurveRadiusMax = 0;
405       Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
407         Записывает в CurveRadiusMax значение FMath::Max(CurveRadiusMax, Cluster.Verts.GetCurveRadius(i))
409       Объявляет — const float CurveRadiusScale = CurveRadiusMax > 0 ? CurveRadiusMax : 1.f;
410       Объявляет — const int32 CurveRadiusBits = NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS ;
412       Обновляет Info.BitsPerAttribute операцией += с CurveRadiusBits
413       Записывает в Info.CurveRadiusBits значение CurveRadiusBits
414       Записывает в Info.CurveRadiusScale значение CurveRadiusScale
418     Записывает в Info.ColorMode значение NANITE_VERTEX_COLOR_MODE_CONSTANT
419     Записывает в Info.ColorMin значение FIntVector4(255, 255, 255, 255)
420     Если (Cluster.Verts.Format.bHasColors)
422       Объявляет — FIntVector4 ColorMin = FIntVector4( 255, 255, 255, 255);
423       Объявляет — FIntVector4 ColorMax = FIntVector4( 0, 0, 0, 0);
424       Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
426         Объявляет — FColor Color = Cluster.Verts.GetColor(i).ToFColor(false);
427         Записывает в ColorMin.X значение FMath::Min(ColorMin.X, (int32)Color.R)
428         Записывает в ColorMin.Y значение FMath::Min(ColorMin.Y, (int32)Color.G)
429         Записывает в ColorMin.Z значение FMath::Min(ColorMin.Z, (int32)Color.B)
430         Записывает в ColorMin.W значение FMath::Min(ColorMin.W, (int32)Color.A)
431         Записывает в ColorMax.X значение FMath::Max(ColorMax.X, (int32)Color.R)
432         Записывает в ColorMax.Y значение FMath::Max(ColorMax.Y, (int32)Color.G)
433         Записывает в ColorMax.Z значение FMath::Max(ColorMax.Z, (int32)Color.B)
434         Записывает в ColorMax.W значение FMath::Max(ColorMax.W, (int32)Color.A)
437       Объявляет — const FIntVector4 ColorDelta = ColorMax - ColorMin;
438       Объявляет — const int32 R_Bits = FMath::CeilLogTwo(ColorDelta.X + 1);
439       Объявляет — const int32 G_Bits = FMath::CeilLogTwo(ColorDelta.Y + 1);
440       Объявляет — const int32 B_Bits = FMath::CeilLogTwo(ColorDelta.Z + 1);
441       Объявляет — const int32 A_Bits = FMath::CeilLogTwo(ColorDelta.W + 1);
443       Объявляет — uint32 NumColorBits = R_Bits + G_Bits + B_Bits + A_Bits;
444       Обновляет Info.BitsPerAttribute операцией += с NumColorBits
445       Записывает в Info.ColorMin значение ColorMin
446       Записывает в Info.ColorBits значение FIntVector4(R_Bits, G_Bits, B_Bits, A_Bits)
447       Если (NumColorBits > 0)
449         Записывает в Info.ColorMode значение NANITE_VERTEX_COLOR_MODE_VARIABLE
453     Объявляет — const int NumMantissaBits = NANITE_UV_FLOAT_NUM_MANTISSA_BITS;
454     Цикл — for( uint32 UVIndex = 0; UVIndex < Cluster.Verts.Format.NumTexCoords; UVIndex++ )
456       Объявляет — FUintVector2 UVMin = FUintVector2(0xFFFFFFFFu, 0xFFFFFFFFu);
457       Объявляет — FUintVector2 UVMax = FUintVector2(0u, 0u);
459       Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
461         Объявляет — const FVector2f& UV = Cluster.Verts.GetUVs(i)[UVIndex];
463         Объявляет — const uint32 EncodedU = EncodeUVFloat(UV.X, NumMantissaBits);
464         Объявляет — const uint32 EncodedV = EncodeUVFloat(UV.Y, NumMantissaBits);
466         Записывает в UVMin.X значение FMath::Min(UVMin.X, EncodedU)
467         Записывает в UVMin.Y значение FMath::Min(UVMin.Y, EncodedV)
468         Записывает в UVMax.X значение FMath::Max(UVMax.X, EncodedU)
469         Записывает в UVMax.Y значение FMath::Max(UVMax.Y, EncodedV)
472       Объявляет — const FUintVector2 UVDelta = UVMax - UVMin;
474       Объявляет — FUVInfo& UVInfo = Info.UVs[UVIndex];
475       Записывает в UVInfo.Min значение UVMin
476       Записывает в UVInfo.NumBits.X значение FMath::CeilLogTwo(UVDelta.X + 1u)
477       Записывает в UVInfo.NumBits.Y значение FMath::CeilLogTwo(UVDelta.Y + 1u)
479       Обновляет Info.BitsPerAttribute операцией += с UVInfo.NumBits.X + UVInfo.NumBits.Y
482     Если (MaxBones > 0)
484       Вызывает CalculateInfluences(Info.BoneInfluence, Cluster, BoneWeightPrecision)
487       Объявляет — const uint32 VertexInfluenceSize = ( NumClusterVerts * Info.BoneInfluence.NumVertexBoneInfluences * ( Info.BoneInfluence.NumVertexBoneIndexBits + Info.BoneInfluence.NumVertexBoneWeightBits ) + 31) / 32 * 4;
488       Записывает в GpuSizes.BoneInfluence значение VertexInfluenceSize
490       Вызывает check(IsAligned(GpuSizes.BoneInfluence, 4))
493     Объявляет — const uint32 PositionBitsPerVertex = Cluster.QuantizedPosBits.X + Cluster.QuantizedPosBits.Y + Cluster.QuantizedPosBits.Z;
494     Записывает в GpuSizes.Position значение (NumPositions * PositionBitsPerVertex + 31) / 32 * 4
495     Записывает в GpuSizes.Attribute значение (NumClusterVerts * Info.BitsPerAttribute + 31) / 32 * 4
```

<a id="sym-959219"></a>

## Nanite::EncodeGeometryData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 499 · function

```
void Nanite::EncodeGeometryData(const uint32 LocalClusterIndex,const FCluster & Cluster,const FEncodingInfo & EncodingInfo,const TArrayView<uint16> PageDependencies,const TArray<TMap<FVariableVertex,FVertexMapEntry>> & PageVertexMaps,TMap<FVariableVertex,uint32> & UniqueVertices,uint32 & NumCodedVertices,FPageStreams & Streams)
```

AST · строки 499–933

```
503 Объявляет — const uint32 NumClusterVerts = Cluster.Verts.Num();
504 Объявляет — const uint32 NumClusterTris = Cluster.NumTris;
505 Объявляет — const uint32 NumClusterCurves = Cluster.NumCurves;
507 Вызывает Streams.VertexRefBitmask.AddZeroed(NANITE_MAX_CLUSTER_VERTICES / 32)
509 Объявляет — TArray<uint32> UniqueToVertexIndex;
511 Объявляет — bool bUseVertexRefs = NumClusterTris > 0 && !NANITE_USE_UNCOMPRESSED_VERTEX_DATA;
512 Если ( !bUseVertexRefs )
514   Записывает в NumCodedVertices значение NumClusterVerts
516 Иначе
519   Операция — struct FVertexRef { uint32 PageIndex; uint32 LocalClusterIndex; uint32 VertexIndex; }
525   Объявляет — TArray<FVertexRef> VertexRefs;
527   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumClusterVerts; VertexIndex++)
529     Объявляет — FVariableVertex Vertex;
530     Записывает в Vertex.Data значение &Cluster.Verts.Array[ VertexIndex * Cluster.Verts.GetVertSize() ]
531     Записывает в Vertex.SizeInBytes значение Cluster.Verts.GetVertSize() * sizeof(float)
533     Объявляет — FVertexRef VertexRef = {};
534     Объявляет — bool bFound = false;
537     Цикл — for (int32 SrcPageIndexIndex = 0; SrcPageIndexIndex < PageDependencies.Num(); SrcPageIndexIndex++)
539       Объявляет — uint32 SrcPageIndex = PageDependencies[SrcPageIndexIndex];
540       Объявляет — const FVertexMapEntry* EntryPtr = PageVertexMaps[SrcPageIndex].Find(Vertex);
541       Если (EntryPtr)
543         Записывает в VertexRef значение FVertexRef{ (uint32)SrcPageIndexIndex + 1, EntryPtr->LocalClusterIndex, EntryPtr->VertexIndex }
544         Записывает в bFound значение true
545         Выходит из ближайшего цикла или switch — break;
549     Если (!bFound)
552       Объявляет — uint32* VertexPtr = UniqueVertices.Find(Vertex);
553       Если (VertexPtr)
555         Записывает в VertexRef значение FVertexRef{ 0, (*VertexPtr >> NANITE_MAX_CLUSTER_VERTICES_BITS), *VertexPtr & NANITE_MAX_CLUSTER_VERTICES_MASK }
556         Записывает в bFound значение true
560     Если (bFound)
562       Вызывает VertexRefs.Add(VertexRef)
563       Объявляет — const uint32 BitIndex = (LocalClusterIndex << NANITE_MAX_CLUSTER_VERTICES_BITS) + VertexIndex;
564       Обновляет Streams.VertexRefBitmask[BitIndex >> 5] операцией |= с 1u << (BitIndex & 31)
566     Иначе
568       Объявляет — uint32 Val = (LocalClusterIndex << NANITE_MAX_CLUSTER_VERTICES_BITS) | (uint32)VertexIndex;
569       Вызывает UniqueVertices.Add(Vertex, Val)
570       Вызывает UniqueToVertexIndex.Add(VertexIndex)
573   Записывает в NumCodedVertices значение UniqueToVertexIndex.Num()
575   Операция — struct FClusterRef { uint32 PageIndex; uint32 ClusterIndex; bool operator==(const FClusterRef& Other) const { return PageIndex == Other.PageIndex && ClusterIndex == Other.ClusterIndex; } bool operator<(const FClusterRef& Other) const { return (PageIndex != Other.PageIndex) ? (PageIndex < Other.PageIndex) : (ClusterIndex < Other.ClusterIndex); } }
585   Объявляет — TArray<FClusterRef> ClusterRefs;
586   Перебор — for (const FVertexRef& Ref : VertexRefs)
587     Вызывает ClusterRefs.AddUnique(FClusterRef{ Ref.PageIndex, Ref.LocalClusterIndex })
589   Вызывает ClusterRefs.Sort()
591   Перебор — for (const FClusterRef& Ref : ClusterRefs)
593     Вызывает Streams.PageClusterPair.Add((Ref.PageIndex << NANITE_MAX_CLUSTERS_PER_PAGE_BITS) | Ref.ClusterIndex)
597   Объявляет — uint32 PrevVertexIndex = 0;
598   Перебор — for (const FVertexRef& Ref : VertexRefs)
600     Объявляет — uint32 PageClusterIndex = ClusterRefs.Find(FClusterRef{ Ref.PageIndex, Ref.LocalClusterIndex });
601     Вызывает check(PageClusterIndex < 256)
602     Объявляет — const uint32 VertexIndexDelta = (Ref.VertexIndex - PrevVertexIndex) & 0xFF;
603     Вызывает Streams.VertexRef.Add(uint16((PageClusterIndex << NANITE_MAX_CLUSTER_VERTICES_BITS) | EncodeZigZag(ShortestWrap(VertexIndexDelta, 8))))
604     Записывает в PrevVertexIndex значение Ref.VertexIndex
608 Объявляет — const uint32 BitsPerIndex = EncodingInfo.BitsPerIndex;
611 Ветка препроцессора — #if NANITE_USE_STRIP_INDICES
612   Цикл — for (uint32 i = 0; i < NANITE_MAX_CLUSTER_TRIANGLES / 32; i++)
614     Вызывает Streams.StripBitmask.Add(Cluster.StripDesc.Bitmasks[i][0])
615     Вызывает Streams.StripBitmask.Add(Cluster.StripDesc.Bitmasks[i][1])
616     Вызывает Streams.StripBitmask.Add(Cluster.StripDesc.Bitmasks[i][2])
618   Вызывает Streams.Index.Append(Cluster.StripIndexData)
619   Ветка препроцессора — #else
620     Цикл — for (uint32 i = 0; i < NumClusterTris * 3; i++)
622       Объявляет — uint32 Index = Cluster.Indexes[i];
623       Вызывает Streams.Index.Add(Cluster.Indexes[i])
627 Вызывает check(NumClusterVerts > 0)
629 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
630   Объявляет — FBitWriter BitWriter_Position(Streams.LowByte);
631   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumClusterVerts; VertexIndex++)
633     Объявляет — const FVector3f& Position = Cluster.Verts.GetPosition(VertexIndex);
634     Вызывает BitWriter_Position.PutBits(*(uint32*)&Position.X, 32)
635     Вызывает BitWriter_Position.PutBits(*(uint32*)&Position.Y, 32)
636     Вызывает BitWriter_Position.PutBits(*(uint32*)&Position.Z, 32)
638   Вызывает BitWriter_Position.Flush(sizeof(uint32))
640   Объявляет — FBitWriter BitWriter_Attribute(Streams.MidByte);
641   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumClusterVerts; VertexIndex++)
644     Объявляет — const FVector3f& Normal = Cluster.Verts.GetNormal(VertexIndex);
645     Вызывает BitWriter_Attribute.PutBits(*(uint32*)&Normal.X, 32)
646     Вызывает BitWriter_Attribute.PutBits(*(uint32*)&Normal.Y, 32)
647     Вызывает BitWriter_Attribute.PutBits(*(uint32*)&Normal.Z, 32)
649     Если (Cluster.Verts.Format.bHasTangents)
651       Объявляет — const FVector3f TangentX = Cluster.Verts.GetTangentX(VertexIndex);
652       Вызывает BitWriter_Attribute.PutBits(*(uint32*)&TangentX.X, 32)
653       Вызывает BitWriter_Attribute.PutBits(*(uint32*)&TangentX.Y, 32)
654       Вызывает BitWriter_Attribute.PutBits(*(uint32*)&TangentX.Z, 32)
656       Объявляет — const float TangentYSign = Cluster.Verts.GetTangentYSign(VertexIndex) < 0.0f ? -1.0f : 1.0f;
657       Вызывает BitWriter_Attribute.PutBits(*(uint32*)&TangentYSign, 32)
661     Если (Cluster.Verts.Format.bHasCurveRadius)
663       Объявляет — uint32 CurveRadiusDW = *(uint32*)&Cluster.Verts.GetCurveRadius(VertexIndex);
664       Вызывает BitWriter_Attribute.PutBits(CurveRadiusDW, 32)
668     Объявляет — uint32 ColorDW = Cluster.Verts.Format.bHasColors ? Cluster.Verts.GetColor(VertexIndex).ToFColor(false).DWColor() : 0xFFFFFFFFu;
669     Вызывает BitWriter_Attribute.PutBits(ColorDW, 32)
672     Если (Cluster.Verts.Format.NumTexCoords > 0)
674       Объявляет — const FVector2f* UVs = Cluster.Verts.GetUVs(VertexIndex);
675       Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < Cluster.Verts.Format.NumTexCoords; TexCoordIndex++)
677         Объявляет — const FVector2f UV = (TexCoordIndex < Cluster.Verts.Format.NumTexCoords) ? UVs[TexCoordIndex] : FVector2f(0.0f);
678         Вызывает BitWriter_Attribute.PutBits(*(uint32*)&UV.X, 32)
679         Вызывает BitWriter_Attribute.PutBits(*(uint32*)&UV.Y, 32)
683   Вызывает BitWriter_Attribute.Flush(sizeof(uint32))
684   Ветка препроцессора — #else
685     Объявляет — const uint32 NumUniqueToVertices = bUseVertexRefs ? UniqueToVertexIndex.Num() : NumClusterVerts;
688     Объявляет — TArray<FIntVector2, TInlineAllocator<NANITE_MAX_CLUSTER_VERTICES*NANITE_MAX_UVS>> PackedUVs;
689     Вызывает PackedUVs.AddUninitialized( NumClusterVerts * Cluster.Verts.Format.NumTexCoords )
691     Объявляет — const uint32 NumMantissaBits = NANITE_UV_FLOAT_NUM_MANTISSA_BITS;
692     Цикл — for( uint32 UVIndex = 0; UVIndex < Cluster.Verts.Format.NumTexCoords; UVIndex++ )
694       Объявляет — const FUVInfo& UVInfo = EncodingInfo.UVs[UVIndex];
695       Объявляет — const uint32 NumTexCoordValuesU = 1u << UVInfo.NumBits.X;
696       Объявляет — const uint32 NumTexCoordValuesV = 1u << UVInfo.NumBits.Y;
698       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
700         Объявляет — uint32 VertexIndex = LocalVertexIndex;
701         Если ( bUseVertexRefs )
702           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
704         Объявляет — const FVector2f UV = (UVIndex < Cluster.Verts.Format.NumTexCoords) ? Cluster.Verts.GetUVs(VertexIndex)[UVIndex] : FVector2f(0.0f);
706         Объявляет — uint32 EncodedU = EncodeUVFloat(UV.X, NumMantissaBits);
707         Объявляет — uint32 EncodedV = EncodeUVFloat(UV.Y, NumMantissaBits);
709         Вызывает check(EncodedU >= UVInfo.Min.X)
710         Вызывает check(EncodedV >= UVInfo.Min.Y)
711         Обновляет EncodedU операцией -= с UVInfo.Min.X
712         Обновляет EncodedV операцией -= с UVInfo.Min.Y
714         Вызывает check(EncodedU >= 0 && EncodedU < NumTexCoordValuesU)
715         Вызывает check(EncodedV >= 0 && EncodedV < NumTexCoordValuesV)
716         Записывает в PackedUVs[NumClusterVerts * UVIndex + VertexIndex].X значение (int32)EncodedU
717         Записывает в PackedUVs[NumClusterVerts * UVIndex + VertexIndex].Y значение (int32)EncodedV
721     Объявляет — auto WriteZigZagDelta = [&](const int32 Delta, const uint32 NumBytes) { const uint32 Value = EncodeZigZag(Delta); checkSlow(DecodeZigZag(Value) == Delta); checkSlow(NumBytes <= 3); checkSlow(Value < (1u << (NumBytes*8))); if (NumBytes >= 3) { Streams.HighByte.Add((Value >> 16) & 0xFFu); } if (NumBytes >= 2) { Streams.MidByte.Add((Value >> 8) & 0xFFu); } if (NumBytes >= 1) { Streams.LowByte.Add(Value & 0xFFu); } };
744     Объявляет — const uint32 BytesPerPositionComponent = (FMath::Max3(Cluster.QuantizedPosBits.X, Cluster.QuantizedPosBits.Y, Cluster.QuantizedPosBits.Z) + 7) / 8;
745     Объявляет — const uint32 BytesPerNormalComponent = (EncodingInfo.NormalPrecision + 7) / 8;
746     Объявляет — const uint32 BytesPerTangentComponent = (EncodingInfo.TangentPrecision + 1 + 7) / 8;
747     Объявляет — const uint32 BytesPerCurveRadiusComponent = (EncodingInfo.CurveRadiusBits + 7) / 8;
750     Если (!Cluster.IsVoxel())
752       Объявляет — FIntVector PrevPosition = FIntVector((1 << Cluster.QuantizedPosBits.X) >> 1, (1 << Cluster.QuantizedPosBits.Y) >> 1, (1 << Cluster.QuantizedPosBits.Z) >> 1);
754       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
756         Объявляет — uint32 VertexIndex = LocalVertexIndex;
757         Если ( bUseVertexRefs )
758           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
760         Объявляет — const FIntVector& Position = Cluster.QuantizedPositions[VertexIndex];
761         Объявляет — FIntVector PositionDelta = Position - PrevPosition;
763         Записывает в PositionDelta.X значение ShortestWrap(PositionDelta.X, Cluster.QuantizedPosBits.X)
764         Записывает в PositionDelta.Y значение ShortestWrap(PositionDelta.Y, Cluster.QuantizedPosBits.Y)
765         Записывает в PositionDelta.Z значение ShortestWrap(PositionDelta.Z, Cluster.QuantizedPosBits.Z)
767         Вызывает WriteZigZagDelta(PositionDelta.X, BytesPerPositionComponent)
768         Вызывает WriteZigZagDelta(PositionDelta.Y, BytesPerPositionComponent)
769         Вызывает WriteZigZagDelta(PositionDelta.Z, BytesPerPositionComponent)
770         Записывает в PrevPosition значение Position
774     Объявляет — FIntPoint PrevNormal = FIntPoint::ZeroValue;
776     Объявляет — TArray< uint32, TInlineAllocator<NANITE_MAX_CLUSTER_VERTICES> > PackedNormals;
777     Вызывает PackedNormals.AddUninitialized( NumClusterVerts )
780     Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
782       Объявляет — uint32 VertexIndex = LocalVertexIndex;
783       Если ( bUseVertexRefs )
784         Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
786       Объявляет — const uint32 PackedNormal = PackNormal(Cluster.Verts.GetNormal(VertexIndex), EncodingInfo.NormalPrecision);
787       Объявляет — const FIntPoint Normal = FIntPoint(PackedNormal & ((1u << EncodingInfo.NormalPrecision) - 1u), PackedNormal >> EncodingInfo.NormalPrecision);
788       Записывает в PackedNormals[LocalVertexIndex] значение PackedNormal
790       Объявляет — FIntPoint NormalDelta = Normal - PrevNormal;
791       Записывает в NormalDelta.X значение ShortestWrap(NormalDelta.X, EncodingInfo.NormalPrecision)
792       Записывает в NormalDelta.Y значение ShortestWrap(NormalDelta.Y, EncodingInfo.NormalPrecision)
793       Записывает в PrevNormal значение Normal
795       Вызывает WriteZigZagDelta(NormalDelta.X, BytesPerNormalComponent)
796       Вызывает WriteZigZagDelta(NormalDelta.Y, BytesPerNormalComponent)
801     Если (Cluster.Verts.Format.bHasTangents)
803       Объявляет — uint32 PrevTangentBits = 0u;
804       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
806         Объявляет — uint32 VertexIndex = LocalVertexIndex;
807         Если ( bUseVertexRefs )
808           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
810         Объявляет — const uint32 PackedTangentZ = PackedNormals[LocalVertexIndex];
812         Объявляет — FVector3f TangentX = Cluster.Verts.GetTangentX(VertexIndex);
813         Объявляет — const FVector3f UnpackedTangentZ = UnpackNormal(PackedTangentZ, EncodingInfo.NormalPrecision);
814         Вызывает checkSlow(UnpackedTangentZ.IsNormalized())
816         Объявляет — uint32 TangentBits = PrevTangentBits;
817         Если (TangentX.SquaredLength() > 1e-8f)
819           Записывает в TangentX значение TangentX.GetUnsafeNormal()
821           Объявляет — const bool bTangentYSign = Cluster.Verts.GetTangentYSign(VertexIndex) < 0.0f;
822           Объявляет — uint32 QuantizedTangentAngle;
823           Если (PackTangent(QuantizedTangentAngle, TangentX, UnpackedTangentZ, EncodingInfo.TangentPrecision))
825             Записывает в TangentBits значение (bTangentYSign ? (1 << EncodingInfo.TangentPrecision) : 0) | QuantizedTangentAngle
829         Объявляет — const uint32 TangentDelta = ShortestWrap(TangentBits - PrevTangentBits, EncodingInfo.TangentPrecision + 1);
830         Вызывает WriteZigZagDelta(TangentDelta, BytesPerTangentComponent)
832         Записывает в PrevTangentBits значение TangentBits
837     Если (Cluster.Verts.Format.bHasCurveRadius)
839       Объявляет — uint32 PrevCurveRadiusValue = 0u;
840       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
842         Объявляет — uint32 VertexIndex = LocalVertexIndex;
843         Если ( bUseVertexRefs )
844           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
846         Объявляет — const uint32 CurveRadius8bits = FMath::Clamp(uint32(Cluster.Verts.GetCurveRadius(VertexIndex) / EncodingInfo.CurveRadiusScale * 255.f), 0u, 0xFFu);
847         Объявляет — const uint32 CurveRadiusDelta = ShortestWrap(CurveRadius8bits - PrevCurveRadiusValue, EncodingInfo.CurveRadiusBits);
848         Вызывает WriteZigZagDelta(CurveRadiusDelta, BytesPerCurveRadiusComponent)
850         Записывает в PrevCurveRadiusValue значение CurveRadius8bits
855     Если (EncodingInfo.ColorMode == NANITE_VERTEX_COLOR_MODE_VARIABLE)
857       Объявляет — FIntVector4 PrevColor = FIntVector4(0);
858       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
860         Объявляет — uint32 VertexIndex = LocalVertexIndex;
861         Если ( bUseVertexRefs )
862           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
864         Объявляет — const FColor Color = Cluster.Verts.GetColor(VertexIndex).ToFColor(false);
865         Объявляет — const FIntVector4 ColorValue = FIntVector4(Color.R, Color.G, Color.B, Color.A) - EncodingInfo.ColorMin;
866         Объявляет — FIntVector4 ColorDelta = ColorValue - PrevColor;
868         Записывает в ColorDelta.X значение ShortestWrap(ColorDelta.X, EncodingInfo.ColorBits.X)
869         Записывает в ColorDelta.Y значение ShortestWrap(ColorDelta.Y, EncodingInfo.ColorBits.Y)
870         Записывает в ColorDelta.Z значение ShortestWrap(ColorDelta.Z, EncodingInfo.ColorBits.Z)
871         Записывает в ColorDelta.W значение ShortestWrap(ColorDelta.W, EncodingInfo.ColorBits.W)
873         Вызывает WriteZigZagDelta(ColorDelta.X, 1)
874         Вызывает WriteZigZagDelta(ColorDelta.Y, 1)
875         Вызывает WriteZigZagDelta(ColorDelta.Z, 1)
876         Вызывает WriteZigZagDelta(ColorDelta.W, 1)
878         Записывает в PrevColor значение ColorValue
883     Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < Cluster.Verts.Format.NumTexCoords; TexCoordIndex++)
885       Объявляет — const int32 NumTexCoordBitsU = EncodingInfo.UVs[TexCoordIndex].NumBits.X;
886       Объявляет — const int32 NumTexCoordBitsV = EncodingInfo.UVs[TexCoordIndex].NumBits.Y;
887       Объявляет — const uint32 BytesPerTexCoordComponent = (FMath::Max(NumTexCoordBitsU, NumTexCoordBitsV) + 7) / 8;
889       Объявляет — FIntVector2 PrevUV = FIntVector2::ZeroValue;
890       Цикл — for (uint32 LocalVertexIndex = 0; LocalVertexIndex < NumUniqueToVertices; LocalVertexIndex++)
892         Объявляет — uint32 VertexIndex = LocalVertexIndex;
893         Если ( bUseVertexRefs )
894           Записывает в VertexIndex значение UniqueToVertexIndex[LocalVertexIndex]
896         Объявляет — const FIntVector2 UV = PackedUVs[NumClusterVerts * TexCoordIndex + VertexIndex];
898         Объявляет — FIntVector2 UVDelta = UV - PrevUV;
899         Записывает в UVDelta.X значение ShortestWrap(UVDelta.X, NumTexCoordBitsU)
900         Записывает в UVDelta.Y значение ShortestWrap(UVDelta.Y, NumTexCoordBitsV)
901         Вызывает WriteZigZagDelta(UVDelta.X, BytesPerTexCoordComponent)
902         Вызывает WriteZigZagDelta(UVDelta.Y, BytesPerTexCoordComponent)
903         Записывает в PrevUV значение UV
907     Объявляет — const uint32 NumVertexBones = EncodingInfo.BoneInfluence.NumVertexBoneInfluences;
908     Если (NumVertexBones > 0)
911       Объявляет — FBitWriter BitWriter(Streams.BoneInfluence);
913       Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
915         Объявляет — const FVector2f* BoneInfluences = Cluster.Verts.GetBoneInfluences(i);
916         Цикл — for (uint32 j = 0; j < NumVertexBones; j++)
918           Объявляет — const uint32 BoneIndex = (uint32)BoneInfluences[j].X;
919           Объявляет — const uint32 BoneWeight = (uint32)BoneInfluences[j].Y;
920           Вызывает BitWriter.PutBits(BoneWeight ? BoneIndex : 0u, EncodingInfo.BoneInfluence.NumVertexBoneIndexBits)
922           Если (EncodingInfo.BoneInfluence.NumVertexBoneWeightBits > 0)
924             Вызывает BitWriter.PutBits(BoneWeight, EncodingInfo.BoneInfluence.NumVertexBoneWeightBits)
928       Вызывает BitWriter.Flush(sizeof(uint32))
```

<a id="sym-959220"></a>

## Nanite::EncodeGeometryData::FClusterRef::operator ==

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 580 · function

```
bool Nanite::EncodeGeometryData::FClusterRef::operator ==(const FClusterRef & Other) const
```

AST · строки 580–580

```
580 Возвращает PageIndex == Other.PageIndex && ClusterIndex == Other.ClusterIndex
```

<a id="sym-959221"></a>

## Nanite::EncodeGeometryData::FClusterRef::operator <

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 581 · function

```
bool Nanite::EncodeGeometryData::FClusterRef::operator <(const FClusterRef & Other) const
```

AST · строки 581–581

```
581 Возвращает (PageIndex != Other.PageIndex) ? (PageIndex < Other.PageIndex) : (ClusterIndex < Other.ClusterIndex)
```

<a id="sym-959222"></a>

## Nanite::EncodeGeometryData::__anon9b6bba5a0102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 721 · function

```
Nanite::EncodeGeometryData::__anon9b6bba5a0102(const int32 Delta, const uint32 NumBytes)
```

Лямбда AST · строки 721–742

```
721 Захват лямбды — [&]
722 Объявляет — const uint32 Value = EncodeZigZag(Delta);
723 Вызывает checkSlow(DecodeZigZag(Value) == Delta)
725 Вызывает checkSlow(NumBytes <= 3)
726 Вызывает checkSlow(Value < (1u << (NumBytes*8)))
728 Если (NumBytes >= 3)
730   Вызывает Streams.HighByte.Add((Value >> 16) & 0xFFu)
733 Если (NumBytes >= 2)
735   Вызывает Streams.MidByte.Add((Value >> 8) & 0xFFu)
738 Если (NumBytes >= 1)
740   Вызывает Streams.LowByte.Add(Value & 0xFFu)
```

<a id="sym-959223"></a>

## Nanite::BuildVertexMaps

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 935 · function

```
TArray<TMap<FVariableVertex,FVertexMapEntry>> Nanite::BuildVertexMaps(const TArray<FPage> & Pages,const TArray<FCluster> & Clusters,const TArray<FClusterGroupPart> & Parts)
```

AST · строки 935–963

```
937 Объявляет — TArray<TMap<FVariableVertex, FVertexMapEntry>> VertexMaps;
938 Вызывает VertexMaps.SetNum(Pages.Num())
940 Вызывает ParallelFor( TEXT("NaniteEncode.BuildVertexMaps.PF"), Pages.Num(), 1, [&VertexMaps, &Pages, &Clusters, &Parts](int32 PageIndex) { const FPage& Page = Pages[PageIndex]; ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; if (Cluster.Verts.Num() == 0) // TODO: Skip voxels for now. Currently, voxel almost never match parents exactly. return; for (uint32 VertexIndex = 0; VertexIndex < Cluster.Verts.Num(); VertexIndex++) { FVariableVertex Vertex; Vertex.Data = &Cluster.Verts.Array[VertexIndex * Cluster.Verts.GetVertSize()]; Vertex.SizeInBytes = Cluster.Verts.GetVertSize() * sizeof(float); FVertexMapEntry Entry; Entry.LocalClusterIndex = LocalClusterIndex; Entry.VertexIndex = VertexIndex; VertexMaps[PageIndex].Add(Vertex, Entry); } }); })
962 Возвращает VertexMaps
```

<a id="sym-959224"></a>

## Nanite::BuildVertexMaps::__anon9b6bba5a0202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 941 · function

```
Nanite::BuildVertexMaps::__anon9b6bba5a0202(int32 PageIndex)
```

Лямбда AST · строки 941–961

```
940 Захват лямбды — [&VertexMaps, &Pages, &Clusters, &Parts]
942 Объявляет — const FPage& Page = Pages[PageIndex];
943 Вызывает ProcessPageClusters(Page, Parts, [&](uint32 LocalClusterIndex, uint32 ClusterIndex) { const FCluster& Cluster = Clusters[ClusterIndex]; if (Cluster.Verts.Num() == 0) // TODO: Skip voxels for now. Currently, voxel almost never match parents exactly. return; for (uint32 VertexIndex = 0; VertexIndex < Cluster.Verts.Num(); VertexIndex++) { FVariableVertex Vertex; Vertex.Data = &Cluster.Verts.Array[VertexIndex * Cluster.Verts.GetVertSize()]; Vertex.SizeInBytes = Cluster.Verts.GetVertSize() * sizeof(float); FVertexMapEntry Entry; Entry.LocalClusterIndex = LocalClusterIndex; Entry.VertexIndex = VertexIndex; VertexMaps[PageIndex].Add(Vertex, Entry); } })
```

<a id="sym-959225"></a>

## Nanite::BuildVertexMaps::__anon9b6bba5a0202::__anon9b6bba5a0302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 944 · function

```
Nanite::BuildVertexMaps::__anon9b6bba5a0202::__anon9b6bba5a0302(uint32 LocalClusterIndex, uint32 ClusterIndex)
```

Лямбда AST · строки 944–960

```
943 Захват лямбды — [&]
945 Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
947 Если (Cluster.Verts.Num() == 0)
948   Завершает вызов без значения
950 Цикл — for (uint32 VertexIndex = 0; VertexIndex < Cluster.Verts.Num(); VertexIndex++)
952   Объявляет — FVariableVertex Vertex;
953   Записывает в Vertex.Data значение &Cluster.Verts.Array[VertexIndex * Cluster.Verts.GetVertSize()]
954   Записывает в Vertex.SizeInBytes значение Cluster.Verts.GetVertSize() * sizeof(float)
955   Объявляет — FVertexMapEntry Entry;
956   Записывает в Entry.LocalClusterIndex значение LocalClusterIndex
957   Записывает в Entry.VertexIndex значение VertexIndex
958   Вызывает VertexMaps[PageIndex].Add(Vertex, Entry)
```

<a id="sym-959226"></a>

## Nanite::CalculateEncodingInfos

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 966 · function

```
void Nanite::CalculateEncodingInfos(TArray<FEncodingInfo> & EncodingInfos,const TArray<FCluster> & Clusters,int32 NormalPrecision,int32 TangentPrecision,int32 BoneWeightPrecision)
```

AST · строки 966–982

```
974 Объявляет — uint32 NumClusters = Clusters.Num();
975 Вызывает EncodingInfos.SetNumUninitialized(NumClusters)
977 Вызывает ParallelFor(TEXT("NaniteEncode.CalculateEncodingInfos.PF"), Clusters.Num(), 128, [&](uint32 ClusterIndex) { CalculateEncodingInfo(EncodingInfos[ClusterIndex], Clusters[ClusterIndex], NormalPrecision, TangentPrecision, BoneWeightPrecision); })
```

<a id="sym-959227"></a>

## Nanite::CalculateEncodingInfos::__anon9b6bba5a0402

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.cpp, строка 979 · function

```
Nanite::CalculateEncodingInfos::__anon9b6bba5a0402(uint32 ClusterIndex)
```

Лямбда AST · строки 979–981

```
978 Захват лямбды — [&]
980 Вызывает CalculateEncodingInfo(EncodingInfos[ClusterIndex], Clusters[ClusterIndex], NormalPrecision, TangentPrecision, BoneWeightPrecision)
```

<a id="sym-959228"></a>

## Nanite::FVariableVertex::operator ==

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.h, строка 18 · function

```
bool Nanite::FVariableVertex::operator ==(FVariableVertex Other) const
```

AST · строки 18–21

```
20 Возвращает Other.SizeInBytes == SizeInBytes && 0 == FMemory::Memcmp( Data, Other.Data, SizeInBytes )
```

<a id="sym-959229"></a>

## Nanite::GetTypeHash

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.h, строка 24 · function

```
uint32 Nanite::GetTypeHash(FVariableVertex Vert)
```

AST · строки 24–27

```
26 Возвращает CityHash32( (const char*)Vert.Data, Vert.SizeInBytes )
```

<a id="sym-959230"></a>

## Nanite::CalculateEncodingInfos

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.h, строка 35 · prototype

```
void Nanite::CalculateEncodingInfos(TArray<FEncodingInfo> & EncodingInfos,const TArray<FCluster> & Clusters,int32 NormalPrecision,int32 TangentPrecision,int32 BoneWeightPrecision)
```

[Разбор связанной реализации](symbols-0960.md#sym-959226)

<a id="sym-959231"></a>

## Nanite::EncodeGeometryData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.h, строка 43 · prototype

```
void Nanite::EncodeGeometryData(const uint32 LocalClusterIndex,const FCluster & Cluster,const FEncodingInfo & EncodingInfo,const TArrayView<uint16> PageDependencies,const TArray<TMap<FVariableVertex,FVertexMapEntry>> & PageVertexMaps,TMap<FVariableVertex,uint32> & UniqueVertices,uint32 & NumCodedVertices,FPageStreams & Streams)
```

[Разбор связанной реализации](symbols-0960.md#sym-959219)

<a id="sym-959232"></a>

## Nanite::BuildVertexMaps

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeGeometryData.h, строка 52 · prototype

```
TArray<TMap<FVariableVertex,FVertexMapEntry>> Nanite::BuildVertexMaps(const TArray<FPage> & Pages,const TArray<FCluster> & Clusters,const TArray<FClusterGroupPart> & Parts)
```

[Разбор связанной реализации](symbols-0960.md#sym-959223)

<a id="sym-959233"></a>

## Nanite::FIntermediateNode::IsLeaf

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 29 · function

```
bool Nanite::FIntermediateNode::IsLeaf() const
```

Результат определяет оператор != для левого операнда PartIndex и правого операнда MAX_uint32.

AST · строки 29–29

```
29 Возвращает PartIndex != MAX_uint32
```

<a id="sym-959234"></a>

## Nanite::FIntermediateNode::IsAssemblyRef

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 30 · function

```
bool Nanite::FIntermediateNode::IsAssemblyRef() const
```

Результат определяет оператор != для левого операнда NewAssemblyInstanceIndex и правого операнда MAX_uint32.

AST · строки 30–30

```
30 Возвращает NewAssemblyInstanceIndex != MAX_uint32
```

<a id="sym-959235"></a>

## Nanite::PackNumBones_BoneIndicesOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 47 · function

```
uint32 Nanite::PackNumBones_BoneIndicesOffset(uint32 NumBones,uint32 BoneIndicesOffset)
```

AST · строки 47–52

```
49 Вызывает check(NumBones <= (1u << NANITE_HIERARCHY_NUM_BONES_BITS) - 1u)
50 Вызывает check(BoneIndicesOffset <= (1u << NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS) - 1u)
51 Возвращает BoneIndicesOffset | (NumBones << NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS)
```

<a id="sym-959236"></a>

## Nanite::UnpackNumBones_BoneIndicesOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 54 · function

```
void Nanite::UnpackNumBones_BoneIndicesOffset(uint32 Packed,uint32 & OutNumBones,uint32 & OutBoneIndicesOffset)
```

AST · строки 54–58

```
56 Записывает в OutBoneIndicesOffset значение Packed & ((1u << NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS) - 1u)
57 Записывает в OutNumBones значение Packed >> NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS
```

<a id="sym-959237"></a>

## Nanite::MergeLists

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 60 · function

```
TArray<uint32> Nanite::MergeLists(const TArray<uint32> & List0,const TArray<uint32> & List1)
```

AST · строки 60–91

```
62 Объявляет — TArray<uint32> MergedList;
63 Вызывает MergedList.Reserve(List0.Num() + List1.Num())
65 Объявляет — int32 Index0 = 0;
66 Объявляет — int32 Index1 = 0;
68 Цикл с условием — while (Index0 < List0.Num() && Index1 < List1.Num())
70   Объявляет — const uint32 Value0 = List0[Index0];
71   Объявляет — const uint32 Value1 = List1[Index1];
72   Объявляет — const uint32 MinValue = FMath::Min(Value0, Value1);
74   Обновляет Index0 операцией += с (Value0 == MinValue) ? 1 : 0
75   Обновляет Index1 операцией += с (Value1 == MinValue) ? 1 : 0
77   Вызывает MergedList.Add(MinValue)
80 Цикл с условием — while (Index0 < List0.Num())
82   Вызывает MergedList.Add(List0[Index0++])
85 Цикл с условием — while (Index1 < List1.Num())
87   Вызывает MergedList.Add(List1[Index1++])
90 Возвращает MergedList
```

<a id="sym-959238"></a>

## Nanite::AppendToBoneList

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 93 · function

```
void Nanite::AppendToBoneList(TArray<uint32> & List,const TArray<uint32> & ToAppend,bool & bOverflow)
```

AST · строки 93–111

```
95 Если (bOverflow)
96   Завершает вызов без значения
98 Если (ToAppend.Num() == 0)
100   Вызывает List.Empty()
101   Записывает в bOverflow значение true
102   Завершает вызов без значения
105 Записывает в List значение MergeLists(List, ToAppend)
106 Если (List.Num() > NANITE_MAX_HIERARCHY_BONE_INFLUENCES)
108   Вызывает List.Empty()
109   Записывает в bOverflow значение true
```

<a id="sym-959239"></a>

## Nanite::WriteDotGraph

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 113 · function

```
void Nanite::WriteDotGraph(const TArray<FHierarchyNode> & Nodes)
```

AST · строки 113–173

```
115 Объявляет — auto IsEnabled = [](const FHierarchyNode& Node, uint32 ChildIndex) -> bool { return Node.NumChildren[ChildIndex] != 0u; };
120 Объявляет — auto IsLeaf = [](const FHierarchyNode& Node, uint32 ChildIndex) -> bool { return Node.ClusterGroupPartIndex[ChildIndex] != MAX_uint32; };
125 Вызывает FGenericPlatformMisc::LowLevelOutputDebugString(TEXT("digraph {\n"))
126 Вызывает FGenericPlatformMisc::LowLevelOutputDebugString(TEXT("node[shape = record]\n"))
128 Объявляет — TSet<uint32> ReferencedNodes;
130 Объявляет — const uint32 NumNodes = Nodes.Num();
131 Цикл — for (uint32 NodeIndex = 0; NodeIndex < NumNodes; NodeIndex++)
133   Объявляет — const FHierarchyNode& Node = Nodes[NodeIndex];
135   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NANITE_MAX_BVH_NODE_FANOUT; ChildIndex++)
137     Если (IsEnabled(Node, ChildIndex) && !IsLeaf(Node, ChildIndex))
139       Объявляет — const uint32 ChildNodeIndex = Node.ChildrenStartIndex[ChildIndex];
141       Вызывает FGenericPlatformMisc::LowLevelOutputDebugStringf(TEXT("n%d->n%d\n"), NodeIndex, ChildNodeIndex)
142       Вызывает ReferencedNodes.Add(NodeIndex)
143       Вызывает ReferencedNodes.Add(ChildNodeIndex)
148 Перебор — for (uint32 NodeIndex : ReferencedNodes)
150   Объявляет — const FHierarchyNode& Node = Nodes[NodeIndex];
152   Объявляет — FString Str = FString::Printf(TEXT("n%d [label=\""), NodeIndex);
153   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NANITE_MAX_BVH_NODE_FANOUT; ChildIndex++)
155     Если (IsEnabled(Node, ChildIndex))
157       Если (ChildIndex != 0)
158         Обновляет Str операцией += с TEXT("|")
160       Обновляет Str операцией += с FString::Printf(TEXT("{%.2f|<f%d>%.2f}"), Node.MaxParentLODErrors[ChildIndex], ChildIndex, Node.LODBounds[ChildIndex].W )
167   Обновляет Str операцией += с TEXT("\"]\n")
168   Вызывает FGenericPlatformMisc::LowLevelOutputDebugStringf(*Str)
172 Вызывает FGenericPlatformMisc::LowLevelOutputDebugString(TEXT("\n}\n"))
```

<a id="sym-959240"></a>

## Nanite::WriteDotGraph::__anon70bb33530102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 116 · function

```
bool Nanite::WriteDotGraph::__anon70bb33530102(const FHierarchyNode& Node, uint32 ChildIndex)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Возвращает Node.NumChildren[ChildIndex] != 0u
```

<a id="sym-959241"></a>

## Nanite::WriteDotGraph::__anon70bb33530202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 121 · function

```
bool Nanite::WriteDotGraph::__anon70bb33530202(const FHierarchyNode& Node, uint32 ChildIndex)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает Node.ClusterGroupPartIndex[ChildIndex] != MAX_uint32
```

<a id="sym-959242"></a>

## Nanite::BuildHierarchyRecursive

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 175 · function

```
uint32 Nanite::BuildHierarchyRecursive(TArray<FHierarchyNode> & HierarchyNodes,TArray<FIntermediateNode> & Nodes,const FClusterDAG & ClusterDAG,TArray<FClusterGroupPart> & Parts,uint32 AssemblyInstanceIndex,uint32 CurrentNodeIndex,bool & bOutIsInstanceDependent)
```

AST · строки 175–331

```
185 Объявляет — const FIntermediateNode& INode = Nodes[ CurrentNodeIndex ];
186 Вызывает check( INode.PartIndex == MAX_uint32 )
187 Вызывает check( !INode.IsLeaf() )
189 Объявляет — uint32 HNodeIndex = HierarchyNodes.Num();
190 Вызывает HierarchyNodes.AddZeroed()
192 Записывает в bOutIsInstanceDependent значение false
194 Объявляет — uint32 NumChildren = INode.Children.Num();
195 Вызывает check(NumChildren <= NANITE_MAX_BVH_NODE_FANOUT)
196 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++ )
198   Объявляет — uint32 ChildNodeIndex = INode.Children[ ChildIndex ];
199   Объявляет — const FIntermediateNode* ChildNode = &Nodes[ ChildNodeIndex ];
200   Объявляет — const uint32 ChildNewAssemblyInstanceIndex = ChildNode->NewAssemblyInstanceIndex;
202   Объявляет — uint32 ChildAssemblyInstanceIndex = AssemblyInstanceIndex;
203   Если ( ChildNode->AssemblyRootIndex != MAX_uint32 )
206     Записывает в ChildNodeIndex значение ChildNode->AssemblyRootIndex
207     Записывает в ChildNode значение &Nodes[ ChildNodeIndex ]
208     Вызывает check( ChildNode->AssemblyRootIndex == MAX_uint32 )
210     Записывает в ChildAssemblyInstanceIndex значение ChildNewAssemblyInstanceIndex
213   Если ( ChildNode->IsLeaf() )
216     Объявляет — FClusterGroupPart& Part = Parts[ChildNode->PartIndex];
217     Объявляет — const FClusterGroup& Group = ClusterDAG.Groups[Part.GroupIndex];
219     Объявляет — FSphere3f LODBounds = Group.LODBounds;
220     Объявляет — float ParentLODError = Group.ParentLODError;
221     Если ( Group.bRoot && ChildAssemblyInstanceIndex != MAX_uint32 )
223       Записывает в LODBounds значение ClusterDAG.AssemblyInstanceData[ ChildAssemblyInstanceIndex ].LODBounds
224       Записывает в ParentLODError значение ClusterDAG.AssemblyInstanceData[ ChildAssemblyInstanceIndex ].ParentLODError
226       Объявляет — const FMatrix44f& Transform = ClusterDAG.AssemblyInstanceData[ ChildAssemblyInstanceIndex ].Transform;
227       Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
230       Записывает в LODBounds.Center значение Transform.InverseTransformPosition( LODBounds.Center )
231       Обновляет LODBounds.W операцией /= с MaxScale
232       Обновляет ParentLODError операцией /= с MaxScale
234       Вызывает check( ParentLODError >= 0.0f )
235       Записывает в bOutIsInstanceDependent значение true
238     Объявляет — FHierarchyNode& HNode = HierarchyNodes[HNodeIndex];
239     Записывает в HNode.Bounds[ChildIndex] значение Part.Bounds
240     Записывает в HNode.LODBounds[ChildIndex] значение LODBounds
241     Записывает в HNode.MinLODErrors[ChildIndex] значение Part.MinLODError
242     Записывает в HNode.MaxParentLODErrors[ChildIndex] значение ParentLODError
243     Записывает в HNode.ChildrenStartIndex[ChildIndex] значение 0xFFFFFFFFu
244     Записывает в HNode.NumChildren[ChildIndex] значение Part.Clusters.Num()
245     Записывает в HNode.ClusterGroupPartIndex[ChildIndex] значение ChildNode->PartIndex
246     Записывает в HNode.AssemblyTransformIndex[ChildIndex] значение ChildNewAssemblyInstanceIndex
247     Записывает в HNode.BoneIndices[ChildIndex] значение ChildNode->BoneIndices
249     Вызывает check(HNode.NumChildren[ChildIndex] <= NANITE_MAX_CLUSTERS_PER_GROUP)
250     Вызывает Part.HierarchyNodeRefs.Add(FHierarchyNodeRef{ HNodeIndex, ChildIndex })
252   Иначе
255     Объявляет — uint32 ChildHierarchyNodeIndex = ChildNode->HierarchyNodeIndex;
256     Если (ChildHierarchyNodeIndex == MAX_uint32)
259       Объявляет — bool bChildIsInstanceDependent;
260       Записывает в ChildHierarchyNodeIndex значение BuildHierarchyRecursive(HierarchyNodes, Nodes, ClusterDAG, Parts, ChildAssemblyInstanceIndex, ChildNodeIndex, bChildIsInstanceDependent)
262       Если (!bChildIsInstanceDependent)
266         Записывает в Nodes[ChildNodeIndex].HierarchyNodeIndex значение ChildHierarchyNodeIndex
269       Обновляет bOutIsInstanceDependent операцией |= с bChildIsInstanceDependent
272     Объявляет — const FHierarchyNode& ChildHNode = HierarchyNodes[ChildHierarchyNodeIndex];
274     Объявляет — FBounds3f Bounds;
275     Объявляет — TArray< FSphere3f, TInlineAllocator<NANITE_MAX_BVH_NODE_FANOUT> > LODBoundSpheres;
276     Объявляет — float MinLODError = MAX_flt;
277     Объявляет — float MaxParentLODError = 0.0f;
279     Объявляет — TArray<uint32> BoneIndices;
280     Объявляет — bool bBoneIndicesOverflow = false;
282     Цикл — for (uint32 GrandChildIndex = 0; GrandChildIndex < NANITE_MAX_BVH_NODE_FANOUT && ChildHNode.NumChildren[GrandChildIndex] != 0; GrandChildIndex++)
284       Объявляет — const uint32 GrandChildAssemblyTransformIndex = ChildHNode.AssemblyTransformIndex[GrandChildIndex];
286       Объявляет — float GrandChildMinLODError = ChildHNode.MinLODErrors[GrandChildIndex];
287       Объявляет — float GrandChildMaxParentLODError = ChildHNode.MaxParentLODErrors[GrandChildIndex];
289       Если (GrandChildAssemblyTransformIndex != MAX_uint32)
291         Объявляет — const FMatrix44f& Transform = ClusterDAG.AssemblyInstanceData[GrandChildAssemblyTransformIndex].Transform;
292         Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
294         Обновляет Bounds операцией += с ChildHNode.Bounds[GrandChildIndex].TransformBy( Transform )
296         Объявляет — FSphere3f LODBounds = ChildHNode.LODBounds[GrandChildIndex];
297         Записывает в LODBounds.Center значение Transform.TransformPosition(LODBounds.Center)
298         Обновляет LODBounds.W операцией *= с MaxScale
299         Обновляет GrandChildMinLODError операцией *= с MaxScale
300         Обновляет GrandChildMaxParentLODError операцией *= с MaxScale
301         Вызывает LODBoundSpheres.Add(LODBounds)
303       Иначе
305         Обновляет Bounds операцией += с ChildHNode.Bounds[GrandChildIndex]
306         Вызывает LODBoundSpheres.Add(ChildHNode.LODBounds[GrandChildIndex])
309       Записывает в MinLODError значение FMath::Min(MinLODError, GrandChildMinLODError)
310       Записывает в MaxParentLODError значение FMath::Max(MaxParentLODError, GrandChildMaxParentLODError)
312       Вызывает AppendToBoneList(BoneIndices, ChildHNode.BoneIndices[GrandChildIndex], bBoneIndicesOverflow)
315     Объявляет — FSphere3f LODBounds = FSphere3f(LODBoundSpheres.GetData(), LODBoundSpheres.Num());
317     Объявляет — FHierarchyNode& HNode = HierarchyNodes[HNodeIndex];
318     Записывает в HNode.Bounds[ChildIndex] значение Bounds
319     Записывает в HNode.LODBounds[ChildIndex] значение LODBounds
320     Записывает в HNode.MinLODErrors[ChildIndex] значение MinLODError
321     Записывает в HNode.MaxParentLODErrors[ChildIndex] значение MaxParentLODError
322     Записывает в HNode.ChildrenStartIndex[ChildIndex] значение ChildHierarchyNodeIndex
323     Записывает в HNode.NumChildren[ChildIndex] значение NANITE_MAX_CLUSTERS_PER_GROUP
324     Записывает в HNode.ClusterGroupPartIndex[ChildIndex] значение MAX_uint32
325     Записывает в HNode.AssemblyTransformIndex[ChildIndex] значение ChildNewAssemblyInstanceIndex
326     Записывает в HNode.BoneIndices[ChildIndex] значение BoneIndices
330 Возвращает HNodeIndex
```

<a id="sym-959243"></a>

## Nanite::BVH_Cost

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 333 · function

```
float Nanite::BVH_Cost(const TArray<FIntermediateNode> & Nodes,TArrayView<uint32> NodeIndices)
```

AST · строки 333–341

```
335 Объявляет — FBounds3f Bound;
336 Перебор — for (uint32 NodeIndex : NodeIndices)
338   Обновляет Bound операцией += с Nodes[NodeIndex].Bound
340 Возвращает Bound.GetSurfaceArea()
```

<a id="sym-959244"></a>

## Nanite::BVH_SortNodes

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 343 · function

```
void Nanite::BVH_SortNodes(const TArray<FIntermediateNode> & Nodes,TArrayView<uint32> NodeIndices,const TArray<uint32> & ChildSizes)
```

AST · строки 343–405

```
346 Цикл — for (uint32 Level = 0; Level < NANITE_MAX_BVH_NODE_FANOUT_BITS; Level++)
348   Объявляет — const uint32 NumBuckets = 1 << Level;
349   Объявляет — const uint32 NumChildrenPerBucket = NANITE_MAX_BVH_NODE_FANOUT >> Level;
350   Объявляет — const uint32 NumChildrenPerBucketHalf = NumChildrenPerBucket >> 1;
352   Объявляет — uint32 BucketStartIndex = 0;
353   Цикл — for (uint32 BucketIndex = 0; BucketIndex < NumBuckets; BucketIndex++)
355     Объявляет — const uint32 FirstChild = NumChildrenPerBucket * BucketIndex;
357     Объявляет — uint32 Sizes[2] = {};
358     Цикл — for (uint32 i = 0; i < NumChildrenPerBucketHalf; i++)
360       Обновляет Sizes[0] операцией += с ChildSizes[FirstChild + i]
361       Обновляет Sizes[1] операцией += с ChildSizes[FirstChild + i + NumChildrenPerBucketHalf]
363     Объявляет — TArrayView<uint32> NodeIndices01 = NodeIndices.Slice(BucketStartIndex, Sizes[0] + Sizes[1]);
364     Объявляет — TArrayView<uint32> NodeIndices0 = NodeIndices.Slice(BucketStartIndex, Sizes[0]);
365     Объявляет — TArrayView<uint32> NodeIndices1 = NodeIndices.Slice(BucketStartIndex + Sizes[0], Sizes[1]);
367     Обновляет BucketStartIndex операцией += с Sizes[0] + Sizes[1]
369     Объявляет — auto SortByAxis = [&](uint32 AxisIndex) { if (AxisIndex == 0) NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().X < Nodes[B].Bound.GetCenter().X; }); else if (AxisIndex == 1) NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().Y < Nodes[B].Bound.GetCenter().Y; }); else if (AxisIndex == 2) NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().Z < Nodes[B].Bound.GetCenter().Z; }); else check(false); };
381     Объявляет — float BestCost = MAX_flt;
382     Объявляет — uint32 BestAxisIndex = 0;
385     Объявляет — const uint32 NumAxes = 3;
386     Цикл — for (uint32 AxisIndex = 0; AxisIndex < NumAxes; AxisIndex++)
388       Вызывает SortByAxis(AxisIndex)
390       Объявляет — float Cost = BVH_Cost(Nodes, NodeIndices0) + BVH_Cost(Nodes, NodeIndices1);
391       Если (Cost < BestCost)
393         Записывает в BestCost значение Cost
394         Записывает в BestAxisIndex значение AxisIndex
399     Если (BestAxisIndex != NumAxes - 1)
401       Вызывает SortByAxis(BestAxisIndex)
```

<a id="sym-959245"></a>

## Nanite::BVH_SortNodes::__anon70bb33530302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 370 · function

```
Nanite::BVH_SortNodes::__anon70bb33530302(uint32 AxisIndex)
```

Лямбда AST · строки 370–379

```
369 Захват лямбды — [&]
371 Если (AxisIndex == 0)
372   Вызывает NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().X < Nodes[B].Bound.GetCenter().X; })
373 Иначе
373   Если (AxisIndex == 1)
374     Вызывает NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().Y < Nodes[B].Bound.GetCenter().Y; })
375   Иначе
375     Если (AxisIndex == 2)
376       Вызывает NodeIndices01.Sort([&Nodes](uint32 A, uint32 B) { return Nodes[A].Bound.GetCenter().Z < Nodes[B].Bound.GetCenter().Z; })
377     Иначе
378       Вызывает check(false)
```

<a id="sym-959246"></a>

## Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530402

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 372 · function

```
Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530402(uint32 A, uint32 B)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [&Nodes]
372 Возвращает Nodes[A].Bound.GetCenter().X < Nodes[B].Bound.GetCenter().X
```

<a id="sym-959247"></a>

## Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530502

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 374 · function

```
Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530502(uint32 A, uint32 B)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [&Nodes]
374 Возвращает Nodes[A].Bound.GetCenter().Y < Nodes[B].Bound.GetCenter().Y
```

<a id="sym-959248"></a>

## Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530602

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 376 · function

```
Nanite::BVH_SortNodes::__anon70bb33530302::__anon70bb33530602(uint32 A, uint32 B)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [&Nodes]
376 Возвращает Nodes[A].Bound.GetCenter().Z < Nodes[B].Bound.GetCenter().Z
```

<a id="sym-959249"></a>

## Nanite::BuildHierarchyTopDown

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 412 · function

```
uint32 Nanite::BuildHierarchyTopDown(TArray<FIntermediateNode> & Nodes,TArrayView<uint32> NodeIndices,bool bSort)
```

AST · строки 412–467

```
414 Объявляет — const uint32 N = NodeIndices.Num();
415 Если (N == 1)
417   Возвращает NodeIndices[0]
420 Объявляет — const uint32 NewRootIndex = Nodes.Num();
421 Вызывает Nodes.AddDefaulted()
423 Если (N <= NANITE_MAX_BVH_NODE_FANOUT)
425   Записывает в Nodes[NewRootIndex].Children значение NodeIndices
426   Возвращает NewRootIndex
430 Объявляет — uint32 TopSize = NANITE_MAX_BVH_NODE_FANOUT;
431 Цикл с условием — while (TopSize * NANITE_MAX_BVH_NODE_FANOUT <= N)
433   Обновляет TopSize операцией *= с NANITE_MAX_BVH_NODE_FANOUT
436 Объявляет — const uint32 LargeChildSize = TopSize;
437 Объявляет — const uint32 SmallChildSize = TopSize / NANITE_MAX_BVH_NODE_FANOUT;
438 Объявляет — const uint32 MaxExcessPerChild = LargeChildSize - SmallChildSize;
440 Объявляет — TArray<uint32> ChildSizes;
441 Вызывает ChildSizes.SetNum(NANITE_MAX_BVH_NODE_FANOUT)
443 Объявляет — uint32 Excess = N - TopSize;
444 Цикл — for (int32 i = NANITE_MAX_BVH_NODE_FANOUT-1; i >= 0; i--)
446   Объявляет — const uint32 ChildExcess = FMath::Min(Excess, MaxExcessPerChild);
447   Записывает в ChildSizes[i] значение SmallChildSize + ChildExcess
448   Обновляет Excess операцией -= с ChildExcess
450 Вызывает check(Excess == 0)
452 Если (bSort)
454   Вызывает BVH_SortNodes(Nodes, NodeIndices, ChildSizes)
457 Объявляет — uint32 Offset = 0;
458 Цикл — for (uint32 i = 0; i < NANITE_MAX_BVH_NODE_FANOUT; i++)
460   Объявляет — uint32 ChildSize = ChildSizes[i];
461   Объявляет — uint32 NodeIndex = BuildHierarchyTopDown(Nodes, NodeIndices.Slice(Offset, ChildSize), bSort);
462   Вызывает Nodes[NewRootIndex].Children.Add(NodeIndex)
463   Обновляет Offset операцией += с ChildSize
466 Возвращает NewRootIndex
```

<a id="sym-959250"></a>

## Nanite::BuildHierarchyLODRoots

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 469 · function

```
uint32 Nanite::BuildHierarchyLODRoots(TArray<FIntermediateNode> & Nodes,TArrayView<uint32> NodeIndices,uint32 ChainLevels)
```

AST · строки 469–501

```
471 Объявляет — const uint32 N = NodeIndices.Num();
472 Если (N == 1)
474   Возвращает NodeIndices[0]
477 Если (N <= NANITE_MAX_BVH_NODE_FANOUT)
479   Объявляет — const uint32 NewRootIndex = Nodes.Num();
480   Вызывает Nodes.AddDefaulted()
481   Записывает в Nodes[NewRootIndex].Children значение NodeIndices
482   Возвращает NewRootIndex
484 Иначе
486   Если (ChainLevels == 0)
488     Возвращает BuildHierarchyTopDown(Nodes, NodeIndices, false)
490   Иначе
492     Объявляет — const uint32 NewRootIndex = Nodes.Num();
493     Вызывает Nodes.AddDefaulted()
495     Записывает в Nodes[NewRootIndex].Children значение NodeIndices.Slice(NodeIndices.Num() - 3, 3)
496     Объявляет — uint32 ChildNode = BuildHierarchyLODRoots(Nodes, NodeIndices.Slice(0, NodeIndices.Num() - 3), ChainLevels - 1);
497     Вызывает Nodes[NewRootIndex].Children.Add(ChildNode)
498     Возвращает NewRootIndex
```

<a id="sym-959251"></a>

## Nanite::CalculatePageHierarchyPartDepths

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 503 · function

```
void Nanite::CalculatePageHierarchyPartDepths(TArray<FPage> & Pages,const TArray<FClusterGroupPart> & Parts,const TArray<FHierarchyNode> & HierarchyNodes,uint32 NodeIndex,uint32 Depth)
```

AST · строки 503–525

```
505 Объявляет — const FHierarchyNode& Node = HierarchyNodes[NodeIndex];
507 Цикл — for (uint32 i = 0; i < NANITE_MAX_BVH_NODE_FANOUT; i++)
509   Если (Node.NumChildren[i] > 0)
511     Если (Node.ClusterGroupPartIndex[i] != MAX_uint32)
514       Объявляет — const FClusterGroupPart& Part = Parts[Node.ClusterGroupPartIndex[i]];
515       Объявляет — uint32& MaxDepth = Pages[Part.PageIndex].MaxHierarchyPartDepth;
516       Записывает в MaxDepth значение FMath::Max(MaxDepth, Depth)
517       Вызывает check(MaxDepth <= NANITE_MAX_CLUSTER_HIERARCHY_DEPTH)
519     Иначе
521       Вызывает CalculatePageHierarchyPartDepths(Pages, Parts, HierarchyNodes, Node.ChildrenStartIndex[i], Depth + 1)
```

<a id="sym-959252"></a>

## Nanite::CalculateFinalPageHierarchyDepth

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 529 · function

```
void Nanite::CalculateFinalPageHierarchyDepth(const FResources & Resources,TArray<FPage> & Pages)
```

AST · строки 529–564

```
535 Цикл — for (uint32 PageIndex = 0; PageIndex < (uint32)Pages.Num(); PageIndex++)
537   Записывает в Pages[PageIndex].MaxHierarchyDepth значение FMath::Max(Pages[PageIndex].MaxHierarchyDepth, Pages[PageIndex].MaxHierarchyPartDepth)
539   Объявляет — const FPageStreamingState& PageStreamingState = Resources.PageStreamingStates[PageIndex];
542   Объявляет — uint32 DependencyMaxDepth = 0;
543   Объявляет — uint32 DependencyMaxDepthIndex = MAX_uint32;
544   Цикл — for (uint32 i = 0; i < PageStreamingState.DependenciesNum; i++)
546     Объявляет — const uint32 DependencyPageIndex = Resources.PageDependencies[PageStreamingState.DependenciesStart + i];
547     Вызывает check(DependencyPageIndex < PageIndex)
549     Объявляет — const uint32 DependencyPageDepth = Pages[DependencyPageIndex].MaxHierarchyDepth;
550     Если (DependencyPageDepth >= DependencyMaxDepth)
552       Записывает в DependencyMaxDepth значение DependencyPageDepth
553       Записывает в DependencyMaxDepthIndex значение i
558   Если (DependencyMaxDepthIndex != MAX_uint32 && DependencyMaxDepth < Pages[PageIndex].MaxHierarchyPartDepth)
560     Объявляет — const uint32 DependencyPageIndex = Resources.PageDependencies[PageStreamingState.DependenciesStart + DependencyMaxDepthIndex];
561     Записывает в Pages[DependencyPageIndex].MaxHierarchyDepth значение Pages[PageIndex].MaxHierarchyPartDepth
```

<a id="sym-959253"></a>

## Nanite::Float32ToFloat16Floor

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 567 · function

```
FFloat16 Nanite::Float32ToFloat16Floor(float Value)
```

AST · строки 567–578

```
569 Объявляет — FFloat16 ValueF16 = FFloat16(Value).Encoded;
570 Цикл с условием — while(ValueF16.GetFloat() > Value && ValueF16.Encoded != 0xFFFFu) // This should only loop once or maybe twice under normal circumstances
572   Если (ValueF16.Encoded == 0u)
573     Записывает в ValueF16.Encoded значение 0x8000u
574   Иначе
575     Обновляет ValueF16.Encoded операцией += с (ValueF16.Encoded & 0x8000u) ? 1 : -1
577 Возвращает ValueF16
```

<a id="sym-959254"></a>

## Nanite::PackHierarchyNode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 580 · function

```
void Nanite::PackHierarchyNode(FResources & Resources,FPackedHierarchyNode & OutNode,const FHierarchyNode & InNode,const TArray<FClusterGroup> & Groups,const TArray<FClusterGroupPart> & GroupParts,const uint32 NumResourceRootPages)
```

AST · строки 580–648

```
582 Операция — static_assert(NANITE_MAX_RESOURCE_PAGES_BITS + NANITE_MAX_CLUSTERS_PER_GROUP_BITS + NANITE_MAX_GROUP_PARTS_BITS <= 32);
583 Операция — static_assert(NANITE_HIERARCHY_NUM_BONES_BITS + NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS <= 32);
584 Операция — static_assert(NANITE_MAX_HIERARCHY_BONE_INFLUENCES <= (1 << NANITE_HIERARCHY_NUM_BONES_BITS) - 1);
585 Цикл — for (uint32 i = 0; i < NANITE_MAX_BVH_NODE_FANOUT; i++)
587   Записывает в OutNode.LODBounds[i] значение FVector4f(InNode.LODBounds[i].Center, InNode.LODBounds[i].W)
589   Объявляет — const FBounds3f& Bounds = InNode.Bounds[i];
590   Записывает в OutNode.Misc0[i].BoxBoundsCenter значение Bounds.GetCenter()
591   Записывает в OutNode.Misc1[i].BoxBoundsExtent значение Bounds.GetExtent()
593   Вызывает check(InNode.NumChildren[i] <= NANITE_MAX_CLUSTERS_PER_GROUP)
595   Записывает в OutNode.Misc0[i].MinLODError_MaxParentLODError значение FFloat16( InNode.MaxParentLODErrors[i] ).Encoded | ( Float32ToFloat16Floor(InNode.MinLODErrors[i]).Encoded << 16 )
596   Записывает в OutNode.Misc1[i].ChildStartReference значение InNode.ChildrenStartIndex[i]
598   Объявляет — uint32 ResourcePageRangeKey = NANITE_PAGE_RANGE_KEY_EMPTY_RANGE;
599   Объявляет — uint32 GroupPartSize = 0;
600   Если ( InNode.NumChildren[ i ] > 0 )
602     Если ( InNode.ClusterGroupPartIndex[ i ] != MAX_uint32 )
605       Объявляет — const FClusterGroup& Group = Groups[ GroupParts[ InNode.ClusterGroupPartIndex[ i ] ].GroupIndex ];
606       Записывает в ResourcePageRangeKey значение Group.PageRangeKey.Value
607       Записывает в GroupPartSize значение InNode.NumChildren[ i ]
609     Иначе
612       Записывает в ResourcePageRangeKey значение 0xFFFFFFFFu
615   Записывает в OutNode.Misc2[ i ].ResourcePageRangeKey значение ResourcePageRangeKey
616   Записывает в OutNode.Misc2[ i ].GroupPartSize_AssemblyPartIndex значение (InNode.AssemblyTransformIndex[i] & NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS) | (GroupPartSize << NANITE_HIERARCHY_ASSEMBLY_TRANSFORM_INDEX_BITS)
620   Объявляет — const uint32 NumBones = InNode.BoneIndices[i].Num();
621   Если (NumBones > 0)
623     Объявляет — const uint32 BoneIndicesOffset = Resources.BoneIndices.Num();
624     Вызывает check(NumBones <= NANITE_MAX_HIERARCHY_BONE_INFLUENCES)
625     Записывает в OutNode.Misc2[i].NumBones_BoneIndicesOffset значение PackNumBones_BoneIndicesOffset(NumBones, BoneIndicesOffset)
628     Объявляет — const uint32 NumDwords = (NumBones + 1) / 2;
629     Цикл — for (uint32 j = 0; j < NumDwords; j++)
631       Объявляет — const uint32 Idx0 = j * 2;
632       Объявляет — const uint32 Idx1 = j * 2 + 1;
633       Вызывает check(InNode.BoneIndices[i][Idx0] < (1u << NANITE_MAX_BONE_INDEX_BITS))
634       Объявляет — uint32 Packed = InNode.BoneIndices[i][Idx0];
635       Если (Idx1 < NumBones)
637         Вызывает check(InNode.BoneIndices[i][Idx1] < (1u << NANITE_MAX_BONE_INDEX_BITS))
638         Обновляет Packed операцией |= с InNode.BoneIndices[i][Idx1] << NANITE_MAX_BONE_INDEX_BITS
640       Вызывает Resources.BoneIndices.Add(Packed)
643   Иначе
645     Записывает в OutNode.Misc2[i].NumBones_BoneIndicesOffset значение 0
```

<a id="sym-959255"></a>

## Nanite::GatherPartBoneIndices

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 652 · function

```
TArray<uint32> Nanite::GatherPartBoneIndices(const FClusterGroupPart & Part,const TArray<FEncodingInfo> & EncodingInfos)
```

AST · строки 652–677

```
654 Объявляет — TArray<uint32> BoneIndices;
656 Перебор — for (const uint32 ClusterIndex : Part.Clusters)
658   Объявляет — const TArray<FClusterBoneInfluence>& ClusterBones = EncodingInfos[ClusterIndex].BoneInfluence.ClusterBoneInfluences;
660   Если (ClusterBones.Num() == 0)
662     Возвращает TArray<uint32>()
665   Перебор — for (const FClusterBoneInfluence& BoneInfluence : ClusterBones)
667     Вызывает BoneIndices.AddUnique(BoneInfluence.BoneIndex)
668     Если (BoneIndices.Num() > NANITE_MAX_HIERARCHY_BONE_INFLUENCES)
670       Возвращает TArray<uint32>()
675 Вызывает BoneIndices.Sort()
676 Возвращает BoneIndices
```

<a id="sym-959256"></a>

## Nanite::BuildHierarchy

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 679 · function

```
uint32 Nanite::BuildHierarchy(TArray<FIntermediateNode> & Nodes,const FClusterDAG & ClusterDAG,const TArray<FClusterGroupPart> & Parts,const TArray<uint32> & AssemblyRoots,const TArray<uint32> & PartIndices,const TArray<FEncodingInfo> & EncodingInfos,bool bAssemblyPart)
```

AST · строки 679–824

```
688 Объявляет — const TArray<FClusterGroup>& Groups = ClusterDAG.Groups;
689 Объявляет — const uint32 NumGroupParts = (uint32)PartIndices.Num();
690 Объявляет — const uint32 NumAssemblyParts = (uint32)ClusterDAG.AssemblyPartData.Num();
691 Объявляет — const uint32 NumAssemblyInstances = (uint32)ClusterDAG.AssemblyInstanceData.Num();
692 Вызывает check(AssemblyRoots.Num() == ClusterDAG.AssemblyPartData.Num())
694 Объявляет — int32 MaxMipLevel = 0;
695 Перебор — for(const uint32 PartIndex : PartIndices)
697   Объявляет — const FClusterGroupPart& Part = Parts[PartIndex];
698   Объявляет — const FClusterGroup& Group = Groups[Part.GroupIndex];
699   Записывает в MaxMipLevel значение FMath::Max(MaxMipLevel, Group.MipLevel)
702 Операция — MaxMipLevel++
704 Объявляет — const uint32 AssemblyMipLevel = 0;
705 Объявляет — const uint32 FirstNodeIndex = (uint32)Nodes.Num();
708 Объявляет — TArray<TArray<uint32>> NodesByMip;
709 Вызывает NodesByMip.SetNum(MaxMipLevel + 1)
711 Вызывает Nodes.AddDefaulted(NumGroupParts)
712 Цикл — for (uint32 i = 0; i < NumGroupParts; i++)
714   Объявляет — const uint32 PartIndex = PartIndices[i];
715   Объявляет — const FClusterGroupPart& Part = Parts[PartIndex];
716   Объявляет — const FClusterGroup& Group = Groups[Part.GroupIndex];
718   Объявляет — const uint32 NodeIndex = FirstNodeIndex + i;
719   Объявляет — FIntermediateNode& Node = Nodes[NodeIndex];
720   Записывает в Node.Bound значение Part.Bounds
721   Если (!bAssemblyPart)
723     Записывает в Node.BoneIndices значение GatherPartBoneIndices(Part, EncodingInfos)
725   Записывает в Node.PartIndex значение PartIndex
726   Записывает в Node.MipLevel значение Group.MipLevel + 1
727   Вызывает NodesByMip[Group.MipLevel + 1].Add(NodeIndex)
731 Если (!bAssemblyPart)
733   Вызывает Nodes.Reserve(Nodes.Num() + NumAssemblyInstances)
735   Цикл — for (uint32 i = 0; i < NumAssemblyParts; i++)
737     Объявляет — const FAssemblyPartData& PartData = ClusterDAG.AssemblyPartData[i];
738     Объявляет — const uint32 AssemblyRootIndex = AssemblyRoots[i];
740     Если (AssemblyRootIndex == MAX_uint32)
741       Переходит к следующей итерации — continue;
743     Цикл — for (uint32 j = 0; j < PartData.NumInstances; j++)
745       Объявляет — const uint32 InstanceIndex = PartData.FirstInstance + j;
747       Вызывает NodesByMip[AssemblyMipLevel].Add(Nodes.Num())
749       Объявляет — FIntermediateNode& Node = Nodes.AddDefaulted_GetRef();
750       Записывает в Node.Bound значение Nodes[AssemblyRootIndex].Bound.TransformBy( ClusterDAG.AssemblyInstanceData[InstanceIndex].Transform )
751       Записывает в Node.AssemblyRootIndex значение AssemblyRootIndex
752       Записывает в Node.NewAssemblyInstanceIndex значение InstanceIndex
753       Записывает в Node.MipLevel значение AssemblyMipLevel
758 Объявляет — const uint32 NumNewNodes = (uint32)Nodes.Num() - FirstNodeIndex;
760 Объявляет — uint32 RootIndex = MAX_uint32;
761 Если (NumNewNodes == 0)
763   Если (!bAssemblyPart)
765     Записывает в RootIndex значение (uint32)Nodes.Num()
766     Вызывает Nodes.AddDefaulted()
769 Иначе
769   Если (NumNewNodes == 1)
771     Если (!bAssemblyPart)
773       Объявляет — FIntermediateNode& Node = Nodes.AddDefaulted_GetRef();
774       Вызывает Node.Children.Add( uint32 ( Nodes.Num() - 2 ) )
775       Записывает в Node.Bound значение Nodes[0].Bound
778     Записывает в RootIndex значение uint32( Nodes.Num() - 1 )
780   Иначе
798     Объявляет — TArray<uint32> LevelRoots;
799     Цикл — for (int32 MipLevel = 0; MipLevel <= MaxMipLevel; MipLevel++)
801       Если (NodesByMip[MipLevel].Num() > 0)
804         Объявляет — uint32 NodeIndex = BuildHierarchyTopDown(Nodes, NodesByMip[MipLevel], true);
805         Объявляет — const FIntermediateNode& Node = Nodes[NodeIndex];
807         Если (Node.IsLeaf() || Node.IsAssemblyRef() || Node.Children.Num() == NANITE_MAX_BVH_NODE_FANOUT)
810           Вызывает LevelRoots.Add(NodeIndex)
812         Иначе
815           Вызывает LevelRoots.Append(Nodes[NodeIndex].Children)
820     Записывает в RootIndex значение BuildHierarchyLODRoots(Nodes, LevelRoots, 1)
823 Возвращает RootIndex
```

<a id="sym-959257"></a>

## Nanite::BuildHierarchies

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.cpp, строка 826 · function

```
void Nanite::BuildHierarchies(FResources & Resources,const FClusterDAG & ClusterDAG,TArray<FPage> & Pages,TArray<FClusterGroupPart> & Parts,TArray<FEncodingInfo> & EncodingInfos,uint32 NumMeshes)
```

AST · строки 826–917

```
834 Объявляет — TArray<TArray<uint32>> RootMeshGroupParts;
835 Вызывает RootMeshGroupParts.SetNum(NumMeshes)
837 Объявляет — const uint32 NumAssemblyParts = (uint32)ClusterDAG.AssemblyPartData.Num();
839 Объявляет — TArray<TArray<uint32>> AssemblyGroupParts;
840 Вызывает AssemblyGroupParts.SetNum(NumAssemblyParts)
842 Объявляет — TArray<uint32> AssemblyRoots;
843 Вызывает AssemblyRoots.SetNum(NumAssemblyParts)
846 Объявляет — const uint32 NumTotalGroupParts = (uint32)Parts.Num();
847 Цикл — for (uint32 GroupPartIndex = 0; GroupPartIndex < NumTotalGroupParts; GroupPartIndex++)
849   Объявляет — const FClusterGroup& Group = ClusterDAG.Groups[Parts[GroupPartIndex].GroupIndex];
851   Если (Group.AssemblyPartIndex != MAX_uint32)
853     Вызывает AssemblyGroupParts[Group.AssemblyPartIndex].Add(GroupPartIndex)
855   Иначе
857     Вызывает RootMeshGroupParts[Group.MeshIndex].Add(GroupPartIndex)
861 Объявляет — TArray<FIntermediateNode> Nodes;
862 Цикл — for (uint32 AssemblyPartIndex = 0; AssemblyPartIndex < NumAssemblyParts; AssemblyPartIndex++)
864   Объявляет — const TArray<uint32>& GroupParts = AssemblyGroupParts[AssemblyPartIndex];
866   Объявляет — uint32 RootIndex = MAX_uint32;
867   Если (GroupParts.Num() > 0)
869     Записывает в RootIndex значение BuildHierarchy(Nodes, ClusterDAG, Parts, AssemblyRoots, GroupParts, EncodingInfos, true)
872   Записывает в AssemblyRoots[AssemblyPartIndex] значение RootIndex
875 Цикл — for (uint32 MeshIndex = 0; MeshIndex < NumMeshes; MeshIndex++)
877   Объявляет — const uint32 RootIndex = BuildHierarchy(Nodes, ClusterDAG, Parts, AssemblyRoots, RootMeshGroupParts[MeshIndex], EncodingInfos, false);
879   Объявляет — TArray<FHierarchyNode> HierarchyNodes;
880   Объявляет — bool bIsInstanceDependent;
881   Вызывает BuildHierarchyRecursive(HierarchyNodes, Nodes, ClusterDAG, Parts, MAX_uint32, RootIndex, bIsInstanceDependent)
883   Вызывает CalculatePageHierarchyPartDepths(Pages, Parts, HierarchyNodes, 0, 0)
885   Ветка препроцессора — #if BVH_BUILD_WRITE_GRAPHVIZ
886     Вызывает WriteDotGraph(HierarchyNodes)
890   Объявляет — const uint32 NumHierarchyNodes = HierarchyNodes.Num();
891   Объявляет — const uint32 PackedBaseIndex = Resources.HierarchyNodes.Num();
892   Вызывает Resources.HierarchyRootOffsets.Add(PackedBaseIndex)
893   Вызывает Resources.HierarchyNodes.AddDefaulted(NumHierarchyNodes)
894   Цикл — for (uint32 i = 0; i < NumHierarchyNodes; i++)
896     Вызывает PackHierarchyNode(Resources, Resources.HierarchyNodes[PackedBaseIndex + i], HierarchyNodes[i], ClusterDAG.Groups, Parts, Resources.NumRootPages)
901 Перебор — for (FPackedHierarchyNode& HierarchyNode : Resources.HierarchyNodes)
903   Цикл — for (uint32 i = 0; i < NANITE_MAX_BVH_NODE_FANOUT; i++)
905     Объявляет — uint32& Packed = HierarchyNode.Misc2[i].NumBones_BoneIndicesOffset;
906     Объявляет — uint32 NumBones, Offset;
907     Вызывает UnpackNumBones_BoneIndicesOffset(Packed, NumBones, Offset)
908     Если (NumBones)
910       Обновляет Offset операцией += с Resources.HierarchyNodes.Num() * NANITE_HIERARCHY_NODE_SLICE_SIZE_DWORDS
911       Записывает в Packed значение PackNumBones_BoneIndicesOffset(NumBones, Offset)
```

<a id="sym-959258"></a>

## Nanite::BuildHierarchies

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.h, строка 16 · prototype

```
void Nanite::BuildHierarchies(FResources & Resources,const FClusterDAG & ClusterDAG,TArray<FPage> & Pages,TArray<FClusterGroupPart> & Parts,TArray<FEncodingInfo> & EncodingInfos,uint32 NumMeshes)
```

[Разбор связанной реализации](symbols-0960.md#sym-959257)

<a id="sym-959259"></a>

## Nanite::CalculateFinalPageHierarchyDepth

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeHierarchy.h, строка 25 · prototype

```
void Nanite::CalculateFinalPageHierarchyDepth(const FResources & Resources,TArray<FPage> & Pages)
```

[Разбор связанной реализации](symbols-0960.md#sym-959252)

<a id="sym-959260"></a>

## Nanite::PackMaterialTableRange

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 14 · function

```
uint32 Nanite::PackMaterialTableRange(uint32 TriStart,uint32 TriLength,uint32 MaterialIndex)
```

AST · строки 14–28

```
16 Объявляет — uint32 Packed = 0x00000000;
21 Вызывает check(TriStart <= 128)
22 Вызывает check(TriLength <= 128)
23 Вызывает check(MaterialIndex < 64)
24 Обновляет Packed операцией |= с TriStart
25 Обновляет Packed операцией |= с TriLength << 8
26 Обновляет Packed операцией |= с MaterialIndex << 16
27 Возвращает Packed
```

<a id="sym-959261"></a>

## Nanite::PackMaterialFastPath

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 30 · function

```
uint32 Nanite::PackMaterialFastPath(uint32 Material0Length,uint32 Material0Index,uint32 Material1Length,uint32 Material1Index,uint32 Material2Index)
```

AST · строки 30–52

```
32 Объявляет — uint32 Packed = 0x00000000;
39 Вызывает check(Material0Index < 64)
40 Вызывает check(Material1Index < 64)
41 Вызывает check(Material2Index < 64)
42 Вызывает check(Material0Length >= 1)
43 Вызывает check(Material0Length <= 128)
44 Вызывает check(Material1Length <= 64)
45 Вызывает check(Material1Length <= Material0Length)
46 Обновляет Packed операцией |= с Material0Index
47 Обновляет Packed операцией |= с Material1Index << 6
48 Обновляет Packed операцией |= с Material2Index << 12
49 Обновляет Packed операцией |= с (Material0Length - 1u) << 18
50 Обновляет Packed операцией |= с Material1Length << 25
51 Возвращает Packed
```

<a id="sym-959262"></a>

## Nanite::PackMaterialSlowPath

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 54 · function

```
uint32 Nanite::PackMaterialSlowPath(uint32 MaterialTableOffset,uint32 MaterialTableLength)
```

AST · строки 54–67

```
60 Вызывает check(MaterialTableOffset < 524288)
61 Вызывает check(MaterialTableLength > 0)
62 Вызывает check(MaterialTableLength <= 64)
63 Объявляет — uint32 Packed = MaterialTableOffset;
64 Обновляет Packed операцией |= с (MaterialTableLength - 1u) << 19
65 Обновляет Packed операцией |= с (0xFE000000u)
66 Возвращает Packed
```

<a id="sym-959263"></a>

## Nanite::CalcMaterialTableSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 69 · function

```
uint32 Nanite::CalcMaterialTableSize(const FCluster & Cluster)
```

AST · строки 69–73

```
71 Объявляет — const uint32 NumMaterials = Cluster.MaterialRanges.Num();
72 Возвращает NumMaterials > 3 ? NumMaterials : 0
```

<a id="sym-959264"></a>

## Nanite::PrintMaterialRangeStats

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 76 · function

```
void Nanite::PrintMaterialRangeStats(const TArray<FCluster> & Clusters)
```

AST · строки 76–109

```
78 Объявляет — TBitArray<> UsedMaterialIndices(false, NANITE_MAX_CLUSTER_MATERIALS);
80 Объявляет — uint32 NumClusterMaterials[ 4 ] = { 0, 0, 0, 0 };
82 Объявляет — const uint32 NumClusters = Clusters.Num();
83 Цикл — for( uint32 ClusterIndex = 0; ClusterIndex < NumClusters; ClusterIndex++ )
85   Объявляет — const FCluster& Cluster = Clusters[ ClusterIndex ];
88   Вызывает check( Cluster.MaterialRanges.Num() > 0 )
89   Операция — NumClusterMaterials[ FMath::Min( Cluster.MaterialRanges.Num() - 1, 3 ) ]++
91   Перебор — for( const FMaterialRange& MaterialRange : Cluster.MaterialRanges )
93     Записывает в UsedMaterialIndices[ MaterialRange.MaterialIndex ] значение true
97 Вызывает UE_LOGF( LogStaticMesh, Log, "Material Stats - Unique Materials: %d, Fast Path Clusters: %d, Slow Path Clusters: %d, 1 Material: %d, 2 Materials: %d, 3 Materials: %d, At Least 4 Materials: %d", UsedMaterialIndices.CountSetBits(), Clusters.Num() - NumClusterMaterials[ 3 ], NumClusterMaterials[ 3 ], NumClusterMaterials[ 0 ], NumClusterMaterials[ 1 ], NumClusterMaterials[ 2 ], NumClusterMaterials[ 3 ] )
100 Ветка препроцессора — #if 0
101   Цикл — for( uint32 MaterialIndex = 0; MaterialIndex < MAX_CLUSTER_MATERIALS; ++MaterialIndex )
103     Если ( UsedMaterialIndices[ MaterialIndex ] )
105       Вызывает UE_LOGF( LogStaticMesh, Log, "  Material Index: %d", MaterialIndex )
```

<a id="sym-959265"></a>

## Nanite::PackMaterialInfo

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 111 · function

```
uint32 Nanite::PackMaterialInfo(const FCluster & Cluster,TArray<uint32> & OutMaterialTable,uint32 MaterialTableStartOffset)
```

AST · строки 111–180

```
114 Объявляет — uint32 NumMaterialTriangles = 0;
115 Цикл — for (int32 RangeIndex = 0; RangeIndex < Cluster.MaterialRanges.Num(); ++RangeIndex)
117   Вызывает check(Cluster.MaterialRanges[RangeIndex].RangeLength <= 128)
118   Вызывает check(Cluster.MaterialRanges[RangeIndex].RangeLength > 0)
119   Вызывает check(Cluster.MaterialRanges[RangeIndex].MaterialIndex < NANITE_MAX_CLUSTER_MATERIALS)
120   Обновляет NumMaterialTriangles операцией += с Cluster.MaterialRanges[RangeIndex].RangeLength
124 Вызывает check(NumMaterialTriangles == Cluster.MaterialIndexes.Num())
126 Объявляет — uint32 PackedMaterialInfo = 0x00000000;
129 Если (Cluster.MaterialRanges.Num() <= 3)
131   Объявляет — uint32 Material0Length = 0;
132   Объявляет — uint32 Material0Index = 0;
133   Объявляет — uint32 Material1Length = 0;
134   Объявляет — uint32 Material1Index = 0;
135   Объявляет — uint32 Material2Index = 0;
137   Если (Cluster.MaterialRanges.Num() > 0)
139     Объявляет — const FMaterialRange& Material0 = Cluster.MaterialRanges[0];
140     Вызывает check(Material0.RangeStart == 0)
141     Записывает в Material0Length значение Material0.RangeLength
142     Записывает в Material0Index значение Material0.MaterialIndex
145   Если (Cluster.MaterialRanges.Num() > 1)
147     Объявляет — const FMaterialRange& Material1 = Cluster.MaterialRanges[1];
148     Вызывает check(Material1.RangeStart == Cluster.MaterialRanges[0].RangeLength)
149     Записывает в Material1Length значение Material1.RangeLength
150     Записывает в Material1Index значение Material1.MaterialIndex
153   Если (Cluster.MaterialRanges.Num() > 2)
155     Объявляет — const FMaterialRange& Material2 = Cluster.MaterialRanges[2];
156     Вызывает check(Material2.RangeStart == Material0Length + Material1Length)
157     Вызывает check(Material2.RangeLength == Cluster.MaterialIndexes.Num() - Material0Length - Material1Length)
158     Записывает в Material2Index значение Material2.MaterialIndex
161   Записывает в PackedMaterialInfo значение PackMaterialFastPath(Material0Length, Material0Index, Material1Length, Material1Index, Material2Index)
164 Иначе
166   Объявляет — uint32 MaterialTableOffset = OutMaterialTable.Num() + MaterialTableStartOffset;
167   Объявляет — uint32 MaterialTableLength = Cluster.MaterialRanges.Num();
168   Вызывает check(MaterialTableLength > 0)
170   Цикл — for (int32 RangeIndex = 0; RangeIndex < Cluster.MaterialRanges.Num(); ++RangeIndex)
172     Объявляет — const FMaterialRange& Material = Cluster.MaterialRanges[RangeIndex];
173     Вызывает OutMaterialTable.Add(PackMaterialTableRange(Material.RangeStart, Material.RangeLength, Material.MaterialIndex))
176   Записывает в PackedMaterialInfo значение PackMaterialSlowPath(MaterialTableOffset, MaterialTableLength)
179 Возвращает PackedMaterialInfo
```

<a id="sym-959266"></a>

## Nanite::BuildMaterialRanges

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 183 · function

```
void Nanite::BuildMaterialRanges(TArray<FCluster> & Clusters)
```

AST · строки 183–190

```
185 Вызывает ParallelFor(TEXT("NaniteEncode.BuildMaterialRanges.PF"), Clusters.Num(), 256, [&]( uint32 ClusterIndex ) { Clusters[ ClusterIndex ].BuildMaterialRanges(); } )
```

<a id="sym-959267"></a>

## Nanite::BuildMaterialRanges::__anone80fa2e30102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.cpp, строка 187 · function

```
Nanite::BuildMaterialRanges::__anone80fa2e30102( uint32 ClusterIndex )
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [&]
188 Вызывает Clusters[ ClusterIndex ].BuildMaterialRanges()
```

<a id="sym-959268"></a>

## Nanite::CalcMaterialTableSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.h, строка 12 · prototype

```
uint32 Nanite::CalcMaterialTableSize(const FCluster & Cluster)
```

[Разбор связанной реализации](symbols-0960.md#sym-959263)

<a id="sym-959269"></a>

## Nanite::PackMaterialInfo

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.h, строка 13 · prototype

```
uint32 Nanite::PackMaterialInfo(const FCluster & Cluster,TArray<uint32> & OutMaterialTable,uint32 MaterialTableStartOffset)
```

[Разбор связанной реализации](symbols-0960.md#sym-959265)

<a id="sym-959270"></a>

## Nanite::BuildMaterialRanges

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.h, строка 15 · prototype

```
void Nanite::BuildMaterialRanges(TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959266)

<a id="sym-959271"></a>

## Nanite::PrintMaterialRangeStats

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeMaterial.h, строка 17 · prototype

```
void Nanite::PrintMaterialRangeStats(const TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959264)

<a id="sym-959272"></a>

## Nanite::CalculateClusterGroupPermutation

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 16 · function

```
TArray<uint32> Nanite::CalculateClusterGroupPermutation(const TArray<FClusterGroup> & ClusterGroups)
```

AST · строки 16–72

```
18 Операция — struct FClusterGroupSortEntry { int32 AssemblyPartIndex; int32 MipLevel; uint32 MortonXYZ; uint32 OldIndex; }
25 Объявляет — uint32 NumClusterGroups = ClusterGroups.Num();
26 Объявляет — TArray< FClusterGroupSortEntry > ClusterGroupSortEntries;
27 Вызывает ClusterGroupSortEntries.SetNumUninitialized( NumClusterGroups )
29 Объявляет — FVector3f MinCenter = FVector3f( FLT_MAX, FLT_MAX, FLT_MAX );
30 Объявляет — FVector3f MaxCenter = FVector3f( -FLT_MAX, -FLT_MAX, -FLT_MAX );
31 Перебор — for( const FClusterGroup& ClusterGroup : ClusterGroups )
33   Объявляет — const FVector3f& Center = ClusterGroup.LODBounds.Center;
34   Записывает в MinCenter значение FVector3f::Min( MinCenter, Center )
35   Записывает в MaxCenter значение FVector3f::Max( MaxCenter, Center )
38 Объявляет — const float Scale = 1023.0f / (MaxCenter - MinCenter).GetMax();
39 Цикл — for( uint32 i = 0; i < NumClusterGroups; i++ )
41   Объявляет — const FClusterGroup& ClusterGroup = ClusterGroups[ i ];
42   Объявляет — FClusterGroupSortEntry& SortEntry = ClusterGroupSortEntries[ i ];
43   Объявляет — const FVector3f& Center = ClusterGroup.LODBounds.Center;
44   Объявляет — const FVector3f ScaledCenter = ( Center - MinCenter ) * Scale + 0.5f;
45   Объявляет — uint32 X = FMath::Clamp( (int32)ScaledCenter.X, 0, 1023 );
46   Объявляет — uint32 Y = FMath::Clamp( (int32)ScaledCenter.Y, 0, 1023 );
47   Объявляет — uint32 Z = FMath::Clamp( (int32)ScaledCenter.Z, 0, 1023 );
49   Записывает в SortEntry.AssemblyPartIndex значение ClusterGroup.AssemblyPartIndex
50   Записывает в SortEntry.MipLevel значение ClusterGroup.MipLevel
51   Записывает в SortEntry.MortonXYZ значение ( FMath::MortonCode3(Z) << 2 ) | ( FMath::MortonCode3(Y) << 1 ) | FMath::MortonCode3(X)
52   Если ((ClusterGroup.MipLevel & 1) != 0)
54     Обновляет SortEntry.MortonXYZ операцией ^= с 0xFFFFFFFFu
56   Записывает в SortEntry.OldIndex значение i
59 Вызывает ClusterGroupSortEntries.Sort( []( const FClusterGroupSortEntry& A, const FClusterGroupSortEntry& B ) { if (A.AssemblyPartIndex != B.AssemblyPartIndex) return A.AssemblyPartIndex < B.AssemblyPartIndex; if( A.MipLevel != B.MipLevel ) return A.MipLevel > B.MipLevel; return A.MortonXYZ < B.MortonXYZ; } )
67 Объявляет — TArray<uint32> Permutation;
68 Вызывает Permutation.SetNumUninitialized( NumClusterGroups )
69 Цикл — for( uint32 i = 0; i < NumClusterGroups; i++ )
70   Записывает в Permutation[ i ] значение ClusterGroupSortEntries[ i ].OldIndex
71 Возвращает Permutation
```

<a id="sym-959273"></a>

## Nanite::CalculateClusterGroupPermutation::__anonbfb8d0ea0102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 59 · function

```
Nanite::CalculateClusterGroupPermutation::__anonbfb8d0ea0102( const FClusterGroupSortEntry& A, const FClusterGroupSortEntry& B )
```

Лямбда AST · строки 59–65

```
59 Захват лямбды — []
60 Если (A.AssemblyPartIndex != B.AssemblyPartIndex)
61   Возвращает A.AssemblyPartIndex < B.AssemblyPartIndex
62 Если ( A.MipLevel != B.MipLevel )
63   Возвращает A.MipLevel > B.MipLevel
64 Возвращает A.MortonXYZ < B.MortonXYZ
```

<a id="sym-959274"></a>

## Nanite::SortGroupClusters

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 74 · function

```
void Nanite::SortGroupClusters(FClusterDAG & DAG)
```

AST · строки 74–87

```
76 Перебор — for (FClusterGroup& Group : DAG.Groups)
78   Объявляет — FVector3f SortDirection = FVector3f(1.0f, 1.0f, 1.0f);
79   Вызывает Group.Children.Sort([&DAG, SortDirection](FClusterRef A, FClusterRef B) { const FCluster& ClusterA = A.GetCluster(DAG); const FCluster& ClusterB = B.GetCluster(DAG); float DotA = FVector3f::DotProduct(ClusterA.SphereBounds.Center, SortDirection); float DotB = FVector3f::DotProduct(ClusterB.SphereBounds.Center, SortDirection); return DotA < DotB; })
```

<a id="sym-959275"></a>

## Nanite::SortGroupClusters::__anonbfb8d0ea0202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 79 · function

```
Nanite::SortGroupClusters::__anonbfb8d0ea0202(FClusterRef A, FClusterRef B)
```

Лямбда AST · строки 79–85

```
79 Захват лямбды — [&DAG, SortDirection]
80 Объявляет — const FCluster& ClusterA = A.GetCluster(DAG);
81 Объявляет — const FCluster& ClusterB = B.GetCluster(DAG);
82 Объявляет — float DotA = FVector3f::DotProduct(ClusterA.SphereBounds.Center, SortDirection);
83 Объявляет — float DotB = FVector3f::DotProduct(ClusterB.SphereBounds.Center, SortDirection);
84 Возвращает DotA < DotB
```

<a id="sym-959276"></a>

## Nanite::TryAddClusterToPage

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 89 · function

```
bool Nanite::TryAddClusterToPage(FPage & Page,const FCluster & Cluster,const FEncodingInfo & EncodingInfo,bool bRootPage)
```

AST · строки 89–117

```
91 Объявляет — FPage UpdatedPage = Page;
93 Операция — UpdatedPage.NumClusters++
94 Обновляет UpdatedPage.GpuSizes операцией += с EncodingInfo.GpuSizes
97 Если (Cluster.NumTris != 0)
99   Записывает в UpdatedPage.MaxClusterBoneInfluences значение FMath::Max(UpdatedPage.MaxClusterBoneInfluences, (uint32)EncodingInfo.BoneInfluence.ClusterBoneInfluences.Num())
101 Иначе
103   Записывает в UpdatedPage.MaxVoxelBoneInfluences значение FMath::Max(UpdatedPage.MaxVoxelBoneInfluences, (uint32)EncodingInfo.BoneInfluence.VoxelBoneInfluences.Num())
106 Записывает в UpdatedPage.GpuSizes.ClusterBoneInfluence значение UpdatedPage.NumClusters * UpdatedPage.MaxClusterBoneInfluences * sizeof(FClusterBoneInfluence)
107 Записывает в UpdatedPage.GpuSizes.VoxelBoneInfluence значение UpdatedPage.NumClusters * UpdatedPage.MaxVoxelBoneInfluences * sizeof(FPackedVoxelBoneInfluence)
109 Если (UpdatedPage.GpuSizes.GetTotal() <= (bRootPage ? NANITE_ROOT_PAGE_GPU_SIZE : NANITE_STREAMING_PAGE_GPU_SIZE) && UpdatedPage.NumClusters <= (bRootPage ? NANITE_ROOT_PAGE_MAX_CLUSTERS : NANITE_STREAMING_PAGE_MAX_CLUSTERS))
112   Записывает в Page значение UpdatedPage
113   Возвращает true
116 Возвращает false
```

<a id="sym-959277"></a>

## Nanite::AssignClustersToPages

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.cpp, строка 119 · function

```
bool Nanite::AssignClustersToPages(FClusterDAG & ClusterDAG,TArray<FPageRangeKey> & PageRangeLookup,const TArray<FEncodingInfo> & EncodingInfos,TArray<FPage> & Pages,TArray<FClusterGroupPart> & Parts,const uint32 MaxRootPages)
```

AST · строки 119–364

```
128 Вызывает check(Pages.Num() == 0)
129 Вызывает check(Parts.Num() == 0)
131 Объявляет — TArray<FCluster>& Clusters = ClusterDAG.Clusters;
132 Объявляет — TArray<FClusterGroup>& ClusterGroups = ClusterDAG.Groups;
134 Объявляет — const uint32 NumClusterGroups = ClusterGroups.Num();
135 Вызывает Pages.AddDefaulted()
137 Вызывает SortGroupClusters(ClusterDAG)
138 Объявляет — TArray<uint32> ClusterGroupPermutation = CalculateClusterGroupPermutation(ClusterGroups);
139 Объявляет — TSet<uint32> GroupsWithInstances;
141 Цикл — for (uint32 i = 0; i < NumClusterGroups; i++)
144   Объявляет — uint32 GroupIndex = ClusterGroupPermutation[i];
145   Объявляет — FClusterGroup& Group = ClusterGroups[GroupIndex];
146   Если ( Group.bTrimmed )
147     Переходит к следующей итерации — continue;
149   Объявляет — uint32 GroupStartPage = MAX_uint32;
151   Объявляет — bool bAllInstances = true;
153   Перебор — for (FClusterRef Child : Group.Children)
155     Если ( Child.IsInstance() )
157       Вызывает GroupsWithInstances.Add(GroupIndex)
158       Переходит к следующей итерации — continue;
161     Записывает в bAllInstances значение false
163     Объявляет — uint32 ClusterIndex = Child.ClusterIndex;
166     Объявляет — FCluster& Cluster = Clusters[ClusterIndex];
167     Объявляет — const FEncodingInfo& EncodingInfo = EncodingInfos[ClusterIndex];
170     Объявляет — FPage* Page = &Pages.Top();
171     Объявляет — bool bRootPage = (Pages.Num() - 1u) < MaxRootPages;
174     Если (!TryAddClusterToPage(*Page, Cluster, EncodingInfo, bRootPage))
177       Вызывает Pages.AddDefaulted()
178       Записывает в Page значение &Pages.Top()
179       Записывает в bRootPage значение (Pages.Num() - 1u) < MaxRootPages
181       Объявляет — bool bResult = TryAddClusterToPage(*Page, Cluster, EncodingInfo, bRootPage);
182       Вызывает check(bResult)
186     Если (Page->PartsNum == 0 || Parts[Page->PartsStartIndex + Page->PartsNum - 1].GroupIndex != GroupIndex)
188       Если (Page->PartsNum == 0)
190         Записывает в Page->PartsStartIndex значение Parts.Num()
192       Операция — Page->PartsNum++
194       Объявляет — FClusterGroupPart& Part = Parts.AddDefaulted_GetRef();
195       Записывает в Part.GroupIndex значение GroupIndex
199     Объявляет — uint32 PageIndex = Pages.Num() - 1;
200     Объявляет — uint32 PartIndex = Parts.Num() - 1;
202     Объявляет — FClusterGroupPart& Part = Parts.Last();
203     Если (Part.Clusters.Num() == 0)
205       Записывает в Part.PageClusterOffset значение Page->NumClusters - 1
206       Записывает в Part.PageIndex значение PageIndex
208     Вызывает Part.Clusters.Add(ClusterIndex)
209     Вызывает check(Part.Clusters.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP)
211     Записывает в Cluster.PageIndex значение PageIndex
213     Если (GroupStartPage == MAX_uint32)
215       Записывает в GroupStartPage значение PageIndex
219   Если ( bAllInstances )
222     Вызывает check(GroupStartPage == MAX_uint32)
223     Переходит к следующей итерации — continue;
226   Объявляет — const uint32 NumPages = Pages.Num() - GroupStartPage;
227   Вызывает check(NumPages >= 1)
228   Вызывает check(NumPages <= NANITE_MAX_GROUP_PARTS_MASK)
230   Объявляет — const bool bHasStreamingPages = uint32(Pages.Num()) > MaxRootPages;
231   Записывает в Group.PageRangeKey значение FPageRangeKey(GroupStartPage, NumPages, /* bMultiRange = */ false, bHasStreamingPages)
236 Объявляет — TArray<FPageRangeKey> PageRanges;
237 Объявляет — TArray<uint32> InstancedPages;
238 Перебор — for (uint32 GroupIndex : GroupsWithInstances)
240   Объявляет — FClusterGroup& Group = ClusterGroups[GroupIndex];
241   Вызывает check(!Group.PageRangeKey.IsMultiRange())
243   Вызывает PageRanges.SetNum(0, EAllowShrinking::No)
244   Вызывает InstancedPages.SetNum(0, EAllowShrinking::No)
246   Перебор — for (FClusterRef Child : Group.Children)
248     Если (Child.IsInstance())
250       Объявляет — const uint32 PageIndex = Child.GetCluster(ClusterDAG).PageIndex;
253       Вызывает check(PageIndex >= Group.PageRangeKey.GetStartIndex())
254       Если (PageIndex >= Group.PageRangeKey.GetStartIndex() + Group.PageRangeKey.GetNumPagesOrRanges())
256         Вызывает InstancedPages.AddUnique(PageIndex)
261   Если (InstancedPages.Num() == 0)
264     Переходит к следующей итерации — continue;
267   Вызывает InstancedPages.Sort()
270   Объявляет — uint32 RangeStartIndex, RangeCount;
271   Объявляет — int32 NextInstancedPage = 0;
272   Если (Group.PageRangeKey.IsEmpty())
275     Записывает в RangeStartIndex значение InstancedPages[0]
276     Записывает в RangeCount значение 1
277     Операция — ++NextInstancedPage
279   Иначе
282     Записывает в RangeStartIndex значение Group.PageRangeKey.GetStartIndex()
283     Записывает в RangeCount значение Group.PageRangeKey.GetNumPagesOrRanges()
286   Объявляет — bool bAnyStreamingPages = false;
287   Цикл — for (; NextInstancedPage < InstancedPages.Num(); ++NextInstancedPage, ++RangeCount)
289     Объявляет — const uint32 PageIndex = InstancedPages[NextInstancedPage];
290     Если (PageIndex != RangeStartIndex + RangeCount)
293       Объявляет — const bool bHasStreamingPages = RangeStartIndex + RangeCount > MaxRootPages;
294       Обновляет bAnyStreamingPages операцией |= с bHasStreamingPages
295       Вызывает PageRanges.Emplace(RangeStartIndex, RangeCount, /* bMultiRange = */ false, bHasStreamingPages)
296       Записывает в RangeStartIndex значение PageIndex
297       Записывает в RangeCount значение 0
300   Объявляет — const bool bHasStreamingPages = RangeStartIndex + RangeCount > MaxRootPages;
301   Обновляет bAnyStreamingPages операцией |= с bHasStreamingPages
302   Вызывает PageRanges.Emplace(RangeStartIndex, RangeCount, /* bMultiRange = */ false, bHasStreamingPages)
304   Если (PageRanges.Num() == 1)
307     Записывает в Group.PageRangeKey значение PageRanges[0]
308     Переходит к следующей итерации — continue;
313   Записывает в RangeStartIndex значение PageRangeLookup.Num()
314   Записывает в RangeCount значение PageRanges.Num()
315   Цикл — for (int32 i = 0; i < PageRangeLookup.Num(); ++i)
317     Объявляет — const int32 NumToCompare = FMath::Min<int32>(RangeCount, PageRangeLookup.Num() - i);
318     Если (CompareItems(&PageRangeLookup[i], PageRanges.GetData(), NumToCompare))
320       Записывает в RangeStartIndex значение i
321       Выходит из ближайшего цикла или switch — break;
325   Объявляет — const int32 NumExisting = PageRangeLookup.Num() - RangeStartIndex;
326   Объявляет — const int32 NumToAdd = RangeCount - NumExisting;
327   Если (NumToAdd > 0)
329     Вызывает PageRangeLookup.Append(MakeConstArrayView(&PageRanges[NumExisting], NumToAdd))
332   Если (RangeStartIndex > NANITE_PAGE_RANGE_KEY_MAX_INDEX || RangeCount > NANITE_PAGE_RANGE_KEY_MAX_COUNT)
336     Возвращает false
339   Записывает в Group.PageRangeKey значение FPageRangeKey(RangeStartIndex, RangeCount, /* bMultiRange = */ true, bAnyStreamingPages)
344 Перебор — for (FClusterGroupPart& Part : Parts)
346   Вызывает check(Part.Clusters.Num() <= NANITE_MAX_CLUSTERS_PER_GROUP)
347   Вызывает check(Part.PageIndex < (uint32)Pages.Num())
349   Объявляет — FBounds3f Bounds;
350   Объявляет — float MinLODError = MAX_flt;
351   Перебор — for (uint32 ClusterIndex : Part.Clusters)
353     Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
354     Объявляет — const float LODError = (Cluster.GeneratingGroupIndex == MAX_uint32) ? 0.0f : Cluster.LODError;
356     Обновляет Bounds операцией += с Cluster.Bounds
357     Записывает в MinLODError значение FMath::Min(MinLODError, LODError)
359   Записывает в Part.Bounds значение Bounds
360   Записывает в Part.MinLODError значение MinLODError
363 Возвращает true
```

<a id="sym-959278"></a>

## Nanite::AssignClustersToPages

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodePageAssignment.h, строка 16 · prototype

```
bool Nanite::AssignClustersToPages(FClusterDAG & ClusterDAG,TArray<FPageRangeKey> & PageRangeLookup,const TArray<FEncodingInfo> & EncodingInfos,TArray<FPage> & Pages,TArray<FClusterGroupPart> & Parts,const uint32 MaxRootPages)
```

[Разбор связанной реализации](symbols-0960.md#sym-959277)

<a id="sym-959279"></a>

## Nanite::FEmbreeBVH8Node::IsLeaf

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 35 · function

```
bool Nanite::FEmbreeBVH8Node::IsLeaf() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-959280"></a>

## Nanite::FEmbreeBVH8Node::Create

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 40 · function

```
void * Nanite::FEmbreeBVH8Node::Create(RTCThreadLocalAllocator Allocator,unsigned int ChildCount,void * UserPtr)
```

AST · строки 40–44

```
42 Объявляет — void* MemPtr = rtcThreadLocalAlloc(Allocator, sizeof(FEmbreeBVH8Node), 16);
43 Возвращает (void*) new(MemPtr) FEmbreeBVH8Node
```

<a id="sym-959281"></a>

## Nanite::FEmbreeBVH8Node::SetNodeChildren

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 46 · function

```
void Nanite::FEmbreeBVH8Node::SetNodeChildren(void * NodePtr,void ** Children,unsigned int ChildCount,void * UserPtr)
```

AST · строки 46–57

```
48 Вызывает check(ChildCount > 0)
50 Объявляет — FEmbreeBVH8Node* Node = (FEmbreeBVH8Node*)NodePtr;
51 Записывает в Node->ChildCount значение ChildCount
53 Цикл — for (uint32 i = 0; i < ChildCount; i++)
55   Записывает в Node->Children[i] значение ((FEmbreeBVH8Node**)Children)[i]
```

<a id="sym-959282"></a>

## Nanite::FEmbreeBVH8Node::SetNodeBounds

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 59 · function

```
void Nanite::FEmbreeBVH8Node::SetNodeBounds(void * NodePtr,const struct RTCBounds ** Bounds,unsigned int ChildCount,void * UserPtr)
```

AST · строки 59–67

```
61 Объявляет — FEmbreeBVH8Node* Node = (FEmbreeBVH8Node*)NodePtr;
62 Цикл — for (uint32 i = 0; i < ChildCount; i++)
64   Записывает в Node->ChildrenMin[i] значение FVector3f(Bounds[i]->lower_x, Bounds[i]->lower_y, Bounds[i]->lower_z)
65   Записывает в Node->ChildrenMax[i] значение FVector3f(Bounds[i]->upper_x, Bounds[i]->upper_y, Bounds[i]->upper_z)
```

<a id="sym-959283"></a>

## Nanite::FEmbreeBVH8LeafNode::IsLeaf

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 78 · function

```
bool Nanite::FEmbreeBVH8LeafNode::IsLeaf() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-959284"></a>

## Nanite::FEmbreeBVH8LeafNode::Create

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 83 · function

```
void * Nanite::FEmbreeBVH8LeafNode::Create(RTCThreadLocalAllocator Allocator,const RTCBuildPrimitive * Primitives,size_t PrimitiveCount,void * UserPtr)
```

AST · строки 83–97

```
85 Вызывает check(PrimitiveCount > 0 && PrimitiveCount <= MaxNumPrimitives)
87 Объявляет — void* MemPtr = rtcThreadLocalAlloc(Allocator, sizeof(FEmbreeBVH8LeafNode), 16);
88 Объявляет — FEmbreeBVH8LeafNode* NewNode = new(MemPtr) FEmbreeBVH8LeafNode;
89 Записывает в NewNode->LeafPrimitiveCount значение (uint32)PrimitiveCount
91 Цикл — for (uint32 i = 0; i < PrimitiveCount; i++)
93   Записывает в NewNode->LeafPrimitiveIDs[i] значение Primitives[i].primID
96 Возвращает NewNode
```

<a id="sym-959285"></a>

## Nanite::SplitPrimitive

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 100 · function

```
void Nanite::SplitPrimitive(const struct RTCBuildPrimitive * Primitive,unsigned int dimension,float Position,struct RTCBounds * LeftBounds,struct RTCBounds * RightBounds,void * userPtr)
```

AST · строки 100–132

```
102 Записывает в LeftBounds->lower_x значение Primitive->lower_x
103 Записывает в LeftBounds->lower_y значение Primitive->lower_y
104 Записывает в LeftBounds->lower_z значение Primitive->lower_z
106 Записывает в LeftBounds->upper_x значение Primitive->upper_x
107 Записывает в LeftBounds->upper_y значение Primitive->upper_y
108 Записывает в LeftBounds->upper_z значение Primitive->upper_z
110 Записывает в RightBounds->lower_x значение Primitive->lower_x
111 Записывает в RightBounds->lower_y значение Primitive->lower_y
112 Записывает в RightBounds->lower_z значение Primitive->lower_z
114 Записывает в RightBounds->upper_x значение Primitive->upper_x
115 Записывает в RightBounds->upper_y значение Primitive->upper_y
116 Записывает в RightBounds->upper_z значение Primitive->upper_z
118 Выбор ветви — switch (dimension)
120   Ветка 0
121     Записывает в LeftBounds->upper_x значение RightBounds->lower_x = Position
122     Выходит из ближайшего цикла или switch — break;
123   Ветка 1
124     Записывает в LeftBounds->upper_y значение RightBounds->lower_y = Position
125     Выходит из ближайшего цикла или switch — break;
126   Ветка 2
127     Записывает в LeftBounds->upper_z значение RightBounds->lower_z = Position
128     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Вызывает checkNoEntry()
```

<a id="sym-959286"></a>

## Nanite::ReassignNodeChildren

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 163 · function

```
void Nanite::ReassignNodeChildren(FEmbreeBVH8Node * InOutNode,FVector3f BoundingBoxMin,FVector3f BoundingBoxMax)
```

AST · строки 163–306

```
165 Объявляет — const FVector3f NodeCentroid = (BoundingBoxMin + BoundingBoxMax) * 0.5f;
167 Объявляет — float Cost[8][8];
169 Цикл — for (uint32 SlotIndex = 0; SlotIndex < 8; SlotIndex++)
171   Объявляет — FVector3f RayDirection = FVector3f( (((SlotIndex >> 2) & 1) == 1) ? -1.0f : 1.0f, (((SlotIndex >> 1) & 1) == 1) ? -1.0f : 1.0f, (((SlotIndex >> 0) & 1) == 1) ? -1.0f : 1.0f );
177   Цикл — for (int ChildIndex = 0; ChildIndex < 8; ChildIndex++)
179     Если (InOutNode->Children[ChildIndex] != nullptr)
181       Объявляет — FVector3f ChildCentroid = (InOutNode->ChildrenMin[ChildIndex] + InOutNode->ChildrenMax[ChildIndex]) * 0.5f;
182       Записывает в Cost[SlotIndex][ChildIndex] значение -FVector3f::DotProduct(ChildCentroid - NodeCentroid, RayDirection)
188 Объявляет — const uint32 NumSlots = 8;
189 Объявляет — const uint32 NumChildren = InOutNode->ChildCount;
190 Объявляет — const uint32 NumIterations = 1;
192 Объявляет — const float AuctionEpsilonDecay = 0.25f;
194 Объявляет — int32 Assignment[8];
195 Объявляет — int32 ChildToSlot[8];
196 Объявляет — float Prices[8];
198 Цикл — for (int i = 0; i < 8; i++)
200   Записывает в Prices[i] значение 0.0f
203 Объявляет — uint32 Iter = 0;
204 Объявляет — float AuctionEpsilon = 1.0f;
205 Цикл с условием — while (Iter < NumIterations)
207   Цикл — for (int i = 0; i < 8; i++)
209     Записывает в Assignment[i] значение -1
210     Записывает в ChildToSlot[i] значение -1
213   Объявляет — uint32 NumAssigned = 0;
215   Цикл с условием — while (NumAssigned < NumChildren)
217     Объявляет — float Bids[8][8] = {};
218     Объявляет — uint8 BidsMask = 0;
221     Цикл — for (uint32 Slot = 0; Slot < NumSlots; Slot++)
223       Если (Assignment[Slot] == -1)
225         Объявляет — float TopValues[2] = { -FLT_MAX, -FLT_MAX };
226         Объявляет — uint32 TopValueIndex = -1;
228         Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
230           Объявляет — float CurrentValue = Cost[Slot][ChildIndex] - Prices[ChildIndex];
231           Если (CurrentValue > TopValues[0])
233             Записывает в TopValues[1] значение TopValues[0]
234             Записывает в TopValues[0] значение CurrentValue
236             Записывает в TopValueIndex значение ChildIndex
238           Иначе
238             Если (CurrentValue > TopValues[1])
240               Записывает в TopValues[1] значение CurrentValue
244         Вызывает CA_ASSUME(TopValueIndex < 8)
246         Объявляет — const float Bid = TopValues[0] - TopValues[1] + AuctionEpsilon;
247         Записывает в Bids[Slot][TopValueIndex] значение Bid
248         Обновляет BidsMask операцией |= с (1 << TopValueIndex)
253     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
255       Объявляет — const bool bBids = (BidsMask >> ChildIndex) & 1;
256       Если (bBids)
258         Объявляет — float HighestBid = 0.0f;
259         Объявляет — int32 HighestBidder = -1;
261         Цикл — for (uint32 Slot = 0; Slot < NumSlots; Slot++)
263           Если (Bids[Slot][ChildIndex] > HighestBid)
265             Записывает в HighestBid значение Bids[Slot][ChildIndex]
266             Записывает в HighestBidder значение Slot
270         Объявляет — int32 CurrentOwner = ChildToSlot[ChildIndex];
271         Если (CurrentOwner >= 0)
273           Записывает в Assignment[CurrentOwner] значение -1
275         Иначе
277           Операция — NumAssigned++
280         Обновляет Prices[ChildIndex] операцией += с HighestBid
281         Записывает в Assignment[HighestBidder] значение ChildIndex
282         Записывает в ChildToSlot[ChildIndex] значение HighestBidder
287   Операция — Iter++
288   Обновляет AuctionEpsilon операцией *= с AuctionEpsilonDecay
291 Объявляет — FEmbreeBVH8Node TempNode = *InOutNode;
292 Цикл — for (uint8 i = 0; i < 8; i++)
294   Если (Assignment[i] != -1)
296     Вызывает check(TempNode.Children[Assignment[i]])
297     Записывает в InOutNode->Children[i] значение TempNode.Children[Assignment[i]]
298     Записывает в InOutNode->ChildrenMin[i] значение TempNode.ChildrenMin[Assignment[i]]
299     Записывает в InOutNode->ChildrenMax[i] значение TempNode.ChildrenMax[Assignment[i]]
301   Иначе
303     Записывает в InOutNode->Children[i] значение nullptr
```

<a id="sym-959287"></a>

## Nanite::CompressWideBVHNode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 308 · function

```
void Nanite::CompressWideBVHNode(FEmbreeBVH8Node * Node,FCompressedBVHNodeData & DestNode,FVector3f BoundingBoxMin,FVector3f BoundingBoxMax,uint32 BaseChildOffset,TArray<uint8> & OutIndices)
```

AST · строки 308–383

```
310 Объявляет — const uint32 Nq = 8;
311 Объявляет — const float ExponentDenominator = 1.0f / (float)((1 << Nq) - 1);
313 Объявляет — FVector3f BoundingBoxExtent = BoundingBoxMax - BoundingBoxMin;
314 Записывает в BoundingBoxExtent.X значение FMath::Max(BoundingBoxExtent.X, UE_SMALL_NUMBER)
315 Записывает в BoundingBoxExtent.Y значение FMath::Max(BoundingBoxExtent.Y, UE_SMALL_NUMBER)
316 Записывает в BoundingBoxExtent.Z значение FMath::Max(BoundingBoxExtent.Z, UE_SMALL_NUMBER)
318 Объявляет — const int32 Exponent_x = FMath::CeilToInt(FMath::Log2(BoundingBoxExtent.X * ExponentDenominator));
319 Объявляет — const int32 Exponent_y = FMath::CeilToInt(FMath::Log2(BoundingBoxExtent.Y * ExponentDenominator));
320 Объявляет — const int32 Exponent_z = FMath::CeilToInt(FMath::Log2(BoundingBoxExtent.Z * ExponentDenominator));
322 Объявляет — const float InvPow2Exponent_x = FMath::Exp2(-(float)Exponent_x);
323 Объявляет — const float InvPow2Exponent_y = FMath::Exp2(-(float)Exponent_y);
324 Объявляет — const float InvPow2Exponent_z = FMath::Exp2(-(float)Exponent_z);
326 Объявляет — uint32 LeafChildPrimitiveCount = 0;
327 Объявляет — uint32 LeafPrimitiveOffset = OutIndices.Num();
328 Объявляет — uint8 InternalNodeMask = 0;
330 Цикл — for (uint32 ChildIndex = 0; ChildIndex < 8; ChildIndex++)
332   Если (Node->Children[ChildIndex] == nullptr)
334     Переходит к следующей итерации — continue;
337   Объявляет — FEmbreeBVH8Node* Child = Node->Children[ChildIndex];
339   Записывает в DestNode.QuantizedBoxMin_x[ChildIndex] значение (uint8)FMath::FloorToInt((Node->ChildrenMin[ChildIndex].X - BoundingBoxMin.X) * InvPow2Exponent_x)
340   Записывает в DestNode.QuantizedBoxMin_y[ChildIndex] значение (uint8)FMath::FloorToInt((Node->ChildrenMin[ChildIndex].Y - BoundingBoxMin.Y) * InvPow2Exponent_y)
341   Записывает в DestNode.QuantizedBoxMin_z[ChildIndex] значение (uint8)FMath::FloorToInt((Node->ChildrenMin[ChildIndex].Z - BoundingBoxMin.Z) * InvPow2Exponent_z)
342   Записывает в DestNode.QuantizedBoxMax_x[ChildIndex] значение (uint8)FMath::CeilToInt((Node->ChildrenMax[ChildIndex].X - BoundingBoxMin.X) * InvPow2Exponent_x)
343   Записывает в DestNode.QuantizedBoxMax_y[ChildIndex] значение (uint8)FMath::CeilToInt((Node->ChildrenMax[ChildIndex].Y - BoundingBoxMin.Y) * InvPow2Exponent_y)
344   Записывает в DestNode.QuantizedBoxMax_z[ChildIndex] значение (uint8)FMath::CeilToInt((Node->ChildrenMax[ChildIndex].Z - BoundingBoxMin.Z) * InvPow2Exponent_z)
346   Если (Child->IsLeaf())
348     Объявляет — FEmbreeBVH8LeafNode* LeafNode = (FEmbreeBVH8LeafNode*)Child;
349     Вызывает check(LeafNode->LeafPrimitiveCount > 0)
351     Объявляет — uint32 UnaryEncodedPrimitiveCount = (1 << (LeafNode->LeafPrimitiveCount + 1)) - 1;
352     Объявляет — uint32 MetaField = (UnaryEncodedPrimitiveCount << 5) | (LeafChildPrimitiveCount & 0b11111);
354     Записывает в DestNode.ChildMetaField[ChildIndex] значение (uint8)MetaField
356     Цикл — for (uint32 i = 0; i < LeafNode->LeafPrimitiveCount; i++)
358       Объявляет — uint32 PrimitiveIndex = LeafNode->LeafPrimitiveIDs[i];
359       Вызывает check(PrimitiveIndex >= 0 && PrimitiveIndex < 128)
361       Операция — LeafChildPrimitiveCount++
362       Вызывает OutIndices.Add((uint8)PrimitiveIndex)
365   Иначе
367     Обновляет InternalNodeMask операцией |= с 1 << ChildIndex
369     Записывает в DestNode.ChildMetaField[ChildIndex] значение (1 << 5) | ((24 + ChildIndex) & 0b11111)
373 Записывает в DestNode.LocalGridOrigin[0] значение BoundingBoxMin.X
374 Записывает в DestNode.LocalGridOrigin[1] значение BoundingBoxMin.Y
375 Записывает в DestNode.LocalGridOrigin[2] значение BoundingBoxMin.Z
377 Записывает в DestNode.Exponent[0] значение (int8)Exponent_x
378 Записывает в DestNode.Exponent[1] значение (int8)Exponent_y
379 Записывает в DestNode.Exponent[2] значение (int8)Exponent_z
380 Записывает в DestNode.InternalNodeMask значение InternalNodeMask
381 Записывает в DestNode.ChildBaseIndex значение BaseChildOffset
382 Записывает в DestNode.TriangleBaseOffset значение LeafPrimitiveOffset
```

<a id="sym-959288"></a>

## Nanite::CompressWideBVHInternal

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 385 · function

```
void Nanite::CompressWideBVHInternal(FCluster & Cluster,FEmbreeBVH8Node * Node,uint32 BVHNodeIndex,TArray<FCompressedBVHNodeData> & RTBVHNodesData,TArray<uint8> & OutIndices)
```

AST · строки 385–433

```
387 Объявляет — FVector3f BoundingBoxMin = FVector3f(FLT_MAX, FLT_MAX, FLT_MAX);
388 Объявляет — FVector3f BoundingBoxMax = FVector3f(-FLT_MAX, -FLT_MAX, -FLT_MAX);
390 Объявляет — uint32 NumInternalNodes = 0;
391 Цикл — for (uint32 ChildIndex = 0; ChildIndex < 8; ChildIndex++)
393   Если (Node->Children[ChildIndex] == nullptr)
395     Переходит к следующей итерации — continue;
398   Объявляет — const bool bInternalNode = !Node->Children[ChildIndex]->IsLeaf();
399   Если (bInternalNode)
401     Операция — NumInternalNodes++
404   Записывает в BoundingBoxMin значение FVector3f::Min(BoundingBoxMin, Node->ChildrenMin[ChildIndex])
405   Записывает в BoundingBoxMax значение FVector3f::Max(BoundingBoxMax, Node->ChildrenMax[ChildIndex])
408 Операция — #define USE_CLUSTER_BOUNDS 0
409 Ветка препроцессора — #if USE_CLUSTER_BOUNDS
410   Записывает в BoundingBoxMin значение Cluster.Bounds.Min
413 Вызывает ReassignNodeChildren(Node, BoundingBoxMin, BoundingBoxMax)
415 Объявляет — uint32 BaseChildOffset = RTBVHNodesData.Num();
416 Если (NumInternalNodes > 0)
418   Вызывает RTBVHNodesData.AddZeroed(NumInternalNodes)
421 Вызывает CompressWideBVHNode(Node, RTBVHNodesData[BVHNodeIndex], BoundingBoxMin, BoundingBoxMax, BaseChildOffset, OutIndices)
423 Объявляет — uint32 InternalNodeOffset = BaseChildOffset;
424 Цикл — for (uint32 ChildIndex = 0; ChildIndex < 8; ChildIndex++)
426   Объявляет — const bool bInternalNode = Node->Children[ChildIndex] && !Node->Children[ChildIndex]->IsLeaf();
427   Если (bInternalNode)
429     Вызывает CompressWideBVHInternal(Cluster, Node->Children[ChildIndex], InternalNodeOffset, RTBVHNodesData, OutIndices)
430     Операция — InternalNodeOffset++
```

<a id="sym-959289"></a>

## Nanite::PatchIndicesOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 435 · function

```
void Nanite::PatchIndicesOffset(TArray<FCompressedBVHNodeData> & RTBVHNodeData)
```

AST · строки 435–442

```
437 Объявляет — uint32 BaseByteOffset = RTBVHNodeData.Num() * NANITE_RAY_TRACING_NODE_DATA_SIZE_IN_BYTES;
438 Цикл — for (int32 i = 0; i < RTBVHNodeData.Num(); i++)
440   Обновляет RTBVHNodeData[i].TriangleBaseOffset операцией += с BaseByteOffset
```

<a id="sym-959290"></a>

## Nanite::ConvertToCompressedWideBVH

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 444 · function

```
void Nanite::ConvertToCompressedWideBVH(FCluster & Cluster,FEmbreeBVH8Node * Root,TArray<FCompressedBVHNodeData> & RTBVHNodeData,TArray<uint8> & OutIndices)
```

AST · строки 444–452

```
447 Вызывает RTBVHNodeData.AddZeroed()
449 Вызывает CompressWideBVHInternal(Cluster, Root, 0, RTBVHNodeData, OutIndices)
451 Вызывает PatchIndicesOffset(RTBVHNodeData)
```

<a id="sym-959291"></a>

## Nanite::LLM_DEFINE_TAG

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 454 · prototype

```
Nanite::LLM_DEFINE_TAG(Embree)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-959292"></a>

## Nanite::EmbreeMemoryMonitorRTEncode

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 457 · function

```
bool Nanite::EmbreeMemoryMonitorRTEncode(void * userPtr,ssize_t bytes,bool post)
```

AST · строки 457–463

```
459 Вызывает LLM_SCOPE_BYTAG(Embree)
460 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Default, static_cast<int64>(bytes)))
462 Возвращает true
```

<a id="sym-959293"></a>

## Nanite::BuildRayTracingData

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 465 · function

```
void Nanite::BuildRayTracingData(FResources & Resources,TArray<FCluster> & Clusters)
```

AST · строки 465–558

```
467 Объявляет — FCriticalSection AddDataCS;
469 Вызывает ParallelFor(TEXT("Nanite.BuildRayTracingData.PF"), Clusters.Num(), 1, [&](uint32 ClusterIndex) { FCluster& Cluster = Clusters[ClusterIndex]; TArray<RTCBuildPrimitive> AABBs; AABBs.Reserve(Cluster.NumTris * FEmbreeBVH8Node::MaxNumChildren); for (uint32 TriIndex = 0; TriIndex < Cluster.NumTris; TriIndex++) { RTCBuildPrimitive& AABB = AABBs.AddZeroed_GetRef(); const FVector3f& v0 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 0]); const FVector3f& v1 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 1]); const FVector3f& v2 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 2]); AABB.lower_x = FMath::Min3(v0.X, v1.X, v2.X); AABB.lower_y = FMath::Min3(v0.Y, v1.Y, v2.Y); AABB.lower_z = FMath::Min3(v0.Z, v1.Z, v2.Z); AABB.upper_x = FMath::Max3(v0.X, v1.X, v2.X); AABB.upper_y = FMath::Max3(v0.Y, v1.Y, v2.Y); AABB.upper_z = FMath::Max3(v0.Z, v1.Z, v2.Z); AABB.geomID = 0; AABB.primID = TriIndex; } RTCDevice EmbreeDevice = rtcNewDevice(nullptr); LLM_IF_ENABLED(rtcSetDeviceMemoryMonitorFunction(EmbreeDevice, EmbreeMemoryMonitorRTEncode, nullptr)); RTCBVH EmbreeBvh = rtcNewBVH(EmbreeDevice); RTCBuildArguments EmbreeBvhBuildArgs = rtcDefaultBuildArguments(); EmbreeBvhBuildArgs.maxBranchingFactor = FEmbreeBVH8Node::MaxNumChildren; EmbreeBvhBuildArgs.maxLeafSize = FEmbreeBVH8LeafNode::MaxNumPrimitives; EmbreeBvhBuildArgs.buildQuality = RTC_BUILD_QUALITY_HIGH; EmbreeBvhBuildArgs.bvh = EmbreeBvh; EmbreeBvhBuildArgs.primitives = AABBs.GetData(); EmbreeBvhBuildArgs.primitiveCount = Cluster.NumTris; EmbreeBvhBuildArgs.primitiveArrayCapacity = Cluster.NumTris * FEmbreeBVH8Node::MaxNumChildren; EmbreeBvhBuildArgs.createNode = FEmbreeBVH8Node::Create; EmbreeBvhBuildArgs.setNodeChildren = FEmbreeBVH8Node::SetNodeChildren; EmbreeBvhBuildArgs.setNodeBounds = FEmbreeBVH8Node::SetNodeBounds; EmbreeBvhBuildArgs.createLeaf = FEmbreeBVH8LeafNode::Create; #if 0 EmbreeBvhBuildArgs.splitPrimitive = SplitPrimitive; #endif FEmbreeBVH8Node* EmbreeRootNode = (FEmbreeBVH8Node*)rtcBuildBVH(&EmbreeBvhBuildArgs); TArray<FCompressedBVHNodeData> OutputData; TArray<uint8> OutputIndices; ConvertToCompressedWideBVH(Cluster, EmbreeRootNode, OutputData, OutputIndices); rtcReleaseBVH(EmbreeBvh); rtcReleaseDevice(EmbreeDevice); // Disabled until it's hooked up properly
#if 0
			{
				FScopeLock Lock(&AddDataCS);

				uint32 RayTracingIndex = Resources.RayTracingNodes.Num();				

				Cluster.RayTracingIndex = RayTracingIndex;
				Resources.RayTracingNodes.AddDefaulted(OutputData.Num());

				uint32 RayTracingNodesSizeInBytes = OutputData.Num() * sizeof(OutputData[0]);
				FMemory::Memcpy(&Resources.RayTracingNodes[RayTracingIndex], OutputData.GetData(), RayTracingNodesSizeInBytes);

				// Copy indices right after the cluster node data and make sure it's in multiples of NANITE_RAY_TRACING_NODE_DATA_SIZE_IN_BYTES // so we can still read the node data using Load4. We will waste a bit of memory but as compressed node gets smaller it should be less of a problem. uint32 IndicesSizeInBytes = sizeof(OutputIndices[0]) * OutputIndices.Num(); uint32 IndicesSizeAligned = FMath::DivideAndRoundUp(IndicesSizeInBytes, (uint32)NANITE_RAY_TRACING_NODE_DATA_SIZE_IN_BYTES); Resources.RayTracingNodes.AddZeroed(IndicesSizeAligned); uint32 CopyDstIndex = RayTracingIndex + OutputData.Num(); FMemory::Memcpy(&Resources.RayTracingNodes[CopyDstIndex], OutputIndices.GetData(), IndicesSizeInBytes); } #endif } )
552 Ветка препроцессора — #if 0
554   Объявляет — int32 NumRayTracingNodes = Resources.RayTracingNodes.Num();
555   Вызывает UE_LOGF(LogStaticMesh, Log, "NumRayTracingNodes %d taking %d bytes", NumRayTracingNodes, NumRayTracingNodes * NANITE_RAY_TRACING_NODE_DATA_SIZE_IN_BYTES)
```

<a id="sym-959294"></a>

## Nanite::BuildRayTracingData::__anon4f7d6da80102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeRayTracing.cpp, строка 470 · function

```
Nanite::BuildRayTracingData::__anon4f7d6da80102(uint32 ClusterIndex)
```

Лямбда AST · строки 470–549

```
469 Захват лямбды — [&]
471 Объявляет — FCluster& Cluster = Clusters[ClusterIndex];
473 Объявляет — TArray<RTCBuildPrimitive> AABBs;
474 Вызывает AABBs.Reserve(Cluster.NumTris * FEmbreeBVH8Node::MaxNumChildren)
476 Цикл — for (uint32 TriIndex = 0; TriIndex < Cluster.NumTris; TriIndex++)
478   Объявляет — RTCBuildPrimitive& AABB = AABBs.AddZeroed_GetRef();
480   Объявляет — const FVector3f& v0 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 0]);
481   Объявляет — const FVector3f& v1 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 1]);
482   Объявляет — const FVector3f& v2 = Cluster.Verts.GetPosition(Cluster.Indexes[TriIndex * 3 + 2]);
484   Записывает в AABB.lower_x значение FMath::Min3(v0.X, v1.X, v2.X)
485   Записывает в AABB.lower_y значение FMath::Min3(v0.Y, v1.Y, v2.Y)
486   Записывает в AABB.lower_z значение FMath::Min3(v0.Z, v1.Z, v2.Z)
488   Записывает в AABB.upper_x значение FMath::Max3(v0.X, v1.X, v2.X)
489   Записывает в AABB.upper_y значение FMath::Max3(v0.Y, v1.Y, v2.Y)
490   Записывает в AABB.upper_z значение FMath::Max3(v0.Z, v1.Z, v2.Z)
491   Записывает в AABB.geomID значение 0
492   Записывает в AABB.primID значение TriIndex
495 Объявляет — RTCDevice EmbreeDevice = rtcNewDevice(nullptr);
497 Вызывает LLM_IF_ENABLED(rtcSetDeviceMemoryMonitorFunction(EmbreeDevice, EmbreeMemoryMonitorRTEncode, nullptr))
499 Объявляет — RTCBVH EmbreeBvh = rtcNewBVH(EmbreeDevice);
500 Объявляет — RTCBuildArguments EmbreeBvhBuildArgs = rtcDefaultBuildArguments();
501 Записывает в EmbreeBvhBuildArgs.maxBranchingFactor значение FEmbreeBVH8Node::MaxNumChildren
502 Записывает в EmbreeBvhBuildArgs.maxLeafSize значение FEmbreeBVH8LeafNode::MaxNumPrimitives
503 Записывает в EmbreeBvhBuildArgs.buildQuality значение RTC_BUILD_QUALITY_HIGH
504 Записывает в EmbreeBvhBuildArgs.bvh значение EmbreeBvh
505 Записывает в EmbreeBvhBuildArgs.primitives значение AABBs.GetData()
506 Записывает в EmbreeBvhBuildArgs.primitiveCount значение Cluster.NumTris
507 Записывает в EmbreeBvhBuildArgs.primitiveArrayCapacity значение Cluster.NumTris * FEmbreeBVH8Node::MaxNumChildren
508 Записывает в EmbreeBvhBuildArgs.createNode значение FEmbreeBVH8Node::Create
509 Записывает в EmbreeBvhBuildArgs.setNodeChildren значение FEmbreeBVH8Node::SetNodeChildren
510 Записывает в EmbreeBvhBuildArgs.setNodeBounds значение FEmbreeBVH8Node::SetNodeBounds
511 Записывает в EmbreeBvhBuildArgs.createLeaf значение FEmbreeBVH8LeafNode::Create
512 Ветка препроцессора — #if 0
513   Записывает в EmbreeBvhBuildArgs.splitPrimitive значение SplitPrimitive
516 Объявляет — FEmbreeBVH8Node* EmbreeRootNode = (FEmbreeBVH8Node*)rtcBuildBVH(&EmbreeBvhBuildArgs);
518 Объявляет — TArray<FCompressedBVHNodeData> OutputData;
519 Объявляет — TArray<uint8> OutputIndices;
520 Вызывает ConvertToCompressedWideBVH(Cluster, EmbreeRootNode, OutputData, OutputIndices)
522 Вызывает rtcReleaseBVH(EmbreeBvh)
523 Вызывает rtcReleaseDevice(EmbreeDevice)
526 Ветка препроцессора — #if 0
528   Объявляет — FScopeLock Lock(&AddDataCS);
530   Объявляет — uint32 RayTracingIndex = Resources.RayTracingNodes.Num();
532   Записывает в Cluster.RayTracingIndex значение RayTracingIndex
533   Вызывает Resources.RayTracingNodes.AddDefaulted(OutputData.Num())
535   Объявляет — uint32 RayTracingNodesSizeInBytes = OutputData.Num() * sizeof(OutputData[0]);
536   Вызывает FMemory::Memcpy(&Resources.RayTracingNodes[RayTracingIndex], OutputData.GetData(), RayTracingNodesSizeInBytes)
540   Объявляет — uint32 IndicesSizeInBytes = sizeof(OutputIndices[0]) * OutputIndices.Num();
541   Объявляет — uint32 IndicesSizeAligned = FMath::DivideAndRoundUp(IndicesSizeInBytes, (uint32)NANITE_RAY_TRACING_NODE_DATA_SIZE_IN_BYTES);
542   Вызывает Resources.RayTracingNodes.AddZeroed(IndicesSizeAligned)
544   Объявляет — uint32 CopyDstIndex = RayTracingIndex + OutputData.Num();
545   Вызывает FMemory::Memcpy(&Resources.RayTracingNodes[CopyDstIndex], OutputIndices.GetData(), IndicesSizeInBytes)
```

<a id="sym-959295"></a>

## Nanite::FPageSections::GetClusterBoneInfluenceSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 29 · function

```
uint32 Nanite::FPageSections::GetClusterBoneInfluenceSize() const
```

Возвращает результат Align с аргументами ClusterBoneInfluence, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Align(ClusterBoneInfluence, 16)
```

<a id="sym-959296"></a>

## Nanite::FPageSections::GetVoxelBoneInfluenceSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 30 · function

```
uint32 Nanite::FPageSections::GetVoxelBoneInfluenceSize() const
```

Возвращает результат Align с аргументами VoxelBoneInfluence, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Align(VoxelBoneInfluence, 16)
```

<a id="sym-959297"></a>

## Nanite::FPageSections::GetMaterialTableSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 31 · function

```
uint32 Nanite::FPageSections::GetMaterialTableSize() const
```

Возвращает результат Align с аргументами MaterialTable, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Align(MaterialTable, 16)
```

<a id="sym-959298"></a>

## Nanite::FPageSections::GetVertReuseBatchInfoSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 32 · function

```
uint32 Nanite::FPageSections::GetVertReuseBatchInfoSize() const
```

Возвращает результат Align с аргументами VertReuseBatchInfo, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Align(VertReuseBatchInfo, 16)
```

<a id="sym-959299"></a>

## Nanite::FPageSections::GetBoneInfluenceSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 33 · function

```
uint32 Nanite::FPageSections::GetBoneInfluenceSize() const
```

Возвращает результат Align с аргументами BoneInfluence, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Align(BoneInfluence, 16)
```

<a id="sym-959300"></a>

## Nanite::FPageSections::GetBrickDataSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 34 · function

```
uint32 Nanite::FPageSections::GetBrickDataSize() const
```

Возвращает результат Align с аргументами BrickData, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Align(BrickData, 16)
```

<a id="sym-959301"></a>

## Nanite::FPageSections::GetExtendedDataSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 35 · function

```
uint32 Nanite::FPageSections::GetExtendedDataSize() const
```

Возвращает результат Align с аргументами ExtendedData, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Align(ExtendedData, 16)
```

<a id="sym-959302"></a>

## Nanite::FPageSections::GetDecodeInfoSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 36 · function

```
uint32 Nanite::FPageSections::GetDecodeInfoSize() const
```

Возвращает результат Align с аргументами DecodeInfo, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Align(DecodeInfo, 16)
```

<a id="sym-959303"></a>

## Nanite::FPageSections::GetClusterOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 38 · function

```
uint32 Nanite::FPageSections::GetClusterOffset() const
```

AST · строки 38–38

```
38 Возвращает NANITE_GPU_PAGE_HEADER_SIZE
```

<a id="sym-959304"></a>

## Nanite::FPageSections::GetClusterBoneInfluenceOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 39 · function

```
uint32 Nanite::FPageSections::GetClusterBoneInfluenceOffset() const
```

AST · строки 39–39

```
39 Возвращает GetClusterOffset() + Cluster
```

<a id="sym-959305"></a>

## Nanite::FPageSections::GetVoxelBoneInfluenceOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 40 · function

```
uint32 Nanite::FPageSections::GetVoxelBoneInfluenceOffset() const
```

AST · строки 40–40

```
40 Возвращает GetClusterBoneInfluenceOffset() + GetClusterBoneInfluenceSize()
```

<a id="sym-959306"></a>

## Nanite::FPageSections::GetMaterialTableOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 41 · function

```
uint32 Nanite::FPageSections::GetMaterialTableOffset() const
```

AST · строки 41–41

```
41 Возвращает GetVoxelBoneInfluenceOffset() + GetVoxelBoneInfluenceSize()
```

<a id="sym-959307"></a>

## Nanite::FPageSections::GetVertReuseBatchInfoOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 42 · function

```
uint32 Nanite::FPageSections::GetVertReuseBatchInfoOffset() const
```

AST · строки 42–42

```
42 Возвращает GetMaterialTableOffset() + GetMaterialTableSize()
```

<a id="sym-959308"></a>

## Nanite::FPageSections::GetBoneInfluenceOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 43 · function

```
uint32 Nanite::FPageSections::GetBoneInfluenceOffset() const
```

AST · строки 43–43

```
43 Возвращает GetVertReuseBatchInfoOffset() + GetVertReuseBatchInfoSize()
```

<a id="sym-959309"></a>

## Nanite::FPageSections::GetBrickDataOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 44 · function

```
uint32 Nanite::FPageSections::GetBrickDataOffset() const
```

AST · строки 44–44

```
44 Возвращает GetBoneInfluenceOffset() + GetBoneInfluenceSize()
```

<a id="sym-959310"></a>

## Nanite::FPageSections::GetExtendedDataOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 45 · function

```
uint32 Nanite::FPageSections::GetExtendedDataOffset() const
```

AST · строки 45–45

```
45 Возвращает GetBrickDataOffset() + GetBrickDataSize()
```

<a id="sym-959311"></a>

## Nanite::FPageSections::GetDecodeInfoOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 46 · function

```
uint32 Nanite::FPageSections::GetDecodeInfoOffset() const
```

AST · строки 46–46

```
46 Возвращает GetExtendedDataOffset() + GetExtendedDataSize()
```

<a id="sym-959312"></a>

## Nanite::FPageSections::GetIndexOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 47 · function

```
uint32 Nanite::FPageSections::GetIndexOffset() const
```

AST · строки 47–47

```
47 Возвращает GetDecodeInfoOffset() + GetDecodeInfoSize()
```

<a id="sym-959313"></a>

## Nanite::FPageSections::GetPositionOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 48 · function

```
uint32 Nanite::FPageSections::GetPositionOffset() const
```

AST · строки 48–48

```
48 Возвращает GetIndexOffset() + Index
```

<a id="sym-959314"></a>

## Nanite::FPageSections::GetAttributeOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 49 · function

```
uint32 Nanite::FPageSections::GetAttributeOffset() const
```

AST · строки 49–49

```
49 Возвращает GetPositionOffset() + Position
```

<a id="sym-959315"></a>

## Nanite::FPageSections::GetTotal

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 50 · function

```
uint32 Nanite::FPageSections::GetTotal() const
```

AST · строки 50–50

```
50 Возвращает GetAttributeOffset() + Attribute
```

<a id="sym-959316"></a>

## Nanite::FPageSections::GetOffsets

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 52 · function

```
FPageSections Nanite::FPageSections::GetOffsets() const
```

AST · строки 52–69

```
54 Возвращает FPageSections { GetClusterOffset(), GetClusterBoneInfluenceOffset(), GetVoxelBoneInfluenceOffset(), GetMaterialTableOffset(), GetVertReuseBatchInfoOffset(), GetBoneInfluenceOffset(), GetBrickDataOffset(), GetExtendedDataOffset(), GetDecodeInfoOffset(), GetIndexOffset(), GetPositionOffset(), GetAttributeOffset() }
```

<a id="sym-959317"></a>

## Nanite::FPageSections::operator +=

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 71 · function

```
void Nanite::FPageSections::operator +=(const FPageSections & Other)
```

AST · строки 71–85

```
73 Обновляет Cluster операцией += с Other.Cluster
74 Обновляет ClusterBoneInfluence операцией += с Other.ClusterBoneInfluence
75 Обновляет VoxelBoneInfluence операцией += с Other.VoxelBoneInfluence
76 Обновляет MaterialTable операцией += с Other.MaterialTable
77 Обновляет VertReuseBatchInfo операцией += с Other.VertReuseBatchInfo
78 Обновляет BoneInfluence операцией += с Other.BoneInfluence
79 Обновляет BrickData операцией += с Other.BrickData
80 Обновляет ExtendedData операцией += с Other.ExtendedData
81 Обновляет DecodeInfo операцией += с Other.DecodeInfo
82 Обновляет Index операцией += с Other.Index
83 Обновляет Position операцией += с Other.Position
84 Обновляет Attribute операцией += с Other.Attribute
```

<a id="sym-959318"></a>

## Nanite::FBitWriter::FBitWriter

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 203 · function

```
Nanite::FBitWriter::FBitWriter(TArray<uint8> & Buffer)
```

AST · строки 203–208

```
203 Инициализирует — : Buffer(Buffer), PendingBits(0ull), NumPendingBits(0)
207 Пустое тело функции.
```

<a id="sym-959319"></a>

## Nanite::FBitWriter::PutBits

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 210 · function

```
void Nanite::FBitWriter::PutBits(uint32 Bits,uint32 NumBits)
```

AST · строки 210–222

```
212 Вызывает check((uint64)Bits < (1ull << NumBits))
213 Обновляет PendingBits операцией |= с (uint64)Bits << NumPendingBits
214 Обновляет NumPendingBits операцией += с NumBits
216 Цикл с условием — while (NumPendingBits >= 8)
218   Вызывает Buffer.Add((uint8)PendingBits)
219   Обновляет PendingBits операцией >>= с 8
220   Обновляет NumPendingBits операцией -= с 8
```

<a id="sym-959320"></a>

## Nanite::FBitWriter::Flush

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 224 · function

```
void Nanite::FBitWriter::Flush(uint32 Alignment=1)
```

AST · строки 224–232

```
226 Если (NumPendingBits > 0)
227   Вызывает Buffer.Add((uint8)PendingBits)
228 Цикл с условием — while (Buffer.Num() % Alignment != 0)
229   Вызывает Buffer.Add(0)
230 Записывает в PendingBits значение 0
231 Записывает в NumPendingBits значение 0
```

<a id="sym-959321"></a>

## Nanite::ProcessPageClusters

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeShared.h, строка 242 · function

```
void Nanite::ProcessPageClusters(const FPage & Page,const TArray<FClusterGroupPart> & Parts,TLambda && Lambda)
```

AST · строки 242–255

```
244 Объявляет — uint32 LocalClusterIndex = 0;
245 Цикл — for (uint32 PartIndex = 0; PartIndex < Page.PartsNum; PartIndex++)
247   Объявляет — const FClusterGroupPart& Part = Parts[Page.PartsStartIndex + PartIndex];
248   Цикл — for (uint32 i = 0; i < (uint32)Part.Clusters.Num(); i++)
250     Вызывает Lambda(LocalClusterIndex, Part.Clusters[i])
251     Операция — LocalClusterIndex++
254 Вызывает check(LocalClusterIndex == Page.NumClusters)
```

<a id="sym-959322"></a>

## Nanite::QuantizeWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 20 · function

```
void Nanite::QuantizeWeights(const uint32 N,const uint32 TargetTotalQuantizedWeight,TArrayType & QuantizedWeights,TGetWeight && GetWeight)
```

AST · строки 20–95

```
22 Объявляет — float TotalWeight = 0.0f;
23 Цикл — for (uint32 i = 0; i < N; i++)
25   Обновляет TotalWeight операцией += с (float)GetWeight(i)
28 Если (FMath::IsNearlyZero(TotalWeight))
31   Вызывает QuantizedWeights.SetNumZeroed(N)
32   Завершает вызов без значения
35 Операция — struct FHeapEntry { float Error; uint32 Index; }
41 Объявляет — TArray<FHeapEntry, TInlineAllocator<64>> ErrorHeap;
42 Вызывает QuantizedWeights.SetNum(N)
44 Объявляет — uint32 TotalQuantizedWeight = 0;
45 Цикл — for (uint32 i = 0; i < N; i++)
47   Объявляет — const float Weight = ((float)GetWeight(i) * (float)TargetTotalQuantizedWeight) / TotalWeight;
48   Объявляет — const uint32 QuantizedWeight = FMath::RoundToInt(Weight);
49   Записывает в QuantizedWeights[i] значение QuantizedWeight
50   Вызывает ErrorHeap.Emplace(FHeapEntry{ (float)QuantizedWeight - Weight, i })
51   Обновляет TotalQuantizedWeight операцией += с QuantizedWeight
54 Если (TotalQuantizedWeight != TargetTotalQuantizedWeight)
57   Объявляет — const bool bTooSmall = (TotalQuantizedWeight < TargetTotalQuantizedWeight);
58   Объявляет — const int32 Diff = bTooSmall ? 1 : -1;
60   Объявляет — auto Predicate = [bTooSmall](const FHeapEntry& A, const FHeapEntry& B) { if (bTooSmall) { return (A.Error != B.Error) ? (A.Error < B.Error) : (A.Index < B.Index); } else { return (A.Error != B.Error) ? (A.Error > B.Error) : (A.Index > B.Index); } };
72   Вызывает ErrorHeap.Heapify(Predicate)
74   Цикл с условием — while (TotalQuantizedWeight != TargetTotalQuantizedWeight)
76     Вызывает check(ErrorHeap.Num() > 0)
77     Объявляет — FHeapEntry Entry;
78     Вызывает ErrorHeap.HeapPop(Entry, Predicate, EAllowShrinking::No)
80     Обновляет QuantizedWeights[Entry.Index] операцией += с Diff
81     Обновляет TotalQuantizedWeight операцией += с Diff
85 Ветка препроцессора — #if DO_CHECK
86   Объявляет — uint32 WeightSum = 0;
87   Цикл — for (uint32 i = 0; i < N; i++)
89     Объявляет — uint32 Weight = QuantizedWeights[i];
90     Вызывает check(Weight <= TargetTotalQuantizedWeight)
91     Обновляет WeightSum операцией += с Weight
93   Вызывает check(WeightSum == TargetTotalQuantizedWeight)
```

<a id="sym-959323"></a>

## Nanite::QuantizeWeights::__anon9c3fe6750102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 61 · function

```
Nanite::QuantizeWeights::__anon9c3fe6750102(const FHeapEntry& A, const FHeapEntry& B)
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — [bTooSmall]
62 Если (bTooSmall)
64   Возвращает (A.Error != B.Error) ? (A.Error < B.Error) : (A.Index < B.Index)
66 Иначе
68   Возвращает (A.Error != B.Error) ? (A.Error > B.Error) : (A.Index > B.Index)
```

<a id="sym-959324"></a>

## Nanite::CalculateInfluences

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 97 · function

```
void Nanite::CalculateInfluences(FBoneInfluenceInfo & InfluenceInfo,const FCluster & Cluster,int32 BoneWeightPrecision)
```

AST · строки 97–281

```
99 Объявляет — const uint32 NumClusterVerts = Cluster.Verts.Num();
100 Объявляет — const uint32 MaxBones = Cluster.Verts.Format.NumBoneInfluences;
102 Если (MaxBones == 0)
103   Завершает вызов без значения
105 Объявляет — const bool bVoxel = (Cluster.NumTris == 0);
107 Объявляет — uint32 MaxVertexInfluences = 0;
108 Объявляет — uint32 MaxBoneIndex = 0;
109 Объявляет — bool bClusterBoneOverflow = false;
111 Вызывает InfluenceInfo.ClusterBoneInfluences.Reserve(NANITE_MAX_CLUSTER_BONE_INFLUENCES)
113 Объявляет — TMap<uint32, float> TotalBoneWeightMap;
115 Объявляет — TArray<uint32, TInlineAllocator<NANITE_MAX_CLUSTER_BONE_INFLUENCES>> NumBoneInfluenceRefs;
116 Вызывает NumBoneInfluenceRefs.SetNum(NANITE_MAX_CLUSTER_BONE_INFLUENCES)
118 Цикл — for (uint32 i = 0; i < NumClusterVerts; i++)
120   Объявляет — const FVector3f LocalPosition = Cluster.Verts.GetPosition(i);
121   Объявляет — const FVector2f* BoneInfluences = Cluster.Verts.GetBoneInfluences(i);
123   Объявляет — uint32 NumVertexInfluences = 0;
124   Цикл — for (uint32 j = 0; j < MaxBones; j++)
126     Объявляет — const uint32 BoneIndex = (uint32)BoneInfluences[j].X;
127     Объявляет — const float fBoneWeight = BoneInfluences[j].Y;
128     Объявляет — const uint32 BoneWeight = FMath::RoundToInt(fBoneWeight);
131     Если (BoneWeight == 0)
133       Выходит из ближайшего цикла или switch — break;
136     Если (bVoxel)
138       Обновляет TotalBoneWeightMap.FindOrAdd(BoneIndex) операцией += с fBoneWeight
141     Если (!bClusterBoneOverflow)
144       Объявляет — bool bFound = false;
145       Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < (uint32)InfluenceInfo.ClusterBoneInfluences.Num(); InfluenceIndex++)
147         Объявляет — FClusterBoneInfluence& ClusterBoneInfluence = InfluenceInfo.ClusterBoneInfluences[InfluenceIndex];
149         Если (ClusterBoneInfluence.BoneIndex == BoneIndex)
151           Операция — NumBoneInfluenceRefs[InfluenceIndex]++
153           Записывает в bFound значение true
154           Выходит из ближайшего цикла или switch — break;
158       Если (!bFound)
160         Если (InfluenceInfo.ClusterBoneInfluences.Num() < NANITE_MAX_CLUSTER_BONE_INFLUENCES)
162           Операция — NumBoneInfluenceRefs[InfluenceInfo.ClusterBoneInfluences.Num()]++
164           Объявляет — FClusterBoneInfluence ClusterBoneInfluence;
165           Записывает в ClusterBoneInfluence.BoneIndex значение BoneIndex
166           Вызывает InfluenceInfo.ClusterBoneInfluences.Add(ClusterBoneInfluence)
168         Иначе
171           Записывает в bClusterBoneOverflow значение true
172           Вызывает InfluenceInfo.ClusterBoneInfluences.Empty()
177     Если (!bVoxel)
179       Записывает в MaxBoneIndex значение FMath::Max(MaxBoneIndex, BoneIndex)
180       Операция — NumVertexInfluences++
183   Записывает в MaxVertexInfluences значение FMath::Max(MaxVertexInfluences, NumVertexInfluences)
186 Если (TotalBoneWeightMap.Num() > 0)
189   Операция — struct FBoneInfluence { uint32 Bone; float Weight; }
195   Объявляет — TArray<FBoneInfluence, TInlineAllocator<64>> SortedInfluences;
196   Вызывает SortedInfluences.Reserve(TotalBoneWeightMap.Num())
197   Перебор — for (const auto& Pair : TotalBoneWeightMap)
199     Вызывает SortedInfluences.Emplace(FBoneInfluence{ Pair.Key, Pair.Value })
202   Вызывает SortedInfluences.Sort([](const FBoneInfluence& A, const FBoneInfluence& B) { return A.Weight > B.Weight; })
207   Объявляет — const uint32 NumElements = (uint32)FMath::Min(SortedInfluences.Num(), NANITE_MAX_VOXEL_ANIMATION_BONE_INFLUENCES);
209   Объявляет — const uint32 TargetTotalQuantizedWeight = 255;
212   Объявляет — TArray<uint32, TInlineAllocator<64>> QuantizedWeights;
213   Вызывает QuantizeWeights(NumElements, TargetTotalQuantizedWeight, QuantizedWeights, [&SortedInfluences](uint32 Index) { return SortedInfluences[Index].Weight; })
219   Вызывает InfluenceInfo.VoxelBoneInfluences.Reserve(NumElements)
220   Цикл — for (uint32 i = 0; i < NumElements; i++)
222     Объявляет — const uint32 Weight = QuantizedWeights[i];
224     Если (Weight > 0)
226       Объявляет — const uint32 Weight_BoneIndex = Weight | (SortedInfluences[i].Bone << 8);
227       Вызывает InfluenceInfo.VoxelBoneInfluences.Add(FPackedVoxelBoneInfluence{ Weight_BoneIndex })
234 Объявляет — const uint32 NumBricks = Cluster.Bricks.Num();
235 Если (NumBricks > 0)
237   Объявляет — TMap<uint32, float> BoneWeightMap;
238   Вызывает InfluenceInfo.BrickBoneIndices.SetNum(NumBricks)
240   Цикл — for (uint32 BrickIndex = 0; BrickIndex < NumBricks; BrickIndex++)
242     Объявляет — const FCluster::FBrick& Brick = Cluster.Bricks[BrickIndex];
243     Объявляет — const uint32 NumVerts = FMath::CountBits64(Brick.VoxelMask);
245     Вызывает BoneWeightMap.Reset()
247     Цикл — for (uint32 i = 0; i < NumVerts; i++)
249       Объявляет — const FVector2f* BoneInfluences = Cluster.Verts.GetBoneInfluences(Brick.VertOffset + i);
251       Цикл — for (uint32 j = 0; j < MaxBones; j++)
253         Объявляет — const uint32 BoneIndex = (uint32)BoneInfluences[j].X;
254         Объявляет — const float fBoneWeight = BoneInfluences[j].Y;
255         Объявляет — const uint32 BoneWeight = FMath::RoundToInt(fBoneWeight);
257         Обновляет BoneWeightMap.FindOrAdd(BoneIndex) операцией += с fBoneWeight
261     Объявляет — float BestWeight = -MAX_flt;
262     Объявляет — uint32 BestBoneIndex = MAX_uint32;
263     Перебор — for (const auto& Pair : BoneWeightMap)
265       Если (Pair.Value > BestWeight)
267         Записывает в BestWeight значение Pair.Value
268         Записывает в BestBoneIndex значение Pair.Key
271     Вызывает check(BestBoneIndex != MAX_uint32)
273     Записывает в InfluenceInfo.BrickBoneIndices[BrickIndex] значение BestBoneIndex
277 Записывает в InfluenceInfo.NumVertexBoneInfluences значение MaxVertexInfluences
278 Записывает в InfluenceInfo.NumVertexBoneIndexBits значение FMath::CeilLogTwo(MaxBoneIndex + 1u)
279 Вызывает check(InfluenceInfo.NumVertexBoneIndexBits <= NANITE_MAX_BONE_INDEX_BITS)
280 Записывает в InfluenceInfo.NumVertexBoneWeightBits значение MaxVertexInfluences > 1 ? BoneWeightPrecision : 0u
```

<a id="sym-959325"></a>

## Nanite::CalculateInfluences::__anon9c3fe6750202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 203 · function

```
Nanite::CalculateInfluences::__anon9c3fe6750202(const FBoneInfluence& A, const FBoneInfluence& B)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — []
204 Возвращает A.Weight > B.Weight
```

<a id="sym-959326"></a>

## Nanite::CalculateInfluences::__anon9c3fe6750302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 215 · function

```
Nanite::CalculateInfluences::__anon9c3fe6750302(uint32 Index)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [&SortedInfluences]
216 Возвращает SortedInfluences[Index].Weight
```

<a id="sym-959327"></a>

## Nanite::PackBoneInfluenceHeader

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 283 · function

```
void Nanite::PackBoneInfluenceHeader(FPackedBoneInfluenceHeader & PackedBoneInfluenceHeader,const FBoneInfluenceInfo & BoneInfluenceInfo)
```

AST · строки 283–290

```
285 Записывает в PackedBoneInfluenceHeader значение FPackedBoneInfluenceHeader()
286 Вызывает PackedBoneInfluenceHeader.SetDataOffset(BoneInfluenceInfo.DataOffset)
287 Вызывает PackedBoneInfluenceHeader.SetNumVertexInfluences(BoneInfluenceInfo.NumVertexBoneInfluences)
288 Вызывает PackedBoneInfluenceHeader.SetNumVertexBoneIndexBits(BoneInfluenceInfo.NumVertexBoneIndexBits)
289 Вызывает PackedBoneInfluenceHeader.SetNumVertexBoneWeightBits(BoneInfluenceInfo.NumVertexBoneWeightBits)
```

<a id="sym-959328"></a>

## Nanite::QuantizeBoneWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 292 · function

```
void Nanite::QuantizeBoneWeights(FCluster & Cluster,int32 BoneWeightPrecision)
```

AST · строки 292–305

```
294 Объявляет — const uint32 NumVerts = Cluster.Verts.Num();
295 Объявляет — const uint32 NumBoneInfluences = Cluster.Verts.Format.NumBoneInfluences;
297 Объявляет — const uint32 TargetTotalBoneWeight = BoneWeightPrecision ? ((1u << BoneWeightPrecision) - 1u) : 1u;
299 Цикл — for (uint32 VertIndex = 0; VertIndex < NumVerts; VertIndex++)
301   Объявляет — FVector2f* BoneInfluences = Cluster.Verts.GetBoneInfluences(VertIndex);
303   Вызывает QuantizeAndSortBoneInfluenceWeights(TArrayView<FVector2f>(BoneInfluences, NumBoneInfluences), TargetTotalBoneWeight)
```

<a id="sym-959329"></a>

## Nanite::QuantizeAndSortBoneInfluenceWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 307 · function

```
void Nanite::QuantizeAndSortBoneInfluenceWeights(TArrayView<FVector2f> BoneInfluences,uint32 TargetTotalQuantizedWeight)
```

AST · строки 307–328

```
309 Объявляет — const uint32 NumBoneInfluences = BoneInfluences.Num();
310 Объявляет — TArray<uint32, TInlineAllocator<64>> QuantizedWeights;
311 Вызывает QuantizeWeights(NumBoneInfluences, TargetTotalQuantizedWeight, QuantizedWeights, [BoneInfluences](uint32 Index) -> float { return BoneInfluences[Index].Y; })
316 Цикл — for (uint32 i = 0; i < NumBoneInfluences; ++i)
318   Записывает в BoneInfluences[i].Y значение (float)QuantizedWeights[i]
320   Если (QuantizedWeights[i] == 0)
322     Записывает в BoneInfluences[i].X значение 0.0f
327 Вызывает BoneInfluences.Sort([](const FVector2f& A, const FVector2f& B) { return A.Y > B.Y || (A.Y == B.Y && A.X > B.X); })
```

<a id="sym-959330"></a>

## Nanite::QuantizeAndSortBoneInfluenceWeights::__anon9c3fe6750402

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 312 · function

```
float Nanite::QuantizeAndSortBoneInfluenceWeights::__anon9c3fe6750402(uint32 Index)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [BoneInfluences]
313 Возвращает BoneInfluences[Index].Y
```

<a id="sym-959331"></a>

## Nanite::QuantizeAndSortBoneInfluenceWeights::__anon9c3fe6750502

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 327 · function

```
Nanite::QuantizeAndSortBoneInfluenceWeights::__anon9c3fe6750502(const FVector2f& A, const FVector2f& B)
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — []
327 Возвращает A.Y > B.Y || (A.Y == B.Y && A.X > B.X)
```

<a id="sym-959332"></a>

## Nanite::QuantizeBoneWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 330 · function

```
void Nanite::QuantizeBoneWeights(TArray<FCluster> & Clusters,int32 BoneWeightPrecision)
```

AST · строки 330–337

```
332 Вызывает ParallelFor(TEXT("NaniteEncode.QuantizeBoneWeights.PF"), Clusters.Num(), 256, [&Clusters, BoneWeightPrecision](uint32 ClusterIndex) { QuantizeBoneWeights(Clusters[ClusterIndex], BoneWeightPrecision); })
```

<a id="sym-959333"></a>

## Nanite::QuantizeBoneWeights::__anon9c3fe6750602

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.cpp, строка 334 · function

```
Nanite::QuantizeBoneWeights::__anon9c3fe6750602(uint32 ClusterIndex)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&Clusters, BoneWeightPrecision]
335 Вызывает QuantizeBoneWeights(Clusters[ClusterIndex], BoneWeightPrecision)
```

<a id="sym-959334"></a>

## Nanite::FPackedBoneInfluenceHeader::SetDataOffset

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 20 · function

```
void Nanite::FPackedBoneInfluenceHeader::SetDataOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами DataOffset_VertexInfluences, Offset, 22, 0. Сам вызов записан как отдельная инструкция.

AST · строки 20–20

```
20 Вызывает SetBits(DataOffset_VertexInfluences, Offset, 22, 0)
```

<a id="sym-959335"></a>

## Nanite::FPackedBoneInfluenceHeader::SetNumVertexInfluences

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 21 · function

```
void Nanite::FPackedBoneInfluenceHeader::SetNumVertexInfluences(uint32 Num)
```

Передаёт управление SetBits с аргументами DataOffset_VertexInfluences, Num, 10, 22. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает SetBits(DataOffset_VertexInfluences, Num, 10, 22)
```

<a id="sym-959336"></a>

## Nanite::FPackedBoneInfluenceHeader::SetNumVertexBoneIndexBits

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 22 · function

```
void Nanite::FPackedBoneInfluenceHeader::SetNumVertexBoneIndexBits(uint32 NumBits)
```

Передаёт управление SetBits с аргументами NumVertexBoneIndexBits_NumVertexBoneWeightBits, NumBits, 6, 0. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает SetBits(NumVertexBoneIndexBits_NumVertexBoneWeightBits, NumBits, 6, 0)
```

<a id="sym-959337"></a>

## Nanite::FPackedBoneInfluenceHeader::SetNumVertexBoneWeightBits

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 23 · function

```
void Nanite::FPackedBoneInfluenceHeader::SetNumVertexBoneWeightBits(uint32 NumBits)
```

Передаёт управление SetBits с аргументами NumVertexBoneIndexBits_NumVertexBoneWeightBits, NumBits, 5, 6. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает SetBits(NumVertexBoneIndexBits_NumVertexBoneWeightBits, NumBits, 5, 6)
```

<a id="sym-959338"></a>

## Nanite::QuantizeBoneWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 26 · prototype

```
void Nanite::QuantizeBoneWeights(TArray<FCluster> & Clusters,int32 BoneWeightPrecision)
```

[Разбор связанной реализации](symbols-0960.md#sym-959332)

<a id="sym-959339"></a>

## Nanite::QuantizeAndSortBoneInfluenceWeights

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 28 · prototype

```
void Nanite::QuantizeAndSortBoneInfluenceWeights(TArrayView<FVector2f> BoneInfluences,uint32 TargetTotalQuatizedWeight)
```

[Разбор связанной реализации](symbols-0960.md#sym-959329)

<a id="sym-959340"></a>

## Nanite::CalculateInfluences

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 30 · prototype

```
void Nanite::CalculateInfluences(FBoneInfluenceInfo & InfluenceInfo,const FCluster & Cluster,int32 BoneWeightPrecision)
```

[Разбор связанной реализации](symbols-0960.md#sym-959324)

<a id="sym-959341"></a>

## Nanite::PackBoneInfluenceHeader

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeSkinning.h, строка 31 · prototype

```
void Nanite::PackBoneInfluenceHeader(FPackedBoneInfluenceHeader & PackedBoneInfluenceHeader,const FBoneInfluenceInfo & BoneInfluenceInfo)
```

[Разбор связанной реализации](symbols-0960.md#sym-959327)

<a id="sym-959342"></a>

## Nanite::SetCorner

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 13 · function

```
uint32 Nanite::SetCorner(uint32 Triangle,uint32 LocalCorner)
```

AST · строки 13–16

```
15 Возвращает ( Triangle << 2 ) | LocalCorner
```

<a id="sym-959343"></a>

## Nanite::CornerToTriangle

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 18 · function

```
uint32 Nanite::CornerToTriangle(uint32 Corner)
```

AST · строки 18–21

```
20 Возвращает Corner >> 2
```

<a id="sym-959344"></a>

## Nanite::NextCorner

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 23 · function

```
uint32 Nanite::NextCorner(uint32 Corner)
```

AST · строки 23–30

```
25 Если ( ( Corner & 3 ) == 2 )
26   Обновляет Corner операцией &= с ~3
27 Иначе
28   Операция — Corner++
29 Возвращает Corner
```

<a id="sym-959345"></a>

## Nanite::PrevCorner

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 32 · function

```
uint32 Nanite::PrevCorner(uint32 Corner)
```

AST · строки 32–39

```
34 Если ( ( Corner & 3 ) == 0 )
35   Обновляет Corner операцией |= с 2
36 Иначе
37   Операция — Corner--
38 Возвращает Corner
```

<a id="sym-959346"></a>

## Nanite::CornerToIndex

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 41 · function

```
uint32 Nanite::CornerToIndex(uint32 Corner)
```

AST · строки 41–44

```
43 Возвращает ( Corner >> 2 ) * 3 + ( Corner & 3 )
```

<a id="sym-959347"></a>

## Nanite::BitFieldExtractI32

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 116 · function

```
int32 Nanite::BitFieldExtractI32(int32 Data,int32 NumBits,int32 StartBit)
```

AST · строки 116–119

```
118 Возвращает ( Data << ( 32 - StartBit - NumBits ) ) >> ( 32 - NumBits )
```

<a id="sym-959348"></a>

## Nanite::BitFieldExtractU32

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 121 · function

```
uint32 Nanite::BitFieldExtractU32(uint32 Data,int32 NumBits,int32 StartBit)
```

AST · строки 121–124

```
123 Возвращает ( Data << ( 32 - StartBit - NumBits ) ) >> ( 32 - NumBits )
```

<a id="sym-959349"></a>

## Nanite::ReadUnalignedDword

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 126 · function

```
uint32 Nanite::ReadUnalignedDword(const uint8 * SrcPtr,int32 BitOffset)
```

AST · строки 126–139

```
128 Если ( BitOffset < 0 )
131   Вызывает check( BitOffset > -8 )
132   Возвращает *(const uint32*)( SrcPtr ) << ( 8 - ( BitOffset & 7 ) )
134 Иначе
136   Объявляет — const uint32* DwordPtr = (const uint32*)( SrcPtr + ( BitOffset >> 3 ) );
137   Возвращает *DwordPtr >> ( BitOffset & 7 )
```

<a id="sym-959350"></a>

## Nanite::UnpackTriangleIndices

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 141 · function

```
void Nanite::UnpackTriangleIndices(const FStripDesc & StripDesc,const uint8 * StripIndexData,uint32 TriIndex,uint32 * OutIndices)
```

AST · строки 141–252

```
143 Объявляет — const uint32 DwordIndex = TriIndex >> 5;
144 Объявляет — const uint32 BitIndex = TriIndex & 31u;
147 Объявляет — const uint32 SMask = StripDesc.Bitmasks[ DwordIndex ][ 0 ];
148 Объявляет — const uint32 LMask = StripDesc.Bitmasks[ DwordIndex ][ 1 ];
149 Объявляет — const uint32 WMask = StripDesc.Bitmasks[ DwordIndex ][ 2 ];
150 Объявляет — const uint32 SLMask = SMask & LMask;
153 Объявляет — const uint32 HeadRefVertexMask = ( SLMask | ~SMask ) & WMask;
155 Объявляет — const uint32 PrevBitsMask = ( 1u << BitIndex ) - 1u;
156 Объявляет — const uint32 NumPrevRefVerticesBeforeDword = DwordIndex ? BitFieldExtractU32(StripDesc.NumPrevRefVerticesBeforeDwords, 10u, DwordIndex * 10u - 10u) : 0u;
157 Объявляет — const uint32 NumPrevNewVerticesBeforeDword = DwordIndex ? BitFieldExtractU32(StripDesc.NumPrevNewVerticesBeforeDwords, 10u, DwordIndex * 10u - 10u) : 0u;
159 Объявляет — int32 CurrentDwordNumPrevRefVertices = ( FMath::CountBits( SLMask & PrevBitsMask ) << 1 ) + FMath::CountBits( WMask & PrevBitsMask );
160 Объявляет — int32 CurrentDwordNumPrevNewVertices = ( FMath::CountBits( SMask & PrevBitsMask ) << 1 ) + BitIndex - CurrentDwordNumPrevRefVertices;
162 Объявляет — int32 NumPrevRefVertices = NumPrevRefVerticesBeforeDword + CurrentDwordNumPrevRefVertices;
163 Объявляет — int32 NumPrevNewVertices = NumPrevNewVerticesBeforeDword + CurrentDwordNumPrevNewVertices;
165 Объявляет — const int32 IsStart = BitFieldExtractI32( SMask, 1, BitIndex);
166 Объявляет — const int32 IsLeft = BitFieldExtractI32( LMask, 1, BitIndex );
167 Объявляет — const int32 IsRef = BitFieldExtractI32( WMask, 1, BitIndex );
169 Объявляет — const uint32 BaseVertex = NumPrevNewVertices - 1u;
171 Объявляет — uint32 IndexData = ReadUnalignedDword( StripIndexData, ( NumPrevRefVertices + ~IsStart ) * 5 );
173 Если ( IsStart )
175   Объявляет — const int32 MinusNumRefVertices = ( IsLeft << 1 ) + IsRef;
176   Объявляет — uint32 NextVertex = NumPrevNewVertices;
178   Если ( MinusNumRefVertices <= -1 )
178     Записывает в OutIndices[ 0 ] значение BaseVertex - ( IndexData & 31u )
178     Обновляет IndexData операцией >>= с 5
178   Иначе
178     Записывает в OutIndices[ 0 ] значение NextVertex++
179   Если ( MinusNumRefVertices <= -2 )
179     Записывает в OutIndices[ 1 ] значение BaseVertex - ( IndexData & 31u )
179     Обновляет IndexData операцией >>= с 5
179   Иначе
179     Записывает в OutIndices[ 1 ] значение NextVertex++
180   Если ( MinusNumRefVertices <= -3 )
180     Записывает в OutIndices[ 2 ] значение BaseVertex - ( IndexData & 31u )
180   Иначе
180     Записывает в OutIndices[ 2 ] значение NextVertex++
182 Иначе
185   Объявляет — const uint32 PrevBitIndex = BitIndex - 1u;
186   Объявляет — const int32 IsPrevStart = BitFieldExtractI32( SMask, 1, PrevBitIndex);
187   Объявляет — const int32 IsPrevHeadRef = BitFieldExtractI32( HeadRefVertexMask, 1, PrevBitIndex );
189   Объявляет — const int32 NumPrevNewVerticesInTriangle = IsPrevStart & ( 3u - ( (BitFieldExtractU32( /*SLMask*/ LMask, 1, PrevBitIndex) << 1 ) | BitFieldExtractU32( /*SMask &*/ WMask, 1, PrevBitIndex) ) );
192   Записывает в OutIndices[ 1 ] значение BaseVertex + ( IsPrevHeadRef & ( NumPrevNewVerticesInTriangle - ( IndexData & 31u ) ) )
194   Записывает в OutIndices[ 2 ] значение NumPrevNewVertices + ( IsRef & ( -1 - BitFieldExtractU32( IndexData, 5, 5 ) ) )
198   Объявляет — const uint32 SearchMask = SMask | ( LMask ^ IsLeft );
199   Объявляет — const uint32 FoundBitIndex = FMath::FloorLog2( SearchMask & PrevBitsMask );
200   Объявляет — const int32 IsFoundCaseS = BitFieldExtractI32( SMask, 1, FoundBitIndex );
202   Объявляет — const uint32 FoundPrevBitsMask = ( 1u << FoundBitIndex ) - 1u;
203   Объявляет — int32 FoundCurrentDwordNumPrevRefVertices = ( FMath::CountBits( SLMask & FoundPrevBitsMask ) << 1 ) + FMath::CountBits( WMask & FoundPrevBitsMask );
204   Объявляет — int32 FoundCurrentDwordNumPrevNewVertices = ( FMath::CountBits( SMask & FoundPrevBitsMask ) << 1 ) + FoundBitIndex - FoundCurrentDwordNumPrevRefVertices;
206   Объявляет — int32 FoundNumPrevNewVertices = NumPrevNewVerticesBeforeDword + FoundCurrentDwordNumPrevNewVertices;
207   Объявляет — int32 FoundNumPrevRefVertices = NumPrevRefVerticesBeforeDword + FoundCurrentDwordNumPrevRefVertices;
209   Объявляет — const uint32 FoundNumRefVertices = (BitFieldExtractU32( LMask, 1, FoundBitIndex ) << 1 ) + BitFieldExtractU32( WMask, 1, FoundBitIndex );
210   Объявляет — const uint32 IsBeforeFoundRefVertex = BitFieldExtractU32( HeadRefVertexMask, 1, FoundBitIndex - 1 );
213   Объявляет — const int32 ReadOffset = IsFoundCaseS ? IsLeft : 1;
214   Объявляет — const uint32 FoundIndexData = ReadUnalignedDword( StripIndexData, ( FoundNumPrevRefVertices - ReadOffset ) * 5 );
215   Объявляет — const uint32 FoundIndex = ( FoundNumPrevNewVertices - 1u ) - BitFieldExtractU32( FoundIndexData, 5, 0 );
217   Объявляет — bool bCondition = IsFoundCaseS ? ( (int32)FoundNumRefVertices >= 1 - IsLeft ) : (IsBeforeFoundRefVertex != 0u);
218   Объявляет — int32 FoundNewVertex = FoundNumPrevNewVertices + ( IsFoundCaseS ? ( IsLeft & ( FoundNumRefVertices == 0 ) ) : -1 );
219   Записывает в OutIndices[ 0 ] значение bCondition ? FoundIndex : FoundNewVertex
245   Если ( IsLeft )
248     Вызывает std::swap( OutIndices[ 1 ], OutIndices[ 2 ] )
250   Вызывает check(OutIndices[0] != OutIndices[1] && OutIndices[0] != OutIndices[2] && OutIndices[1] != OutIndices[2])
```

<a id="sym-959351"></a>

## Nanite::FStripifier::FContext::TriangleEnabled

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 270 · function

```
bool Nanite::FStripifier::FContext::TriangleEnabled(uint32 TriangleIndex) const
```

AST · строки 270–273

```
272 Возвращает ( TrianglesEnabled[ TriangleIndex >> 5 ] & ( 1u << ( TriangleIndex & 31u ) ) ) != 0u
```

<a id="sym-959352"></a>

## Nanite::FStripifier::BuildTables

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 287 · function

```
void Nanite::FStripifier::BuildTables(const FCluster & Cluster)
```

AST · строки 287–353

```
289 Операция — struct FEdgeNode { uint16 Corner; // (Triangle << 2) | LocalCorner uint16 NextNode; }
295 Объявляет — FEdgeNode EdgeNodes[NANITE_MAX_CLUSTER_INDICES ];
296 Объявляет — uint16 EdgeNodeHeads[NANITE_MAX_CLUSTER_INDICES * NANITE_MAX_CLUSTER_INDICES ];
297 Вызывает FMemory::Memset( EdgeNodeHeads, INVALID_NODE_MEMSET )
299 Вызывает FMemory::Memset( VertexToTriangleMasks, 0 )
301 Объявляет — uint32 NumTriangles = Cluster.NumTris;
302 Объявляет — uint32 NumVertices = Cluster.Verts.Num();
305 Цикл — for( uint32 i = 0; i < NumTriangles; i++ )
307   Объявляет — uint32 i0 = Cluster.Indexes[ i * 3 + 0 ];
308   Объявляет — uint32 i1 = Cluster.Indexes[ i * 3 + 1 ];
309   Объявляет — uint32 i2 = Cluster.Indexes[ i * 3 + 2 ];
310   Вызывает check( i0 != i1 && i1 != i2 && i2 != i0 )
311   Вызывает check( i0 < NumVertices && i1 < NumVertices && i2 < NumVertices )
313   Обновляет VertexToTriangleMasks[ i0 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
314   Обновляет VertexToTriangleMasks[ i1 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
315   Обновляет VertexToTriangleMasks[ i2 ][ i >> 5 ] операцией |= с 1 << ( i & 31 )
317   Объявляет — FVector3f ScaledCenter = Cluster.Verts.GetPosition( i0 ) + Cluster.Verts.GetPosition( i1 ) + Cluster.Verts.GetPosition( i2 );
318   Записывает в TrianglePriorities[ i ] значение ScaledCenter.X
320   Объявляет — FEdgeNode& Node0 = EdgeNodes[ i * 3 + 0 ];
321   Записывает в Node0.Corner значение (uint16)SetCorner( i, 0 )
322   Записывает в Node0.NextNode значение EdgeNodeHeads[ i1 * NANITE_MAX_CLUSTER_INDICES + i2 ]
323   Записывает в EdgeNodeHeads[ i1 * NANITE_MAX_CLUSTER_INDICES + i2 ] значение uint16(i * 3 + 0)
325   Объявляет — FEdgeNode& Node1 = EdgeNodes[ i * 3 + 1 ];
326   Записывает в Node1.Corner значение (uint16)SetCorner( i, 1 )
327   Записывает в Node1.NextNode значение EdgeNodeHeads[ i2 * NANITE_MAX_CLUSTER_INDICES + i0 ]
328   Записывает в EdgeNodeHeads[ i2 * NANITE_MAX_CLUSTER_INDICES + i0 ] значение uint16(i * 3 + 1)
330   Объявляет — FEdgeNode& Node2 = EdgeNodes[ i * 3 + 2 ];
331   Записывает в Node2.Corner значение (uint16)SetCorner( i, 2 )
332   Записывает в Node2.NextNode значение EdgeNodeHeads[ i0 * NANITE_MAX_CLUSTER_INDICES + i1 ]
333   Записывает в EdgeNodeHeads[ i0 * NANITE_MAX_CLUSTER_INDICES + i1 ] значение uint16(i * 3 + 2)
337 Цикл — for( uint32 i = 0; i < NumTriangles; i++ )
339   Объявляет — uint32 i0 = Cluster.Indexes[ i * 3 + 0 ];
340   Объявляет — uint32 i1 = Cluster.Indexes[ i * 3 + 1 ];
341   Объявляет — uint32 i2 = Cluster.Indexes[ i * 3 + 2 ];
343   Объявляет — uint16& Node0 = EdgeNodeHeads[ i2 * NANITE_MAX_CLUSTER_INDICES + i1 ];
344   Объявляет — uint16& Node1 = EdgeNodeHeads[ i0 * NANITE_MAX_CLUSTER_INDICES + i2 ];
345   Объявляет — uint16& Node2 = EdgeNodeHeads[ i1 * NANITE_MAX_CLUSTER_INDICES + i0 ];
346   Если ( Node0 != INVALID_NODE )
346     Записывает в OppositeCorner[ i * 3 + 0 ] значение EdgeNodes[ Node0 ].Corner
346     Записывает в Node0 значение EdgeNodes[ Node0 ].NextNode
347   Иначе
347     Записывает в OppositeCorner[ i * 3 + 0 ] значение INVALID_CORNER
348   Если ( Node1 != INVALID_NODE )
348     Записывает в OppositeCorner[ i * 3 + 1 ] значение EdgeNodes[ Node1 ].Corner
348     Записывает в Node1 значение EdgeNodes[ Node1 ].NextNode
349   Иначе
349     Записывает в OppositeCorner[ i * 3 + 1 ] значение INVALID_CORNER
350   Если ( Node2 != INVALID_NODE )
350     Записывает в OppositeCorner[ i * 3 + 2 ] значение EdgeNodes[ Node2 ].Corner
350     Записывает в Node2 значение EdgeNodes[ Node2 ].NextNode
351   Иначе
351     Записывает в OppositeCorner[ i * 3 + 2 ] значение INVALID_CORNER
```

<a id="sym-959353"></a>

## Nanite::FStripifier::ConstrainAndStripifyCluster

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 356 · function

```
void Nanite::FStripifier::ConstrainAndStripifyCluster(FCluster & Cluster)
```

AST · строки 356–726

```
358 Объявляет — const FStripifyWeights& Weights = DefaultStripifyWeights;
359 Объявляет — uint32 NumOldTriangles = Cluster.NumTris;
360 Объявляет — uint32 NumOldVertices = Cluster.Verts.Num();
362 Вызывает BuildTables( Cluster )
364 Объявляет — uint32 NumStrips = 0;
366 Объявляет — FContext Context = {};
367 Вызывает FMemory::Memset( Context.OldToNewVertex, -1 )
369 Объявляет — auto NewScoreVertex = [ &Weights ] ( const FContext& Context, uint32 OldVertex, bool bStart, bool bHasOpposite, bool bHasLeft, bool bHasRight ) { uint16 NewIndex = Context.OldToNewVertex[ OldVertex ]; int32 CacheScore = 0; if( NewIndex != INVALID_INDEX ) { uint32 CachePosition = ( Context.NumVertices - 1 ) - NewIndex; if( CachePosition < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) CacheScore = Weights.Weights[ bStart ][ bHasOpposite ][ bHasLeft ][ bHasRight ][ CachePosition ]; } return CacheScore; };
384 Объявляет — auto NewScoreTriangle = [ &Cluster, &NewScoreVertex ] ( const FContext& Context, uint32 TriangleIndex, bool bStart, bool bHasOpposite, bool bHasLeft, bool bHasRight ) { const uint32 OldIndex0 = Cluster.Indexes[ TriangleIndex * 3 + 0 ]; const uint32 OldIndex1 = Cluster.Indexes[ TriangleIndex * 3 + 1 ]; const uint32 OldIndex2 = Cluster.Indexes[ TriangleIndex * 3 + 2 ]; return NewScoreVertex( Context, OldIndex0, bStart, bHasOpposite, bHasLeft, bHasRight ) + NewScoreVertex( Context, OldIndex1, bStart, bHasOpposite, bHasLeft, bHasRight ) + NewScoreVertex( Context, OldIndex2, bStart, bHasOpposite, bHasLeft, bHasRight ); };
395 Объявляет — auto VisitTriangle = [ this, &Cluster ] ( FContext& Context, uint32 TriangleCorner, bool bStart, bool bRight) { const uint32 OldIndex0 = Cluster.Indexes[ CornerToIndex( NextCorner( TriangleCorner ) ) ]; const uint32 OldIndex1 = Cluster.Indexes[ CornerToIndex( PrevCorner( TriangleCorner ) ) ]; const uint32 OldIndex2 = Cluster.Indexes[ CornerToIndex( TriangleCorner ) ]; // Mark incident triangles for( uint32 i = 0; i < MAX_CLUSTER_TRIANGLES_IN_DWORDS; i++ ) { Context.TrianglesTouched[ i ] |= VertexToTriangleMasks[ OldIndex0 ][ i ] | VertexToTriangleMasks[ OldIndex1 ][ i ] | VertexToTriangleMasks[ OldIndex2 ][ i ]; } uint16& NewIndex0 = Context.OldToNewVertex[ OldIndex0 ]; uint16& NewIndex1 = Context.OldToNewVertex[ OldIndex1 ]; uint16& NewIndex2 = Context.OldToNewVertex[ OldIndex2 ]; uint32 OrgIndex0 = NewIndex0; uint32 OrgIndex1 = NewIndex1; uint32 OrgIndex2 = NewIndex2; uint32 NextVertexIndex = Context.NumVertices + ( NewIndex0 == INVALID_INDEX ) + ( NewIndex1 == INVALID_INDEX ) + ( NewIndex2 == INVALID_INDEX ); while(true) { if( NewIndex0 != INVALID_INDEX && NextVertexIndex - NewIndex0 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) { NewIndex0 = INVALID_INDEX; NextVertexIndex++; continue; } if( NewIndex1 != INVALID_INDEX && NextVertexIndex - NewIndex1 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) { NewIndex1 = INVALID_INDEX; NextVertexIndex++; continue; } if( NewIndex2 != INVALID_INDEX && NextVertexIndex - NewIndex2 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) { NewIndex2 = INVALID_INDEX; NextVertexIndex++; continue; } break; } uint32 NewTriangleIndex = Context.NumTriangles; uint32 NumNewVertices = ( NewIndex0 == INVALID_INDEX ) + ( NewIndex1 == INVALID_INDEX ) + ( NewIndex2 == INVALID_INDEX ); if( bStart ) { check( ( NewIndex2 == INVALID_INDEX ) >= ( NewIndex1 == INVALID_INDEX ) ); check( ( NewIndex1 == INVALID_INDEX ) >= ( NewIndex0 == INVALID_INDEX ) ); uint32 NumWrittenIndices = 3u - NumNewVertices; uint32 LowBit = NumWrittenIndices & 1u; uint32 HighBit = (NumWrittenIndices >> 1) & 1u; Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 0 ] |= ( 1u << ( NewTriangleIndex & 31u ) ); Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 1 ] |= ( HighBit << ( NewTriangleIndex & 31u ) ); Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 2 ] |= ( LowBit << ( NewTriangleIndex & 31u ) ); } else { check( NewIndex0 != INVALID_INDEX ); check( NewIndex1 != INVALID_INDEX ); if( !bRight ) { Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 1 ] |= ( 1u << ( NewTriangleIndex & 31u ) ); } if(NewIndex2 != INVALID_INDEX) { Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 2 ] |= ( 1u << ( NewTriangleIndex & 31u ) ); } } if( NewIndex0 == INVALID_INDEX ) { NewIndex0 = uint16(Context.NumVertices++); Context.NewToOldVertex[ NewIndex0 ] = uint16(OldIndex0); } if( NewIndex1 == INVALID_INDEX ) { NewIndex1 = uint16(Context.NumVertices++); Context.NewToOldVertex[ NewIndex1 ] = uint16(OldIndex1); } if( NewIndex2 == INVALID_INDEX ) { NewIndex2 = uint16(Context.NumVertices++); Context.NewToOldVertex[ NewIndex2 ] = uint16(OldIndex2); } // Output triangle Context.NumTriangles++; // Disable selected triangle const uint32 OldTriangleIndex = CornerToTriangle( TriangleCorner ); Context.TrianglesEnabled[ OldTriangleIndex >> 5 ] &= ~( 1u << ( OldTriangleIndex & 31u ) ); return NumNewVertices; };
468 Вызывает Cluster.StripIndexData.Empty()
469 Объявляет — FBitWriter BitWriter( Cluster.StripIndexData );
470 Объявляет — FStripDesc& StripDesc = Cluster.StripDesc;
471 Вызывает FMemory::Memset(StripDesc, 0)
472 Объявляет — uint32 NumNewVerticesInDword[ 4 ] = {};
473 Объявляет — uint32 NumRefVerticesInDword[ 4 ] = {};
475 Объявляет — uint32 RangeStart = 0;
476 Перебор — for( const FMaterialRange& MaterialRange : Cluster.MaterialRanges )
478   Вызывает check( RangeStart == MaterialRange.RangeStart )
479   Объявляет — uint32 RangeLength = MaterialRange.RangeLength;
482   Цикл — for( uint32 i = 0; i < MAX_CLUSTER_TRIANGLES_IN_DWORDS; i++ )
484     Объявляет — int32 RangeStartRelativeToDword = (int32)RangeStart - (int32)i * 32;
485     Объявляет — int32 BitStart = FMath::Max( RangeStartRelativeToDword, 0 );
486     Объявляет — int32 BitEnd = FMath::Max( RangeStartRelativeToDword + (int32)RangeLength, 0 );
487     Объявляет — uint32 StartMask = BitStart < 32 ? ( ( 1u << BitStart ) - 1u ) : 0xFFFFFFFFu;
488     Объявляет — uint32 EndMask = BitEnd < 32 ? ( ( 1u << BitEnd ) - 1u ) : 0xFFFFFFFFu;
489     Обновляет Context.TrianglesEnabled[ i ] операцией |= с StartMask ^ EndMask
493   Цикл с условием — while( true )
496     Объявляет — uint32 StartCorner = INVALID_CORNER;
497     Объявляет — int32 BestScore = -1;
498     Объявляет — float BestPriority = INT_MIN;
500     Цикл — for( uint32 TriangleDwordIndex = 0; TriangleDwordIndex < MAX_CLUSTER_TRIANGLES_IN_DWORDS; TriangleDwordIndex++ )
502       Объявляет — uint32 CandidateMask = Context.TrianglesEnabled[ TriangleDwordIndex ];
503       Цикл с условием — while( CandidateMask )
505         Объявляет — uint32 TriangleIndex = ( TriangleDwordIndex << 5 ) + FMath::CountTrailingZeros( CandidateMask );
506         Обновляет CandidateMask операцией &= с CandidateMask - 1u
508         Цикл — for( uint32 Corner = 0; Corner < 3; Corner++ )
510           Объявляет — uint32 TriangleCorner = SetCorner( TriangleIndex, Corner );
514           Объявляет — uint32 OldIndex0 = Cluster.Indexes[ CornerToIndex( NextCorner( TriangleCorner ) ) ];
515           Объявляет — uint32 OldIndex1 = Cluster.Indexes[ CornerToIndex( PrevCorner( TriangleCorner ) ) ];
516           Объявляет — uint32 OldIndex2 = Cluster.Indexes[ CornerToIndex( TriangleCorner ) ];
518           Объявляет — uint32 NewIndex0 = Context.OldToNewVertex[ OldIndex0 ];
519           Объявляет — uint32 NewIndex1 = Context.OldToNewVertex[ OldIndex1 ];
520           Объявляет — uint32 NewIndex2 = Context.OldToNewVertex[ OldIndex2 ];
521           Объявляет — uint32 NumVerts = Context.NumVertices + ( NewIndex0 == INVALID_INDEX ) + ( NewIndex1 == INVALID_INDEX ) + ( NewIndex2 == INVALID_INDEX );
522           Цикл с условием — while(true)
524             Если ( NewIndex0 != INVALID_INDEX && NumVerts - NewIndex0 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
524               Записывает в NewIndex0 значение INVALID_INDEX
524               Операция — NumVerts++
524               Переходит к следующей итерации — continue;
525             Если ( NewIndex1 != INVALID_INDEX && NumVerts - NewIndex1 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
525               Записывает в NewIndex1 значение INVALID_INDEX
525               Операция — NumVerts++
525               Переходит к следующей итерации — continue;
526             Если ( NewIndex2 != INVALID_INDEX && NumVerts - NewIndex2 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
526               Записывает в NewIndex2 значение INVALID_INDEX
526               Операция — NumVerts++
526               Переходит к следующей итерации — continue;
527             Выходит из ближайшего цикла или switch — break;
530           Объявляет — uint32 Mask = ( NewIndex0 == INVALID_INDEX ? 1u : 0u ) | ( NewIndex1 == INVALID_INDEX ? 2u : 0u ) | ( NewIndex2 == INVALID_INDEX ? 4u : 0u );
532           Если ( Mask != 0u && Mask != 4u && Mask != 6u && Mask != 7u )
534             Переходит к следующей итерации — continue;
538           Объявляет — uint32 Opposite = OppositeCorner[ CornerToIndex( TriangleCorner ) ];
539           Объявляет — uint32 LeftCorner = OppositeCorner[ CornerToIndex( NextCorner( TriangleCorner ) ) ];
540           Объявляет — uint32 RightCorner = OppositeCorner[ CornerToIndex( PrevCorner( TriangleCorner ) ) ];
542           Объявляет — bool bHasOpposite = Opposite != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( Opposite ) );
543           Объявляет — bool bHasLeft = LeftCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( LeftCorner ) );
544           Объявляет — bool bHasRight = RightCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( RightCorner ) );
546           Объявляет — int32 Score = NewScoreTriangle( Context, TriangleIndex, true, bHasOpposite, bHasLeft, bHasRight );
547           Если ( Score > BestScore )
549             Записывает в StartCorner значение TriangleCorner
550             Записывает в BestScore значение Score
552           Иначе
552             Если ( Score == BestScore )
554               Объявляет — float Priority = TrianglePriorities[ TriangleIndex ];
555               Если ( Priority > BestPriority )
557                 Записывает в StartCorner значение TriangleCorner
558                 Записывает в BestScore значение Score
559                 Записывает в BestPriority значение Priority
566     Если ( StartCorner == INVALID_CORNER )
567       Выходит из ближайшего цикла или switch — break;
570     Объявляет — uint32 StripLength = 1;
573     Объявляет — uint32 TriangleDword = Context.NumTriangles >> 5;
574     Объявляет — uint32 BaseVertex = Context.NumVertices - 1;
575     Объявляет — uint32 NumNewVertices = VisitTriangle( Context, StartCorner, true, false );
577     Если ( NumNewVertices < 3 )
579       Объявляет — uint32 Index = Context.OldToNewVertex[ Cluster.Indexes[ CornerToIndex( NextCorner( StartCorner ) ) ] ];
580       Вызывает BitWriter.PutBits( BaseVertex - Index, 5 )
582     Если ( NumNewVertices < 2 )
584       Объявляет — uint32 Index = Context.OldToNewVertex[ Cluster.Indexes[ CornerToIndex( PrevCorner( StartCorner ) ) ] ];
585       Вызывает BitWriter.PutBits( BaseVertex - Index, 5 )
587     Если ( NumNewVertices < 1 )
589       Объявляет — uint32 Index = Context.OldToNewVertex[ Cluster.Indexes[ CornerToIndex( StartCorner ) ] ];
590       Вызывает BitWriter.PutBits( BaseVertex - Index, 5 )
592     Обновляет NumNewVerticesInDword[ TriangleDword ] операцией += с NumNewVertices
593     Обновляет NumRefVerticesInDword[ TriangleDword ] операцией += с 3u - NumNewVertices
597     Объявляет — uint32 CurrentCorner = StartCorner;
598     Цикл с условием — while( true )
600       Если ( ( Context.NumTriangles & 31u ) == 0u )
601         Выходит из ближайшего цикла или switch — break;
603       Объявляет — uint32 LeftCorner = OppositeCorner[ CornerToIndex( NextCorner( CurrentCorner ) ) ];
604       Объявляет — uint32 RightCorner = OppositeCorner[ CornerToIndex( PrevCorner( CurrentCorner ) ) ];
605       Записывает в CurrentCorner значение INVALID_CORNER
607       Объявляет — int32 LeftScore = INT_MIN;
608       Если ( LeftCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( LeftCorner ) ) )
610         Объявляет — uint32 LeftLeftCorner = OppositeCorner[ CornerToIndex( NextCorner( LeftCorner ) ) ];
611         Объявляет — uint32 LeftRightCorner = OppositeCorner[ CornerToIndex( PrevCorner( LeftCorner ) ) ];
612         Объявляет — bool bLeftLeftCorner = LeftLeftCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( LeftLeftCorner ) );
613         Объявляет — bool bLeftRightCorner = LeftRightCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( LeftRightCorner ) );
615         Записывает в LeftScore значение NewScoreTriangle( Context, CornerToTriangle( LeftCorner ), false, true, bLeftLeftCorner, bLeftRightCorner )
616         Записывает в CurrentCorner значение LeftCorner
619       Объявляет — bool bIsRight = false;
620       Если ( RightCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( RightCorner ) ) )
622         Объявляет — uint32 RightLeftCorner = OppositeCorner[ CornerToIndex( NextCorner( RightCorner ) ) ];
623         Объявляет — uint32 RightRightCorner = OppositeCorner[ CornerToIndex( PrevCorner( RightCorner ) ) ];
624         Объявляет — bool bRightLeftCorner = RightLeftCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( RightLeftCorner ) );
625         Объявляет — bool bRightRightCorner = RightRightCorner != INVALID_CORNER && Context.TriangleEnabled( CornerToTriangle( RightRightCorner ) );
627         Объявляет — int32 Score = NewScoreTriangle( Context, CornerToTriangle( RightCorner ), false, false, bRightLeftCorner, bRightRightCorner );
628         Если ( Score > LeftScore )
630           Записывает в CurrentCorner значение RightCorner
631           Записывает в bIsRight значение true
635       Если ( CurrentCorner == INVALID_CORNER )
636         Выходит из ближайшего цикла или switch — break;
639       Объявляет — const uint32 OldIndex0 = Cluster.Indexes[ CornerToIndex( NextCorner( CurrentCorner ) ) ];
640       Объявляет — const uint32 OldIndex1 = Cluster.Indexes[ CornerToIndex( PrevCorner( CurrentCorner ) ) ];
641       Объявляет — const uint32 OldIndex2 = Cluster.Indexes[ CornerToIndex( CurrentCorner ) ];
643       Объявляет — const uint32 NewIndex0 = Context.OldToNewVertex[ OldIndex0 ];
644       Объявляет — const uint32 NewIndex1 = Context.OldToNewVertex[ OldIndex1 ];
645       Объявляет — const uint32 NewIndex2 = Context.OldToNewVertex[ OldIndex2 ];
647       Вызывает check( NewIndex0 != INVALID_INDEX )
648       Вызывает check( NewIndex1 != INVALID_INDEX )
649       Объявляет — const uint32 NextNumVertices = Context.NumVertices + ( ( NewIndex2 == INVALID_INDEX || Context.NumVertices - NewIndex2 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE ) ? 1u : 0u );
651       Если ( NextNumVertices - NewIndex0 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE || NextNumVertices - NewIndex1 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
653         Выходит из ближайшего цикла или switch — break;
657       Объявляет — uint32 TriangleDword = Context.NumTriangles >> 5;
658       Объявляет — uint32 BaseVertex = Context.NumVertices - 1;
659       Объявляет — uint32 NumNewVertices = VisitTriangle( Context, CurrentCorner, false, bIsRight );
660       Вызывает check(NumNewVertices <= 1u)
661       Если ( NumNewVertices == 0 )
663         Объявляет — uint32 Index = Context.OldToNewVertex[ Cluster.Indexes[ CornerToIndex( CurrentCorner ) ] ];
664         Вызывает BitWriter.PutBits( BaseVertex - Index, 5 )
666       Обновляет NumNewVerticesInDword[ TriangleDword ] операцией += с NumNewVertices
667       Обновляет NumRefVerticesInDword[ TriangleDword ] операцией += с 1u - NumNewVertices
670       Операция — StripLength++
673   Обновляет RangeStart операцией += с RangeLength
676 Вызывает BitWriter.Flush(sizeof(uint32))
679 Объявляет — const uint32 NumNewVertices = Context.NumVertices;
681 Объявляет — FVertexArray OldVertices( Cluster.Verts.Format );
682 Вызывает Swap( OldVertices, Cluster.Verts )
684 Вызывает Cluster.Verts.Reserve( NumNewVertices )
685 Цикл — for( uint32 i = 0; i < NumNewVertices; i++ )
687   Вызывает Cluster.Verts.Add( &OldVertices.GetPosition( Context.NewToOldVertex[i] ) )
690 Вызывает check( Context.NumTriangles == NumOldTriangles )
692 Объявляет — uint32 NumPrevNewVerticesBeforeDwords1 = NumNewVerticesInDword[ 0 ];
693 Объявляет — uint32 NumPrevNewVerticesBeforeDwords2 = NumNewVerticesInDword[ 1 ] + NumPrevNewVerticesBeforeDwords1;
694 Объявляет — uint32 NumPrevNewVerticesBeforeDwords3 = NumNewVerticesInDword[ 2 ] + NumPrevNewVerticesBeforeDwords2;
695 Вызывает check(NumPrevNewVerticesBeforeDwords1 < 1024 && NumPrevNewVerticesBeforeDwords2 < 1024 && NumPrevNewVerticesBeforeDwords3 < 1024)
696 Записывает в StripDesc.NumPrevNewVerticesBeforeDwords значение ( NumPrevNewVerticesBeforeDwords3 << 20 ) | ( NumPrevNewVerticesBeforeDwords2 << 10 ) | NumPrevNewVerticesBeforeDwords1
698 Объявляет — uint32 NumPrevRefVerticesBeforeDwords1 = NumRefVerticesInDword[0];
699 Объявляет — uint32 NumPrevRefVerticesBeforeDwords2 = NumRefVerticesInDword[1] + NumPrevRefVerticesBeforeDwords1;
700 Объявляет — uint32 NumPrevRefVerticesBeforeDwords3 = NumRefVerticesInDword[2] + NumPrevRefVerticesBeforeDwords2;
701 Вызывает check( NumPrevRefVerticesBeforeDwords1 < 1024 && NumPrevRefVerticesBeforeDwords2 < 1024 && NumPrevRefVerticesBeforeDwords3 < 1024)
702 Записывает в StripDesc.NumPrevRefVerticesBeforeDwords значение (NumPrevRefVerticesBeforeDwords3 << 20) | (NumPrevRefVerticesBeforeDwords2 << 10) | NumPrevRefVerticesBeforeDwords1
704 Операция — static_assert(sizeof(StripDesc.Bitmasks) == sizeof(Context.StripBitmasks), "");
705 Вызывает FMemory::Memcpy( StripDesc.Bitmasks, Context.StripBitmasks, sizeof(StripDesc.Bitmasks) )
707 Объявляет — const uint32 PaddedSize = Cluster.StripIndexData.Num() + 5;
708 Объявляет — TArray<uint8> PaddedStripIndexData;
709 Вызывает PaddedStripIndexData.Reserve( PaddedSize )
711 Вызывает PaddedStripIndexData.Add( 0 )
712 Вызывает PaddedStripIndexData.Append( Cluster.StripIndexData )
719 Вызывает PaddedStripIndexData.SetNumZeroed( PaddedSize )
722 Цикл — for( uint32 i = 0; i < NumOldTriangles; i++ )
724   Вызывает UnpackTriangleIndices( StripDesc, (const uint8*)(PaddedStripIndexData.GetData() + 1), i, &Cluster.Indexes[ i * 3 ] )
```

<a id="sym-959354"></a>

## Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 370 · function

```
Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50102( const FContext& Context, uint32 OldVertex, bool bStart, bool bHasOpposite, bool bHasLeft, bool bHasRight )
```

Лямбда AST · строки 370–382

```
369 Захват лямбды — [ &Weights ]
371 Объявляет — uint16 NewIndex = Context.OldToNewVertex[ OldVertex ];
373 Объявляет — int32 CacheScore = 0;
374 Если ( NewIndex != INVALID_INDEX )
376   Объявляет — uint32 CachePosition = ( Context.NumVertices - 1 ) - NewIndex;
377   Если ( CachePosition < NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
378     Записывает в CacheScore значение Weights.Weights[ bStart ][ bHasOpposite ][ bHasLeft ][ bHasRight ][ CachePosition ]
381 Возвращает CacheScore
```

<a id="sym-959355"></a>

## Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 385 · function

```
Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50202( const FContext& Context, uint32 TriangleIndex, bool bStart, bool bHasOpposite, bool bHasLeft, bool bHasRight )
```

Лямбда AST · строки 385–393

```
384 Захват лямбды — [ &Cluster, &NewScoreVertex ]
386 Объявляет — const uint32 OldIndex0 = Cluster.Indexes[ TriangleIndex * 3 + 0 ];
387 Объявляет — const uint32 OldIndex1 = Cluster.Indexes[ TriangleIndex * 3 + 1 ];
388 Объявляет — const uint32 OldIndex2 = Cluster.Indexes[ TriangleIndex * 3 + 2 ];
390 Возвращает NewScoreVertex( Context, OldIndex0, bStart, bHasOpposite, bHasLeft, bHasRight ) + NewScoreVertex( Context, OldIndex1, bStart, bHasOpposite, bHasLeft, bHasRight ) + NewScoreVertex( Context, OldIndex2, bStart, bHasOpposite, bHasLeft, bHasRight )
```

<a id="sym-959356"></a>

## Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50302

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 396 · function

```
Nanite::FStripifier::ConstrainAndStripifyCluster::__anon5cec7ef50302( FContext& Context, uint32 TriangleCorner, bool bStart, bool bRight)
```

Лямбда AST · строки 396–466

```
395 Захват лямбды — [ this, &Cluster ]
397 Объявляет — const uint32 OldIndex0 = Cluster.Indexes[ CornerToIndex( NextCorner( TriangleCorner ) ) ];
398 Объявляет — const uint32 OldIndex1 = Cluster.Indexes[ CornerToIndex( PrevCorner( TriangleCorner ) ) ];
399 Объявляет — const uint32 OldIndex2 = Cluster.Indexes[ CornerToIndex( TriangleCorner ) ];
402 Цикл — for( uint32 i = 0; i < MAX_CLUSTER_TRIANGLES_IN_DWORDS; i++ )
404   Обновляет Context.TrianglesTouched[ i ] операцией |= с VertexToTriangleMasks[ OldIndex0 ][ i ] | VertexToTriangleMasks[ OldIndex1 ][ i ] | VertexToTriangleMasks[ OldIndex2 ][ i ]
407 Объявляет — uint16& NewIndex0 = Context.OldToNewVertex[ OldIndex0 ];
408 Объявляет — uint16& NewIndex1 = Context.OldToNewVertex[ OldIndex1 ];
409 Объявляет — uint16& NewIndex2 = Context.OldToNewVertex[ OldIndex2 ];
411 Объявляет — uint32 OrgIndex0 = NewIndex0;
412 Объявляет — uint32 OrgIndex1 = NewIndex1;
413 Объявляет — uint32 OrgIndex2 = NewIndex2;
415 Объявляет — uint32 NextVertexIndex = Context.NumVertices + ( NewIndex0 == INVALID_INDEX ) + ( NewIndex1 == INVALID_INDEX ) + ( NewIndex2 == INVALID_INDEX );
416 Цикл с условием — while(true)
418   Если ( NewIndex0 != INVALID_INDEX && NextVertexIndex - NewIndex0 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
418     Записывает в NewIndex0 значение INVALID_INDEX
418     Операция — NextVertexIndex++
418     Переходит к следующей итерации — continue;
419   Если ( NewIndex1 != INVALID_INDEX && NextVertexIndex - NewIndex1 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
419     Записывает в NewIndex1 значение INVALID_INDEX
419     Операция — NextVertexIndex++
419     Переходит к следующей итерации — continue;
420   Если ( NewIndex2 != INVALID_INDEX && NextVertexIndex - NewIndex2 >= NANITE_CONSTRAINED_CLUSTER_CACHE_SIZE )
420     Записывает в NewIndex2 значение INVALID_INDEX
420     Операция — NextVertexIndex++
420     Переходит к следующей итерации — continue;
421   Выходит из ближайшего цикла или switch — break;
424 Объявляет — uint32 NewTriangleIndex = Context.NumTriangles;
425 Объявляет — uint32 NumNewVertices = ( NewIndex0 == INVALID_INDEX ) + ( NewIndex1 == INVALID_INDEX ) + ( NewIndex2 == INVALID_INDEX );
426 Если ( bStart )
428   Вызывает check( ( NewIndex2 == INVALID_INDEX ) >= ( NewIndex1 == INVALID_INDEX ) )
429   Вызывает check( ( NewIndex1 == INVALID_INDEX ) >= ( NewIndex0 == INVALID_INDEX ) )
432   Объявляет — uint32 NumWrittenIndices = 3u - NumNewVertices;
433   Объявляет — uint32 LowBit = NumWrittenIndices & 1u;
434   Объявляет — uint32 HighBit = (NumWrittenIndices >> 1) & 1u;
436   Обновляет Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 0 ] операцией |= с ( 1u << ( NewTriangleIndex & 31u ) )
437   Обновляет Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 1 ] операцией |= с ( HighBit << ( NewTriangleIndex & 31u ) )
438   Обновляет Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 2 ] операцией |= с ( LowBit << ( NewTriangleIndex & 31u ) )
440 Иначе
442   Вызывает check( NewIndex0 != INVALID_INDEX )
443   Вызывает check( NewIndex1 != INVALID_INDEX )
444   Если ( !bRight )
446     Обновляет Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 1 ] операцией |= с ( 1u << ( NewTriangleIndex & 31u ) )
449   Если (NewIndex2 != INVALID_INDEX)
451     Обновляет Context.StripBitmasks[ NewTriangleIndex >> 5 ][ 2 ] операцией |= с ( 1u << ( NewTriangleIndex & 31u ) )
455 Если ( NewIndex0 == INVALID_INDEX )
455   Записывает в NewIndex0 значение uint16(Context.NumVertices++)
455   Записывает в Context.NewToOldVertex[ NewIndex0 ] значение uint16(OldIndex0)
456 Если ( NewIndex1 == INVALID_INDEX )
456   Записывает в NewIndex1 значение uint16(Context.NumVertices++)
456   Записывает в Context.NewToOldVertex[ NewIndex1 ] значение uint16(OldIndex1)
457 Если ( NewIndex2 == INVALID_INDEX )
457   Записывает в NewIndex2 значение uint16(Context.NumVertices++)
457   Записывает в Context.NewToOldVertex[ NewIndex2 ] значение uint16(OldIndex2)
460 Операция — Context.NumTriangles++
463 Объявляет — const uint32 OldTriangleIndex = CornerToTriangle( TriangleCorner );
464 Обновляет Context.TrianglesEnabled[ OldTriangleIndex >> 5 ] операцией &= с ~( 1u << ( OldTriangleIndex & 31u ) )
465 Возвращает NumNewVertices
```

<a id="sym-959357"></a>

## Nanite::ConstrainAndStripifyCluster

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.cpp, строка 729 · function

```
void Nanite::ConstrainAndStripifyCluster(FCluster & Cluster)
```

AST · строки 729–733

```
731 Объявляет — FStripifier Stripifier;
732 Вызывает Stripifier.ConstrainAndStripifyCluster(Cluster)
```

<a id="sym-959358"></a>

## Nanite::ConstrainAndStripifyCluster

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeTriStrip.h, строка 12 · prototype

```
void Nanite::ConstrainAndStripifyCluster(FCluster & Cluster)
```

[Разбор связанной реализации](symbols-0960.md#sym-959357)

<a id="sym-959359"></a>

## Nanite::CalcVertReuseBatchInfoSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 14 · function

```
uint32 Nanite::CalcVertReuseBatchInfoSize(const TArrayView<const FMaterialRange> & MaterialRanges)
```

AST · строки 14–34

```
16 Объявляет — constexpr int32 NumBatchCountBits = 4;
17 Объявляет — constexpr int32 NumTriCountBits = 5;
18 Объявляет — constexpr int32 WorstCaseFullBatchTriCount = 10;
20 Объявляет — int32 TotalNumBatches = 0;
21 Объявляет — int32 NumBitsNeeded = 0;
23 Перебор — for (const FMaterialRange& MaterialRange : MaterialRanges)
25   Объявляет — const int32 NumBatches = MaterialRange.BatchTriCounts.Num();
26   Вызывает check(NumBatches > 0 && NumBatches < (1 << NumBatchCountBits))
27   Обновляет TotalNumBatches операцией += с NumBatches
28   Обновляет NumBitsNeeded операцией += с NumBatchCountBits + NumBatches * NumTriCountBits
30 Обновляет NumBitsNeeded операцией += с FMath::Max(NumBatchCountBits * (3 - MaterialRanges.Num()), 0)
31 Вызывает check(TotalNumBatches < FMath::DivideAndRoundUp(NANITE_MAX_CLUSTER_TRIANGLES, WorstCaseFullBatchTriCount) + MaterialRanges.Num() - 1)
33 Возвращает FMath::DivideAndRoundUp(NumBitsNeeded, 32)
```

<a id="sym-959360"></a>

## Nanite::PackVertReuseBatchInfo

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 36 · function

```
void Nanite::PackVertReuseBatchInfo(const TArrayView<const FMaterialRange> & MaterialRanges,TArray<uint32> & OutVertReuseBatchInfo)
```

AST · строки 36–86

```
38 Объявляет — constexpr int32 NumBatchCountBits = 4;
39 Объявляет — constexpr int32 NumTriCountBits = 5;
42 Объявляет — auto AppendBits = [](uint32*& DwordPtr, uint32& BitOffset, uint32 Bits, uint32 NumBits) { uint32 BitsConsumed = FMath::Min(NumBits, 32u - BitOffset); SetBits(*DwordPtr, (Bits & ((1 << BitsConsumed) - 1)), BitsConsumed, BitOffset); BitOffset += BitsConsumed; if (BitOffset >= 32u) { check(BitOffset == 32u); ++DwordPtr; BitOffset -= 32u; } if (BitsConsumed < NumBits) { Bits >>= BitsConsumed; BitsConsumed = NumBits - BitsConsumed; SetBits(*DwordPtr, Bits, BitsConsumed, BitOffset); BitOffset += BitsConsumed; check(BitOffset < 32u); } };
63 Объявляет — const uint32 NumDwordsNeeded = CalcVertReuseBatchInfoSize(MaterialRanges);
64 Вызывает OutVertReuseBatchInfo.Empty(NumDwordsNeeded)
65 Вызывает OutVertReuseBatchInfo.AddZeroed(NumDwordsNeeded)
67 Объявляет — uint32* NumArrayDwordPtr = &OutVertReuseBatchInfo[0];
68 Объявляет — uint32 NumArrayBitOffset = 0;
69 Объявляет — const uint32 NumArrayBits = FMath::Max(MaterialRanges.Num(), 3) * NumBatchCountBits;
70 Объявляет — uint32* TriCountDwordPtr = &OutVertReuseBatchInfo[NumArrayBits >> 5];
71 Объявляет — uint32 TriCountBitOffset = NumArrayBits & 0x1f;
73 Перебор — for (const FMaterialRange& MaterialRange : MaterialRanges)
75   Объявляет — const uint32 NumBatches = MaterialRange.BatchTriCounts.Num();
76   Вызывает check(NumBatches > 0)
77   Вызывает AppendBits(NumArrayDwordPtr, NumArrayBitOffset, NumBatches, NumBatchCountBits)
79   Цикл — for (int32 BatchIndex = 0; BatchIndex < MaterialRange.BatchTriCounts.Num(); ++BatchIndex)
81     Объявляет — const uint32 BatchTriCount = MaterialRange.BatchTriCounts[BatchIndex];
82     Вызывает check(BatchTriCount > 0 && BatchTriCount - 1 < (1 << NumTriCountBits))
83     Вызывает AppendBits(TriCountDwordPtr, TriCountBitOffset, BatchTriCount - 1, NumTriCountBits)
```

<a id="sym-959361"></a>

## Nanite::PackVertReuseBatchInfo::__anon2e4d73fb0102

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 43 · function

```
Nanite::PackVertReuseBatchInfo::__anon2e4d73fb0102(uint32*& DwordPtr, uint32& BitOffset, uint32 Bits, uint32 NumBits)
```

Лямбда AST · строки 43–61

```
42 Захват лямбды — []
44 Объявляет — uint32 BitsConsumed = FMath::Min(NumBits, 32u - BitOffset);
45 Вызывает SetBits(*DwordPtr, (Bits & ((1 << BitsConsumed) - 1)), BitsConsumed, BitOffset)
46 Обновляет BitOffset операцией += с BitsConsumed
47 Если (BitOffset >= 32u)
49   Вызывает check(BitOffset == 32u)
50   Операция — ++DwordPtr
51   Обновляет BitOffset операцией -= с 32u
53 Если (BitsConsumed < NumBits)
55   Обновляет Bits операцией >>= с BitsConsumed
56   Записывает в BitsConsumed значение NumBits - BitsConsumed
57   Вызывает SetBits(*DwordPtr, Bits, BitsConsumed, BitOffset)
58   Обновляет BitOffset операцией += с BitsConsumed
59   Вызывает check(BitOffset < 32u)
```

<a id="sym-959362"></a>

## Nanite::BuildVertReuseBatches

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 88 · function

```
void Nanite::BuildVertReuseBatches(FCluster & Cluster)
```

AST · строки 88–144

```
90 Перебор — for (FMaterialRange& MaterialRange : Cluster.MaterialRanges)
92   Объявляет — TStaticBitArray<NANITE_MAX_CLUSTER_VERTICES> UsedVertMask;
93   Объявляет — uint32 NumUniqueVerts = 0;
94   Объявляет — uint32 NumTris = 0;
95   Объявляет — const uint32 MaxBatchVerts = 32;
96   Объявляет — const uint32 MaxBatchTris = 32;
97   Объявляет — const uint32 TriIndexEnd = MaterialRange.RangeStart + MaterialRange.RangeLength;
99   Вызывает MaterialRange.BatchTriCounts.Reset()
101   Цикл — for (uint32 TriIndex = MaterialRange.RangeStart; TriIndex < TriIndexEnd; ++TriIndex)
103     Объявляет — const uint32 VertIndex0 = Cluster.Indexes[TriIndex * 3 + 0];
104     Объявляет — const uint32 VertIndex1 = Cluster.Indexes[TriIndex * 3 + 1];
105     Объявляет — const uint32 VertIndex2 = Cluster.Indexes[TriIndex * 3 + 2];
107     Объявляет — auto Bit0 = UsedVertMask[VertIndex0];
108     Объявляет — auto Bit1 = UsedVertMask[VertIndex1];
109     Объявляет — auto Bit2 = UsedVertMask[VertIndex2];
112     Объявляет — const uint32 NumNewUniqueVerts = uint32(!Bit0) + uint32(!Bit1) + uint32(!Bit2);
113     Если (NumUniqueVerts + NumNewUniqueVerts > MaxBatchVerts)
115       Вызывает check(NumTris > 0)
116       Вызывает MaterialRange.BatchTriCounts.Add(uint8(NumTris))
117       Записывает в NumUniqueVerts значение 0
118       Записывает в NumTris значение 0
119       Записывает в UsedVertMask значение TStaticBitArray<NANITE_MAX_CLUSTER_VERTICES>()
120       Операция — --TriIndex
121       Переходит к следующей итерации — continue;
124     Записывает в Bit0 значение true
125     Записывает в Bit1 значение true
126     Записывает в Bit2 значение true
127     Обновляет NumUniqueVerts операцией += с NumNewUniqueVerts
128     Операция — ++NumTris
130     Если (NumTris == MaxBatchTris)
132       Вызывает MaterialRange.BatchTriCounts.Add(uint8(NumTris))
133       Записывает в NumUniqueVerts значение 0
134       Записывает в NumTris значение 0
135       Записывает в UsedVertMask значение TStaticBitArray<NANITE_MAX_CLUSTER_VERTICES>()
139   Если (NumTris > 0)
141     Вызывает MaterialRange.BatchTriCounts.Add(uint8(NumTris))
```

<a id="sym-959363"></a>

## Nanite::BuildVertReuseBatches

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 146 · function

```
void Nanite::BuildVertReuseBatches(TArray<FCluster> & Clusters)
```

AST · строки 146–154

```
148 Вызывает ParallelFor(TEXT("NaniteEncode.BuildVertReuseBatches.PF"), Clusters.Num(), 256, [&Clusters](uint32 ClusterIndex) { if( Clusters[ ClusterIndex ].NumTris ) BuildVertReuseBatches(Clusters[ClusterIndex]); })
```

<a id="sym-959364"></a>

## Nanite::BuildVertReuseBatches::__anon2e4d73fb0202

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.cpp, строка 150 · function

```
Nanite::BuildVertReuseBatches::__anon2e4d73fb0202(uint32 ClusterIndex)
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [&Clusters]
151 Если ( Clusters[ ClusterIndex ].NumTris )
152   Вызывает BuildVertReuseBatches(Clusters[ClusterIndex])
```

<a id="sym-959365"></a>

## Nanite::BuildVertReuseBatches

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.h, строка 13 · prototype

```
void Nanite::BuildVertReuseBatches(TArray<FCluster> & Clusters)
```

[Разбор связанной реализации](symbols-0960.md#sym-959363)

<a id="sym-959366"></a>

## Nanite::CalcVertReuseBatchInfoSize

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.h, строка 14 · prototype

```
uint32 Nanite::CalcVertReuseBatchInfoSize(const TArrayView<const FMaterialRange> & MaterialRanges)
```

[Разбор связанной реализации](symbols-0960.md#sym-959359)

<a id="sym-959367"></a>

## Nanite::PackVertReuseBatchInfo

Source/Developer/NaniteBuilder/Private/Encode/NaniteEncodeVertReuseBatch.h, строка 15 · prototype

```
void Nanite::PackVertReuseBatchInfo(const TArrayView<const FMaterialRange> & MaterialRanges,TArray<uint32> & OutVertReuseBatchInfo)
```

[Разбор связанной реализации](symbols-0960.md#sym-959360)

<a id="sym-959368"></a>

## FGraphPartitioner::FGraphPartitioner

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 9 · function

```
FGraphPartitioner::FGraphPartitioner(uint32 InNumElements,int32 InMinPartitionSize,int32 InMaxPartitionSize)
```

AST · строки 9–19

```
10 Инициализирует — : NumElements( InNumElements ) , MinPartitionSize( InMinPartitionSize ) , MaxPartitionSize( InMaxPartitionSize )
14 Вызывает Indexes.AddUninitialized( NumElements )
15 Цикл — for( uint32 i = 0; i < NumElements; i++ )
17   Записывает в Indexes[i] значение i
```

<a id="sym-959369"></a>

## FGraphPartitioner::NewGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 21 · function

```
FGraphPartitioner::FGraphData * FGraphPartitioner::NewGraph(uint32 NumAdjacency) const
```

AST с фрагментами · строки 21–32

```
23 Обновляет NumAdjacency операцией += с LocalityLinks.Num()
25 Операция — FGraphData* RESTRICT Graph = new FGraphPartitioner::FGraphData
26 Записывает в Graph->Offset значение 0
27 Записывает в Graph->Num значение NumElements
28 Вызывает Graph->Adjacency.Reserve( NumAdjacency )
29 Вызывает Graph->AdjacencyCost.Reserve( NumAdjacency )
30 Вызывает Graph->AdjacencyOffset.AddUninitialized( NumElements + 1 )
31 Возвращает Graph
```

<a id="sym-959370"></a>

## FGraphPartitioner::Partition

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 34 · function

```
void FGraphPartitioner::Partition(FGraphData * Graph)
```

AST · строки 34–124

```
36 Если ( Graph->Num <= MaxPartitionSize )
38   Вызывает PartitionIDs.AddUninitialized( NumElements )
40   Объявляет — const int32 TargetPartitionSize = ( MinPartitionSize + MaxPartitionSize ) / 2;
41   Объявляет — const int32 TargetNumPartitions = FMath::DivideAndRoundUp( Graph->Num, TargetPartitionSize );
43   Объявляет — idx_t NumConstraints = 1;
44   Объявляет — idx_t NumParts = TargetNumPartitions;
45   Объявляет — idx_t EdgesCut = 0;
47   Объявляет — idx_t Options[ METIS_NOPTIONS ];
48   Вызывает METIS_SetDefaultOptions( Options )
50   Записывает в Options[ METIS_OPTION_UFACTOR ] значение 200
56   Объявляет — int r = METIS_PartGraphKway( &Graph->Num, &NumConstraints, // number of balancing constraints Graph->AdjacencyOffset.GetData(), Graph->Adjacency.GetData(), NULL, // Vert weights NULL, // Vert sizes for computing the total communication volume Graph->AdjacencyCost.GetData(), // Edge weights &NumParts, NULL, // Target partition weight NULL, // Allowed load imbalance tolerance Options, &EdgesCut, PartitionIDs.GetData() );
72   Если (r == METIS_ERROR_MEMORY)
74     Вызывает UE_LOGF(LogStaticMesh, Error, "Call to METIS_PartGraphKway() failed - error code: %d, Graph->Num: %d", r, Graph->Num)
76     Вызывает FPlatformMemory::OnOutOfMemory(0, 0)
79   Если ( ensure( r == METIS_OK ) )
81     Объявляет — TArray< uint32 > ElementCount;
82     Вызывает ElementCount.AddZeroed( TargetNumPartitions )
84     Цикл — for( uint32 i = 0; i < NumElements; i++ )
86       Операция — ElementCount[ PartitionIDs[i] ]++
89     Объявляет — uint32 Begin = 0;
90     Вызывает Ranges.AddUninitialized( TargetNumPartitions )
91     Цикл — for( int32 PartitionIndex = 0; PartitionIndex < TargetNumPartitions; PartitionIndex++ )
93       Записывает в Ranges[ PartitionIndex ] значение { Begin, Begin + ElementCount[ PartitionIndex ] }
94       Обновляет Begin операцией += с ElementCount[ PartitionIndex ]
95       Записывает в ElementCount[ PartitionIndex ] значение 0
98     Объявляет — TArray< uint32 > OldIndexes;
99     Вызывает Swap( Indexes, OldIndexes )
101     Вызывает Indexes.AddUninitialized( NumElements )
102     Цикл — for( uint32 i = 0; i < NumElements; i++ )
104       Объявляет — uint32 PartitionIndex = PartitionIDs[i];
105       Объявляет — uint32 Offset = Ranges[ PartitionIndex ].Begin;
106       Объявляет — uint32 Num = ElementCount[ PartitionIndex ]++;
108       Записывает в Indexes[ Offset + Num ] значение OldIndexes[i]
111     Вызывает PartitionIDs.Empty()
114 Иначе
117   Вызывает Ranges.Add( { 0, NumElements } )
120 Цикл — for( uint32 i = 0; i < NumElements; i++ )
122   Записывает в SortedTo[ Indexes[i] ] значение i
```

<a id="sym-959371"></a>

## FGraphPartitioner::BisectGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 126 · function

```
void FGraphPartitioner::BisectGraph(FGraphData * Graph,FGraphData * ChildGraphs[2])
```

AST · строки 126–282

```
128 Записывает в ChildGraphs[0] значение nullptr
129 Записывает в ChildGraphs[1] значение nullptr
131 Объявляет — auto AddPartition = [ this ]( int32 Offset, int32 Num ) { FRange& Range = Ranges[ NumPartitions++ ]; Range.Begin = Offset; Range.End = Offset + Num; };
138 Если ( Graph->Num <= MaxPartitionSize )
140   Вызывает AddPartition( Graph->Offset, Graph->Num )
141   Завершает вызов без значения
144 Объявляет — const int32 TargetPartitionSize = ( MinPartitionSize + MaxPartitionSize ) / 2;
145 Объявляет — const int32 TargetNumPartitions = FMath::Max( 2, FMath::DivideAndRoundNearest( Graph->Num, TargetPartitionSize ) );
147 Вызывает check( Graph->AdjacencyOffset.Num() == Graph->Num + 1 )
149 Объявляет — idx_t NumConstraints = 1;
150 Объявляет — idx_t NumParts = 2;
151 Объявляет — idx_t EdgesCut = 0;
153 Объявляет — real_t PartitionWeights[] = { float( TargetNumPartitions / 2 ) / TargetNumPartitions, 1.0f - float( TargetNumPartitions / 2 ) / TargetNumPartitions };
158 Объявляет — idx_t Options[ METIS_NOPTIONS ];
159 Вызывает METIS_SetDefaultOptions( Options )
162 Объявляет — bool bLoose = TargetNumPartitions >= 128 || MaxPartitionSize / MinPartitionSize > 1;
163 Объявляет — bool bSlow = Graph->Num < 4096;
165 Записывает в Options[ METIS_OPTION_UFACTOR ] значение bLoose ? 200 : 1
172 Объявляет — int r = METIS_PartGraphRecursive( &Graph->Num, &NumConstraints, // number of balancing constraints Graph->AdjacencyOffset.GetData(), Graph->Adjacency.GetData(), NULL, // Vert weights NULL, // Vert sizes for computing the total communication volume Graph->AdjacencyCost.GetData(), // Edge weights &NumParts, PartitionWeights, // Target partition weight NULL, // Allowed load imbalance tolerance Options, &EdgesCut, PartitionIDs.GetData() + Graph->Offset );
188 Если (r == METIS_ERROR_MEMORY)
190   Вызывает UE_LOGF(LogStaticMesh, Error, "Call to METIS_PartGraphRecursive() failed - error code: %d, Graph->Num: %d", r, Graph->Num)
192   Вызывает FPlatformMemory::OnOutOfMemory(0, 0)
195 Вызывает checkf(r == METIS_OK, TEXT("Call to METIS_PartGraphRecursive() failed - error code: %d, Graph->Num: %d"), r, Graph->Num)
200 Объявляет — int32 Front = Graph->Offset;
201 Объявляет — int32 Back = Graph->Offset + Graph->Num - 1;
202 Цикл с условием — while( Front <= Back )
204   Цикл с условием — while( Front <= Back && PartitionIDs[ Front ] == 0 )
206     Записывает в SwappedWith[ Front ] значение Front
207     Операция — Front++
209   Цикл с условием — while( Front <= Back && PartitionIDs[ Back ] == 1 )
211     Записывает в SwappedWith[ Back ] значение Back
212     Операция — Back--
215   Если ( Front < Back )
217     Вызывает Swap( Indexes[ Front ], Indexes[ Back ] )
219     Записывает в SwappedWith[ Front ] значение Back
220     Записывает в SwappedWith[ Back ] значение Front
221     Операция — Front++
222     Операция — Back--
226 Объявляет — int32 Split = Front;
228 Объявляет — int32 Num[2];
229 Записывает в Num[0] значение Split - Graph->Offset
230 Записывает в Num[1] значение Graph->Offset + Graph->Num - Split
232 Вызывает check( Num[0] > 0 )
233 Вызывает check( Num[1] > 0 )
235 Если ( Num[0] <= MaxPartitionSize && Num[1] <= MaxPartitionSize )
238   Вызывает AddPartition( Graph->Offset, Num[0] )
239   Вызывает AddPartition( Split, Num[1] )
241 Иначе
243   Цикл — for( int32 i = 0; i < 2; i++ )
245     Записывает в ChildGraphs[i] значение new FGraphData
246     Вызывает ChildGraphs[i]->Adjacency.Reserve( Graph->Adjacency.Num() >> 1 )
247     Вызывает ChildGraphs[i]->AdjacencyCost.Reserve( Graph->Adjacency.Num() >> 1 )
248     Вызывает ChildGraphs[i]->AdjacencyOffset.Reserve( Num[i] + 1 )
249     Записывает в ChildGraphs[i]->Num значение Num[i]
252   Записывает в ChildGraphs[0]->Offset значение Graph->Offset
253   Записывает в ChildGraphs[1]->Offset значение Split
255   Цикл — for( int32 i = 0; i < Graph->Num; i++ )
257     Объявляет — FGraphData* ChildGraph = ChildGraphs[ i >= ChildGraphs[0]->Num ];
259     Вызывает ChildGraph->AdjacencyOffset.Add( ChildGraph->Adjacency.Num() )
261     Объявляет — int32 OrgIndex = SwappedWith[ Graph->Offset + i ] - Graph->Offset;
262     Цикл — for( idx_t AdjIndex = Graph->AdjacencyOffset[ OrgIndex ]; AdjIndex < Graph->AdjacencyOffset[ OrgIndex + 1 ]; AdjIndex++ )
264       Объявляет — idx_t Adj = Graph->Adjacency[ AdjIndex ];
265       Объявляет — idx_t AdjCost = Graph->AdjacencyCost[ AdjIndex ];
268       Записывает в Adj значение SwappedWith[ Graph->Offset + Adj ] - ChildGraph->Offset
271       Если ( 0 <= Adj && Adj < ChildGraph->Num )
273         Вызывает ChildGraph->Adjacency.Add( Adj )
274         Вызывает ChildGraph->AdjacencyCost.Add( AdjCost )
278   Вызывает ChildGraphs[0]->AdjacencyOffset.Add( ChildGraphs[0]->Adjacency.Num() )
279   Вызывает ChildGraphs[1]->AdjacencyOffset.Add( ChildGraphs[1]->Adjacency.Num() )
```

<a id="sym-959372"></a>

## FGraphPartitioner::BisectGraph::__anon3e9f380d0102

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 132 · function

```
FGraphPartitioner::BisectGraph::__anon3e9f380d0102( int32 Offset, int32 Num )
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — [ this ]
133 Объявляет — FRange& Range = Ranges[ NumPartitions++ ];
134 Записывает в Range.Begin значение Offset
135 Записывает в Range.End значение Offset + Num
```

<a id="sym-959373"></a>

## FGraphPartitioner::RecursiveBisectGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 284 · function

```
void FGraphPartitioner::RecursiveBisectGraph(FGraphData * Graph)
```

AST · строки 284–295

```
286 Объявляет — FGraphData* ChildGraphs[2];
287 Вызывает BisectGraph( Graph, ChildGraphs )
288 Операция — delete Graph
290 Если ( ChildGraphs[0] && ChildGraphs[1] )
292   Вызывает RecursiveBisectGraph( ChildGraphs[0] )
293   Вызывает RecursiveBisectGraph( ChildGraphs[1] )
```

<a id="sym-959374"></a>

## FGraphPartitioner::PartitionStrict

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 297 · function

```
void FGraphPartitioner::PartitionStrict(FGraphData * Graph,bool bThreaded)
```

AST · строки 297–352

```
299 Вызывает PartitionIDs.AddUninitialized( NumElements )
300 Вызывает SwappedWith.AddUninitialized( NumElements )
303 Объявляет — int32 NumPartitionsExpected = FMath::DivideAndRoundUp( Graph->Num, MinPartitionSize );
304 Вызывает Ranges.AddUninitialized( NumPartitionsExpected * 2 )
305 Записывает в NumPartitions значение 0
307 Если ( bThreaded && NumPartitionsExpected > 4 )
309   Объявляет — TLocalWorkQueue<FGraphData> LocalWork(Graph);
310   Вызывает LocalWork.Run(MakeYCombinator([this, &LocalWork](auto Self, FGraphData* Graph) -> void { FGraphData* ChildGraphs[2]; BisectGraph( Graph, ChildGraphs ); delete Graph; if( ChildGraphs[0] && ChildGraphs[1] ) { // Only spawn add a worker thread if remaining work is expected to be large enough if (ChildGraphs[0]->Num > 256) { LocalWork.AddTask(ChildGraphs[0]); LocalWork.AddWorkers(1); } else { Self(ChildGraphs[0]); } Self(ChildGraphs[1]); } }))
332 Иначе
334   Вызывает RecursiveBisectGraph( Graph )
337 Вызывает Ranges.SetNum( NumPartitions )
339 Если ( bThreaded )
342   Вызывает Ranges.Sort()
345 Вызывает PartitionIDs.Empty()
346 Вызывает SwappedWith.Empty()
348 Цикл — for( uint32 i = 0; i < NumElements; i++ )
350   Записывает в SortedTo[ Indexes[i] ] значение i
```

<a id="sym-959375"></a>

## FGraphPartitioner::PartitionStrict::__anon3e9f380d0202

Source/Developer/NaniteBuilder/Private/GraphPartitioner.cpp, строка 311 · function

```
void FGraphPartitioner::PartitionStrict::__anon3e9f380d0202(auto Self, FGraphData* Graph)
```

Лямбда AST · строки 311–330

```
310 Захват лямбды — [this, &LocalWork]
312 Объявляет — FGraphData* ChildGraphs[2];
313 Вызывает BisectGraph( Graph, ChildGraphs )
314 Операция — delete Graph
316 Если ( ChildGraphs[0] && ChildGraphs[1] )
319   Если (ChildGraphs[0]->Num > 256)
321     Вызывает LocalWork.AddTask(ChildGraphs[0])
322     Вызывает LocalWork.AddWorkers(1)
324   Иначе
326     Вызывает Self(ChildGraphs[0])
328   Вызывает Self(ChildGraphs[1])
```

<a id="sym-959376"></a>

## FGraphPartitioner::FGraphPartitioner

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 30 · prototype

```
FGraphPartitioner::FGraphPartitioner(uint32 InNumElements,int32 InMinPartitionSize,int32 InMaxPartitionSize)
```

[Разбор связанной реализации](symbols-0960.md#sym-959368)

<a id="sym-959377"></a>

## FGraphPartitioner::NewGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 32 · prototype

```
FGraphData * FGraphPartitioner::NewGraph(uint32 NumAdjacency) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959369)

<a id="sym-959378"></a>

## FGraphPartitioner::AddAdjacency

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 34 · prototype

```
void FGraphPartitioner::AddAdjacency(FGraphData * Graph,uint32 AdjIndex,idx_t Cost)
```

[Разбор связанной реализации](symbols-0960.md#sym-959385)

<a id="sym-959379"></a>

## FGraphPartitioner::AddLocalityLinks

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 35 · prototype

```
void FGraphPartitioner::AddLocalityLinks(FGraphData * Graph,uint32 Index,idx_t Cost)
```

[Разбор связанной реализации](symbols-0960.md#sym-959386)

<a id="sym-959380"></a>

## FGraphPartitioner::BuildLocalityLinks

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 38 · prototype

```
void FGraphPartitioner::BuildLocalityLinks(FDisjointSet & DisjointSet,const FBounds3f & Bounds,TConstArrayView<const int32> GroupIndexes,FGetCenter & GetCenter)
```

[Разбор связанной реализации](symbols-0960.md#sym-959387)

<a id="sym-959381"></a>

## FGraphPartitioner::Partition

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 40 · prototype

```
void FGraphPartitioner::Partition(FGraphData * Graph)
```

[Разбор связанной реализации](symbols-0960.md#sym-959370)

<a id="sym-959382"></a>

## FGraphPartitioner::PartitionStrict

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 41 · prototype

```
void FGraphPartitioner::PartitionStrict(FGraphData * Graph,bool bThreaded)
```

[Разбор связанной реализации](symbols-0960.md#sym-959374)

<a id="sym-959383"></a>

## FGraphPartitioner::BisectGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 44 · prototype

```
void FGraphPartitioner::BisectGraph(FGraphData * Graph,FGraphData * ChildGraphs[2])
```

[Разбор связанной реализации](symbols-0960.md#sym-959371)

<a id="sym-959384"></a>

## FGraphPartitioner::RecursiveBisectGraph

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 45 · prototype

```
void FGraphPartitioner::RecursiveBisectGraph(FGraphData * Graph)
```

[Разбор связанной реализации](symbols-0960.md#sym-959373)

<a id="sym-959385"></a>

## FGraphPartitioner::AddAdjacency

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 59 · function

```
void FGraphPartitioner::AddAdjacency(FGraphData * Graph,uint32 AdjIndex,idx_t Cost)
```

AST · строки 59–63

```
61 Вызывает Graph->Adjacency.Add( SortedTo[ AdjIndex ] )
62 Вызывает Graph->AdjacencyCost.Add( Cost )
```

<a id="sym-959386"></a>

## FGraphPartitioner::AddLocalityLinks

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 65 · function

```
void FGraphPartitioner::AddLocalityLinks(FGraphData * Graph,uint32 Index,idx_t Cost)
```

AST · строки 65–73

```
67 Цикл — for( auto Iter = LocalityLinks.CreateKeyIterator( Index ); Iter; ++Iter )
69   Объявляет — uint32 AdjIndex = Iter.Value();
70   Вызывает Graph->Adjacency.Add( SortedTo[ AdjIndex ] )
71   Вызывает Graph->AdjacencyCost.Add( Cost )
```

<a id="sym-959387"></a>

## FGraphPartitioner::BuildLocalityLinks

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 76 · function

```
void FGraphPartitioner::BuildLocalityLinks(FDisjointSet & DisjointSet,const FBounds3f & Bounds,TConstArrayView<const int32> GroupIndexes,FGetCenter & GetCenter)
```

AST · строки 76–219

```
78 Объявляет — TArray< uint32 > SortKeys;
79 Вызывает SortKeys.AddUninitialized( NumElements )
80 Вызывает SortedTo.AddUninitialized( NumElements )
82 Объявляет — const bool bElementGroups = !GroupIndexes.IsEmpty();
84 Вызывает ParallelFor( TEXT("BuildLocalityLinks.PF"), NumElements, 4096, [&]( uint32 Index ) { FVector3f Center = GetCenter( Index ); FVector3f CenterLocal = ( Center - Bounds.Min ) / FVector3f( Bounds.Max - Bounds.Min ).GetMax(); uint32 Morton; Morton = FMath::MortonCode3( uint32( CenterLocal.X * 1023 ) ); Morton |= FMath::MortonCode3( uint32( CenterLocal.Y * 1023 ) ) << 1; Morton |= FMath::MortonCode3( uint32( CenterLocal.Z * 1023 ) ) << 2; SortKeys[ Index ] = Morton; } )
97 Вызывает RadixSort32( SortedTo.GetData(), Indexes.GetData(), NumElements, [&]( uint32 Index ) { return SortKeys[ Index ]; } )
103 Вызывает SortKeys.Empty()
105 Вызывает Swap( Indexes, SortedTo )
106 Цикл — for( uint32 i = 0; i < NumElements; i++ )
108   Записывает в SortedTo[ Indexes[i] ] значение i
111 Объявляет — TArray< FRange > IslandRuns;
112 Вызывает IslandRuns.AddUninitialized( NumElements )
118 Объявляет — uint32 RunIslandID = 0;
119 Объявляет — uint32 RunFirstElement = 0;
121 Цикл — for( uint32 i = 0; i < NumElements; i++ )
123   Объявляет — uint32 IslandID = DisjointSet.Find( Indexes[i] );
125   Если ( RunIslandID != IslandID )
128     Цикл — for( uint32 j = RunFirstElement; j < i; j++ )
130       Записывает в IslandRuns[j].End значение i
134     Записывает в RunIslandID значение IslandID
135     Записывает в RunFirstElement значение i
138   Записывает в IslandRuns[i].Begin значение RunFirstElement
141 Цикл — for( uint32 j = RunFirstElement; j < NumElements; j++ )
143   Записывает в IslandRuns[j].End значение NumElements
147 Цикл — for( uint32 i = 0; i < NumElements; i++ )
149   Объявляет — uint32 Index = Indexes[i];
151   Объявляет — uint32 RunLength = IslandRuns[i].Num();
152   Если ( RunLength < 128 )
154     Объявляет — uint32 IslandID = DisjointSet[ Index ];
155     Объявляет — int32 GroupID = bElementGroups ? GroupIndexes[ Index ] : 0;
157     Объявляет — FVector3f Center = GetCenter( Index );
159     Объявляет — const uint32 MaxLinksPerElement = 5;
161     Объявляет — uint32 ClosestIndex[MaxLinksPerElement];
162     Объявляет — float ClosestDist2[MaxLinksPerElement];
163     Цикл — for (int32 k = 0; k < MaxLinksPerElement; k++)
165       Записывает в ClosestIndex[k] значение ~0u
166       Записывает в ClosestDist2[k] значение MAX_flt
169     Цикл — for( int Direction = 0; Direction < 2; Direction++ )
171       Объявляет — uint32 Limit = Direction ? NumElements - 1 : 0;
172       Объявляет — uint32 Step = Direction ? 1 : -1;
174       Объявляет — uint32 Adj = i;
175       Цикл — for( int32 Iterations = 0; Iterations < 16; Iterations++ )
177         Если ( Adj == Limit )
178           Выходит из ближайшего цикла или switch — break;
179         Обновляет Adj операцией += с Step
181         Объявляет — uint32 AdjIndex = Indexes[ Adj ];
182         Объявляет — uint32 AdjIslandID = DisjointSet[ AdjIndex ];
183         Объявляет — int32 AdjGroupID = bElementGroups ? GroupIndexes[AdjIndex] : 0;
184         Если ( IslandID == AdjIslandID || ( GroupID != AdjGroupID ) )
187           Если ( Direction )
188             Записывает в Adj значение IslandRuns[ Adj ].End - 1
189           Иначе
190             Записывает в Adj значение IslandRuns[ Adj ].Begin
192         Иначе
195           Объявляет — float AdjDist2 = ( Center - GetCenter( AdjIndex ) ).SizeSquared();
196           Цикл — for( int k = 0; k < MaxLinksPerElement; k++ )
198             Если ( AdjDist2 < ClosestDist2[k] )
200               Вызывает Swap( AdjIndex, ClosestIndex[k] )
201               Вызывает Swap( AdjDist2, ClosestDist2[k] )
208     Цикл — for( int k = 0; k < MaxLinksPerElement; k++ )
210       Если ( ClosestIndex[k] != ~0u )
213         Вызывает LocalityLinks.AddUnique( Index, ClosestIndex[k] )
214         Вызывает LocalityLinks.AddUnique( ClosestIndex[k], Index )
```

<a id="sym-959388"></a>

## FGraphPartitioner::BuildLocalityLinks::__anon3c78f9f20102

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 86 · function

```
FGraphPartitioner::BuildLocalityLinks::__anon3c78f9f20102( uint32 Index )
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — [&]
87 Объявляет — FVector3f Center = GetCenter( Index );
88 Объявляет — FVector3f CenterLocal = ( Center - Bounds.Min ) / FVector3f( Bounds.Max - Bounds.Min ).GetMax();
90 Объявляет — uint32 Morton;
91 Записывает в Morton значение FMath::MortonCode3( uint32( CenterLocal.X * 1023 ) )
92 Обновляет Morton операцией |= с FMath::MortonCode3( uint32( CenterLocal.Y * 1023 ) ) << 1
93 Обновляет Morton операцией |= с FMath::MortonCode3( uint32( CenterLocal.Z * 1023 ) ) << 2
94 Записывает в SortKeys[ Index ] значение Morton
```

<a id="sym-959389"></a>

## FGraphPartitioner::BuildLocalityLinks::__anon3c78f9f20202

Source/Developer/NaniteBuilder/Private/GraphPartitioner.h, строка 99 · function

```
FGraphPartitioner::BuildLocalityLinks::__anon3c78f9f20202( uint32 Index )
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&]
100 Возвращает SortKeys[ Index ]
```

<a id="sym-959390"></a>

## Nanite::AddAssemblyPart

Source/Developer/NaniteBuilder/Private/NaniteAssemblyBuild.cpp, строка 14 · function

```
void Nanite::AddAssemblyPart(FIntermediateResources & AssemblyResources,const FIntermediateResources & PartResources,const FMaterialRemapTable & MaterialRemap,uint32 AssemblyPartIndex)
```

AST · строки 14–145

```
20 Объявляет — FClusterDAG& DstDAG = AssemblyResources.ClusterDAG;
21 Объявляет — const FClusterDAG& SrcDAG = PartResources.ClusterDAG;
23 Вызывает check( AssemblyPartIndex != MAX_uint32 )
25 Объявляет — const FAssemblyPartData& PartData = DstDAG.AssemblyPartData[ AssemblyPartIndex ];
26 Вызывает check( PartData.NumInstances > 0 )
29 Обновляет AssemblyResources.NumInputTriangles операцией += с PartResources.NumInputTriangles * PartData.NumInstances
30 Обновляет AssemblyResources.NumInputVertices операцией += с PartResources.NumInputVertices * PartData.NumInstances
32 Обновляет DstDAG.bHasSkinning операцией |= с SrcDAG.bHasSkinning
33 Обновляет DstDAG.bHasTangents операцией |= с SrcDAG.bHasTangents
34 Обновляет DstDAG.bHasColors операцией |= с SrcDAG.bHasColors
36 Записывает в DstDAG.MaxTexCoords значение FMath::Max(DstDAG.MaxTexCoords, SrcDAG.MaxTexCoords)
39 Цикл — for( uint32 i = 0; i < PartData.NumInstances; i++ )
41   Объявляет — const FMatrix44f& Transform = DstDAG.AssemblyInstanceData[ PartData.FirstInstance + i ].Transform;
42   Объявляет — const float MaxScale = Transform.GetScaleVector().GetMax();
43   Обновляет DstDAG.TotalBounds операцией += с SrcDAG.TotalBounds.TransformBy( Transform )
44   Обновляет DstDAG.SurfaceArea операцией += с SrcDAG.SurfaceArea * FMath::Square( MaxScale )
47 Ветка препроцессора — #if RAY_TRACE_VOXELS
48   Объявляет — RTCScene EmbreeScene = nullptr;
49   Если ( DstDAG.Settings.ShapePreservation == ENaniteShapePreservation::Voxelize )
51     Записывает в EmbreeScene значение rtcNewScene( DstDAG.RayTracingScene.Device )
55 Объявляет — TArray<uint32> GroupRemap;
56 Вызывает GroupRemap.Init(MAX_uint32, SrcDAG.Groups.Num())
59 Объявляет — const int32 FirstCopiedCluster = DstDAG.Clusters.Num();
60 Объявляет — const int32 NumGroupsToCopy = SrcDAG.Groups.Num();
61 Цикл — for (int32 SrcGroupIndex = 0; SrcGroupIndex < NumGroupsToCopy; ++SrcGroupIndex)
63   Объявляет — const FClusterGroup& SrcGroup = SrcDAG.Groups[SrcGroupIndex];
65   Если ( SrcGroup.bTrimmed || SrcGroup.MeshIndex != 0 )
66     Переходит к следующей итерации — continue;
69   Объявляет — const uint32 DstGroupIndex = DstDAG.Groups.Num();
70   Объявляет — FClusterGroup& DstGroup = DstDAG.Groups.Add_GetRef(SrcGroup);
71   Записывает в GroupRemap[SrcGroupIndex] значение DstGroupIndex
73   Вызывает check(DstGroup.AssemblyPartIndex == MAX_uint32)
74   Записывает в DstGroup.AssemblyPartIndex значение AssemblyPartIndex
76   Вызывает DstGroup.Children.Reset()
77   Перебор — for( FClusterRef SrcClusterRef : SrcGroup.Children )
80     Объявляет — const uint32 SrcClusterIndex = SrcClusterRef.ClusterIndex;
81     Объявляет — const uint32 DstClusterIndex = DstDAG.Clusters.Add( SrcDAG.Clusters[ SrcClusterIndex ] );
83     Записывает в DstDAG.Clusters[ DstClusterIndex ].GroupIndex значение DstGroupIndex
84     Вызывает DstDAG.Groups[ DstGroupIndex ].Children.Add( FClusterRef( DstClusterIndex ) )
86     Ветка препроцессора — #if RAY_TRACE_VOXELS
88       Если ( EmbreeScene && DstDAG.Clusters[ DstClusterIndex ].MipLevel == 0 )
89         Вызывает FRayTracingScene::AddCluster( DstDAG.RayTracingScene.Device, EmbreeScene, DstDAG.Clusters[ DstClusterIndex ] )
94 Вызывает check( FirstCopiedCluster < DstDAG.Clusters.Num() )
96 Ветка препроцессора — #if RAY_TRACE_VOXELS
97   Если ( EmbreeScene )
99     Вызывает rtcCommitScene( EmbreeScene )
101     Цикл — for( uint32 i = 0; i < PartData.NumInstances; i++ )
103       Объявляет — uint32 InstanceIndex = PartData.FirstInstance + i;
104       Вызывает DstDAG.RayTracingScene.AddInstance( EmbreeScene, DstDAG.AssemblyInstanceData[ InstanceIndex ].Transform, InstanceIndex, FirstCopiedCluster )
107     Вызывает rtcReleaseScene( EmbreeScene )
112 Цикл — for (int32 ClusterIndex = FirstCopiedCluster; ClusterIndex < DstDAG.Clusters.Num(); ++ClusterIndex)
114   Объявляет — FCluster& Cluster = DstDAG.Clusters[ClusterIndex];
117   Если ( Cluster.GeneratingGroupIndex != MAX_uint32 )
118     Записывает в Cluster.GeneratingGroupIndex значение GroupRemap[ Cluster.GeneratingGroupIndex ]
121   Перебор — for( int32& MaterialIndex : Cluster.MaterialIndexes )
122     Записывает в MaterialIndex значение MaterialRemap[ MaterialIndex ]
124   Перебор — for( FMaterialRange& MaterialRange : Cluster.MaterialRanges )
125     Записывает в MaterialRange.MaterialIndex значение MaterialRemap[ MaterialRange.MaterialIndex ]
128 Объявляет — const FClusterGroup& RootGroup = DstDAG.Groups.Last();
131 Вызывает check( RootGroup.Children.Num() == 1 )
132 Вызывает check( !RootGroup.Children[0].IsInstance() )
133 Вызывает check( RootGroup.Children[0].GetCluster( DstDAG ).NumExternalEdges == 0 )
135 Объявляет — const uint32 DstClusterIndex = RootGroup.Children[0].ClusterIndex;
138 Цикл — for( uint32 i = 0; i < PartData.NumInstances; i++ )
140   Объявляет — uint32 InstanceIndex = PartData.FirstInstance + i;
141   Записывает в DstDAG.AssemblyInstanceData[ InstanceIndex ].RootClusterIndex значение DstClusterIndex
142   Записывает в DstDAG.AssemblyInstanceData[ InstanceIndex ].RootGroupIndex значение DstDAG.Groups.Num() - 1
143   Вызывает DstDAG.MeshInput[0].Add( FClusterRef( InstanceIndex, DstClusterIndex ) )
```

<a id="sym-959391"></a>

## Nanite::AddAssemblyNodeBoneInfluences

Source/Developer/NaniteBuilder/Private/NaniteAssemblyBuild.cpp, строка 147 · function

```
FUintVector2 Nanite::AddAssemblyNodeBoneInfluences(const FNaniteAssemblyNode & Node,FClusterDAG & DAG)
```

AST · строки 147–193

```
150 Вызывает DAG.AssemblyBoneInfluences.Reserve(DAG.AssemblyBoneInfluences.Num() + Node.BoneInfluences.Num())
151 Объявляет — uint32 FirstBoneInfluence = DAG.AssemblyBoneInfluences.Num();
152 Объявляет — uint32 NumBoneInfluences = 0;
153 Перебор — for (const FNaniteAssemblyBoneInfluence& Influence : Node.BoneInfluences)
155   Если (!FMath::IsNearlyZero(Influence.BoneWeight))
157     Если (NumBoneInfluences == NANITE_MAX_CLUSTER_BONE_INFLUENCES)
159       Вызывает UE_LOGF(LogStaticMesh, Warning, "A Nanite Assembly part with too many bone influences encountered - clamped to %d.", NumBoneInfluences)
160       Выходит из ближайшего цикла или switch — break;
163     Вызывает DAG.AssemblyBoneInfluences.Emplace(float(Influence.BoneIndex), Influence.BoneWeight)
164     Операция — ++NumBoneInfluences
168 Если (NumBoneInfluences == 0)
170   Возвращает FUintVector2(MAX_uint32, 0)
174 Объявляет — TArrayView<FVector2f> BoneInfluences(&DAG.AssemblyBoneInfluences[FirstBoneInfluence], NumBoneInfluences);
175 Вызывает QuantizeAndSortBoneInfluenceWeights(BoneInfluences, uint32(255.0f))
177 Цикл — for (uint32 i = 0; i + NumBoneInfluences <= FirstBoneInfluence; ++i)
179   Если (CompareItems(&DAG.AssemblyBoneInfluences[i], BoneInfluences.GetData(), NumBoneInfluences))
182     Вызывает DAG.AssemblyBoneInfluences.SetNum(FirstBoneInfluence, EAllowShrinking::No)
183     Записывает в FirstBoneInfluence значение i
184     Выходит из ближайшего цикла или switch — break;
190 Записывает в DAG.MaxBoneInfluences значение FMath::Max(DAG.MaxBoneInfluences, uint8(NumBoneInfluences))
192 Возвращает FUintVector2(FirstBoneInfluence, NumBoneInfluences)
```

<a id="sym-959392"></a>

## Nanite::AddAssemblyParts

Source/Developer/NaniteBuilder/Private/NaniteAssemblyBuild.cpp, строка 195 · function

```
bool Nanite::AddAssemblyParts(FIntermediateResources & AssemblyResources,const FInputAssemblyData & AssemblyData)
```

AST · строки 195–362

```
197 Объявляет — const int32 NumInputParts = AssemblyData.Parts.Num();
198 Объявляет — const int32 NumAssemblyNodes = AssemblyData.Nodes.Num();
199 Объявляет — TArray<FMatrix44f> NodeTransforms;
200 Объявляет — TArray<FUintVector2> NodeBoneInfluences;
201 Объявляет — TArray<TArray<uint32>> NodeIndicesPerPart;
202 Объявляет — TArray<uint32> PartsToMerge;
203 Объявляет — bool bWarnNodesWithNoBoneInfluence = false;
205 Объявляет — FClusterDAG& DAG = AssemblyResources.ClusterDAG;
207 Если ( DAG.MeshInput.IsEmpty() )
208   Вызывает DAG.MeshInput.AddDefaulted()
210 Вызывает NodeTransforms.Reserve(NumAssemblyNodes)
211 Вызывает NodeIndicesPerPart.AddDefaulted(NumInputParts)
212 Если (DAG.bHasSkinning)
214   Вызывает NodeBoneInfluences.AddUninitialized(NumAssemblyNodes)
218 Цикл — for (int32 NodeIndex = 0; NodeIndex < NumAssemblyNodes; ++NodeIndex)
220   Объявляет — const auto& Node = AssemblyData.Nodes[NodeIndex];
222   Вызывает check(AssemblyData.Parts.IsValidIndex(Node.PartIndex))
224   Вызывает NodeIndicesPerPart[Node.PartIndex].Add(NodeIndex)
226   Объявляет — FMatrix44f& NodeTransform = NodeTransforms.Emplace_GetRef(Node.Transform.ToMatrixWithScale());
229   Если (DAG.bHasSkinning)
231     Объявляет — FUintVector2 BoneInfluences = AddAssemblyNodeBoneInfluences(Node, DAG);
232     Записывает в NodeBoneInfluences[NodeIndex] значение BoneInfluences
233     Обновляет bWarnNodesWithNoBoneInfluence операцией |= с (BoneInfluences.Y == 0)
235     Если (BoneInfluences.Y > 0 && Node.TransformSpace == ENaniteAssemblyNodeTransformSpace::BoneRelative)
238       Объявляет — FMatrix44f BindPose { ForceInitToZero };
239       Цикл — for (uint32 i = 0; i < BoneInfluences.Y; ++i)
241         Объявляет — const FVector2f& Influence = DAG.AssemblyBoneInfluences[BoneInfluences.X + i];
242         Объявляет — const uint32 BoneIndex = uint32(Influence.X);
243         Объявляет — const float BoneWeight = Influence.Y / 255.0f;
244         Объявляет — const FMatrix44f BonePoseMatrix = AssemblyData.ComposedRefPose.IsValidIndex(BoneIndex) ? AssemblyData.ComposedRefPose[BoneIndex] : FMatrix44f::Identity;
246         Обновляет BindPose операцией += с BonePoseMatrix * BoneWeight
248       Обновляет NodeTransform операцией *= с BindPose
253 Если (bWarnNodesWithNoBoneInfluence)
255   Вызывает UE_LOGF(LogStaticMesh, Warning, "A skinned Nanite Assembly was encountered with 1 or more parts that have no bone influences - this can lead to rendering artifacts.")
263 Если (DAG.bHasSkinning && AssemblyData.SkeletonToUnifiedBoneIndex.Num() > 0)
265   Объявляет — const TConstArrayView<uint16> SkeletonToUnified = AssemblyData.SkeletonToUnifiedBoneIndex;
266   Объявляет — bool bWarnInvalidMapping = false;
267   Перебор — for (FVector2f& Influence : DAG.AssemblyBoneInfluences)
269     Объявляет — const uint32 SkeletonBoneIndex = uint32(Influence.X);
270     Если (SkeletonToUnified.IsValidIndex(SkeletonBoneIndex))
272       Объявляет — const uint16 UnifiedIndex = SkeletonToUnified[SkeletonBoneIndex];
273       Если (UnifiedIndex != uint16(INDEX_NONE))
275         Записывает в Influence.X значение float(UnifiedIndex)
277       Иначе
280         Записывает в Influence.X значение 0.0f
281         Записывает в Influence.Y значение 0.0f
282         Записывает в bWarnInvalidMapping значение true
285     Иначе
287       Записывает в Influence.X значение 0.0f
288       Записывает в Influence.Y значение 0.0f
289       Записывает в bWarnInvalidMapping значение true
292   Если (bWarnInvalidMapping)
294     Вызывает UE_LOGF(LogStaticMesh, Warning, "Nanite Assembly contained one or more bone influences with no corresponding unified bone index. Affected influences were clamped to bone 0 with zero weight.")
299 Цикл — for (int32 InputPartIndex = 0; InputPartIndex < NumInputParts; ++InputPartIndex)
301   Объявляет — const FIntermediateResources& PartResources = *AssemblyData.Parts[InputPartIndex].Resource;
303   Объявляет — const int32 NumNodesInPart = NodeIndicesPerPart[InputPartIndex].Num();
304   Если (NumNodesInPart == 0)
307     Переходит к следующей итерации — continue;
310   Если (!PartResources.ClusterDAG.AssemblyPartData.IsEmpty())
314     Вызывает UE_LOGF(LogStaticMesh, Warning, "Failed to build Nanite assembly. Assemblies of assemblies is not currently supported.")
315     Возвращает false
318   Объявляет — const TArray<uint32>& PartNodeIndices = NodeIndicesPerPart[InputPartIndex];
319   Объявляет — const FAssemblyPartData& NewPart = DAG.AssemblyPartData.Emplace_GetRef( DAG.AssemblyInstanceData.Num(), PartNodeIndices.Num() );
321   Перебор — for (uint32 NodeIndex : PartNodeIndices)
323     Объявляет — const auto& Node = AssemblyData.Nodes[NodeIndex];
324     Объявляет — uint32 FirstBoneInfluence = INDEX_NONE;
325     Объявляет — uint32 NumBoneInfluences = 0;
326     Если (NodeBoneInfluences.IsValidIndex(NodeIndex))
328       Записывает в FirstBoneInfluence значение NodeBoneInfluences[NodeIndex].X
329       Записывает в NumBoneInfluences значение NodeBoneInfluences[NodeIndex].Y
332     Вызывает DAG.AssemblyInstanceData.Emplace( NodeTransforms[NodeIndex], 0, // LODBounds -1.0f, // ParentLODError MAX_uint32, // RootClusterIndex MAX_uint32, // RootGroupIndex FirstBoneInfluence, NumBoneInfluences )
343   Вызывает AddAssemblyPart( AssemblyResources, PartResources, AssemblyData.Parts[InputPartIndex].MaterialRemap, DAG.AssemblyPartData.Num() - 1 )
352 Объявляет — const int32 NumFinalTransforms = DAG.AssemblyInstanceData.Num();
353 Если (NumFinalTransforms > NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS)
355   Вызывает UE_LOGF(LogStaticMesh, Error, "Merged Nanite assembly has too many transforms (%d). Max is %d.", NumFinalTransforms, NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS)
358   Возвращает false
361 Возвращает true
```

<a id="sym-959393"></a>

## Nanite::AddAssemblyParts

Source/Developer/NaniteBuilder/Private/NaniteAssemblyBuild.h, строка 13 · prototype

```
bool Nanite::AddAssemblyParts(FIntermediateResources & AssemblyResources,const FInputAssemblyData & AssemblyData)
```

[Разбор связанной реализации](symbols-0960.md#sym-959392)

<a id="sym-959394"></a>

## Nanite::Build::FTimeLogScope::FTimeLogScope

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 63 · function

```
Nanite::Build::FTimeLogScope::FTimeLogScope(const TCHAR * StaticLabel)
```

AST · строки 63–63

```
63 Инициализирует — : Label(StaticLabel), StartTime(FPlatformTime::Cycles())
63 Пустое тело функции.
```

<a id="sym-959395"></a>

## Nanite::Build::FTimeLogScope::~FTimeLogScope

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 64 · function

```
Nanite::Build::FTimeLogScope::~FTimeLogScope()
```

AST · строки 64–68

```
66 Объявляет — const uint32 EndTime = FPlatformTime::Cycles();
67 Вызывает UE_LOGF(LogStaticMesh, Log, "%ls [%.2fs]", Label, FPlatformTime::ToMilliseconds(EndTime - StartTime) / 1000.0f)
```

<a id="sym-959396"></a>

## Nanite::FBuilderModule::FBuilderModule

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 80 · function

```
Nanite::FBuilderModule::FBuilderModule()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-959397"></a>

## Nanite::FBuilderModule::StartupModule

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 82 · function

```
void Nanite::FBuilderModule::StartupModule()
```

AST · строки 82–85

```
83 Пустое тело функции.
```

<a id="sym-959398"></a>

## Nanite::FBuilderModule::ShutdownModule

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 87 · function

```
void Nanite::FBuilderModule::ShutdownModule()
```

AST · строки 87–90

```
88 Пустое тело функции.
```

<a id="sym-959399"></a>

## Nanite::FBuilderModule::GetVersionString

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 92 · prototype

```
const FString & Nanite::FBuilderModule::GetVersionString() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959403)

<a id="sym-959400"></a>

## Nanite::FBuilderModule::BuildAssemblyPart

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 94 · prototype

```
FAssemblyPartResourceRef Nanite::FBuilderModule::BuildAssemblyPart(FInputMeshData & InputMeshData,const FMeshNaniteSettings & Settings)
```

[Разбор связанной реализации](symbols-0960.md#sym-959423)

<a id="sym-959401"></a>

## Nanite::FBuilderModule::Build

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 98 · prototype

```
bool Nanite::FBuilderModule::Build(FResources & Resources,FInputMeshData & InputMeshData,FOutputMeshData * OutFallbackMeshData,FOutputMeshData * OutRayTracingFallbackMeshData,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings,const FMeshNaniteSettings & Settings,FInputAssemblyData * InputAssemblyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-959402"></a>

## Nanite::FBuilderModule::BuildMaterialIndices

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 107 · prototype

```
bool Nanite::FBuilderModule::BuildMaterialIndices(const FMeshDataSectionArray & SectionArray,const uint32 TriangleCount,TArray<int32> & OutMaterialIndices)
```

[Разбор связанной реализации](symbols-0960.md#sym-959425)

<a id="sym-959403"></a>

## Nanite::FBuilderModule::GetVersionString

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 113 · function

```
const FString & Nanite::FBuilderModule::GetVersionString() const
```

Границы Ctags · строки 113–161

```
115 Объявляет — static FString VersionString;
117 Если (VersionString.IsEmpty())
119   Объявляет — const bool bVoxelsSupported = NaniteVoxelsSupported();
120   Объявляет — const bool bCurvesSupported = NaniteCurvesSupported();
121   Объявляет — const bool bAssembliesSupported = NaniteAssembliesSupported();
122   Записывает в VersionString значение FString::Printf(TEXT("%s_CONSTRAINED%s%s%s%s"), *FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().NANITE_DERIVEDDATA_VER).ToString(EGuidFormats::DigitsWithHyphens), NANITE_USE_UNCOMPRESSED_VERTEX_DATA ? TEXT("_UNCOMPRESSED") : TEXT(""), bVoxelsSupported ? TEXT("_VOXEL2") : TEXT(""), bCurvesSupported ? TEXT("_CURVE") : TEXT(""), bAssembliesSupported ? TEXT("_ASSEMBLIES3") : TEXT(""))
128   Вызывает VersionString.Appendf(TEXT("_METIS_%d_%d_%d"), METIS_VER_MAJOR, METIS_VER_MINOR, METIS_VER_SUBMINOR)
130   Вызывает VersionString.Appendf( TEXT("%i"), CVarFallbackThreshold.GetValueOnAnyThread() )
131   Если (bVoxelsSupported)
133     Вызывает VersionString.Appendf( TEXT("_VOXELBONES%d"), NANITE_MAX_VOXEL_ANIMATION_BONE_INFLUENCES )
136   Объявляет — const float AutoRelativeError = CVarFallbackTargetAutoRelativeError.GetValueOnAnyThread();
137   Если (AutoRelativeError != GFallbackDefaultAutoRelativeError)
139     Вызывает VersionString.Appendf(TEXT("_FRE%.3f"), AutoRelativeError)
142   Объявляет — const float RayTracingProxyAutoRelativeError = CVarRayTracingProxyFallbackTargetAutoRelativeError.GetValueOnAnyThread();
143   Если (RayTracingProxyAutoRelativeError != GRayTracingProxyDefaultAutoRelativeError)
145     Вызывает VersionString.Appendf(TEXT("_RRE%.3f"), RayTracingProxyAutoRelativeError)
148   Ветка препроцессора — #if NANITE_STRIP_DATA
149     Вызывает VersionString.Append(TEXT("_STRIP"))
152   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
156     Вызывает VersionString.Append(TEXT("_arm64"))
160 Возвращает VersionString
```

<a id="sym-959404"></a>

## IMPLEMENT_MODULE

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 165 · prototype

```
IMPLEMENT_MODULE(Nanite::FBuilderModule,NaniteBuilder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-959405"></a>

## Nanite::MikkGetNumFaces

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 178 · function

```
int Nanite::MikkGetNumFaces(const SMikkTSpaceContext * Context)
```

AST · строки 178–182

```
180 Объявляет — FMeshData *UserData = (FMeshData*)Context->m_pUserData;
181 Возвращает UserData->Indexes.Num() / 3
```

<a id="sym-959406"></a>

## Nanite::MikkGetNumVertsOfFace

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 184 · function

```
int Nanite::MikkGetNumVertsOfFace(const SMikkTSpaceContext * Context,const int FaceIdx)
```

AST · строки 184–187

```
186 Возвращает 3
```

<a id="sym-959407"></a>

## Nanite::MikkGetPosition

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 189 · function

```
void Nanite::MikkGetPosition(const SMikkTSpaceContext * Context,float Position[3],const int FaceIdx,const int VertIdx)
```

AST · строки 189–194

```
191 Объявляет — FMeshData* UserData = (FMeshData*)Context->m_pUserData;
192 Цикл — for( int32 i = 0; i < 3; i++ )
193   Записывает в Position[i] значение UserData->Verts.Position[UserData->Indexes[FaceIdx * 3 + VertIdx]][i]
```

<a id="sym-959408"></a>

## Nanite::MikkGetNormal

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 196 · function

```
void Nanite::MikkGetNormal(const SMikkTSpaceContext * Context,float Normal[3],const int FaceIdx,const int VertIdx)
```

AST · строки 196–201

```
198 Объявляет — FMeshData* UserData = (FMeshData*)Context->m_pUserData;
199 Цикл — for( int32 i = 0; i < 3; i++ )
200   Записывает в Normal[i] значение UserData->Verts.TangentZ[UserData->Indexes[FaceIdx * 3 + VertIdx]][i]
```

<a id="sym-959409"></a>

## Nanite::MikkSetTSpaceBasic

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 203 · function

```
void Nanite::MikkSetTSpaceBasic(const SMikkTSpaceContext * Context,const float Tangent[3],const float BitangentSign,const int FaceIdx,const int VertIdx)
```

AST · строки 203–216

```
205 Объявляет — FMeshData* UserData = (FMeshData*)Context->m_pUserData;
206 Цикл — for( int32 i = 0; i < 3; i++ )
207   Записывает в UserData->Verts.TangentX[ UserData->Indexes[FaceIdx * 3 + VertIdx]][i] значение Tangent[i]
209 Объявляет — FVector3f Bitangent = BitangentSign * FVector3f::CrossProduct( UserData->Verts.TangentZ[UserData->Indexes[FaceIdx * 3 + VertIdx]], UserData->Verts.TangentX[UserData->Indexes[FaceIdx * 3 + VertIdx]] );
214 Цикл — for( int32 i = 0; i < 3; i++ )
215   Записывает в UserData->Verts.TangentY[UserData->Indexes[FaceIdx * 3 + VertIdx]][i] значение -Bitangent[i]
```

<a id="sym-959410"></a>

## Nanite::MikkGetTexCoord

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 218 · function

```
void Nanite::MikkGetTexCoord(const SMikkTSpaceContext * Context,float UV[2],const int FaceIdx,const int VertIdx)
```

AST · строки 218–223

```
220 Объявляет — FMeshData *UserData = (FMeshData*)Context->m_pUserData;
221 Цикл — for( int32 i = 0; i < 2; i++ )
222   Записывает в UV[i] значение UserData->Verts.UVs[0][UserData->Indexes[ FaceIdx * 3 + VertIdx ]][i]
```

<a id="sym-959411"></a>

## Nanite::CalcTangents

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 225 · function

```
void Nanite::CalcTangents(FMeshBuildVertexView & Verts,TArray<uint32> & Indexes)
```

AST · строки 225–249

```
229 Ветка препроцессора — #if WITH_MIKKTSPACE
230   Объявляет — FMeshData MeshData = { Verts, Indexes };
232   Объявляет — SMikkTSpaceInterface MikkTInterface;
233   Записывает в MikkTInterface.m_getNormal значение MikkGetNormal
234   Записывает в MikkTInterface.m_getNumFaces значение MikkGetNumFaces
235   Записывает в MikkTInterface.m_getNumVerticesOfFace значение MikkGetNumVertsOfFace
236   Записывает в MikkTInterface.m_getPosition значение MikkGetPosition
237   Записывает в MikkTInterface.m_getTexCoord значение MikkGetTexCoord
238   Записывает в MikkTInterface.m_setTSpaceBasic значение MikkSetTSpaceBasic
239   Записывает в MikkTInterface.m_setTSpace значение nullptr
241   Объявляет — SMikkTSpaceContext MikkTContext;
242   Записывает в MikkTContext.m_pInterface значение &MikkTInterface
243   Записывает в MikkTContext.m_pUserData значение (void*)(&MeshData)
244   Записывает в MikkTContext.m_bIgnoreDegenerates значение true
245   Вызывает genTangSpaceDefault( &MikkTContext )
246   Ветка препроцессора — #else
247     Вызывает ensureMsgf(false, TEXT("MikkTSpace tangent generation is not supported on this platform."))
```

<a id="sym-959412"></a>

## Nanite::EvaluateCoarseRepresentation

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 255 · function

```
void Nanite::EvaluateCoarseRepresentation(const FRayTracingScene & Source,const FRayTracingScene & Coarse,FBounds3f Bounds,const FCluster * SourceCluster)
```

AST · строки 255–391

```
257 Объявляет — const uint32 NumProbes = 4096;
259 Объявляет — const int32 NumProbesPerDim = FMath::CeilToInt32(FMath::Pow(NumProbes, 1 / 3.0f));
260 Объявляет — const FVector3f ProbeDelta = Bounds.GetSize() / NumProbesPerDim;
262 Объявляет — const uint32 NumRaysPerProbe = 64;
264 Объявляет — const uint32 NumRayPackets = FMath::DivideAndRoundUp(NumRaysPerProbe, 16u);
265 Объявляет — const uint32 NumRayVariations = 64;
267 Объявляет — TArray< FRay16 > Rays;
268 Вызывает Rays.AddZeroed(NumRayPackets * NumRayVariations)
270 Цикл — for (int32 i = 0; i < Rays.Num(); i++)
272   Цикл — for (uint32 j = 0; j < 16; j++)
274     Объявляет — uint32 SampleIndex = ReverseBits(16 * i + j);
275     Объявляет — uint32 Seed = 0;
277     Объявляет — FVector3f Origin = FVector3f(0.0f);
278     Объявляет — FVector3f Direction = UniformSampleSphere(SobolSampler(SampleIndex, Seed));
279     Объявляет — FVector2f Time = FVector2f(0.0f, 100000.0f);
281     Вызывает Rays[i].SetRay(j, Origin, Direction, Time)
285 Объявляет — uint32 RayCount = 0;
286 Объявляет — uint32 MatchCount = 0;
288 Объявляет — uint32 NumHitsSource = 0;
289 Объявляет — uint32 NumMissesSource = 0;
291 Объявляет — uint32 NumHitsCoarse = 0;
292 Объявляет — uint32 NumMissesCoarse = 0;
294 Объявляет — uint32 HitMatchCount = 0;
295 Объявляет — uint32 MissMatchCount = 0;
297 Объявляет — FRandomStream RandStream(853615);
298 Объявляет — FClusterAreaWeightedTriangleSampler SourceAreaWeightedTriangleSampler;
300 Если (SourceCluster != nullptr)
302   Вызывает SourceAreaWeightedTriangleSampler.Init(SourceCluster)
305 Цикл — for (uint32 ProbeIndex = 0; ProbeIndex < NumProbes; ++ProbeIndex)
307   Объявляет — FVector3f ProbePosition;
309   Если (SourceCluster != nullptr)
311     Объявляет — const uint32 RandTriangle = SourceAreaWeightedTriangleSampler.GetEntryIndex(RandStream.GetFraction(), RandStream.GetFraction());
313     Объявляет — const FVector2f r = FVector2f(RandStream.GetFraction(), RandStream.GetFraction());
314     Объявляет — const float sqrt0 = FMath::Sqrt(r.X);
315     Объявляет — const FVector3f RandBarycentrics = FVector3f(1.0f - sqrt0, sqrt0 * (1.0f - r.Y), r.Y * sqrt0);
317     Объявляет — TConstArrayView<uint32> Indexes = SourceCluster->Indexes;
318     Объявляет — const FVector3f V0 = SourceCluster->Verts.GetPosition(Indexes[RandTriangle * 3 + 0]);
319     Объявляет — const FVector3f V1 = SourceCluster->Verts.GetPosition(Indexes[RandTriangle * 3 + 1]);
320     Объявляет — const FVector3f V2 = SourceCluster->Verts.GetPosition(Indexes[RandTriangle * 3 + 2]);
322     Записывает в ProbePosition значение V0 * RandBarycentrics.X + V1 * RandBarycentrics.Y + V2 * RandBarycentrics.Z
324   Иначе
326     Объявляет — uint32 ProbeX = ProbeIndex % NumProbesPerDim;
327     Объявляет — uint32 ProbeY = (ProbeIndex / NumProbesPerDim) % NumProbesPerDim;
328     Объявляет — uint32 ProbeZ = (ProbeIndex / NumProbesPerDim / NumProbesPerDim) % NumProbesPerDim;
329     Записывает в ProbePosition значение Bounds.Min + ProbeDelta * FVector3f(float(ProbeX), float(ProbeY), float(ProbeZ))
332   Объявляет — uint32 HitInstanceIndex = 0;
333   Объявляет — uint32 HitClusterIndex = 0;
334   Объявляет — uint32 HitTriIndex = 0;
335   Объявляет — FVector3f HitBarycentrics;
337   Объявляет — uint32 ProbeRayCount = 0;
338   Объявляет — uint32 ProbeHitCountSource = 0;
339   Объявляет — uint32 ProbeHitCountCoarse = 0;
341   Объявляет — int32 VaritationIndex = ProbeIndex & (NumRayVariations - 1);
342   Цикл — for (uint32 PacketIndex = 0; PacketIndex < NumRayPackets; PacketIndex++)
344     Объявляет — FRay16 Ray16Source = Rays[PacketIndex + VaritationIndex * NumRayPackets];
345     Цикл — for (int j = 0; j < 16; j++)
347       Обновляет Ray16Source.ray.org_x[j] операцией += с ProbePosition.X
348       Обновляет Ray16Source.ray.org_y[j] операцией += с ProbePosition.Y
349       Обновляет Ray16Source.ray.org_z[j] операцией += с ProbePosition.Z
352     Объявляет — FRay16 Ray16Coarse = Ray16Source;
354     Вызывает Source.Intersect16(Ray16Source)
355     Вызывает Coarse.Intersect16(Ray16Coarse)
356     Обновляет RayCount операцией += с 16
357     Обновляет ProbeRayCount операцией += с 16
359     Цикл — for (int j = 0; j < 16; j++)
361       Объявляет — const bool bHitSource = Source.GetHit(Ray16Source, j, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics);
362       Объявляет — const bool bHitCoarse = Coarse.GetHit(Ray16Coarse, j, HitInstanceIndex, HitClusterIndex, HitTriIndex, HitBarycentrics);
364       Если (bHitSource == bHitCoarse)
366         Операция — ++MatchCount
368         Обновляет HitMatchCount операцией += с bHitSource ? 1 : 0
369         Обновляет MissMatchCount операцией += с !bHitSource ? 1 : 0
372       Обновляет NumHitsSource операцией += с bHitSource ? 1 : 0
373       Обновляет NumMissesSource операцией += с bHitSource ? 0 : 1
375       Обновляет NumHitsCoarse операцией += с bHitCoarse ? 1 : 0
376       Обновляет NumMissesCoarse операцией += с bHitCoarse ? 0 : 1
378       Обновляет ProbeHitCountSource операцией += с bHitSource ? 1 : 0
379       Обновляет ProbeHitCountCoarse операцией += с bHitCoarse ? 1 : 0
383   Объявляет — float ProbeOcclusionSource = float(ProbeHitCountSource) / float(ProbeRayCount);
384   Объявляет — float ProbeOcclusionCoarse = float(ProbeHitCountCoarse) / float(ProbeRayCount);
387 Вызывает UE_LOGF(LogStaticMesh, Log, "CoarseRepresentation accuracy = %.1f%% (%d / %d)", float(MatchCount) / float(RayCount) * 100.0f, MatchCount, RayCount)
388 Вызывает UE_LOGF(LogStaticMesh, Log, "Hit accuracy = %.1f%% (%d / %d)", float(HitMatchCount) / float(NumHitsSource) * 100.0f, HitMatchCount, NumHitsSource)
389 Вызывает UE_LOGF(LogStaticMesh, Log, "Miss accuracy = %.1f%% (%d / %d)", float(MissMatchCount) / float(NumMissesSource) * 100.0f, MissMatchCount, NumMissesSource)
390 Вызывает UE_LOGF(LogStaticMesh, Log, "Occlusion = %.1f%% / Source Occlusion = %.1f%%", float(NumHitsCoarse) / float(RayCount) * 100.0f, float(NumHitsSource) / float(RayCount) * 100.0f)
```

<a id="sym-959413"></a>

## Nanite::BuildCoarseRepresentation

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 395 · function

```
float Nanite::BuildCoarseRepresentation(const FClusterDAG & ClusterDAG,FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,FMeshDataSectionArray & Sections,uint8 & NumTexCoords,uint32 TargetNumTris,float TargetError,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings)
```

AST · строки 395–536

```
405 Записывает в TargetNumTris значение FMath::Max( TargetNumTris, 64u )
407 Объявляет — TArray< FClusterRef > Clusters;
408 Объявляет — TSet< uint32 > Groups;
409 Вызывает ClusterDAG.FindCut( Clusters, Groups, TargetNumTris, TargetError, 4096 )
411 Объявляет — FCluster CoarseRepresentation( ClusterDAG, Clusters );
415 Объявляет — const float OutError = CoarseRepresentation.SimplifyTriangles( ClusterDAG, TargetNumTris, TargetError, FMath::Min( TargetNumTris, 256u ), RayTracingFallbackBuildSettings );
417 Ветка препроцессора — #if NANITE_EVALUATE_COARSE_REPRESENTATION
419   Объявляет — FRayTracingScene CoarseRayTracingScene;
420   Вызывает CoarseRayTracingScene.AddCluster(CoarseRepresentation)
421   Вызывает rtcCommitScene(CoarseRayTracingScene.Scene)
423   Объявляет — TArray< FClusterRef > SourceClusters;
424   Объявляет — TSet< uint32 > SourceGroups;
425   Вызывает ClusterDAG.FindCut(SourceClusters, SourceGroups, 99999999, 0, 4096)
427   Объявляет — FCluster SourceRepresentation(ClusterDAG, SourceClusters);
429   Объявляет — FRayTracingScene SourceRayTracingScene;
430   Вызывает SourceRayTracingScene.AddCluster(SourceRepresentation)
431   Вызывает rtcCommitScene(SourceRayTracingScene.Scene)
433   Вызывает EvaluateCoarseRepresentation(SourceRayTracingScene, CoarseRayTracingScene, ClusterDAG.TotalBounds, &SourceRepresentation)
437 Объявляет — FMeshDataSectionArray OldSections = Sections;
439 Объявляет — const uint8 NumBoneInfluences = CoarseRepresentation.Verts.Format.NumBoneInfluences;
442 Записывает в NumTexCoords значение CoarseRepresentation.Verts.Format.NumTexCoords
445 Вызывает Verts.Empty(CoarseRepresentation.Verts.Num(), NumTexCoords, NumBoneInfluences)
447 Цикл — for( uint32 Iter = 0, Num = CoarseRepresentation.Verts.Num(); Iter < Num; ++Iter )
449   Вызывает Verts.Position.Emplace( CoarseRepresentation.Verts.GetPosition(Iter) )
450   Вызывает Verts.TangentX.Emplace( FVector3f::ZeroVector )
451   Вызывает Verts.TangentY.Emplace( FVector3f::ZeroVector )
452   Вызывает Verts.TangentZ.Emplace( CoarseRepresentation.Verts.GetNormal(Iter) )
454   Если ( CoarseRepresentation.Verts.Format.bHasCurveRadius )
456     Вызывает Verts.CurveRadius.Emplace( CoarseRepresentation.Verts.GetCurveRadius(Iter) )
459   Если ( NumTexCoords > 0 )
461     Объявляет — const FVector2f* UVs = CoarseRepresentation.Verts.GetUVs(Iter);
462     Цикл — for( uint32 UVIndex = 0; UVIndex < NumTexCoords; ++UVIndex )
464       Вызывает Verts.UVs[UVIndex].Emplace( UVs[UVIndex].ContainsNaN() ? FVector2f::ZeroVector : UVs[UVIndex] )
468   Если (NumBoneInfluences > 0)
470     Объявляет — const FVector2f* BoneInfluences = CoarseRepresentation.Verts.GetBoneInfluences(Iter);
471     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumBoneInfluences; ++InfluenceIndex)
473       Объявляет — const uint32 BoneIndex = (uint32)BoneInfluences[InfluenceIndex].X;
474       Объявляет — const float fBoneWeight = BoneInfluences[InfluenceIndex].Y;
475       Объявляет — const uint32 BoneWeight = FMath::RoundToInt(fBoneWeight);
477       Вызывает Verts.BoneIndices[InfluenceIndex].Emplace(uint16(BoneIndex))
478       Вызывает Verts.BoneWeights[InfluenceIndex].Emplace(uint16(BoneWeight))
482   Если ( CoarseRepresentation.Verts.Format.bHasColors )
484     Вызывает Verts.Color.Emplace( CoarseRepresentation.Verts.GetColor(Iter).ToFColor(false /* sRGB */) )
489 Вызывает CoarseRepresentation.BuildMaterialRanges()
490 Вызывает check( CoarseRepresentation.MaterialRanges.Num() <= OldSections.Num() )
493 Вызывает Sections.Reset( CoarseRepresentation.MaterialRanges.Num() )
494 Перебор — for( const FMeshDataSection& OldSection : OldSections )
498   Объявляет — const FMaterialRange* FoundRange = CoarseRepresentation.MaterialRanges.FindByPredicate( [&OldSection]( const FMaterialRange& Range ) { return Range.MaterialIndex == OldSection.MaterialIndex; } );
503   Если ( FoundRange )
506     Объявляет — FMeshDataSection Section( OldSection );
509     Записывает в Section.FirstIndex значение FoundRange->RangeStart * 3
510     Записывает в Section.NumTriangles значение FoundRange->RangeLength
511     Записывает в Section.MinVertexIndex значение TNumericLimits< uint32 >::Max()
512     Записывает в Section.MaxVertexIndex значение TNumericLimits< uint32 >::Min()
514     Цикл — for( uint32 TriIndex = FoundRange->RangeStart; TriIndex < FoundRange->RangeStart + FoundRange->RangeLength; TriIndex++ )
516       Цикл — for( int32 k = 0; k < 3; k++ )
518         Записывает в Section.MinVertexIndex значение FMath::Min( Section.MinVertexIndex, CoarseRepresentation.Indexes[ TriIndex * 3 + k ] )
519         Записывает в Section.MaxVertexIndex значение FMath::Max( Section.MaxVertexIndex, CoarseRepresentation.Indexes[ TriIndex * 3 + k ] )
523     Вызывает Sections.Add( Section )
526 Вызывает Swap( Indexes, CoarseRepresentation.Indexes )
529 Если ( !ClusterDAG.bHasTangents && NumTexCoords > 0 )
531   Объявляет — FMeshBuildVertexView VertexView = MakeMeshBuildVertexView(Verts);
532   Вызывает CalcTangents( VertexView, Indexes )
535 Возвращает OutError
```

<a id="sym-959414"></a>

## Nanite::BuildCoarseRepresentation::__anon863fd3100102

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 499 · function

```
Nanite::BuildCoarseRepresentation::__anon863fd3100102( const FMaterialRange& Range )
```

Лямбда AST · строки 499–499

```
499 Захват лямбды — [&OldSection]
499 Возвращает Range.MaterialIndex == OldSection.MaterialIndex
```

<a id="sym-959415"></a>

## Nanite::CalculateCompressedNaniteDiskSize

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 539 · function

```
void Nanite::CalculateCompressedNaniteDiskSize(FResources & Resources,int32 & OutUncompressedSize,int32 & OutCompressedSize)
```

AST · строки 539–549

```
541 Объявляет — TArray<uint8> Data;
542 Объявляет — FMemoryWriter Ar(Data, true);
543 Вызывает Resources.Serialize(Ar, nullptr, true)
544 Записывает в OutUncompressedSize значение Data.Num()
546 Объявляет — TArray<uint8> CompressedData;
547 Вызывает FOodleCompressedArray::CompressTArray(CompressedData, Data, FOodleDataCompression::ECompressor::Mermaid, FOodleDataCompression::ECompressionLevel::Optimal2)
548 Записывает в OutCompressedSize значение CompressedData.Num()
```

<a id="sym-959416"></a>

## Nanite::TessellateAndDisplace

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 552 · prototype

```
void Nanite::TessellateAndDisplace(FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,const FBounds3f & MeshBounds,const FMeshNaniteSettings & Settings)
```

[Разбор связанной реализации](symbols-0960.md#sym-959429)

<a id="sym-959417"></a>

## Nanite::PreprocessMesh

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 559 · function

```
void Nanite::PreprocessMesh(IBuilderModule::FInputMeshData & InputMeshData,const FMeshNaniteSettings & Settings)
```

AST · строки 559–573

```
563 Если ( Settings.DisplacementMaps.Num() && InputMeshData.TriangleCounts.Num() == 1 && Settings.TrimRelativeError != 0.0f )
565   Объявляет — uint32 Time0 = FPlatformTime::Cycles();
567   Вызывает TessellateAndDisplace( InputMeshData.Vertices, InputMeshData.TriangleIndices, InputMeshData.MaterialIndices, InputMeshData.VertexBounds, Settings )
568   Записывает в InputMeshData.TriangleCounts[0] значение InputMeshData.TriangleIndices.Num() / 3
570   Объявляет — uint32 Time1 = FPlatformTime::Cycles();
571   Вызывает UE_LOGF( LogStaticMesh, Log, "Adaptive tessellate [%.2fs], tris: %i", FPlatformTime::ToMilliseconds( Time1 - Time0 ) / 1000.0f, InputMeshData.TriangleCounts[0] )
```

<a id="sym-959418"></a>

## Nanite::BuildIntermediateResources

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 575 · function

```
bool Nanite::BuildIntermediateResources(FIntermediateResources & Resources,IBuilderModule::FInputMeshData & InputMeshData,FInputAssemblyData * InputAssemblyData,const FMeshNaniteSettings & Settings,bool bCanFreeInputMeshData,bool bAssemblyPart)
```

AST · строки 575–767

```
583 Вызывает PreprocessMesh( InputMeshData, Settings )
585 Объявляет — const bool bIsAssembly = InputAssemblyData != nullptr && InputAssemblyData->IsValid();
586 Если (InputMeshData.TriangleIndices.Num() == 0 && InputMeshData.CurveIndices.Num()==0 && !bIsAssembly)
588   Вызывает UE_LOGF(LogStaticMesh, Warning, "Failed to build Nanite mesh. Input has 0 triangles 0 curves.")
589   Возвращает false
595 Объявляет — int32 MaxMaterialIndex = INDEX_NONE;
596 Перебор — for (int32 MaterialIndex : InputMeshData.MaterialIndices)
598   Записывает в MaxMaterialIndex значение FMath::Max(MaxMaterialIndex, MaterialIndex)
601 Если (MaxMaterialIndex >= MaxSectionArraySize)
603   Вызывает UE_LOGF(LogStaticMesh, Warning, "Failed to build Nanite mesh: a primitive references material index %d, but a Nanite cluster supports " "at most %d materials. The mesh will render without Nanite. Reduce the number of materials to enable Nanite.", MaxMaterialIndex, MaxSectionArraySize)
607   Возвращает false
611 Записывает в Resources.Sections значение InputMeshData.Sections
612 Записывает в Resources.NumInputVertices значение InputMeshData.Vertices.Position.Num()
613 Записывает в Resources.NumInputTriangles значение InputMeshData.TriangleIndices.Num() / 3
614 Записывает в Resources.NumInputCurves значение InputMeshData.CurveIndices.Num()
615 Записывает в Resources.ResourceFlags значение 0x0
618 Вызывает check(InputMeshData.TriangleCounts.Num() == 0 || InputMeshData.CurveCounts.Num() == 0)
619 Если (InputMeshData.CurveCounts.Num() > 0)
622   Вызывает check(Settings.VoxelLevel == 0)
623   Вызывает check(Settings.ShapePreservation == ENaniteShapePreservation::None)
626 Объявляет — FClusterDAG::FSettings& DAGSettings = Resources.ClusterDAG.Settings;
627 Записывает в DAGSettings.ExtraVoxelLevels значение bAssemblyPart ? 0u : 2u
628 Записывает в DAGSettings.MaxEdgeLengthFactor значение Settings.MaxEdgeLengthFactor
629 Записывает в DAGSettings.NumRays значение FMath::Min( Settings.NumRays, 1024 )
630 Записывает в DAGSettings.VoxelLevel значение Settings.VoxelLevel
631 Записывает в DAGSettings.RayBackUp значение Settings.RayBackUp
632 Записывает в DAGSettings.ShapePreservation значение Settings.ShapePreservation
633 Записывает в DAGSettings.bLerpUVs значение Settings.bLerpUVs
634 Записывает в DAGSettings.bSeparable значение Settings.bSeparable
635 Записывает в DAGSettings.bVoxelNDF значение Settings.bVoxelNDF
636 Записывает в DAGSettings.bVoxelOpacity значение Settings.bVoxelOpacity
638 Если ( DAGSettings.NumRays > 1 )
639   Записывает в DAGSettings.NumRays значение ( DAGSettings.NumRays + 15 ) & ~15
641 Объявляет — FVertexFormat VertexFormat;
642 Записывает в VertexFormat.NumTexCoords значение (uint8)FMath::Min< uint32 >( InputMeshData.NumTexCoords, NANITE_MAX_UVS )
643 Записывает в VertexFormat.NumBoneInfluences значение InputMeshData.NumBoneInfluences
644 Записывает в VertexFormat.bHasTangents значение Settings.bExplicitTangents
645 Записывает в VertexFormat.bHasCurveRadius значение InputMeshData.Vertices.CurveRadius.Num() == InputMeshData.Vertices.Position.Num() && InputMeshData.CurveIndices.Num() > 0
646 Записывает в VertexFormat.bHasColors значение InputMeshData.Vertices.Color.Num() == InputMeshData.Vertices.Position.Num()
649 Объявляет — FConstMeshBuildVertexView VertexView = MakeConstMeshBuildVertexView(InputMeshData.Vertices);
651 Объявляет — uint32 BaseTriangle = 0;
652 Перебор — for (uint32 NumTriangles : InputMeshData.TriangleCounts)
654   Если (NumTriangles)
656     Вызывает Resources.ClusterDAG.AddMesh( VertexView, TArrayView< const uint32 >( &InputMeshData.TriangleIndices[BaseTriangle * 3], NumTriangles * 3 ), TArrayView< const int32 >( &InputMeshData.MaterialIndices[BaseTriangle], NumTriangles ), InputMeshData.VertexBounds, VertexFormat )
662   Иначе
664     Вызывает Resources.ClusterDAG.AddEmptyMesh()
666   Обновляет BaseTriangle операцией += с NumTriangles
669 Объявляет — uint32 BaseCurve = 0;
670 Перебор — for (uint32 NumCurves : InputMeshData.CurveCounts)
672   Если (NumCurves)
674     Вызывает Resources.ClusterDAG.AddCurves( VertexView, TArrayView< const FCurveIndex >( &InputMeshData.CurveIndices[BaseCurve], NumCurves ), TArrayView< const int32 >( &InputMeshData.MaterialIndices[BaseCurve], NumCurves ), InputMeshData.VertexBounds, VertexFormat )
680   Иначе
682     Вызывает Resources.ClusterDAG.AddEmptyMesh()
684   Обновляет BaseCurve операцией += с NumCurves
691 Если ( bCanFreeInputMeshData )
693   Вызывает InputMeshData.Vertices.Empty()
694   Вызывает InputMeshData.TriangleIndices.Empty()
695   Вызывает InputMeshData.CurveIndices.Empty()
697 Вызывает InputMeshData.MaterialIndices.Empty()
699 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
701   Возвращает false
704 Если (bIsAssembly)
706   Вызывает NANITE_BUILD_TIME_LOG_SCOPE(NaniteAssemblyBuild)
708   Если (!AddAssemblyParts(Resources, *InputAssemblyData))
710     Возвращает false
715 Вызывает NANITE_BUILD_TIME_LOG_SCOPE(Reduce)
716 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::DAG.Reduce)
718 Цикл — for( int32 MeshIndex = 0; MeshIndex < InputMeshData.TriangleCounts.Num(); MeshIndex++ )
720   Вызывает Resources.ClusterDAG.ReduceMesh( MeshIndex )
723 Цикл — for ( int32 CurvesIndex = 0; CurvesIndex < InputMeshData.CurveCounts.Num(); CurvesIndex++ )
725   Вызывает Resources.ClusterDAG.ReduceMesh( CurvesIndex )
729 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
731   Возвращает false
734 Если ( Settings.KeepPercentTriangles < 1.0f || Settings.TrimRelativeError > 0.0f )
736   Объявляет — int32 TargetNumTris = int32((float)Resources.NumInputTriangles * Settings.KeepPercentTriangles);
737   Объявляет — float TargetError = Settings.TrimRelativeError * 0.01f * FMath::Sqrt( FMath::Min( 2.0f * Resources.ClusterDAG.SurfaceArea, InputMeshData.VertexBounds.GetSurfaceArea() ) );
739   Объявляет — TArray< FClusterRef > Clusters;
740   Объявляет — TSet< uint32 > Groups;
741   Вызывает Resources.ClusterDAG.FindCut( Clusters, Groups, TargetNumTris, TargetError, 0 )
743   Перебор — for( auto& Group : Resources.ClusterDAG.Groups )
744     Записывает в Group.bTrimmed значение true
745   Перебор — for( uint32 GroupIndex : Groups )
746     Записывает в Resources.ClusterDAG.Groups[ GroupIndex ].bTrimmed значение false
748   Объявляет — uint32 NumVerts = 0;
749   Объявляет — uint32 NumTris = 0;
750   Перебор — for( FClusterRef ClusterRef : Clusters )
752     Объявляет — FCluster& Cluster = ClusterRef.GetCluster( Resources.ClusterDAG );
754     Записывает в Cluster.GeneratingGroupIndex значение MAX_uint32
755     Записывает в Cluster.EdgeLength значение -FMath::Abs( Cluster.EdgeLength )
756     Обновляет NumVerts операцией += с Cluster.Verts.Num()
757     Обновляет NumTris операцией += с Cluster.NumTris
760   Записывает в Resources.NumInputVertices значение FMath::Min( NumVerts, Resources.NumInputVertices )
761   Записывает в Resources.NumInputTriangles значение NumTris
763   Вызывает UE_LOGF( LogStaticMesh, Log, "Trimmed to %u tris", NumTris )
766 Возвращает true
```

<a id="sym-959419"></a>

## Nanite::BuildFallbackMesh

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 769 · function

```
void Nanite::BuildFallbackMesh(const FIntermediateResources & Intermediate,IBuilderModule::FInputMeshData & InputMeshData,const FInputAssemblyData * InputAssemblyData,const FMeshNaniteSettings & Settings,bool bFallbackIsReduced,IBuilderModule::FOutputMeshData & OutFallbackMeshData,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings=nullptr)
```

AST · строки 769–880

```
779 Объявляет — float FallbackPercentTriangles = Settings.FallbackPercentTriangles;
780 Объявляет — float FallbackRelativeError = Settings.FallbackRelativeError;
781 Если (RayTracingFallbackBuildSettings)
783   Записывает в FallbackPercentTriangles значение RayTracingFallbackBuildSettings->FallbackPercentTriangles
784   Записывает в FallbackRelativeError значение RayTracingFallbackBuildSettings->FallbackRelativeError
786 Объявляет — const uint32 FallbackTargetNumTris = uint32((float)Intermediate.NumInputTriangles * FallbackPercentTriangles);
787 Объявляет — const float FallbackTargetError = FallbackRelativeError * 0.01f * FMath::Sqrt( FMath::Min( 2.0f * Intermediate.ClusterDAG.SurfaceArea, Intermediate.ClusterDAG.TotalBounds.GetSurfaceArea() ) );
789 Объявляет — const uint32 FallbackStartTime = FPlatformTime::Cycles();
791 Если ( !bFallbackIsReduced )
793   Вызывает Swap(OutFallbackMeshData.Vertices, InputMeshData.Vertices)
794   Вызывает Swap(OutFallbackMeshData.TriangleIndices, InputMeshData.TriangleIndices)
795   Записывает в OutFallbackMeshData.Sections значение InputMeshData.Sections
797 Иначе
800   Объявляет — auto MergeSectionArray = [&Dest = OutFallbackMeshData.Sections]( const TConstArrayView<FMeshDataSection>& Other, const FMaterialRemapTable* Remap = nullptr) { for (const FMeshDataSection& OtherSection : Other) { const int32 MaterialIndex = Remap ? (*Remap)[OtherSection.MaterialIndex] : OtherSection.MaterialIndex; if (!Remap || !Dest.ContainsByPredicate([MaterialIndex](const FMeshDataSection& S) { return S.MaterialIndex == MaterialIndex; })) { FMeshDataSection& NewSection = Dest.Emplace_GetRef(); FMemory::Memzero(NewSection); NewSection.MaterialIndex = MaterialIndex; NewSection.FirstIndex = 0; NewSection.NumTriangles = 0; NewSection.MinVertexIndex = 0; NewSection.MaxVertexIndex = 0; } } };
821   Вызывает OutFallbackMeshData.Sections.Reset()
822   Вызывает MergeSectionArray(InputMeshData.Sections)
823   Если (InputAssemblyData)
825     Перебор — for (const FInputAssemblyData::FBuiltPartData& Part : InputAssemblyData->Parts)
827       Вызывает MergeSectionArray(Part.Resource->Sections, &Part.MaterialRemap)
831   Объявляет — FMeshDataSectionArray FallbackSections = OutFallbackMeshData.Sections;
832   Объявляет — const float ReductionError = BuildCoarseRepresentation( Intermediate.ClusterDAG, OutFallbackMeshData.Vertices, OutFallbackMeshData.TriangleIndices, FallbackSections, InputMeshData.NumTexCoords, FallbackTargetNumTris, FallbackTargetError, RayTracingFallbackBuildSettings );
845   Объявляет — uint64 HandledMaterials = 0;
846   Перебор — for (FMeshDataSection& Section : OutFallbackMeshData.Sections)
848     Объявляет — const uint64 MaterialBit = 1ull << uint64(Section.MaterialIndex);
849     Если ((HandledMaterials & MaterialBit) != 0ull)
855       Переходит к следующей итерации — continue;
859     Объявляет — const FMeshDataSection* FallbackSection = FallbackSections.FindByPredicate( [&Section](const FMeshDataSection& CoarseSectionIter) { return CoarseSectionIter.MaterialIndex == Section.MaterialIndex; });
865     Если (FallbackSection != nullptr)
868       Записывает в Section.FirstIndex значение FallbackSection->FirstIndex
869       Записывает в Section.NumTriangles значение FallbackSection->NumTriangles
870       Записывает в Section.MinVertexIndex значение FallbackSection->MinVertexIndex
871       Записывает в Section.MaxVertexIndex значение FallbackSection->MaxVertexIndex
874     Обновляет HandledMaterials операцией |= с MaterialBit
878 Объявляет — const uint32 FallbackEndTime = FPlatformTime::Cycles();
879 Вызывает UE_LOGF(LogStaticMesh, Log, "Fallback [%.2fs], num tris: %d", FPlatformTime::ToMilliseconds(FallbackEndTime - FallbackStartTime) / 1000.0f, OutFallbackMeshData.TriangleIndices.Num() / 3)
```

<a id="sym-959420"></a>

## Nanite::BuildFallbackMesh::__anon863fd3100202

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 803 · function

```
Nanite::BuildFallbackMesh::__anon863fd3100202( const TConstArrayView<FMeshDataSection>& Other, const FMaterialRemapTable* Remap = nullptr)
```

Лямбда AST · строки 803–819

```
800 Захват лямбды — [&Dest = OutFallbackMeshData.Sections]
804 Перебор — for (const FMeshDataSection& OtherSection : Other)
806   Объявляет — const int32 MaterialIndex = Remap ? (*Remap)[OtherSection.MaterialIndex] : OtherSection.MaterialIndex;
807   Если (!Remap || !Dest.ContainsByPredicate([MaterialIndex](const FMeshDataSection& S) { return S.MaterialIndex == MaterialIndex; }))
809     Объявляет — FMeshDataSection& NewSection = Dest.Emplace_GetRef();
810     Вызывает FMemory::Memzero(NewSection)
812     Записывает в NewSection.MaterialIndex значение MaterialIndex
813     Записывает в NewSection.FirstIndex значение 0
814     Записывает в NewSection.NumTriangles значение 0
815     Записывает в NewSection.MinVertexIndex значение 0
816     Записывает в NewSection.MaxVertexIndex значение 0
```

<a id="sym-959421"></a>

## Nanite::BuildFallbackMesh::__anon863fd3100202::__anon863fd3100302

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 807 · function

```
Nanite::BuildFallbackMesh::__anon863fd3100202::__anon863fd3100302(const FMeshDataSection& S)
```

Лямбда AST · строки 807–807

```
807 Захват лямбды — [MaterialIndex]
807 Возвращает S.MaterialIndex == MaterialIndex
```

<a id="sym-959422"></a>

## Nanite::BuildFallbackMesh::__anon863fd3100402

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 861 · function

```
Nanite::BuildFallbackMesh::__anon863fd3100402(const FMeshDataSection& CoarseSectionIter)
```

Лямбда AST · строки 861–863

```
860 Захват лямбды — [&Section]
862 Возвращает CoarseSectionIter.MaterialIndex == Section.MaterialIndex
```

<a id="sym-959423"></a>

## Nanite::FBuilderModule::BuildAssemblyPart

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 882 · function

```
FAssemblyPartResourceRef Nanite::FBuilderModule::BuildAssemblyPart(FInputMeshData & InputMeshData,const FMeshNaniteSettings & Settings)
```

AST · строки 882–897

```
886 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::BuildData)
887 Вызывает NANITE_BUILD_TIME_LOG_SCOPE(BuildAssemblyPart)
889 Объявляет — FAssemblyPartResourceRef Intermediate = MakeShared<FIntermediateResources, ESPMode::NotThreadSafe>();
891 Если (!BuildIntermediateResources(*Intermediate, InputMeshData, nullptr, Settings, true, true))
893   Возвращает nullptr
896 Возвращает MoveTemp(Intermediate)
```

<a id="sym-959424"></a>

## Nanite::FBuilderModule::Build

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 899 · function

```
bool Nanite::FBuilderModule::Build(FResources & Resources,IBuilderModule::FInputMeshData & InputMeshData,IBuilderModule::FOutputMeshData * OutFallbackMeshData,IBuilderModule::FOutputMeshData * OutRayTracingFallbackMeshData,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings,const FMeshNaniteSettings & Settings,FInputAssemblyData * InputAssemblyData)
```

AST · строки 899–1025

```
908 Вызывает NANITE_BUILD_TIME_LOG_SCOPE(NaniteBuild)
909 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::BuildData)
911 Объявляет — const bool bIsAssembly = InputAssemblyData != nullptr && InputAssemblyData->IsValid();
915 Объявляет — const bool bFallbackIsReduced = bIsAssembly || Settings.FallbackPercentTriangles < 1.0f || Settings.KeepPercentTriangles < 1.0f || Settings.FallbackRelativeError > 0.0f || Settings.TrimRelativeError > 0.0f;
922 Объявляет — const bool bRayTracingFallbackIsReduced = RayTracingFallbackBuildSettings != nullptr && (bIsAssembly || Settings.KeepPercentTriangles < 1.0f || Settings.TrimRelativeError > 0.0f || RayTracingFallbackBuildSettings->IsFallbackReduced());
929 Объявляет — const bool bCanFreeInputMeshData = bFallbackIsReduced && bRayTracingFallbackIsReduced;
931 Объявляет — FIntermediateResources Intermediate;
932 Если (!BuildIntermediateResources(Intermediate, InputMeshData, InputAssemblyData, Settings, bCanFreeInputMeshData, false))
934   Возвращает false
937 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
939   Возвращает false
942 Если (OutFallbackMeshData != nullptr)
944   Вызывает BuildFallbackMesh(Intermediate, InputMeshData, InputAssemblyData, Settings, bFallbackIsReduced, *OutFallbackMeshData)
947 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
949   Возвращает false
952 Если (OutRayTracingFallbackMeshData != nullptr)
954   Вызывает check(RayTracingFallbackBuildSettings)
956   Если (bRayTracingFallbackIsReduced || OutFallbackMeshData == nullptr || bFallbackIsReduced)
958     Вызывает BuildFallbackMesh(Intermediate, InputMeshData, InputAssemblyData, Settings, bRayTracingFallbackIsReduced, *OutRayTracingFallbackMeshData, RayTracingFallbackBuildSettings)
960   Иначе
964     Записывает в *OutRayTracingFallbackMeshData значение *OutFallbackMeshData
968 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
970   Возвращает false
973 Объявляет — uint32 TotalGPUSize;
975 Вызывает NANITE_BUILD_TIME_LOG_SCOPE(Encode)
977 Записывает в Resources.NumInputTriangles значение Intermediate.NumInputTriangles
978 Записывает в Resources.NumInputCurves значение Intermediate.NumInputCurves
979 Записывает в Resources.NumInputVertices значение Intermediate.NumInputVertices
980 Записывает в Resources.ResourceFlags значение Intermediate.ResourceFlags
982 Объявляет — const uint32 NumMeshes = InputMeshData.TriangleCounts.Num() ? InputMeshData.TriangleCounts.Num() : InputMeshData.CurveCounts.Num();
983 Вызывает check(InputMeshData.TriangleCounts.Num()==0 || InputMeshData.CurveCounts.Num()==0)
984 Вызывает check(NumMeshes)
986 Объявляет — const bool bSuccess = Encode(Resources, Intermediate.ClusterDAG, Settings, NumMeshes, &TotalGPUSize);
987 Если (!bSuccess)
989   Вызывает UE_LOGF(LogStaticMesh, Warning, "Failed to build Nanite mesh. An internal limitation was exceeded while encoding.")
990   Возвращает false
994 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
996   Возвращает false
999 Ветка препроцессора — #if NANITE_STRIP_DATA
1000   Записывает в Resources значение FResources()
1003 Ветка препроцессора — #if NANITE_LOG_COMPRESSED_SIZES
1004   Объявляет — int32 UncompressedSize, CompressedSize;
1005   Вызывает CalculateCompressedNaniteDiskSize(Resources, UncompressedSize, CompressedSize)
1006   Вызывает UE_LOGF(LogStaticMesh, Log, "Compressed size: %.2fMB -> %.2fMB", UncompressedSize / 1048576.0f, CompressedSize / 1048576.0f)
1009   Объявляет — static FCriticalSection CriticalSection;
1010   Объявляет — FScopeLock Lock(&CriticalSection);
1011   Объявляет — static uint32 TotalMeshes = 0;
1012   Объявляет — static uint64 TotalMeshUncompressedSize = 0;
1013   Объявляет — static uint64 TotalMeshCompressedSize = 0;
1014   Объявляет — static uint64 TotalMeshGPUSize = 0;
1016   Операция — TotalMeshes++
1017   Обновляет TotalMeshUncompressedSize операцией += с UncompressedSize
1018   Обновляет TotalMeshCompressedSize операцией += с CompressedSize
1019   Обновляет TotalMeshGPUSize операцией += с TotalGPUSize
1020   Вызывает UE_LOGF(LogStaticMesh, Log, "Total: %d Meshes, GPU: %.2fMB, Uncompressed: %.2fMB, Compressed: %.2fMB", TotalMeshes, TotalMeshGPUSize / 1048576.0f, TotalMeshUncompressedSize / 1048576.0f, TotalMeshCompressedSize / 1048576.0f)
1024 Возвращает true
```

<a id="sym-959425"></a>

## Nanite::FBuilderModule::BuildMaterialIndices

Source/Developer/NaniteBuilder/Private/NaniteBuilder.cpp, строка 1027 · function

```
bool Nanite::FBuilderModule::BuildMaterialIndices(const FMeshDataSectionArray & SectionArray,const uint32 TriangleCount,TArray<int32> & OutMaterialIndices)
```

AST · строки 1027–1072

```
1029 Если (SectionArray.IsEmpty() || SectionArray.Num() > MaxSectionArraySize)
1031   Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to build Nanite data: the mesh has %d sections, but Nanite supports at most %d. " "The mesh will render without Nanite. Reduce the number of material sections to enable Nanite.", SectionArray.Num(), MaxSectionArraySize)
1035   Возвращает false
1040 Перебор — for (const FMeshDataSection& Section : SectionArray)
1042   Если (Section.MaterialIndex >= MaxSectionArraySize)
1044     Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to build Nanite data: a mesh section references material index %d, but Nanite supports at most " "%d materials per mesh. The mesh will render without Nanite. Reduce the number of materials (or remap " "sections to material indices below %d) to enable Nanite.", Section.MaterialIndex, MaxSectionArraySize, MaxSectionArraySize)
1049     Возвращает false
1054 Вызывает OutMaterialIndices.Reset(TriangleCount)
1056 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::BuildSections)
1057 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionArray.Num(); SectionIndex++)
1059   Объявляет — const FMeshDataSection& Section = SectionArray[SectionIndex];
1060   Вызывает checkSlow(Section.MaterialIndex != INDEX_NONE)
1061   Цикл — for (uint32 Tri = 0; Tri < Section.NumTriangles; ++Tri)
1063     Вызывает OutMaterialIndices.Add(Section.MaterialIndex)
1069 Вызывает check(OutMaterialIndices.Num() == TriangleCount)
1071 Возвращает true
```

<a id="sym-959426"></a>

## Nanite::GetDisplacement

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 18 · function

```
FVector3f Nanite::GetDisplacement(const FVector3f & Barycentrics,const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,int32 MaterialIndex,int32 UVIndex,TArrayView<FDisplacementMap> DisplacementMaps)
```

AST · строки 18–43

```
27 Объявляет — FVector2f UV;
28 Записывает в UV значение Vert0.UVs[ UVIndex ] * Barycentrics.X
29 Обновляет UV операцией += с Vert1.UVs[ UVIndex ] * Barycentrics.Y
30 Обновляет UV операцией += с Vert2.UVs[ UVIndex ] * Barycentrics.Z
32 Объявляет — FVector3f Normal;
33 Записывает в Normal значение Vert0.TangentZ * Barycentrics.X
34 Обновляет Normal операцией += с Vert1.TangentZ * Barycentrics.Y
35 Обновляет Normal операцией += с Vert2.TangentZ * Barycentrics.Z
36 Вызывает Normal.Normalize()
38 Объявляет — float Displacement = 0.0f;
39 Если ( DisplacementMaps.IsValidIndex( MaterialIndex ) )
40   Записывает в Displacement значение DisplacementMaps[ MaterialIndex ].Sample( UV )
42 Возвращает Normal * Displacement
```

<a id="sym-959427"></a>

## Nanite::GetErrorBounds

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 45 · function

```
FVector2f Nanite::GetErrorBounds(const FVector3f Barycentrics[3],const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,const FVector3f & Displacement0,const FVector3f & Displacement1,const FVector3f & Displacement2,int32 MaterialIndex,int32 UVIndex,TArrayView<FDisplacementMap> DisplacementMaps)
```

AST · строки 45–99

```
57 Объявляет — float MinBarycentric0 = FMath::Min3( Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X );
58 Объявляет — float MaxBarycentric0 = FMath::Max3( Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X );
60 Объявляет — float MinBarycentric1 = FMath::Min3( Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y );
61 Объявляет — float MaxBarycentric1 = FMath::Max3( Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y );
63 Объявляет — TAffine< float, 2 > Barycentric0( MinBarycentric0, MaxBarycentric0, 0 );
64 Объявляет — TAffine< float, 2 > Barycentric1( MinBarycentric1, MaxBarycentric1, 1 );
65 Объявляет — TAffine< float, 2 > Barycentric2 = TAffine< float, 2 >( 1.0f ) - Barycentric0 - Barycentric1;
67 Объявляет — TAffine< FVector3f, 2 > LerpedDisplacement;
68 Записывает в LerpedDisplacement значение TAffine< FVector3f, 2 >( Displacement0 ) * Barycentric0
69 Обновляет LerpedDisplacement операцией += с TAffine< FVector3f, 2 >( Displacement1 ) * Barycentric1
70 Обновляет LerpedDisplacement операцией += с TAffine< FVector3f, 2 >( Displacement2 ) * Barycentric2
72 Объявляет — TAffine< FVector3f, 2 > Normal;
73 Записывает в Normal значение TAffine< FVector3f, 2 >( Vert0.TangentZ ) * Barycentric0
74 Обновляет Normal операцией += с TAffine< FVector3f, 2 >( Vert1.TangentZ ) * Barycentric1
75 Обновляет Normal операцией += с TAffine< FVector3f, 2 >( Vert2.TangentZ ) * Barycentric2
76 Записывает в Normal значение Normalize( Normal )
78 Объявляет — FVector2f MinUV = { MAX_flt, MAX_flt };
79 Объявляет — FVector2f MaxUV = { -MAX_flt, -MAX_flt };
80 Цикл — for( int k = 0; k < 3; k++ )
82   Объявляет — FVector2f UV;
83   Записывает в UV значение Vert0.UVs[ UVIndex ] * Barycentrics[k].X
84   Обновляет UV операцией += с Vert1.UVs[ UVIndex ] * Barycentrics[k].Y
85   Обновляет UV операцией += с Vert2.UVs[ UVIndex ] * Barycentrics[k].Z
87   Записывает в MinUV значение FVector2f::Min( MinUV, UV )
88   Записывает в MaxUV значение FVector2f::Max( MaxUV, UV )
91 Объявляет — FVector2f DisplacementBounds( 0.0f, 0.0f );
92 Если ( DisplacementMaps.IsValidIndex( MaterialIndex ) )
93   Записывает в DisplacementBounds значение DisplacementMaps[ MaterialIndex ].Sample( MinUV, MaxUV )
95 Объявляет — TAffine< float, 2 > Displacement( DisplacementBounds.X, DisplacementBounds.Y );
96 Объявляет — TAffine< float, 2 > Error = ( Normal * Displacement - LerpedDisplacement ).SizeSquared();
98 Возвращает FVector2f( Error.GetMin(), Error.GetMax() )
```

<a id="sym-959428"></a>

## Nanite::GetNumSamples

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 101 · function

```
int32 Nanite::GetNumSamples(const FVector3f Barycentrics[3],const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,int32 MaterialIndex,int32 UVIndex,TArrayView<FDisplacementMap> DisplacementMaps)
```

AST · строки 101–138

```
110 Если ( DisplacementMaps.IsValidIndex( MaterialIndex ) )
112   Объявляет — FVector2f UVs[3];
113   Цикл — for( int k = 0; k < 3; k++ )
115     Записывает в UVs[k] значение Vert0.UVs[ UVIndex ] * Barycentrics[k].X
116     Обновляет UVs[k] операцией += с Vert1.UVs[ UVIndex ] * Barycentrics[k].Y
117     Обновляет UVs[k] операцией += с Vert2.UVs[ UVIndex ] * Barycentrics[k].Z
119     Обновляет UVs[k].X операцией *= с (float)DisplacementMaps[ MaterialIndex ].GetSizeX()
120     Обновляет UVs[k].Y операцией *= с (float)DisplacementMaps[ MaterialIndex ].GetSizeY()
123   Объявляет — FVector2f Edge01 = UVs[1] - UVs[0];
124   Объявляет — FVector2f Edge12 = UVs[2] - UVs[1];
125   Объявляет — FVector2f Edge20 = UVs[0] - UVs[2];
127   Объявляет — float MaxEdgeLength = FMath::Sqrt( FMath::Max3( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() ) );
132   Объявляет — float AreaInTexels = FMath::Abs( 0.5f * ( Edge01 ^ Edge12 ) );
134   Возвращает FMath::CeilToInt( FMath::Max( MaxEdgeLength, AreaInTexels ) )
137 Возвращает 1
```

<a id="sym-959429"></a>

## Nanite::TessellateAndDisplace

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 140 · function

```
void Nanite::TessellateAndDisplace(FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,const FBounds3f & MeshBounds,const FMeshNaniteSettings & Settings)
```

AST · строки 140–299

```
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite::Build::TessellateAndDisplace)
149 Объявляет — float SurfaceArea = 0.0f;
150 Цикл — for( int32 TriIndex = 0; TriIndex < MaterialIndexes.Num(); TriIndex++ )
152   Объявляет — auto& Vert0Position = Verts.Position[ Indexes[ TriIndex * 3 + 0 ] ];
153   Объявляет — auto& Vert1Position = Verts.Position[ Indexes[ TriIndex * 3 + 1 ] ];
154   Объявляет — auto& Vert2Position = Verts.Position[ Indexes[ TriIndex * 3 + 2 ] ];
156   Объявляет — FVector3f Edge01 = Vert1Position - Vert0Position;
157   Объявляет — FVector3f Edge12 = Vert2Position - Vert1Position;
158   Объявляет — FVector3f Edge20 = Vert0Position - Vert2Position;
160   Обновляет SurfaceArea операцией += с 0.5f * ( Edge01 ^ Edge20 ).Size()
163 Объявляет — float TargetError = Settings.TrimRelativeError * 0.01f * FMath::Sqrt( FMath::Min( 2.0f * SurfaceArea, MeshBounds.GetSurfaceArea() ) );
166 Обновляет TargetError операцией *= с 1.5f
168 Объявляет — TArray< FDisplacementMap > DisplacementMaps;
169 Перебор — for( auto& DisplacementMap : Settings.DisplacementMaps )
171   Если ( DisplacementMap.Texture )
173     Если ( IsValid( DisplacementMap.Texture ) && DisplacementMap.Texture->Source.IsValid() )
175       Объявляет — FImage FirstMipImage;
176       Если ( DisplacementMap.Texture->Source.GetMipImage( FirstMipImage, 0 ) )
178         Вызывает DisplacementMaps.Add( FDisplacementMap( MoveTemp( FirstMipImage.RawData ), FImageCoreUtils::ConvertToTextureSourceFormat(FirstMipImage.Format), FirstMipImage.SizeX, FirstMipImage.SizeY, DisplacementMap.Magnitude, DisplacementMap.Center, DisplacementMap.Texture->AddressX, DisplacementMap.Texture->AddressY ) )
188       Иначе
191         Вызывает checkNoEntry()
194     Иначе
197       Вызывает checkNoEntry()
200   Иначе
202     Вызывает DisplacementMaps.AddDefaulted()
206 Объявляет — TArray< FLerpVert > LerpVerts;
207 Вызывает LerpVerts.AddUninitialized( Verts.Position.Num() )
208 Цикл — for( int i = 0; i < Verts.Position.Num(); i++ )
209   Записывает в LerpVerts[i] значение MakeStaticMeshVertex(Verts, i)
211 Вызывает AdaptiveTessellation::TessellateAdaptive( LerpVerts, Indexes, MaterialIndexes, TargetError, TargetError, true, [&](const FVector3f& Barycentrics, const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex ) { return GetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps ); }, [&](const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, const FVector3f& Displacement0, const FVector3f& Displacement1, const FVector3f& Displacement2, int32 MaterialIndex ) { return GetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps ); }, [&](const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex ) { return GetNumSamples( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps ); } )
265 Вызывает check(Verts.CurveRadius.Num() == 0)
267 Объявляет — const bool bHasVertexColor = Verts.Color.Num() > 0;
269 Вызывает Verts.Position.SetNumUninitialized(LerpVerts.Num())
270 Вызывает Verts.TangentX.SetNumUninitialized(LerpVerts.Num())
271 Вызывает Verts.TangentY.SetNumUninitialized(LerpVerts.Num())
272 Вызывает Verts.TangentZ.SetNumUninitialized(LerpVerts.Num())
274 Цикл — for (int32 UVCoord = 0; UVCoord < Verts.UVs.Num(); ++UVCoord)
276   Вызывает Verts.UVs[UVCoord].SetNumUninitialized(LerpVerts.Num())
279 Вызывает Verts.Color.SetNumUninitialized(bHasVertexColor ? LerpVerts.Num() : 0)
281 Цикл — for (int32 LerpIndex = 0; LerpIndex < LerpVerts.Num(); ++LerpIndex)
283   Объявляет — const FLerpVert& LerpVert = LerpVerts[LerpIndex];
284   Записывает в Verts.Position[LerpIndex] значение LerpVert.Position
285   Записывает в Verts.TangentX[LerpIndex] значение LerpVert.TangentX
286   Записывает в Verts.TangentY[LerpIndex] значение LerpVert.TangentY
287   Записывает в Verts.TangentZ[LerpIndex] значение LerpVert.TangentZ
289   Цикл — for (int32 UVCoord = 0; UVCoord < Verts.UVs.Num(); ++UVCoord)
291     Записывает в Verts.UVs[UVCoord][LerpIndex] значение LerpVert.UVs[UVCoord]
294   Если (bHasVertexColor)
296     Записывает в Verts.Color[LerpIndex] значение LerpVert.Color.ToFColor(false)
```

<a id="sym-959430"></a>

## Nanite::TessellateAndDisplace::__anon79122f6e0102

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 217 · function

```
Nanite::TessellateAndDisplace::__anon79122f6e0102(const FVector3f& Barycentrics, const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex )
```

Лямбда AST · строки 217–226

```
212 Захват лямбды — [&]
218 Возвращает GetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps )
```

<a id="sym-959431"></a>

## Nanite::TessellateAndDisplace::__anon79122f6e0202

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 235 · function

```
Nanite::TessellateAndDisplace::__anon79122f6e0202(const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, const FVector3f& Displacement0, const FVector3f& Displacement1, const FVector3f& Displacement2, int32 MaterialIndex )
```

Лямбда AST · строки 235–247

```
227 Захват лямбды — [&]
236 Возвращает GetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps )
```

<a id="sym-959432"></a>

## Nanite::TessellateAndDisplace::__anon79122f6e0302

Source/Developer/NaniteBuilder/Private/NaniteDisplace.cpp, строка 253 · function

```
Nanite::TessellateAndDisplace::__anon79122f6e0302(const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex )
```

Лямбда AST · строки 253–262

```
248 Захват лямбды — [&]
254 Возвращает GetNumSamples( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, Settings.DisplacementUVChannel, DisplacementMaps )
```

<a id="sym-959433"></a>

## Nanite::FRay1::SetRay

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 18 · function

```
void Nanite::FRay1::SetRay(FVector3f Origin,FVector3f Direction,FVector2f Time)
```

AST · строки 18–32

```
20 Записывает в ray.org_x значение Origin.X
21 Записывает в ray.org_y значение Origin.Y
22 Записывает в ray.org_z значение Origin.Z
23 Записывает в ray.dir_x значение Direction.X
24 Записывает в ray.dir_y значение Direction.Y
25 Записывает в ray.dir_z значение Direction.Z
26 Записывает в ray.tnear значение Time[0]
27 Записывает в ray.tfar значение Time[1]
28 Записывает в ray.mask значение 0xFFFFFFFF
29 Записывает в hit.geomID значение RTC_INVALID_GEOMETRY_ID
30 Записывает в hit.primID значение RTC_INVALID_GEOMETRY_ID
31 Записывает в hit.instID[0] значение RTC_INVALID_GEOMETRY_ID
```

<a id="sym-959434"></a>

## Nanite::TRayN::SetRay

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 38 · function

```
void Nanite::TRayN::SetRay(uint32 Index,FVector3f Origin,FVector3f Direction,FVector2f Time)
```

AST · строки 38–52

```
40 Записывает в this->ray.org_x[ Index ] значение Origin.X
41 Записывает в this->ray.org_y[ Index ] значение Origin.Y
42 Записывает в this->ray.org_z[ Index ] значение Origin.Z
43 Записывает в this->ray.dir_x[ Index ] значение Direction.X
44 Записывает в this->ray.dir_y[ Index ] значение Direction.Y
45 Записывает в this->ray.dir_z[ Index ] значение Direction.Z
46 Записывает в this->ray.tnear[ Index ] значение Time[0]
47 Записывает в this->ray.tfar [ Index ] значение Time[1]
48 Записывает в this->ray.mask [ Index ] значение 0xFFFFFFFF
49 Записывает в this->hit.geomID[ Index ] значение RTC_INVALID_GEOMETRY_ID
50 Записывает в this->hit.primID[ Index ] значение RTC_INVALID_GEOMETRY_ID
51 Записывает в this->hit.instID[0][ Index ] значение RTC_INVALID_GEOMETRY_ID
```

<a id="sym-959435"></a>

## Nanite::FRayTracingScene::AddCluster

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 68 · prototype

```
uint32 Nanite::FRayTracingScene::AddCluster(RTCDevice Device,RTCScene Scene,const FCluster & Cluster)
```

[Разбор связанной реализации](symbols-0960.md#sym-959447)

<a id="sym-959436"></a>

## Nanite::FRayTracingScene::AddInstance

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 69 · prototype

```
uint32 Nanite::FRayTracingScene::AddInstance(RTCDevice Device,RTCScene Scene,RTCScene InstancedScene,const FMatrix44f & Transform)
```

[Разбор связанной реализации](symbols-0960.md#sym-959448)

<a id="sym-959437"></a>

## Nanite::FRayTracingScene::FRayTracingScene

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 72 · prototype

```
Nanite::FRayTracingScene::FRayTracingScene()
```

[Разбор связанной реализации](symbols-0960.md#sym-959450)

<a id="sym-959438"></a>

## Nanite::FRayTracingScene::~FRayTracingScene

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 73 · prototype

```
Nanite::FRayTracingScene::~FRayTracingScene()
```

[Разбор связанной реализации](symbols-0960.md#sym-959451)

<a id="sym-959439"></a>

## Nanite::FRayTracingScene::AddCluster

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 75 · prototype

```
void Nanite::FRayTracingScene::AddCluster(const FCluster & Cluster)
```

[Разбор связанной реализации](symbols-0960.md#sym-959452)

<a id="sym-959440"></a>

## Nanite::FRayTracingScene::AddInstance

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 76 · prototype

```
void Nanite::FRayTracingScene::AddInstance(RTCScene InstancedScene,const FMatrix44f & Transform,uint32 InstanceIndex,uint32 ClusterOffset)
```

[Разбор связанной реализации](symbols-0960.md#sym-959453)

<a id="sym-959441"></a>

## Nanite::FRayTracingScene::Intersect1

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 78 · function

```
void Nanite::FRayTracingScene::Intersect1(FRay1 & Ray) const
```

AST · строки 78–87

```
80 Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
81   Вызывает rtcIntersect1( Scene, &Ray )
82   Ветка препроцессора — #else
83     Объявляет — RTCIntersectContext Context;
84     Вызывает rtcInitIntersectContext( &Context )
85     Вызывает rtcIntersect1( Scene, &Context, &Ray )
```

<a id="sym-959442"></a>

## Nanite::FRayTracingScene::Intersect16

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 89 · function

```
void Nanite::FRayTracingScene::Intersect16(FRay16 & Ray) const
```

AST · строки 89–101

```
91 Объявляет — int Valid[16];
92 Вызывает FMemory::Memset( Valid, 0xff )
94 Ветка препроцессора — #if USE_EMBREE_MAJOR_VERSION >= 4
95   Вызывает rtcIntersect16( Valid, Scene, &Ray )
96   Ветка препроцессора — #else
97     Объявляет — RTCIntersectContext Context;
98     Вызывает rtcInitIntersectContext( &Context )
99     Вызывает rtcIntersect16( Valid, Scene, &Context, &Ray )
```

<a id="sym-959443"></a>

## Nanite::FRayTracingScene::GetHit

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 103 · function

```
bool Nanite::FRayTracingScene::GetHit(const FRay1 & Ray,uint32 & HitInstanceIndex,uint32 & HitClusterIndex,uint32 & HitTriIndex,FVector3f & HitBarycentrics) const
```

AST · строки 103–125

```
105 Если ( Ray.hit.geomID != RTC_INVALID_GEOMETRY_ID )
107   Записывает в HitInstanceIndex значение ~0u
108   Записывает в HitClusterIndex значение Ray.hit.geomID
109   Записывает в HitTriIndex значение Ray.hit.primID
110   Записывает в HitBarycentrics.X значение 1.0f - Ray.hit.u - Ray.hit.v
111   Записывает в HitBarycentrics.Y значение Ray.hit.u
112   Записывает в HitBarycentrics.Z значение Ray.hit.v
114   Если ( Ray.hit.instID[0] != RTC_INVALID_GEOMETRY_ID )
116     Объявляет — const FIntVector2& Instance = InstanceMap.FindChecked( Ray.hit.instID[0] );
117     Записывает в HitInstanceIndex значение Instance.X
118     Обновляет HitClusterIndex операцией += с Instance.Y
121   Возвращает true
124 Возвращает false
```

<a id="sym-959444"></a>

## Nanite::FRayTracingScene::GetHit

Source/Developer/NaniteBuilder/Private/NaniteRayTracingScene.h, строка 128 · function

```
bool Nanite::FRayTracingScene::GetHit(const TRayN<T> & Ray,uint32 Index,uint32 & HitInstanceIndex,uint32 & HitClusterIndex,uint32 & HitTriIndex,FVector3f & HitBarycentrics) const
```

AST · строки 128–150

```
130 Если ( Ray.hit.geomID[ Index ] != RTC_INVALID_GEOMETRY_ID )
132   Записывает в HitInstanceIndex значение ~0u
133   Записывает в HitClusterIndex значение Ray.hit.geomID[ Index ]
134   Записывает в HitTriIndex значение Ray.hit.primID[ Index ]
135   Записывает в HitBarycentrics.X значение 1.0f - Ray.hit.u[ Index ] - Ray.hit.v[ Index ]
136   Записывает в HitBarycentrics.Y значение Ray.hit.u[ Index ]
137   Записывает в HitBarycentrics.Z значение Ray.hit.v[ Index ]
139   Если ( Ray.hit.instID[0][ Index ] != RTC_INVALID_GEOMETRY_ID )
141     Объявляет — const FIntVector2& Instance = InstanceMap.FindChecked( Ray.hit.instID[0][ Index ] );
142     Записывает в HitInstanceIndex значение Instance.X
143     Обновляет HitClusterIndex операцией += с Instance.Y
146   Возвращает true
149 Возвращает false
```

<a id="sym-959445"></a>

## Nanite::LLM_DECLARE_TAG

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 10 · prototype

```
Nanite::LLM_DECLARE_TAG(Embree)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-959446"></a>

## Nanite::EmbreeMemoryMonitorRTScene

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 13 · function

```
bool Nanite::EmbreeMemoryMonitorRTScene(void * userPtr,ssize_t bytes,bool post)
```

AST · строки 13–19

```
15 Вызывает LLM_SCOPE_BYTAG(Embree)
16 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Default, static_cast<int64>(bytes)))
18 Возвращает true
```

<a id="sym-959447"></a>

## Nanite::FRayTracingScene::AddCluster

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 21 · function

```
uint32 Nanite::FRayTracingScene::AddCluster(RTCDevice Device,RTCScene Scene,const FCluster & Cluster)
```

AST · строки 21–33

```
23 Объявляет — RTCGeometry Geom = rtcNewGeometry( Device, RTC_GEOMETRY_TYPE_TRIANGLE );
25 Вызывает rtcSetSharedGeometryBuffer( Geom, RTC_BUFFER_TYPE_VERTEX, 0, RTC_FORMAT_FLOAT3, Cluster.Verts.Array.GetData(), 0, Cluster.Verts.GetVertSize() * sizeof( float ), Cluster.Verts.Num() )
26 Вызывает rtcSetSharedGeometryBuffer( Geom, RTC_BUFFER_TYPE_INDEX, 0, RTC_FORMAT_UINT3, Cluster.Indexes.GetData(), 0, 3 * sizeof( uint32 ), Cluster.NumTris )
27 Вызывает rtcCommitGeometry( Geom )
29 Объявляет — uint32 geomID = rtcAttachGeometry( Scene, Geom );
31 Вызывает rtcReleaseGeometry( Geom )
32 Возвращает geomID
```

<a id="sym-959448"></a>

## Nanite::FRayTracingScene::AddInstance

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 35 · function

```
uint32 Nanite::FRayTracingScene::AddInstance(RTCDevice Device,RTCScene Scene,RTCScene InstancedScene,const FMatrix44f & Transform)
```

AST · строки 35–47

```
37 Объявляет — RTCGeometry Geom = rtcNewGeometry( Device, RTC_GEOMETRY_TYPE_INSTANCE );
39 Вызывает rtcSetGeometryInstancedScene( Geom, InstancedScene )
40 Вызывает rtcSetGeometryTransform( Geom, 0, RTC_FORMAT_FLOAT4X4_COLUMN_MAJOR, (const float*)Transform.M )
41 Вызывает rtcCommitGeometry( Geom )
43 Объявляет — uint32 geomID = rtcAttachGeometry( Scene, Geom );
45 Вызывает rtcReleaseGeometry( Geom )
46 Возвращает geomID
```

<a id="sym-959449"></a>

## Nanite::EmbreeErrorFunc

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 49 · function

```
void Nanite::EmbreeErrorFunc(void * userPtr,RTCError error,const char * str)
```

AST · строки 49–52

```
51 Вызывает checkf( 0, TEXT("Embree error %d: %hs"), error, str )
```

<a id="sym-959450"></a>

## Nanite::FRayTracingScene::FRayTracingScene

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 54 · function

```
Nanite::FRayTracingScene::FRayTracingScene()
```

AST · строки 54–62

```
56 Записывает в Device значение rtcNewDevice( NULL )
57 Вызывает LLM_IF_ENABLED(rtcSetDeviceMemoryMonitorFunction(Device, EmbreeMemoryMonitorRTScene, NULL))
59 Записывает в Scene значение rtcNewScene( Device )
61 Вызывает rtcSetDeviceErrorFunction( Device, EmbreeErrorFunc, NULL )
```

<a id="sym-959451"></a>

## Nanite::FRayTracingScene::~FRayTracingScene

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 64 · function

```
Nanite::FRayTracingScene::~FRayTracingScene()
```

AST · строки 64–68

```
66 Вызывает rtcReleaseScene( Scene )
67 Вызывает rtcReleaseDevice( Device )
```

<a id="sym-959452"></a>

## Nanite::FRayTracingScene::AddCluster

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 70 · function

```
void Nanite::FRayTracingScene::AddCluster(const FCluster & Cluster)
```

Передаёт управление AddCluster с аргументами  Device, Scene, Cluster . Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает AddCluster( Device, Scene, Cluster )
```

<a id="sym-959453"></a>

## Nanite::FRayTracingScene::AddInstance

Source/Developer/NaniteBuilder/Private/NaniteRaytracingScene.cpp, строка 75 · function

```
void Nanite::FRayTracingScene::AddInstance(RTCScene InstancedScene,const FMatrix44f & Transform,uint32 InstanceIndex,uint32 ClusterOffset)
```

AST · строки 75–80

```
77 Объявляет — uint32 geomID = AddInstance( Device, Scene, InstancedScene, Transform );
79 Вызывает InstanceMap.Add( geomID, FIntVector2( InstanceIndex, ClusterOffset ) )
```

<a id="sym-959454"></a>

## Nanite::FInputAssemblyData::IsValid

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 34 · function

```
bool Nanite::FInputAssemblyData::IsValid() const
```

AST · строки 34–34

```
34 Возвращает Nodes.Num() > 0 && Parts.Num() > 0
```

<a id="sym-959455"></a>

## Nanite::FRayTracingFallbackBuildSettings::IsFallbackReduced

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 56 · function

```
bool Nanite::FRayTracingFallbackBuildSettings::IsFallbackReduced() const
```

AST · строки 56–61

```
58 Возвращает FallbackPercentTriangles < 1.0f || FallbackRelativeError > 0.0f || FoliageOverOcclusionBias > 0.0f
```

<a id="sym-959456"></a>

## Nanite::IBuilderModule::Get

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 73 · function

```
IBuilderModule & Nanite::IBuilderModule::Get()
```

Границы Ctags · строки 73–76

```
75 Возвращает FModuleManager::LoadModuleChecked<IBuilderModule>("NaniteBuilder")
```

<a id="sym-959457"></a>

## Nanite::IBuilderModule::IsAvailable

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 83 · function

```
bool Nanite::IBuilderModule::IsAvailable()
```

AST · строки 83–86

```
85 Возвращает FModuleManager::Get().IsModuleLoaded("NaniteBuilder")
```

<a id="sym-959458"></a>

## Nanite::IBuilderModule::GetVersionString

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 88 · prototype

```
const FString & Nanite::IBuilderModule::GetVersionString() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-959459"></a>

## Nanite::IBuilderModule::BuildAssemblyPart

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 115 · function

```
FAssemblyPartResourceRef Nanite::IBuilderModule::BuildAssemblyPart(FInputMeshData & InputMeshData,const FMeshNaniteSettings & Settings)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–120

```
119 Возвращает nullptr
```

<a id="sym-959460"></a>

## Nanite::IBuilderModule::Build

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 122 · function

```
bool Nanite::IBuilderModule::Build(FResources & Resources,FInputMeshData & InputMeshData,FOutputMeshData * OutFallbackMeshData,FOutputMeshData * OutRayTracingFallbackMeshData,const FRayTracingFallbackBuildSettings * RayTracingFallbackBuildSettings,const FMeshNaniteSettings & Settings,FInputAssemblyData * AssemblyData=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–132

```
131 Возвращает false
```

<a id="sym-959461"></a>

## Nanite::IBuilderModule::BuildMaterialIndices

Source/Developer/NaniteBuilder/Public/NaniteBuilder.h, строка 134 · function

```
bool Nanite::IBuilderModule::BuildMaterialIndices(const FMeshDataSectionArray & SectionArray,const uint32 TriangleCount,TArray<int32> & OutMaterialIndices)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–140

```
139 Возвращает false
```

<a id="sym-959462"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 42 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator(TArray<FLerpVert> & InVerts,TArray<uint32> & InIndexes,TArray<int32> & InMaterialIndexes,float InTargetError,float InSampleRate,bool bCrackFree,FDispFunc InGetDisplacement,FBoundsFunc InGetErrorBounds,FNumFunc InGetNumSamples,bool bApplyDisplacement)
```

AST · строки 42–186

```
53 Инициализирует — : GetDisplacement( InGetDisplacement ) , GetErrorBounds( InGetErrorBounds ) , GetNumSamples( InGetNumSamples ) , TargetError( InTargetError * InTargetError ) // squared distance , SampleRate( InSampleRate ) , Verts( InVerts ) , Indexes( InIndexes ) , MaterialIndexes( InMaterialIndexes )
62 Объявляет — const EParallelForFlags ParallelForFlags = EParallelForFlags::None;
64 Вызывает check(Indexes.Num() % 3 == 0)
65 Объявляет — uint32 NumTris = Indexes.Num() / 3;
67 Вызывает check(MaterialIndexes.Num() == NumTris)
69 Вызывает AdjEdges.Init( -1, Indexes.Num() )
70 Вызывает Triangles.AddUninitialized( NumTris )
72 Вызывает Displacements.AddUninitialized( Verts.Num() )
73 Цикл — for( int32 TriIndex = 0; TriIndex < MaterialIndexes.Num(); TriIndex++ )
75   Цикл — for( int k = 0; k < 3; k++ )
77     Объявляет — uint32 i = Indexes[ TriIndex * 3 + k ];
78     Записывает в Displacements[i] значение GetDisplacement( FVector3f( 1.0f, 0.0f, 0.0f ), Verts[i], Verts[i], Verts[i], MaterialIndexes[ TriIndex ] )
83 Объявляет — FEdgeHash EdgeHash( Indexes.Num() );
84 Цикл — for( int32 EdgeIndex = 0; EdgeIndex < Indexes.Num(); EdgeIndex++ )
86   Вызывает EdgeHash.ForAllMatching( EdgeIndex, true, [ this ]( int32 CornerIndex ) { return Verts[ Indexes[ CornerIndex ] ].Position; }, [&]( int32 EdgeIndex0, int32 EdgeIndex1 ) { if( AdjEdges[ EdgeIndex0 ] < 0 && AdjEdges[ EdgeIndex1 ] < 0 ) { AdjEdges[ EdgeIndex0 ] = EdgeIndex1; AdjEdges[ EdgeIndex1 ] = EdgeIndex0; } } )
103 Вызывает SplitRequests.SetNum( Triangles.Num() )
104 Записывает в NumSplits значение 0
106 Вызывает ParallelFor( TEXT("FAdaptiveTessellator.FindSplitBVH.PF"), NumTris, 32, [&]( uint32 TriIndex ) { FindSplitBVH( TriIndex ); }, ParallelForFlags)
112 Объявляет — int Iter = 0;
113 Цикл с условием — while( NumSplits )
116   Вызывает SplitRequests.SetNum( NumSplits, EAllowShrinking::No )
117   Вызывает SplitRequests.Sort()
119   Цикл — for( int32 i = 0; i < SplitRequests.Num(); i++ )
121     Записывает в Triangles[ SplitRequests[i] ].RequestIndex значение i
124   Цикл с условием — while( SplitRequests.Num() )
126     Вызывает SplitTriangle( SplitRequests.Pop() )
129   Вызывает SplitRequests.SetNum( Triangles.Num() )
130   Записывает в NumSplits значение 0
132   Вызывает ParallelFor( TEXT("FAdaptiveTessellator.FindSplitBVH.PF"), FindRequests.Num(), 32, [&]( uint32 i ) { uint32 TriIndex = FindRequests[i]; FindSplitBVH( TriIndex ); }, ParallelForFlags)
139   Вызывает FindRequests.Reset()
140   Операция — Iter++
143 Если ( bCrackFree )
145   Объявляет — TArray< FVector3f > OldDisplacements;
146   Вызывает OldDisplacements.AddUninitialized( Displacements.Num() )
147   Вызывает Swap( Displacements, OldDisplacements )
149   Объявляет — FHashTable HashTable( 1 << FMath::FloorLog2( Verts.Num() ), Verts.Num() );
150   Вызывает ParallelFor( TEXT("FAdaptiveTessellator.HashVerts.PF"), Verts.Num(), 4096, [&]( int32 i ) { HashTable.Add_Concurrent( HashPosition( Verts[i].Position ), i ); }, ParallelForFlags )
156   Вызывает ParallelFor( TEXT("FAdaptiveTessellator.HashVerts.PF"), Verts.Num(), 4096, [&]( int32 i ) { FVector3f Average( 0.0f ); int32 Count = 0; uint32 Hash = HashPosition( Verts[i].Position ); for( uint32 OtherIndex = HashTable.First( Hash ); HashTable.IsValid( OtherIndex ); OtherIndex = HashTable.Next( OtherIndex ) ) { if( Verts[i].Position == Verts[ OtherIndex ].Position ) { Average += OldDisplacements[ OtherIndex ]; Count++; } } Displacements[i] = Average / Count; }, ParallelForFlags)
176 Если (bApplyDisplacement)
178   Вызывает ParallelFor( TEXT("FAdaptiveTessellator.Displace.PF"), Verts.Num(), 4096, [&]( int32 i ) { auto& Vertex = Verts[i]; Vertex.TangentZ.Normalize(); Vertex.Position += Displacements[i]; }, ParallelForFlags )
```

<a id="sym-959463"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0102

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 88 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0102( int32 CornerIndex )
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [ this ]
89 Возвращает Verts[ Indexes[ CornerIndex ] ].Position
```

<a id="sym-959464"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0202

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 92 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0202( int32 EdgeIndex0, int32 EdgeIndex1 )
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [&]
93 Если ( AdjEdges[ EdgeIndex0 ] < 0 && AdjEdges[ EdgeIndex1 ] < 0 )
96   Записывает в AdjEdges[ EdgeIndex0 ] значение EdgeIndex1
97   Записывает в AdjEdges[ EdgeIndex1 ] значение EdgeIndex0
```

<a id="sym-959465"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0302

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 108 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0302( uint32 TriIndex )
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&]
109 Вызывает FindSplitBVH( TriIndex )
```

<a id="sym-959466"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0402

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 134 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0402( uint32 i )
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [&]
135 Объявляет — uint32 TriIndex = FindRequests[i];
136 Вызывает FindSplitBVH( TriIndex )
```

<a id="sym-959467"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0502

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 152 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0502( int32 i )
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&]
153 Вызывает HashTable.Add_Concurrent( HashPosition( Verts[i].Position ), i )
```

<a id="sym-959468"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0602

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 158 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0602( int32 i )
```

Лямбда AST · строки 158–173

```
157 Захват лямбды — [&]
159 Объявляет — FVector3f Average( 0.0f );
160 Объявляет — int32 Count = 0;
162 Объявляет — uint32 Hash = HashPosition( Verts[i].Position );
163 Цикл — for( uint32 OtherIndex = HashTable.First( Hash ); HashTable.IsValid( OtherIndex ); OtherIndex = HashTable.Next( OtherIndex ) )
165   Если ( Verts[i].Position == Verts[ OtherIndex ].Position )
167     Обновляет Average операцией += с OldDisplacements[ OtherIndex ]
168     Операция — Count++
172 Записывает в Displacements[i] значение Average / Count
```

<a id="sym-959469"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0702

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 180 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator::__anon5380125f0702( int32 i )
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [&]
181 Объявляет — auto& Vertex = Verts[i];
182 Вызывает Vertex.TangentZ.Normalize()
183 Обновляет Vertex.Position операцией += с Displacements[i]
```

<a id="sym-959470"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 188 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit(uint32 TriIndex)
```

AST · строки 188–320

```
190 Записывает в Triangles[ TriIndex ].RequestIndex значение -1
192 Объявляет — FLerpVert& Vert0 = Verts[ Indexes[ TriIndex * 3 + 0 ] ];
193 Объявляет — FLerpVert& Vert1 = Verts[ Indexes[ TriIndex * 3 + 1 ] ];
194 Объявляет — FLerpVert& Vert2 = Verts[ Indexes[ TriIndex * 3 + 2 ] ];
196 Объявляет — FVector3f Edge01 = Vert1.Position - Vert0.Position;
197 Объявляет — FVector3f Edge12 = Vert2.Position - Vert1.Position;
198 Объявляет — FVector3f Edge20 = Vert0.Position - Vert2.Position;
200 Объявляет — FVector3f EdgeLengths( Edge01.Length(), Edge12.Length(), Edge20.Length() );
205 Объявляет — float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size();
206 Объявляет — float SampleArea = EquilateralArea( SampleRate );
208 Объявляет — FVector3f& Displacement0 = Displacements[ Indexes[ TriIndex * 3 + 0 ] ];
209 Объявляет — FVector3f& Displacement1 = Displacements[ Indexes[ TriIndex * 3 + 1 ] ];
210 Объявляет — FVector3f& Displacement2 = Displacements[ Indexes[ TriIndex * 3 + 2 ] ];
212 Объявляет — FVector3f BestSplit = FVector3f::ZeroVector;
213 Объявляет — float BestError = -1.0f;
215 Объявляет — auto GetError = [&]( const FVector3f& Barycentrics ) { FVector3f NewDisplacement = GetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndexes[ TriIndex ] ); FVector3f LerpedDisplacement; LerpedDisplacement = Displacement0 * Barycentrics.X; LerpedDisplacement += Displacement1 * Barycentrics.Y; LerpedDisplacement += Displacement2 * Barycentrics.Z; return ( NewDisplacement - LerpedDisplacement ).SizeSquared(); };
227 Объявляет — bool bCouldFlipEdge[3];
228 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
229   Записывает в bCouldFlipEdge[ EdgeIndex ] значение CouldFlipEdge( TriIndex * 3 + EdgeIndex )
232 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
235   Если ( bCouldFlipEdge[ EdgeIndex ] )
236     Переходит к следующей итерации — continue;
238   Если ( EdgeLengths[ EdgeIndex ] > SampleRate )
240     Объявляет — const uint32 e0 = EdgeIndex;
241     Объявляет — const uint32 e1 = (1 << e0) & 3;
243     Объявляет — int32 NumSamples = FMath::CeilToInt( EdgeLengths[ EdgeIndex ] / SampleRate ) - 1;
244     Цикл — for( int32 i = 0; i < NumSamples; i++ )
246       Объявляет — FVector3f Barycentrics( 0.0f );
247       Записывает в Barycentrics[ e0 ] значение float( i + 1 ) / ( NumSamples + 2 )
248       Записывает в Barycentrics[ e1 ] значение float( NumSamples + 1 - i ) / ( NumSamples + 2 )
250       Объявляет — float Error = GetError( Barycentrics );
251       Если ( BestError < Error )
253         Записывает в BestSplit значение Barycentrics
254         Записывает в BestError значение Error
260 Если ( TriArea > SampleArea )
262   Объявляет — int32 NumSamples = FMath::CeilToInt( TriArea / SampleArea );
265   Цикл — for( int32 i = 0; i < NumSamples; i++ )
268     Объявляет — uint32 Reverse = ReverseBits< uint32 >( i + 1 );
269     Записывает в Reverse значение Reverse ^ (Reverse >> 1)
271     Объявляет — FVector2f Random;
272     Записывает в Random.X значение float( i + 1 ) / ( NumSamples + 1 )
273     Записывает в Random.Y значение float( Reverse >> 8 ) * 0x1p-24f
276     Если ( Random.X < Random.Y )
278       Обновляет Random.X операцией *= с 0.5f
279       Обновляет Random.Y операцией -= с Random.X
281     Иначе
283       Обновляет Random.Y операцией *= с 0.5f
284       Обновляет Random.X операцией -= с Random.Y
287     Объявляет — FVector3f Barycentrics;
288     Записывает в Barycentrics.X значение Random.X
289     Записывает в Barycentrics.Y значение Random.Y
290     Записывает в Barycentrics.Z значение 1.0f - Barycentrics.X - Barycentrics.Y
292     Объявляет — bool bTooCloseToEdge = false;
293     Цикл — for( uint32 k = 0; k < 3; k++ )
295       Если ( bCouldFlipEdge[k] )
296         Переходит к следующей итерации — continue;
298       Объявляет — float Dist = Barycentric::DistanceToEdge( Barycentrics[k], EdgeLengths[ (1 << k) & 3 ], TriArea );
299       Если ( Dist < 0.5f * SampleRate )
300         Записывает в bTooCloseToEdge значение true
302     Если ( bTooCloseToEdge )
303       Переходит к следующей итерации — continue;
305     Объявляет — float Error = GetError( Barycentrics );
306     Если ( BestError < Error )
308       Записывает в BestSplit значение Barycentrics
309       Записывает в BestError значение Error
314 Если ( BestError > TargetError )
316   Записывает в Triangles[ TriIndex ].SplitBarycentrics значение BestSplit
317   Записывает в Triangles[ TriIndex ].RequestIndex значение NumSplits++
318   Записывает в SplitRequests[ Triangles[ TriIndex ].RequestIndex ] значение TriIndex
```

<a id="sym-959471"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit::__anon5380125f0802

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 216 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit::__anon5380125f0802( const FVector3f& Barycentrics )
```

Лямбда AST · строки 216–225

```
215 Захват лямбды — [&]
217 Объявляет — FVector3f NewDisplacement = GetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndexes[ TriIndex ] );
219 Объявляет — FVector3f LerpedDisplacement;
220 Записывает в LerpedDisplacement значение Displacement0 * Barycentrics.X
221 Обновляет LerpedDisplacement операцией += с Displacement1 * Barycentrics.Y
222 Обновляет LerpedDisplacement операцией += с Displacement2 * Barycentrics.Z
224 Возвращает ( NewDisplacement - LerpedDisplacement ).SizeSquared()
```

<a id="sym-959472"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 322 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH(uint32 TriIndex)
```

AST · строки 322–585

```
324 Записывает в Triangles[ TriIndex ].RequestIndex значение -1
326 Объявляет — FLerpVert& Vert0 = Verts[ Indexes[ TriIndex * 3 + 0 ] ];
327 Объявляет — FLerpVert& Vert1 = Verts[ Indexes[ TriIndex * 3 + 1 ] ];
328 Объявляет — FLerpVert& Vert2 = Verts[ Indexes[ TriIndex * 3 + 2 ] ];
330 Объявляет — FVector3f Edge01 = Vert1.Position - Vert0.Position;
331 Объявляет — FVector3f Edge12 = Vert2.Position - Vert1.Position;
332 Объявляет — FVector3f Edge20 = Vert0.Position - Vert2.Position;
334 Объявляет — FVector3f EdgeLengths( Edge01.Length(), Edge12.Length(), Edge20.Length() );
339 Если ( EdgeLengths[0] < SampleRate && EdgeLengths[1] < SampleRate && EdgeLengths[2] < SampleRate )
342   Завершает вызов без значения
344 Объявляет — float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size();
345 Объявляет — float SampleArea = EquilateralArea( SampleRate );
347 Объявляет — FVector3f& Displacement0 = Displacements[ Indexes[ TriIndex * 3 + 0 ] ];
348 Объявляет — FVector3f& Displacement1 = Displacements[ Indexes[ TriIndex * 3 + 1 ] ];
349 Объявляет — FVector3f& Displacement2 = Displacements[ Indexes[ TriIndex * 3 + 2 ] ];
351 Объявляет — bool bCouldFlipEdge[3];
352 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
353   Записывает в bCouldFlipEdge[ EdgeIndex ] значение CouldFlipEdge( TriIndex * 3 + EdgeIndex )
355 Объявляет — FVector3f BestSplit = FVector3f::ZeroVector;
356 Объявляет — float BestError = -1.0f;
358 Операция — struct FNode { float ErrorMin; float ErrorMax; uint32 TriX : 13; uint32 TriY : 13; uint32 FlipTri : 1; uint32 Level : 4; }
368 Объявляет — TArray< FNode, TInlineAllocator<256> > Candidates;
370 Объявляет — FNode Node;
371 Записывает в Node.ErrorMin значение 0.0f
372 Записывает в Node.ErrorMax значение MAX_flt
373 Записывает в Node.TriX значение 0
374 Записывает в Node.TriY значение 0
375 Записывает в Node.FlipTri значение 0
376 Записывает в Node.Level значение 0
379 Объявляет — FVector3f Barycentrics[3] = { { 1.0f, 0.0f, 0.0f }, { 0.0f, 1.0f, 0.0f }, { 0.0f, 0.0f, 1.0f }, };
386 Объявляет — FVector2f ErrorBounds = GetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndexes[ TriIndex ] );
396 Записывает в Node.ErrorMin значение ErrorBounds.X
397 Записывает в Node.ErrorMax значение ErrorBounds.Y
400 Объявляет — float ErrorMinimum = TargetError;
402 Цикл с условием — while( Node.ErrorMax >= ErrorMinimum && Node.ErrorMax > BestError * 1.25f + TargetError )
405   Цикл — for( uint32 ChildIndex = 0; ChildIndex < 4; ChildIndex++ )
407     Объявляет — FNode ChildNode;
408     Записывает в ChildNode.Level значение Node.Level + 1
409     Записывает в ChildNode.FlipTri значение Node.FlipTri
416     Записывает в ChildNode.TriX значение Node.TriX * 2 + ( ChildIndex & 1 )
417     Записывает в ChildNode.TriY значение Node.TriY * 2 + ( ChildIndex >> 1 )
419     Если ( Node.FlipTri )
421       Обновляет ChildNode.TriX операцией ^= с 1
422       Обновляет ChildNode.TriY операцией ^= с 1
425     Если ( ChildIndex == 3 )
427       Обновляет ChildNode.TriX операцией ^= с 1
428       Обновляет ChildNode.TriY операцией ^= с 1
429       Обновляет ChildNode.FlipTri операцией ^= с 1
432     Объявляет — FVector3f Barycentrics[3];
433     Вызывает SubtriangleBarycentrics( ChildNode.TriX, ChildNode.TriY, ChildNode.FlipTri, 1 << ChildNode.Level, Barycentrics )
436     Объявляет — FVector2f ErrorBounds = GetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndexes[ TriIndex ] );
446     Записывает в ChildNode.ErrorMin значение ErrorBounds.X
447     Записывает в ChildNode.ErrorMax значение ErrorBounds.Y
450     Записывает в ChildNode.ErrorMin значение FMath::Max( ChildNode.ErrorMin, Node.ErrorMin )
451     Записывает в ChildNode.ErrorMax значение FMath::Min( ChildNode.ErrorMax, Node.ErrorMax )
454     Если ( ErrorMinimum > ChildNode.ErrorMax )
455       Переходит к следующей итерации — continue;
456     Если ( ErrorMinimum < ChildNode.ErrorMin )
457       Записывает в ErrorMinimum значение ChildNode.ErrorMin
459     Если ( ChildNode.ErrorMax > BestError * 1.25f + TargetError )
461       Объявляет — int32 NumSamples = 64;
463       Объявляет — bool bStopTraversal = ChildNode.Level == 12 || ChildNode.ErrorMax - ChildNode.ErrorMin < TargetError;
464       Если ( !bStopTraversal )
466         Ветка препроцессора — #if 0
467           Объявляет — bool bSmallEnough = LengthSquared( Barycentrics[0], Barycentrics[1], EdgeLengths * EdgeLengths ) < SampleRate * SampleRate && LengthSquared( Barycentrics[1], Barycentrics[2], EdgeLengths * EdgeLengths ) < SampleRate * SampleRate && LengthSquared( Barycentrics[2], Barycentrics[0], EdgeLengths * EdgeLengths ) < SampleRate * SampleRate;
471           Ветка препроцессора — #else
472             Объявляет — float ChildArea = Barycentric::SubtriangleArea( Barycentrics[0], Barycentrics[1], Barycentrics[2], TriArea );
473             Объявляет — bool bSmallEnough = ChildArea < SampleArea * 16.0f;
475             Записывает в NumSamples значение FMath::Min( NumSamples, FMath::CeilToInt( ChildArea / SampleArea ) )
478         Записывает в bStopTraversal значение bSmallEnough
481       Если ( !bStopTraversal )
483         Записывает в NumSamples значение FMath::Min( NumSamples, GetNumSamples( Barycentrics, Vert0, Vert1, Vert2, MaterialIndexes[ TriIndex ] ) )
484         Записывает в bStopTraversal значение NumSamples <= 16
487       Если ( bStopTraversal )
489         Цикл — for( int32 i = 0; i < NumSamples; i++ )
492           Объявляет — uint32 Reverse = ReverseBits< uint32 >( i + 1 );
493           Записывает в Reverse значение Reverse ^ (Reverse >> 1)
495           Объявляет — FVector2f Random;
496           Записывает в Random.X значение float( i + 1 ) / ( NumSamples + 1 )
497           Записывает в Random.Y значение float( Reverse >> 8 ) * 0x1p-24f
500           Если ( Random.X < Random.Y )
502             Обновляет Random.X операцией *= с 0.5f
503             Обновляет Random.Y операцией -= с Random.X
505           Иначе
507             Обновляет Random.Y операцией *= с 0.5f
508             Обновляет Random.X операцией -= с Random.Y
511           Объявляет — FVector3f Split;
512           Записывает в Split.X значение Random.X
513           Записывает в Split.Y значение Random.Y
514           Записывает в Split.Z значение 1.0f - Split.X - Split.Y
516           Объявляет — float DistToEdge[3];
517           Записывает в DistToEdge[0] значение Barycentric::DistanceToEdge( Split[2], EdgeLengths[0], TriArea )
518           Записывает в DistToEdge[1] значение Barycentric::DistanceToEdge( Split[0], EdgeLengths[1], TriArea )
519           Записывает в DistToEdge[2] значение Barycentric::DistanceToEdge( Split[1], EdgeLengths[2], TriArea )
521           Объявляет — uint32 e0 = FMath::Min3Index( DistToEdge[0], DistToEdge[1], DistToEdge[2] );
522           Объявляет — uint32 e1 = (1 << e0) & 3;
523           Объявляет — uint32 e2 = (1 << e1) & 3;
525           Вызывает CA_ASSUME(e1 <= 2)
526           Вызывает CA_ASSUME(e2 <= 2)
528           Объявляет — bool bTooCloseToEdge = DistToEdge[ e0 ] < 0.5f * SampleRate;
529           Если ( bTooCloseToEdge && !bCouldFlipEdge[ e0 ] )
531             Записывает в Split[ e0 ] значение Split[ e0 ] / ( Split[ e0 ] + Split[ e1 ] )
532             Записывает в Split[ e1 ] значение 1.0f - Split[ e0 ]
533             Записывает в Split[ e2 ] значение 0.0f
535             Объявляет — bool bTooCloseToEdge1 = !bCouldFlipEdge[ e1 ] && Barycentric::DistanceToEdge( Split[ e0 ], EdgeLengths[ e1 ], TriArea ) < 0.5f * SampleRate;
536             Объявляет — bool bTooCloseToEdge2 = !bCouldFlipEdge[ e2 ] && Barycentric::DistanceToEdge( Split[ e1 ], EdgeLengths[ e2 ], TriArea ) < 0.5f * SampleRate;
537             Записывает в bTooCloseToEdge значение bTooCloseToEdge1 || bTooCloseToEdge2
540           Если ( !bTooCloseToEdge )
542             Объявляет — FVector3f NewDisplacement = GetDisplacement( Split, Vert0, Vert1, Vert2, MaterialIndexes[ TriIndex ] );
544             Объявляет — FVector3f LerpedDisplacement;
545             Записывает в LerpedDisplacement значение Displacement0 * Split.X
546             Обновляет LerpedDisplacement операцией += с Displacement1 * Split.Y
547             Обновляет LerpedDisplacement операцией += с Displacement2 * Split.Z
549             Объявляет — float Error = ( NewDisplacement - LerpedDisplacement ).SizeSquared();
550             Если ( BestError < Error )
552               Записывает в BestSplit значение Split
553               Записывает в BestError значение Error
558       Иначе
560         Вызывает Candidates.HeapPush( ChildNode, [&]( const FNode& Node0, const FNode& Node1 ) { return Node0.ErrorMax > Node1.ErrorMax; } )
569   Если ( Candidates.IsEmpty() )
570     Выходит из ближайшего цикла или switch — break;
572   Вызывает Candidates.HeapPop( Node, [&]( const FNode& Node0, const FNode& Node1 ) { return Node0.ErrorMax > Node1.ErrorMax; }, EAllowShrinking::No )
579 Если ( BestError > TargetError )
581   Записывает в Triangles[ TriIndex ].SplitBarycentrics значение BestSplit
582   Записывает в Triangles[ TriIndex ].RequestIndex значение NumSplits++
583   Записывает в SplitRequests[ Triangles[ TriIndex ].RequestIndex ] значение TriIndex
```

<a id="sym-959473"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH::__anon5380125f0902

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 562 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH::__anon5380125f0902( const FNode& Node0, const FNode& Node1 )
```

Лямбда AST · строки 562–564

```
561 Захват лямбды — [&]
563 Возвращает Node0.ErrorMax > Node1.ErrorMax
```

<a id="sym-959474"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH::__anon5380125f0a02

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 574 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH::__anon5380125f0a02( const FNode& Node0, const FNode& Node1 )
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — [&]
575 Возвращает Node0.ErrorMax > Node1.ErrorMax
```

<a id="sym-959475"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::SplitTriangle

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 587 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::SplitTriangle(uint32 TriIndex)
```

AST · строки 587–764

```
589 Объявляет — FVector3f Barycentrics = Triangles[ TriIndex ].SplitBarycentrics;
590 Записывает в Triangles[ TriIndex ].RequestIndex значение -1
592 Вызывает ensure( FMath::Abs( Barycentrics.X + Barycentrics.Y + Barycentrics.Z - 1.0f ) < 1e-4f )
593 Вызывает ensure( 0.0f <= Barycentrics.X && Barycentrics.X < 1.0f )
594 Вызывает ensure( 0.0f <= Barycentrics.Y && Barycentrics.Y < 1.0f )
595 Вызывает ensure( 0.0f <= Barycentrics.Z && Barycentrics.Z < 1.0f )
597 Объявляет — FLerpVert& Vert0 = Verts[ Indexes[ TriIndex * 3 + 0 ] ];
598 Объявляет — FLerpVert& Vert1 = Verts[ Indexes[ TriIndex * 3 + 1 ] ];
599 Объявляет — FLerpVert& Vert2 = Verts[ Indexes[ TriIndex * 3 + 2 ] ];
601 Объявляет — FLerpVert NewVert;
602 Записывает в NewVert значение Vert0 * Barycentrics.X
603 Обновляет NewVert операцией += с Vert1 * Barycentrics.Y
604 Обновляет NewVert операцией += с Vert2 * Barycentrics.Z
606 Объявляет — FVector3f NewDisplacement = GetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndexes[ TriIndex ] );
608 Объявляет — uint32 NewIndex = Verts.Add( NewVert );
609 Вызывает Displacements.Add( NewDisplacement )
611 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
613   Если ( Barycentrics[ ( EdgeIndex + 2 ) % 3 ] == 0.0f )
616     Объявляет — int32 Edge[2];
617     Записывает в Edge[0] значение TriIndex * 3 + EdgeIndex
618     Записывает в Edge[1] значение AdjEdges[ TriIndex * 3 + EdgeIndex ]
620     Объявляет — int32 NumNewTris = Edge[1] < 0 ? 1 : 2;
622     Объявляет — int32 OldTriIndex[2];
623     Записывает в OldTriIndex[0] значение TriIndex
624     Записывает в OldTriIndex[1] значение Edge[1] / 3
626     Объявляет — int32 NewTriIndex[2];
627     Записывает в NewTriIndex[0] значение Triangles.AddDefaulted( NumNewTris )
628     Записывает в NewTriIndex[1] значение NewTriIndex[0] + 1
630     Если ( Edge[1] < 0 )
632       Записывает в OldTriIndex[1] значение -1
633       Записывает в NewTriIndex[1] значение -1
635     Иначе
637       Вызывает ensure( Verts[ Indexes[ Edge[0] ] ].Position == Verts[ Indexes[ Cycle3( Edge[1] ) ] ].Position )
638       Вызывает ensure( Verts[ Indexes[ Edge[1] ] ].Position == Verts[ Indexes[ Cycle3( Edge[0] ) ] ].Position )
654     Цикл — for( int32 j = 0; j < NumNewTris; j++ )
656       Объявляет — const uint32 e0 = Edge[j];
657       Объявляет — const uint32 e1 = Cycle3( Edge[j] );
658       Объявляет — const uint32 e2 = Cycle3( Edge[j], 2 );
660       Объявляет — uint32 OldIndex0 = Indexes[ e0 ];
661       Объявляет — uint32 OldIndex1 = Indexes[ e1 ];
662       Объявляет — uint32 OldIndex2 = Indexes[ e2 ];
664       Объявляет — int32 OldAdjEdge1 = AdjEdges[ e1 ];
665       Объявляет — int32 OldAdjEdge2 = AdjEdges[ e2 ];
667       Если ( j == 1 )
669         Записывает в NewVert значение Verts[ OldIndex0 ] * Barycentrics[ ( EdgeIndex + 1 ) % 3 ]
670         Обновляет NewVert операцией += с Verts[ OldIndex1 ] * Barycentrics[ EdgeIndex ]
672         Записывает в NewDisplacement значение GetDisplacement( FVector3f( 1.0f, 0.0f, 0.0f ), NewVert, NewVert, NewVert, MaterialIndexes[ OldTriIndex[j] ] )
674         Записывает в NewIndex значение Verts.Add( NewVert )
675         Вызывает Displacements.Add( NewDisplacement )
678       Вызывает Indexes.AddUninitialized(3)
679       Вызывает AdjEdges.AddUninitialized(3)
680       Вызывает MaterialIndexes.Add( CopyTemp( MaterialIndexes[ OldTriIndex[j] ] ) )
683       Объявляет — uint32 i = OldTriIndex[j] * 3;
684       Записывает в Indexes[ i + 0 ] значение NewIndex
685       Записывает в Indexes[ i + 1 ] значение OldIndex1
686       Записывает в Indexes[ i + 2 ] значение OldIndex2
688       Записывает в AdjEdges[ i + 0 ] значение NewTriIndex[j^1] * 3
689       Вызывает LinkEdge( i + 1, OldAdjEdge1 )
690       Записывает в AdjEdges[ i + 2 ] значение NewTriIndex[j] * 3 + 1
693       Записывает в i значение NewTriIndex[j] * 3
694       Записывает в Indexes[ i + 0 ] значение OldIndex0
695       Записывает в Indexes[ i + 1 ] значение NewIndex
696       Записывает в Indexes[ i + 2 ] значение OldIndex2
698       Записывает в AdjEdges[ i + 0 ] значение OldTriIndex[j^1] * 3
699       Записывает в AdjEdges[ i + 1 ] значение OldTriIndex[j] * 3 + 2
700       Вызывает LinkEdge( i + 2, OldAdjEdge2 )
703     Цикл — for( int32 j = 0; j < NumNewTris; j++ )
705       Вызывает RemoveSplitRequest( OldTriIndex[j] )
707       Вызывает AddFindRequest( OldTriIndex[j] )
708       Вызывает AddFindRequest( NewTriIndex[j] )
710       Вызывает TryDelaunayFlip( OldTriIndex[j] * 3 + 1 )
711       Вызывает TryDelaunayFlip( NewTriIndex[j] * 3 + 2 )
714     Завершает вызов без значения
720 Объявляет — uint32 OldIndexes[3];
721 Записывает в OldIndexes[0] значение Indexes[ TriIndex * 3 + 0 ]
722 Записывает в OldIndexes[1] значение Indexes[ TriIndex * 3 + 1 ]
723 Записывает в OldIndexes[2] значение Indexes[ TriIndex * 3 + 2 ]
725 Объявляет — int32 OldAdjEdges[3];
726 Записывает в OldAdjEdges[0] значение AdjEdges[ TriIndex * 3 + 0 ]
727 Записывает в OldAdjEdges[1] значение AdjEdges[ TriIndex * 3 + 1 ]
728 Записывает в OldAdjEdges[2] значение AdjEdges[ TriIndex * 3 + 2 ]
730 Объявляет — uint32 NewTriIndex[3];
731 Записывает в NewTriIndex[0] значение TriIndex
732 Записывает в NewTriIndex[1] значение Triangles.AddDefaulted(2)
733 Записывает в NewTriIndex[2] значение NewTriIndex[1] + 1
735 Вызывает Indexes.AddUninitialized(6)
736 Вызывает AdjEdges.AddUninitialized(6)
737 Вызывает MaterialIndexes.AddUninitialized(2)
739 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
741   Объявляет — const uint32 e0 = EdgeIndex;
742   Объявляет — const uint32 e1 = (1 << e0) & 3;
743   Объявляет — const uint32 e2 = (1 << e1) & 3;
745   Объявляет — uint32 i = NewTriIndex[ EdgeIndex ] * 3;
746   Записывает в Indexes[ i + 0 ] значение OldIndexes[ e0 ]
747   Записывает в Indexes[ i + 1 ] значение OldIndexes[ e1 ]
748   Записывает в Indexes[ i + 2 ] значение NewIndex
750   Вызывает LinkEdge( i + 0, OldAdjEdges[ e0 ] )
751   Записывает в AdjEdges[ i + 1 ] значение NewTriIndex[ e1 ] * 3 + 2
752   Записывает в AdjEdges[ i + 2 ] значение NewTriIndex[ e2 ] * 3 + 1
754   Записывает в MaterialIndexes[ NewTriIndex[ EdgeIndex ] ] значение MaterialIndexes[ TriIndex ]
757 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
759   Вызывает AddFindRequest( NewTriIndex[ EdgeIndex ] )
761   Вызывает TryDelaunayFlip( NewTriIndex[ EdgeIndex ] * 3 )
```

<a id="sym-959476"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::AddFindRequest

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 766 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::AddFindRequest(uint32 TriIndex)
```

AST · строки 766–775

```
768 Объявляет — int32& RequestIndex = Triangles[ TriIndex ].RequestIndex;
769 Если ( RequestIndex != -2 )
771   Вызывает check( RequestIndex == -1 )
772   Вызывает FindRequests.Add( TriIndex )
773   Записывает в RequestIndex значение -2
```

<a id="sym-959477"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::RemoveSplitRequest

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 777 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::RemoveSplitRequest(uint32 TriIndex)
```

AST · строки 777–786

```
779 Объявляет — int32& RequestIndex = Triangles[ TriIndex ].RequestIndex;
780 Если ( RequestIndex >= 0 )
782   Записывает в Triangles[ SplitRequests.Last() ].RequestIndex значение RequestIndex
783   Вызывает SplitRequests.RemoveAtSwap( RequestIndex, EAllowShrinking::No )
784   Записывает в RequestIndex значение -1
```

<a id="sym-959478"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::LinkEdge

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 788 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::LinkEdge(int32 EdgeIndex0,int32 EdgeIndex1)
```

AST · строки 788–798

```
790 Записывает в AdjEdges[ EdgeIndex0 ] значение EdgeIndex1
791 Если ( EdgeIndex1 >= 0 )
793   Записывает в AdjEdges[ EdgeIndex1 ] значение EdgeIndex0
795   Вызывает check( Verts[ Indexes[ EdgeIndex0 ] ].Position == Verts[ Indexes[ Cycle3( EdgeIndex1 ) ] ].Position )
796   Вызывает check( Verts[ Indexes[ EdgeIndex1 ] ].Position == Verts[ Indexes[ Cycle3( EdgeIndex0 ) ] ].Position )
```

<a id="sym-959479"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::GetTriNormal

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 800 · function

```
FVector3f Nanite::AdaptiveTessellation::FAdaptiveTessellator::GetTriNormal(uint32 TriIndex) const
```

AST · строки 800–811

```
802 Объявляет — FVector3f& p0 = Verts[ Indexes[ TriIndex * 3 + 0 ] ].Position;
803 Объявляет — FVector3f& p1 = Verts[ Indexes[ TriIndex * 3 + 1 ] ].Position;
804 Объявляет — FVector3f& p2 = Verts[ Indexes[ TriIndex * 3 + 2 ] ].Position;
806 Объявляет — FVector3f Edge01 = p1 - p0;
807 Объявляет — FVector3f Edge12 = p2 - p1;
808 Объявляет — FVector3f Edge20 = p0 - p2;
810 Возвращает ( Edge01 ^ Edge20 ).GetSafeNormal()
```

<a id="sym-959480"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::CouldFlipEdge

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 813 · function

```
bool Nanite::AdaptiveTessellation::FAdaptiveTessellator::CouldFlipEdge(uint32 EdgeIndex) const
```

AST · строки 813–857

```
815 Объявляет — int32 AdjEdgeIndex = AdjEdges[ EdgeIndex ];
816 Если ( AdjEdgeIndex < 0 )
817   Возвращает false
819 Если ( Indexes[ EdgeIndex ] != Indexes[ Cycle3( AdjEdgeIndex ) ] || Indexes[ Cycle3( EdgeIndex ) ] != Indexes[ AdjEdgeIndex ] )
822   Возвращает false
825 Объявляет — uint32 TriIndex = EdgeIndex / 3;
826 Объявляет — uint32 AdjTriIndex = AdjEdgeIndex / 3;
828 Если ( MaterialIndexes[ TriIndex ] != MaterialIndexes[ AdjTriIndex ] )
829   Возвращает false
831 Ветка препроцессора — #if 1
832   Объявляет — FVector3f TriNormal = GetTriNormal( TriIndex );
833   Объявляет — FVector3f AdjNormal = GetTriNormal( AdjTriIndex );
835   Возвращает ( TriNormal | AdjNormal ) > 0.999f
836   Ветка препроцессора — #else
837     Объявляет — const FVector3f& a0 = Verts[ Indexes[ AdjTriIndex * 3 + 0 ] ].Position;
838     Объявляет — const FVector3f& a1 = Verts[ Indexes[ AdjTriIndex * 3 + 1 ] ].Position;
839     Объявляет — const FVector3f& a2 = Verts[ Indexes[ AdjTriIndex * 3 + 2 ] ].Position;
841     Объявляет — float AdjArea = 0.5f * ( (a2 - a0) ^ (a1 - a0) ).Size();
843     Объявляет — const FVector3f& p0 = Verts[ Indexes[ TriIndex * 3 + 0 ] ].Position;
844     Объявляет — const FVector3f& p1 = Verts[ Indexes[ TriIndex * 3 + 1 ] ].Position;
845     Объявляет — const FVector3f& p2 = Verts[ Indexes[ TriIndex * 3 + 2 ] ].Position;
846     Объявляет — const FVector3f& p3 = Verts[ Indexes[ Cycle3( AdjEdgeIndex, 2 ) ] ].Position;
848     Объявляет — FVector3f Cross = (p2 - p0) ^ (p1 - p0);
851     Объявляет — float Volume = (1.0f / 6.0f) * FMath::Abs( (p3 - p0) | Cross );
852     Объявляет — float Area = FMath::Max( 0.5f * Cross.Size(), AdjArea );
854     Объявляет — float Height = 3.0f * Volume / Area;
855     Возвращает Height < 1e-2f
```

<a id="sym-959481"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 859 · function

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip(uint32 EdgeIndex)
```

AST · строки 859–954

```
861 Если ( !CouldFlipEdge( EdgeIndex ) )
862   Завершает вызов без значения
864 Объявляет — auto ComputeCotangent = [this]( uint32 EdgeIndex ) { const uint32 e0 = EdgeIndex; const uint32 e1 = Cycle3( EdgeIndex ); const uint32 e2 = Cycle3( EdgeIndex, 2 ); FLerpVert& Vert0 = Verts[ Indexes[ e0 ] ]; FLerpVert& Vert1 = Verts[ Indexes[ e1 ] ]; FLerpVert& Vert2 = Verts[ Indexes[ e2 ] ]; FVector3f Edge01 = Vert1.Position - Vert0.Position; FVector3f Edge12 = Vert2.Position - Vert1.Position; FVector3f Edge20 = Vert0.Position - Vert2.Position; FVector3f EdgeLengthsSqr( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() ); float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size(); return 0.25f * ( -EdgeLengthsSqr.X + EdgeLengthsSqr.Y + EdgeLengthsSqr.Z ) / TriArea; };
887 Объявляет — float LaplacianWeight;
888 Записывает в LaplacianWeight значение ComputeCotangent( EdgeIndex )
889 Обновляет LaplacianWeight операцией += с ComputeCotangent( AdjEdges[ EdgeIndex ] )
890 Обновляет LaplacianWeight операцией *= с 0.5f
892 Объявляет — bool bFlipEdge = LaplacianWeight < -1e-6f;
893 Если ( bFlipEdge )
895   Объявляет — int32 AdjEdge = AdjEdges[ EdgeIndex ];
897   Объявляет — uint32 TriIndex = EdgeIndex / 3;
898   Объявляет — uint32 AdjTriIndex = AdjEdge / 3;
913   Объявляет — const uint32 eA = TriIndex * 3 + ( EdgeIndex + 2 ) % 3;
914   Объявляет — const uint32 eB = AdjTriIndex * 3 + ( AdjEdge + 1 ) % 3;
915   Объявляет — const uint32 eC = AdjTriIndex * 3 + ( AdjEdge + 2 ) % 3;
916   Объявляет — const uint32 eD = TriIndex * 3 + ( EdgeIndex + 1 ) % 3;
918   Объявляет — uint32 IndexA = Indexes[ eA ];
919   Объявляет — uint32 IndexB = Indexes[ eB ];
920   Объявляет — uint32 IndexC = Indexes[ eC ];
921   Объявляет — uint32 IndexD = Indexes[ eD ];
923   Объявляет — uint32 AdjEdgeA = AdjEdges[ eA ];
924   Объявляет — uint32 AdjEdgeB = AdjEdges[ eB ];
925   Объявляет — uint32 AdjEdgeC = AdjEdges[ eC ];
926   Объявляет — uint32 AdjEdgeD = AdjEdges[ eD ];
928   Вызывает RemoveSplitRequest( TriIndex )
929   Вызывает RemoveSplitRequest( AdjTriIndex )
931   Вызывает AddFindRequest( TriIndex )
932   Вызывает AddFindRequest( AdjTriIndex )
934   Записывает в Indexes[ TriIndex * 3 + 0 ] значение IndexC
935   Записывает в Indexes[ TriIndex * 3 + 1 ] значение IndexA
936   Записывает в Indexes[ TriIndex * 3 + 2 ] значение IndexB
938   Записывает в Indexes[ AdjTriIndex * 3 + 0 ] значение IndexA
939   Записывает в Indexes[ AdjTriIndex * 3 + 1 ] значение IndexC
940   Записывает в Indexes[ AdjTriIndex * 3 + 2 ] значение IndexD
942   Вызывает LinkEdge( TriIndex * 3, AdjTriIndex * 3 )
944   Вызывает LinkEdge( TriIndex * 3 + 1, AdjEdgeA )
945   Вызывает LinkEdge( TriIndex * 3 + 2, AdjEdgeB )
946   Вызывает LinkEdge( AdjTriIndex * 3 + 1, AdjEdgeC )
947   Вызывает LinkEdge( AdjTriIndex * 3 + 2, AdjEdgeD )
949   Вызывает TryDelaunayFlip( TriIndex * 3 + 1 )
950   Вызывает TryDelaunayFlip( TriIndex * 3 + 2 )
951   Вызывает TryDelaunayFlip( AdjTriIndex * 3 + 1 )
952   Вызывает TryDelaunayFlip( AdjTriIndex * 3 + 2 )
```

<a id="sym-959482"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip::__anon5380125f0b02

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 865 · function

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip::__anon5380125f0b02( uint32 EdgeIndex )
```

Лямбда AST · строки 865–885

```
864 Захват лямбды — [this]
866 Объявляет — const uint32 e0 = EdgeIndex;
867 Объявляет — const uint32 e1 = Cycle3( EdgeIndex );
868 Объявляет — const uint32 e2 = Cycle3( EdgeIndex, 2 );
870 Объявляет — FLerpVert& Vert0 = Verts[ Indexes[ e0 ] ];
871 Объявляет — FLerpVert& Vert1 = Verts[ Indexes[ e1 ] ];
872 Объявляет — FLerpVert& Vert2 = Verts[ Indexes[ e2 ] ];
874 Объявляет — FVector3f Edge01 = Vert1.Position - Vert0.Position;
875 Объявляет — FVector3f Edge12 = Vert2.Position - Vert1.Position;
876 Объявляет — FVector3f Edge20 = Vert0.Position - Vert2.Position;
878 Объявляет — FVector3f EdgeLengthsSqr( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() );
883 Объявляет — float TriArea = 0.5f * ( Edge01 ^ Edge20 ).Size();
884 Возвращает 0.25f * ( -EdgeLengthsSqr.X + EdgeLengthsSqr.Y + EdgeLengthsSqr.Z ) / TriArea
```

<a id="sym-959483"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::FFunctorAdaptorDisplacementPolicy

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 964 · function

```
Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::FFunctorAdaptorDisplacementPolicy(FMinimalMesh & InMesh,const FDispFunc & InGetDisplacement,const FBoundsFunc & InGetErrorBounds,const FNumFunc & InGetNumSamples)
```

AST · строки 964–973

```
968 Инициализирует — : Mesh(InMesh) , GetDisplacementFunc(InGetDisplacement) , GetErrorBoundsFunc(InGetErrorBounds) , GetNumSamplesFunc(InGetNumSamples)
972 Пустое тело функции.
```

<a id="sym-959484"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetVertexDisplacement

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 975 · function

```
FVector3f Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetVertexDisplacement(const int32 VertexIndex,const int32 TriIndex) const
```

AST · строки 975–981

```
977 Объявляет — const FVector3f Barycentrics(1.f, 0.f, 0.f);
978 Объявляет — const FLerpVert Vertex = Mesh.GetLerpVert(VertexIndex);
980 Возвращает GetDisplacementFunc(Barycentrics, Vertex, Vertex, Vertex, Mesh.GetMaterialIndex(TriIndex))
```

<a id="sym-959485"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetDisplacement

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 983 · function

```
FVector3f Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetDisplacement(const FVector3f Barycentrics,const int TriIndex) const
```

AST · строки 983–993

```
985 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
987 Объявляет — const FLerpVert TriVerts[3] = { Mesh.GetLerpVert(Triangle.A), Mesh.GetLerpVert(Triangle.B), Mesh.GetLerpVert(Triangle.C) };
992 Возвращает GetDisplacementFunc(Barycentrics, TriVerts[0], TriVerts[1], TriVerts[2], Mesh.GetMaterialIndex(TriIndex))
```

<a id="sym-959486"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetErrorBounds

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 995 · function

```
FVector2f Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetErrorBounds(const FVector3f * const Barycentrics,const FVector3f Displacement0,const FVector3f Displacement1,const FVector3f Displacement2,const int TriIndex)
```

AST · строки 995–1005

```
997 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
999 Объявляет — const FLerpVert TriVerts[3] = { Mesh.GetLerpVert(Triangle.A), Mesh.GetLerpVert(Triangle.B), Mesh.GetLerpVert(Triangle.C) };
1004 Возвращает GetErrorBoundsFunc(Barycentrics, TriVerts[0], TriVerts[1], TriVerts[2], Displacement0, Displacement1, Displacement2, Mesh.GetMaterialIndex(TriIndex))
```

<a id="sym-959487"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetNumSamples

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 1007 · function

```
int32 Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::GetNumSamples(const FVector3f * const Barycentrics,const FIndex3i & Triangle,const int TriIndex) const
```

AST · строки 1007–1015

```
1009 Объявляет — const FLerpVert TriVerts[3] = { Mesh.GetLerpVert(Triangle.A), Mesh.GetLerpVert(Triangle.B), Mesh.GetLerpVert(Triangle.C) };
1014 Возвращает GetNumSamplesFunc(Barycentrics, TriVerts[0], TriVerts[1], TriVerts[2], Mesh.GetMaterialIndex(TriIndex))
```

<a id="sym-959488"></a>

## Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::ShouldRefine

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 1017 · function

```
bool Nanite::AdaptiveTessellation::Detail::FFunctorAdaptorDisplacementPolicy::ShouldRefine(const int32 TriIndex,const TArray<FVector3f> &,FVector3f & Barycentrics,const int32 Level)
```

AST · строки 1017–1021

```
1019 Вызывает check(false)
1020 Возвращает false
```

<a id="sym-959489"></a>

## Nanite::AdaptiveTessellation::TessellateAdaptive

Source/Developer/NaniteUtilities/Private/AdaptiveTessellator.cpp, строка 1033 · function

```
void Nanite::AdaptiveTessellation::TessellateAdaptive(TArray<FLerpVert> & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,float TargetError,float SampleRate,bool bCrackFree,FDispFunc GetDisplacement,FBoundsFunc GetErrorBounds,FNumFunc GetNumSamples,bool bApplyDisplacement,int32 InMode)
```

AST с фрагментами · строки 1033–1128

```
1046 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AdaptiveTessellationMode Mode = static_cast<AdaptiveTessellationMode>(CVarAdaptiveTessellationMode.GetValueOnAnyThread());
1050 Если (InMode >= 0)
1052   Записывает в Mode значение static_cast<AdaptiveTessellationMode>(InMode)
1054 Если (Mode < AdaptiveTessellationMode::NaniteOriginal || Mode >= AdaptiveTessellationMode::NumModes)
1056   Записывает в Mode значение AdaptiveTessellationMode::GeometryCore
1062 Объявляет — constexpr bool bTriangleSoup = true;
1064 Операция — using TessellatorT = UE::Geometry::TAdaptiveTessellator<FMinimalMesh, Detail::FFunctorAdaptorDisplacementPolicy>;
1066 Объявляет — UE::Geometry::FAdaptiveTessellatorOptions Options;
1067 Записывает в Options.TargetError значение TargetError * TargetError
1068 Записывает в Options.SampleRate значение SampleRate
1069 Записывает в Options.bCrackFree значение bCrackFree
1070 Записывает в Options.bFinalDisplace значение bApplyDisplacement
1072 Если (Mode == AdaptiveTessellationMode::GeometryCore || Mode == AdaptiveTessellationMode::GeometryCoreCompat)
1075   Объявляет — FMinimalMesh::EEdgeSplitMode EdgeSplitMode = FMinimalMesh::EEdgeSplitMode::AlwaysCrack;
1076   Если (Mode == AdaptiveTessellationMode::GeometryCore)
1079     Записывает в EdgeSplitMode значение FMinimalMesh::EEdgeSplitMode::PreserveSeams
1082   Объявляет — FMinimalMesh Mesh(Verts, Indexes, MaterialIndexes, EdgeSplitMode, bTriangleSoup);
1083   Объявляет — Detail::FFunctorAdaptorDisplacementPolicy DisplacementPolicy(Mesh, GetDisplacement, GetErrorBounds, GetNumSamples);
1084   Объявляет — TessellatorT Tessellator(Mesh, DisplacementPolicy, Options);
1086 Иначе
1086   Если (Mode == AdaptiveTessellationMode::NaniteOriginal)
1088     Объявляет — FAdaptiveTessellator AdaptiveTessellator(Verts, Indexes, MaterialIndexes, TargetError, SampleRate, bCrackFree, GetDisplacement, GetErrorBounds, GetNumSamples, bApplyDisplacement);
1091   Иначе
1091     Если (Mode == AdaptiveTessellationMode::Validation)
1104       Объявляет — TArray< FLerpVert > VerticesCopy = Verts;
1105       Объявляет — TArray< uint32 > IndexesCopy = Indexes;
1106       Объявляет — TArray< int32 > MaterialIndexesCopy = MaterialIndexes;
1108       Объявляет — FMinimalMesh Mesh(VerticesCopy, IndexesCopy, MaterialIndexesCopy, FMinimalMesh::EEdgeSplitMode::AlwaysCrack, bTriangleSoup);
1109       Объявляет — Detail::FFunctorAdaptorDisplacementPolicy DisplacementPolicy(Mesh, GetDisplacement, GetErrorBounds, GetNumSamples);
1110       Объявляет — TessellatorT Tessellator(Mesh, DisplacementPolicy, Options);
1112       Объявляет — FAdaptiveTessellator AdaptiveTessellator(Verts, Indexes, MaterialIndexes, TargetError, SampleRate, bCrackFree, GetDisplacement, GetErrorBounds, GetNumSamples, bApplyDisplacement);
1115       Объявляет — const bool bEqual = (VerticesCopy == Verts) && (IndexesCopy == Indexes) && (MaterialIndexesCopy == MaterialIndexes);
1117       Если (bEqual)
1119         Вызывает UE_LOGF(LogStaticMesh, Display, "Nanite original and GeometryCore adaptive tessellation results are equal.")
1121       Иначе
1123         Вызывает UE_LOGF(LogStaticMesh, Error, "Nanite original and GeometryCore adaptive tessellation results are different.")
1127 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-959490"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 55 · prototype

```
Nanite::AdaptiveTessellation::FAdaptiveTessellator::FAdaptiveTessellator(TArray<FLerpVert> & InVerts,TArray<uint32> & InIndexes,TArray<int32> & InMaterialIndexes,float InTargetError,float InSampleRate,bool bCrackFree,FDispFunc InGetDisplacement,FBoundsFunc InGetErrorBounds,FNumFunc InGetNumSamples,bool bApplyDisplacement=true)
```

[Разбор связанной реализации](symbols-0960.md#sym-959462)

<a id="sym-959491"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::AddFindRequest

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 94 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::AddFindRequest(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959476)

<a id="sym-959492"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::RemoveSplitRequest

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 95 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::RemoveSplitRequest(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959477)

<a id="sym-959493"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::LinkEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 96 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::LinkEdge(int32 EdgeIndex0,int32 EdgeIndex1)
```

[Разбор связанной реализации](symbols-0960.md#sym-959478)

<a id="sym-959494"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::GetTriNormal

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 98 · prototype

```
FVector3f Nanite::AdaptiveTessellation::FAdaptiveTessellator::GetTriNormal(uint32 TriIndex) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959479)

<a id="sym-959495"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::CouldFlipEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 99 · prototype

```
bool Nanite::AdaptiveTessellation::FAdaptiveTessellator::CouldFlipEdge(uint32 EdgeIndex) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959480)

<a id="sym-959496"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 100 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::TryDelaunayFlip(uint32 EdgeIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959481)

<a id="sym-959497"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 102 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplit(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959470)

<a id="sym-959498"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 103 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::FindSplitBVH(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959472)

<a id="sym-959499"></a>

## Nanite::AdaptiveTessellation::FAdaptiveTessellator::SplitTriangle

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 104 · prototype

```
void Nanite::AdaptiveTessellation::FAdaptiveTessellator::SplitTriangle(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959475)

<a id="sym-959500"></a>

## Nanite::AdaptiveTessellation::TessellateAdaptive

Source/Developer/NaniteUtilities/Public/AdaptiveTessellator.h, строка 120 · prototype

```
void Nanite::AdaptiveTessellation::TessellateAdaptive(TArray<FLerpVert> & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,float TargetError,float SampleRate,bool bCrackFree,FDispFunc GetDisplacement,FBoundsFunc GetErrorBounds,FNumFunc GetNumSamples,bool bApplyDisplacement=true,int32 InMode=-1)
```

[Разбор связанной реализации](symbols-0960.md#sym-959489)

Комментарий исходника

```
Apply adaptive displacement to the input mesh.

@param Verts vertices
@param Indexes triangles, expressed as vertex indices grouped as triplets
@param MaterialIndexes material ids per triangle
@param TargetError refine until TargetError^2 is reached in GetErrorBounds callback.
@param SampleRate  feature size (one-dimensional) up to which features are sampled in the displacement function
@param bCrackFree if enabled, vertices that previously coincided remain at the same position even if disconnected
@param GetDisplacement callback to evaluate the displacement
@param GetErrorBounds callback to query an error interval at a subtriangle
@param GetNumSamples callback to query the number of samples for a subtriangle
```

<a id="sym-959501"></a>

## Nanite::InterpolateNormalsAndUVs

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 15 · function

```
void Nanite::InterpolateNormalsAndUVs(const FVector3f & Barycentrics,const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,FVector2f & OutUV,FVector3f & OutNormal)
```

AST · строки 15–31

```
23 Записывает в OutUV значение Vert0.UVs[0] * Barycentrics.X
24 Обновляет OutUV операцией += с Vert1.UVs[0] * Barycentrics.Y
25 Обновляет OutUV операцией += с Vert2.UVs[0] * Barycentrics.Z
27 Записывает в OutNormal значение Vert0.TangentZ * Barycentrics.X
28 Обновляет OutNormal операцией += с Vert1.TangentZ * Barycentrics.Y
29 Обновляет OutNormal операцией += с Vert2.TangentZ * Barycentrics.Z
30 Вызывает OutNormal.Normalize()
```

<a id="sym-959502"></a>

## Nanite::GetErrorBounds

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 33 · function

```
FVector2f Nanite::GetErrorBounds(const FVector3f Barycentrics[3],const FVector3f VertexNormals[3],const FVector2f VertexUVs[3],const FVector3f Displacements[3],const UE::Geometry::FDisplacementMap & DisplacementMap)
```

AST · строки 33–44

```
40 Возвращает UE::Geometry::TessellationUtil::CalculateErrorBounds( Barycentrics, VertexNormals, VertexUVs, Displacements, DisplacementMap, 0.f, FVector2f(1.f), // here, handle center and magnitude in displacement map 0)
```

<a id="sym-959503"></a>

## Nanite::GetErrorBounds

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 46 · function

```
FVector2f Nanite::GetErrorBounds(const FVector3f Barycentrics[3],const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,const FVector3f & Displacement0,const FVector3f & Displacement1,const FVector3f & Displacement2,const UE::Geometry::FDisplacementMap & DisplacementMap)
```

AST · строки 46–61

```
56 Объявляет — const FVector3f VertexNormals[] = { Vert0.TangentZ, Vert1.TangentZ, Vert2.TangentZ };
57 Объявляет — const FVector2f VertexUVs[] = { Vert0.UVs[0], Vert1.UVs[0], Vert2.UVs[0] };
58 Объявляет — const FVector3f Displacements[] = { Displacement0, Displacement1, Displacement2 };
60 Возвращает GetErrorBounds(Barycentrics, VertexNormals, VertexUVs, Displacements, DisplacementMap)
```

<a id="sym-959504"></a>

## Nanite::GetNumSamples

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 64 · function

```
int32 Nanite::GetNumSamples(const UE::Math::TVector<T> Barycentrics[3],const FVector2f VertexUVs[3],const FVector2f MapRes)
```

AST · строки 64–92

```
69 Объявляет — FVector2f UVs[3];
70 Цикл — for (int k = 0; k < 3; k++)
72   Записывает в UVs[k] значение VertexUVs[0] * Barycentrics[k].X
73   Обновляет UVs[k] операцией += с VertexUVs[1] * Barycentrics[k].Y
74   Обновляет UVs[k] операцией += с VertexUVs[2] * Barycentrics[k].Z
76   Обновляет UVs[k].X операцией *= с MapRes[0]
77   Обновляет UVs[k].Y операцией *= с MapRes[1]
80 Объявляет — FVector2f Edge01 = UVs[1] - UVs[0];
81 Объявляет — FVector2f Edge12 = UVs[2] - UVs[1];
82 Объявляет — FVector2f Edge20 = UVs[0] - UVs[2];
84 Объявляет — T MaxEdgeLength = FMath::Sqrt(FMath::Max3( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared()));
89 Объявляет — T AreaInTexels = FMath::Abs(0.5 * (Edge01 ^ Edge12));
91 Возвращает static_cast<int32>(FMath::CeilToInt(FMath::Max(MaxEdgeLength, AreaInTexels)))
```

<a id="sym-959505"></a>

## Nanite::DisplacementPolicyFunctor::DisplacementPolicyFunctor

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 133 · function

```
Nanite::DisplacementPolicyFunctor::DisplacementPolicyFunctor(FMinimalMesh & InMesh,FDispFunc InGetDisplacement,FVectorDispFunc InGetVectorDisplacement,FBoundsFunc InGetErrorBounds,FNumFunc InGetNumSamples)
```

AST · строки 133–144

```
138 Инициализирует — : Mesh(InMesh) , GetDisplacementFunc(InGetDisplacement) , GetVectorDisplacementFunc(InGetVectorDisplacement) , GetErrorBoundsFunc(InGetErrorBounds) , GetNumSamplesFunc(InGetNumSamples)
143 Пустое тело функции.
```

<a id="sym-959506"></a>

## Nanite::DisplacementPolicyFunctor::GetVertexDisplacement

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 146 · function

```
FVector3f Nanite::DisplacementPolicyFunctor::GetVertexDisplacement(const int32 VertexIndex,const int32 TriIndex) const
```

AST · строки 146–149

```
148 Возвращает GetDisplacementFunc(FVector3f(1.f, 0.f, 0.f), Mesh.Verts[VertexIndex], Mesh.Verts[VertexIndex], Mesh.Verts[VertexIndex], Mesh.MaterialIndexes[TriIndex])
```

<a id="sym-959507"></a>

## Nanite::DisplacementPolicyFunctor::GetDisplacement

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 151 · function

```
FVector3f Nanite::DisplacementPolicyFunctor::GetDisplacement(const FVector3f Barycentrics,const int TriIndex) const
```

AST · строки 151–155

```
153 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
154 Возвращает GetDisplacementFunc(Barycentrics, Mesh.Verts[Triangle.A], Mesh.Verts[Triangle.B], Mesh.Verts[Triangle.C], Mesh.MaterialIndexes[TriIndex])
```

<a id="sym-959508"></a>

## Nanite::DisplacementPolicyFunctor::GetErrorBounds

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 157 · function

```
FVector2f Nanite::DisplacementPolicyFunctor::GetErrorBounds(const FVector3f * const Barycentrics,const FVector3f Displacement0,const FVector3f Displacement1,const FVector3f Displacement2,const int TriIndex)
```

AST · строки 157–165

```
159 Возвращает GetErrorBoundsFunc( Barycentrics, Mesh.Verts[Mesh.GetVertexIndex(TriIndex, 0)], Mesh.Verts[Mesh.GetVertexIndex(TriIndex, 1)], Mesh.Verts[Mesh.GetVertexIndex(TriIndex, 2)], Displacement0, Displacement1, Displacement2, Mesh.MaterialIndexes[TriIndex] )
```

<a id="sym-959509"></a>

## Nanite::DisplacementPolicyFunctor::GetNumSamples

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorDisplace.h, строка 167 · function

```
int32 Nanite::DisplacementPolicyFunctor::GetNumSamples(const FVector3f * const Barycentrics,const FIndex3i & Triangle,const int TriIndex) const
```

Возвращает результат GetNumSamplesFunc с аргументами Barycentrics, Mesh.Verts[Triangle.A], Mesh.Verts[Triangle.B], Mesh.Verts[Triangle.C], Mesh.MaterialIndexes[TriIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetNumSamplesFunc(Barycentrics, Mesh.Verts[Triangle.A], Mesh.Verts[Triangle.B], Mesh.Verts[Triangle.C], Mesh.MaterialIndexes[TriIndex])
```

<a id="sym-959510"></a>

## Nanite::FMinimalMesh::FMinimalMesh

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 35 · function

```
Nanite::FMinimalMesh::FMinimalMesh(TArray<FLerpVert> & InVerts,TArray<uint32> & InIndexes,TArray<int32> & InMaterialIndexes,EEdgeSplitMode InEdgeSplitMode,bool bInTriangleSoup)
```

AST с фрагментами · строки 35–106

```
41 Инициализирует — : Verts(InVerts) , Indexes(InIndexes) , MaterialIndexes(InMaterialIndexes) , EdgeSplitMode(InEdgeSplitMode) , bTriangleSoup(bInTriangleSoup)
47 Вызывает AdjEdges.Init( -1, HalfEdgeCount() )
50 Если (!bTriangleSoup)
52   Операция — struct FSortEdge { size_t EdgeIndex; int32 VtxA, VtxB; FORCEINLINE bool operator<(const FSortEdge& other) const { return VtxA < other.VtxA || (VtxA == other.VtxA && VtxB < other.VtxB); } }
63   Объявляет — TArray<FSortEdge> SortedHalfEdges;
64   Вызывает SortedHalfEdges.Reserve(AdjEdges.Num())
66   Объявляет — const size_t NumEdges = HalfEdgeCount();
67   Цикл — for( size_t i = 0; i < NumEdges; ++i )
69     Объявляет — const int32 V0 = Indexes[i];
70     Объявляет — const int32 V1 = Indexes[Cycle3(i)];
71     Вызывает SortedHalfEdges.Emplace( i, V0 < V1 ? V0 : V1, V0 < V1 ? V1 : V0 )
73   Вызывает SortedHalfEdges.Sort()
75   Цикл — for ( size_t i = 0; i < NumEdges-1; ++i)
77     Если (SortedHalfEdges[i].VtxA == SortedHalfEdges[i+1].VtxA && SortedHalfEdges[i].VtxB == SortedHalfEdges[i+1].VtxB)
79       Записывает в AdjEdges[SortedHalfEdges[i ].EdgeIndex] значение SortedHalfEdges[i+1].EdgeIndex
80       Записывает в AdjEdges[SortedHalfEdges[i+1].EdgeIndex] значение SortedHalfEdges[i ].EdgeIndex
81       Операция — ++i
85 Иначе
87   Объявляет — FEdgeHash EdgeHash( HalfEdgeCount() );
88   Цикл — for( int32 EdgeIndex = 0; EdgeIndex < HalfEdgeCount(); EdgeIndex++ )
90     Вызывает EdgeHash.ForAllMatching( EdgeIndex, true, [ this ]( int32 CornerIndex ) { return Verts[ Indexes[ CornerIndex ] ].Position; }, [&]( int32 EdgeIndex0, int32 EdgeIndex1 ) { if( AdjEdges[ EdgeIndex0 ] < 0 && AdjEdges[ EdgeIndex1 ] < 0 ) { AdjEdges[ EdgeIndex0 ] = EdgeIndex1; AdjEdges[ EdgeIndex1 ] = EdgeIndex0; } } )
```

<a id="sym-959511"></a>

## Nanite::FMinimalMesh::FMinimalMesh::FSortEdge::operator <

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 57 · function

```
bool Nanite::FMinimalMesh::FMinimalMesh::FSortEdge::operator <(const FSortEdge & other) const
```

AST · строки 57–60

```
59 Возвращает VtxA < other.VtxA || (VtxA == other.VtxA && VtxB < other.VtxB)
```

<a id="sym-959512"></a>

## Nanite::FMinimalMesh::FMinimalMesh::__anon4bbf72b50102

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 92 · function

```
Nanite::FMinimalMesh::FMinimalMesh::__anon4bbf72b50102( int32 CornerIndex )
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [ this ]
93 Возвращает Verts[ Indexes[ CornerIndex ] ].Position
```

<a id="sym-959513"></a>

## Nanite::FMinimalMesh::FMinimalMesh::__anon4bbf72b50202

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 96 · function

```
Nanite::FMinimalMesh::FMinimalMesh::__anon4bbf72b50202( int32 EdgeIndex0, int32 EdgeIndex1 )
```

Лямбда AST · строки 96–103

```
95 Захват лямбды — [&]
97 Если ( AdjEdges[ EdgeIndex0 ] < 0 && AdjEdges[ EdgeIndex1 ] < 0 )
100   Записывает в AdjEdges[ EdgeIndex0 ] значение EdgeIndex1
101   Записывает в AdjEdges[ EdgeIndex1 ] значение EdgeIndex0
```

<a id="sym-959514"></a>

## Nanite::FMinimalMesh::GetVertexIndex

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 112 · function

```
int32 Nanite::FMinimalMesh::GetVertexIndex(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 112–118

```
114 Вызывает check(TriEdgeIndex < 3)
115 Вызывает check(TriIndex < MaxTriID())
117 Возвращает Indexes[TriIndex * 3 + TriEdgeIndex]
```

<a id="sym-959515"></a>

## Nanite::FMinimalMesh::GetTriangle

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 120 · function

```
FIndex3i Nanite::FMinimalMesh::GetTriangle(const int32 TriIndex) const
```

AST · строки 120–130

```
122 Вызывает check(TriIndex < MaxTriID())
123 Вызывает check(TriIndex >= 0)
125 Вызывает check(Indexes[TriIndex * 3 + 0] <= uint32(std::numeric_limits<int32>::max()))
126 Вызывает check(Indexes[TriIndex * 3 + 1] <= uint32(std::numeric_limits<int32>::max()))
127 Вызывает check(Indexes[TriIndex * 3 + 2] <= uint32(std::numeric_limits<int32>::max()))
129 Возвращает { int32(Indexes[TriIndex * 3 + 0]), int32(Indexes[TriIndex * 3 + 1]), int32(Indexes[TriIndex * 3 + 2]) }
```

<a id="sym-959516"></a>

## Nanite::FMinimalMesh::GetVertexPosition

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 132 · function

```
FVector3f Nanite::FMinimalMesh::GetVertexPosition(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 132–135

```
134 Возвращает Verts[GetVertexIndex(TriIndex, TriEdgeIndex)].Position
```

<a id="sym-959517"></a>

## Nanite::FMinimalMesh::GetVertexPosition

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 137 · function

```
FVector3f Nanite::FMinimalMesh::GetVertexPosition(const int32 VertexIndex) const
```

AST · строки 137–140

```
139 Возвращает Verts[VertexIndex].Position
```

<a id="sym-959518"></a>

## Nanite::FMinimalMesh::SetVertexPosition

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 142 · function

```
void Nanite::FMinimalMesh::SetVertexPosition(const int32 VertexIndex,const FVector3f Position) const
```

AST · строки 142–145

```
144 Записывает в Verts[VertexIndex].Position значение Position
```

<a id="sym-959519"></a>

## Nanite::FMinimalMesh::GetTriVertices

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 147 · function

```
void Nanite::FMinimalMesh::GetTriVertices(const int32 TriIndex,FVector3f & v0,FVector3f & v1,FVector3f & v2) const
```

AST · строки 147–152

```
149 Записывает в v0 значение Verts[GetVertexIndex(TriIndex, 0)].Position
150 Записывает в v1 значение Verts[GetVertexIndex(TriIndex, 1)].Position
151 Записывает в v2 значение Verts[GetVertexIndex(TriIndex, 2)].Position
```

<a id="sym-959520"></a>

## Nanite::FMinimalMesh::MaxVertexID

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 154 · function

```
int32 Nanite::FMinimalMesh::MaxVertexID() const
```

Возвращает результат Verts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Verts.Num()
```

<a id="sym-959521"></a>

## Nanite::FMinimalMesh::IsValidVertex

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 159 · function

```
bool Nanite::FMinimalMesh::IsValidVertex(const int32 VertexID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–162

```
161 Возвращает true
```

<a id="sym-959522"></a>

## Nanite::FMinimalMesh::MaxTriID

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 164 · function

```
int32 Nanite::FMinimalMesh::MaxTriID() const
```

AST · строки 164–167

```
166 Возвращает Indexes.Num() / 3
```

<a id="sym-959523"></a>

## Nanite::FMinimalMesh::IsValidTri

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 169 · function

```
bool Nanite::FMinimalMesh::IsValidTri(const int32 TriIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–172

```
171 Возвращает true
```

<a id="sym-959524"></a>

## Nanite::FMinimalMesh::GetAdjTriangle

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 175 · function

```
int32 Nanite::FMinimalMesh::GetAdjTriangle(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 175–183

```
177 Объявляет — const int32 AdjEdge = AdjEdges[TriIndex * 3 + TriEdgeIndex];
179 Если (AdjEdge < 0)
180   Возвращает IndexConstants::InvalidID
182 Возвращает AdjEdge / 3
```

<a id="sym-959525"></a>

## Nanite::FMinimalMesh::GetAdjEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 186 · function

```
TPair<int32,int32> Nanite::FMinimalMesh::GetAdjEdge(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 186–194

```
188 Объявляет — const int32 AdjEdge = AdjEdges[TriIndex * 3 + TriEdgeIndex];
190 Если (AdjEdge < 0)
191   Возвращает { -1, -1 }
193 Возвращает { AdjEdge / 3, AdjEdge % 3 }
```

<a id="sym-959526"></a>

## Nanite::FMinimalMesh::EdgeManifoldCheck

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 196 · function

```
bool Nanite::FMinimalMesh::EdgeManifoldCheck(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 196–212

```
198 Объявляет — const int32 EdgeIndex = TriIndex * 3 + TriEdgeIndex;
199 Объявляет — const int32 AdjEdgeIndex = AdjEdges[EdgeIndex];
201 Если (AdjEdgeIndex < 0)
202   Возвращает true
205 Если ( Indexes[EdgeIndex] != Indexes[ Cycle3( AdjEdgeIndex ) ] || Indexes[ Cycle3( EdgeIndex ) ] != Indexes[ AdjEdgeIndex ] )
208   Возвращает false
211 Возвращает true
```

<a id="sym-959527"></a>

## Nanite::FMinimalMesh::AllowEdgeFlip

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 214 · function

```
bool Nanite::FMinimalMesh::AllowEdgeFlip(const int32 TriIndex,const int32 TriEdgeIndex,const int32 AdjTriIndex) const
```

AST · строки 214–217

```
216 Возвращает (MaterialIndexes[TriIndex] == MaterialIndexes[AdjTriIndex])
```

<a id="sym-959528"></a>

## Nanite::FMinimalMesh::AllowEdgeSplit

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 219 · function

```
bool Nanite::FMinimalMesh::AllowEdgeSplit(const int32 TriIndex,const int32 TriEdgeIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–222

```
221 Возвращает true
```

<a id="sym-959529"></a>

## Nanite::FMinimalMesh::GetTriangleNormal

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 224 · function

```
FVector3f Nanite::FMinimalMesh::GetTriangleNormal(const int32 TriIndex) const
```

AST · строки 224–235

```
226 Объявляет — const FVector3f& p0 = Verts[Indexes[TriIndex * 3 + 0]].Position;
227 Объявляет — const FVector3f& p1 = Verts[Indexes[TriIndex * 3 + 1]].Position;
228 Объявляет — const FVector3f& p2 = Verts[Indexes[TriIndex * 3 + 2]].Position;
230 Объявляет — const FVector3f Edge01 = p1 - p0;
231 Объявляет — const FVector3f Edge12 = p2 - p1;
232 Объявляет — const FVector3f Edge20 = p0 - p2;
234 Возвращает (Edge01 ^ Edge20).GetSafeNormal()
```

<a id="sym-959530"></a>

## Nanite::FMinimalMesh::SplitEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 238 · prototype

```
UE::Geometry::FEdgeSplitInfo Nanite::FMinimalMesh::SplitEdge(const int32 TriIndex,const int32 TriEdgeIndex,const float SplitWeight)
```

[Разбор связанной реализации](symbols-0960.md#sym-959541)

Комментарий исходника

```
Split given triangle edge. The new position is SplitWeight * V0 + (1-SplitWeight) * V1.
```

<a id="sym-959531"></a>

## Nanite::FMinimalMesh::PokeTriangle

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 241 · prototype

```
UE::Geometry::FPokeInfo Nanite::FMinimalMesh::PokeTriangle(const int32 TriIndex,const FVector3f Barycentrics)
```

[Разбор связанной реализации](symbols-0960.md#sym-959542)

Комментарий исходника

```
Introduce new vertex in triangle, connect to all three vertices and split into three new triangles.
```

<a id="sym-959532"></a>

## Nanite::FMinimalMesh::FlipEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 243 · prototype

```
UE::Geometry::FFlipEdgeInfo Nanite::FMinimalMesh::FlipEdge(const int32 TriIndex,const int32 TriEdgeIndex)
```

[Разбор связанной реализации](symbols-0960.md#sym-959543)

<a id="sym-959533"></a>

## Nanite::FMinimalMesh::IsTriangleSoup

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 245 · function

```
bool Nanite::FMinimalMesh::IsTriangleSoup() const
```

AST · строки 245–248

```
247 Возвращает bTriangleSoup
```

<a id="sym-959534"></a>

## Nanite::FMinimalMesh::GetLerpVert

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 254 · function

```
const FLerpVert & Nanite::FMinimalMesh::GetLerpVert(const int32 Idx) const
```

Возвращает результат индексирования Verts значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Verts.

Границы Ctags · строки 254–257

```
256 Возвращает Verts[Idx]
```

<a id="sym-959535"></a>

## Nanite::FMinimalMesh::GetMaterialIndex

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 259 · function

```
int32 Nanite::FMinimalMesh::GetMaterialIndex(const int32 TriIndex) const
```

Возвращает результат индексирования MaterialIndexes значением TriIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MaterialIndexes.

AST · строки 259–262

```
261 Возвращает MaterialIndexes[TriIndex]
```

<a id="sym-959536"></a>

## Nanite::FMinimalMesh::AddInterpolatedVertex

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 266 · function

```
int32 Nanite::FMinimalMesh::AddInterpolatedVertex(const FVector3f Barycentrics,const int32 TriIndex)
```

AST · строки 266–285

```
268 Вызывает ensure( FMath::Abs( Barycentrics.X + Barycentrics.Y + Barycentrics.Z - 1.0f ) < 1e-4f )
269 Вызывает ensure( 0.0f <= Barycentrics.X && Barycentrics.X < 1.0f )
270 Вызывает ensure( 0.0f <= Barycentrics.Y && Barycentrics.Y < 1.0f )
271 Вызывает ensure( 0.0f <= Barycentrics.Z && Barycentrics.Z < 1.0f )
273 Объявляет — const FIndex3i Tri = GetTriangle(TriIndex);
275 Объявляет — const FLerpVert& Vert0 = Verts[ Tri.A ];
276 Объявляет — const FLerpVert& Vert1 = Verts[ Tri.B ];
277 Объявляет — const FLerpVert& Vert2 = Verts[ Tri.C ];
279 Объявляет — FLerpVert NewVert;
280 Записывает в NewVert значение Vert0 * Barycentrics.X
281 Обновляет NewVert операцией += с Vert1 * Barycentrics.Y
282 Обновляет NewVert операцией += с Vert2 * Barycentrics.Z
284 Возвращает Verts.Add( NewVert )
```

<a id="sym-959537"></a>

## Nanite::FMinimalMesh::AddInterpolatedVertex

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 288 · function

```
int32 Nanite::FMinimalMesh::AddInterpolatedVertex(const FVector2f Barycentrics,int32 VertexIndex0,int32 VertexIndex1)
```

AST · строки 288–302

```
290 Вызывает ensure(FMath::Abs(Barycentrics.X + Barycentrics.Y - 1.0f) < 1e-4f)
291 Вызывает ensure(0.0f <= Barycentrics.X && Barycentrics.X < 1.0f)
292 Вызывает ensure(0.0f <= Barycentrics.Y && Barycentrics.Y < 1.0f)
294 Объявляет — const FLerpVert& Vert0 = Verts[VertexIndex0];
295 Объявляет — const FLerpVert& Vert1 = Verts[VertexIndex1];
297 Объявляет — FLerpVert NewVert;
298 Записывает в NewVert значение Vert0 * Barycentrics.X
299 Обновляет NewVert операцией += с Vert1 * Barycentrics.Y
301 Возвращает Verts.Add(NewVert)
```

<a id="sym-959538"></a>

## Nanite::FMinimalMesh::HalfEdgeCount

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 304 · function

```
int32 Nanite::FMinimalMesh::HalfEdgeCount() const
```

Возвращает результат Indexes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает Indexes.Num()
```

<a id="sym-959539"></a>

## Nanite::FMinimalMesh::LinkEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 309 · function

```
void Nanite::FMinimalMesh::LinkEdge(int32 EdgeIndex0,int32 EdgeIndex1)
```

AST · строки 309–319

```
311 Записывает в AdjEdges[ EdgeIndex0 ] значение EdgeIndex1
312 Если ( EdgeIndex1 >= 0 )
314   Записывает в AdjEdges[ EdgeIndex1 ] значение EdgeIndex0
316   Вызывает check( Verts[ Indexes[ EdgeIndex0 ] ].Position == Verts[ Indexes[ Cycle3( EdgeIndex1 ) ] ].Position )
317   Вызывает check( Verts[ Indexes[ EdgeIndex1 ] ].Position == Verts[ Indexes[ Cycle3( EdgeIndex0 ) ] ].Position )
```

<a id="sym-959540"></a>

## Nanite::FMinimalMesh::HasIdenticalUVs

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 321 · function

```
bool Nanite::FMinimalMesh::HasIdenticalUVs(uint32 VID0,uint32 VID1)
```

AST · строки 321–338

```
323 Если (VID0 == VID1)
325   Возвращает true
327 Объявляет — const FLerpVert Vert0 = Verts[VID0];
328 Объявляет — const FLerpVert Vert1 = Verts[VID1];
330 Цикл — for (uint32 I = 0; I < MAX_STATIC_TEXCOORDS; ++I)
332   Если (Vert0.UVs[I] != Vert1.UVs[I])
334     Возвращает false
337 Возвращает true
```

<a id="sym-959541"></a>

## Nanite::FMinimalMesh::SplitEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 354 · function

```
UE::Geometry::FEdgeSplitInfo Nanite::FMinimalMesh::SplitEdge(const int32 TriIndex,const int32 TriEdgeIndex,const float SplitWeight)
```

AST · строки 354–470

```
356 Объявляет — UE::Geometry::FEdgeSplitInfo SplitInfo;
358 Объявляет — const FIndex3i Triangle = GetTriangle(TriIndex);
359 Объявляет — int32 NewIndex = AddInterpolatedVertex(FVector2f(SplitWeight, 1.f - SplitWeight), GetVertexIndex(TriIndex, TriEdgeIndex), GetVertexIndex(TriIndex, Cycle3(TriEdgeIndex)));
362 Записывает в SplitInfo.NewVertIndex[0] значение NewIndex
365 Объявляет — int32 Edge[2];
366 Записывает в Edge[0] значение TriIndex * 3 + TriEdgeIndex
367 Записывает в Edge[1] значение AdjEdges[ Edge[0] ]
369 Объявляет — const int32 NumNewTris = Edge[1] < 0 ? 1 : 2;
371 Записывает в SplitInfo.OldTriIndex[0] значение TriIndex
372 Записывает в SplitInfo.OldTriIndex[1] значение Edge[1] / 3
374 Записывает в SplitInfo.NewTriIndex[0] значение MaxTriID()
375 Записывает в SplitInfo.NewTriIndex[1] значение SplitInfo.NewTriIndex[0] + 1
377 Объявляет — bool bIsSeam = false;
378 Если ( Edge[1] < 0 )
380   Записывает в SplitInfo.OldTriIndex[1] значение -1
381   Записывает в SplitInfo.NewTriIndex[1] значение -1
382   Записывает в SplitInfo.NewVertIndex[1] значение -1
384 Иначе
386   Вызывает check( Verts[ Indexes[ Edge[0] ] ].Position == Verts[ Indexes[ Cycle3( Edge[1] ) ] ].Position )
387   Вызывает check( Verts[ Indexes[ Edge[1] ] ].Position == Verts[ Indexes[ Cycle3( Edge[0] ) ] ].Position )
388   Если (EdgeSplitMode == EEdgeSplitMode::PreserveSeams)
391     Если (MaterialIndexes[SplitInfo.OldTriIndex[0]] != MaterialIndexes[SplitInfo.OldTriIndex[1]])
393       Записывает в bIsSeam значение true
395     Иначе
395       Если (!HasIdenticalUVs(Indexes[Edge[0]], Indexes[Cycle3(Edge[1])]) || !HasIdenticalUVs(Indexes[Edge[1]], Indexes[Cycle3(Edge[0])]))
398         Записывает в bIsSeam значение true
416 Цикл — for( int32 j = 0; j < NumNewTris; j++ )
418   Объявляет — const uint32 e0 = Edge[j];
419   Объявляет — const uint32 e1 = Cycle3( Edge[j] );
420   Объявляет — const uint32 e2 = Cycle3( Edge[j], 2 );
422   Объявляет — uint32 OldIndex0 = Indexes[ e0 ];
423   Объявляет — uint32 OldIndex1 = Indexes[ e1 ];
424   Объявляет — uint32 OldIndex2 = Indexes[ e2 ];
426   Объявляет — int32 OldAdjEdge1 = AdjEdges[ e1 ];
427   Объявляет — int32 OldAdjEdge2 = AdjEdges[ e2 ];
429   Если ( j == 1 )
432     Если (EdgeSplitMode == EEdgeSplitMode::CrackFree || (EdgeSplitMode == EEdgeSplitMode::PreserveSeams && !bIsSeam))
435       Записывает в SplitInfo.NewVertIndex[j] значение SplitInfo.NewVertIndex[0]
437     Иначе
439       Записывает в NewIndex значение AddInterpolatedVertex(FVector2f(SplitWeight, 1.f - SplitWeight), OldIndex1, OldIndex0)
440       Записывает в SplitInfo.NewVertIndex[j] значение NewIndex
444   Вызывает Indexes.AddUninitialized(3)
445   Вызывает AdjEdges.AddUninitialized(3)
446   Вызывает MaterialIndexes.Add( CopyTemp( MaterialIndexes[ SplitInfo.OldTriIndex[j] ] ) )
449   Объявляет — uint32 i = SplitInfo.OldTriIndex[j] * 3;
450   Записывает в Indexes[ i + 0 ] значение NewIndex
451   Записывает в Indexes[ i + 1 ] значение OldIndex1
452   Записывает в Indexes[ i + 2 ] значение OldIndex2
454   Записывает в AdjEdges[ i + 0 ] значение SplitInfo.NewTriIndex[j^1] * 3
455   Вызывает LinkEdge( i + 1, OldAdjEdge1 )
456   Записывает в AdjEdges[ i + 2 ] значение SplitInfo.NewTriIndex[j] * 3 + 1
459   Записывает в i значение SplitInfo.NewTriIndex[j] * 3
460   Записывает в Indexes[ i + 0 ] значение OldIndex0
461   Записывает в Indexes[ i + 1 ] значение NewIndex
462   Записывает в Indexes[ i + 2 ] значение OldIndex2
464   Записывает в AdjEdges[ i + 0 ] значение SplitInfo.OldTriIndex[j^1] * 3
465   Записывает в AdjEdges[ i + 1 ] значение SplitInfo.OldTriIndex[j] * 3 + 2
466   Вызывает LinkEdge( i + 2, OldAdjEdge2 )
469 Возвращает SplitInfo
```

<a id="sym-959542"></a>

## Nanite::FMinimalMesh::PokeTriangle

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 472 · function

```
UE::Geometry::FPokeInfo Nanite::FMinimalMesh::PokeTriangle(const int32 TriIndex,const FVector3f Barycentrics)
```

AST · строки 472–529

```
474 Объявляет — UE::Geometry::FPokeInfo PokeInfo;
476 Объявляет — const FIndex3i Tri = GetTriangle(TriIndex);
477 Объявляет — const int32 NewIndex = AddInterpolatedVertex(Barycentrics, TriIndex);
479 Вызывает ensure( FMath::Abs( Barycentrics.X + Barycentrics.Y + Barycentrics.Z - 1.0f ) < 1e-4f )
480 Вызывает ensure( 0.0f <= Barycentrics.X && Barycentrics.X < 1.0f )
481 Вызывает ensure( 0.0f <= Barycentrics.Y && Barycentrics.Y < 1.0f )
482 Вызывает ensure( 0.0f <= Barycentrics.Z && Barycentrics.Z < 1.0f )
484 Объявляет — const FLerpVert& Vert0 = Verts[ Tri.A ];
485 Объявляет — const FLerpVert& Vert1 = Verts[ Tri.B ];
486 Объявляет — const FLerpVert& Vert2 = Verts[ Tri.C ];
488 Объявляет — FLerpVert NewVert;
489 Записывает в NewVert значение Vert0 * Barycentrics.X
490 Обновляет NewVert операцией += с Vert1 * Barycentrics.Y
491 Обновляет NewVert операцией += с Vert2 * Barycentrics.Z
493 Объявляет — int32 OldAdjEdges[3];
494 Записывает в OldAdjEdges[0] значение AdjEdges[ TriIndex * 3 + 0 ]
495 Записывает в OldAdjEdges[1] значение AdjEdges[ TriIndex * 3 + 1 ]
496 Записывает в OldAdjEdges[2] значение AdjEdges[ TriIndex * 3 + 2 ]
498 Записывает в PokeInfo.NewTriIndex[0] значение TriIndex
499 Записывает в PokeInfo.NewTriIndex[1] значение MaxTriID()
500 Записывает в PokeInfo.NewTriIndex[2] значение PokeInfo.NewTriIndex[1] + 1
503 Вызывает Indexes.AddUninitialized(6)
504 Вызывает AdjEdges.AddUninitialized(6)
505 Вызывает MaterialIndexes.AddUninitialized(2)
507 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
509   Объявляет — const uint32 e0 = EdgeIndex;
510   Объявляет — const uint32 e1 = (1 << e0) & 3;
511   Объявляет — const uint32 e2 = (1 << e1) & 3;
513   Объявляет — uint32 i = PokeInfo.NewTriIndex[ EdgeIndex ] * 3;
514   Записывает в Indexes[ i + 0 ] значение Tri[ e0 ]
515   Записывает в Indexes[ i + 1 ] значение Tri[ e1 ]
516   Записывает в Indexes[ i + 2 ] значение NewIndex
518   Вызывает LinkEdge( i + 0, OldAdjEdges[ e0 ] )
519   Записывает в AdjEdges[ i + 1 ] значение PokeInfo.NewTriIndex[ e1 ] * 3 + 2
520   Записывает в AdjEdges[ i + 2 ] значение PokeInfo.NewTriIndex[ e2 ] * 3 + 1
522   Записывает в MaterialIndexes[ PokeInfo.NewTriIndex[ EdgeIndex ] ] значение MaterialIndexes[ TriIndex ]
525 Записывает в PokeInfo.EdgeIndex[0] значение PokeInfo.EdgeIndex[1] = PokeInfo.EdgeIndex[2] = 0
526 Записывает в PokeInfo.NewVertIndex значение NewIndex
528 Возвращает PokeInfo
```

<a id="sym-959543"></a>

## Nanite::FMinimalMesh::FlipEdge

Source/Developer/NaniteUtilities/Public/AdaptiveTessellatorMesh.h, строка 531 · function

```
UE::Geometry::FFlipEdgeInfo Nanite::FMinimalMesh::FlipEdge(const int32 TriIndex,const int32 TriEdgeIndex)
```

AST · строки 531–583

```
533 Объявляет — const int32 EdgeIndex = TriIndex * 3 + TriEdgeIndex;
534 Объявляет — const int32 AdjEdge = AdjEdges[ EdgeIndex ];
535 Вызывает check(AdjEdge >= 0)
537 Объявляет — const int32 AdjTriIndex = AdjEdge / 3;
552 Объявляет — const int32 eA = TriIndex * 3 + ( EdgeIndex + 2 ) % 3;
553 Объявляет — const int32 eB = AdjTriIndex * 3 + ( AdjEdge + 1 ) % 3;
554 Объявляет — const int32 eC = AdjTriIndex * 3 + ( AdjEdge + 2 ) % 3;
555 Объявляет — const int32 eD = TriIndex * 3 + ( EdgeIndex + 1 ) % 3;
557 Объявляет — int32 IndexA = Indexes[ eA ];
558 Объявляет — int32 IndexB = Indexes[ eB ];
559 Объявляет — int32 IndexC = Indexes[ eC ];
560 Объявляет — int32 IndexD = Indexes[ eD ];
562 Объявляет — int32 AdjEdgeA = AdjEdges[ eA ];
563 Объявляет — int32 AdjEdgeB = AdjEdges[ eB ];
564 Объявляет — int32 AdjEdgeC = AdjEdges[ eC ];
565 Объявляет — int32 AdjEdgeD = AdjEdges[ eD ];
567 Записывает в Indexes[ TriIndex * 3 + 0 ] значение IndexC
568 Записывает в Indexes[ TriIndex * 3 + 1 ] значение IndexA
569 Записывает в Indexes[ TriIndex * 3 + 2 ] значение IndexB
571 Записывает в Indexes[ AdjTriIndex * 3 + 0 ] значение IndexA
572 Записывает в Indexes[ AdjTriIndex * 3 + 1 ] значение IndexC
573 Записывает в Indexes[ AdjTriIndex * 3 + 2 ] значение IndexD
575 Вызывает LinkEdge( TriIndex * 3 , AdjTriIndex * 3 )
576 Вызывает LinkEdge( TriIndex * 3 + 1, AdjEdgeA )
577 Вызывает LinkEdge( TriIndex * 3 + 2, AdjEdgeB )
579 Вызывает LinkEdge( AdjTriIndex * 3 + 1, AdjEdgeC )
580 Вызывает LinkEdge( AdjTriIndex * 3 + 2, AdjEdgeD )
582 Возвращает { { TriIndex, AdjTriIndex }, { 0, 0 } }
```

<a id="sym-959544"></a>

## FLerpVert::FLerpVert

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 20 · function

```
FLerpVert::FLerpVert()
```

AST · строки 20–26

```
22 Цикл — for (uint32 i = 0; i < MAX_STATIC_TEXCOORDS; i++)
24   Записывает в UVs[i] значение FVector2f(0.f)
```

<a id="sym-959545"></a>

## FLerpVert::FLerpVert

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 28 · function

```
FLerpVert::FLerpVert(FStaticMeshBuildVertex In)
```

AST · строки 28–38

```
29 Инициализирует — : Position( In.Position ) , TangentX( In.TangentX ) , TangentY( In.TangentY ) , TangentZ( In.TangentZ )
34 Цикл — for( uint32 i = 0; i < MAX_STATIC_TEXCOORDS; i++ )
35   Записывает в UVs[i] значение In.UVs[i]
37 Записывает в Color значение In.Color.ReinterpretAsLinear()
```

<a id="sym-959546"></a>

## FLerpVert::operator FStaticMeshBuildVertex

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 40 · function

```
FLerpVert::operator FStaticMeshBuildVertex() const
```

Границы Ctags · строки 40–53

```
42 Объявляет — FStaticMeshBuildVertex Vert;
43 Записывает в Vert.Position значение Position
44 Записывает в Vert.TangentX значение TangentX
45 Записывает в Vert.TangentY значение TangentY
46 Записывает в Vert.TangentZ значение TangentZ
47 Записывает в Vert.Color значение Color.ToFColor( false )
49 Цикл — for( uint32 i = 0; i < MAX_STATIC_TEXCOORDS; i++ )
50   Записывает в Vert.UVs[i] значение UVs[i]
52 Возвращает Vert
```

<a id="sym-959547"></a>

## FLerpVert::operator +=

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 55 · function

```
FLerpVert & FLerpVert::operator +=(const FLerpVert & Other)
```

Границы Ctags · строки 55–67

```
57 Обновляет Position операцией += с Other.Position
58 Обновляет TangentX операцией += с Other.TangentX
59 Обновляет TangentY операцией += с Other.TangentY
60 Обновляет TangentZ операцией += с Other.TangentZ
61 Обновляет Color операцией += с Other.Color
63 Цикл — for( uint32 i = 0; i < MAX_STATIC_TEXCOORDS; i++ )
64   Обновляет UVs[i] операцией += с Other.UVs[i]
66 Возвращает *this
```

<a id="sym-959548"></a>

## FLerpVert::operator *

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 69 · function

```
FLerpVert FLerpVert::operator *(const float a) const
```

AST · строки 69–82

```
71 Объявляет — FLerpVert Vert;
72 Записывает в Vert.Position значение Position * a
73 Записывает в Vert.TangentX значение TangentX * a
74 Записывает в Vert.TangentY значение TangentY * a
75 Записывает в Vert.TangentZ значение TangentZ * a
76 Записывает в Vert.Color значение Color * a
78 Цикл — for( uint32 i = 0; i < MAX_STATIC_TEXCOORDS; i++ )
79   Записывает в Vert.UVs[i] значение UVs[i] * a
81 Возвращает Vert
```

<a id="sym-959549"></a>

## operator <<

Source/Developer/NaniteUtilities/Public/LerpVert.h, строка 88 · function

```
FArchive & operator <<(FArchive & Ar,FLerpVert & LerpVert)
```

Границы Ctags · строки 88–100

```
90 Операция — Ar << LerpVert.Position
91 Операция — Ar << LerpVert.TangentX
92 Операция — Ar << LerpVert.TangentY
93 Операция — Ar << LerpVert.TangentZ
94 Операция — Ar << LerpVert.Color
95 Цикл — for (int C = 0; C < MAX_STATIC_TEXCOORDS; ++C)
97   Операция — Ar << LerpVert.UVs[C]
99 Возвращает Ar
```

<a id="sym-959550"></a>

## LUPFactorize

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 9 · function

```
bool LUPFactorize(T * RESTRICT A,uint32 * RESTRICT Pivot,uint32 Size,T Epsilon)
```

Границы Ctags · строки 9–58

```
11 Цикл — for( uint32 i = 0; i < Size; i++ )
13   Записывает в Pivot[i] значение i
16 Цикл — for( uint32 i = 0; i < Size; i++ )
19   Объявляет — T MaxValue = FMath::Abs( A[ Size * i + i ] );
20   Объявляет — uint32 MaxIndex = i;
22   Цикл — for( uint32 j = i + 1; j < Size; j++ )
24     Объявляет — T AbsValue = FMath::Abs( A[ Size * j + i ] );
25     Если ( AbsValue > MaxValue )
27       Записывает в MaxValue значение AbsValue
28       Записывает в MaxIndex значение j
32   Если ( MaxValue < Epsilon )
35     Возвращает false
39   Если ( MaxIndex != i )
41     Вызывает Swap( Pivot[i], Pivot[ MaxIndex ] )
43     Цикл — for( uint32 j = 0; j < Size; j++ )
44       Вызывает Swap( A[ Size * i + j ], A[ Size * MaxIndex + j ] )
48   Цикл — for( uint32 j = i + 1; j < Size; j++ )
50     Обновляет A[ Size * j + i ] операцией /= с A[ Size * i + i ]
52     Цикл — for( uint32 k = i + 1; k < Size; k++ )
53       Обновляет A[ Size * j + k ] операцией -= с A[ Size * j + i ] * A[ Size * i + k ]
57 Возвращает true
```

<a id="sym-959551"></a>

## LUPSolve

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 62 · function

```
void LUPSolve(const T * RESTRICT LU,const uint32 * RESTRICT Pivot,uint32 Size,const T * RESTRICT b,T * RESTRICT x)
```

AST · строки 62–80

```
64 Цикл — for( uint32 i = 0; i < Size; i++ )
66   Записывает в x[i] значение b[ Pivot[i] ]
68   Цикл — for( uint32 j = 0; j < i; j++ )
69     Обновляет x[i] операцией -= с LU[ Size * i + j ] * x[j]
72 Цикл — for( int32 i = Size - 1; i >= 0; i-- )
74   Цикл — for( uint32 j = i + 1; j < Size; j++ )
75     Обновляет x[i] операцией -= с LU[ Size * i + j ] * x[j]
78   Обновляет x[i] операцией /= с LU[ Size * i + i ]
```

<a id="sym-959552"></a>

## LUPSolveIterate

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 84 · function

```
bool LUPSolveIterate(const T * RESTRICT A,const T * RESTRICT LU,const uint32 * RESTRICT Pivot,uint32 Size,const T * RESTRICT b,T * RESTRICT x)
```

AST · строки 84–121

```
86 Объявляет — T* Residual = (T*)FMemory_Alloca( 2 * Size * sizeof(T) );
87 Объявляет — T* Error = Residual + Size;
89 Вызывает LUPSolve( LU, Pivot, Size, b, x )
91 Объявляет — bool bCloseEnough = false;
92 Цикл — for( uint32 k = 0; k < 4; k++ )
94   Цикл — for( uint32 i = 0; i < Size; i++ )
96     Записывает в Residual[i] значение b[i]
98     Цикл — for( uint32 j = 0; j < Size; j++ )
100       Обновляет Residual[i] операцией -= с A[ Size * i + j ] * x[j]
104   Вызывает LUPSolve( LU, Pivot, Size, Residual, Error )
106   Объявляет — T MeanSquaredError = 0.0;
107   Цикл — for( uint32 i = 0; i < Size; i++ )
109     Обновляет x[i] операцией += с Error[i]
110     Обновляет MeanSquaredError операцией += с Error[i] * Error[i]
113   Если ( MeanSquaredError < KINDA_SMALL_NUMBER )
115     Записывает в bCloseEnough значение true
116     Выходит из ближайшего цикла или switch — break;
120 Возвращает bCloseEnough
```

<a id="sym-959553"></a>

## JacobiSVD::Update

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 164 · function

```
void JacobiSVD::Update(T * RESTRICT A,T s,T tau,uint32 d1,uint32 d2)
```

Границы Ctags · строки 164–170

```
166 Объявляет — const T nu1 = A[ d1 ];
167 Объявляет — const T nu2 = A[ d2 ];
168 Обновляет A[ d1 ] операцией -= с s * ( nu2 + tau * nu1 )
169 Обновляет A[ d2 ] операцией += с s * ( nu1 - tau * nu2 )
```

<a id="sym-959554"></a>

## JacobiSVD::Rotation3

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 173 · function

```
bool JacobiSVD::Rotation3(T * RESTRICT A,T * RESTRICT V,T * RESTRICT Z,const T tol,int j,int k,int L)
```

Границы Ctags · строки 173–224

```
180 Объявляет — const T x = A[ 3*j + j ];
181 Объявляет — const T y = A[ 3*j + k ];
182 Объявляет — const T z = A[ 3*k + k ];
184 Объявляет — const T mu1 = z - x;
185 Объявляет — const T mu2 = (T)2.0 * y;
187 Если ( FMath::Abs( mu2 ) <= tol * FMath::Abs( mu1 ) )
193   Записывает в A[ 3*j + k ] значение 0.0
194   Возвращает false
197 Объявляет — const T rho = mu1 / mu2;
198 Объявляет — const T t = ( rho < (T)0.0 ? (T)-1.0 : (T)1.0 ) / ( FMath::Abs( rho ) + FMath::Sqrt( (T)1.0 + rho * rho ) );
199 Объявляет — const T c = (T)1.0 / FMath::Sqrt( (T)1.0 + t * t );
200 Объявляет — const T s = c * t;
201 Объявляет — const T tau = s / ( (T)1.0 + c );
202 Объявляет — const T h = t * y;
205 Обновляет Z[j] операцией -= с h
206 Обновляет Z[k] операцией += с h
207 Обновляет A[ 3*j + j ] операцией -= с h
208 Обновляет A[ 3*k + k ] операцией += с h
209 Записывает в A[ 3*j + k ] значение 0.0
211 Вызывает Update( A, s, tau, L < j ? 3*L + j : 3*j + L, L < k ? 3*L + k : 3*k + L )
216 Цикл — for( uint32 i = 0; i < 3; i++ )
218   Вызывает Update( V, s, tau, 3*i + j, 3*i + k )
223 Возвращает true
```

<a id="sym-959555"></a>

## JacobiSVD::Rotation4

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 227 · function

```
bool JacobiSVD::Rotation4(T * RESTRICT A,T * RESTRICT V,T * RESTRICT Z,const T tol,int j,int k,int L1,int L2)
```

Границы Ctags · строки 227–280

```
234 Объявляет — const T x = A[ 4*j + j ];
235 Объявляет — const T y = A[ 4*j + k ];
236 Объявляет — const T z = A[ 4*k + k ];
238 Объявляет — const T mu1 = z - x;
239 Объявляет — const T mu2 = (T)2.0 * y;
244 Если ( FMath::Abs( mu2 ) <= tol * FMath::Abs( mu1 ) )
246   Записывает в A[ 4*j + k ] значение 0.0
247   Возвращает false
250 Объявляет — const T rho = mu1 / mu2;
251 Объявляет — const T t = ( rho < (T)0.0 ? (T)-1.0 : (T)1.0 ) / ( FMath::Abs( rho ) + FMath::Sqrt( (T)1.0 + rho * rho ) );
252 Объявляет — const T c = (T)1.0 / FMath::Sqrt( (T)1.0 + t * t );
253 Объявляет — const T s = c * t;
254 Объявляет — const T tau = s / ( (T)1.0 + c );
255 Объявляет — const T h = t * y;
257 Обновляет Z[j] операцией -= с h
258 Обновляет Z[k] операцией += с h
259 Обновляет A[ 4*j + j ] операцией -= с h
260 Обновляет A[ 4*k + k ] операцией += с h
261 Записывает в A[ 4*j + k ] значение 0.0
263 Вызывает Update( A, s, tau, L1 < j ? 4*L1 + j : 4*j + L1, L1 < k ? 4*L1 + k : 4*k + L1 )
267 Вызывает Update( A, s, tau, L2 < j ? 4*L2 + j : 4*j + L2, L2 < k ? 4*L2 + k : 4*k + L2 )
272 Цикл — for( uint32 i = 0; i < 4; i++ )
274   Вызывает Update( V, s, tau, 4*i + j, 4*i + k )
279 Возвращает true
```

<a id="sym-959556"></a>

## JacobiSVD::MaxOffDiagSymm

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 283 · function

```
T JacobiSVD::MaxOffDiagSymm(T * RESTRICT A,uint32 Size)
```

Границы Ctags · строки 283–291

```
285 Объявляет — T Result = 0.0;
286 Цикл — for( uint32 i = 0; i < Size; i++ )
287   Цикл — for( uint32 j = i + 1; j < Size; j++ )
288     Записывает в Result значение FMath::Max( Result, FMath::Abs( A[ Size * i + j ] ) )
290 Возвращает Result
```

<a id="sym-959557"></a>

## JacobiSVD::EigenSolver3

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 296 · function

```
void JacobiSVD::EigenSolver3(T * RESTRICT A,T * RESTRICT S,T * RESTRICT V,const T tol)
```

Границы Ctags · строки 296–339

```
302 Вызывает FMemory::Memzero( V, 9 * sizeof(T) )
304 Цикл — for( int i = 0; i < 3; i++ )
306   Записывает в S[i] значение A[ 3*i + i ]
307   Записывает в V[ 3*i + i ] значение 1.0
310 Объявляет — const int maxIter = 20;
311 Объявляет — const T absTol = tol * MaxOffDiagSymm( A, 3 );
312 Если ( absTol != 0 )
314   Объявляет — int numIter = 0;
315   Тело цикла — do
317     Операция — ++numIter
323     Объявляет — T Z[] = { 0.0, 0.0, 0.0 };
324     Объявляет — bool changed;
325     Записывает в changed значение Rotation3( A, V, Z, tol, 0, 1, 2 )
326     Записывает в changed значение Rotation3( A, V, Z, tol, 0, 2, 1 ) || changed
327     Записывает в changed значение Rotation3( A, V, Z, tol, 1, 2, 0 ) || changed
330     Цикл — for( int i = 0; i < 3; i++ )
332       Записывает в A[ 3*i + i ] значение S[i] += Z[i]
334     Если ( !changed )
335       Выходит из ближайшего цикла или switch — break;
315   Условие продолжения — ( MaxOffDiagSymm( A, 3 ) > absTol && numIter < maxIter )
```

<a id="sym-959558"></a>

## JacobiSVD::EigenSolver4

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 344 · function

```
void JacobiSVD::EigenSolver4(T * RESTRICT A,T * RESTRICT S,T * RESTRICT V,const T tol)
```

Границы Ctags · строки 344–383

```
350 Вызывает FMemory::Memzero( V, 16 * sizeof(T) )
352 Цикл — for( int i = 0; i < 4; i++ )
354   Записывает в S[i] значение A[ 4*i + i ]
355   Записывает в V[ 4*i + i ] значение 1.0
358 Объявляет — const int maxIter = 20;
359 Объявляет — const T absTol = tol * MaxOffDiagSymm( A, 4 );
360 Если ( absTol != 0.0 )
362   Объявляет — int numIter = 0;
363   Тело цикла — do
365     Операция — ++numIter
366     Объявляет — T Z[] = { 0.0, 0.0, 0.0, 0.0 };
367     Объявляет — bool changed;
368     Записывает в changed значение Rotation4( A, V, Z, tol, 0, 1, 2, 3 )
369     Записывает в changed значение Rotation4( A, V, Z, tol, 0, 2, 1, 3 ) || changed
370     Записывает в changed значение Rotation4( A, V, Z, tol, 0, 3, 1, 2 ) || changed
371     Записывает в changed значение Rotation4( A, V, Z, tol, 1, 2, 0, 3 ) || changed
372     Записывает в changed значение Rotation4( A, V, Z, tol, 1, 3, 0, 2 ) || changed
373     Записывает в changed значение Rotation4( A, V, Z, tol, 2, 3, 0, 1 ) || changed
374     Цикл — for( int i = 0; i < 4; i++ )
376       Записывает в A[ 4*i + i ] значение S[i] += Z[i]
378     Если ( !changed )
379       Выходит из ближайшего цикла или switch — break;
363   Условие продолжения — ( MaxOffDiagSymm( A, 4 ) > absTol && numIter < maxIter )
```

<a id="sym-959559"></a>

## PseudoInverse

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 389 · function

```
void PseudoInverse(T * RESTRICT S,uint32 Size,T Tolerance)
```

Границы Ctags · строки 389–402

```
391 Объявляет — T MaxS = 0.0;
392 Цикл — for( uint32 i = 0; i < Size; i++ )
393   Записывает в MaxS значение FMath::Max( MaxS, FMath::Abs( S[i] ) )
395 Цикл — for( uint32 i = 0; i < Size; i++ )
397   Если ( FMath::Abs( S[i] ) > MaxS * Tolerance )
398     Записывает в S[i] значение 1.0 / S[i]
399   Иначе
400     Записывает в S[i] значение 0.0
```

<a id="sym-959560"></a>

## PseudoSolve

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 405 · function

```
void PseudoSolve(const T * RESTRICT V,const T * RESTRICT S,uint32 Size,const T * RESTRICT b,T * RESTRICT x)
```

AST · строки 405–421

```
407 Цикл — for( uint32 i = 0; i < Size; i++ )
408   Записывает в x[i] значение 0.0
410 Цикл — for( uint32 i = 0; i < Size; i++ )
412   Объявляет — T SVtbi = 0.0;
413   Цикл — for( uint32 j = 0; j < Size; j++ )
414     Обновляет SVtbi операцией += с V[ Size * j + i ] * b[j]
416   Обновляет SVtbi операцией *= с S[i]
418   Цикл — for( uint32 j = 0; j < Size; j++ )
419     Обновляет x[j] операцией += с V[ Size * j + i ] * SVtbi
```

<a id="sym-959561"></a>

## PseudoSolveIterate

Source/Developer/NaniteUtilities/Public/MatrixUtil.h, строка 425 · function

```
bool PseudoSolveIterate(const T * RESTRICT A,const T * RESTRICT V,const T * RESTRICT S,uint32 Size,const T * RESTRICT b,T * RESTRICT x)
```

AST · строки 425–462

```
427 Объявляет — T* Residual = (T*)FMemory_Alloca( 2 * Size * sizeof(T) );
428 Объявляет — T* Error = Residual + Size;
430 Вызывает PseudoSolve( V, S, Size, b, x )
432 Объявляет — bool bCloseEnough = false;
433 Цикл — for( uint32 k = 0; k < 4; k++ )
435   Цикл — for( uint32 i = 0; i < Size; i++ )
437     Записывает в Residual[i] значение b[i]
439     Цикл — for( uint32 j = 0; j < Size; j++ )
441       Обновляет Residual[i] операцией -= с A[ Size * i + j ] * x[j]
445   Вызывает PseudoSolve( V, S, Size, Residual, Error )
447   Объявляет — T MeanSquaredError = 0.0;
448   Цикл — for( uint32 i = 0; i < Size; i++ )
450     Обновляет x[i] операцией += с Error[i]
451     Обновляет MeanSquaredError операцией += с Error[i] * Error[i]
454   Если ( MeanSquaredError < KINDA_SMALL_NUMBER )
456     Записывает в bCloseEnough значение true
457     Выходит из ближайшего цикла или switch — break;
461 Возвращает bCloseEnough
```

<a id="sym-959562"></a>

## UniformSampleDisk

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 8 · function

```
FVector2f UniformSampleDisk(FVector2f E)
```

AST · строки 8–16

```
10 Объявляет — float Radius = FMath::Sqrt( E.X );
12 Объявляет — float Theta = 2.0f * PI * E.Y;
13 Объявляет — float SinTheta, CosTheta;
14 Вызывает FMath::SinCos( &SinTheta, &CosTheta, Theta )
15 Возвращает Radius * FVector2f( CosTheta, SinTheta )
```

<a id="sym-959563"></a>

## UniformSampleSphere

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 18 · function

```
FVector3f UniformSampleSphere(FVector2f E)
```

AST · строки 18–31

```
20 Объявляет — float CosPhi = 1.0f - 2.0f * E.X;
21 Объявляет — float SinPhi = FMath::Sqrt( 1.0f - CosPhi * CosPhi );
23 Объявляет — float Theta = 2.0f * PI * E.Y;
24 Объявляет — float SinTheta, CosTheta;
25 Вызывает FMath::SinCos( &SinTheta, &CosTheta, Theta )
27 Возвращает FVector3f( SinPhi * CosTheta, SinPhi * SinTheta, CosPhi )
```

<a id="sym-959564"></a>

## GaussianSampleDisk

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 34 · function

```
FVector2f GaussianSampleDisk(FVector2f E,float Sigma,float Window)
```

AST · строки 34–50

```
41 Объявляет — float InWindow = FMath::Exp( -0.5f * FMath::Square( Window / Sigma ) );
44 Объявляет — float Radius = Sigma * FMath::Sqrt( -2.0f * FMath::Loge( (1.0f - E.X) * InWindow + E.X ) );
46 Объявляет — float Theta = 2.0f * PI * E.Y;
47 Объявляет — float SinTheta, CosTheta;
48 Вызывает FMath::SinCos( &SinTheta, &CosTheta, Theta )
49 Возвращает Radius * FVector2f( CosTheta, SinTheta )
```

<a id="sym-959565"></a>

## EvolveSobolSeed

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 53 · function

```
uint32 EvolveSobolSeed(uint32 & Seed)
```

AST · строки 53–65

```
56 Объявляет — const uint32 MCG_C = 2739110765;
57 Обновляет Seed операцией += с MCG_C
61 Объявляет — uint32 Hash = Seed;
62 Обновляет Hash операцией *= с 0x92955555u
63 Обновляет Hash операцией ^= с Hash >> 15
64 Возвращает Hash
```

<a id="sym-959566"></a>

## LatticeSampler

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 67 · function

```
FVector4f LatticeSampler(uint32 SampleIndex,uint32 & Seed)
```

AST · строки 67–81

```
70 Объявляет — uint32 LatticeIndex = SampleIndex + EvolveSobolSeed( Seed );
71 Обновляет LatticeIndex операцией ^= с LatticeIndex * 0x9c117646u
72 Обновляет LatticeIndex операцией ^= с LatticeIndex * 0xe0705d72u
78 Объявляет — FUintVector4 Result = LatticeIndex * FUintVector4( 1, 364981, 245389, 97823 );
80 Возвращает (Result >> 8) * 5.96046447754e-08f
```

<a id="sym-959567"></a>

## FastOwenScrambling

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 83 · function

```
uint32 FastOwenScrambling(uint32 Index,uint32 Seed)
```

AST · строки 83–90

```
86 Обновляет Index операцией += с Seed
87 Обновляет Index операцией ^= с Index * 0x9c117646u
88 Обновляет Index операцией ^= с Index * 0xe0705d72u
89 Возвращает ReverseBits( Index )
```

<a id="sym-959568"></a>

## SobolSampler

Source/Developer/NaniteUtilities/Public/MonteCarlo.h, строка 92 · function

```
FVector2f SobolSampler(uint32 SampleIndex,uint32 & Seed)
```

AST · строки 92–117

```
95 Объявляет — uint32 SobolIndex = FastOwenScrambling( SampleIndex, EvolveSobolSeed( Seed ) );
97 Объявляет — FUintVector2 Result( SobolIndex );
104 Обновляет Result.Y операцией ^= с Result.Y >> 16
105 Обновляет Result.Y операцией ^= с (Result.Y & 0xFF00FF00) >> 8
106 Обновляет Result.Y операцией ^= с (Result.Y & 0xF0F0F0F0) >> 4
107 Обновляет Result.Y операцией ^= с (Result.Y & 0xCCCCCCCC) >> 2
108 Обновляет Result.Y операцией ^= с (Result.Y & 0xAAAAAAAA) >> 1
111 Записывает в Result.X значение FastOwenScrambling( Result.X, EvolveSobolSeed( Seed ) )
112 Записывает в Result.Y значение FastOwenScrambling( Result.Y, EvolveSobolSeed( Seed ) )
116 Возвращает (Result >> 8) * 5.96046447754e-08f
```

<a id="sym-959569"></a>

## Nanite::AddDefaultRow

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 44 · function

```
IDetailPropertyRow & Nanite::AddDefaultRow(IDetailCategoryBuilder & CategoryBuilder,StructType & Struct,FName PropertyName,CopyFuncType CopyFunc)
```

Границы Ctags · строки 44–64

```
46 Объявляет — TSharedPtr<FStructOnScope> TempStruct = MakeShared< FStructOnScope >( StructType::StaticStruct() );
47 Вызывает StructType::StaticStruct()->CopyScriptStruct( TempStruct->GetStructMemory(), &Struct, 1 )
48 Объявляет — IDetailPropertyRow* PropertyRow = CategoryBuilder.AddExternalStructureProperty( TempStruct, PropertyName );
49 Вызывает PropertyRow->GetPropertyHandle()->SetOnPropertyValueChanged( FSimpleDelegate::CreateLambda( [ &Struct, TempStruct, CopyFunc ] { StructType* TempStruct2 = (StructType*)TempStruct->GetStructMemory(); CopyFunc( Struct, *TempStruct2 ); } ))
56 Вызывает PropertyRow->GetPropertyHandle()->SetOnChildPropertyValueChanged( FSimpleDelegate::CreateLambda( [ &Struct, TempStruct, CopyFunc ] { StructType* TempStruct2 = (StructType*)TempStruct->GetStructMemory(); CopyFunc( Struct, *TempStruct2 ); } ))
63 Возвращает *PropertyRow
```

<a id="sym-959570"></a>

## Nanite::AddDefaultRow::__anon8d0a18450102

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 51 · function

```
Nanite::AddDefaultRow::__anon8d0a18450102
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [ &Struct, TempStruct, CopyFunc ]
52 Объявляет — StructType* TempStruct2 = (StructType*)TempStruct->GetStructMemory();
53 Вызывает CopyFunc( Struct, *TempStruct2 )
```

<a id="sym-959571"></a>

## Nanite::AddDefaultRow::__anon8d0a18450202

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 58 · function

```
Nanite::AddDefaultRow::__anon8d0a18450202
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [ &Struct, TempStruct, CopyFunc ]
59 Объявляет — StructType* TempStruct2 = (StructType*)TempStruct->GetStructMemory();
60 Вызывает CopyFunc( Struct, *TempStruct2 )
```

<a id="sym-959572"></a>

## Nanite::AddDefaultRow

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 67 · function

```
IDetailPropertyRow & Nanite::AddDefaultRow(IDetailCategoryBuilder & CategoryBuilder,StructType & Struct,MemberType (StructType::* MemberPointer),FName PropertyName)
```

Границы Ctags · строки 67–74

```
69 Возвращает AddDefaultRow(CategoryBuilder, Struct, PropertyName, [MemberPointer]( StructType& Dst, StructType& Src ) { Dst.*MemberPointer = Src.*MemberPointer; } )
```

<a id="sym-959573"></a>

## Nanite::AddDefaultRow::__anon8d0a18450302

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 71 · function

```
Nanite::AddDefaultRow::__anon8d0a18450302( StructType& Dst, StructType& Src )
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [MemberPointer]
72 Записывает в Dst.*MemberPointer значение Src.*MemberPointer
```

<a id="sym-959574"></a>

## Nanite::FSettingsLayout::FSettingsLayout

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 90 · function

```
Nanite::FSettingsLayout::FSettingsLayout()
```

AST · строки 90–133

```
93 Вызывает PositionPrecisionOptions.Add(MakeShared<FString>(LOCTEXT("PositionPrecisionAuto", "Auto").ToString()))
94 Цикл — for (int32 i = DisplayPositionPrecisionMin; i <= DisplayPositionPrecisionMax; i++)
96   Вызывает PositionPrecisionOptions.Add(MakeShared<FString>(PositionPrecisionValueToDisplayString(i)))
100 Объявляет — const FText NormalAutoText = FText::Format(LOCTEXT("NormalPrecisionAuto", "Auto ({0} bits)"), 8);
101 Вызывает NormalPrecisionOptions.Add(MakeShared<FString>(NormalAutoText.ToString()))
102 Цикл — for (int32 i = DisplayNormalPrecisionMin; i <= DisplayNormalPrecisionMax; i++)
104   Вызывает NormalPrecisionOptions.Add(MakeShared<FString>(NormalPrecisionValueToDisplayString(i)))
108 Объявляет — const FText TangentAutoText = FText::Format(LOCTEXT("TangentPrecisionAuto", "Auto ({0} bits)"), 7);
109 Вызывает TangentPrecisionOptions.Add(MakeShared<FString>(TangentAutoText.ToString()))
110 Цикл — for (int32 i = DisplayTangentPrecisionMin; i <= DisplayTangentPrecisionMax; i++)
112   Вызывает TangentPrecisionOptions.Add(MakeShared<FString>(TangentPrecisionValueToDisplayString(i)))
116 Объявляет — const FText BoneWeightAutoText = FText::Format(LOCTEXT("BoneWeightAuto", "Auto ({0} bits)"), 8);
117 Вызывает BoneWeightPrecisionOptions.Add(MakeShared<FString>(BoneWeightAutoText.ToString()))
118 Вызывает BoneWeightPrecisionOptions.Add(MakeShared<FString>(LOCTEXT("BoneWeightRigid", "Rigid (0 bits)").ToString()))
119 Цикл — for (int32 i = DisplayBoneWeightPrecisionMin; i <= DisplayBoneWeightPrecisionMax; i++)
121   Вызывает BoneWeightPrecisionOptions.Add(MakeShared<FString>(BoneWeightPrecisionValueToDisplayString(i)))
125 Объявляет — const FText ResidencyMinimalText = FText::Format(LOCTEXT("ResidencyMinimum", "Minimal ({0}KB)"), NANITE_ROOT_PAGE_GPU_SIZE >> 10);
126 Вызывает ResidencyOptions.Add(MakeShared<FString>(ResidencyMinimalText.ToString()))
127 Цикл — for (int32 i = DisplayMinimumResidencyExpRangeMin; i <= DisplayMinimumResidencyExpRangeMax; i++)
129   Вызывает ResidencyOptions.Add(MakeShared<FString>(MinimumResidencyValueToDisplayString(1 << i), false))
132 Вызывает ResidencyOptions.Add(MakeShared<FString>(LOCTEXT("ResidencyFull", "Full").ToString()))
```

<a id="sym-959575"></a>

## Nanite::FSettingsLayout::~FSettingsLayout

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 135 · prototype

```
Nanite::FSettingsLayout::~FSettingsLayout()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-959576"></a>

## Nanite::FSettingsLayout::PositionPrecisionIndexToValue

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 142 · function

```
int32 Nanite::FSettingsLayout::PositionPrecisionIndexToValue(int32 Index)
```

AST · строки 142–156

```
144 Вызывает check(Index >= 0)
146 Если (Index == 0)
148   Возвращает DisplayPositionPrecisionAuto
150 Иначе
152   Объявляет — int32 Value = DisplayPositionPrecisionMin + (Index - 1);
153   Записывает в Value значение FMath::Min(Value, DisplayPositionPrecisionMax)
154   Возвращает Value
```

<a id="sym-959577"></a>

## Nanite::FSettingsLayout::PositionPrecisionValueToIndex

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 158 · function

```
int32 Nanite::FSettingsLayout::PositionPrecisionValueToIndex(int32 Value)
```

AST · строки 158–169

```
160 Если (Value == DisplayPositionPrecisionAuto)
162   Возвращает 0
164 Иначе
166   Записывает в Value значение FMath::Clamp(Value, DisplayPositionPrecisionMin, DisplayPositionPrecisionMax)
167   Возвращает Value - DisplayPositionPrecisionMin + 1
```

<a id="sym-959578"></a>

## Nanite::FSettingsLayout::PositionPrecisionValueToDisplayString

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 172 · function

```
FString Nanite::FSettingsLayout::PositionPrecisionValueToDisplayString(int32 Value)
```

AST · строки 172–185

```
174 Вызывает check(Value != DisplayPositionPrecisionAuto)
176 Если (Value <= 0)
178   Возвращает FString::Printf(TEXT("%dcm"), 1 << (-Value))
180 Иначе
182   Объявляет — const float fValue = static_cast<float>(FMath::Exp2((double)-Value));
183   Возвращает FString::Printf(TEXT("1/%dcm (%.3gcm)"), 1 << Value, fValue)
```

<a id="sym-959579"></a>

## Nanite::FSettingsLayout::NormalPrecisionIndexToValue

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 192 · function

```
int32 Nanite::FSettingsLayout::NormalPrecisionIndexToValue(int32 Index)
```

AST · строки 192–206

```
194 Вызывает check(Index >= 0)
196 Если (Index == 0)
198   Возвращает DisplayNormalPrecisionAuto
200 Иначе
202   Объявляет — int32 Value = DisplayNormalPrecisionMin + (Index - 1);
203   Записывает в Value значение FMath::Min(Value, DisplayNormalPrecisionMax)
204   Возвращает Value
```

<a id="sym-959580"></a>

## Nanite::FSettingsLayout::NormalPrecisionValueToIndex

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 208 · function

```
int32 Nanite::FSettingsLayout::NormalPrecisionValueToIndex(int32 Value)
```

AST · строки 208–219

```
210 Если (Value == DisplayNormalPrecisionAuto)
212   Возвращает 0
214 Иначе
216   Записывает в Value значение FMath::Clamp(Value, DisplayNormalPrecisionMin, DisplayNormalPrecisionMax)
217   Возвращает Value - DisplayNormalPrecisionMin + 1
```

<a id="sym-959581"></a>

## Nanite::FSettingsLayout::NormalPrecisionValueToDisplayString

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 222 · function

```
FString Nanite::FSettingsLayout::NormalPrecisionValueToDisplayString(int32 Value)
```

AST · строки 222–226

```
224 Вызывает check(Value != DisplayNormalPrecisionAuto)
225 Возвращает FString::Printf(TEXT("%d bits"), Value)
```

<a id="sym-959582"></a>

## Nanite::FSettingsLayout::TangentPrecisionIndexToValue

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 233 · function

```
int32 Nanite::FSettingsLayout::TangentPrecisionIndexToValue(int32 Index)
```

AST · строки 233–247

```
235 Вызывает check(Index >= 0)
237 Если (Index == 0)
239   Возвращает DisplayTangentPrecisionAuto
241 Иначе
243   Объявляет — int32 Value = DisplayTangentPrecisionMin + (Index - 1);
244   Записывает в Value значение FMath::Min(Value, DisplayTangentPrecisionMax)
245   Возвращает Value
```

<a id="sym-959583"></a>

## Nanite::FSettingsLayout::TangentPrecisionValueToIndex

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 249 · function

```
int32 Nanite::FSettingsLayout::TangentPrecisionValueToIndex(int32 Value)
```

AST · строки 249–260

```
251 Если (Value == DisplayTangentPrecisionAuto)
253   Возвращает 0
255 Иначе
257   Записывает в Value значение FMath::Clamp(Value, DisplayTangentPrecisionMin, DisplayTangentPrecisionMax)
258   Возвращает Value - DisplayTangentPrecisionMin + 1
```

<a id="sym-959584"></a>

## Nanite::FSettingsLayout::TangentPrecisionValueToDisplayString

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 263 · function

```
FString Nanite::FSettingsLayout::TangentPrecisionValueToDisplayString(int32 Value)
```

AST · строки 263–267

```
265 Вызывает check(Value != DisplayTangentPrecisionAuto)
266 Возвращает FString::Printf(TEXT("%d bits"), Value)
```

<a id="sym-959585"></a>

## Nanite::FSettingsLayout::BoneWeightPrecisionIndexToValue

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 275 · function

```
int32 Nanite::FSettingsLayout::BoneWeightPrecisionIndexToValue(int32 Index)
```

AST · строки 275–293

```
277 Вызывает check(Index >= 0)
279 Если (Index == 0)
281   Возвращает DisplayBoneWeightPrecisionAuto
283 Иначе
283   Если (Index == 1)
285     Возвращает DisplayBoneWeightPrecisionRigid
287   Иначе
289     Объявляет — int32 Value = DisplayBoneWeightPrecisionMin + (Index - 2);
290     Записывает в Value значение FMath::Min(Value, DisplayBoneWeightPrecisionMax)
291     Возвращает Value
```

<a id="sym-959586"></a>

## Nanite::FSettingsLayout::BoneWeightPrecisionValueToIndex

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 295 · function

```
int32 Nanite::FSettingsLayout::BoneWeightPrecisionValueToIndex(int32 Value)
```

AST · строки 295–310

```
297 Если (Value == DisplayBoneWeightPrecisionAuto)
299   Возвращает 0
301 Иначе
301   Если (Value == DisplayBoneWeightPrecisionRigid)
303     Возвращает 1
305   Иначе
307     Записывает в Value значение FMath::Clamp(Value, DisplayBoneWeightPrecisionMin, DisplayBoneWeightPrecisionMax)
308     Возвращает Value - DisplayBoneWeightPrecisionMin + 2
```

<a id="sym-959587"></a>

## Nanite::FSettingsLayout::BoneWeightPrecisionValueToDisplayString

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 313 · function

```
FString Nanite::FSettingsLayout::BoneWeightPrecisionValueToDisplayString(int32 Value)
```

AST · строки 313–318

```
315 Вызывает check(Value != DisplayBoneWeightPrecisionAuto)
316 Вызывает check(Value != DisplayBoneWeightPrecisionRigid)
317 Возвращает FString::Printf(TEXT("%d bits"), Value)
```

<a id="sym-959588"></a>

## Nanite::FSettingsLayout::MinimumResidencyIndexToValue

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 327 · function

```
uint32 Nanite::FSettingsLayout::MinimumResidencyIndexToValue(int32 Index)
```

AST · строки 327–341

```
329 Если (Index == DisplayMinimumResidencyMinimalIndex)
331   Возвращает 0
333 Иначе
333   Если (Index == DisplayMinimumResidencyFullIndex)
335     Возвращает MAX_uint32
337   Иначе
339     Возвращает 1u << (DisplayMinimumResidencyExpRangeMin + Index - 1)
```

<a id="sym-959589"></a>

## Nanite::FSettingsLayout::MinimumResidencyValueToIndex

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 343 · function

```
int32 Nanite::FSettingsLayout::MinimumResidencyValueToIndex(uint32 Value)
```

AST · строки 343–358

```
345 Если (Value == 0)
347   Возвращает DisplayMinimumResidencyMinimalIndex
349 Иначе
349   Если (Value == MAX_uint32)
351     Возвращает DisplayMinimumResidencyFullIndex
353   Иначе
355     Объявляет — int32 Exp = (int32)FMath::CeilLogTwo(Value);
356     Возвращает FMath::Clamp(Exp, DisplayMinimumResidencyExpRangeMin, DisplayMinimumResidencyExpRangeMax) - DisplayMinimumResidencyExpRangeMin + 1
```

<a id="sym-959590"></a>

## Nanite::FSettingsLayout::MinimumResidencyValueToDisplayString

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 361 · function

```
FString Nanite::FSettingsLayout::MinimumResidencyValueToDisplayString(uint32 Value)
```

AST · строки 361–371

```
363 Если (Value < 1024)
365   Возвращает FString::Printf(TEXT("%dKB"), Value)
367 Иначе
369   Возвращает FString::Printf(TEXT("%dMB"), Value >> 10)
```

<a id="sym-959591"></a>

## Nanite::FSettingsLayout::GetSettings

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 373 · function

```
const FMeshNaniteSettings & Nanite::FSettingsLayout::GetSettings() const
```

Границы Ctags · строки 373–376

```
375 Возвращает NaniteSettings
```

<a id="sym-959592"></a>

## Nanite::FSettingsLayout::UpdateSettings

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 378 · function

```
void Nanite::FSettingsLayout::UpdateSettings(const FMeshNaniteSettings & InSettings)
```

Выполняет присваивание NaniteSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в NaniteSettings значение InSettings
```

<a id="sym-959593"></a>

## Nanite::FSettingsLayout::IsApplyNeeded

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 384 · function

```
bool Nanite::FSettingsLayout::IsApplyNeeded() const
```

AST · строки 384–389

```
386 Объявляет — const MeshType* MeshAsset = GetMesh();
387 Вызывает check(MeshAsset)
388 Возвращает MeshAsset->GetNaniteSettings() != NaniteSettings
```

<a id="sym-959594"></a>

## Nanite::FSettingsLayout::ApplyChanges

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 392 · function

```
void Nanite::FSettingsLayout::ApplyChanges()
```

AST · строки 392–410

```
394 Объявляет — TMeshType* MeshAsset = GetMesh();
395 Вызывает check(MeshAsset)
398 Объявляет — FFormatNamedArguments Args;
399 Вызывает Args.Add(TEXT("MeshName"), FText::FromString(MeshAsset->GetName()))
400 Объявляет — FScopedSlowTask SlowTask(0, FText::Format(LOCTEXT("ApplyNaniteChanges", "Applying changes to {MeshName}..."), Args), true);
401 Вызывает SlowTask.MakeDialog()
403 Вызывает MeshAsset->Modify()
404 Вызывает MeshAsset->SetNaniteSettings(NaniteSettings)
406 Вызывает MeshAsset->NotifyNaniteSettingsChanged()
409 Вызывает RefreshTool()
```

<a id="sym-959595"></a>

## Nanite::FSettingsLayout::OnApply

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 413 · function

```
FReply Nanite::FSettingsLayout::OnApply()
```

AST · строки 413–417

```
415 Вызывает ApplyChanges()
416 Возвращает FReply::Handled()
```

<a id="sym-959596"></a>

## Nanite::FSettingsLayout::IsEnabledChecked

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 419 · function

```
ECheckBoxState Nanite::FSettingsLayout::IsEnabledChecked() const
```

AST · строки 419–428

```
421 Объявляет — bool bEnabled = NaniteSettings.bEnabled;
422 Если (bSupportsForceEnable)
424   Объявляет — const MeshType* MeshAsset = GetMesh();
425   Обновляет bEnabled операцией |= с (MeshAsset && MeshAsset->IsNaniteForceEnabled())
427 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-959597"></a>

## Nanite::FSettingsLayout::OnEnabledChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 430 · function

```
void Nanite::FSettingsLayout::OnEnabledChanged(ECheckBoxState NewState)
```

AST · строки 430–433

```
432 Записывает в NaniteSettings.bEnabled значение NewState == ECheckBoxState::Checked ? true : false
```

<a id="sym-959598"></a>

## Nanite::FSettingsLayout::OnPositionPrecisionChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 435 · function

```
void Nanite::FSettingsLayout::OnPositionPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 435–446

```
437 Объявляет — int32 NewValueInt = PositionPrecisionIndexToValue(PositionPrecisionOptions.Find(NewValue));
438 Если (NaniteSettings.PositionPrecision != NewValueInt)
440   Если (FEngineAnalytics::IsAvailable())
442     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("PositionPrecision"), *NewValue.Get())
444   Записывает в NaniteSettings.PositionPrecision значение NewValueInt
```

<a id="sym-959599"></a>

## Nanite::FSettingsLayout::OnNormalPrecisionChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 448 · function

```
void Nanite::FSettingsLayout::OnNormalPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 448–459

```
450 Объявляет — int32 NewValueInt = NormalPrecisionIndexToValue(NormalPrecisionOptions.Find(NewValue));
451 Если (NaniteSettings.NormalPrecision != NewValueInt)
453   Если (FEngineAnalytics::IsAvailable())
455     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("NormalPrecision"), *NewValue.Get())
457   Записывает в NaniteSettings.NormalPrecision значение NewValueInt
```

<a id="sym-959600"></a>

## Nanite::FSettingsLayout::OnTangentPrecisionChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 461 · function

```
void Nanite::FSettingsLayout::OnTangentPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 461–472

```
463 Объявляет — int32 NewValueInt = TangentPrecisionIndexToValue(TangentPrecisionOptions.Find(NewValue));
464 Если (NaniteSettings.TangentPrecision != NewValueInt)
466   Если (FEngineAnalytics::IsAvailable())
468     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("TangentPrecision"), *NewValue.Get())
470   Записывает в NaniteSettings.TangentPrecision значение NewValueInt
```

<a id="sym-959601"></a>

## Nanite::FSettingsLayout::OnBoneWeightPrecisionChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 474 · function

```
void Nanite::FSettingsLayout::OnBoneWeightPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 474–485

```
476 Объявляет — int32 NewValueInt = BoneWeightPrecisionIndexToValue(BoneWeightPrecisionOptions.Find(NewValue));
477 Если (NaniteSettings.BoneWeightPrecision != NewValueInt)
479   Если (FEngineAnalytics::IsAvailable())
481     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("BoneWeightPrecision"), *NewValue.Get())
483   Записывает в NaniteSettings.BoneWeightPrecision значение NewValueInt
```

<a id="sym-959602"></a>

## Nanite::FSettingsLayout::OnResidencyChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 487 · function

```
void Nanite::FSettingsLayout::OnResidencyChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 487–498

```
489 Объявляет — int32 NewValueInt = MinimumResidencyIndexToValue(ResidencyOptions.Find(NewValue));
490 Если (NaniteSettings.TargetMinimumResidencyInKB != NewValueInt)
492   Если (FEngineAnalytics::IsAvailable())
494     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("MinimumResidency"), *NewValue.Get())
496   Записывает в NaniteSettings.TargetMinimumResidencyInKB значение NewValueInt
```

<a id="sym-959603"></a>

## Nanite::FSettingsLayout::OnOpenProjectSettings

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 500 · function

```
FReply Nanite::FSettingsLayout::OnOpenProjectSettings()
```

AST · строки 500–504

```
502 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings"))
503 Возвращает FReply::Handled()
```

<a id="sym-959604"></a>

## Nanite::FSettingsLayout::GetKeepPercentTriangles

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 506 · function

```
float Nanite::FSettingsLayout::GetKeepPercentTriangles() const
```

AST · строки 506–509

```
508 Возвращает NaniteSettings.KeepPercentTriangles * 100.0f
```

<a id="sym-959605"></a>

## Nanite::FSettingsLayout::OnKeepPercentTrianglesChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 511 · function

```
void Nanite::FSettingsLayout::OnKeepPercentTrianglesChanged(float NewValue)
```

AST · строки 511–515

```
514 Записывает в NaniteSettings.KeepPercentTriangles значение NewValue * 0.01f
```

<a id="sym-959606"></a>

## Nanite::FSettingsLayout::OnKeepPercentTrianglesCommitted

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 517 · function

```
void Nanite::FSettingsLayout::OnKeepPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 517–524

```
519 Если (FEngineAnalytics::IsAvailable())
521   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("KeepPercentTriangles"), FString::Printf(TEXT("%.1f"), NewValue))
523 Вызывает OnKeepPercentTrianglesChanged(NewValue)
```

<a id="sym-959607"></a>

## Nanite::FSettingsLayout::GetTrimRelativeError

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 526 · function

```
float Nanite::FSettingsLayout::GetTrimRelativeError() const
```

AST · строки 526–529

```
528 Возвращает NaniteSettings.TrimRelativeError
```

<a id="sym-959608"></a>

## Nanite::FSettingsLayout::OnTrimRelativeErrorChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 531 · function

```
void Nanite::FSettingsLayout::OnTrimRelativeErrorChanged(float NewValue)
```

Выполняет присваивание NaniteSettings.TrimRelativeError из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в NaniteSettings.TrimRelativeError значение NewValue
```

<a id="sym-959609"></a>

## Nanite::FSettingsLayout::GetFallbackPercentTriangles

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 536 · function

```
float Nanite::FSettingsLayout::GetFallbackPercentTriangles() const
```

AST · строки 536–539

```
538 Возвращает NaniteSettings.FallbackPercentTriangles * 100.0f
```

<a id="sym-959610"></a>

## Nanite::FSettingsLayout::OnFallbackPercentTrianglesChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 541 · function

```
void Nanite::FSettingsLayout::OnFallbackPercentTrianglesChanged(float NewValue)
```

AST · строки 541–545

```
544 Записывает в NaniteSettings.FallbackPercentTriangles значение NewValue * 0.01f
```

<a id="sym-959611"></a>

## Nanite::FSettingsLayout::OnFallbackPercentTrianglesCommitted

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 547 · function

```
void Nanite::FSettingsLayout::OnFallbackPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 547–554

```
549 Если (FEngineAnalytics::IsAvailable())
551   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.NaniteSettings"), TEXT("FallbackPercentTriangles"), FString::Printf(TEXT("%.1f"), NewValue))
553 Вызывает OnFallbackPercentTrianglesChanged(NewValue)
```

<a id="sym-959612"></a>

## Nanite::FSettingsLayout::GetFallbackRelativeError

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 556 · function

```
float Nanite::FSettingsLayout::GetFallbackRelativeError() const
```

AST · строки 556–559

```
558 Возвращает NaniteSettings.FallbackRelativeError
```

<a id="sym-959613"></a>

## Nanite::FSettingsLayout::OnFallbackRelativeErrorChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 561 · function

```
void Nanite::FSettingsLayout::OnFallbackRelativeErrorChanged(float NewValue)
```

Выполняет присваивание NaniteSettings.FallbackRelativeError из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–564

```
563 Записывает в NaniteSettings.FallbackRelativeError значение NewValue
```

<a id="sym-959614"></a>

## Nanite::FSettingsLayout::GetDisplacementUVChannel

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 566 · function

```
int32 Nanite::FSettingsLayout::GetDisplacementUVChannel() const
```

AST · строки 566–569

```
568 Возвращает NaniteSettings.DisplacementUVChannel
```

<a id="sym-959615"></a>

## Nanite::FSettingsLayout::OnDisplacementUVChannelChanged

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 571 · function

```
void Nanite::FSettingsLayout::OnDisplacementUVChannelChanged(int32 NewValue)
```

Выполняет присваивание NaniteSettings.DisplacementUVChannel из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 571–574

```
573 Записывает в NaniteSettings.DisplacementUVChannel значение NewValue
```

<a id="sym-959616"></a>

## Nanite::FSettingsLayout::GetHiResSourceFilename

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 576 · function

```
FString Nanite::FSettingsLayout::GetHiResSourceFilename() const
```

AST · строки 576–587

```
578 Если (bSupportsHighRes)
580   Если (const TMeshType* MeshAsset = GetMesh())
582     Возвращает MeshAsset->GetHiResSourceModel().SourceImportFilename
586 Возвращает FString()
```

<a id="sym-959617"></a>

## Nanite::FSettingsLayout::SetHiResSourceFilename

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 589 · function

```
void Nanite::FSettingsLayout::SetHiResSourceFilename(const FString & NewSourceFile)
```

AST · строки 589–612

```
591 Если (bSupportsHighRes)
594   Объявляет — TMeshType* MeshAsset = GetMesh();
595   Если (!MeshAsset)
597     Завершает вызов без значения
600   Если (MeshAsset->GetHiResSourceModel().SourceImportFilename.Equals(NewSourceFile))
602     Завершает вызов без значения
605   Записывает в MeshAsset->GetHiResSourceModel().SourceImportFilename значение NewSourceFile
608   Вызывает FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(MeshAsset)
610   Вызывает RefreshTool()
```

<a id="sym-959618"></a>

## Nanite::FSettingsLayout::DoesHiResDataExists

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 614 · function

```
bool Nanite::FSettingsLayout::DoesHiResDataExists() const
```

AST · строки 614–626

```
616 Если (bSupportsHighRes)
618   Объявляет — const TMeshType* MeshAsset = GetMesh();
619   Если (MeshAsset)
621     Возвращает (MeshAsset->GetHiResMeshDescription() != nullptr)
625 Возвращает false
```

<a id="sym-959619"></a>

## Nanite::FSettingsLayout::IsHiResDataEmpty

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 628 · function

```
bool Nanite::FSettingsLayout::IsHiResDataEmpty() const
```

AST · строки 628–631

```
630 Возвращает !DoesHiResDataExists()
```

<a id="sym-959620"></a>

## Nanite::FSettingsLayout::OnImportHiRes

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 633 · function

```
FReply Nanite::FSettingsLayout::OnImportHiRes()
```

AST · строки 633–650

```
635 Если (bSupportsHighRes)
637   Если (TMeshType* MeshAsset = GetMesh())
639     Записывает в MeshAsset->GetHiResSourceModel().SourceImportFilename значение FString()
640     Вызывает FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(MeshAsset)
643     Записывает в NaniteSettings.bEnabled значение true
645     Вызывает ApplyChanges()
649 Возвращает FReply::Handled()
```

<a id="sym-959621"></a>

## Nanite::FSettingsLayout::OnRemoveHiRes

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 652 · function

```
FReply Nanite::FSettingsLayout::OnRemoveHiRes()
```

AST · строки 652–665

```
654 Если (bSupportsHighRes)
656   Если (TMeshType* MeshAsset = GetMesh())
658     Записывает в MeshAsset->GetHiResSourceModel().SourceImportFilename значение FString()
659     Вызывает FbxMeshUtils::RemoveStaticMeshHiRes(MeshAsset)
660     Вызывает RefreshTool()
664 Возвращает FReply::Handled()
```

<a id="sym-959622"></a>

## Nanite::FSettingsLayout::OnReimportHiRes

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 667 · function

```
FReply Nanite::FSettingsLayout::OnReimportHiRes()
```

AST · строки 667–679

```
669 Если (bSupportsHighRes)
671   Если (TMeshType* MeshAsset = GetMesh())
673     Вызывает FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(MeshAsset)
674     Вызывает RefreshTool()
678 Возвращает FReply::Handled()
```

<a id="sym-959623"></a>

## Nanite::FSettingsLayout::OnReimportHiResWithNewFile

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 681 · function

```
FReply Nanite::FSettingsLayout::OnReimportHiResWithNewFile()
```

AST · строки 681–694

```
683 Если (bSupportsHighRes)
685   Если (TMeshType* MeshAsset = GetMesh())
687     Записывает в MeshAsset->GetHiResSourceModel().SourceImportFilename значение FString()
688     Вызывает FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(MeshAsset)
689     Вызывает RefreshTool()
693 Возвращает FReply::Handled()
```

<a id="sym-959624"></a>

## Nanite::FSettingsLayout::IsSkeletalMesh

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 696 · function

```
bool Nanite::FSettingsLayout::IsSkeletalMesh() const
```

AST · строки 696–699

```
698 Возвращает TIsDerivedFrom<TMeshType, USkeletalMesh>::Value
```

<a id="sym-959625"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 702 · function

```
void Nanite::FSettingsLayout::AddToDetailsPanel(TWeakObjectPtr<TMeshType> WeakMeshPtr,IDetailLayoutBuilder & DetailBuilder,int32 SortOrder,bool bInitiallyCollapsed)
```

AST · строки 702–1272

```
709 Операция — typedef FSettingsLayout<TMeshType, bSupportsForceEnable, bSupportsHighRes> TSettingsType;
711 Объявляет — const FText NaniteCategoryName = LOCTEXT("NaniteSettingsCategory", "Nanite Settings");
713 Объявляет — IDetailCategoryBuilder& NaniteSettingsCategory = DetailBuilder.EditCategory("NaniteSettings", NaniteCategoryName, ECategoryPriority::Uncommon);
714 Вызывает NaniteSettingsCategory.SetSortOrder(SortOrder)
715 Вызывает NaniteSettingsCategory.InitiallyCollapsed(bInitiallyCollapsed)
717 Объявляет — auto CategoryContentLambda = [WeakMeshPtr]() { TMeshType* MeshAsset = WeakMeshPtr.Get(); if (MeshAsset && MeshAsset->IsNaniteEnabled()) { if constexpr (bSupportsHighRes) { if (!MeshAsset->GetHiResSourceModel().SourceImportFilename.IsEmpty()) { return LOCTEXT("NaniteSettingsCategory_Imported", "[Imported]"); } } } return FText::GetEmpty(); };
734 Объявляет — auto CategoryContentTooltipLambda = [WeakMeshPtr]() { TMeshType* MeshAsset = WeakMeshPtr.Get(); if (MeshAsset && MeshAsset->IsNaniteEnabled()) { if constexpr (bSupportsHighRes) { if (!MeshAsset->GetHiResSourceModel().SourceImportFilename.IsEmpty()) { return FText::Format(LOCTEXT("NaniteSettingsCategory_ImportedTooltip", "The Nanite high resolution data is imported from file {0}"), FText::FromString(MeshAsset->GetHiResSourceModel().SourceImportFilename)); } } } return FText::GetEmpty(); };
751 Вызывает NaniteSettingsCategory.HeaderContent ( SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(FMargin(5.0f, 0.0f)) [ SNew(STextBlock) .Text_Lambda(CategoryContentLambda) .ToolTipText_Lambda(CategoryContentTooltipLambda) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ] ] )
768 Объявляет — TSharedPtr<SCheckBox> NaniteEnabledCheck;
770 Операция — NaniteSettingsCategory.AddCustomRow( LOCTEXT("Enabled", "Enabled") ) .RowTag("EnabledNaniteSupport") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnabledNaniteSupport", "Enable Nanite Support")) ] .ValueContent() [ SAssignNew(NaniteEnabledCheck, SCheckBox) .IsChecked(this, &TSettingsType::IsEnabledChecked) .OnCheckStateChanged(this, &TSettingsType::OnEnabledChanged) ]
786 Объявляет — TAttribute<bool> NaniteEnabledAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([NaniteEnabledCheck]() -> bool { return NaniteEnabledCheck->IsChecked(); }));
787 Объявляет — TAttribute<bool> NaniteEnabledAndNoHiResDataAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this, NaniteEnabledCheck]() -> bool {return NaniteEnabledCheck->IsChecked() && IsHiResDataEmpty(); }));
788 Объявляет — TAttribute<bool> NaniteEnabledWithVoxelsAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this, NaniteEnabledCheck]() -> bool { return NaniteEnabledCheck->IsChecked() && NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize; }));
790 Вызывает NANITE_ADD_DEFAULT_ROW( bExplicitTangents ) .IsEnabled( NaniteEnabledAttr )
793 Вызывает NANITE_ADD_DEFAULT_ROW( bLerpUVs ) .IsEnabled( NaniteEnabledAttr )
797 Объявляет — TSharedPtr<STextComboBox> ComboBox;
798 Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("PositionPrecision", "Position Precision")) .RowTag("PositionPrecision") .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PositionPrecision", "Position Precision")) .ToolTipText(LOCTEXT("PositionPrecisionTooltip", "Precision of vertex positions.")) ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(ComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&PositionPrecisionOptions) .InitiallySelectedItem(PositionPrecisionOptions[PositionPrecisionValueToIndex(NaniteSettings.PositionPrecision)]) .OnSelectionChanged(this, &TSettingsType::OnPositionPrecisionChanged) ]
820 Объявляет — TSharedPtr<STextComboBox> ComboBox;
821 Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("NormalPrecision", "Normal Precision")) .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NormalPrecision", "Normal Precision")) .ToolTipText(LOCTEXT("NormalPrecisionTooltip", "Precision of vertex normals.")) ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(ComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&NormalPrecisionOptions) .InitiallySelectedItem(NormalPrecisionOptions[NormalPrecisionValueToIndex(NaniteSettings.NormalPrecision)]) .OnSelectionChanged(this, &TSettingsType::OnNormalPrecisionChanged) ]
842 Объявляет — TSharedPtr<STextComboBox> ComboBox;
843 Вызывает NaniteSettingsCategory.AddCustomRow(LOCTEXT("TangentPrecision", "Tangent Precision")) .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("TangentPrecision", "Tangent Precision")) .ToolTipText(LOCTEXT("TangentPrecisionTooltip", "Precision of vertex tangents.")) ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(ComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&TangentPrecisionOptions) .InitiallySelectedItem(TangentPrecisionOptions[TangentPrecisionValueToIndex(NaniteSettings.TangentPrecision)]) .OnSelectionChanged(this, &TSettingsType::OnTangentPrecisionChanged) ] .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return NaniteSettings.bExplicitTangents ? EVisibility::Visible : EVisibility::Hidden; })))
867 Если (IsSkeletalMesh())
869   Объявляет — TSharedPtr<STextComboBox> ComboBox;
870   Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("BoneWeightPrecision", "Bone Weight Precision")) .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BoneWeightPrecision", "Bone Weight Precision")) .ToolTipText(LOCTEXT("BoneWeightPrecisionTooltip", "Precision of vertex bone weights.")) ] .ValueContent() .VAlign(VAlign_Center) [ SAssignNew(ComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&BoneWeightPrecisionOptions) .InitiallySelectedItem(BoneWeightPrecisionOptions[BoneWeightPrecisionValueToIndex(NaniteSettings.BoneWeightPrecision)]) .OnSelectionChanged(this, &TSettingsType::OnBoneWeightPrecisionChanged) ]
891 Объявляет — TSharedPtr<STextComboBox> ComboBox;
892 Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("MinimumResidency", "Minimum Residency")) .RowTag("MinimumResidency") .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinimumResidencyRootGeometry", "Minimum Residency (Root Geometry)")) .ToolTipText(LOCTEXT("ResidencyTooltip", "How much should always be in memory. The rest will be streamed. Higher values require more memory, but also mitigate streaming pop-in issues.")) ] .ValueContent() [ SAssignNew(ComboBox, STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&ResidencyOptions) .InitiallySelectedItem(ResidencyOptions[MinimumResidencyValueToIndex(NaniteSettings.TargetMinimumResidencyInKB)]) .OnSelectionChanged(this, &TSettingsType::OnResidencyChanged) ]
913 Операция — NaniteSettingsCategory.AddCustomRow( LOCTEXT("KeepTrianglePercent", "Keep Triangle Percent") ) .RowTag("KeepTrianglePercent") .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("KeepTrianglePercent", "Keep Triangle Percent")) .ToolTipText(LOCTEXT("KeepTrianglePercentTooltip", "Percentage of triangles to keep. Reduce to optimize for disk size.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &TSettingsType::GetKeepPercentTriangles) .OnValueChanged(this, &TSettingsType::OnKeepPercentTrianglesChanged) .OnValueCommitted(this, &TSettingsType::OnKeepPercentTrianglesCommitted) ]
937 Операция — NaniteSettingsCategory.AddCustomRow( LOCTEXT("TrimRelativeError", "Trim Relative Error") ) .RowTag("TrimRelativeError") .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("TrimRelativeError", "Trim Relative Error")) .ToolTipText(LOCTEXT("TrimRelativeErrorTooltip", "Trim all detail with less than this relative error. Error is calculated relative to the mesh's size.\nIncrease to optimize for disk size.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .Value(this, &TSettingsType::GetTrimRelativeError) .OnValueChanged(this, &TSettingsType::OnTrimRelativeErrorChanged) ]
958 Вызывает NANITE_ADD_DEFAULT_ROW( GenerateFallback ) .IsEnabled(NaniteEnabledAndNoHiResDataAttr)
960 Вызывает NANITE_ADD_DEFAULT_ROW( FallbackTarget ) .IsEnabled( NaniteEnabledAndNoHiResDataAttr )
963 Вызывает NaniteSettingsCategory.AddCustomRow( LOCTEXT("FallbackTrianglePercent", "Fallback Triangle Percent") ) .RowTag("FallbackTrianglePercent") .IsEnabled( NaniteEnabledAndNoHiResDataAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FallbackTrianglePercent", "Fallback Triangle Percent")) .ToolTipText(LOCTEXT("FallbackTrianglePercentTooltip", "Reduce until no more than this percentage of triangles remain when generating a fallback\nmesh that will be used anywhere the full detail Nanite data can't,\nincluding platforms that don't support Nanite rendering.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &TSettingsType::GetFallbackPercentTriangles) .OnValueChanged(this, &TSettingsType::OnFallbackPercentTrianglesChanged) .OnValueCommitted(this, &TSettingsType::OnFallbackPercentTrianglesCommitted) ] .Visibility(TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return NaniteSettings.FallbackTarget == ENaniteFallbackTarget::PercentTriangles ? EVisibility::Visible : EVisibility::Hidden; } )))
991 Вызывает NaniteSettingsCategory.AddCustomRow( LOCTEXT("FallbackRelativeError", "Fallback Relative Error") ) .RowTag("FallbackRelativeError") .IsEnabled( NaniteEnabledAndNoHiResDataAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FallbackRelativeError", "Fallback Relative Error")) .ToolTipText(LOCTEXT("FallbackRelativeErrorTooltip", "Reduce until at least this amount of error is reached relative to its size\nwhen generating a fallback mesh that will be used anywhere the full detail Nanite data can't,\nincluding platforms that don't support Nanite rendering.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .Value(this, &TSettingsType::GetFallbackRelativeError) .OnValueChanged(this, &TSettingsType::OnFallbackRelativeErrorChanged) ] .Visibility(TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return NaniteSettings.FallbackTarget == ENaniteFallbackTarget::RelativeError ? EVisibility::Visible : EVisibility::Hidden; } )))
1018 Объявляет — FString FileFilterText = TEXT("Filmbox (*.fbx)|*.fbx|All files (*.*)|*.*");
1019 Операция — NaniteSettingsCategory.AddCustomRow( LOCTEXT("NANITE_SourceImportFilename", "Source Import Filename") ) .RowTag("NANITE_SourceImportFilename") .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NANITE_SourceImportFilename", "Source Import Filename")) .ToolTipText(LOCTEXT("NANITE_SourceImportFilenameTooltip", "The file path that was used to import this hi res nanite mesh.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("NaniteSourceImportFilenamePathLabel_Tooltip", "Choose a nanite hi res source import file")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("NaniteSourceImportFilenameBrowseTitle", "Nanite hi res source import file picker...")) .FilePath(this, &TSettingsType::GetHiResSourceFilename) .FileTypeFilter(FileFilterText) .OnPathPicked(this, &TSettingsType::SetHiResSourceFilename) ]
1045 Операция — NaniteSettingsCategory.AddCustomRow( LOCTEXT("DisplacementUVChannel", "Displacement UV Channel") ) .IsEnabled( NaniteEnabledAttr ) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DisplacementUVChannel", "Displacement UV Channel")) .ToolTipText(LOCTEXT("DisplacementUVChannelTooltip", "UV channel to use when sampling displacement maps.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(4) .Value(this, &TSettingsType::GetDisplacementUVChannel) .OnValueChanged(this, &TSettingsType::OnDisplacementUVChannelChanged) ]
1066 Вызывает NANITE_ADD_DEFAULT_ROW( DisplacementMaps ) .IsEnabled( NaniteEnabledAttr )
1069 Вызывает NANITE_ADD_DEFAULT_ROW( MaxEdgeLengthFactor ) .IsEnabled( NaniteEnabledAttr )
1072 Вызывает NANITE_ADD_DEFAULT_ROW( ShapePreservation ) .IsEnabled( NaniteEnabledAttr )
1075 Если (NaniteVoxelsSupported())
1078   Вызывает NANITE_ADD_DEFAULT_ROW( NumRays ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1082   Вызывает NANITE_ADD_DEFAULT_ROW( VoxelLevel ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1086   Вызывает NANITE_ADD_DEFAULT_ROW( RayBackUp ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1090   Вызывает NANITE_ADD_DEFAULT_ROW( bSeparable ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1094   Вызывает NANITE_ADD_DEFAULT_ROW( bVoxelNDF ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1098   Вызывает NANITE_ADD_DEFAULT_ROW( bVoxelOpacity ) .IsEnabled( NaniteEnabledWithVoxelsAttr )
1101 Иначе
1103   Объявляет — static const FText WarningText = LOCTEXT("VoxelsDisabledWarning", "WARNING!! Voxels are not enabled for the project and " "therefore this mesh will not render as voxels. Enable Nanite Foliage in the project settings to enable support.");
1105   Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("WarningWithIcon", "Warning")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda( [this, NaniteEnabledCheck]() -> EVisibility { return (NaniteEnabledCheck->IsChecked() && NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize) ? EVisibility::Visible : EVisibility::Hidden; } ))) .ValueContent() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::Yellow) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(3.0f, 3.0f)) .Text(WarningText) .ToolTipText(WarningText) ] + SVerticalBox::Slot() [ SNew(SUniformWrapPanel) + SUniformWrapPanel::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &TSettingsType::OnOpenProjectSettings) [ SNew(STextBlock) .Text(LOCTEXT("OpenProjectSettings", "Open Project Settings...")) .Font(DetailBuilder.GetDetailFont()) ] ] ] ]
1149 Если (NaniteAssembliesSupported() && NaniteSettings.NaniteAssemblyData.IsValid())
1151   Объявляет — auto CountNodes = [&Nodes = NaniteSettings.NaniteAssemblyData.Nodes](int32 PartIndex) { int32 Count = 0; for (const auto& Node : Nodes) { if (Node.PartIndex == PartIndex) { ++Count; } } return Count; };
1164   Объявляет — static const FName PathToParts = TEXT("NaniteSettings.NaniteAssemblyData.Parts");
1165   Объявляет — TSharedPtr<IPropertyHandle> PartsProperty = DetailBuilder.GetProperty(PathToParts, TMeshType::StaticClass());
1166   Вызывает check(PartsProperty.IsValid())
1168   Объявляет — const FText AssemblyRefsGroupName = LOCTEXT("NaniteAssemblyRefs", "Nanite Assembly References");
1169   Объявляет — IDetailGroup& AssemblyRefsGroup = NaniteSettingsCategory.AddGroup("NaniteAssemblyRefs", AssemblyRefsGroupName);
1170   Вызывает AssemblyRefsGroup.ToggleExpansion(false)
1172   Цикл — for (int32 PartIndex = 0; PartIndex < NaniteSettings.NaniteAssemblyData.Parts.Num(); PartIndex++)
1174     Объявляет — TSharedPtr<IPropertyHandle> PartProperty = PartsProperty->GetChildHandle(PartIndex);
1175     Вызывает check(PartProperty.IsValid())
1176     Объявляет — TSharedPtr<IPropertyHandle> MeshObjectPathProperty = PartProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNaniteAssemblyPart, MeshObjectPath));
1177     Вызывает check(MeshObjectPathProperty.IsValid())
1179     Операция — AssemblyRefsGroup.AddPropertyRow(MeshObjectPathProperty.ToSharedRef()) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget(true) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCGEN_FORMAT_ORDERED(LOCTEXT("PartIndex_Instances_FmtN", "Part {0} (Instances: {1})"), PartIndex, CountNodes(PartIndex))) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(MeshObjectPathProperty) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) ]
1199 Операция — NaniteSettingsCategory.AddCustomRow(LOCTEXT("NaniteHiResButtons", "Nanite Hi Res buttons")) .RowTag("NaniteHiResButtons") .ValueContent() .HAlign(HAlign_Fill) [ SNew(SUniformWrapPanel) + SUniformWrapPanel::Slot() // Nanite apply changes [ SNew(SButton) .OnClicked(this, &TSettingsType::OnApply) .IsEnabled(this, &TSettingsType::IsApplyNeeded) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font(DetailBuilder.GetDetailFont()) ] ] + SUniformWrapPanel::Slot() // Nanite import button [ SNew(SButton) .OnClicked(this, &TSettingsType::OnImportHiRes) .IsEnabled(this, &TSettingsType::IsHiResDataEmpty) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NaniteImportHiRes", "Import")) .Font(DetailBuilder.GetDetailFont()) ] ] + SUniformWrapPanel::Slot() // Nanite remove button [ SNew(SButton) .OnClicked(this, &TSettingsType::OnRemoveHiRes) .IsEnabled(this, &TSettingsType::DoesHiResDataExists) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NaniteRemoveHiRes", "Remove")) .Font(DetailBuilder.GetDetailFont()) ] ] + SUniformWrapPanel::Slot() // Nanite reimport button [ SNew(SButton) .OnClicked(this, &TSettingsType::OnReimportHiRes) .IsEnabled(this, &TSettingsType::DoesHiResDataExists) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NaniteReimportHiRes", "Reimport")) .Font(DetailBuilder.GetDetailFont()) ] ] + SUniformWrapPanel::Slot() // Nanite reimport with new file button [ SNew(SButton) .OnClicked(this, &TSettingsType::OnReimportHiResWithNewFile) .IsEnabled(this, &TSettingsType::DoesHiResDataExists) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NaniteReimportHiResWithNewFile", "Reimport New File")) .Font(DetailBuilder.GetDetailFont()) ] ] ]
```

<a id="sym-959626"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450402

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 718 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450402()
```

Лямбда AST · строки 718–732

```
717 Захват лямбды — [WeakMeshPtr]
719 Объявляет — TMeshType* MeshAsset = WeakMeshPtr.Get();
720 Если (MeshAsset && MeshAsset->IsNaniteEnabled())
722   Если (bSupportsHighRes)
724     Если (!MeshAsset->GetHiResSourceModel().SourceImportFilename.IsEmpty())
726       Возвращает LOCTEXT("NaniteSettingsCategory_Imported", "[Imported]")
731 Возвращает FText::GetEmpty()
```

<a id="sym-959627"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450502

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 735 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450502()
```

Лямбда AST · строки 735–749

```
734 Захват лямбды — [WeakMeshPtr]
736 Объявляет — TMeshType* MeshAsset = WeakMeshPtr.Get();
737 Если (MeshAsset && MeshAsset->IsNaniteEnabled())
739   Если (bSupportsHighRes)
741     Если (!MeshAsset->GetHiResSourceModel().SourceImportFilename.IsEmpty())
743       Возвращает FText::Format(LOCTEXT("NaniteSettingsCategory_ImportedTooltip", "The Nanite high resolution data is imported from file {0}"), FText::FromString(MeshAsset->GetHiResSourceModel().SourceImportFilename))
748 Возвращает FText::GetEmpty()
```

<a id="sym-959628"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450602

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 786 · function

```
bool Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450602()
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [NaniteEnabledCheck]
786 Возвращает NaniteEnabledCheck->IsChecked()
```

<a id="sym-959629"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450702

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 787 · function

```
bool Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450702()
```

Лямбда AST · строки 787–787

```
787 Захват лямбды — [this, NaniteEnabledCheck]
787 Возвращает NaniteEnabledCheck->IsChecked() && IsHiResDataEmpty()
```

<a id="sym-959630"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450802

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 788 · function

```
bool Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450802()
```

Лямбда AST · строки 788–788

```
788 Захват лямбды — [this, NaniteEnabledCheck]
788 Возвращает NaniteEnabledCheck->IsChecked() && NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize
```

<a id="sym-959631"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450902

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 862 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450902()
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [this]
863 Возвращает NaniteSettings.bExplicitTangents ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-959632"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450a02

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 985 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450a02()
```

Лямбда AST · строки 985–987

```
984 Захват лямбды — [this]
986 Возвращает NaniteSettings.FallbackTarget == ENaniteFallbackTarget::PercentTriangles ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-959633"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450b02

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 1011 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450b02()
```

Лямбда AST · строки 1011–1013

```
1010 Захват лямбды — [this]
1012 Возвращает NaniteSettings.FallbackTarget == ENaniteFallbackTarget::RelativeError ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-959634"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450c02

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 1108 · function

```
EVisibility Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450c02()
```

Лямбда AST · строки 1108–1110

```
1107 Захват лямбды — [this, NaniteEnabledCheck]
1109 Возвращает (NaniteEnabledCheck->IsChecked() && NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-959635"></a>

## Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450d02

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 1152 · function

```
Nanite::FSettingsLayout::AddToDetailsPanel::__anon8d0a18450d02(int32 PartIndex)
```

Лямбда AST · строки 1152–1162

```
1151 Захват лямбды — [&Nodes = NaniteSettings.NaniteAssemblyData.Nodes]
1153 Объявляет — int32 Count = 0;
1154 Перебор — for (const auto& Node : Nodes)
1156   Если (Node.PartIndex == PartIndex)
1158     Операция — ++Count
1161 Возвращает Count
```

<a id="sym-959636"></a>

## Nanite::FSettingsLayout::GetMesh

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 1274 · function

```
MeshType * Nanite::FSettingsLayout::GetMesh() const
```

AST · строки 1274–1282

```
1276 Если (OnGetMesh.IsBound())
1278   Возвращает OnGetMesh.Execute()
1281 Возвращает nullptr
```

<a id="sym-959637"></a>

## Nanite::FSettingsLayout::RefreshTool

Source/Developer/NaniteUtilities/Public/NaniteLayout.h, строка 1284 · function

```
void Nanite::FSettingsLayout::RefreshTool()
```

AST · строки 1284–1290

```
1286 Если (OnRefreshTool.IsBound())
1288   Вызывает OnRefreshTool.Execute()
```

<a id="sym-959638"></a>

## InverseLerp

Source/Developer/NaniteUtilities/Public/Optimize.h, строка 7 · function

```
float InverseLerp(float y,float x0,float y0,float x1,float y1)
```

AST · строки 7–13

```
12 Возвращает ( x0 * (y1 - y) - x1 * (y0 - y) ) / ( y1 - y0 )
```

<a id="sym-959639"></a>

## InverseLerp

Source/Developer/NaniteUtilities/Public/Optimize.h, строка 15 · function

```
float InverseLerp(float y,float x0,float y0,float x1,float y1,float x2,float y2)
```

AST · строки 15–34

```
22 Ветка препроцессора — #if 0
23   Объявляет — float a = (y0 - y) * (x1 - x0) * (y1 - y2);
24   Объявляет — float b = (y1 - y) * (x1 - x2) * (x1 - x0) * (y2 - y0);
25   Объявляет — float c = (y2 - y) * (x1 - x2) * (y0 - y1);
27   Возвращает x1 + b / (a + c)
28   Ветка препроцессора — #else
29     Возвращает (y - y1) * (y - y2) * x0 / ( (y0 - y1) * (y0 - y2) ) + (y - y2) * (y - y0) * x1 / ( (y1 - y2) * (y1 - y0) ) + (y - y0) * (y - y1) * x2 / ( (y2 - y0) * (y2 - y1) )
```

<a id="sym-959640"></a>

## BrentRootFind

Source/Developer/NaniteUtilities/Public/Optimize.h, строка 38 · function

```
float BrentRootFind(float y,float Tolerance,float xA,float yA,float xB,float yB,float xGuess,bool bInitialGuess,int32 MaxIter,FuncType && Func)
```

AST · строки 38–126

```
46 Если ( FMath::Abs( yA - y ) < FMath::Abs( yB - y ) )
48   Вызывает Swap( xA, xB )
49   Вызывает Swap( yA, yB )
52 Объявляет — float xC = xA;
53 Объявляет — float yC = yA;
54 Объявляет — float xD = xA;
56 Объявляет — bool bBisection = true;
58 Цикл — for( int32 i = 0; i < MaxIter; i++ )
60   Если ( FMath::Abs( xB - xA ) < SMALL_NUMBER || FMath::Abs( yB - y ) <= Tolerance )
62     Выходит из ближайшего цикла или switch — break;
64   Если ( yC != yA && yC != yB )
66     Записывает в xGuess значение InverseLerp( y, xA, yA, xB, yB, xC, yC )
72   Иначе
72     Если ( !bInitialGuess )
74       Записывает в xGuess значение InverseLerp( y, xA, yA, xB, yB )
79   Записывает в bInitialGuess значение false
81   Если ( bBisection )
83     Записывает в bBisection значение FMath::Abs( xGuess - xB ) >= 0.5f * FMath::Abs( xB - xC ) || FMath::Abs( xB - xC ) < SMALL_NUMBER
87   Иначе
89     Записывает в bBisection значение FMath::Abs( xGuess - xB ) >= 0.5f * FMath::Abs( xC - xD ) || FMath::Abs( xC - xD ) < SMALL_NUMBER
95   Если ( ( xGuess - ( 0.75f * xA + 0.25f * xB ) ) * ( xGuess - xB ) >= 0.0f )
96     Записывает в bBisection значение true
98   Если ( bBisection )
99     Записывает в xGuess значение 0.5f * ( xA + xB )
101   Объявляет — float yGuess = Func( xGuess );
103   Записывает в xD значение xC
104   Записывает в xC значение xB
105   Записывает в yC значение yB
107   Если ( ( yA - y ) * ( yGuess - y ) < 0.0f )
109     Записывает в xB значение xGuess
110     Записывает в yB значение yGuess
112   Иначе
114     Записывает в xA значение xGuess
115     Записывает в yA значение yGuess
118   Если ( FMath::Abs( yA - y ) < FMath::Abs( yB - y ) )
120     Вызывает Swap( xA, xB )
121     Вызывает Swap( yA, yB )
125 Возвращает xB
```

<a id="sym-959641"></a>

## DownhillSimplex

Source/Developer/NaniteUtilities/Public/Optimize.h, строка 132 · function

```
float DownhillSimplex(FVector2f & x,float xDelta,float Tolerance,int32 MaxIter,FuncType && Func)
```

AST · строки 132–203

```
135 Объявляет — FVector2f sX[3];
136 Объявляет — float sY[3];
138 Цикл — for( int32 i = 0; i < MaxIter; i++ )
141   Если ( sY[1] < sY[2] )
143     Вызывает Swap( sX[1], sX[2] )
144     Вызывает Swap( sY[1], sY[2] )
146   Если ( sY[0] < sY[1] )
148     Вызывает Swap( sX[0], sX[1] )
149     Вызывает Swap( sY[0], sY[1] )
152   Если ( 2.0f * FMath::Abs( sY[0] - sY[2] ) < ( FMath::Abs( sY[0] ) + FMath::Abs( sY[2] ) ) * Tolerance )
153     Выходит из ближайшего цикла или switch — break;
155   Объявляет — FVector2f ReflectedX = sX[0] + sX[1] - sX[2];
156   Объявляет — float ReflectedY = Func( ReflectedX );
158   Если ( ReflectedY > sY[0] )
160     Объявляет — FVector2f ExpandedX = 2.0f * ReflectedX - 0.5f * ( sX[0] + sX[1] );
161     Объявляет — float ExpandedY = Func( ExpandedX );
163     Если ( ExpandedY > ReflectedY )
165       Записывает в sX[2] значение ExpandedX
166       Записывает в sY[2] значение ExpandedY
168     Иначе
170       Записывает в sX[2] значение ReflectedX
171       Записывает в sY[2] значение ReflectedY
174   Иначе
174     Если ( ReflectedY > sY[1] )
176       Записывает в sX[2] значение ReflectedX
177       Записывает в sY[2] значение ReflectedY
179     Иначе
181       Объявляет — FVector2f ContractedX = 0.25f * ( sX[0] + sX[1] ) + 0.5f * sX[2];
182       Объявляет — float ContractedY = Func( ContractedX );
184       Если ( ContractedY > sY[2] )
186         Записывает в sX[2] значение ContractedX
187         Записывает в sY[2] значение ContractedY
189       Иначе
192         Записывает в sX[1] значение 0.5f * ( sX[0] + sX[1] )
193         Записывает в sX[2] значение 0.5f * ( sX[0] + sX[2] )
195         Записывает в sY[1] значение Func( sX[1] )
196         Записывает в sY[2] значение Func( sX[2] )
201 Записывает в x значение sX[0]
202 Возвращает sY[0]
```

<a id="sym-959642"></a>

## FRange::Num

Source/Developer/NaniteUtilities/Public/Range.h, строка 12 · function

```
uint32 FRange::Num() const
```

AST · строки 12–12

```
12 Возвращает End - Begin
```

<a id="sym-959643"></a>

## FRange::operator <

Source/Developer/NaniteUtilities/Public/Range.h, строка 14 · function

```
bool FRange::operator <(const FRange & Other) const
```

Результат определяет оператор < для левого операнда Begin и правого операнда Other.Begin.

AST · строки 14–14

```
14 Возвращает Begin < Other.Begin
```

<a id="sym-959644"></a>

## Rasterizer::EdgeC

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 14 · function

```
int32 Rasterizer::EdgeC(const FIntVector2 & Edge,const FIntVector2 & Vert,int32 SubpixelDilate=0)
```

AST · строки 14–36

```
16 Объявляет — int64 ex = Edge.X;
17 Объявляет — int64 ey = Edge.Y;
18 Объявляет — int64 vx = Vert.X;
19 Объявляет — int64 vy = Vert.Y;
23 Объявляет — int64 C = ey * vx - ex * vy;
27 Обновляет C операцией -= с ( Edge.Y < 0 || ( Edge.Y == 0 && Edge.X > 0 ) ) ? 0 : 1
30 Обновляет C операцией += с ( FMath::Abs( Edge.X ) + FMath::Abs( Edge.Y ) ) * SubpixelDilate
35 Возвращает int32( C >> SubpixelBits )
```

<a id="sym-959645"></a>

## Rasterizer::FTriangle::FTriangle

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 58 · function

```
Rasterizer::FTriangle::FTriangle(const FVector3f Verts[3],FIntVector2 ScissorMin,FIntVector2 ScissorMax,int32 SubpixelDilate=0)
```

AST · строки 58–107

```
61 Записывает в Vert0 значение RoundToInt( FVector2f( Verts[0] ) * SubpixelSamples )
62 Записывает в Vert1 значение RoundToInt( FVector2f( Verts[1] ) * SubpixelSamples )
63 Записывает в Vert2 значение RoundToInt( FVector2f( Verts[2] ) * SubpixelSamples )
66 Объявляет — FIntVector2 MinSubpixel = Min3( Vert0, Vert1, Vert2 );
67 Объявляет — FIntVector2 MaxSubpixel = Max3( Vert0, Vert1, Vert2 );
69 Обновляет MinSubpixel операцией -= с SubpixelDilate
70 Обновляет MaxSubpixel операцией += с SubpixelDilate
73 Записывает в MinPixel значение ( ( MinSubpixel + (SubpixelSamples / 2) - 1 ) ) / SubpixelSamples
74 Записывает в MaxPixel значение ( ( MaxSubpixel + (SubpixelSamples / 2) - 1 ) ) / SubpixelSamples
77 Записывает в MinPixel значение Max( MinPixel, ScissorMin )
78 Записывает в MaxPixel значение Min( MaxPixel, ScissorMax )
83 Объявляет — const FIntVector2 BaseSubpixel = MinPixel * SubpixelSamples + (SubpixelSamples / 2);
84 Обновляет Vert0 операцией -= с BaseSubpixel
85 Обновляет Vert1 операцией -= с BaseSubpixel
86 Обновляет Vert2 операцией -= с BaseSubpixel
89 Записывает в Edge01 значение Vert0 - Vert1
90 Записывает в Edge12 значение Vert1 - Vert2
91 Записывает в Edge20 значение Vert2 - Vert0
94 Объявляет — int64 DetXY = Edge01.Y * Edge20.X - Edge01.X * Edge20.Y;
95 Записывает в bBackFace значение DetXY >= 0
96 Если ( bBackFace )
99   Обновляет Edge01 операцией *= с -1
100   Обновляет Edge12 операцией *= с -1
101   Обновляет Edge20 операцией *= с -1
104 Записывает в C0 значение EdgeC( Edge12, Vert1, SubpixelDilate )
105 Записывает в C1 значение EdgeC( Edge20, Vert2, SubpixelDilate )
106 Записывает в C2 значение EdgeC( Edge01, Vert0, SubpixelDilate )
```

<a id="sym-959646"></a>

## Rasterizer::FTriangle::IsCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 109 · function

```
bool Rasterizer::FTriangle::IsCovered(int32 x,int32 y) const
```

AST · строки 109–119

```
111 Обновляет x операцией -= с MinPixel.X
112 Обновляет y операцией -= с MinPixel.Y
114 Объявляет — int32 CX0 = C0 - x * Edge12.Y + y * Edge12.X;
115 Объявляет — int32 CX1 = C1 - x * Edge20.Y + y * Edge20.X;
116 Объявляет — int32 CX2 = C2 - x * Edge01.Y + y * Edge01.X;
118 Возвращает ( CX0 | CX1 | CX2 ) >= 0
```

<a id="sym-959647"></a>

## Rasterizer::FTriangle::ForAllCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 122 · function

```
void Rasterizer::FTriangle::ForAllCovered(FFunc && Func) const
```

AST · строки 122–148

```
124 Объявляет — int32 CY0 = C0;
125 Объявляет — int32 CY1 = C1;
126 Объявляет — int32 CY2 = C2;
128 Цикл — for( int32 y = MinPixel.Y; y < MaxPixel.Y; y++ )
130   Объявляет — int32 CX0 = CY0;
131   Объявляет — int32 CX1 = CY1;
132   Объявляет — int32 CX2 = CY2;
134   Цикл — for( int32 x = MinPixel.X; x < MaxPixel.X; x++ )
136     Если ( ( CX0 | CX1 | CX2 ) >= 0 )
137       Вызывает Func( x, y )
139     Обновляет CX0 операцией -= с Edge12.Y
140     Обновляет CX1 операцией -= с Edge20.Y
141     Обновляет CX2 операцией -= с Edge01.Y
144   Обновляет CY0 операцией += с Edge12.X
145   Обновляет CY1 операцией += с Edge20.X
146   Обновляет CY2 операцией += с Edge01.X
```

<a id="sym-959648"></a>

## Rasterizer::FTriangle::GetBarycentrics

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 150 · function

```
FVector3f Rasterizer::FTriangle::GetBarycentrics(int32 x,int32 y) const
```

AST · строки 150–165

```
152 Объявляет — FIntVector2 p = ( FIntVector2(x,y) - MinPixel ) * SubpixelSamples;
153 Объявляет — FVector2f p0( Vert0 - p );
154 Объявляет — FVector2f p1( Vert1 - p );
155 Объявляет — FVector2f p2( Vert2 - p );
158 Объявляет — FVector3f Barycentrics( (float)Edge12.Y * p1.X - (float)Edge12.X * p1.Y, (float)Edge20.Y * p2.X - (float)Edge20.X * p2.Y, (float)Edge01.Y * p0.X - (float)Edge01.X * p0.Y );
162 Обновляет Barycentrics операцией /= с Barycentrics[0] + Barycentrics[1] + Barycentrics[2]
164 Возвращает Barycentrics
```

<a id="sym-959649"></a>

## Rasterizer::IsCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 168 · function

```
bool Rasterizer::IsCovered(const FVector2f & Edge,const FVector2f & Vert,const FVector2f & Center,const FVector2f & Extent)
```

AST · строки 168–181

```
170 Объявляет — FVector2f Point = Vert - Center;
171 Объявляет — float Barycentric = Edge.Y * Point.X - Edge.X * Point.Y;
173 Обновляет Barycentric операцией += с FMath::Abs( Edge.Y ) * Extent.X
174 Обновляет Barycentric операцией += с FMath::Abs( Edge.X ) * Extent.Y
178 Объявляет — bool bTopLeft = Edge.Y < 0.0f || ( Edge.Y == 0.0f && Edge.X > 0.0f );
179 Объявляет — bool bIsInside = Barycentric > 0.0f || ( Barycentric == 0.0f && bTopLeft );
180 Возвращает bIsInside
```

<a id="sym-959650"></a>

## Rasterizer::FTriangle3f::FTriangle3f

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 199 · function

```
Rasterizer::FTriangle3f::FTriangle3f()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-959651"></a>

## Rasterizer::FTriangle3f::FTriangle3f

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 200 · function

```
Rasterizer::FTriangle3f::FTriangle3f(const FVector3f Verts[3])
```

AST · строки 200–215

```
202 Записывает в Vert0 значение Verts[0]
203 Записывает в Vert1 значение Verts[1]
204 Записывает в Vert2 значение Verts[2]
206 Записывает в Min значение Min3( Vert0, Vert1, Vert2 )
207 Записывает в Max значение Max3( Vert0, Vert1, Vert2 )
209 Записывает в Edge01 значение Vert0 - Vert1
210 Записывает в Edge12 значение Vert1 - Vert2
211 Записывает в Edge20 значение Vert2 - Vert0
213 Объявляет — FVector3f Normal = Edge01 ^ Edge20;
214 Записывает в Plane значение FVector4f( Normal, -( Normal | Vert0 ) )
```

<a id="sym-959652"></a>

## Rasterizer::FTriangle3f::GetBarycentrics

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 217 · function

```
FVector3f Rasterizer::FTriangle3f::GetBarycentrics(float x,float y) const
```

AST · строки 217–232

```
219 Объявляет — FVector2f p( x, y );
220 Объявляет — FVector2f p0 = FVector2f( Vert0 ) - p;
221 Объявляет — FVector2f p1 = FVector2f( Vert1 ) - p;
222 Объявляет — FVector2f p2 = FVector2f( Vert2 ) - p;
225 Объявляет — FVector3f Barycentrics( Edge12.Y * p1.X - Edge12.X * p1.Y, Edge20.Y * p2.X - Edge20.X * p2.Y, Edge01.Y * p0.X - Edge01.X * p0.Y );
229 Обновляет Barycentrics операцией /= с Barycentrics[0] + Barycentrics[1] + Barycentrics[2]
231 Возвращает Barycentrics
```

<a id="sym-959653"></a>

## Rasterizer::FTriangle3f::GetBarycentrics

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 234 · function

```
FVector3f Rasterizer::FTriangle3f::GetBarycentrics(const FVector3f & Point) const
```

AST · строки 234–252

```
236 Объявляет — FVector3f v0 = -Edge01;
237 Объявляет — FVector3f v1 = Edge20;
238 Объявляет — FVector3f v2 = Point - Vert0;
240 Объявляет — float d00 = v0 | v0;
241 Объявляет — float d01 = v0 | v1;
242 Объявляет — float d11 = v1 | v1;
243 Объявляет — float d20 = v2 | v0;
244 Объявляет — float d21 = v2 | v1;
245 Объявляет — float rcp = 1.0f / ( d00 * d11 - d01 * d01 );
247 Объявляет — FVector3f Barycentrics;
248 Записывает в Barycentrics.Y значение ( d11 * d20 - d01 * d21 ) * rcp
249 Записывает в Barycentrics.Z значение ( d00 * d21 - d01 * d20 ) * rcp
250 Записывает в Barycentrics.X значение 1.0f - Barycentrics.Y - Barycentrics.Z
251 Возвращает Barycentrics
```

<a id="sym-959654"></a>

## Rasterizer::FTriangle3f::IsCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 254 · function

```
bool Rasterizer::FTriangle3f::IsCovered(const FVector2f & Center,const FVector2f & Extent) const
```

AST · строки 254–261

```
256 Объявляет — float Sign = Plane.Z >= 0.0f ? 1.0f : -1.0f;
257 Возвращает Rasterizer::IsCovered( Sign * FVector2f( Edge12 ), FVector2f( Vert1 ), Center, Extent ) && Rasterizer::IsCovered( Sign * FVector2f( Edge20 ), FVector2f( Vert2 ), Center, Extent ) && Rasterizer::IsCovered( Sign * FVector2f( Edge01 ), FVector2f( Vert0 ), Center, Extent )
```

<a id="sym-959655"></a>

## Rasterizer::FTriangle3f::IsCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 263 · function

```
bool Rasterizer::FTriangle3f::IsCovered(int32 x,int32 y,float PixelExtent=0.0f) const
```

AST · строки 263–266

```
265 Возвращает IsCovered( FVector2f( (float)x + 0.5f, (float)y + 0.5f ), FVector2f( PixelExtent ) )
```

<a id="sym-959656"></a>

## Rasterizer::FTriangle3f::IsCovered

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 268 · function

```
bool Rasterizer::FTriangle3f::IsCovered(FVector3f Origin,FVector3f Direction,FVector2f Time)
```

AST · строки 268–290

```
271 Объявляет — FVector3f Origin0 = Origin - Vert0;
272 Объявляет — FVector3f Dirx20 = Direction ^ Edge20;
274 Объявляет — float Det = -( Edge01 | Dirx20 );
275 Если ( FMath::Abs( Det ) < 1e-8f )
276   Возвращает false
277 Объявляет — float InvDet = 1.0f / Det;
279 Объявляет — float V = InvDet * ( Origin0 | Dirx20 );
280 Объявляет — float W = InvDet * ( Direction | ( Edge01 ^ Origin0 ) );
281 Объявляет — float t = InvDet * ( Edge20 | ( Edge01 ^ Origin0 ) );
283 Если ( V < 0.0f || V > 1.0f )
284   Возвращает false
285 Если ( W < 0.0f || V + W > 1.0f )
286   Возвращает false
287 Если ( t < Time[0] || t > Time[1] )
288   Возвращает false
289 Возвращает true
```

<a id="sym-959657"></a>

## Rasterizer::FTriangle3f::GetDepthPlane

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 292 · function

```
FVector3f Rasterizer::FTriangle3f::GetDepthPlane() const
```

AST · строки 292–302

```
301 Возвращает FVector3f( -Plane.X, -Plane.Y, -Plane.W ) / Plane.Z
```

<a id="sym-959658"></a>

## Rasterizer::FTriangle3f::Swizzle

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 304 · function

```
FTriangle3f Rasterizer::FTriangle3f::Swizzle(int32 X,int32 Y,int32 Z) const
```

AST · строки 304–321

```
306 Объявляет — FTriangle3f TriXYZ;
307 Записывает в TriXYZ.Vert0 значение FVector3f( Vert0[X], Vert0[Y], Vert0[Z] )
308 Записывает в TriXYZ.Vert1 значение FVector3f( Vert1[X], Vert1[Y], Vert1[Z] )
309 Записывает в TriXYZ.Vert2 значение FVector3f( Vert2[X], Vert2[Y], Vert2[Z] )
311 Записывает в TriXYZ.Min значение FVector3f( Min[X], Min[Y], Min[Z] )
312 Записывает в TriXYZ.Max значение FVector3f( Max[X], Max[Y], Max[Z] )
314 Записывает в TriXYZ.Edge01 значение FVector3f( Edge01[X], Edge01[Y], Edge01[Z] )
315 Записывает в TriXYZ.Edge12 значение FVector3f( Edge12[X], Edge12[Y], Edge12[Z] )
316 Записывает в TriXYZ.Edge20 значение FVector3f( Edge20[X], Edge20[Y], Edge20[Z] )
318 Записывает в TriXYZ.Plane значение FVector4f( Plane[X], Plane[Y], Plane[Z], Plane.W )
320 Возвращает TriXYZ
```

<a id="sym-959659"></a>

## RasterizeTri

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 327 · function

```
void RasterizeTri(const FVector3f Verts[3],const FIntRect & ScissorRect,uint32 SubpixelDilate,bool bBackFaceCull,FWritePixel && WritePixel)
```

AST · строки 327–351

```
329 Объявляет — Rasterizer::FTriangle Tri( Verts, ScissorRect.Min, ScissorRect.Max, SubpixelDilate );
332 Если ( Tri.MinPixel.X >= Tri.MaxPixel.X || Tri.MinPixel.Y >= Tri.MaxPixel.Y )
334   Завершает вызов без значения
336 Если ( Tri.bBackFace && bBackFaceCull )
337   Завершает вызов без значения
339 Вызывает Tri.ForAllCovered( [&]( int32 x, int32 y ) { FVector3f Barycentrics = Tri.GetBarycentrics( x, y ); float Depth = Verts[0].Z * Barycentrics[0] + Verts[1].Z * Barycentrics[1] + Verts[2].Z * Barycentrics[2]; WritePixel( x, y, Depth, Barycentrics ); } )
```

<a id="sym-959660"></a>

## RasterizeTri::__anon75c297d30102

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 341 · function

```
RasterizeTri::__anon75c297d30102( int32 x, int32 y )
```

Лямбда AST · строки 341–350

```
340 Захват лямбды — [&]
342 Объявляет — FVector3f Barycentrics = Tri.GetBarycentrics( x, y );
344 Объявляет — float Depth = Verts[0].Z * Barycentrics[0] + Verts[1].Z * Barycentrics[1] + Verts[2].Z * Barycentrics[2];
349 Вызывает WritePixel( x, y, Depth, Barycentrics )
```

<a id="sym-959661"></a>

## VoxelizeTri6

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 355 · function

```
void VoxelizeTri6(const Rasterizer::FTriangle3f & Tri,FWriteVoxel && WriteVoxel)
```

AST · строки 355–449

```
357 Ветка препроцессора — #if 1
359   Объявляет — const int32 SwizzleZ = FMath::Max3Index( FMath::Abs( Tri.Plane.X ), FMath::Abs( Tri.Plane.Y ), FMath::Abs( Tri.Plane.Z ) );
363   Объявляет — const int32 SwizzleX = ( 1 << SwizzleZ ) & 3;
364   Объявляет — const int32 SwizzleY = ( 1 << SwizzleX ) & 3;
366   Объявляет — Rasterizer::FTriangle3f TriX = Tri.Swizzle( SwizzleY, SwizzleZ, SwizzleX );
367   Объявляет — Rasterizer::FTriangle3f TriY = Tri.Swizzle( SwizzleZ, SwizzleX, SwizzleY );
368   Объявляет — Rasterizer::FTriangle3f TriZ = Tri.Swizzle( SwizzleX, SwizzleY, SwizzleZ );
370   Объявляет — FVector3f DepthPlane = TriZ.GetDepthPlane();
372   Объявляет — const float PixelExtent = 0.5f;
373   Объявляет — FIntVector3 MinVoxel = RoundToInt( TriZ.Min - PixelExtent );
374   Объявляет — FIntVector3 MaxVoxel = RoundToInt( TriZ.Max + PixelExtent );
376   Цикл — for( int32 y = MinVoxel.Y; y < MaxVoxel.Y; y++ )
378     Цикл — for( int32 x = MinVoxel.X; x < MaxVoxel.X; x++ )
380       Объявляет — float CenterZ = DepthPlane | FVector3f( (float)x + 0.5f, (float)y + 0.5f, 1.0f );
382       Объявляет — int32 z = FMath::FloorToInt( CenterZ );
384       Если ( TriZ.IsCovered( x, y ) )
386         Объявляет — FIntVector3 Unswizzle;
387         Записывает в Unswizzle[ SwizzleX ] значение x
388         Записывает в Unswizzle[ SwizzleY ] значение y
389         Записывает в Unswizzle[ SwizzleZ ] значение z
391         Вызывает WriteVoxel( Unswizzle, TriZ.GetBarycentrics( (float)x + 0.5f, (float)y + 0.5f ) )
393       Иначе
393         Если ( TriX.IsCovered( y, z ) )
395           Объявляет — FIntVector3 Unswizzle;
396           Записывает в Unswizzle[ SwizzleX ] значение x
397           Записывает в Unswizzle[ SwizzleY ] значение y
398           Записывает в Unswizzle[ SwizzleZ ] значение z
400           Вызывает WriteVoxel( Unswizzle, TriX.GetBarycentrics( (float)y + 0.5f, (float)z + 0.5f ) )
402         Иначе
402           Если ( TriY.IsCovered( z, x ) )
404             Объявляет — FIntVector3 Unswizzle;
405             Записывает в Unswizzle[ SwizzleX ] значение x
406             Записывает в Unswizzle[ SwizzleY ] значение y
407             Записывает в Unswizzle[ SwizzleZ ] значение z
409             Вызывает WriteVoxel( Unswizzle, TriY.GetBarycentrics( (float)z + 0.5f, (float)x + 0.5f ) )
413   Ветка препроцессора — #else
414     Цикл — for( int32 SwizzleZ = 0; SwizzleZ < 3; SwizzleZ++ )
416       Объявляет — const int32 SwizzleX = ( 1 << SwizzleZ ) & 3;
417       Объявляет — const int32 SwizzleY = ( 1 << SwizzleX ) & 3;
419       Объявляет — Rasterizer::FTriangle3f TriZ = Tri.Swizzle( SwizzleX, SwizzleY, SwizzleZ );
421       Объявляет — FVector3f DepthPlane = TriZ.GetDepthPlane();
423       Объявляет — FIntVector3 MinVoxel = RoundToInt( TriZ.Min );
424       Объявляет — FIntVector3 MaxVoxel = RoundToInt( TriZ.Max );
426       Цикл — for( int32 y = MinVoxel.Y; y < MaxVoxel.Y; y++ )
428         Цикл — for( int32 x = MinVoxel.X; x < MaxVoxel.X; x++ )
430           Объявляет — FVector3f Barycentrics = TriZ.GetBarycentrics( (float)x + 0.5f, (float)y + 0.5f );
432           Если ( !TriZ.IsCovered( x, y ) )
433             Переходит к следующей итерации — continue;
435           Объявляет — float CenterZ = DepthPlane | FVector3f( (float)x + 0.5f, (float)y + 0.5f, 1.0f );
437           Объявляет — int32 z = FMath::FloorToInt( CenterZ );
439           Объявляет — FIntVector3 Unswizzle;
440           Записывает в Unswizzle[ SwizzleX ] значение x
441           Записывает в Unswizzle[ SwizzleY ] значение y
442           Записывает в Unswizzle[ SwizzleZ ] значение z
444           Вызывает WriteVoxel( Unswizzle, Barycentrics )
```

<a id="sym-959662"></a>

## VoxelizeTri26

Source/Developer/NaniteUtilities/Public/Rasterizer.h, строка 453 · function

```
void VoxelizeTri26(const Rasterizer::FTriangle3f & Tri,FWriteVoxel && WriteVoxel)
```

AST · строки 453–508

```
456 Объявляет — const int32 SwizzleZ = FMath::Max3Index( FMath::Abs( Tri.Plane.X ), FMath::Abs( Tri.Plane.Y ), FMath::Abs( Tri.Plane.Z ) );
460 Объявляет — const int32 SwizzleX = ( 1 << SwizzleZ ) & 3;
461 Объявляет — const int32 SwizzleY = ( 1 << SwizzleX ) & 3;
463 Объявляет — Rasterizer::FTriangle3f TriX = Tri.Swizzle( SwizzleY, SwizzleZ, SwizzleX );
464 Объявляет — Rasterizer::FTriangle3f TriY = Tri.Swizzle( SwizzleZ, SwizzleX, SwizzleY );
465 Объявляет — Rasterizer::FTriangle3f TriZ = Tri.Swizzle( SwizzleX, SwizzleY, SwizzleZ );
467 Объявляет — FVector3f DepthPlane = TriZ.GetDepthPlane();
469 Объявляет — const float PixelExtent = 0.5f;
470 Объявляет — float ExtentZ = PixelExtent * ( FMath::Abs( DepthPlane.X ) + FMath::Abs( DepthPlane.Y ) );
472 Объявляет — FIntVector3 MinVoxel = RoundToInt( TriZ.Min - PixelExtent );
473 Объявляет — FIntVector3 MaxVoxel = RoundToInt( TriZ.Max + PixelExtent );
475 Цикл — for( int32 y = MinVoxel.Y; y < MaxVoxel.Y; y++ )
477   Цикл — for( int32 x = MinVoxel.X; x < MaxVoxel.X; x++ )
479     Объявляет — FVector3f Barycentrics = TriZ.GetBarycentrics( (float)x + 0.5f, (float)y + 0.5f );
481     Если ( !TriZ.IsCovered( x, y, PixelExtent ) )
482       Переходит к следующей итерации — continue;
484     Объявляет — float CenterZ = DepthPlane | FVector3f( (float)x + 0.5f, (float)y + 0.5f, 1.0f );
486     Объявляет — int32 MinZ = FMath::FloorToInt( CenterZ - ExtentZ );
487     Объявляет — int32 MaxZ = FMath::FloorToInt( CenterZ + ExtentZ );
489     Записывает в MinZ значение FMath::Max( MinZ, MinVoxel.Z )
490     Записывает в MaxZ значение FMath::Min( MaxZ, MaxVoxel.Z - 1 )
492     Цикл — for( int32 z = MinZ; z <= MaxZ; z++ )
494       Если ( !TriX.IsCovered( y, z, PixelExtent ) )
495         Переходит к следующей итерации — continue;
496       Если ( !TriY.IsCovered( z, x, PixelExtent ) )
497         Переходит к следующей итерации — continue;
499       Объявляет — FIntVector3 Unswizzle;
500       Записывает в Unswizzle[ SwizzleX ] значение x
501       Записывает в Unswizzle[ SwizzleY ] значение y
502       Записывает в Unswizzle[ SwizzleZ ] значение z
504       Вызывает WriteVoxel( Unswizzle, Barycentrics )
```

<a id="sym-959663"></a>

## TSGGX::TSGGX

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 28 · prototype

```
TSGGX::TSGGX()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-959664"></a>

## TSGGX::TSGGX

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 29 · prototype

```
TSGGX::TSGGX(const TVector<T> & Normal)
```

[Разбор связанной реализации](symbols-0960.md#sym-959676)

<a id="sym-959665"></a>

## TSGGX::operator +=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 31 · prototype

```
TSGGX & TSGGX::operator +=(const TSGGX & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-959666"></a>

## TSGGX::operator +=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 32 · prototype

```
TSGGX & TSGGX::operator +=(const TVector<T> & Normal)
```

Реализация для этой записи пока не установлена.

<a id="sym-959667"></a>

## TSGGX::operator *=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 34 · prototype

```
TSGGX & TSGGX::operator *=(T Scalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-959668"></a>

## TSGGX::operator /=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 35 · prototype

```
TSGGX & TSGGX::operator /=(T Scalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-959669"></a>

## TSGGX::operator +

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 37 · prototype

```
TSGGX TSGGX::operator +(const TSGGX & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-959670"></a>

## TSGGX::operator *

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 38 · prototype

```
TSGGX TSGGX::operator *(T Scalar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-959671"></a>

## TSGGX::ProjectedArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 40 · prototype

```
T TSGGX::ProjectedArea(const TVector<T> & Direction) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959684)

<a id="sym-959672"></a>

## TSGGX::SurfaceArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 41 · prototype

```
T TSGGX::SurfaceArea() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959689)

<a id="sym-959673"></a>

## TSGGX::EigenSolve

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 43 · prototype

```
void TSGGX::EigenSolve(TVector<T> & Values,TVector<T> Vectors[3]) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959685)

<a id="sym-959674"></a>

## TSGGX::FitIsotropic

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 44 · prototype

```
void TSGGX::FitIsotropic(TVector<T> & Center,TVector2<T> & Alpha) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959686)

<a id="sym-959675"></a>

## TSGGX::SurfaceArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 46 · prototype

```
T TSGGX::SurfaceArea(const TVector<T> & EigenValues)
```

[Разбор связанной реализации](symbols-0960.md#sym-959688)

<a id="sym-959676"></a>

## TSGGX::TSGGX

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 50 · function

```
TSGGX::TSGGX(const TVector<T> & Normal)
```

AST · строки 50–60

```
53 Записывает в xx значение Normal.X * Normal.X
54 Записывает в yy значение Normal.Y * Normal.Y
55 Записывает в zz значение Normal.Z * Normal.Z
57 Записывает в xy значение Normal.X * Normal.Y
58 Записывает в xz значение Normal.X * Normal.Z
59 Записывает в yz значение Normal.Y * Normal.Z
```

<a id="sym-959677"></a>

## TSGGX::operator +=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 63 · function

```
TSGGX<T> & TSGGX::operator +=(const TSGGX<T> & Other)
```

Границы Ctags · строки 63–74

```
65 Обновляет xx операцией += с Other.xx
66 Обновляет yy операцией += с Other.yy
67 Обновляет zz операцией += с Other.zz
69 Обновляет xy операцией += с Other.xy
70 Обновляет xz операцией += с Other.xz
71 Обновляет yz операцией += с Other.yz
73 Возвращает *this
```

<a id="sym-959678"></a>

## TSGGX::operator +=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 77 · function

```
TSGGX<T> & TSGGX::operator +=(const TVector<T> & Normal)
```

Границы Ctags · строки 77–80

```
79 Возвращает *this += TSGGX( Normal )
```

<a id="sym-959679"></a>

## TSGGX::operator *=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 83 · function

```
TSGGX<T> & TSGGX::operator *=(T Scalar)
```

Границы Ctags · строки 83–94

```
85 Обновляет xx операцией *= с Scalar
86 Обновляет yy операцией *= с Scalar
87 Обновляет zz операцией *= с Scalar
89 Обновляет xy операцией *= с Scalar
90 Обновляет xz операцией *= с Scalar
91 Обновляет yz операцией *= с Scalar
93 Возвращает *this
```

<a id="sym-959680"></a>

## TSGGX::operator /=

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 97 · function

```
TSGGX<T> & TSGGX::operator /=(T Scalar)
```

Границы Ctags · строки 97–108

```
99 Обновляет xx операцией /= с Scalar
100 Обновляет yy операцией /= с Scalar
101 Обновляет zz операцией /= с Scalar
103 Обновляет xy операцией /= с Scalar
104 Обновляет xz операцией /= с Scalar
105 Обновляет yz операцией /= с Scalar
107 Возвращает *this
```

<a id="sym-959681"></a>

## TSGGX::operator +

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 111 · function

```
TSGGX<T> TSGGX::operator +(const TSGGX<T> & Other) const
```

AST · строки 111–114

```
113 Возвращает TSGGX<T>( *this ) += Other
```

<a id="sym-959682"></a>

## TSGGX::operator *

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 117 · function

```
TSGGX<T> TSGGX::operator *(T Scalar) const
```

AST · строки 117–120

```
119 Возвращает TSGGX<T>( *this ) *= Scalar
```

<a id="sym-959683"></a>

## operator *

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 123 · function

```
TSGGX<T> operator *(T Scalar,const TSGGX<T> & SGGX)
```

AST · строки 123–126

```
125 Возвращает SGGX * Scalar
```

<a id="sym-959684"></a>

## TSGGX::ProjectedArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 129 · function

```
T TSGGX::ProjectedArea(const TVector<T> & Direction) const
```

AST · строки 129–141

```
136 Объявляет — T x = Direction | TVector<T>( xx, xy, xz );
137 Объявляет — T y = Direction | TVector<T>( xy, yy, yz );
138 Объявляет — T z = Direction | TVector<T>( xz, yz, zz );
139 Объявляет — T wSw = Direction | TVector<T>( x, y, z );
140 Возвращает FMath::Sqrt( FMath::Max( 0.0f, wSw ) )
```

<a id="sym-959685"></a>

## TSGGX::EigenSolve

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 144 · function

```
void TSGGX::EigenSolve(TVector<T> & Values,TVector<T> Vectors[3]) const
```

AST · строки 144–166

```
148 Объявляет — T A[] = { xx, xy, xz, xy, yy, yz, xz, yz, zz };
154 Объявляет — T S[3];
155 Объявляет — T V[9];
157 Вызывает JacobiSVD::EigenSolver3( A, S, V, 1e-8f )
159 Цикл — for( uint32 i = 0; i < 3; i++ )
161   Записывает в Values[i] значение S[i]
162   Записывает в Vectors[i][0] значение V[i+0]
163   Записывает в Vectors[i][1] значение V[i+3]
164   Записывает в Vectors[i][2] значение V[i+6]
```

<a id="sym-959686"></a>

## TSGGX::FitIsotropic

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 169 · function

```
void TSGGX::FitIsotropic(TVector<T> & Center,TVector2<T> & Alpha) const
```

AST · строки 169–203

```
171 Объявляет — TVector<T> Values;
172 Объявляет — TVector<T> Vectors[3];
173 Вызывает EigenSolve( Values, Vectors )
175 Объявляет — T Scale[3];
176 Цикл — for( uint32 k = 0; k < 3; k++ )
177   Записывает в Scale[k] значение FMath::Sqrt( FMath::Abs( Values[k] ) )
179 Объявляет — T MaxRatio = 0.0;
180 Объявляет — int32 MaxIndex = 0;
181 Цикл — for( uint32 k = 0; k < 3; k++ )
183   Объявляет — const uint32 k0 = k;
184   Объявляет — const uint32 k1 = (1 << k0) & 3;
186   Объявляет — T Ratio = FMath::Min( Scale[k0], Scale[k1] ) / FMath::Max( Scale[k0], Scale[k1] );
188   Если ( MaxRatio < Ratio )
190     Записывает в MaxRatio значение Ratio
191     Записывает в MaxIndex значение k
195 Объявляет — const uint32 k0 = MaxIndex;
196 Объявляет — const uint32 k1 = (1 << k0) & 3;
197 Объявляет — const uint32 k2 = (1 << k1) & 3;
199 Записывает в Center значение Vectors[k2]
201 Записывает в Alpha[0] значение 0.5f * ( Scale[k0] + Scale[k1] )
202 Записывает в Alpha[1] значение Scale[k2]
```

<a id="sym-959687"></a>

## SurfaceAreaEllipsoid

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 206 · function

```
float SurfaceAreaEllipsoid(float a,float b,float c)
```

AST · строки 206–223

```
208 Ветка препроцессора — #if 1
209   Объявляет — float a2 = a*a;
210   Объявляет — float b2 = b*b;
211   Объявляет — float c2 = c*c;
214   Возвращает 1.32779329f * ( a*b + a*c + b*c ) + 4.95539202f * FMath::Sqrt( a2 * b2 + a2 * c2 + b2 * c2 )
216   Ветка препроцессора — #else
217     Объявляет — const float p = 1.6f;
218     Объявляет — float ap = FMath::Pow( a, p );
219     Объявляет — float bp = FMath::Pow( b, p );
220     Объявляет — float cp = FMath::Pow( c, p );
221     Возвращает (2.0f * PI) * FMath::Pow( ap * bp + ap * cp + bp * cp, 1.0f / p )
```

<a id="sym-959688"></a>

## TSGGX::SurfaceArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 226 · function

```
T TSGGX::SurfaceArea(const TVector<T> & Values)
```

AST · строки 226–243

```
239 Объявляет — const float sqrt3 = 1.73205080756887729353f;
241 Возвращает (1.0f - 1.0f / sqrt3) * ( FMath::Sqrt( Values[0] ) + FMath::Sqrt( Values[1] ) + FMath::Sqrt( Values[2] ) ) + (1.0f + 1.0f / sqrt3) * FMath::Sqrt( Values[0] + Values[1] + Values[2] )
```

<a id="sym-959689"></a>

## TSGGX::SurfaceArea

Source/Developer/NaniteUtilities/Public/SGGX.h, строка 246 · function

```
T TSGGX::SurfaceArea() const
```

AST · строки 246–253

```
248 Объявляет — TVector<T> Values;
249 Объявляет — TVector<T> Vectors[3];
250 Вызывает EigenSolve( Values, Vectors )
252 Возвращает SurfaceArea( Values )
```

<a id="sym-959690"></a>

## Nanite::HashPosition

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 11 · function

```
uint32 Nanite::HashPosition(const FVector3f & Position)
```

AST · строки 11–26

```
13 Объявляет — union { float f; uint32 i; } x;
14 Объявляет — union { float f; uint32 i; } y;
15 Объявляет — union { float f; uint32 i; } z;
17 Записывает в x.f значение Position.X
18 Записывает в y.f значение Position.Y
19 Записывает в z.f значение Position.Z
21 Возвращает Murmur32( { Position.X == 0.0f ? 0u : x.i, Position.Y == 0.0f ? 0u : y.i, Position.Z == 0.0f ? 0u : z.i } )
```

<a id="sym-959691"></a>

## Nanite::Cycle3

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 28 · function

```
uint32 Nanite::Cycle3(uint32 Value)
```

AST · строки 28–33

```
30 Объявляет — uint32 ValueMod3 = Value % 3;
31 Объявляет — uint32 Value1Mod3 = ( 1 << ValueMod3 ) & 3;
32 Возвращает Value - ValueMod3 + Value1Mod3
```

<a id="sym-959692"></a>

## Nanite::Cycle3

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 35 · function

```
uint32 Nanite::Cycle3(uint32 Value,uint32 Offset)
```

AST · строки 35–38

```
37 Возвращает Value - Value % 3 + ( Value + Offset ) % 3
```

<a id="sym-959693"></a>

## Nanite::EquilateralArea

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 40 · function

```
float Nanite::EquilateralArea(float EdgeLength)
```

AST · строки 40–44

```
42 Объявляет — const float sqrt3_4 = 0.4330127f;
43 Возвращает sqrt3_4 * FMath::Square( EdgeLength * EdgeLength )
```

<a id="sym-959694"></a>

## Nanite::EquilateralEdgeLength

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 46 · function

```
float Nanite::EquilateralEdgeLength(float Area)
```

AST · строки 46–50

```
48 Объявляет — const float sqrt3_4 = 0.4330127f;
49 Возвращает FMath::Sqrt( Area / sqrt3_4 )
```

<a id="sym-959695"></a>

## Nanite::TriangleArea

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 52 · function

```
float Nanite::TriangleArea(float a,float b,float c)
```

AST · строки 52–60

```
54 Объявляет — float AreaSqrTimes16 = FMath::Max( 0.0f, ( a + b + c ) * (-a + b + c ) * ( a - b + c ) * ( a + b - c ) );
59 Возвращает FMath::Sqrt( AreaSqrTimes16 ) * 0.25f
```

<a id="sym-959696"></a>

## Nanite::ApproxNumTris

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 63 · function

```
int32 Nanite::ApproxNumTris(int32 a,int32 b,int32 c)
```

AST · строки 63–70

```
66 Объявляет — float s = 0.5f * float( a + b + c );
67 Объявляет — float NumTris = 4.0f * FMath::Sqrt( FMath::Max( 0.0625f, s * (s - (float)a) * (s - (float)b) * (s - (float)c) / 3.0f ) );
68 Объявляет — int32 MaxFactor = FMath::Max3( a, b, c );
69 Возвращает FMath::Max( FMath::RoundToInt( NumTris ), MaxFactor )
```

<a id="sym-959697"></a>

## Nanite::Barycentric::LengthSquared

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 76 · function

```
float Nanite::Barycentric::LengthSquared(const FVector3f & Barycentrics0,const FVector3f & Barycentrics1,const FVector3f & EdgeLengthsSqr)
```

AST · строки 76–94

```
80 Объявляет — FVector3f Disp = Barycentrics0 - Barycentrics1;
91 Возвращает -Disp.X * Disp.Y * EdgeLengthsSqr[0] -Disp.Y * Disp.Z * EdgeLengthsSqr[1] -Disp.Z * Disp.X * EdgeLengthsSqr[2]
```

<a id="sym-959698"></a>

## Nanite::Barycentric::SubtriangleArea

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 96 · function

```
float Nanite::Barycentric::SubtriangleArea(const FVector3f & Barycentrics0,const FVector3f & Barycentrics1,const FVector3f & Barycentrics2,float TriangleArea)
```

AST · строки 96–100

```
99 Возвращает TriangleArea * FMath::Abs( Barycentrics0 | ( Barycentrics1 ^ Barycentrics2 ) )
```

<a id="sym-959699"></a>

## Nanite::Barycentric::DistanceToEdge

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 103 · function

```
float Nanite::Barycentric::DistanceToEdge(float Barycentric,float EdgeLength,float TriangleArea)
```

AST · строки 103–106

```
105 Возвращает 2.0f * Barycentric * TriangleArea / EdgeLength
```

<a id="sym-959700"></a>

## Nanite::Barycentric::Cotangent

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 109 · function

```
float Nanite::Barycentric::Cotangent(const FVector3f & Barycentrics0,const FVector3f & Barycentrics1,const FVector3f & Barycentrics2,const FVector3f & EdgeLengthsSqr,float TriangleArea)
```

AST · строки 109–124

```
116 Объявляет — FVector3f LengthsSqr;
117 Записывает в LengthsSqr[0] значение LengthSquared( Barycentrics1, Barycentrics2, EdgeLengthsSqr )
118 Записывает в LengthsSqr[1] значение LengthSquared( Barycentrics2, Barycentrics0, EdgeLengthsSqr )
119 Записывает в LengthsSqr[2] значение LengthSquared( Barycentrics0, Barycentrics1, EdgeLengthsSqr )
121 Объявляет — float Area = SubtriangleArea( Barycentrics0, Barycentrics1, Barycentrics2, TriangleArea );
123 Возвращает 0.25f * ( -LengthsSqr.X + LengthsSqr.Y + LengthsSqr.Z ) / Area
```

<a id="sym-959701"></a>

## Nanite::SubtriangleBarycentrics

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 127 · function

```
void Nanite::SubtriangleBarycentrics(uint32 TriX,uint32 TriY,uint32 FlipTri,uint32 NumSubdivisions,FVector3f Barycentrics[3])
```

AST · строки 127–154

```
138 Объявляет — uint32 VertXY[3][2] = { { TriX, TriY }, { TriX, TriY + 1}, { TriX + 1, TriY }, };
144 Обновляет VertXY[0][1] операцией += с FlipTri
145 Обновляет VertXY[1][0] операцией += с FlipTri
147 Цикл — for( int Corner = 0; Corner < 3; Corner++ )
149   Записывает в Barycentrics[ Corner ][0] значение (float)VertXY[ Corner ][0]
150   Записывает в Barycentrics[ Corner ][1] значение (float)VertXY[ Corner ][1]
151   Записывает в Barycentrics[ Corner ][2] значение float(NumSubdivisions - VertXY[ Corner ][0] - VertXY[ Corner ][1])
152   Обновляет Barycentrics[ Corner ] операцией /= с (float)NumSubdivisions
```

<a id="sym-959702"></a>

## Nanite::FEdgeHash::FEdgeHash

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 171 · function

```
Nanite::FEdgeHash::FEdgeHash(int32 Num)
```

AST · строки 171–173

```
172 Инициализирует — : HashTable( 1 << FMath::FloorLog2( Num ), Num )
173 Пустое тело функции.
```

<a id="sym-959703"></a>

## Nanite::FEdgeHash::Add_Concurrent

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 176 · function

```
void Nanite::FEdgeHash::Add_Concurrent(int32 EdgeIndex,FGetPosition && GetPosition)
```

AST · строки 176–186

```
178 Объявляет — const FVector3f& Position0 = GetPosition( EdgeIndex );
179 Объявляет — const FVector3f& Position1 = GetPosition( Cycle3( EdgeIndex ) );
181 Объявляет — uint32 Hash0 = HashPosition( Position0 );
182 Объявляет — uint32 Hash1 = HashPosition( Position1 );
183 Объявляет — uint32 Hash = Murmur32( { Hash0, Hash1 } );
185 Вызывает HashTable.Add_Concurrent( Hash, EdgeIndex )
```

<a id="sym-959704"></a>

## Nanite::FEdgeHash::ForAllMatching

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 189 · function

```
void Nanite::FEdgeHash::ForAllMatching(int32 EdgeIndex,bool bAdd,FGetPosition && GetPosition,FuncType && Function)
```

AST · строки 189–210

```
191 Объявляет — const FVector3f& Position0 = GetPosition( EdgeIndex );
192 Объявляет — const FVector3f& Position1 = GetPosition( Cycle3( EdgeIndex ) );
194 Объявляет — uint32 Hash0 = HashPosition( Position0 );
195 Объявляет — uint32 Hash1 = HashPosition( Position1 );
196 Объявляет — uint32 Hash = Murmur32( { Hash1, Hash0 } );
198 Цикл — for( uint32 OtherEdgeIndex = HashTable.First( Hash ); HashTable.IsValid( OtherEdgeIndex ); OtherEdgeIndex = HashTable.Next( OtherEdgeIndex ) )
200   Если ( Position0 == GetPosition( Cycle3( OtherEdgeIndex ) ) && Position1 == GetPosition( OtherEdgeIndex ) )
204     Вызывает Function( EdgeIndex, OtherEdgeIndex )
208 Если ( bAdd )
209   Вызывает HashTable.Add( Murmur32( { Hash0, Hash1 } ), EdgeIndex )
```

<a id="sym-959705"></a>

## Nanite::FAdjacency::FAdjacency

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 219 · function

```
Nanite::FAdjacency::FAdjacency(int32 Num)
```

Передаёт управление Direct.AddUninitialized с аргументами  Num . Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает Direct.AddUninitialized( Num )
```

<a id="sym-959706"></a>

## Nanite::FAdjacency::Link

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 224 · function

```
void Nanite::FAdjacency::Link(int32 EdgeIndex0,int32 EdgeIndex1)
```

AST · строки 224–237

```
226 Если ( Direct[ EdgeIndex0 ] < 0 && Direct[ EdgeIndex1 ] < 0 )
229   Записывает в Direct[ EdgeIndex0 ] значение EdgeIndex1
230   Записывает в Direct[ EdgeIndex1 ] значение EdgeIndex0
232 Иначе
234   Вызывает Extended.AddUnique( EdgeIndex0, EdgeIndex1 )
235   Вызывает Extended.AddUnique( EdgeIndex1, EdgeIndex0 )
```

<a id="sym-959707"></a>

## Nanite::FAdjacency::ForAll

Source/Developer/NaniteUtilities/Public/TriangleUtil.h, строка 240 · function

```
void Nanite::FAdjacency::ForAll(int32 EdgeIndex,FuncType && Function) const
```

AST · строки 240–252

```
242 Объявляет — int32 AdjIndex = Direct[ EdgeIndex ];
243 Если ( AdjIndex >= 0 )
245   Вызывает Function( EdgeIndex, AdjIndex )
248 Цикл — for( auto Iter = Extended.CreateConstKeyIterator( EdgeIndex ); Iter; ++Iter )
250   Вызывает Function( EdgeIndex, Iter.Value() )
```

<a id="sym-959708"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 10 · function

```
TVector2<T> UE::Math::operator +(T S,const TVector2<T> & V)
```

AST · строки 10–10

```
10 Возвращает TVector2<T>(S) + V
```

<a id="sym-959709"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 11 · function

```
TVector<T> UE::Math::operator +(T S,const TVector<T> & V)
```

AST · строки 11–11

```
11 Возвращает TVector <T>(S) + V
```

<a id="sym-959710"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 12 · function

```
TVector4<T> UE::Math::operator +(T S,const TVector4<T> & V)
```

AST · строки 12–12

```
12 Возвращает TVector4<T>(S) + V
```

<a id="sym-959711"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 14 · function

```
TVector2<T> UE::Math::operator -(T S,const TVector2<T> & V)
```

AST · строки 14–14

```
14 Возвращает TVector2<T>(S) - V
```

<a id="sym-959712"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 15 · function

```
TVector<T> UE::Math::operator -(T S,const TVector<T> & V)
```

AST · строки 15–15

```
15 Возвращает TVector <T>(S) - V
```

<a id="sym-959713"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 16 · function

```
TVector4<T> UE::Math::operator -(T S,const TVector4<T> & V)
```

AST · строки 16–16

```
16 Возвращает TVector4<T>(S) - V
```

<a id="sym-959714"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 18 · function

```
TIntVector2<T> UE::Math::operator +(const TIntVector2<T> & V,T S)
```

AST · строки 18–18

```
18 Возвращает V + TIntVector2<T>(S)
```

<a id="sym-959715"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 19 · function

```
TIntVector3<T> UE::Math::operator +(const TIntVector3<T> & V,T S)
```

AST · строки 19–19

```
19 Возвращает V + TIntVector3<T>(S)
```

<a id="sym-959716"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 20 · function

```
TIntVector4<T> UE::Math::operator +(const TIntVector4<T> & V,T S)
```

AST · строки 20–20

```
20 Возвращает V + TIntVector4<T>(S)
```

<a id="sym-959717"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 22 · function

```
TIntVector2<T> UE::Math::operator -(const TIntVector2<T> & V,T S)
```

AST · строки 22–22

```
22 Возвращает V - TIntVector2<T>(S)
```

<a id="sym-959718"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 23 · function

```
TIntVector3<T> UE::Math::operator -(const TIntVector3<T> & V,T S)
```

AST · строки 23–23

```
23 Возвращает V - TIntVector3<T>(S)
```

<a id="sym-959719"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 24 · function

```
TIntVector4<T> UE::Math::operator -(const TIntVector4<T> & V,T S)
```

AST · строки 24–24

```
24 Возвращает V - TIntVector4<T>(S)
```

<a id="sym-959720"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 26 · function

```
TIntVector2<T> UE::Math::operator +(T S,const TIntVector2<T> & V)
```

AST · строки 26–26

```
26 Возвращает TIntVector2<T>(S) + V
```

<a id="sym-959721"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 27 · function

```
TIntVector3<T> UE::Math::operator +(T S,const TIntVector3<T> & V)
```

AST · строки 27–27

```
27 Возвращает TIntVector3<T>(S) + V
```

<a id="sym-959722"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 28 · function

```
TIntVector4<T> UE::Math::operator +(T S,const TIntVector4<T> & V)
```

AST · строки 28–28

```
28 Возвращает TIntVector4<T>(S) + V
```

<a id="sym-959723"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 30 · function

```
TIntVector2<T> UE::Math::operator -(T S,const TIntVector2<T> & V)
```

AST · строки 30–30

```
30 Возвращает TIntVector2<T>(S) - V
```

<a id="sym-959724"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 31 · function

```
TIntVector3<T> UE::Math::operator -(T S,const TIntVector3<T> & V)
```

AST · строки 31–31

```
31 Возвращает TIntVector3<T>(S) - V
```

<a id="sym-959725"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 32 · function

```
TIntVector4<T> UE::Math::operator -(T S,const TIntVector4<T> & V)
```

AST · строки 32–32

```
32 Возвращает TIntVector4<T>(S) - V
```

<a id="sym-959726"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 34 · function

```
TIntVector2<T> UE::Math::operator *(T S,const TIntVector2<T> & V)
```

AST · строки 34–34

```
34 Возвращает TIntVector2<T>(S) * V
```

<a id="sym-959727"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 35 · function

```
TIntVector3<T> UE::Math::operator *(T S,const TIntVector3<T> & V)
```

AST · строки 35–35

```
35 Возвращает TIntVector3<T>(S) * V
```

<a id="sym-959728"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 36 · function

```
TIntVector4<T> UE::Math::operator *(T S,const TIntVector4<T> & V)
```

AST · строки 36–36

```
36 Возвращает TIntVector4<T>(S) * V
```

<a id="sym-959729"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 38 · function

```
FVector2f UE::Math::operator +(const TIntVector2<T> & V,float S)
```

AST · строки 38–38

```
38 Возвращает FVector2f(V) + S
```

<a id="sym-959730"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 39 · function

```
FVector3f UE::Math::operator +(const TIntVector3<T> & V,float S)
```

AST · строки 39–39

```
39 Возвращает FVector3f(V) + S
```

<a id="sym-959731"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 40 · function

```
FVector4f UE::Math::operator +(const TIntVector4<T> & V,float S)
```

AST · строки 40–40

```
40 Возвращает FVector4f(V) + S
```

<a id="sym-959732"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 42 · function

```
FVector2f UE::Math::operator -(const TIntVector2<T> & V,float S)
```

AST · строки 42–42

```
42 Возвращает FVector2f(V) - S
```

<a id="sym-959733"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 43 · function

```
FVector3f UE::Math::operator -(const TIntVector3<T> & V,float S)
```

AST · строки 43–43

```
43 Возвращает FVector3f(V) - S
```

<a id="sym-959734"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 44 · function

```
FVector4f UE::Math::operator -(const TIntVector4<T> & V,float S)
```

AST · строки 44–44

```
44 Возвращает FVector4f(V) - S
```

<a id="sym-959735"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 46 · function

```
FVector2f UE::Math::operator +(float S,const TIntVector2<T> & V)
```

AST · строки 46–46

```
46 Возвращает S + FVector2f(V)
```

<a id="sym-959736"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 47 · function

```
FVector3f UE::Math::operator +(float S,const TIntVector3<T> & V)
```

AST · строки 47–47

```
47 Возвращает S + FVector3f(V)
```

<a id="sym-959737"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 48 · function

```
FVector4f UE::Math::operator +(float S,const TIntVector4<T> & V)
```

AST · строки 48–48

```
48 Возвращает S + FVector4f(V)
```

<a id="sym-959738"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 50 · function

```
FVector2f UE::Math::operator -(float S,const TIntVector2<T> & V)
```

AST · строки 50–50

```
50 Возвращает S - FVector2f(V)
```

<a id="sym-959739"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 51 · function

```
FVector3f UE::Math::operator -(float S,const TIntVector3<T> & V)
```

AST · строки 51–51

```
51 Возвращает S - FVector3f(V)
```

<a id="sym-959740"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 52 · function

```
FVector4f UE::Math::operator -(float S,const TIntVector4<T> & V)
```

AST · строки 52–52

```
52 Возвращает S - FVector4f(V)
```

<a id="sym-959741"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 54 · function

```
FVector2f UE::Math::operator *(const TIntVector2<T> & V,float S)
```

AST · строки 54–54

```
54 Возвращает FVector2f(V) * S
```

<a id="sym-959742"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 55 · function

```
FVector3f UE::Math::operator *(const TIntVector3<T> & V,float S)
```

AST · строки 55–55

```
55 Возвращает FVector3f(V) * S
```

<a id="sym-959743"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 56 · function

```
FVector4f UE::Math::operator *(const TIntVector4<T> & V,float S)
```

AST · строки 56–56

```
56 Возвращает FVector4f(V) * S
```

<a id="sym-959744"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 58 · function

```
FVector2f UE::Math::operator *(float S,const TIntVector2<T> & V)
```

AST · строки 58–58

```
58 Возвращает S * FVector2f(V)
```

<a id="sym-959745"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 59 · function

```
FVector3f UE::Math::operator *(float S,const TIntVector3<T> & V)
```

AST · строки 59–59

```
59 Возвращает S * FVector3f(V)
```

<a id="sym-959746"></a>

## UE::Math::operator *

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 60 · function

```
FVector4f UE::Math::operator *(float S,const TIntVector4<T> & V)
```

AST · строки 60–60

```
60 Возвращает S * FVector4f(V)
```

<a id="sym-959747"></a>

## UE::Math::operator /

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 62 · function

```
FVector2f UE::Math::operator /(float S,const TVector2<T> & V)
```

AST · строки 62–62

```
62 Возвращает TVector2<T>( S / V.X, S / V.Y )
```

<a id="sym-959748"></a>

## UE::Math::operator /

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 63 · function

```
FVector3f UE::Math::operator /(float S,const TVector<T> & V)
```

AST · строки 63–63

```
63 Возвращает TVector <T>( S / V.X, S / V.Y, S / V.Z )
```

<a id="sym-959749"></a>

## UE::Math::operator /

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 64 · function

```
FVector4f UE::Math::operator /(float S,const TVector4<T> & V)
```

AST · строки 64–64

```
64 Возвращает TVector4<T>( S / V.X, S / V.Y, S / V.Z, S / V.W )
```

<a id="sym-959750"></a>

## UE::Math::operator +=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 66 · function

```
TIntVector2<T> & UE::Math::operator +=(TIntVector2<T> & V,T S)
```

Границы Ctags · строки 66–66

```
66 Возвращает V += TIntVector2<T>(S)
```

<a id="sym-959751"></a>

## UE::Math::operator +=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 67 · function

```
TIntVector3<T> & UE::Math::operator +=(TIntVector3<T> & V,T S)
```

Границы Ctags · строки 67–67

```
67 Возвращает V += TIntVector3<T>(S)
```

<a id="sym-959752"></a>

## UE::Math::operator +=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 68 · function

```
TIntVector4<T> & UE::Math::operator +=(TIntVector4<T> & V,T S)
```

Границы Ctags · строки 68–68

```
68 Возвращает V += TIntVector4<T>(S)
```

<a id="sym-959753"></a>

## UE::Math::operator -=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 70 · function

```
TIntVector2<T> & UE::Math::operator -=(TIntVector2<T> & V,T S)
```

Границы Ctags · строки 70–70

```
70 Возвращает V -= TIntVector2<T>(S)
```

<a id="sym-959754"></a>

## UE::Math::operator -=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 71 · function

```
TIntVector3<T> & UE::Math::operator -=(TIntVector3<T> & V,T S)
```

Границы Ctags · строки 71–71

```
71 Возвращает V -= TIntVector3<T>(S)
```

<a id="sym-959755"></a>

## UE::Math::operator -=

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 72 · function

```
TIntVector4<T> & UE::Math::operator -=(TIntVector4<T> & V,T S)
```

Границы Ctags · строки 72–72

```
72 Возвращает V -= TIntVector4<T>(S)
```

<a id="sym-959756"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 74 · function

```
FVector2f UE::Math::operator +(const FVector2f & F,const TIntVector2<T> & I)
```

AST · строки 74–74

```
74 Возвращает F + FVector2f(I)
```

<a id="sym-959757"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 75 · function

```
FVector3f UE::Math::operator +(const FVector3f & F,const TIntVector3<T> & I)
```

AST · строки 75–75

```
75 Возвращает F + FVector3f(I)
```

<a id="sym-959758"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 76 · function

```
FVector4f UE::Math::operator +(const FVector4f & F,const TIntVector4<T> & I)
```

AST · строки 76–76

```
76 Возвращает F + FVector4f(I)
```

<a id="sym-959759"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 78 · function

```
FVector2f UE::Math::operator +(const TIntVector2<T> & I,const FVector2f & F)
```

AST · строки 78–78

```
78 Возвращает FVector2f(I) + F
```

<a id="sym-959760"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 79 · function

```
FVector3f UE::Math::operator +(const TIntVector3<T> & I,const FVector3f & F)
```

AST · строки 79–79

```
79 Возвращает FVector3f(I) + F
```

<a id="sym-959761"></a>

## UE::Math::operator +

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 80 · function

```
FVector4f UE::Math::operator +(const TIntVector4<T> & I,const FVector4f & F)
```

AST · строки 80–80

```
80 Возвращает FVector4f(I) + F
```

<a id="sym-959762"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 82 · function

```
FVector2f UE::Math::operator -(const FVector2f & F,const TIntVector2<T> & I)
```

AST · строки 82–82

```
82 Возвращает F - FVector2f(I)
```

<a id="sym-959763"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 83 · function

```
FVector3f UE::Math::operator -(const FVector3f & F,const TIntVector3<T> & I)
```

AST · строки 83–83

```
83 Возвращает F - FVector3f(I)
```

<a id="sym-959764"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 84 · function

```
FVector4f UE::Math::operator -(const FVector4f & F,const TIntVector4<T> & I)
```

AST · строки 84–84

```
84 Возвращает F - FVector4f(I)
```

<a id="sym-959765"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 86 · function

```
FVector2f UE::Math::operator -(const TIntVector2<T> & I,const FVector2f & F)
```

AST · строки 86–86

```
86 Возвращает FVector2f(I) - F
```

<a id="sym-959766"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 87 · function

```
FVector3f UE::Math::operator -(const TIntVector3<T> & I,const FVector3f & F)
```

AST · строки 87–87

```
87 Возвращает FVector3f(I) - F
```

<a id="sym-959767"></a>

## UE::Math::operator -

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 88 · function

```
FVector4f UE::Math::operator -(const TIntVector4<T> & I,const FVector4f & F)
```

AST · строки 88–88

```
88 Возвращает FVector4f(I) - F
```

<a id="sym-959768"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 90 · function

```
TIntVector2<T> UE::Math::Abs(const TIntVector2<T> & V)
```

AST · строки 90–90

```
90 Возвращает TIntVector2<T>( FMath::Abs( V.X ), FMath::Abs( V.Y ) )
```

<a id="sym-959769"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 91 · function

```
TIntVector3<T> UE::Math::Abs(const TIntVector3<T> & V)
```

AST · строки 91–91

```
91 Возвращает TIntVector3<T>( FMath::Abs( V.X ), FMath::Abs( V.Y ), FMath::Abs( V.Z ) )
```

<a id="sym-959770"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 92 · function

```
TIntVector4<T> UE::Math::Abs(const TIntVector4<T> & V)
```

AST · строки 92–92

```
92 Возвращает TIntVector4<T>( FMath::Abs( V.X ), FMath::Abs( V.Y ), FMath::Abs( V.Z ), FMath::Abs( V.W ) )
```

<a id="sym-959771"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 94 · function

```
TIntVector2<T> UE::Math::Min(const TIntVector2<T> & A,const TIntVector2<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает A.ComponentMin(B)
```

<a id="sym-959772"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 95 · function

```
TIntVector3<T> UE::Math::Min(const TIntVector3<T> & A,const TIntVector3<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает A.ComponentMin(B)
```

<a id="sym-959773"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 96 · function

```
TIntVector4<T> UE::Math::Min(const TIntVector4<T> & A,const TIntVector4<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает A.ComponentMin(B)
```

<a id="sym-959774"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 98 · function

```
TIntVector2<T> UE::Math::Max(const TIntVector2<T> & A,const TIntVector2<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает A.ComponentMax(B)
```

<a id="sym-959775"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 99 · function

```
TIntVector3<T> UE::Math::Max(const TIntVector3<T> & A,const TIntVector3<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает A.ComponentMax(B)
```

<a id="sym-959776"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 100 · function

```
TIntVector4<T> UE::Math::Max(const TIntVector4<T> & A,const TIntVector4<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает A.ComponentMax(B)
```

<a id="sym-959777"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 102 · function

```
TIntVector2<T> UE::Math::Min3(const TIntVector2<T> & A,const TIntVector2<T> & B,const TIntVector2<T> & C)
```

AST · строки 102–102

```
102 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959778"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 103 · function

```
TIntVector3<T> UE::Math::Min3(const TIntVector3<T> & A,const TIntVector3<T> & B,const TIntVector3<T> & C)
```

AST · строки 103–103

```
103 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959779"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 104 · function

```
TIntVector4<T> UE::Math::Min3(const TIntVector4<T> & A,const TIntVector4<T> & B,const TIntVector4<T> & C)
```

AST · строки 104–104

```
104 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959780"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 106 · function

```
TIntVector2<T> UE::Math::Max3(const TIntVector2<T> & A,const TIntVector2<T> & B,const TIntVector2<T> & C)
```

AST · строки 106–106

```
106 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959781"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 107 · function

```
TIntVector3<T> UE::Math::Max3(const TIntVector3<T> & A,const TIntVector3<T> & B,const TIntVector3<T> & C)
```

AST · строки 107–107

```
107 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959782"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 108 · function

```
TIntVector4<T> UE::Math::Max3(const TIntVector4<T> & A,const TIntVector4<T> & B,const TIntVector4<T> & C)
```

AST · строки 108–108

```
108 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959783"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 110 · function

```
TVector2<T> UE::Math::Abs(const TVector2<T> & V)
```

AST · строки 110–110

```
110 Возвращает TVector2<T>( FMath::Abs( V.X ), FMath::Abs( V.Y ) )
```

<a id="sym-959784"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 111 · function

```
TVector<T> UE::Math::Abs(const TVector<T> & V)
```

AST · строки 111–111

```
111 Возвращает TVector <T>( FMath::Abs( V.X ), FMath::Abs( V.Y ), FMath::Abs( V.Z ) )
```

<a id="sym-959785"></a>

## UE::Math::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 112 · function

```
TVector4<T> UE::Math::Abs(const TVector4<T> & V)
```

AST · строки 112–112

```
112 Возвращает TVector4<T>( FMath::Abs( V.X ), FMath::Abs( V.Y ), FMath::Abs( V.Z ), FMath::Abs( V.W ) )
```

<a id="sym-959786"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 114 · function

```
TVector2<T> UE::Math::Min(const TVector2<T> & A,const TVector2<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает A.ComponentMin(B)
```

<a id="sym-959787"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 115 · function

```
TVector<T> UE::Math::Min(const TVector<T> & A,const TVector<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает A.ComponentMin(B)
```

<a id="sym-959788"></a>

## UE::Math::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 116 · function

```
TVector4<T> UE::Math::Min(const TVector4<T> & A,const TVector4<T> & B)
```

Возвращает результат A.ComponentMin с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает A.ComponentMin(B)
```

<a id="sym-959789"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 118 · function

```
TVector2<T> UE::Math::Max(const TVector2<T> & A,const TVector2<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает A.ComponentMax(B)
```

<a id="sym-959790"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 119 · function

```
TVector<T> UE::Math::Max(const TVector<T> & A,const TVector<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает A.ComponentMax(B)
```

<a id="sym-959791"></a>

## UE::Math::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 120 · function

```
TVector4<T> UE::Math::Max(const TVector4<T> & A,const TVector4<T> & B)
```

Возвращает результат A.ComponentMax с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает A.ComponentMax(B)
```

<a id="sym-959792"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 122 · function

```
TVector2<T> UE::Math::Min3(const TVector2<T> & A,const TVector2<T> & B,const TVector2<T> & C)
```

AST · строки 122–122

```
122 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959793"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 123 · function

```
TVector<T> UE::Math::Min3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

AST · строки 123–123

```
123 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959794"></a>

## UE::Math::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 124 · function

```
TVector4<T> UE::Math::Min3(const TVector4<T> & A,const TVector4<T> & B,const TVector4<T> & C)
```

AST · строки 124–124

```
124 Возвращает A.ComponentMin(B).ComponentMin(C)
```

<a id="sym-959795"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 126 · function

```
TVector2<T> UE::Math::Max3(const TVector2<T> & A,const TVector2<T> & B,const TVector2<T> & C)
```

AST · строки 126–126

```
126 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959796"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 127 · function

```
TVector<T> UE::Math::Max3(const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

AST · строки 127–127

```
127 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959797"></a>

## UE::Math::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 128 · function

```
TVector4<T> UE::Math::Max3(const TVector4<T> & A,const TVector4<T> & B,const TVector4<T> & C)
```

AST · строки 128–128

```
128 Возвращает A.ComponentMax(B).ComponentMax(C)
```

<a id="sym-959798"></a>

## UE::Math::Floor

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 130 · function

```
TVector2<T> UE::Math::Floor(const TVector2<T> & V)
```

AST · строки 130–130

```
130 Возвращает TVector2<T>( FMath::FloorToFloat( V.X ), FMath::FloorToFloat( V.Y ) )
```

<a id="sym-959799"></a>

## UE::Math::Floor

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 131 · function

```
TVector<T> UE::Math::Floor(const TVector<T> & V)
```

AST · строки 131–131

```
131 Возвращает TVector <T>( FMath::FloorToFloat( V.X ), FMath::FloorToFloat( V.Y ), FMath::FloorToFloat( V.Z ) )
```

<a id="sym-959800"></a>

## UE::Math::Floor

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 132 · function

```
TVector4<T> UE::Math::Floor(const TVector4<T> & V)
```

AST · строки 132–132

```
132 Возвращает TVector4<T>( FMath::FloorToFloat( V.X ), FMath::FloorToFloat( V.Y ), FMath::FloorToFloat( V.Z ), FMath::FloorToFloat( V.W ) )
```

<a id="sym-959801"></a>

## UE::Math::Ceil

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 134 · function

```
TVector2<T> UE::Math::Ceil(const TVector2<T> & V)
```

AST · строки 134–134

```
134 Возвращает TVector2<T>( FMath::CeilToFloat( V.X ), FMath::CeilToFloat( V.Y ) )
```

<a id="sym-959802"></a>

## UE::Math::Ceil

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 135 · function

```
TVector<T> UE::Math::Ceil(const TVector<T> & V)
```

AST · строки 135–135

```
135 Возвращает TVector <T>( FMath::CeilToFloat( V.X ), FMath::CeilToFloat( V.Y ), FMath::CeilToFloat( V.Z ) )
```

<a id="sym-959803"></a>

## UE::Math::Ceil

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 136 · function

```
TVector4<T> UE::Math::Ceil(const TVector4<T> & V)
```

AST · строки 136–136

```
136 Возвращает TVector4<T>( FMath::CeilToFloat( V.X ), FMath::CeilToFloat( V.Y ), FMath::CeilToFloat( V.Z ), FMath::CeilToFloat( V.W ) )
```

<a id="sym-959804"></a>

## UE::Math::FloorToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 138 · function

```
FIntVector2 UE::Math::FloorToInt(const FVector2f & V)
```

AST · строки 138–138

```
138 Возвращает FIntVector2( FMath::FloorToInt( V.X ), FMath::FloorToInt( V.Y ) )
```

<a id="sym-959805"></a>

## UE::Math::FloorToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 139 · function

```
FIntVector3 UE::Math::FloorToInt(const FVector3f & V)
```

AST · строки 139–139

```
139 Возвращает FIntVector3( FMath::FloorToInt( V.X ), FMath::FloorToInt( V.Y ), FMath::FloorToInt( V.Z ) )
```

<a id="sym-959806"></a>

## UE::Math::FloorToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 140 · function

```
FIntVector4 UE::Math::FloorToInt(const FVector4f & V)
```

AST · строки 140–140

```
140 Возвращает FIntVector4( FMath::FloorToInt( V.X ), FMath::FloorToInt( V.Y ), FMath::FloorToInt( V.Z ), FMath::FloorToInt( V.W ) )
```

<a id="sym-959807"></a>

## UE::Math::RoundToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 142 · function

```
FIntVector2 UE::Math::RoundToInt(const FVector2f & V)
```

AST · строки 142–142

```
142 Возвращает FIntVector2( FMath::RoundToInt( V.X ), FMath::RoundToInt( V.Y ) )
```

<a id="sym-959808"></a>

## UE::Math::RoundToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 143 · function

```
FIntVector3 UE::Math::RoundToInt(const FVector3f & V)
```

AST · строки 143–143

```
143 Возвращает FIntVector3( FMath::RoundToInt( V.X ), FMath::RoundToInt( V.Y ), FMath::RoundToInt( V.Z ) )
```

<a id="sym-959809"></a>

## UE::Math::RoundToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 144 · function

```
FIntVector4 UE::Math::RoundToInt(const FVector4f & V)
```

AST · строки 144–144

```
144 Возвращает FIntVector4( FMath::RoundToInt( V.X ), FMath::RoundToInt( V.Y ), FMath::RoundToInt( V.Z ), FMath::RoundToInt( V.W ) )
```

<a id="sym-959810"></a>

## UE::Math::CeilToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 146 · function

```
FIntVector2 UE::Math::CeilToInt(const FVector2f & V)
```

AST · строки 146–146

```
146 Возвращает FIntVector2( FMath::CeilToInt( V.X ), FMath::CeilToInt( V.Y ) )
```

<a id="sym-959811"></a>

## UE::Math::CeilToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 147 · function

```
FIntVector3 UE::Math::CeilToInt(const FVector3f & V)
```

AST · строки 147–147

```
147 Возвращает FIntVector3( FMath::CeilToInt( V.X ), FMath::CeilToInt( V.Y ), FMath::CeilToInt( V.Z ) )
```

<a id="sym-959812"></a>

## UE::Math::CeilToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 148 · function

```
FIntVector4 UE::Math::CeilToInt(const FVector4f & V)
```

AST · строки 148–148

```
148 Возвращает FIntVector4( FMath::CeilToInt( V.X ), FMath::CeilToInt( V.Y ), FMath::CeilToInt( V.Z ), FMath::CeilToInt( V.W ) )
```

<a id="sym-959813"></a>

## UE::Math::Scalar::Abs

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 153 · function

```
T UE::Math::Scalar::Abs(const T A)
```

Возвращает результат FMath::Abs с аргументами  A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FMath::Abs( A )
```

<a id="sym-959814"></a>

## UE::Math::Scalar::Min

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 154 · function

```
T UE::Math::Scalar::Min(const T A,const T B)
```

Возвращает результат FMath::Min с аргументами  A, B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает FMath::Min( A, B )
```

<a id="sym-959815"></a>

## UE::Math::Scalar::Max

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 155 · function

```
T UE::Math::Scalar::Max(const T A,const T B)
```

Возвращает результат FMath::Max с аргументами  A, B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FMath::Max( A, B )
```

<a id="sym-959816"></a>

## UE::Math::Scalar::Min3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 156 · function

```
T UE::Math::Scalar::Min3(const T A,const T B,const T C)
```

Возвращает результат FMath::Min3 с аргументами  A, B, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FMath::Min3( A, B, C )
```

<a id="sym-959817"></a>

## UE::Math::Scalar::Max3

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 157 · function

```
T UE::Math::Scalar::Max3(const T A,const T B,const T C)
```

Возвращает результат FMath::Max3 с аргументами  A, B, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает FMath::Max3( A, B, C )
```

<a id="sym-959818"></a>

## UE::Math::Scalar::FloorToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 158 · function

```
int32 UE::Math::Scalar::FloorToInt(const T A)
```

Возвращает результат FMath::FloorToInt32 с аргументами  A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает FMath::FloorToInt32( A )
```

<a id="sym-959819"></a>

## UE::Math::Scalar::RoundToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 159 · function

```
int32 UE::Math::Scalar::RoundToInt(const T A)
```

Возвращает результат FMath::RoundToInt32 с аргументами  A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает FMath::RoundToInt32( A )
```

<a id="sym-959820"></a>

## UE::Math::Scalar::CeilToInt

Source/Developer/NaniteUtilities/Public/VectorMathOps.h, строка 160 · function

```
int32 UE::Math::Scalar::CeilToInt(const T A)
```

Возвращает результат FMath::CeilToInt32 с аргументами  A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FMath::CeilToInt32( A )
```

<a id="sym-959821"></a>

## UConsoleInputBoxMenuContext::Init

Source/Developer/OutputLog/Private/OutputLogMenuContext.h, строка 21 · function

```
void UConsoleInputBoxMenuContext::Init(const TSharedRef<SConsoleInputBox> & InConsoleInputBox)
```

Выполняет присваивание WeakConsoleInputBox из InConsoleInputBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в WeakConsoleInputBox значение InConsoleInputBox
```

<a id="sym-959822"></a>

## UConsoleInputBoxMenuContext::GetConsoleInputBox

Source/Developer/OutputLog/Private/OutputLogMenuContext.h, строка 26 · function

```
TSharedPtr<SConsoleInputBox> UConsoleInputBoxMenuContext::GetConsoleInputBox() const
```

Возвращает результат WeakConsoleInputBox.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WeakConsoleInputBox.Pin()
```

<a id="sym-959823"></a>

## UOutputLogMenuContext::Init

Source/Developer/OutputLog/Private/OutputLogMenuContext.h, строка 42 · function

```
void UOutputLogMenuContext::Init(const TSharedRef<SOutputLog> & InOutputLog)
```

Выполняет присваивание WeakOutputLog из InOutputLog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в WeakOutputLog значение InOutputLog
```

<a id="sym-959824"></a>

## UOutputLogMenuContext::GetOutputLog

Source/Developer/OutputLog/Private/OutputLogMenuContext.h, строка 47 · function

```
TSharedPtr<SOutputLog> UOutputLogMenuContext::GetOutputLog() const
```

Возвращает результат WeakOutputLog.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает WeakOutputLog.Pin()
```

<a id="sym-959825"></a>

## IMPLEMENT_MODULE

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FOutputLogModule,OutputLog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-959826"></a>

## OutputLogModule::__anon046f50300102

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 48 · function

```
OutputLogModule::__anon046f50300102(IConsoleVariable* )
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — []
49 Если (bHideConsole)
51   Вызывает FOutputLogModule::Get().CloseDebugConsole()
```

<a id="sym-959827"></a>

## FOutputLogHistory::FOutputLogHistory

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 62 · function

```
FOutputLogHistory::FOutputLogHistory()
```

Передаёт управление GLog->AddOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-959828"></a>

## FOutputLogHistory::~FOutputLogHistory

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 67 · function

```
FOutputLogHistory::~FOutputLogHistory()
```

AST · строки 67–74

```
70 Если (GLog != NULL)
72   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-959829"></a>

## FOutputLogHistory::GetMessages

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 77 · function

```
const TArray<TSharedPtr<FOutputLogMessage>> & FOutputLogHistory::GetMessages() const
```

Границы Ctags · строки 77–80

```
79 Возвращает Messages
```

<a id="sym-959830"></a>

## FOutputLogHistory::Suspend

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 82 · function

```
void FOutputLogHistory::Suspend()
```

Выполняет присваивание bSuspended из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bSuspended значение true
```

<a id="sym-959831"></a>

## FOutputLogHistory::Resume

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 87 · function

```
void FOutputLogHistory::Resume()
```

Выполняет присваивание bSuspended из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в bSuspended значение false
```

<a id="sym-959832"></a>

## FOutputLogHistory::Serialize

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 93 · function

```
void FOutputLogHistory::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 93–100

```
95 Если (!bSuspended)
98   Вызывает SOutputLog::CreateLogMessages(V, Verbosity, Category, Messages)
```

<a id="sym-959833"></a>

## FOutputLogModule::SpawnOutputLogTab

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 111 · function

```
TSharedRef<SDockTab> FOutputLogModule::SpawnOutputLogTab(const FSpawnTabArgs & Args)
```

AST · строки 111–130

```
113 Объявляет — TSharedRef<SOutputLog> NewLog = SNew(SOutputLog, false) .Messages(&OutputLogHistory->GetMessages()) .InitialLogFilterSettings(&GetDefault<UOutputLogSettings>()->OutputLogTabFilter);
117 Записывает в OutputLog значение NewLog
119 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("OutputLog", "TabTitle", "Output Log")) .OnPersistVisualState_Raw(this, &FOutputLogModule::SaveDockedTabSettings) [ MoveTemp(NewLog) ];
127 Записывает в OutputLogTab значение NewTab
129 Возвращает NewTab
```

<a id="sym-959834"></a>

## FOutputLogModule::SaveDockedTabSettings

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 132 · function

```
void FOutputLogModule::SaveDockedTabSettings()
```

AST · строки 132–141

```
134 Если (TSharedPtr<SOutputLog> SharedOutputLog = OutputLog.Pin())
137   Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
138   Вызывает SharedOutputLog->GetOutputLogFilter().ExportSettings(Settings->OutputLogTabFilter)
139   Вызывает Settings->SaveConfig()
```

<a id="sym-959835"></a>

## FOutputLogModule::SpawnDeviceOutputLogTab

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 143 · function

```
TSharedRef<SDockTab> FOutputLogModule::SpawnDeviceOutputLogTab(const FSpawnTabArgs & Args)
```

AST · строки 143–151

```
145 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("OutputLog", "DeviceTabTitle", "Device Output Log")) [ SNew(SDeviceOutputLog) ]
```

<a id="sym-959836"></a>

## FOutputLogModule::StartupModule

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 153 · function

```
void FOutputLogModule::StartupModule()
```

AST · строки 153–190

```
155 Вызывает FOutputLogStyle::Get()
157 Ветка препроцессора — #if WITH_EDITOR
158   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
159   Если (SettingsModule)
161     Вызывает SettingsModule->RegisterSettings("Editor", "General", "Output Log", NSLOCTEXT("OutputLog", "OutputLogSettingsName", "Output Log"), NSLOCTEXT("OutputLog", "OutputLogSettingsDescription", "Set up preferences for the Output Log appearance and workflow."), GetMutableDefault<UOutputLogSettings>() )
168   Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FOutputLogModule::ClearOnPIE)
171 Ветка препроцессора — #if WITH_EDITOR || (IS_PROGRAM && WITH_UNREAL_DEVELOPER_TOOLS)
172   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(OutputLogModule::OutputLogTabName, FOnSpawnTab::CreateRaw(this, &FOutputLogModule::SpawnOutputLogTab)) .SetDisplayName(NSLOCTEXT("OutputLog", "OutputLogTab", "Output Log")) .SetTooltipText(NSLOCTEXT("OutputLog", "OutputLogTooltipText", "Open the Output Log tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsLogCategory()) .SetIcon(FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "Log.TabIcon"))
178   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(OutputLogModule::DeviceOutputLogTabName, FOnSpawnTab::CreateRaw(this, &FOutputLogModule::SpawnDeviceOutputLogTab)) .SetDisplayName(NSLOCTEXT("OutputLog", "DeviceOutputLogTab", "Device Output Log")) .SetTooltipText(NSLOCTEXT("OutputLog", "DeviceOutputLogTooltipText", "Open the Device Output Log tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsLogCategory()) .SetIcon(FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "Log.TabIcon"))
185 Записывает в OutputLogHistory значение MakeShareable(new FOutputLogHistory)
186 Записывает в OutputLogFilterCache значение MakeUnique<FOutputLogFilter>()
187 Записывает в ConsoleCommandExecutorPermissionList значение MakeUnique<FNamePermissionList>()
189 Вызывает SOutputLog::RegisterSettingsMenu()
```

<a id="sym-959837"></a>

## FOutputLogModule::ShutdownModule

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 192 · function

```
void FOutputLogModule::ShutdownModule()
```

AST · строки 192–207

```
194 Ветка препроцессора — #if WITH_EDITOR || (IS_PROGRAM && WITH_UNREAL_DEVELOPER_TOOLS)
195   Если (FSlateApplication::IsInitialized())
197     Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(OutputLogModule::OutputLogTabName)
198     Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(OutputLogModule::DeviceOutputLogTabName)
202 Ветка препроцессора — #if WITH_EDITOR
203   Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
205 Вызывает FOutputLogStyle::Shutdown()
206 Вызывает OutputLogHistory.Reset()
```

<a id="sym-959838"></a>

## FOutputLogModule::Get

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 211 · function

```
FOutputLogModule & FOutputLogModule::Get()
```

Границы Ctags · строки 211–214

```
213 Возвращает FModuleManager::Get().LoadModuleChecked<FOutputLogModule>(ModuleName)
```

<a id="sym-959839"></a>

## FOutputLogModule::TryGet

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 216 · function

```
FOutputLogModule * FOutputLogModule::TryGet()
```

AST · строки 216–219

```
218 Возвращает FModuleManager::Get().GetModulePtr<FOutputLogModule>(ModuleName)
```

<a id="sym-959840"></a>

## FOutputLogModule::ShouldHideConsole

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 221 · function

```
bool FOutputLogModule::ShouldHideConsole() const
```

AST · строки 221–224

```
223 Возвращает OutputLogModule::bHideConsole
```

<a id="sym-959841"></a>

## FOutputLogModule::MakeConsoleInputBox

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 226 · function

```
TSharedRef<SWidget> FOutputLogModule::MakeConsoleInputBox(TSharedPtr<SMultiLineEditableTextBox> & OutExposedEditableTextBox,const FSimpleDelegate & OnCloseConsole,const FSimpleDelegate & OnConsoleCommandExecuted) const
```

AST · строки 226–236

```
228 Объявляет — TSharedRef<SConsoleInputBox> NewConsoleInputBox = SNew(SConsoleInputBox) .Visibility(MakeAttributeLambda([](){ return FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible; })) .OnCloseConsole(OnCloseConsole) .OnConsoleCommandExecuted(OnConsoleCommandExecuted);
234 Записывает в OutExposedEditableTextBox значение NewConsoleInputBox->GetEditableTextBox()
235 Возвращает NewConsoleInputBox
```

<a id="sym-959842"></a>

## FOutputLogModule::MakeConsoleInputBox::__anon046f50300202

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 230 · function

```
FOutputLogModule::MakeConsoleInputBox::__anon046f50300202()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-959843"></a>

## FOutputLogModule::MakeConsoleInputBox

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 238 · function

```
UE::OutputLog::FConsoleInputBoxCreationResult FOutputLogModule::MakeConsoleInputBox(const UE::OutputLog::FConsoleInputBoxCreationParams & InCreationParams) const
```

AST · строки 238–256

```
241 Объявляет — TSharedRef<SConsoleInputBox> NewConsoleInputBox = SNew(SConsoleInputBox) .Visibility(MakeAttributeLambda([]() { return FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible; })) .OnCloseConsole(InCreationParams.OnCloseConsole) .OnConsoleCommandExecuted(InCreationParams.OnConsoleCommandExecuted) .OnInterceptConsoleCommand(InCreationParams.OnInterceptConsoleCommand) .OnHistoryOverride(InCreationParams.OnHistoryOverride);
249 Объявляет — const UE::OutputLog::FConsoleInputBoxCreationResult Result { .ConsoleInputBox = NewConsoleInputBox, .ExposedEditableTextBox = NewConsoleInputBox->GetEditableTextBox(), };
255 Возвращает Result
```

<a id="sym-959844"></a>

## FOutputLogModule::MakeConsoleInputBox::__anon046f50300302

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 242 · function

```
FOutputLogModule::MakeConsoleInputBox::__anon046f50300302()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Возвращает FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-959845"></a>

## FOutputLogModule::MakeOutputLogDrawerWidget

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 258 · function

```
TSharedRef<SWidget> FOutputLogModule::MakeOutputLogDrawerWidget(const FSimpleDelegate & OnCloseConsole)
```

AST · строки 258–281

```
260 Объявляет — TSharedPtr<SOutputLog> OutputLogDrawerPinned = OutputLogDrawer.Pin();
262 Если (!OutputLogDrawerPinned.IsValid())
264   Записывает в OutputLogDrawerPinned значение SNew(SOutputLog, true) .OnCloseConsole(OnCloseConsole) .OnClearLog_Lambda([] { if (FOutputLogModule* OutputLogModule = FOutputLogModule::TryGet()) { OutputLogModule->OnOutputLogDrawerCleared.Broadcast(); } }) .Messages(&OutputLogHistory->GetMessages()) .InitialLogFilter(OutputLogFilterCache.Get())
277   Записывает в OutputLogDrawer значение OutputLogDrawerPinned
280 Возвращает OutputLogDrawerPinned.ToSharedRef()
```

<a id="sym-959846"></a>

## FOutputLogModule::MakeOutputLogDrawerWidget::__anon046f50300402

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 268 · function

```
FOutputLogModule::MakeOutputLogDrawerWidget::__anon046f50300402
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — []
269 Если (FOutputLogModule* OutputLogModule = FOutputLogModule::TryGet())
271   Вызывает OutputLogModule->OnOutputLogDrawerCleared.Broadcast()
```

<a id="sym-959847"></a>

## FOutputLogModule::MakeOutputLogWidget

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 283 · function

```
TSharedRef<SWidget> FOutputLogModule::MakeOutputLogWidget(const FOutputLogCreationParams & Params)
```

AST · строки 283–293

```
285 Возвращает SNew(SOutputLog, Params.bCreateDockInLayoutButton) .OnCloseConsole(Params.OnCloseConsole) .Messages(&OutputLogHistory->GetMessages()) .SettingsMenuFlags(Params.SettingsMenuCreationFlags) .DefaultCategorySelection(Params.DefaultCategorySelection) .AllowInitialLogCategory(Params.AllowAsInitialLogCategory) .EnableLoggingLimitMenu(Params.LoggingLimit.IsSet()) .LoggingLineLimit(Params.LoggingLimit)
```

<a id="sym-959848"></a>

## FOutputLogModule::SuspendGlobalLog

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 295 · function

```
void FOutputLogModule::SuspendGlobalLog()
```

AST · строки 295–299

```
297 Вызывает check(OutputLogHistory)
298 Вызывает OutputLogHistory->Suspend()
```

<a id="sym-959849"></a>

## FOutputLogModule::ResumeGlobalLog

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 302 · function

```
void FOutputLogModule::ResumeGlobalLog()
```

AST · строки 302–306

```
304 Вызывает check(OutputLogHistory)
305 Вызывает OutputLogHistory->Resume()
```

<a id="sym-959850"></a>

## FOutputLogModule::ToggleDebugConsoleForWindow

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 308 · function

```
void FOutputLogModule::ToggleDebugConsoleForWindow(const TSharedRef<SWindow> & Window,const EDebugConsoleStyle::Type InStyle,const FDebugConsoleDelegates & DebugConsoleDelegates)
```

AST · строки 308–369

```
310 Если (ShouldHideConsole())
312   Завершает вызов без значения
315 Объявляет — bool bShouldOpen = true;
317 Объявляет — TSharedPtr< SWidget > PinnedDebugConsole(DebugConsole.Pin());
318 Если (PinnedDebugConsole.IsValid())
321   Записывает в bShouldOpen значение false
322   Объявляет — TSharedPtr< SWindow > WindowForExistingConsole = FSlateApplication::Get().FindWidgetWindow(PinnedDebugConsole.ToSharedRef());
323   Если (WindowForExistingConsole.IsValid())
325     Если (PreviousKeyboardFocusedWidget.IsValid())
327       Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousKeyboardFocusedWidget.Pin())
328       Вызывает PreviousKeyboardFocusedWidget.Reset()
331     Вызывает WindowForExistingConsole->RemoveOverlaySlot(PinnedDebugConsole.ToSharedRef())
332     Вызывает DebugConsole.Reset()
335   Если (WindowForExistingConsole != Window)
338     Записывает в bShouldOpen значение true
342 Объявляет — TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab();
343 Если (ActiveTab.IsValid() && ActiveTab == OutputLogTab)
345   Вызывает FGlobalTabmanager::Get()->DrawAttention(ActiveTab.ToSharedRef())
346   Записывает в bShouldOpen значение false
349 Если (bShouldOpen)
351   Объявляет — const EDebugConsoleStyle::Type DebugConsoleStyle = InStyle;
352   Объявляет — TSharedRef< SDebugConsole > DebugConsoleRef = SNew(SDebugConsole, DebugConsoleStyle, this, &DebugConsoleDelegates);
353   Записывает в DebugConsole значение DebugConsoleRef
355   Объявляет — const int32 MaximumZOrder = MAX_int32;
356   Операция — Window->AddOverlaySlot(MaximumZOrder) .VAlign(VAlign_Bottom) .HAlign(HAlign_Center) .Padding(10.0f) [ DebugConsoleRef ]
364   Записывает в PreviousKeyboardFocusedWidget значение FSlateApplication::Get().GetKeyboardFocusedWidget()
367   Вызывает DebugConsoleRef->SetFocusToEditableText()
```

<a id="sym-959851"></a>

## FOutputLogModule::CloseDebugConsole

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 371 · function

```
void FOutputLogModule::CloseDebugConsole()
```

AST · строки 371–390

```
373 Объявляет — TSharedPtr< SWidget > PinnedDebugConsole(DebugConsole.Pin());
375 Если (PinnedDebugConsole.IsValid())
377   Объявляет — TSharedPtr< SWindow > WindowForExistingConsole = FSlateApplication::Get().FindWidgetWindow(PinnedDebugConsole.ToSharedRef());
378   Если (WindowForExistingConsole.IsValid())
380     Вызывает WindowForExistingConsole->RemoveOverlaySlot(PinnedDebugConsole.ToSharedRef())
381     Вызывает DebugConsole.Reset()
383     Если (TSharedPtr<SWidget> PreviousKeyboardFocusedWidgetPinned = PreviousKeyboardFocusedWidget.Pin())
385       Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousKeyboardFocusedWidgetPinned)
386       Вызывает PreviousKeyboardFocusedWidget.Reset()
```

<a id="sym-959852"></a>

## FOutputLogModule::ClearOnPIE

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 392 · function

```
void FOutputLogModule::ClearOnPIE(const bool bIsSimulating)
```

AST · строки 392–415

```
394 Объявляет — bool bClearOnPIEEnabled = false;
395 Вызывает GConfig->GetBool(TEXT("/Script/OutputLog.OutputLogSettings"), TEXT("bEnableOutputLogClearOnPIE"), bClearOnPIEEnabled, GEditorPerProjectIni)
397 Если (bClearOnPIEEnabled)
399   Если (TSharedPtr<SOutputLog> OutputLogPinned = OutputLog.Pin())
401     Если (OutputLogPinned->CanClearLog())
403       Вызывает OutputLogPinned->OnClearLog()
407   Если (TSharedPtr<SOutputLog> OutputLogPinned = OutputLogDrawer.Pin())
409     Если (OutputLogPinned->CanClearLog())
411       Вызывает OutputLogPinned->OnClearLog()
```

<a id="sym-959853"></a>

## FOutputLogModule::FocusOutputLogConsoleBox

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 417 · function

```
void FOutputLogModule::FocusOutputLogConsoleBox(const TSharedRef<SWidget> OutputLogToFocus)
```

AST · строки 417–427

```
419 Если (OutputLog == OutputLogToFocus)
421   Вызывает OutputLog.Pin()->FocusConsoleCommandBox()
423 Иначе
423   Если (OutputLogDrawer == OutputLogToFocus)
425     Вызывает OutputLogDrawer.Pin()->FocusConsoleCommandBox()
```

<a id="sym-959854"></a>

## FOutputLogModule::GetOutputLog

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 429 · function

```
const TSharedPtr<SWidget> FOutputLogModule::GetOutputLog() const
```

Возвращает результат OutputLog.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает OutputLog.Pin()
```

<a id="sym-959855"></a>

## FOutputLogModule::FocusOutputLog

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 434 · function

```
void FOutputLogModule::FocusOutputLog()
```

AST с фрагментами · строки 434–466

```
437 Если (OutputLog.IsValid())
439   Вызывает OutputLogTab.Pin()->DrawAttention()
441 Ветка препроцессора — #if WITH_EDITOR
443   Объявляет — else if (GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ActiveWindowBehindNotificationHasStatusBar())
445   Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelRegularWindow().ToSharedRef();
448   Если (GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ToggleDebugConsole(ParentWindow, true))
450     Вызывает OutputLogDrawer.Pin()->FocusConsoleCommandBox()
453   Иначе
455     Вызывает OpenOutputLog()
456     Вызывает OutputLogTab.Pin()->DrawAttention()
461 Операция — else { OpenOutputLog()
464 Вызывает OutputLogTab.Pin()->DrawAttention()
```

<a id="sym-959856"></a>

## FOutputLogModule::FocusOutputLogAndScrollToEnd

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 468 · function

```
void FOutputLogModule::FocusOutputLogAndScrollToEnd()
```

AST · строки 468–481

```
470 Вызывает FocusOutputLog()
472 Если (TSharedPtr<SOutputLog> Log = OutputLog.Pin())
474   Вызывает Log->OnConsoleCommandExecuted()
477 Если (TSharedPtr<SOutputLog> Log = OutputLogDrawer.Pin())
479   Вызывает Log->OnConsoleCommandExecuted()
```

<a id="sym-959857"></a>

## FOutputLogModule::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 483 · function

```
void FOutputLogModule::UpdateOutputLogFilter(const TArray<FName> & CategoriesToShow,TOptional<bool> bShowErrors,TOptional<bool> bShowWarnings,TOptional<bool> bShowLogs)
```

AST · строки 483–491

```
485 Объявляет — FOutputFilterParams Params;
486 Записывает в Params.bShowErrors значение bShowErrors
487 Записывает в Params.bShowWarnings значение bShowWarnings
488 Записывает в Params.bShowLogs значение bShowLogs
490 Вызывает UpdateOutputLogFilter(CategoriesToShow, Params)
```

<a id="sym-959858"></a>

## FOutputLogModule::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 493 · function

```
void FOutputLogModule::UpdateOutputLogFilter(const TArray<FName> & CategoriesToShow,const FOutputFilterParams & InParams)
```

AST · строки 493–555

```
495 Если (InParams.bShowErrors.IsSet())
497   Записывает в OutputLogFilterCache->ErrorsFilter значение InParams.bShowErrors.GetValue() ? ELogLevelFilter::Enabled : ELogLevelFilter::None
501 Если (InParams.bShowWarnings.IsSet())
503   Записывает в OutputLogFilterCache->WarningsFilter значение InParams.bShowWarnings.GetValue() ? ELogLevelFilter::Enabled : ELogLevelFilter::None
505 Если (InParams.bShowLogs.IsSet())
507   Записывает в OutputLogFilterCache->MessagesFilter значение InParams.bShowLogs.GetValue() ? ELogLevelFilter::Enabled : ELogLevelFilter::None
509 Если (InParams.IgnoreFilterVerbosities.IsSet())
513   Вызывает OutputLogFilterCache->IgnoreFilterVerbosities.Reset()
514   Перебор — for (ELogVerbosity::Type Verbosity : InParams.IgnoreFilterVerbosities.GetValue())
516     Выбор ветви — switch (Verbosity)
518       Ветка ELogVerbosity::Log
519         Записывает в OutputLogFilterCache->MessagesFilter значение ELogLevelFilter::All
520         Выходит из ближайшего цикла или switch — break;
521       Ветка ELogVerbosity::Warning
522         Записывает в OutputLogFilterCache->WarningsFilter значение ELogLevelFilter::All
523         Выходит из ближайшего цикла или switch — break;
524       Ветка ELogVerbosity::Error
525         Записывает в OutputLogFilterCache->ErrorsFilter значение ELogLevelFilter::All
526         Выходит из ближайшего цикла или switch — break;
527       Ветка default
528         Вызывает OutputLogFilterCache->IgnoreFilterVerbosities.Add(Verbosity)
533 Если (CategoriesToShow.IsEmpty())
535   Вызывает OutputLogFilterCache->SetAllCategoriesEnabled(true)
537 Иначе
539   Вызывает OutputLogFilterCache->SetAllCategoriesEnabled(false)
540   Перебор — for (const FName& CategoryToShow : CategoriesToShow)
542     Вызывает OutputLogFilterCache->SetLogCategoryEnabled(CategoryToShow, true)
546 Если (TSharedPtr<SOutputLog> SharedOutputLog = OutputLog.Pin())
548   Вызывает SharedOutputLog->UpdateOutputLogFilter(*OutputLogFilterCache)
551 Если (TSharedPtr<SOutputLog> SharedOutputLogDrawer = OutputLogDrawer.Pin())
553   Вызывает SharedOutputLogDrawer->UpdateOutputLogFilter(*OutputLogFilterCache)
```

<a id="sym-959859"></a>

## FOutputLogModule::OpenOutputLog

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 557 · function

```
void FOutputLogModule::OpenOutputLog() const
```

AST · строки 557–560

```
559 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(OutputLogModule::OutputLogTabName)
```

<a id="sym-959860"></a>

## FOutputLogModule::ShouldCycleToOutputLogDrawer

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 562 · function

```
bool FOutputLogModule::ShouldCycleToOutputLogDrawer() const
```

AST · строки 562–569

```
564 Ветка препроцессора — #if WITH_EDITOR || (IS_PROGRAM && WITH_UNREAL_DEVELOPER_TOOLS)
565   Возвращает GetDefault<UOutputLogSettings>()->bCycleToOutputLogDrawer
566   Ветка препроцессора — #else
567     Возвращает true
```

<a id="sym-959861"></a>

## FOutputLogModule::GetConsoleCommandExecutorPermissionList

Source/Developer/OutputLog/Private/OutputLogModule.cpp, строка 571 · function

```
const TUniquePtr<FNamePermissionList> & FOutputLogModule::GetConsoleCommandExecutorPermissionList() const
```

Границы Ctags · строки 571–574

```
573 Возвращает ConsoleCommandExecutorPermissionList
```

<a id="sym-959862"></a>

## FOutputLogStyle::Inst

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 14 · prototype

```
TUniquePtr<FOutputLogStyle> FOutputLogStyle::Inst(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-959863"></a>

## FOutputLogStyle::GetStyleSetName

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 16 · function

```
const FName & FOutputLogStyle::GetStyleSetName() const
```

Границы Ctags · строки 16–19

```
18 Возвращает StyleName
```

<a id="sym-959864"></a>

## FOutputLogStyle::Get

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 21 · function

```
const FOutputLogStyle & FOutputLogStyle::Get()
```

Границы Ctags · строки 21–28

```
23 Если (!Inst.IsValid())
25   Записывает в Inst значение TUniquePtr<FOutputLogStyle>(new FOutputLogStyle)
27 Возвращает *(Inst.Get())
```

<a id="sym-959865"></a>

## FOutputLogStyle::Shutdown

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 30 · function

```
void FOutputLogStyle::Shutdown()
```

Передаёт управление Inst.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Inst.Reset()
```

<a id="sym-959866"></a>

## FOutputLogStyle::FOutputLogStyle

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 35 · function

```
FOutputLogStyle::FOutputLogStyle()
```

AST · строки 35–79

```
36 Инициализирует — : FSlateStyleSet(StyleName)
38 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
39 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
41 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
43 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
47 Объявляет — const UOutputLogSettings* Settings = GetDefault<UOutputLogSettings>();
49 Объявляет — const float LogFontSize = Settings ? static_cast<float>(Settings->LogFontSize) : 9.0f;
51 Объявляет — FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
53 Объявляет — const FTextBlockStyle NormalLogText = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Mono", LogFontSize)) .SetColorAndOpacity(FStyleColors::Foreground) .SetSelectedBackgroundColor(FStyleColors::Highlight) .SetHighlightColor(FStyleColors::Black);
59 Вызывает Set("Log.Normal", NormalLogText)
61 Вызывает Set("Log.Command", FTextBlockStyle(NormalLogText) .SetColorAndOpacity(FStyleColors::AccentGreen) )
65 Вызывает Set("Log.Warning", FTextBlockStyle(NormalLogText) .SetColorAndOpacity(FStyleColors::Warning) )
69 Вызывает Set("Log.Error", FTextBlockStyle(NormalLogText) .SetColorAndOpacity(FStyleColors::Error) )
73 Вызывает Set("DebugConsole.Icon", new IMAGE_BRUSH_SVG("Starship/Common/Console", Icon16x16))
74 Вызывает Set("OutputLog.OpenSourceLocation", new IMAGE_BRUSH_SVG("Starship/Common/folder-open", Icon16x16))
75 Вызывает Set("OutputLog.ClearLog", new IMAGE_BRUSH_SVG("Starship/Common/delete-outline", Icon16x16))
78 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-959867"></a>

## FOutputLogStyle::~FOutputLogStyle

Source/Developer/OutputLog/Private/OutputLogStyle.cpp, строка 81 · function

```
FOutputLogStyle::~FOutputLogStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-959868"></a>

## FOutputLogStyle::GetStyleSetName

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 14 · prototype

```
const FName & FOutputLogStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959863)

<a id="sym-959869"></a>

## FOutputLogStyle::Get

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 16 · prototype

```
const FOutputLogStyle & FOutputLogStyle::Get()
```

[Разбор связанной реализации](symbols-0960.md#sym-959864)

<a id="sym-959870"></a>

## FOutputLogStyle::Shutdown

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 17 · prototype

```
void FOutputLogStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0960.md#sym-959865)

<a id="sym-959871"></a>

## FOutputLogStyle::~FOutputLogStyle

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 19 · prototype

```
FOutputLogStyle::~FOutputLogStyle()
```

[Разбор связанной реализации](symbols-0960.md#sym-959867)

<a id="sym-959872"></a>

## FOutputLogStyle::FOutputLogStyle

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 22 · prototype

```
FOutputLogStyle::FOutputLogStyle()
```

[Разбор связанной реализации](symbols-0960.md#sym-959866)

<a id="sym-959873"></a>

## FOutputLogStyle::OnSettingsChanged

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 24 · prototype

```
void FOutputLogStyle::OnSettingsChanged(FName PropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-959874"></a>

## FOutputLogStyle::UpdateLogTextSize

Source/Developer/OutputLog/Private/OutputLogStyle.h, строка 25 · prototype

```
void FOutputLogStyle::UpdateLogTextSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-959875"></a>

## SDebugConsole::Construct

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDebugConsole::Construct(const FArguments & InArgs,const EDebugConsoleStyle::Type InStyle,FOutputLogModule * OutputLogModule,const FDebugConsoleDelegates * DebugConsoleDelegates)
```

AST · строки 21–86

```
23 Записывает в CurrentStyle значение InStyle
25 Объявляет — TSharedPtr<SConsoleInputBox> ConsoleInputBox;
27 Вызывает check( OutputLogModule != NULL )
28 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SVerticalBox ) .Visibility( this, &SDebugConsole::MakeVisibleIfLogIsShown ) +SVerticalBox::Slot() .AutoHeight() .Padding( 10.0f ) [ SNew(SBox) .HeightOverride( 200.0f ) [ SNew( SBorder ) .BorderImage(FOutputLogStyle::Get().GetBrush( "ToolPanel.GroupBorder" ) ) .ColorAndOpacity( this, &SDebugConsole::GetAnimatedColorAndOpacity ) .BorderBackgroundColor( this, &SDebugConsole::GetAnimatedSlateColor ) [ SNew( SSpacer ) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( 10.0f ) [ SNew(SBox) .WidthOverride( 400.0f ) .MaxDesiredHeight( 100.0f ) [ SNew( SBorder ) .VAlign( VAlign_Center ) .Padding( FMargin(3.0f, 3.0f) ) .BorderImage(FOutputLogStyle::Get().GetBrush("Brushes.Panel")) .ColorAndOpacity( this, &SDebugConsole::GetAnimatedColorAndOpacity ) .BorderBackgroundColor( this, &SDebugConsole::GetAnimatedSlateColor ) [ SAssignNew(ConsoleInputBox, SConsoleInputBox) .OnConsoleCommandExecuted(DebugConsoleDelegates->OnConsoleCommandExecuted) .OnCloseConsole(DebugConsoleDelegates->OnCloseConsole) ] ] ] ]
78 Записывает в EditableTextBox значение ConsoleInputBox->GetEditableTextBox()
81 Записывает в AnimCurveSequence значение FCurveSequence()
82 Записывает в AnimCurve значение AnimCurveSequence.AddCurve( 0.0f, DebugConsoleDefs::IntroAnimationDuration, ECurveEaseFunction::QuadOut )
83 Записывает в FlashCurve значение AnimCurveSequence.AddCurve( DebugConsoleDefs::IntroAnimationDuration, .15f, ECurveEaseFunction::QuadInOut )
85 Вызывает AnimCurveSequence.Play(this->AsShared())
```

<a id="sym-959876"></a>

## SDebugConsole::SDebugConsole

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 89 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SDebugConsole::SDebugConsole()
```

AST · строки 89–92

```
90 Инициализирует — : CurrentStyle( EDebugConsoleStyle::Compact )
91 Пустое тело функции.
```

<a id="sym-959877"></a>

## SDebugConsole::SetFocusToEditableText

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 95 · function

```
void SDebugConsole::SetFocusToEditableText()
```

AST · строки 95–98

```
97 Вызывает FSlateApplication::Get().SetKeyboardFocus( EditableTextBox.ToSharedRef(), EFocusCause::SetDirectly )
```

<a id="sym-959878"></a>

## SDebugConsole::MakeVisibleIfLogIsShown

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 100 · function

```
EVisibility SDebugConsole::MakeVisibleIfLogIsShown() const
```

AST · строки 100–103

```
102 Возвращает CurrentStyle == EDebugConsoleStyle::WithLog ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-959879"></a>

## SDebugConsole::GetAnimatedColorAndOpacity

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 106 · function

```
FLinearColor SDebugConsole::GetAnimatedColorAndOpacity() const
```

AST · строки 106–109

```
108 Возвращает FLinearColor( 1.0f, 1.0f, 1.0f, AnimCurve.GetLerp() )
```

<a id="sym-959880"></a>

## SDebugConsole::GetAnimatedSlateColor

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 112 · function

```
FSlateColor SDebugConsole::GetAnimatedSlateColor() const
```

AST · строки 112–115

```
114 Возвращает FSlateColor( GetAnimatedColorAndOpacity() )
```

<a id="sym-959881"></a>

## SDebugConsole::GetFlashColor

Source/Developer/OutputLog/Private/SDebugConsole.cpp, строка 117 · function

```
FSlateColor SDebugConsole::GetFlashColor() const
```

AST · строки 117–127

```
119 Объявляет — float FlashAlpha = 1.0f - FlashCurve.GetLerp();
121 Если (FlashAlpha == 1.0f)
123   Записывает в FlashAlpha значение 0.0f
126 Возвращает FLinearColor(1,1,1,FlashAlpha)
```

<a id="sym-959882"></a>

## SDebugConsole::SLATE_BEGIN_ARGS

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 23 · function

```
SDebugConsole::SLATE_BEGIN_ARGS(SDebugConsole)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-959883"></a>

## SDebugConsole::SLATE_END_ARGS

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 27 · prototype

```
SDebugConsole::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-959884"></a>

## SDebugConsole::SetFocusToEditableText

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 33 · prototype

```
void SDebugConsole::SetFocusToEditableText()
```

[Разбор связанной реализации](symbols-0960.md#sym-959877)

Комментарий исходника

```
Call to set focus to this debug console's editable text box
```

<a id="sym-959885"></a>

## SDebugConsole::SDebugConsole

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 36 · prototype

```
SDebugConsole::SDebugConsole()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-959886"></a>

## SDebugConsole::MakeVisibleIfLogIsShown

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 41 · prototype

```
EVisibility SDebugConsole::MakeVisibleIfLogIsShown() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959878)

Комментарий исходника

```
Returns EVisibility::Visible if style has log being shown, otherwise VIS_COLLAPSED
```

<a id="sym-959887"></a>

## SDebugConsole::GetAnimatedColorAndOpacity

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 44 · prototype

```
FLinearColor SDebugConsole::GetAnimatedColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959879)

Комментарий исходника

```
Returns a color and opacity value to use based on any current animation
```

<a id="sym-959888"></a>

## SDebugConsole::GetAnimatedSlateColor

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 47 · prototype

```
FSlateColor SDebugConsole::GetAnimatedSlateColor() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959880)

Комментарий исходника

```
Returns a Slate color based on any current animation (same color as GetAnimatedColorAndOpacity)
```

<a id="sym-959889"></a>

## SDebugConsole::GetFlashColor

Source/Developer/OutputLog/Private/SDebugConsole.h, строка 49 · prototype

```
FSlateColor SDebugConsole::GetFlashColor() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959881)

<a id="sym-959890"></a>

## IsSupportedPlatform

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 22 · function

```
bool IsSupportedPlatform(ITargetPlatform * Platform)
```

AST · строки 22–26

```
24 Вызывает check(Platform)
25 Возвращает Platform->SupportsFeature( ETargetPlatformFeatures::DeviceOutputLog )
```

<a id="sym-959891"></a>

## SDeviceOutputLog::Construct

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 30 · function

```
void SDeviceOutputLog::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 30–137

```
32 Ветка препроцессора — #if OUTPUTLOG_HAS_TARGET_PLATFORMS
33   Записывает в bAutoSelectDevice значение InArgs._AutoSelectDevice
36 Записывает в MessagesTextMarshaller значение FOutputLogTextLayoutMarshaller::Create(TArray<TSharedPtr<FOutputLogMessage>>(), &Filter)
38 Записывает в MessagesTextBox значение SNew(SMultiLineEditableTextBox) .Style(FOutputLogStyle::Get(), "Log.TextBox") .ForegroundColor(FLinearColor::Gray) .Marshaller(MessagesTextMarshaller) .IsReadOnly(true) .AlwaysShowScrollbars(true) .OnVScrollBarUserScrolled(this, &SDeviceOutputLog::OnUserScrolled) .ContextMenuExtender(this, &SDeviceOutputLog::ExtendTextBoxMenu)
47 Операция — ChildSlot [ SNew(SVerticalBox) // Output log area +SVerticalBox::Slot() .FillHeight(1) [ MessagesTextBox.ToSharedRef() ] #if OUTPUTLOG_HAS_TARGET_PLATFORMS // The console input box +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(TargetDeviceComboButton, SComboButton) .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SDeviceOutputLog::MakeDeviceComboButtonMenu) .ContentPadding(FMargin(4.0f, 0.0f)) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage).Image(this, &SDeviceOutputLog::GetSelectedTargetDeviceBrush) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FOutputLogStyle::Get().GetFontStyle("NormalFontBold")) .Text(this, &SDeviceOutputLog::GetSelectedTargetDeviceText) ] ] ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SConsoleInputBox) .Visibility(MakeAttributeLambda([]() { return FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible; })) .ConsoleCommandCustomExec(this, &SDeviceOutputLog::ExecuteConsoleCommand) .OnConsoleCommandExecuted(this, &SDeviceOutputLog::OnConsoleCommandExecuted) // Always place suggestions above the input line for the output log widget .SuggestionListPlacement( MenuPlacement_AboveAnchor ) ] ] #endif ]
112 Записывает в bIsUserScrolled значение false
113 Вызывает RequestForceScroll()
115 Ветка препроцессора — #if OUTPUTLOG_HAS_TARGET_PLATFORMS
116   Вызывает ITargetPlatformControls::OnDeviceDiscovered().AddRaw(this, &SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered)
117   Вызывает ITargetPlatformControls::OnDeviceLost().AddRaw(this, &SDeviceOutputLog::HandleTargetPlatformDeviceLost)
120   Перебор — for (ITargetPlatform* Platform : GetTargetPlatformManager()->GetTargetPlatforms())
122     Если (IsSupportedPlatform(Platform))
124       Объявляет — TArray<ITargetDevicePtr> TargetDevices;
125       Вызывает Platform->GetAllDevices(TargetDevices)
127       Перебор — for (const ITargetDevicePtr& Device : TargetDevices)
129         Если (Device.IsValid())
131           Вызывает AddDeviceEntry(Device.ToSharedRef())
```

<a id="sym-959892"></a>

## SDeviceOutputLog::Construct::__anon28914b0d0102

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 102 · function

```
SDeviceOutputLog::Construct::__anon28914b0d0102()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-959893"></a>

## SDeviceOutputLog::~SDeviceOutputLog

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 139 · function

```
SDeviceOutputLog::~SDeviceOutputLog()
```

AST · строки 139–149

```
141 Ветка препроцессора — #if OUTPUTLOG_HAS_TARGET_PLATFORMS
142   Вызывает ITargetPlatformControls::OnDeviceDiscovered().RemoveAll(this)
143   Вызывает ITargetPlatformControls::OnDeviceLost().RemoveAll(this)
147   Вызывает CurrentDeviceOutputPtr.Reset()
```

<a id="sym-959894"></a>

## SDeviceOutputLog::Tick

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 151 · function

```
void SDeviceOutputLog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 151–193

```
153 Ветка препроцессора — #if OUTPUTLOG_HAS_TARGET_PLATFORMS
155   Если (!CurrentDevicePtr.IsValid() && bAutoSelectDevice)
157     Объявляет — int32 DefaultDeviceEntryIdx = DeviceList.IndexOfByPredicate([this](const TSharedPtr<FTargetDeviceEntry>& Other) { ITargetDevicePtr PinnedPtr = Other->DeviceWeakPtr.Pin(); return PinnedPtr->IsDefault(); });
162     Если (DeviceList.IsValidIndex(DefaultDeviceEntryIdx))
164       Объявляет — ITargetDevicePtr PinnedPtr = DeviceList[DefaultDeviceEntryIdx]->DeviceWeakPtr.Pin();
165       Вызывает PinnedPtr->Connect()
166       Вызывает OnDeviceSelectionChanged(DeviceList[DefaultDeviceEntryIdx])
171   Если (CurrentDevicePtr.IsValid() && !CurrentDeviceOutputPtr.IsValid())
173     Объявляет — ITargetDevicePtr PinnedPtr = CurrentDevicePtr->DeviceWeakPtr.Pin();
174     Если (PinnedPtr.IsValid() && PinnedPtr->IsConnected())
177       Записывает в CurrentDeviceOutputPtr значение PinnedPtr->CreateDeviceOutputRouter(this)
182 Объявляет — FScopeLock ScopeLock(&BufferedLinesSynch);
183 Если (BufferedLines.Num() > 0)
185   Перебор — for (const FBufferedLine& Line : BufferedLines)
187     Вызывает MessagesTextMarshaller->AppendPendingMessage(Line.Data.Get(), Line.Verbosity, Line.Category)
189   Вызывает BufferedLines.Empty(32)
192 Вызывает SOutputLog::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-959895"></a>

## SDeviceOutputLog::Tick::__anon28914b0d0202

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 157 · function

```
SDeviceOutputLog::Tick::__anon28914b0d0202(const TSharedPtr<FTargetDeviceEntry>& Other)
```

Лямбда AST · строки 157–160

```
157 Захват лямбды — [this]
158 Объявляет — ITargetDevicePtr PinnedPtr = Other->DeviceWeakPtr.Pin();
159 Возвращает PinnedPtr->IsDefault()
```

<a id="sym-959896"></a>

## SDeviceOutputLog::Serialize

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 195 · function

```
void SDeviceOutputLog::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 195–199

```
197 Объявляет — FScopeLock ScopeLock(&BufferedLinesSynch);
198 Вызывает BufferedLines.Emplace(V, Category, Verbosity)
```

<a id="sym-959897"></a>

## SDeviceOutputLog::CanBeUsedOnAnyThread

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 201 · function

```
bool SDeviceOutputLog::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-959898"></a>

## SDeviceOutputLog::ExecuteConsoleCommand

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 206 · function

```
void SDeviceOutputLog::ExecuteConsoleCommand(const FString & ExecCommand)
```

AST · строки 206–218

```
208 Ветка препроцессора — #if OUTPUTLOG_HAS_TARGET_PLATFORMS
209   Если (CurrentDevicePtr.IsValid())
211     Объявляет — ITargetDevicePtr PinnedPtr = CurrentDevicePtr->DeviceWeakPtr.Pin();
212     Если (PinnedPtr.IsValid())
214       Вызывает PinnedPtr->ExecuteConsoleCommand(ExecCommand)
```

<a id="sym-959899"></a>

## SDeviceOutputLog::HandleTargetPlatformDeviceLost

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 221 · function

```
void SDeviceOutputLog::HandleTargetPlatformDeviceLost(ITargetDeviceRef LostDevice)
```

AST · строки 221–239

```
223 Объявляет — FTargetDeviceId LostDeviceId = LostDevice->GetId();
225 Если (CurrentDevicePtr.IsValid() && CurrentDevicePtr->DeviceId.GetDeviceName() == LostDeviceId.GetDeviceName())
228   Вызывает CurrentDeviceOutputPtr.Reset()
232 Перебор — for (const TSharedPtr<FTargetDeviceEntry>& EntryPtr : DeviceList)
234   Если (EntryPtr->DeviceId.GetDeviceName() == LostDeviceId.GetDeviceName())
236     Записывает в EntryPtr->DeviceWeakPtr значение nullptr
```

<a id="sym-959900"></a>

## SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 241 · function

```
void SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered(ITargetDeviceRef DiscoveredDevice)
```

AST · строки 241–271

```
243 Объявляет — FTargetDeviceId DiscoveredDeviceId = DiscoveredDevice->GetId();
245 Объявляет — int32 ExistingEntryIdx = DeviceList.IndexOfByPredicate([&](const TSharedPtr<FTargetDeviceEntry>& Other) { return (Other->DeviceId.GetDeviceName() == DiscoveredDeviceId.GetDeviceName()); });
249 Если (DeviceList.IsValidIndex(ExistingEntryIdx))
251   Записывает в DeviceList[ExistingEntryIdx]->DeviceWeakPtr значение DiscoveredDevice
252   Если (CurrentDevicePtr == DeviceList[ExistingEntryIdx])
254     Если (!CurrentDeviceOutputPtr.IsValid())
256       Если (CurrentDevicePtr.IsValid())
258         Объявляет — ITargetDevicePtr PinnedPtr = CurrentDevicePtr->DeviceWeakPtr.Pin();
259         Если (PinnedPtr.IsValid() && PinnedPtr->IsConnected())
261           Записывает в CurrentDeviceOutputPtr значение PinnedPtr->CreateDeviceOutputRouter(this)
267 Иначе
269   Вызывает AddDeviceEntry(DiscoveredDevice)
```

<a id="sym-959901"></a>

## SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered::__anon28914b0d0302

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 245 · function

```
SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered::__anon28914b0d0302(const TSharedPtr<FTargetDeviceEntry>& Other)
```

Лямбда AST · строки 245–247

```
245 Захват лямбды — [&]
246 Возвращает (Other->DeviceId.GetDeviceName() == DiscoveredDeviceId.GetDeviceName())
```

<a id="sym-959902"></a>

## SDeviceOutputLog::GetSelectedTargetDevice

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 273 · function

```
ITargetDevicePtr SDeviceOutputLog::GetSelectedTargetDevice() const
```

AST · строки 273–281

```
275 Объявляет — ITargetDevicePtr PinnedPtr = nullptr;
276 Если (CurrentDevicePtr.IsValid())
278   Записывает в PinnedPtr значение CurrentDevicePtr->DeviceWeakPtr.Pin()
280 Возвращает PinnedPtr
```

<a id="sym-959903"></a>

## SDeviceOutputLog::AddDeviceEntry

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 283 · function

```
void SDeviceOutputLog::AddDeviceEntry(ITargetDeviceRef TargetDevice)
```

AST · строки 283–306

```
285 Если (FindDeviceEntry(TargetDevice->GetId()))
287   Завершает вызов без значения
289 Объявляет — const FString DummyIOSDeviceName(FString::Printf(TEXT("All_iOS_On_%s"), FPlatformProcess::ComputerName()));
290 Объявляет — const FString DummyTVOSDeviceName(FString::Printf(TEXT("All_tvOS_On_%s"), FPlatformProcess::ComputerName()));
291 Если (TargetDevice->GetId().GetDeviceName().Equals(DummyIOSDeviceName, ESearchCase::IgnoreCase) || TargetDevice->GetId().GetDeviceName().Equals(DummyTVOSDeviceName, ESearchCase::IgnoreCase))
294   Завершает вызов без значения
296 Объявляет — using namespace PlatformInfo;
297 Объявляет — FName DeviceIconStyleName = TargetDevice->GetPlatformControls().GetPlatformInfo().GetIconStyleName(EPlatformIconSize::Normal);
299 Объявляет — TSharedPtr<FTargetDeviceEntry> DeviceEntry = MakeShareable(new FTargetDeviceEntry());
301 Записывает в DeviceEntry->DeviceId значение TargetDevice->GetId()
302 Записывает в DeviceEntry->DeviceIconBrush значение FOutputLogStyle::Get().GetBrush(DeviceIconStyleName)
303 Записывает в DeviceEntry->DeviceWeakPtr значение TargetDevice
305 Вызывает DeviceList.Add(DeviceEntry)
```

<a id="sym-959904"></a>

## SDeviceOutputLog::FindDeviceEntry

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 308 · function

```
bool SDeviceOutputLog::FindDeviceEntry(FTargetDeviceId InDeviceId)
```

AST · строки 308–319

```
311 Перебор — for (const TSharedPtr<FTargetDeviceEntry>& EntryPtr : DeviceList)
313   Если (EntryPtr->DeviceId.GetDeviceName() == InDeviceId.GetDeviceName())
315     Возвращает true
318 Возвращает false
```

<a id="sym-959905"></a>

## SDeviceOutputLog::OnDeviceSelectionChanged

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 321 · function

```
void SDeviceOutputLog::OnDeviceSelectionChanged(FTargetDeviceEntryPtr DeviceEntry)
```

AST · строки 321–336

```
323 Вызывает CurrentDeviceOutputPtr.Reset()
324 Вызывает OnClearLog()
325 Записывает в CurrentDevicePtr значение DeviceEntry
327 Если (DeviceEntry.IsValid())
329   Объявляет — ITargetDevicePtr PinnedPtr = DeviceEntry->DeviceWeakPtr.Pin();
330   Если (PinnedPtr.IsValid() && PinnedPtr->IsConnected())
332     Записывает в CurrentDeviceOutputPtr значение PinnedPtr->CreateDeviceOutputRouter(this)
334   Вызывает OnSelectedDeviceChangedDelegate.ExecuteIfBound(GetSelectedTargetDevice())
```

<a id="sym-959906"></a>

## SDeviceOutputLog::MakeDeviceComboButtonMenu

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 338 · function

```
TSharedRef<SWidget> SDeviceOutputLog::MakeDeviceComboButtonMenu()
```

AST · строки 338–351

```
340 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
341 Перебор — for (const FTargetDeviceEntryPtr& TargetDeviceEntryPtr : DeviceList)
343   Объявляет — TSharedRef<SWidget> MenuEntryWidget = GenerateWidgetForDeviceComboBox(TargetDeviceEntryPtr);
345   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SDeviceOutputLog::OnDeviceSelectionChanged, TargetDeviceEntryPtr)), MenuEntryWidget )
350 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-959907"></a>

## SDeviceOutputLog::GenerateWidgetForDeviceComboBox

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 353 · function

```
TSharedRef<SWidget> SDeviceOutputLog::GenerateWidgetForDeviceComboBox(const FTargetDeviceEntryPtr & DeviceEntry) const
```

AST · строки 353–378

```
355 Возвращает SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage).Image(GetTargetDeviceBrush(DeviceEntry)) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(this, &SDeviceOutputLog::GetTargetDeviceText, DeviceEntry) ] ]
```

<a id="sym-959908"></a>

## SDeviceOutputLog::GetTargetDeviceBrush

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 380 · function

```
const FSlateBrush * SDeviceOutputLog::GetTargetDeviceBrush(FTargetDeviceEntryPtr DeviceEntry) const
```

AST · строки 380–390

```
382 Если (DeviceEntry.IsValid())
384   Возвращает DeviceEntry->DeviceIconBrush
386 Иначе
388   Возвращает FOutputLogStyle::Get().GetBrush("Launcher.Instance_Unknown")
```

<a id="sym-959909"></a>

## SDeviceOutputLog::GetSelectedTargetDeviceBrush

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 392 · function

```
const FSlateBrush * SDeviceOutputLog::GetSelectedTargetDeviceBrush() const
```

Возвращает результат GetTargetDeviceBrush с аргументами CurrentDevicePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает GetTargetDeviceBrush(CurrentDevicePtr)
```

<a id="sym-959910"></a>

## SDeviceOutputLog::GetTargetDeviceText

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 397 · function

```
FText SDeviceOutputLog::GetTargetDeviceText(FTargetDeviceEntryPtr DeviceEntry) const
```

AST · строки 397–417

```
399 Если (DeviceEntry.IsValid())
401   Объявляет — ITargetDevicePtr PinnedPtr = DeviceEntry->DeviceWeakPtr.Pin();
402   Если (PinnedPtr.IsValid() && PinnedPtr->IsConnected())
404     Объявляет — FString DeviceName = PinnedPtr->GetName();
405     Возвращает FText::FromString(DeviceName)
407   Иначе
409     Объявляет — FString DeviceName = DeviceEntry->DeviceId.GetDeviceName();
410     Возвращает FText::Format(NSLOCTEXT("OutputLog", "TargetDeviceOffline", "{0} (Offline)"), FText::FromString(DeviceName))
413 Иначе
415   Возвращает NSLOCTEXT("OutputLog", "UnknownTargetDevice", "<Unknown device>")
```

<a id="sym-959911"></a>

## SDeviceOutputLog::GetSelectedTargetDeviceText

Source/Developer/OutputLog/Private/SDeviceOutputLog.cpp, строка 419 · function

```
FText SDeviceOutputLog::GetSelectedTargetDeviceText() const
```

Возвращает результат GetTargetDeviceText с аргументами CurrentDevicePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает GetTargetDeviceText(CurrentDevicePtr)
```

<a id="sym-959912"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FSelectedTargetDeviceChangedDelegate,ITargetDevicePtr)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectedTargetDeviceChangedDelegate,ITargetDevicePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-959913"></a>

## SDeviceOutputLog::SLATE_BEGIN_ARGS

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 36 · function

```
SDeviceOutputLog::SLATE_BEGIN_ARGS(SDeviceOutputLog)
```

AST · строки 36–38

```
37 Инициализирует — : _AutoSelectDevice(false)
38 Пустое тело функции.
```

<a id="sym-959914"></a>

## SDeviceOutputLog::SLATE_ARGUMENT

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 39 · prototype

```
SDeviceOutputLog::SLATE_ARGUMENT(bool,AutoSelectDevice)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-959915"></a>

## SDeviceOutputLog::Construct

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 50 · prototype

```
void SDeviceOutputLog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0960.md#sym-959891)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs	Declaration used by the SNew() macro to construct this widget
```

<a id="sym-959916"></a>

## SDeviceOutputLog::OnSelectedDeviceChanged

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 53 · function

```
FSelectedTargetDeviceChangedDelegate & SDeviceOutputLog::OnSelectedDeviceChanged()
```

Границы Ctags · строки 53–53

```
53 Возвращает OnSelectedDeviceChangedDelegate
```

<a id="sym-959917"></a>

## SDeviceOutputLog::GetSelectedTargetDevice

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 54 · prototype

```
ITargetDevicePtr SDeviceOutputLog::GetSelectedTargetDevice() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959902)

<a id="sym-959918"></a>

## SDeviceOutputLog::Tick

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 59 · prototype

```
void SDeviceOutputLog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0960.md#sym-959894)

Комментарий исходника

```
SWidget interface
```

<a id="sym-959919"></a>

## SDeviceOutputLog::Serialize

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 62 · prototype

```
void SDeviceOutputLog::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0960.md#sym-959896)

Комментарий исходника

```
FOutputDevice interface
```

<a id="sym-959920"></a>

## SDeviceOutputLog::CanBeUsedOnAnyThread

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 63 · prototype

```
bool SDeviceOutputLog::CanBeUsedOnAnyThread() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959897)

<a id="sym-959921"></a>

## SDeviceOutputLog::ExecuteConsoleCommand

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 65 · prototype

```
void SDeviceOutputLog::ExecuteConsoleCommand(const FString & ExecCommand)
```

[Разбор связанной реализации](symbols-0960.md#sym-959898)

<a id="sym-959922"></a>

## SDeviceOutputLog::HandleTargetPlatformDeviceLost

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 69 · prototype

```
void SDeviceOutputLog::HandleTargetPlatformDeviceLost(ITargetDeviceRef LostDevice)
```

[Разбор связанной реализации](symbols-0960.md#sym-959899)

Комментарий исходника

```
Callback for lost target devices.
```

<a id="sym-959923"></a>

## SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 71 · prototype

```
void SDeviceOutputLog::HandleTargetPlatformDeviceDiscovered(ITargetDeviceRef DiscoveredDevice)
```

[Разбор связанной реализации](symbols-0960.md#sym-959900)

Комментарий исходника

```
Callback for discovered target devices.
```

<a id="sym-959924"></a>

## SDeviceOutputLog::AddDeviceEntry

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 73 · prototype

```
void SDeviceOutputLog::AddDeviceEntry(ITargetDeviceRef TargetDevice)
```

[Разбор связанной реализации](symbols-0960.md#sym-959903)

<a id="sym-959925"></a>

## SDeviceOutputLog::FindDeviceEntry

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 74 · prototype

```
bool SDeviceOutputLog::FindDeviceEntry(FTargetDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0960.md#sym-959904)

<a id="sym-959926"></a>

## SDeviceOutputLog::OnDeviceSelectionChanged

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 76 · prototype

```
void SDeviceOutputLog::OnDeviceSelectionChanged(FTargetDeviceEntryPtr DeviceEntry)
```

[Разбор связанной реализации](symbols-0960.md#sym-959905)

<a id="sym-959927"></a>

## SDeviceOutputLog::MakeDeviceComboButtonMenu

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 77 · prototype

```
TSharedRef<SWidget> SDeviceOutputLog::MakeDeviceComboButtonMenu()
```

[Разбор связанной реализации](symbols-0960.md#sym-959906)

<a id="sym-959928"></a>

## SDeviceOutputLog::GenerateWidgetForDeviceComboBox

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 78 · prototype

```
TSharedRef<SWidget> SDeviceOutputLog::GenerateWidgetForDeviceComboBox(const FTargetDeviceEntryPtr & DeviceEntry) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959907)

<a id="sym-959929"></a>

## SDeviceOutputLog::GetTargetDeviceText

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 80 · prototype

```
FText SDeviceOutputLog::GetTargetDeviceText(FTargetDeviceEntryPtr DeviceEntry) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959910)

<a id="sym-959930"></a>

## SDeviceOutputLog::GetSelectedTargetDeviceText

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 81 · prototype

```
FText SDeviceOutputLog::GetSelectedTargetDeviceText() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959911)

<a id="sym-959931"></a>

## SDeviceOutputLog::GetTargetDeviceBrush

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 83 · prototype

```
const FSlateBrush * SDeviceOutputLog::GetTargetDeviceBrush(FTargetDeviceEntryPtr DeviceEntry) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959908)

<a id="sym-959932"></a>

## SDeviceOutputLog::GetSelectedTargetDeviceBrush

Source/Developer/OutputLog/Private/SDeviceOutputLog.h, строка 84 · prototype

```
const FSlateBrush * SDeviceOutputLog::GetSelectedTargetDeviceBrush() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959909)

<a id="sym-959933"></a>

## OutputLogUtils::GetAllowedConsoleCommandExecutors

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 53 · function

```
TArray<IConsoleCommandExecutor * > OutputLogUtils::GetAllowedConsoleCommandExecutors()
```

AST · строки 53–74

```
55 Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = IModularFeatures::Get().GetModularFeatureImplementations<IConsoleCommandExecutor>(IConsoleCommandExecutor::ModularFeatureName());
57 Объявляет — const TUniquePtr<FNamePermissionList>& PermissionList = FOutputLogModule::Get().GetConsoleCommandExecutorPermissionList();
58 Если (PermissionList->HasFiltering())
60   Объявляет — TArray<IConsoleCommandExecutor*> FilteredCommandExecutors;
61   Вызывает FilteredCommandExecutors.Reserve(CommandExecutors.Num())
62   Перебор — for (IConsoleCommandExecutor* CommandExecutor : CommandExecutors)
64     Если (PermissionList->PassesFilter(CommandExecutor->GetName()))
66       Вызывает FilteredCommandExecutors.Add(CommandExecutor)
70   Возвращает FilteredCommandExecutors
73 Возвращает CommandExecutors
```

<a id="sym-959934"></a>

## FCategoryLineHighlighter::Create

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 80 · function

```
TSharedRef<FCategoryLineHighlighter> FCategoryLineHighlighter::Create()
```

AST · строки 80–83

```
82 Возвращает MakeShareable(new FCategoryLineHighlighter())
```

<a id="sym-959935"></a>

## FCategoryLineHighlighter::OnPaint

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 85 · function

```
int32 FCategoryLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 85–110

```
87 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
90 Объявляет — FLinearColor SelectionBackgroundColorAndOpacity = DefaultStyle.SelectedBackgroundColor.GetColor(InWidgetStyle);
91 Обновляет SelectionBackgroundColorAndOpacity.A операцией *= с 0.2f
94 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
96 Если (Width > 0.0f)
99   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(Width, FMath::Max(Line.Size.Y, Line.TextHeight))), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), &DefaultStyle.HighlightShape, bParentEnabled /*&& bHasKeyboardFocus*/ ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, SelectionBackgroundColorAndOpacity )
109 Возвращает LayerId
```

<a id="sym-959936"></a>

## FCategoryLineHighlighter::FCategoryLineHighlighter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 113 · function

```
FCategoryLineHighlighter::FCategoryLineHighlighter()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-959937"></a>

## FCategoryBadgeHighlighter::Create

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 122 · function

```
TSharedRef<FCategoryBadgeHighlighter> FCategoryBadgeHighlighter::Create(const FLinearColor & InBadgeColor)
```

AST · строки 122–125

```
124 Возвращает MakeShareable(new FCategoryBadgeHighlighter(InBadgeColor))
```

<a id="sym-959938"></a>

## FCategoryBadgeHighlighter::OnPaint

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 127 · function

```
int32 FCategoryBadgeHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 127–148

```
129 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
132 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
134 Если (Width > 0.0f)
137   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(Width, FMath::Max(Line.Size.Y, Line.TextHeight))), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), &DefaultStyle.HighlightShape, bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, BadgeColor )
147 Возвращает LayerId
```

<a id="sym-959939"></a>

## FCategoryBadgeHighlighter::FCategoryBadgeHighlighter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 153 · function

```
FCategoryBadgeHighlighter::FCategoryBadgeHighlighter(const FLinearColor & InBadgeColor)
```

AST · строки 153–156

```
154 Инициализирует — : BadgeColor(InBadgeColor)
155 Пустое тело функции.
```

<a id="sym-959940"></a>

## FLogFilter_TextFilterExpressionContextOutputLog::FLogFilter_TextFilterExpressionContextOutputLog

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 165 · function

```
FLogFilter_TextFilterExpressionContextOutputLog::FLogFilter_TextFilterExpressionContextOutputLog(const FOutputLogMessage & InMessage)
```

AST · строки 165–165

```
165 Инициализирует — : Message(&InMessage)
165 Пустое тело функции.
```

<a id="sym-959941"></a>

## FLogFilter_TextFilterExpressionContextOutputLog::TestBasicStringExpression

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 168 · function

```
bool FLogFilter_TextFilterExpressionContextOutputLog::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Возвращает результат TextFilterUtils::TestBasicStringExpression с аргументами *Message->Message, InValue, InTextComparisonMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает TextFilterUtils::TestBasicStringExpression(*Message->Message, InValue, InTextComparisonMode)
```

<a id="sym-959942"></a>

## FLogFilter_TextFilterExpressionContextOutputLog::TestComplexExpression

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 174 · function

```
bool FLogFilter_TextFilterExpressionContextOutputLog::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–174

```
174 Возвращает false
```

<a id="sym-959943"></a>

## SConsoleInputBox::SConsoleInputBox

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 181 · function

```
SConsoleInputBox::SConsoleInputBox()
```

AST · строки 181–185

```
182 Инициализирует — : bIgnoreUIUpdate(false) , bHasTicked(false)
184 Пустое тело функции.
```

<a id="sym-959944"></a>

## SConsoleInputBox::Construct

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 188 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SConsoleInputBox::Construct(const FArguments & InArgs)
```

AST · строки 188–297

```
190 Записывает в OnConsoleCommandExecuted значение InArgs._OnConsoleCommandExecuted
191 Записывает в ConsoleCommandCustomExec значение InArgs._ConsoleCommandCustomExec
192 Записывает в InterceptConsoleCommand значение InArgs._OnInterceptConsoleCommand
193 Записывает в HistoryOverride значение InArgs._OnHistoryOverride
194 Записывает в OnCloseConsole значение InArgs._OnCloseConsole
196 Если (!ConsoleCommandCustomExec.IsBound())
198   Объявляет — FString PreferredCommandExecutorStr;
199   Если (GConfig->GetString(TEXT("OutputLog"), TEXT("PreferredCommandExecutor"), PreferredCommandExecutorStr, GEditorPerProjectIni))
201     Записывает в PreferredCommandExecutorName значение *PreferredCommandExecutorStr
205 Вызывает SyncActiveCommandExecutor()
207 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddSP(this, &SConsoleInputBox::OnCommandExecutorRegistered)
208 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddSP(this, &SConsoleInputBox::OnCommandExecutorUnregistered)
209 Вызывает FOutputLogModule::Get().GetConsoleCommandExecutorPermissionList()->OnFilterChanged().AddSP(this, &SConsoleInputBox::SyncActiveCommandExecutor)
211 Объявляет — EPopupMethod PopupMethod = GIsEditor ? EPopupMethod::CreateNewWindow : EPopupMethod::UseCurrentWindow;
212 Операция — ChildSlot [ SAssignNew( SuggestionBox, SMenuAnchor ) .Method(PopupMethod) .Placement( InArgs._SuggestionListPlacement ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SComboButton) .IsEnabled(this, &SConsoleInputBox::IsCommandExecutorMenuEnabled) .ComboButtonStyle(FOutputLogStyle::Get(), "SimpleComboButton") .ContentPadding(0.f) .OnGetMenuContent(this, &SConsoleInputBox::GetCommandExecutorMenuContent) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FOutputLogStyle::Get().GetBrush("DebugConsole.Icon")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(STextBlock) .Text(this, &SConsoleInputBox::GetActiveCommandExecutorDisplayName) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .MinDesiredWidth(300.f) .MaxDesiredWidth(600.f) [ SAssignNew(InputText, SMultiLineEditableTextBox) .Font(FOutputLogStyle::Get().GetWidgetStyle<FTextBlockStyle>("Log.Normal").Font) .HintText(this, &SConsoleInputBox::GetActiveCommandExecutorHintText) .AllowMultiLine(this, &SConsoleInputBox::GetActiveCommandExecutorAllowMultiLine) .OnTextCommitted(this, &SConsoleInputBox::OnTextCommitted) .OnTextChanged(this, &SConsoleInputBox::OnTextChanged) .OnKeyCharHandler(this, &SConsoleInputBox::OnKeyCharHandler) .OnKeyDownHandler(this, &SConsoleInputBox::OnKeyDownHandler) .OnIsTypedCharValid(FOnIsTypedCharValid::CreateLambda([](const TCHAR InCh) { return true; })) // allow tabs to be typed into the field .ClearKeyboardFocusOnCommit(false) .ModiferKeyForNewLine(EModifierKey::Shift) .ToolTipText(this, &SConsoleInputBox::GetInputHelpText) ] ] ] .MenuContent ( SNew(SBorder) .BorderImage(FOutputLogStyle::Get().GetBrush("Menu.Background")) .Padding( FMargin(2) ) [ SNew(SBox) .HeightOverride(250.f) // avoids flickering, ideally this would be adaptive to the content without flickering .MinDesiredWidth(300.f) .MaxDesiredWidth(this, &SConsoleInputBox::GetSelectionListMaxWidth) [ SAssignNew(SuggestionListView, SListView< TSharedPtr<FConsoleSuggestion> >) .ListItemsSource(&Suggestions.SuggestionsList) .SelectionMode( ESelectionMode::Single ) // Ideally the mouse over would not highlight while keyboard controls the UI .OnGenerateRow(this, &SConsoleInputBox::MakeSuggestionListItemWidget) .OnSelectionChanged(this, &SConsoleInputBox::SuggestionSelectionChanged) ] ] ) ]
295 Вызывает InputText->EnableToolTipForceField(true)
296 Вызывает SuggestionListView->EnableToolTipForceField(true)
```

<a id="sym-959945"></a>

## SConsoleInputBox::Construct::__anon9e30401d0102

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 266 · function

```
SConsoleInputBox::Construct::__anon9e30401d0102(const TCHAR InCh)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает true
```

<a id="sym-959946"></a>

## SConsoleInputBox::Tick

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 300 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SConsoleInputBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 300–312

```
302 Записывает в bHasTicked значение true
304 Если (!GIntraFrameDebuggingGameThread && !IsEnabled())
306   Вызывает SetEnabled(true)
308 Иначе
308   Если (GIntraFrameDebuggingGameThread && IsEnabled())
310     Вызывает SetEnabled(false)
```

<a id="sym-959947"></a>

## SConsoleInputBox::SuggestionSelectionChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 315 · function

```
void SConsoleInputBox::SuggestionSelectionChanged(TSharedPtr<FConsoleSuggestion> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 315–345

```
317 Если (bIgnoreUIUpdate)
319   Завершает вызов без значения
322 Записывает в Suggestions.SelectedSuggestion значение Suggestions.SuggestionsList.IndexOfByPredicate([&NewValue](const TSharedPtr<FConsoleSuggestion>& InSuggestion) { return InSuggestion == NewValue; })
327 Вызывает MarkActiveSuggestion()
331 Если ( SelectInfo == ESelectInfo::OnMouseClick )
333   Вызывает SuggestionBox->SetIsOpen( false )
338   Вызывает InputText->GoTo(ETextLocation::EndOfDocument)
```

<a id="sym-959948"></a>

## SConsoleInputBox::SuggestionSelectionChanged::__anon9e30401d0202

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 323 · function

```
SConsoleInputBox::SuggestionSelectionChanged::__anon9e30401d0202(const TSharedPtr<FConsoleSuggestion>& InSuggestion)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&NewValue]
324 Возвращает InSuggestion == NewValue
```

<a id="sym-959949"></a>

## SConsoleInputBox::GetSelectionListMaxWidth

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 347 · function

```
FOptionalSize SConsoleInputBox::GetSelectionListMaxWidth() const
```

AST · строки 347–353

```
350 Объявляет — const FSlateRect WidgetRect(GetCachedGeometry().GetAbsolutePosition(), GetCachedGeometry().GetAbsolutePosition() + GetCachedGeometry().GetAbsoluteSize());
351 Объявляет — const FSlateRect WidgetWorkArea = FSlateApplication::Get().GetWorkArea(WidgetRect);
352 Возвращает FMath::Max(300.0f, WidgetWorkArea.GetSize().X - 12.0f)
```

<a id="sym-959950"></a>

## SConsoleInputBox::MakeSuggestionListItemWidget

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 355 · function

```
TSharedRef<ITableRow> SConsoleInputBox::MakeSuggestionListItemWidget(TSharedPtr<FConsoleSuggestion> Suggestion,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 355–374

```
357 Вызывает check(Suggestion.IsValid())
359 Объявляет — FString SanitizedText = Suggestion->Name;
360 Вызывает SanitizedText.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
361 Вызывает SanitizedText.ReplaceInline(TEXT("\r"), TEXT(" "), ESearchCase::CaseSensitive)
362 Вызывает SanitizedText.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive)
364 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(SanitizedText)) .TextStyle(FOutputLogStyle::Get(), "Log.Normal") .HighlightText(Suggestions.SuggestionsHighlight) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(FText::FromString(Suggestion->Help)) ]
```

<a id="sym-959951"></a>

## SConsoleInputBox::OnTextChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 376 · function

```
void SConsoleInputBox::OnTextChanged(const FText & InText)
```

AST · строки 376–432

```
378 Если (bIgnoreUIUpdate)
380   Завершает вызов без значения
383 Объявляет — const FString& InputTextStr = InputText->GetText().ToString();
384 Если (!InputTextStr.IsEmpty())
386   Объявляет — TArray<FConsoleSuggestion> AutoCompleteList;
388   Если (ActiveCommandExecutor)
390     Вызывает ActiveCommandExecutor->GetSuggestedCompletions(*InputTextStr, AutoCompleteList)
392   Иначе
394     Объявляет — auto OnConsoleVariable = [&AutoCompleteList](const TCHAR *Name, IConsoleObject* CVar) { if (CVar->IsEnabled()) { AutoCompleteList.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString())); } };
402     Вызывает IConsoleManager::Get().ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), *InputTextStr)
405   Вызывает AutoCompleteList.Sort([InputTextStr](const FConsoleSuggestion& A, const FConsoleSuggestion& B) { if (A.Name.StartsWith(InputTextStr)) { if (!B.Name.StartsWith(InputTextStr)) { return true; } } else { if (B.Name.StartsWith(InputTextStr)) { return false; } } return A.Name < B.Name; })
426   Вызывает SetSuggestions(AutoCompleteList, FText::FromString(InputTextStr))
428 Иначе
430   Вызывает ClearSuggestions()
```

<a id="sym-959952"></a>

## SConsoleInputBox::OnTextChanged::__anon9e30401d0302

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 395 · function

```
SConsoleInputBox::OnTextChanged::__anon9e30401d0302(const TCHAR *Name, IConsoleObject* CVar)
```

Лямбда AST · строки 395–400

```
394 Захват лямбды — [&AutoCompleteList]
396 Если (CVar->IsEnabled())
398   Вызывает AutoCompleteList.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString()))
```

<a id="sym-959953"></a>

## SConsoleInputBox::OnTextChanged::__anon9e30401d0402

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 406 · function

```
SConsoleInputBox::OnTextChanged::__anon9e30401d0402(const FConsoleSuggestion& A, const FConsoleSuggestion& B)
```

Лямбда AST · строки 406–423

```
405 Захват лямбды — [InputTextStr]
407 Если (A.Name.StartsWith(InputTextStr))
409   Если (!B.Name.StartsWith(InputTextStr))
411     Возвращает true
414 Иначе
416   Если (B.Name.StartsWith(InputTextStr))
418     Возвращает false
422 Возвращает A.Name < B.Name
```

<a id="sym-959954"></a>

## SConsoleInputBox::OnTextCommitted

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 434 · function

```
void SConsoleInputBox::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 434–482

```
436 Если (CommitInfo == ETextCommit::OnEnter)
438   Если (!InText.IsEmpty())
443     Объявляет — const FString ExecString = InText.ToString();
445     Объявляет — bool bWasIntercepted = false;
446     Если (InterceptConsoleCommand.IsBound())
449       Объявляет — const FName ExecutorName = ActiveCommandExecutor ? ActiveCommandExecutor->GetName() : NAME_None;
451       Записывает в bWasIntercepted значение InterceptConsoleCommand.Execute(ExecutorName, ExecString)
455     Записывает в bIgnoreUIUpdate значение true
456     Вызывает InputText->SetText(FText::GetEmpty())
457     Вызывает ClearSuggestions()
458     Записывает в bIgnoreUIUpdate значение false
461     Если (!bWasIntercepted)
464       Если (ConsoleCommandCustomExec.IsBound())
466         Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT(""), *ExecString)
467         Вызывает ConsoleCommandCustomExec.Execute(ExecString)
469       Иначе
469         Если (ActiveCommandExecutor)
471           Вызывает ActiveCommandExecutor->Exec(*ExecString)
475   Иначе
477     Вызывает ClearSuggestions()
480   Вызывает OnConsoleCommandExecuted.ExecuteIfBound()
```

<a id="sym-959955"></a>

## SConsoleInputBox::OnPreviewKeyDown

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 484 · function

```
FReply SConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 484–575

```
486 Если (SuggestionBox->IsOpen())
488   Если (KeyEvent.GetKey() == EKeys::Up || KeyEvent.GetKey() == EKeys::Down)
490     Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.GetKey() == EKeys::Up ? -1 : +1)
491     Вызывает MarkActiveSuggestion()
493     Возвращает FReply::Handled()
495   Иначе
495     Если (KeyEvent.GetKey() == EKeys::Tab)
497       Если (Suggestions.HasSuggestions())
499         Если (Suggestions.HasSelectedSuggestion())
501           Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.IsShiftDown() ? -1 : +1)
503         Иначе
505           Записывает в Suggestions.SelectedSuggestion значение 0
507         Вызывает MarkActiveSuggestion()
510       Записывает в bConsumeTab значение true
511       Возвращает FReply::Handled()
513     Иначе
513       Если (KeyEvent.GetKey() == EKeys::Escape)
515         Вызывает SuggestionBox->SetIsOpen(false)
516         Возвращает FReply::Handled()
519 Иначе
521   Объявляет — const FInputChord KeyEventAsInputChord = FInputChord(KeyEvent.GetKey(), EModifierKey::FromBools(KeyEvent.IsControlDown(), KeyEvent.IsAltDown(), KeyEvent.IsShiftDown(), KeyEvent.IsCommandDown()));
523   Если (KeyEvent.GetKey() == EKeys::Up)
526     Объявляет — const bool bIsMultiLine = GetActiveCommandExecutorAllowMultiLine();
527     Объявляет — const bool bShowHistory = InputText->GetText().IsEmpty() || KeyEvent.IsControlDown();
528     Если (bShowHistory)
531       Объявляет — TArray<FConsoleSuggestion> History = GenerateSuggestions();
534       Вызывает SetSuggestions(History, FText::GetEmpty())
536       Если (Suggestions.HasSuggestions())
538         Вызывает Suggestions.StepSelectedSuggestion(-1)
539         Вызывает MarkActiveSuggestion()
544     Если (!bIsMultiLine || bShowHistory)
546       Возвращает FReply::Handled()
549   Иначе
549     Если (KeyEvent.GetKey() == EKeys::Escape)
551       Если (InputText->GetText().IsEmpty())
553         Вызывает OnCloseConsole.ExecuteIfBound()
555       Иначе
558         Записывает в bIgnoreUIUpdate значение true
559         Вызывает InputText->SetText(FText::GetEmpty())
560         Записывает в bIgnoreUIUpdate значение false
562         Вызывает ClearSuggestions()
565       Возвращает FReply::Handled()
567     Иначе
567       Если (ActiveCommandExecutor && ActiveCommandExecutor->GetIterateExecutorHotKey() == KeyEventAsInputChord)
569         Вызывает MakeNextCommandExecutorActive()
570         Возвращает FReply::Handled()
574 Возвращает FReply::Unhandled()
```

<a id="sym-959956"></a>

## SConsoleInputBox::GenerateSuggestions

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 577 · function

```
TArray<FConsoleSuggestion> SConsoleInputBox::GenerateSuggestions() const
```

AST · строки 577–618

```
579 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
580 Объявляет — TArray<FString> HistoryNames;
583 Объявляет — bool bHistoryOverriden = false;
584 Если (HistoryOverride.IsBound())
586   Объявляет — const FName ExecutorName = ActiveCommandExecutor ? ActiveCommandExecutor->GetName() : NAME_None;
587   Записывает в bHistoryOverriden значение HistoryOverride.Execute(ExecutorName, HistoryNames)
591 Если (!bHistoryOverriden)
593   Если (ActiveCommandExecutor)
595     Вызывает ActiveCommandExecutor->GetExecHistory(HistoryNames)
597   Иначе
599     Вызывает ConsoleManager.GetConsoleHistory(TEXT(""), HistoryNames)
603 Объявляет — TArray<FConsoleSuggestion> History;
604 Перебор — for (const FString& Name : HistoryNames)
606   Объявляет — FString HelpString;
608   Объявляет — const TCHAR* NamePtr = *Name;
609   Если (IConsoleObject* CObj = ConsoleManager.FindConsoleObject(*FParse::Token(NamePtr, /*UseEscape = */false), /*bTrackFrequentCalls = */false); CObj && CObj->IsEnabled())
611     Записывает в HelpString значение CObj->GetDetailedHelp().ToString()
614   Вызывает History.Add(FConsoleSuggestion(Name, HelpString))
617 Возвращает History
```

<a id="sym-959957"></a>

## SConsoleInputBox::SetSuggestions

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 620 · function

```
void SConsoleInputBox::SetSuggestions(TArray<FConsoleSuggestion> & Elements,FText Highlight)
```

AST · строки 620–659

```
622 Объявляет — TOptional<FString> SelectionText;
623 Если (Suggestions.HasSelectedSuggestion())
625   Записывает в SelectionText значение Suggestions.GetSelectedSuggestion()->Name
628 Вызывает Suggestions.Reset()
629 Записывает в Suggestions.SuggestionsHighlight значение Highlight
631 Цикл — for(int32 i = 0; i < Elements.Num(); ++i)
633   Вызывает Suggestions.SuggestionsList.Add(MakeShared<FConsoleSuggestion>(Elements[i]))
635   Если (SelectionText.IsSet() && Elements[i].Name == SelectionText.GetValue())
637     Записывает в Suggestions.SelectedSuggestion значение i
640 Вызывает SuggestionListView->RequestListRefresh()
642 Если (Suggestions.HasSuggestions())
645   Вызывает SuggestionBox->SetIsOpen(true, false)
646   Если (Suggestions.HasSelectedSuggestion())
648     Вызывает SuggestionListView->RequestScrollIntoView(Suggestions.GetSelectedSuggestion())
650   Иначе
652     Вызывает SuggestionListView->ScrollToTop()
655 Иначе
657   Вызывает SuggestionBox->SetIsOpen(false)
```

<a id="sym-959958"></a>

## SConsoleInputBox::OnFocusLost

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 661 · function

```
void SConsoleInputBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 661–664

```
662 Пустое тело функции.
```

<a id="sym-959959"></a>

## SConsoleInputBox::MarkActiveSuggestion

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 666 · function

```
void SConsoleInputBox::MarkActiveSuggestion()
```

AST · строки 666–683

```
668 Записывает в bIgnoreUIUpdate значение true
669 Если (Suggestions.HasSelectedSuggestion())
671   Объявляет — TSharedPtr<FConsoleSuggestion> SelectedSuggestion = Suggestions.GetSelectedSuggestion();
673   Вызывает SuggestionListView->SetSelection(SelectedSuggestion)
674   Вызывает SuggestionListView->RequestScrollIntoView(SelectedSuggestion)
676   Вызывает InputText->SetText(FText::FromString(SelectedSuggestion->Name))
678 Иначе
680   Вызывает SuggestionListView->ClearSelection()
682 Записывает в bIgnoreUIUpdate значение false
```

<a id="sym-959960"></a>

## SConsoleInputBox::ClearSuggestions

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 685 · function

```
void SConsoleInputBox::ClearSuggestions()
```

AST · строки 685–689

```
687 Вызывает SuggestionBox->SetIsOpen(false)
688 Вызывает Suggestions.Reset()
```

<a id="sym-959961"></a>

## SConsoleInputBox::OnCommandExecutorRegistered

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 691 · function

```
void SConsoleInputBox::OnCommandExecutorRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 691–697

```
693 Если (Type == IConsoleCommandExecutor::ModularFeatureName())
695   Вызывает SyncActiveCommandExecutor()
```

<a id="sym-959962"></a>

## SConsoleInputBox::OnCommandExecutorUnregistered

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 699 · function

```
void SConsoleInputBox::OnCommandExecutorUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 699–705

```
701 Если (Type == IConsoleCommandExecutor::ModularFeatureName() && ModularFeature == ActiveCommandExecutor)
703   Вызывает SyncActiveCommandExecutor()
```

<a id="sym-959963"></a>

## SConsoleInputBox::SyncActiveCommandExecutor

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 707 · function

```
void SConsoleInputBox::SyncActiveCommandExecutor()
```

AST · строки 707–730

```
709 Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = OutputLogUtils::GetAllowedConsoleCommandExecutors();
710 Вызывает CommandExecutors.Sort([](IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS) { return LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0; })
714 Записывает в ActiveCommandExecutor значение nullptr
716 Если (CommandExecutors.IsValidIndex(0))
718   Записывает в ActiveCommandExecutor значение CommandExecutors[0]
721 Перебор — for (IConsoleCommandExecutor* CommandExecutor : CommandExecutors)
723   Если (CommandExecutor->GetName() == PreferredCommandExecutorName)
725     Записывает в ActiveCommandExecutor значение CommandExecutor
726     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-959964"></a>

## SConsoleInputBox::SyncActiveCommandExecutor::__anon9e30401d0502

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 711 · function

```
SConsoleInputBox::SyncActiveCommandExecutor::__anon9e30401d0502(IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS)
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — []
712 Возвращает LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0
```

<a id="sym-959965"></a>

## SConsoleInputBox::SetActiveCommandExecutor

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 732 · function

```
void SConsoleInputBox::SetActiveCommandExecutor(const FName InExecName)
```

AST · строки 732–737

```
734 Вызывает GConfig->SetString(TEXT("OutputLog"), TEXT("PreferredCommandExecutor"), *InExecName.ToString(), GEditorPerProjectIni)
735 Записывает в PreferredCommandExecutorName значение InExecName
736 Вызывает SyncActiveCommandExecutor()
```

<a id="sym-959966"></a>

## SConsoleInputBox::GetActiveCommandExecutorDisplayName

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 739 · function

```
FText SConsoleInputBox::GetActiveCommandExecutorDisplayName() const
```

AST · строки 739–746

```
741 Если (ActiveCommandExecutor)
743   Возвращает ActiveCommandExecutor->GetDisplayName()
745 Возвращает FText::GetEmpty()
```

<a id="sym-959967"></a>

## SConsoleInputBox::GetActiveCommandExecutorHintText

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 748 · function

```
FText SConsoleInputBox::GetActiveCommandExecutorHintText() const
```

AST · строки 748–755

```
750 Если (ActiveCommandExecutor)
752   Возвращает ActiveCommandExecutor->GetHintText()
754 Возвращает FText::GetEmpty()
```

<a id="sym-959968"></a>

## SConsoleInputBox::GetActiveCommandExecutorAllowMultiLine

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 757 · function

```
bool SConsoleInputBox::GetActiveCommandExecutorAllowMultiLine() const
```

AST · строки 757–764

```
759 Если (ActiveCommandExecutor)
761   Возвращает ActiveCommandExecutor->AllowMultiLine()
763 Возвращает false
```

<a id="sym-959969"></a>

## SConsoleInputBox::GetInputHelpText

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 766 · function

```
FText SConsoleInputBox::GetInputHelpText() const
```

AST · строки 766–780

```
768 Объявляет — const FString& InputTextStr = InputText->GetText().ToString();
769 Если (!InputTextStr.IsEmpty())
772   Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
773   Объявляет — const TCHAR* InputTextStrPtr = *InputTextStr;
774   Если (IConsoleObject* CObj = ConsoleManager.FindConsoleObject(*FParse::Token(InputTextStrPtr, /*UseEscape = */false), /*bTrackFrequentCalls = */false); CObj && CObj->IsEnabled())
776     Возвращает CObj->GetDetailedHelp()
779 Возвращает FText::GetEmpty()
```

<a id="sym-959970"></a>

## SConsoleInputBox::IsCommandExecutorMenuEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 782 · function

```
bool SConsoleInputBox::IsCommandExecutorMenuEnabled() const
```

AST · строки 782–785

```
784 Возвращает !ConsoleCommandCustomExec.IsBound()
```

<a id="sym-959971"></a>

## SConsoleInputBox::MakeNextCommandExecutorActive

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 787 · function

```
void SConsoleInputBox::MakeNextCommandExecutorActive()
```

AST · строки 787–807

```
790 Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = OutputLogUtils::GetAllowedConsoleCommandExecutors();
791 Вызывает CommandExecutors.Sort([](IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS) { return LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0; })
796 Объявляет — int32 CurrentIndex = CommandExecutors.IndexOfByKey(ActiveCommandExecutor);
797 Если (CurrentIndex >= 0)
799   Операция — CurrentIndex++
800   Если (CurrentIndex >= CommandExecutors.Num())
802     Записывает в CurrentIndex значение 0
805   Вызывает SetActiveCommandExecutor(CommandExecutors[CurrentIndex]->GetName())
```

<a id="sym-959972"></a>

## SConsoleInputBox::MakeNextCommandExecutorActive::__anon9e30401d0602

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 792 · function

```
SConsoleInputBox::MakeNextCommandExecutorActive::__anon9e30401d0602(IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS)
```

Лямбда AST · строки 792–794

```
791 Захват лямбды — []
793 Возвращает LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0
```

<a id="sym-959973"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 809 · function

```
TSharedRef<SWidget> SConsoleInputBox::GetCommandExecutorMenuContent()
```

AST · строки 809–857

```
811 Объявляет — static const FName MenuName = "OutputLog.ConsoleInputBox.CmdExecMenu";
812 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
814   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
815   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
817   Вызывает Menu->AddDynamicSection("DynamicCmdExecEntries", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UConsoleInputBoxMenuContext* Context = InMenu->FindContext<UConsoleInputBoxMenuContext>()) { if (TSharedPtr<SConsoleInputBox> This = Context->GetConsoleInputBox()) { TArray<IConsoleCommandExecutor*> CommandExecutors = OutputLogUtils::GetAllowedConsoleCommandExecutors(); CommandExecutors.Sort([](IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS) { return LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0; }); FToolMenuSection& Section = InMenu->AddSection("CmdExecEntries"); for (const IConsoleCommandExecutor* CommandExecutor : CommandExecutors) { const bool bIsActiveCmdExec = This->ActiveCommandExecutor == CommandExecutor; Section.AddMenuEntry( CommandExecutor->GetName(), CommandExecutor->GetDisplayName(), CommandExecutor->GetDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(This.Get(), &SConsoleInputBox::SetActiveCommandExecutor, CommandExecutor->GetName()), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([bIsActiveCmdExec] { return bIsActiveCmdExec; }) ), EUserInterfaceActionType::Check ); } } } }))
852 Объявляет — UConsoleInputBoxMenuContext* MenuContext = NewObject<UConsoleInputBoxMenuContext>();
853 Вызывает MenuContext->Init(SharedThis(this))
855 Объявляет — FToolMenuContext ToolMenuContext(MenuContext);
856 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, ToolMenuContext)
```

<a id="sym-959974"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 818 · function

```
SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702(UToolMenu* InMenu)
```

Лямбда AST · строки 818–849

```
817 Захват лямбды — []
819 Если (UConsoleInputBoxMenuContext* Context = InMenu->FindContext<UConsoleInputBoxMenuContext>())
821   Если (TSharedPtr<SConsoleInputBox> This = Context->GetConsoleInputBox())
823     Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = OutputLogUtils::GetAllowedConsoleCommandExecutors();
824     Вызывает CommandExecutors.Sort([](IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS) { return LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0; })
829     Объявляет — FToolMenuSection& Section = InMenu->AddSection("CmdExecEntries");
830     Перебор — for (const IConsoleCommandExecutor* CommandExecutor : CommandExecutors)
832       Объявляет — const bool bIsActiveCmdExec = This->ActiveCommandExecutor == CommandExecutor;
834       Вызывает Section.AddMenuEntry( CommandExecutor->GetName(), CommandExecutor->GetDisplayName(), CommandExecutor->GetDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(This.Get(), &SConsoleInputBox::SetActiveCommandExecutor, CommandExecutor->GetName()), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([bIsActiveCmdExec] { return bIsActiveCmdExec; }) ), EUserInterfaceActionType::Check )
```

<a id="sym-959975"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0802

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 825 · function

```
SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0802(IConsoleCommandExecutor& LHS, IConsoleCommandExecutor& RHS)
```

Лямбда AST · строки 825–827

```
824 Захват лямбды — []
826 Возвращает LHS.GetDisplayName().CompareTo(RHS.GetDisplayName()) < 0
```

<a id="sym-959976"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0902

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 841 · function

```
SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0902
```

Лямбда AST · строки 841–841

```
841 Захват лямбды — []
841 Возвращает true
```

<a id="sym-959977"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0a02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 842 · function

```
SConsoleInputBox::GetCommandExecutorMenuContent::__anon9e30401d0702::__anon9e30401d0a02
```

Лямбда AST · строки 842–842

```
842 Захват лямбды — [bIsActiveCmdExec]
842 Возвращает bIsActiveCmdExec
```

<a id="sym-959978"></a>

## SConsoleInputBox::OnKeyDownHandler

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 859 · function

```
FReply SConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 859–872

```
861 Объявляет — const FInputChord InputChord = FInputChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
864 Если (ActiveCommandExecutor && (ActiveCommandExecutor->AllowHotKeyClose() && ActiveCommandExecutor->GetHotKey() == InputChord))
866   Вызывает SuggestionBox->SetIsOpen(false)
867   Вызывает OnCloseConsole.ExecuteIfBound()
868   Возвращает FReply::Handled()
871 Возвращает FReply::Unhandled()
```

<a id="sym-959979"></a>

## SConsoleInputBox::OnKeyCharHandler

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 874 · function

```
FReply SConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 874–926

```
877 Если (!bHasTicked)
879   Возвращает FReply::Handled()
883 Если (InCharacterEvent.GetCharacter() == '\t' && bConsumeTab)
885   Записывает в bConsumeTab значение false
886   Возвращает FReply::Handled()
889 Если (InCharacterEvent.GetModifierKeys().AnyModifiersDown() && InCharacterEvent.GetCharacter() == ' ')
892   Возвращает FReply::Handled()
895 Объявляет — FInputChord OpenConsoleChord;
896 Если (ActiveCommandExecutor && ActiveCommandExecutor->AllowHotKeyClose())
898   Записывает в OpenConsoleChord значение ActiveCommandExecutor->GetHotKey()
900   Объявляет — const uint32* KeyCode = nullptr;
901   Объявляет — const uint32* CharCode = nullptr;
902   Вызывает FInputKeyManager::Get().GetCodesFromKey(OpenConsoleChord.Key, KeyCode, CharCode)
903   Если (CharCode == nullptr)
905     Возвращает FReply::Unhandled()
909   Если (InCharacterEvent.GetCharacter() == (TCHAR)*CharCode && OpenConsoleChord.NeedsControl() == InCharacterEvent.IsControlDown() && OpenConsoleChord.NeedsAlt() == InCharacterEvent.IsAltDown() && OpenConsoleChord.NeedsShift() == InCharacterEvent.IsShiftDown() && OpenConsoleChord.NeedsCommand() == InCharacterEvent.IsCommandDown())
915     Возвращает FReply::Handled()
917   Иначе
919     Возвращает FReply::Unhandled()
922 Иначе
924   Возвращает FReply::Unhandled()
```

<a id="sym-959980"></a>

## FOutputLogTextLayoutMarshaller::Create

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 928 · function

```
TSharedRef<FOutputLogTextLayoutMarshaller> FOutputLogTextLayoutMarshaller::Create(TArray<TSharedPtr<FOutputLogMessage>> InMessages,FOutputLogFilter * InFilter)
```

AST · строки 928–931

```
930 Возвращает MakeShareable(new FOutputLogTextLayoutMarshaller(MoveTemp(InMessages), InFilter))
```

<a id="sym-959981"></a>

## FOutputLogTextLayoutMarshaller::~FOutputLogTextLayoutMarshaller

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 933 · function

```
FOutputLogTextLayoutMarshaller::~FOutputLogTextLayoutMarshaller()
```

AST · строки 933–935

```
934 Пустое тело функции.
```

<a id="sym-959982"></a>

## FOutputLogTextLayoutMarshaller::SetText

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 937 · function

```
void FOutputLogTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

AST · строки 937–942

```
939 Записывает в TextLayout значение &TargetTextLayout
940 Записывает в NextPendingMessageIndex значение 0
941 Вызывает SubmitPendingMessages()
```

<a id="sym-959983"></a>

## FOutputLogTextLayoutMarshaller::GetText

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 944 · function

```
void FOutputLogTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

Передаёт управление SourceTextLayout.GetAsText с аргументами TargetString. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает SourceTextLayout.GetAsText(TargetString)
```

<a id="sym-959984"></a>

## FOutputLogTextLayoutMarshaller::AppendPendingMessage

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 949 · function

```
bool FOutputLogTextLayoutMarshaller::AppendPendingMessage(const TCHAR * InText,const ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

AST · строки 949–954

```
952 Объявляет — FScopeLock PendingMessagesAccess(&PendingMessagesCriticalSection);
953 Возвращает SOutputLog::CreateLogMessages(InText, InVerbosity, InCategory, PendingMessages)
```

<a id="sym-959985"></a>

## FOutputLogTextLayoutMarshaller::SubmitPendingMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 956 · function

```
bool FOutputLogTextLayoutMarshaller::SubmitPendingMessages()
```

AST · строки 956–980

```
959 Если (PendingMessagesCriticalSection.TryLock())
961   Вызывает Messages.Append(MoveTemp(PendingMessages))
962   Вызывает PendingMessages.Reset()
963   Вызывает PendingMessagesCriticalSection.Unlock()
965 Иначе
967   Возвращает false
970 Если (Messages.IsValidIndex(NextPendingMessageIndex))
972   Объявляет — const int32 CurrentMessagesCount = Messages.Num();
974   Вызывает AppendPendingMessagesToTextLayout()
975   Записывает в NextPendingMessageIndex значение CurrentMessagesCount
976   Возвращает true
979 Возвращает false
```

<a id="sym-959986"></a>

## FOutputLogTextLayoutMarshaller::GetCategoryHue

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 982 · function

```
float FOutputLogTextLayoutMarshaller::GetCategoryHue(FName CategoryName)
```

AST · строки 982–995

```
984 Если (float* pResult = CategoryHueMap.Find(CategoryName))
986   Возвращает *pResult
988 Иначе
990   Объявляет — FRandomStream RNG(GetTypeHash(CategoryName));
991   Объявляет — const float Hue = (float)RNG.FRandRange(0.0, 360.0);
992   Вызывает CategoryHueMap.Add(CategoryName, Hue)
993   Возвращает Hue
```

<a id="sym-959987"></a>

## FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 997 · function

```
void FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout()
```

AST · строки 997–1147

```
999 Объявляет — const int32 CurrentMessagesCount = Messages.Num();
1000 Объявляет — const int32 NumPendingMessages = CurrentMessagesCount - NextPendingMessageIndex;
1002 Если (NumPendingMessages == 0)
1004   Завершает вызов без значения
1007 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
1008   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout, SlateChannel)
1011 Если (TextLayout)
1015   Объявляет — const bool bWasEmpty = GetNumMessages() == 0;
1016   Если (bWasEmpty)
1018     Вызывает TextLayout->ClearLines()
1021 Иначе
1023   Вызывает MarkMessagesCacheAsDirty()
1024   Вызывает MakeDirty()
1027 Объявляет — const ELogCategoryColorizationMode CategoryColorizationMode = GetDefault<UOutputLogSettings>()->CategoryColorizationMode;
1029 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
1030 Вызывает LinesToAdd.Reserve(NumPendingMessages)
1031 Объявляет — TArray<FTextLineHighlight> Highlights;
1033 Объявляет — int32 NumAddedMessages = 0;
1035 Объявляет — auto ComputeCategoryColor = [this](const FTextBlockStyle& OriginalStyle, const FName MessageCategory) { FTextBlockStyle Result = OriginalStyle; FLinearColor HSV = OriginalStyle.ColorAndOpacity.GetSpecifiedColor().LinearRGBToHSV(); HSV.R = GetCategoryHue(MessageCategory); HSV.G = FMath::Max(0.4f, HSV.G); Result.ColorAndOpacity = HSV.HSVToLinearRGB(); return Result; };
1046 Цикл — for (int32 MessageIndex = NextPendingMessageIndex; MessageIndex < CurrentMessagesCount; ++MessageIndex)
1048   Объявляет — const TSharedPtr<FOutputLogMessage>& Message = Messages[MessageIndex];
1049   Объявляет — const int32 LineIndex = TextLayout->GetLineModels().Num() + NumAddedMessages;
1051   Если (!Message)
1053     Переходит к следующей итерации — continue;
1056   Вызывает Filter->AddAvailableLogCategory(Message->Category)
1057   Если (!Filter->IsMessageAllowed(Message))
1059     Переходит к следующей итерации — continue;
1062   Операция — ++NumAddedMessages
1064   Объявляет — const FTextBlockStyle& MessageTextStyle = FOutputLogStyle::Get().GetWidgetStyle<FTextBlockStyle>(Message->Style);
1066   Объявляет — TSharedRef<FString> LineText = Message->Message;
1068   Объявляет — TArray<TSharedRef<IRun>> Runs;
1071   Выбор ветви — switch (CategoryColorizationMode)
1073     Ветка ELogCategoryColorizationMode::None
1074       Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle))
1075       Выходит из ближайшего цикла или switch — break;
1076     Ветка ELogCategoryColorizationMode::ColorizeWholeLine
1078       Объявляет — const bool bUseCategoryColor = (Message->Verbosity > ELogVerbosity::Warning);
1079       Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, bUseCategoryColor ? ComputeCategoryColor(MessageTextStyle, Message->Category) : MessageTextStyle))
1081       Выходит из ближайшего цикла или switch — break;
1082     Ветка ELogCategoryColorizationMode::ColorizeCategoryOnly
1084       Если (Message->CategoryStartIndex >= 0)
1086         Объявляет — const int32 CategoryStartIndex = Message->CategoryStartIndex;
1087         Объявляет — const int32 CategoryStopIndex = CategoryStartIndex + (int32)Message->Category.GetStringLength() + 1;
1088         Если (CategoryStartIndex > 0)
1090           Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle, FTextRange(0, CategoryStartIndex)))
1092         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, ComputeCategoryColor(MessageTextStyle, Message->Category), FTextRange(CategoryStartIndex, CategoryStopIndex)))
1093         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle, FTextRange(CategoryStopIndex, LineText->Len())))
1095       Иначе
1097         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle))
1100       Выходит из ближайшего цикла или switch — break;
1101     Ветка ELogCategoryColorizationMode::ColorizeCategoryAsBadge
1103       Если (Message->CategoryStartIndex >= 0)
1105         Объявляет — const int32 CategoryStartIndex = Message->CategoryStartIndex;
1106         Объявляет — const int32 CategoryStopIndex = CategoryStartIndex + (int32)Message->Category.GetStringLength();
1108         Объявляет — FTextBlockStyle BadgeStyle = ComputeCategoryColor(MessageTextStyle, Message->Category);
1109         Вызывает Highlights.Emplace(LineIndex, FTextRange(CategoryStartIndex, CategoryStopIndex), /*Zorder=*/ -20, FCategoryBadgeHighlighter::Create(BadgeStyle.ColorAndOpacity.GetSpecifiedColor()))
1110         Записывает в BadgeStyle.ColorAndOpacity значение FLinearColor::Black
1112         Если (CategoryStartIndex > 0)
1114           Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle, FTextRange(0, CategoryStartIndex)))
1116         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, BadgeStyle, FTextRange(CategoryStartIndex, CategoryStopIndex)))
1117         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle, FTextRange(CategoryStopIndex, LineText->Len())))
1119       Иначе
1121         Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, MessageTextStyle))
1124       Выходит из ближайшего цикла или switch — break;
1127   Если (!Message->Category.IsNone() && (Message->Category == CategoryToHighlight))
1129     Вызывает Highlights.Emplace(LineIndex, FTextRange(0, LineText->Len()), /*Zorder=*/ -5, FCategoryLineHighlighter::Create())
1132   Вызывает LinesToAdd.Emplace(MoveTemp(LineText), MoveTemp(Runs))
1136 Если ( !IsDirty() )
1138   Обновляет CachedNumMessages операцией += с NumAddedMessages
1141 Вызывает TextLayout->AddLines(LinesToAdd)
1143 Перебор — for (const FTextLineHighlight& Highlight : Highlights)
1145   Вызывает TextLayout->AddLineHighlight(Highlight)
```

<a id="sym-959988"></a>

## FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout::__anon9e30401d0b02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1036 · function

```
FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout::__anon9e30401d0b02(const FTextBlockStyle& OriginalStyle, const FName MessageCategory)
```

Лямбда AST · строки 1036–1044

```
1035 Захват лямбды — [this]
1037 Объявляет — FTextBlockStyle Result = OriginalStyle;
1039 Объявляет — FLinearColor HSV = OriginalStyle.ColorAndOpacity.GetSpecifiedColor().LinearRGBToHSV();
1040 Записывает в HSV.R значение GetCategoryHue(MessageCategory)
1041 Записывает в HSV.G значение FMath::Max(0.4f, HSV.G)
1042 Записывает в Result.ColorAndOpacity значение HSV.HSVToLinearRGB()
1043 Возвращает Result
```

<a id="sym-959989"></a>

## FOutputLogTextLayoutMarshaller::ClearMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1149 · function

```
void FOutputLogTextLayoutMarshaller::ClearMessages()
```

AST · строки 1149–1155

```
1151 Записывает в NextPendingMessageIndex значение 0
1152 Вызывает Messages.Empty()
1153 Записывает в bNumMessagesCacheDirty значение true
1154 Вызывает MakeDirty()
```

<a id="sym-959990"></a>

## FOutputLogTextLayoutMarshaller::CountMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1157 · function

```
void FOutputLogTextLayoutMarshaller::CountMessages()
```

AST · строки 1157–1178

```
1160 Если (!bNumMessagesCacheDirty)
1162   Завершает вызов без значения
1165 Записывает в CachedNumMessages значение 0
1167 Цикл — for (int32 MessageIndex = 0; MessageIndex < NextPendingMessageIndex; ++MessageIndex)
1169   Объявляет — const TSharedPtr<FOutputLogMessage> CurrentMessage = Messages[MessageIndex];
1170   Если (Filter->IsMessageAllowed(CurrentMessage))
1172     Операция — CachedNumMessages++
1177 Записывает в bNumMessagesCacheDirty значение false
```

<a id="sym-959991"></a>

## FOutputLogTextLayoutMarshaller::GetNumMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1180 · function

```
int32 FOutputLogTextLayoutMarshaller::GetNumMessages() const
```

AST · строки 1180–1184

```
1182 Объявляет — const int32 NumPendingMessages = Messages.Num() - NextPendingMessageIndex;
1183 Возвращает Messages.Num() - NumPendingMessages
```

<a id="sym-959992"></a>

## FOutputLogTextLayoutMarshaller::GetNumFilteredMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1186 · function

```
int32 FOutputLogTextLayoutMarshaller::GetNumFilteredMessages()
```

AST · строки 1186–1195

```
1189 Если (bNumMessagesCacheDirty)
1191   Вызывает CountMessages()
1194 Возвращает CachedNumMessages
```

<a id="sym-959993"></a>

## FOutputLogTextLayoutMarshaller::GetNumCachedMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1197 · function

```
int32 FOutputLogTextLayoutMarshaller::GetNumCachedMessages()
```

AST · строки 1197–1206

```
1200 Если (bNumMessagesCacheDirty)
1202   Вызывает CountMessages()
1205 Возвращает CachedNumMessages
```

<a id="sym-959994"></a>

## FOutputLogTextLayoutMarshaller::MarkMessagesCacheAsDirty

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1208 · function

```
void FOutputLogTextLayoutMarshaller::MarkMessagesCacheAsDirty()
```

Выполняет присваивание bNumMessagesCacheDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1208–1211

```
1210 Записывает в bNumMessagesCacheDirty значение true
```

<a id="sym-959995"></a>

## FOutputLogTextLayoutMarshaller::GetCategoryForLocation

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1213 · function

```
FName FOutputLogTextLayoutMarshaller::GetCategoryForLocation(const FTextLocation Location) const
```

AST · строки 1213–1256

```
1215 Если (TextLayout)
1217   Объявляет — TSharedRef<IBreakIterator> WordBreakIterator{ FBreakIterator::CreateWordBreakIterator() };
1219   Объявляет — int32 LineIndex = Location.GetLineIndex();
1222   Цикл с условием — while (TextLayout->GetLineModels().IsValidIndex(LineIndex))
1224     Объявляет — const FTextLayout::FLineModel& LineModel = TextLayout->GetLineModels()[LineIndex];
1226     Вызывает WordBreakIterator->SetStringRef(&LineModel.Text.Get())
1228     Объявляет — int32 PreviousBreak = WordBreakIterator->ResetToBeginning();
1229     Объявляет — int32 CurrentBreak = 0;
1232     Цикл с условием — while ((CurrentBreak = WordBreakIterator->MoveToNext()) != INDEX_NONE)
1234       Объявляет — FTextSelection Selection{ FTextLocation(LineIndex, CurrentBreak), FTextLocation(LineIndex, PreviousBreak) };
1236       Объявляет — FString SelectedText;
1237       Вызывает TextLayout->GetSelectionAsText(SelectedText, Selection)
1239       Объявляет — FName PossibleCategory(SelectedText, FNAME_Find);
1241       Если (!PossibleCategory.IsNone() && Filter->IsLogCategoryAvailable(PossibleCategory))
1243         Возвращает PossibleCategory
1246       Записывает в PreviousBreak значение CurrentBreak
1249     Вызывает WordBreakIterator->ClearString()
1251     Операция — LineIndex--
1255 Возвращает NAME_None
```

<a id="sym-959996"></a>

## FOutputLogTextLayoutMarshaller::GetTextLocationAt

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1258 · function

```
FTextLocation FOutputLogTextLayoutMarshaller::GetTextLocationAt(const FVector2D & Relative) const
```

AST · строки 1258–1261

```
1260 Возвращает TextLayout ? TextLayout->GetTextLocationAt(Relative) : FTextLocation(INDEX_NONE, INDEX_NONE)
```

<a id="sym-959997"></a>

## FOutputLogTextLayoutMarshaller::FOutputLogTextLayoutMarshaller

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1263 · function

```
FOutputLogTextLayoutMarshaller::FOutputLogTextLayoutMarshaller(TArray<TSharedPtr<FOutputLogMessage>> InMessages,FOutputLogFilter * InFilter)
```

AST · строки 1263–1271

```
1264 Инициализирует — : Messages(MoveTemp(InMessages)) , NextPendingMessageIndex(0) , CachedNumMessages(0) , bNumMessagesCacheDirty(false) , Filter(InFilter) , TextLayout(nullptr)
1270 Пустое тело функции.
```

<a id="sym-959998"></a>

## SOutputLog::Construct

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1290 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SOutputLog::Construct(const FArguments & InArgs,bool bCreateDrawerDockButton)
```

AST · строки 1290–1465

```
1292 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
1293   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(SOutputLog::Construct, SlateChannel)
1296 Записывает в bShouldCreateDrawerDockButton значение bCreateDrawerDockButton
1298 Если (InArgs._InitialLogFilter)
1300   Записывает в Filter значение *InArgs._InitialLogFilter
1302 Если (InArgs._InitialLogFilterSettings)
1304   Вызывает Filter.ApplySettings(*InArgs._InitialLogFilterSettings)
1306 Вызывает BuildInitialLogCategoryFilter(InArgs)
1308 Записывает в bShouldShowLoggingLimitMenu значение InArgs._EnableLoggingLimitMenu
1309 Записывает в bEnableLoggingLimit значение InArgs._LoggingLineLimit.IsSet()
1310 Записывает в LoggingLineLimit значение InArgs._LoggingLineLimit.Get(10000)
1312 Записывает в OnCloseConsole значение InArgs._OnCloseConsole
1314 Записывает в MessagesTextMarshaller значение FOutputLogTextLayoutMarshaller::Create(InArgs._Messages ? *InArgs._Messages : TArray< TSharedPtr<FOutputLogMessage> >{}, &Filter)
1316 Записывает в MessagesTextBox значение SNew(SMultiLineEditableTextBox) .Style(FOutputLogStyle::Get(), "Log.TextBox") .Marshaller(MessagesTextMarshaller) .IsReadOnly(true) .AlwaysShowScrollbars(true) .AutoWrapText(this, &SOutputLog::IsWordWrapEnabled) .OnVScrollBarUserScrolled(this, &SOutputLog::OnUserScrolled) .ContextMenuExtender(this, &SOutputLog::ExtendTextBoxMenu)
1326 Объявляет — const FName SettingsMenuProfileName = GetSettingsMenuProfileForFlags(InArgs._SettingsMenuFlags);
1328 Операция — ChildSlot .Padding(3) [ SNew(SVerticalBox) // Output Log Filter +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 4.0f, 0.0f, 4.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0, 0, 4, 0) .FillWidth(.65f) [ SAssignNew(FilterTextBox, SSearchBox) .HintText(LOCTEXT("SearchLogHint", "Search Log")) .OnTextChanged(this, &SOutputLog::OnFilterTextChanged) .OnTextCommitted(this, &SOutputLog::OnFilterTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SComboButton) .ComboButtonStyle(FOutputLogStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("AddFilterToolTip", "Add an output log filter.")) .OnGetMenuContent(this, &SOutputLog::MakeAddFilterMenu) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FOutputLogStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("Filters", "Filters")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(STextBlock) .Text(LOCTEXT("LogLineLimitReached", "Log line limit reached. Clear log to continue.")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .Visibility(MakeAttributeLambda([this]() { if (!bEnableLoggingLimit || MessagesTextMarshaller->GetNumCachedMessages() < LoggingLineLimit) { return EVisibility::Hidden; } return EVisibility::Visible; })) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4, 0) [ CreateDrawerDockButton() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FOutputLogStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SOutputLog::GetSettingsMenuContent, SettingsMenuProfileName) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FOutputLogStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SettingsButton", "Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] // Output log area +SVerticalBox::Slot() .FillHeight(1) [ MessagesTextBox.ToSharedRef() ] // The console input box +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ConsoleInputBox, SConsoleInputBox) .Visibility(MakeAttributeLambda([]() { return FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible; })) .OnConsoleCommandExecuted(this, &SOutputLog::OnConsoleCommandExecuted) .OnCloseConsole(OnCloseConsole) // Always place suggestions above the input line for the output log widget .SuggestionListPlacement(MenuPlacement_AboveAnchor) ] ]
1453 Вызывает GLog->AddOutputDevice(this)
1455 Ветка препроцессора — #if WITH_EDITOR
1457   Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
1458   Записывает в SettingsWatchHandle значение Settings->OnSettingChanged().AddRaw(this, &SOutputLog::HandleSettingChanged)
1461 Записывает в bIsUserScrolled значение false
1462 Вызывает RequestForceScroll()
1464 Записывает в OnClearLogDelegate значение InArgs._OnClearLog
```

<a id="sym-959999"></a>

## SOutputLog::Construct::__anon9e30401d0d02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1385 · function

```
SOutputLog::Construct::__anon9e30401d0d02()
```

Лямбда AST · строки 1385–1391

```
1385 Захват лямбды — [this]
1386 Если (!bEnableLoggingLimit || MessagesTextMarshaller->GetNumCachedMessages() < LoggingLineLimit)
1388   Возвращает EVisibility::Hidden
1390 Возвращает EVisibility::Visible
```

<a id="sym-960000"></a>

## SOutputLog::Construct::__anon9e30401d0e02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1443 · function

```
SOutputLog::Construct::__anon9e30401d0e02()
```

Лямбда AST · строки 1443–1445

```
1443 Захват лямбды — []
1444 Возвращает FOutputLogModule::Get().ShouldHideConsole() ? EVisibility::Collapsed : EVisibility::Visible
```

