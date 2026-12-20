# Записи 369001–370000

[По модулям](README.md) · [Предыдущий том](symbols-0369.md) · [Следующий том](symbols-0371.md)

<a id="sym-369001"></a>

## UNiagaraDataInterfaceVirtualTexture::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 30 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0369.md#sym-368980)

<a id="sym-369002"></a>

## UNiagaraDataInterfaceVirtualTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 34 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368984)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-369003"></a>

## UNiagaraDataInterfaceVirtualTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 35 · function

```
bool UNiagaraDataInterfaceVirtualTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 35–35

```
35 Возвращает Target==ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-369004"></a>

## UNiagaraDataInterfaceVirtualTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 37 · prototype

```
int32 UNiagaraDataInterfaceVirtualTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368985)

<a id="sym-369005"></a>

## UNiagaraDataInterfaceVirtualTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 38 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368986)

<a id="sym-369006"></a>

## UNiagaraDataInterfaceVirtualTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 39 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368987)

<a id="sym-369007"></a>

## UNiagaraDataInterfaceVirtualTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 41 · function

```
bool UNiagaraDataInterfaceVirtualTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-369008"></a>

## UNiagaraDataInterfaceVirtualTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368989)

<a id="sym-369009"></a>

## UNiagaraDataInterfaceVirtualTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368982)

<a id="sym-369010"></a>

## UNiagaraDataInterfaceVirtualTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 53 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368991)

<a id="sym-369011"></a>

## UNiagaraDataInterfaceVirtualTexture::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 54 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::GetCommonHLSL(FString & OutHlsl)
```

[Разбор связанной реализации](symbols-0369.md#sym-368992)

<a id="sym-369012"></a>

## UNiagaraDataInterfaceVirtualTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 55 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368993)

<a id="sym-369013"></a>

## UNiagaraDataInterfaceVirtualTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 56 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368994)

<a id="sym-369014"></a>

## UNiagaraDataInterfaceVirtualTexture::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0369.md#sym-368995)

<a id="sym-369015"></a>

## UNiagaraDataInterfaceVirtualTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 59 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368996)

<a id="sym-369016"></a>

## UNiagaraDataInterfaceVirtualTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 60 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368997)

<a id="sym-369017"></a>

## UNiagaraDataInterfaceVirtualTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 62 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::SetTexture(URuntimeVirtualTexture * InTexture)
```

[Разбор связанной реализации](symbols-0369.md#sym-368998)

<a id="sym-369018"></a>

## UNiagaraDataInterfaceVirtualTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 66 · prototype

```
void UNiagaraDataInterfaceVirtualTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368983)

<a id="sym-369019"></a>

## UNiagaraDataInterfaceVirtualTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceVirtualTexture.h, строка 68 · prototype

```
bool UNiagaraDataInterfaceVirtualTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368981)

<a id="sym-369020"></a>

## FSkelMeshVertexAccessorHelper::FSkelMeshVertexAccessorHelper

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 13 · function

```
FSkelMeshVertexAccessorHelper::FSkelMeshVertexAccessorHelper(const FSkeletalMeshLODRenderData * InLodRenderData)
```

AST · строки 13–16

```
14 Инициализирует — : LodRenderData(InLodRenderData) , IndexBuffer(*InLodRenderData->MultiSizeIndexContainer.GetIndexBuffer())
16 Пустое тело функции.
```

<a id="sym-369021"></a>

## FSkelMeshVertexAccessorHelper::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 18 · function

```
FVector2D FSkelMeshVertexAccessorHelper::GetVertexUV(int32 VertexIndex,int32 UvChannel) const
```

AST · строки 18–21

```
20 Возвращает MeshVertexAccessor.GetVertexUV(LodRenderData, IndexBuffer.Get(VertexIndex), UvChannel)
```

<a id="sym-369022"></a>

## FSkelMeshVertexAccessorHelper::GetTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 23 · function

```
int32 FSkelMeshVertexAccessorHelper::GetTriangleCount() const
```

AST · строки 23–26

```
25 Возвращает IndexBuffer.Num() / 3
```

<a id="sym-369023"></a>

## FSkeletalMeshUvMapping::FSkeletalMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 34 · function

```
FSkeletalMeshUvMapping::FSkeletalMeshUvMapping(TWeakObjectPtr<USkinnedAsset> InMeshObject,int32 InLodIndex,int32 InUvSetIndex)
```

AST · строки 34–38

```
35 Инициализирует — : FMeshUvMapping(InLodIndex, InUvSetIndex) , MeshObject(InMeshObject)
37 Пустое тело функции.
```

<a id="sym-369024"></a>

## FSkeletalMeshUvMapping::IsValidMeshObject

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 40 · function

```
bool FSkeletalMeshUvMapping::IsValidMeshObject(const TWeakObjectPtr<USkinnedAsset> & MeshObject,int32 InLodIndex,int32 InUvSetIndex)
```

AST · строки 40–69

```
42 Объявляет — USkinnedAsset* Mesh = MeshObject.Get();
44 Если (!Mesh)
46   Возвращает false
49 Объявляет — const FSkeletalMeshLODInfo* LodInfo = Mesh->GetLODInfo(InLodIndex);
50 Если (!LodInfo)
53   Возвращает false
56 Если (!LodInfo->bAllowCPUAccess)
59   Возвращает false
62 Если (!GetLodRenderData(*Mesh, InLodIndex, InUvSetIndex))
65   Возвращает false
68 Возвращает true
```

<a id="sym-369025"></a>

## FSkeletalMeshUvMapping::Matches

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 71 · function

```
bool FSkeletalMeshUvMapping::Matches(const TWeakObjectPtr<USkinnedAsset> & InMeshObject,int32 InLodIndex,int32 InUvSetIndex) const
```

AST · строки 71–74

```
73 Возвращает LodIndex == InLodIndex && MeshObject == InMeshObject && UvSetIndex == InUvSetIndex
```

<a id="sym-369026"></a>

## FSkeletalMeshUvMapping::GetLodRenderData

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 76 · function

```
const FSkeletalMeshLODRenderData * FSkeletalMeshUvMapping::GetLodRenderData() const
```

AST · строки 76–83

```
78 Если (const USkinnedAsset* Mesh = MeshObject.Get())
80   Возвращает GetLodRenderData(*Mesh, LodIndex, UvSetIndex)
82 Возвращает nullptr
```

<a id="sym-369027"></a>

## FSkeletalMeshUvMapping::FindOverlappingTriangles

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 85 · function

```
void FSkeletalMeshUvMapping::FindOverlappingTriangles(const FVector2D & InUv,float Tolerance,TArray<int32> & TriangleIndices) const
```

AST · строки 85–104

```
87 Вызывает TriangleIndices.Empty()
89 Если (const FSkeletalMeshLODRenderData* LodRenderData = GetLodRenderData())
91   Если (LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
93     Объявляет — FSkelMeshVertexAccessorHelper<true> VertexHelper(LodRenderData);
94     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
95     Вызывает QueryHelper.FindOverlappingTriangle(InUv, Tolerance, TriangleIndices)
97   Иначе
99     Объявляет — FSkelMeshVertexAccessorHelper<false> VertexHelper(LodRenderData);
100     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
101     Вызывает QueryHelper.FindOverlappingTriangle(InUv, Tolerance, TriangleIndices)
```

<a id="sym-369028"></a>

## FSkeletalMeshUvMapping::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 106 · function

```
int32 FSkeletalMeshUvMapping::FindFirstTriangle(const FVector2D & InUv,float Tolerance,FVector & BarycentricCoord) const
```

AST · строки 106–125

```
108 Если (const FSkeletalMeshLODRenderData* LodRenderData = GetLodRenderData())
110   Если (LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
112     Объявляет — FSkelMeshVertexAccessorHelper<true> VertexHelper(LodRenderData);
113     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
114     Возвращает QueryHelper.FindFirstTriangle(InUv, Tolerance, BarycentricCoord)
116   Иначе
118     Объявляет — FSkelMeshVertexAccessorHelper<false> VertexHelper(LodRenderData);
119     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
120     Возвращает QueryHelper.FindFirstTriangle(InUv, Tolerance, BarycentricCoord)
124 Возвращает INDEX_NONE
```

<a id="sym-369029"></a>

## FSkeletalMeshUvMapping::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 127 · function

```
int32 FSkeletalMeshUvMapping::FindFirstTriangle(const FBox2D & InUvBox,FVector & BarycentricCoord) const
```

AST · строки 127–146

```
129 Если (const FSkeletalMeshLODRenderData* LodRenderData = GetLodRenderData())
131   Если (LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
133     Объявляет — FSkelMeshVertexAccessorHelper<true> VertexHelper(LodRenderData);
134     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
135     Возвращает QueryHelper.FindFirstTriangle(InUvBox, BarycentricCoord)
137   Иначе
139     Объявляет — FSkelMeshVertexAccessorHelper<false> VertexHelper(LodRenderData);
140     Объявляет — FQuadTreeQueryHelper QueryHelper(TriangleIndexQuadTree, VertexHelper, UvSetIndex);
141     Возвращает QueryHelper.FindFirstTriangle(InUvBox, BarycentricCoord)
145 Возвращает INDEX_NONE
```

<a id="sym-369030"></a>

## FSkeletalMeshUvMapping::GetLodRenderData

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 148 · function

```
const FSkeletalMeshLODRenderData * FSkeletalMeshUvMapping::GetLodRenderData(const USkinnedAsset & Mesh,int32 LodIndex,int32 UvSetIndex)
```

AST · строки 148–165

```
150 Если (const FSkeletalMeshRenderData* RenderData = Mesh.GetResourceForRendering())
152   Если (RenderData->LODRenderData.IsValidIndex(LodIndex))
154     Объявляет — const FSkeletalMeshLODRenderData& LodRenderData = RenderData->LODRenderData[LodIndex];
155     Объявляет — const int32 NumTexCoords = LodRenderData.GetNumTexCoords();
157     Если (NumTexCoords > UvSetIndex)
159       Возвращает &LodRenderData
164 Возвращает nullptr
```

<a id="sym-369031"></a>

## FSkeletalMeshUvMapping::BuildQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.cpp, строка 167 · function

```
void FSkeletalMeshUvMapping::BuildQuadTree()
```

AST · строки 167–184

```
169 Если (const FSkeletalMeshLODRenderData* LodRenderData = GetLodRenderData())
171   Если (LodRenderData->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
173     Объявляет — FSkelMeshVertexAccessorHelper<true> VertexHelper(LodRenderData);
174     Объявляет — FQuadTreeBuildHelper BuildHelper(VertexHelper, UvSetIndex, TriangleIndexQuadTree);
175     Вызывает BuildHelper.Build()
177   Иначе
179     Объявляет — FSkelMeshVertexAccessorHelper<false> VertexHelper(LodRenderData);
180     Объявляет — FQuadTreeBuildHelper BuildHelper(VertexHelper, UvSetIndex, TriangleIndexQuadTree);
181     Вызывает BuildHelper.Build()
```

<a id="sym-369032"></a>

## FSkeletalMeshUvMapping::FSkeletalMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 15 · prototype

```
FSkeletalMeshUvMapping::FSkeletalMeshUvMapping(TWeakObjectPtr<USkinnedAsset> InMeshObject,int32 InLodIndex,int32 InUvSetIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369023)

<a id="sym-369033"></a>

## FSkeletalMeshUvMapping::~FSkeletalMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 16 · prototype

```
FSkeletalMeshUvMapping::~FSkeletalMeshUvMapping()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-369034"></a>

## FSkeletalMeshUvMapping::IsValidMeshObject

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 18 · prototype

```
bool FSkeletalMeshUvMapping::IsValidMeshObject(const TWeakObjectPtr<USkinnedAsset> & MeshObject,int32 InLodIndex,int32 InUvSetIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369024)

<a id="sym-369035"></a>

## FSkeletalMeshUvMapping::Matches

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 20 · prototype

```
bool FSkeletalMeshUvMapping::Matches(const TWeakObjectPtr<USkinnedAsset> & InMeshObject,int32 InLodIndex,int32 InUvSetIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369025)

<a id="sym-369036"></a>

## FSkeletalMeshUvMapping::GetLodRenderData

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 22 · prototype

```
const FSkeletalMeshLODRenderData * FSkeletalMeshUvMapping::GetLodRenderData() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369026)

<a id="sym-369037"></a>

## FSkeletalMeshUvMapping::FindOverlappingTriangles

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 24 · prototype

```
void FSkeletalMeshUvMapping::FindOverlappingTriangles(const FVector2D & InUv,float Tolerance,TArray<int32> & TriangleIndices) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369027)

<a id="sym-369038"></a>

## FSkeletalMeshUvMapping::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 25 · prototype

```
int32 FSkeletalMeshUvMapping::FindFirstTriangle(const FVector2D & InUv,float Tolerance,FVector & BarycentricCoord) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369028)

<a id="sym-369039"></a>

## FSkeletalMeshUvMapping::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 26 · prototype

```
int32 FSkeletalMeshUvMapping::FindFirstTriangle(const FBox2D & InUvBox,FVector & BarycentricCoord) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369029)

<a id="sym-369040"></a>

## FSkeletalMeshUvMapping::GetLodRenderData

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 29 · prototype

```
const FSkeletalMeshLODRenderData * FSkeletalMeshUvMapping::GetLodRenderData(const USkinnedAsset & Mesh,int32 LodIndex,int32 UvSetIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369030)

<a id="sym-369041"></a>

## FSkeletalMeshUvMapping::BuildQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraDataInterfaceSkeletalMeshUvMapping.h, строка 30 · prototype

```
void FSkeletalMeshUvMapping::BuildQuadTree()
```

[Разбор связанной реализации](symbols-0370.md#sym-369031)

<a id="sym-369042"></a>

## FMeshUvMapping::FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 13 · function

```
FMeshUvMapping::FMeshUvMapping(int32 InLodIndex,int32 InUvSetIndex)
```

AST · строки 13–17

```
14 Инициализирует — : LodIndex(InLodIndex) , UvSetIndex(InUvSetIndex) , TriangleIndexQuadTree(8 /* Internal node capacity */, 8 /* Maximum tree depth */)
17 Пустое тело функции.
```

<a id="sym-369043"></a>

## FMeshUvMapping::~FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 19 · function

```
FMeshUvMapping::~FMeshUvMapping()
```

AST · строки 19–23

```
21 Вызывает ReleaseQuadTree()
22 Вызывает ReleaseGpuQuadTree()
```

<a id="sym-369044"></a>

## FMeshUvMapping::FreezeQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 25 · function

```
void FMeshUvMapping::FreezeQuadTree(TResourceArray<uint8> & OutQuadTree) const
```

AST · строки 25–29

```
27 Объявляет — FNiagaraResourceArrayWriter Ar(OutQuadTree);
28 Вызывает TriangleIndexQuadTree.Freeze(Ar)
```

<a id="sym-369045"></a>

## FMeshUvMapping::ReleaseQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 31 · function

```
void FMeshUvMapping::ReleaseQuadTree()
```

Передаёт управление TriangleIndexQuadTree.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает TriangleIndexQuadTree.Empty()
```

<a id="sym-369046"></a>

## FMeshUvMapping::BuildGpuQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 36 · function

```
void FMeshUvMapping::BuildGpuQuadTree()
```

AST · строки 36–42

```
38 Вызывает check(FrozenQuadTreeProxy == nullptr)
39 Вызывает FrozenQuadTreeProxy.Reset(new FMeshUvMappingBufferProxy())
40 Вызывает FrozenQuadTreeProxy->Initialize(*this)
41 Вызывает BeginInitResource(FrozenQuadTreeProxy.Get())
```

<a id="sym-369047"></a>

## FMeshUvMapping::ReleaseGpuQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 44 · function

```
void FMeshUvMapping::ReleaseGpuQuadTree()
```

AST · строки 44–54

```
46 Если (FMeshUvMappingBufferProxy* ProxyPtr = FrozenQuadTreeProxy.Release())
48   Вызывает ENQUEUE_RENDER_COMMAND(BeginDestroyCommand)([RT_Proxy = ProxyPtr](FRHICommandListImmediate& RHICmdList) { RT_Proxy->ReleaseResource(); delete RT_Proxy; })
```

<a id="sym-369048"></a>

## FMeshUvMapping::ReleaseGpuQuadTree::__anon6eccb3f60102

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 49 · function

```
FMeshUvMapping::ReleaseGpuQuadTree::__anon6eccb3f60102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [RT_Proxy = ProxyPtr]
50 Вызывает RT_Proxy->ReleaseResource()
51 Операция — delete RT_Proxy
```

<a id="sym-369049"></a>

## FMeshUvMapping::IsUsed

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 56 · function

```
bool FMeshUvMapping::IsUsed() const
```

AST · строки 56–60

```
58 Возвращает (CpuQuadTreeUserCount > 0) || (GpuQuadTreeUserCount > 0)
```

<a id="sym-369050"></a>

## FMeshUvMapping::CanBeDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 62 · function

```
bool FMeshUvMapping::CanBeDestroyed() const
```

AST · строки 62–65

```
64 Возвращает !IsUsed()
```

<a id="sym-369051"></a>

## FMeshUvMapping::RegisterUser

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 67 · function

```
void FMeshUvMapping::RegisterUser(FMeshUvMappingUsage Usage,bool bNeedsDataImmediately)
```

AST · строки 67–86

```
69 Если (Usage.RequiresCpuAccess || Usage.RequiresGpuAccess)
71   Если (CpuQuadTreeUserCount++ == 0)
73     Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_UvMapping_Cpu)
74     Вызывает BuildQuadTree()
78 Если (Usage.RequiresGpuAccess)
80   Если (GpuQuadTreeUserCount++ == 0)
82     Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_UvMapping_Gpu)
83     Вызывает BuildGpuQuadTree()
```

<a id="sym-369052"></a>

## FMeshUvMapping::UnregisterUser

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 88 · function

```
void FMeshUvMapping::UnregisterUser(FMeshUvMappingUsage Usage)
```

AST · строки 88–105

```
90 Если (Usage.RequiresCpuAccess || Usage.RequiresGpuAccess)
92   Если (--CpuQuadTreeUserCount == 0)
94     Вызывает ReleaseQuadTree()
98 Если (Usage.RequiresGpuAccess)
100   Если (--GpuQuadTreeUserCount == 0)
102     Вызывает ReleaseGpuQuadTree()
```

<a id="sym-369053"></a>

## FMeshUvMapping::GetQuadTreeProxy

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 107 · function

```
const FMeshUvMappingBufferProxy * FMeshUvMapping::GetQuadTreeProxy() const
```

Возвращает результат FrozenQuadTreeProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FrozenQuadTreeProxy.Get()
```

<a id="sym-369054"></a>

## FMeshUvMappingBufferProxy::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 113 · function

```
void FMeshUvMappingBufferProxy::Initialize(const FMeshUvMapping & UvMapping)
```

Передаёт управление UvMapping.FreezeQuadTree с аргументами FrozenQuadTree. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает UvMapping.FreezeQuadTree(FrozenQuadTree)
```

<a id="sym-369055"></a>

## FMeshUvMappingBufferProxy::InitRHI

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 119 · function

```
void FMeshUvMappingBufferProxy::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 119–142

```
121 Объявляет — const int32 BufferSize = FrozenQuadTree.GetResourceDataSize();
123 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("UvMappingBuffer"), BufferSize) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static) .SetInitActionResourceArray(&FrozenQuadTree) .DetermineInitialState();
129 Записывает в UvMappingBuffer значение RHICmdList.CreateBuffer(CreateDesc)
130 Записывает в UvMappingSrv значение RHICmdList.CreateShaderResourceView( UvMappingBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_SINT))
136 Ветка препроцессора — #if STATS
137   Вызывает check(GpuMemoryUsage == 0)
138   Записывает в GpuMemoryUsage значение BufferSize
141 Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, GpuMemoryUsage)
```

<a id="sym-369056"></a>

## FMeshUvMappingBufferProxy::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 145 · function

```
void FMeshUvMappingBufferProxy::ReleaseRHI()
```

AST · строки 145–155

```
147 Вызывает UvMappingBuffer.SafeRelease()
148 Вызывает UvMappingSrv.SafeRelease()
150 Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, GpuMemoryUsage)
152 Ветка препроцессора — #if STATS
153   Записывает в GpuMemoryUsage значение 0
```

<a id="sym-369057"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 157 · function

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase(FMeshUvMappingUsage InUsage,const TSharedPtr<FMeshUvMapping> & InUvMappingData,bool bNeedsDataImmediately)
```

AST · строки 157–165

```
158 Инициализирует — : Usage(InUsage) , UvMappingData(InUvMappingData)
161 Если (FMeshUvMapping* MappingData = UvMappingData.Get())
163   Вызывает MappingData->RegisterUser(Usage, bNeedsDataImmediately)
```

<a id="sym-369058"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 167 · function

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase(FMeshUvMappingHandleBase && Other)
```

AST · строки 167–172

```
169 Записывает в Usage значение Other.Usage
170 Записывает в UvMappingData значение Other.UvMappingData
171 Записывает в Other.UvMappingData значение nullptr
```

<a id="sym-369059"></a>

## FMeshUvMappingHandleBase::~FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 174 · function

```
FMeshUvMappingHandleBase::~FMeshUvMappingHandleBase()
```

AST · строки 174–180

```
176 Если (FMeshUvMapping* MappingData = UvMappingData.Get())
178   Вызывает MappingData->UnregisterUser(Usage)
```

<a id="sym-369060"></a>

## FMeshUvMappingHandleBase::operator =

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 182 · function

```
FMeshUvMappingHandleBase & FMeshUvMappingHandleBase::operator =(FMeshUvMappingHandleBase && Other)
```

Границы Ctags · строки 182–191

```
184 Если (this != &Other)
186   Записывает в Usage значение Other.Usage
187   Записывает в UvMappingData значение Other.UvMappingData
188   Записывает в Other.UvMappingData значение nullptr
190 Возвращает *this
```

<a id="sym-369061"></a>

## FMeshUvMappingHandleBase::operator bool

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 193 · function

```
FMeshUvMappingHandleBase::operator bool() const
```

Возвращает результат UvMappingData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–196

```
195 Возвращает UvMappingData.IsValid()
```

<a id="sym-369062"></a>

## FMeshUvMappingHandleBase::GetQuadTreeProxy

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 198 · function

```
const FMeshUvMappingBufferProxy * FMeshUvMappingHandleBase::GetQuadTreeProxy() const
```

AST · строки 198–206

```
200 Если (UvMappingData)
202   Возвращает UvMappingData->GetQuadTreeProxy()
205 Возвращает nullptr
```

<a id="sym-369063"></a>

## FMeshUvMappingHandleBase::GetUvSetIndex

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 208 · function

```
int32 FMeshUvMappingHandleBase::GetUvSetIndex() const
```

AST · строки 208–216

```
210 Если (UvMappingData)
212   Возвращает UvMappingData->UvSetIndex
215 Возвращает 0
```

<a id="sym-369064"></a>

## FMeshUvMappingHandleBase::GetLodIndex

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 218 · function

```
int32 FMeshUvMappingHandleBase::GetLodIndex() const
```

AST · строки 218–226

```
220 Если (UvMappingData)
222   Возвращает UvMappingData->LodIndex
225 Возвращает 0
```

<a id="sym-369065"></a>

## FMeshUvMappingHandleBase::PinAndInvalidateHandle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.cpp, строка 228 · function

```
void FMeshUvMappingHandleBase::PinAndInvalidateHandle()
```

Передаёт управление UvMappingData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает UvMappingData.Reset()
```

<a id="sym-369066"></a>

## FQuadTreeBuildHelper::FQuadTreeBuildHelper

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 23 · function

```
FQuadTreeBuildHelper::FQuadTreeBuildHelper(const MeshAccessorType & InMeshAccessor,int32 InUvSetIndex,FNiagaraUvQuadTree & InQuadTree)
```

AST · строки 23–28

```
24 Инициализирует — : MeshAccessor(InMeshAccessor) , UvSetIndex(InUvSetIndex) , QuadTree(InQuadTree)
27 Пустое тело функции.
```

<a id="sym-369067"></a>

## FQuadTreeBuildHelper::Build

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 30 · function

```
void FQuadTreeBuildHelper::Build()
```

AST · строки 30–51

```
32 Объявляет — const int32 TriangleCount = MeshAccessor.GetTriangleCount();
34 Цикл — for (int32 TriangleIt = 0; TriangleIt < TriangleCount; ++TriangleIt)
36   Объявляет — const FVector2D UVs[] = { MeshAccessor.GetVertexUV(TriangleIt * 3 + 0, UvSetIndex), MeshAccessor.GetVertexUV(TriangleIt * 3 + 1, UvSetIndex), MeshAccessor.GetVertexUV(TriangleIt * 3 + 2, UvSetIndex), };
44   Если (FMath::Abs((UVs[1] - UVs[0]) ^ (UVs[2] - UVs[0])) < SMALL_NUMBER)
46     Переходит к следующей итерации — continue;
49   Вызывает QuadTree.Insert(TriangleIt, FBox2D(UVs, UE_ARRAY_COUNT(UVs)))
```

<a id="sym-369068"></a>

## FQuadTreeQueryHelper::FQuadTreeQueryHelper

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 61 · function

```
FQuadTreeQueryHelper::FQuadTreeQueryHelper(const FNiagaraUvQuadTree & InQuadTree,const MeshAccessorType & InMeshAccessor,int32 InUvSetIndex)
```

AST · строки 61–66

```
62 Инициализирует — : QuadTree(InQuadTree) , MeshAccessor(InMeshAccessor) , UvSetIndex(InUvSetIndex)
65 Пустое тело функции.
```

<a id="sym-369069"></a>

## FQuadTreeQueryHelper::BuildTriangleCoordinate

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 68 · function

```
FVector FQuadTreeQueryHelper::BuildTriangleCoordinate(const FVector2D & InUv,int32 TriangleIndex) const
```

AST · строки 68–78

```
70 Объявляет — const FVector VertexUvs[] = { FVector(MeshAccessor.GetVertexUV(TriangleIndex * 3 + 0, UvSetIndex), 0.0f), FVector(MeshAccessor.GetVertexUV(TriangleIndex * 3 + 1, UvSetIndex), 0.0f), FVector(MeshAccessor.GetVertexUV(TriangleIndex * 3 + 2, UvSetIndex), 0.0f), };
77 Возвращает FMath::GetBaryCentric2D(FVector(InUv, 0.0f), VertexUvs[0], VertexUvs[1], VertexUvs[2])
```

<a id="sym-369070"></a>

## FQuadTreeQueryHelper::FindOverlappingTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 80 · function

```
void FQuadTreeQueryHelper::FindOverlappingTriangle(const FVector2D & InUv,float Tolerance,TArray<int32> & TriangleIndices) const
```

AST · строки 80–97

```
82 Объявляет — FBox2D UvBox(InUv, InUv);
84 Объявляет — TArray<int32, TInlineAllocator<32>> Elements;
85 Вызывает QuadTree.GetElements(UvBox, Elements)
87 Перебор — for (int32 TriangleIndex : Elements)
90   Объявляет — const FVector BarycentricCoord = BuildTriangleCoordinate(InUv, TriangleIndex);
92   Если ((BarycentricCoord.GetMin() > -Tolerance) && (BarycentricCoord.GetMax() < (1.0f + Tolerance)))
94     Вызывает TriangleIndices.Add(TriangleIndex)
```

<a id="sym-369071"></a>

## FQuadTreeQueryHelper::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 99 · function

```
int32 FQuadTreeQueryHelper::FindFirstTriangle(const FVector2D & InUv,float Tolerance,FVector & BarycentricCoord) const
```

AST · строки 99–119

```
101 Объявляет — int32 FoundTriangleIndex = INDEX_NONE;
103 Вызывает QuadTree.VisitElements(FBox2D(InUv, InUv), [&](int32 TriangleIndex) { // generate the barycentric coordinates using the UVs of the triangle, the result may not be in the (0,1) range FVector ElementCoord = BuildTriangleCoordinate(InUv, TriangleIndex); if ((ElementCoord.GetMin() > -Tolerance) && (ElementCoord.GetMax() < (1.0f + Tolerance))) { FoundTriangleIndex = TriangleIndex; BarycentricCoord = ElementCoord; return false; } return true; })
118 Возвращает FoundTriangleIndex
```

<a id="sym-369072"></a>

## FQuadTreeQueryHelper::FindFirstTriangle::__anon1814679b0102

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 104 · function

```
FQuadTreeQueryHelper::FindFirstTriangle::__anon1814679b0102(int32 TriangleIndex)
```

Лямбда AST · строки 104–116

```
103 Захват лямбды — [&]
106 Объявляет — FVector ElementCoord = BuildTriangleCoordinate(InUv, TriangleIndex);
108 Если ((ElementCoord.GetMin() > -Tolerance) && (ElementCoord.GetMax() < (1.0f + Tolerance)))
110   Записывает в FoundTriangleIndex значение TriangleIndex
111   Записывает в BarycentricCoord значение ElementCoord
112   Возвращает false
115 Возвращает true
```

<a id="sym-369073"></a>

## FQuadTreeQueryHelper::NormalizedAabbTriangleOverlap

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 121 · function

```
bool FQuadTreeQueryHelper::NormalizedAabbTriangleOverlap(const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 121–148

```
123 Объявляет — const FVector2D TriAabbMin = FVector2D(FMath::Min3(A.X, B.X, C.X), FMath::Min3(A.Y, B.Y, C.Y));
124 Объявляет — const FVector2D TriAabbMax = FVector2D(FMath::Max3(A.X, B.X, C.X), FMath::Max3(A.Y, B.Y, C.Y));
126 Если (TriAabbMin.GetMax() > 1.0f || TriAabbMax.GetMin() < 0.0f)
128   Возвращает false
131 Объявляет — const FVector2D TriangleEdges[] = { C - B, A - C, B - A };
133 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(TriangleEdges); ++i)
135   Объявляет — const FVector2D SeparatingAxis(-TriangleEdges[i].Y, TriangleEdges[i].X);
136   Объявляет — const double AabbSegmentMin = FMath::Min(0.0, FMath::Min3(SeparatingAxis.X, SeparatingAxis.Y, SeparatingAxis.X + SeparatingAxis.Y));
137   Объявляет — const double AabbSegmentMax = FMath::Max(0.0, FMath::Max3(SeparatingAxis.X, SeparatingAxis.Y, SeparatingAxis.X + SeparatingAxis.Y));
138   Объявляет — const double TriangleSegmentMin = FMath::Min3(FVector2D::DotProduct(A, SeparatingAxis), FVector2D::DotProduct(B, SeparatingAxis), FVector2D::DotProduct(C, SeparatingAxis));
139   Объявляет — const double TriangleSegmentMax = FMath::Max3(FVector2D::DotProduct(A, SeparatingAxis), FVector2D::DotProduct(B, SeparatingAxis), FVector2D::DotProduct(C, SeparatingAxis));
141   Если (AabbSegmentMin > TriangleSegmentMax || AabbSegmentMax < TriangleSegmentMin)
143     Возвращает false
147 Возвращает true
```

<a id="sym-369074"></a>

## FQuadTreeQueryHelper::FindFirstTriangle

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 150 · function

```
int32 FQuadTreeQueryHelper::FindFirstTriangle(const FBox2D & InUvBox,FVector & BarycentricCoord) const
```

AST · строки 150–175

```
152 Объявляет — int32 FoundTriangleIndex = INDEX_NONE;
153 Объявляет — const FVector2D NormalizeScale = FVector2D(1.0f, 1.0f) / (InUvBox.Max - InUvBox.Min);
154 Объявляет — const FVector2D NormalizeBias = FVector2D(1.0f, 1.0f) - InUvBox.Max * NormalizeScale;
155 Объявляет — const FVector UvRef = FVector(InUvBox.GetCenter(), 0.0f);
157 Вызывает QuadTree.VisitElements(InUvBox, [&](int32 TriangleIndex) { const FVector2D A = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 0, UvSetIndex); const FVector2D B = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 1, UvSetIndex); const FVector2D C = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 2, UvSetIndex); // evaluate if the triangle overlaps with the InUvBox if (!NormalizedAabbTriangleOverlap(NormalizeScale * A + NormalizeBias, NormalizeScale * B + NormalizeBias, NormalizeScale * C + NormalizeBias)) { return true; } BarycentricCoord = FMath::GetBaryCentric2D(UvRef, FVector(A, 0.0f), FVector(B, 0.0f), FVector(C, 0.0f)); FoundTriangleIndex = TriangleIndex; return false; })
174 Возвращает FoundTriangleIndex
```

<a id="sym-369075"></a>

## FQuadTreeQueryHelper::FindFirstTriangle::__anon1814679b0202

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 158 · function

```
FQuadTreeQueryHelper::FindFirstTriangle::__anon1814679b0202(int32 TriangleIndex)
```

Лямбда AST · строки 158–172

```
157 Захват лямбды — [&]
159 Объявляет — const FVector2D A = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 0, UvSetIndex);
160 Объявляет — const FVector2D B = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 1, UvSetIndex);
161 Объявляет — const FVector2D C = MeshAccessor.GetVertexUV(TriangleIndex * 3 + 2, UvSetIndex);
164 Если (!NormalizedAabbTriangleOverlap(NormalizeScale * A + NormalizeBias, NormalizeScale * B + NormalizeBias, NormalizeScale * C + NormalizeBias))
166   Возвращает true
169 Записывает в BarycentricCoord значение FMath::GetBaryCentric2D(UvRef, FVector(A, 0.0f), FVector(B, 0.0f), FVector(C, 0.0f))
170 Записывает в FoundTriangleIndex значение TriangleIndex
171 Возвращает false
```

<a id="sym-369076"></a>

## FMeshUvMappingBufferProxy::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 181 · prototype

```
void FMeshUvMappingBufferProxy::Initialize(const FMeshUvMapping & UvMappingData)
```

[Разбор связанной реализации](symbols-0370.md#sym-369054)

<a id="sym-369077"></a>

## FMeshUvMappingBufferProxy::InitRHI

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 183 · prototype

```
void FMeshUvMappingBufferProxy::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0370.md#sym-369055)

<a id="sym-369078"></a>

## FMeshUvMappingBufferProxy::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 184 · prototype

```
void FMeshUvMappingBufferProxy::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0370.md#sym-369056)

<a id="sym-369079"></a>

## FMeshUvMappingBufferProxy::GetSrv

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 186 · function

```
FShaderResourceViewRHIRef FMeshUvMappingBufferProxy::GetSrv() const
```

AST · строки 186–186

```
186 Возвращает UvMappingSrv
```

<a id="sym-369080"></a>

## FMeshUvMappingBufferProxy::GetBufferSize

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 187 · function

```
uint32 FMeshUvMappingBufferProxy::GetBufferSize() const
```

AST · строки 187–187

```
187 Возвращает UvMappingBuffer ? UvMappingBuffer->GetSize() : 0
```

<a id="sym-369081"></a>

## FMeshUvMapping::FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 202 · prototype

```
FMeshUvMapping::FMeshUvMapping(int32 InLodIndex,int32 InUvSetIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369042)

<a id="sym-369082"></a>

## FMeshUvMapping::FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 203 · prototype

```
FMeshUvMapping::FMeshUvMapping()
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-369083"></a>

## FMeshUvMapping::FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 204 · prototype

```
FMeshUvMapping::FMeshUvMapping(const FMeshUvMapping &)
```

Явное объявление · строки 204–204

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-369084"></a>

## FMeshUvMapping::~FMeshUvMapping

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 205 · prototype

```
FMeshUvMapping::~FMeshUvMapping()
```

[Разбор связанной реализации](symbols-0370.md#sym-369043)

<a id="sym-369085"></a>

## FMeshUvMapping::IsUsed

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 207 · prototype

```
bool FMeshUvMapping::IsUsed() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369049)

<a id="sym-369086"></a>

## FMeshUvMapping::CanBeDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 208 · prototype

```
bool FMeshUvMapping::CanBeDestroyed() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369050)

<a id="sym-369087"></a>

## FMeshUvMapping::RegisterUser

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 209 · prototype

```
void FMeshUvMapping::RegisterUser(FMeshUvMappingUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0370.md#sym-369051)

<a id="sym-369088"></a>

## FMeshUvMapping::UnregisterUser

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 210 · prototype

```
void FMeshUvMapping::UnregisterUser(FMeshUvMappingUsage Usage)
```

[Разбор связанной реализации](symbols-0370.md#sym-369052)

<a id="sym-369089"></a>

## FMeshUvMapping::FreezeQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 212 · prototype

```
void FMeshUvMapping::FreezeQuadTree(TResourceArray<uint8> & OutQuadTree) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369044)

<a id="sym-369090"></a>

## FMeshUvMapping::GetQuadTreeProxy

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 213 · prototype

```
const FMeshUvMappingBufferProxy * FMeshUvMapping::GetQuadTreeProxy() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369053)

<a id="sym-369091"></a>

## FMeshUvMapping::BuildQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 219 · prototype

```
void FMeshUvMapping::BuildQuadTree()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-369092"></a>

## FMeshUvMapping::ReleaseQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 220 · prototype

```
void FMeshUvMapping::ReleaseQuadTree()
```

[Разбор связанной реализации](symbols-0370.md#sym-369045)

<a id="sym-369093"></a>

## FMeshUvMapping::BuildGpuQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 222 · prototype

```
void FMeshUvMapping::BuildGpuQuadTree()
```

[Разбор связанной реализации](symbols-0370.md#sym-369046)

<a id="sym-369094"></a>

## FMeshUvMapping::ReleaseGpuQuadTree

Plugins/FX/Niagara/Source/Niagara/Private/Experimental/NiagaraMeshUvMapping.h, строка 223 · prototype

```
void FMeshUvMapping::ReleaseGpuQuadTree()
```

[Разбор связанной реализации](symbols-0370.md#sym-369047)

<a id="sym-369095"></a>

## FIspcTestNiagaraDataInterfaceVectorField::RunTest

Plugins/FX/Niagara/Source/Niagara/Private/IspcTestNiagaraDataInterfaceVectorField.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestNiagaraDataInterfaceVectorField,"Ispc.Graphics.NiagaraDataInterfaceVectorField",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestNiagaraDataInterfaceVectorField::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 15–162

```
17 Объявляет — bool InitialState = GNiagaraVectorFieldUseIspc;
19 Объявляет — FFloat16Color RepeatColor;
20 Записывает в RepeatColor.R значение FFloat16(5.f)
21 Записывает в RepeatColor.G значение FFloat16(6.f)
22 Записывает в RepeatColor.B значение FFloat16(7.f)
23 Записывает в RepeatColor.A значение FFloat16(0.f)
25 Объявляет — float InX = 10.f;
26 Объявляет — float InY = 10.f;
27 Объявляет — float InZ = 10.f;
29 Записывает в GNiagaraVectorFieldUseIspc значение true
30 Объявляет — float ISPCOutX = 0.f;
31 Объявляет — float ISPCOutY = 0.f;
32 Объявляет — float ISPCOutZ = 0.f;
34 Объявляет — TObjectPtr<UNiagaraDataInterfaceVectorField> VectorField = NewObject<UNiagaraDataInterfaceVectorField>();
35 Объявляет — TObjectPtr<UVectorFieldStatic> StaticField = NewObject<UVectorFieldStatic>();
36 Если (!IsValid(VectorField) || !IsValid(StaticField))
38   Возвращает false
41 Записывает в StaticField->SizeX значение 10
42 Записывает в StaticField->SizeY значение 10
43 Записывает в StaticField->SizeZ значение 10
44 Записывает в StaticField->Intensity значение 10.f
45 Записывает в StaticField->Bounds значение FBox(FVector(10.f), FVector(50.f))
47 Вызывает StaticField->InitResource()
48 Записывает в StaticField->bAllowCPUAccess значение true
51 Объявляет — const uint32 VectorCount = (StaticField->SizeX * StaticField->SizeY * StaticField->SizeZ);
52 Объявляет — const uint32 DestBufferSize = VectorCount * sizeof(FFloat16Color);
53 Вызывает StaticField->SourceData.Lock(LOCK_READ_WRITE)
54 Операция — FFloat16Color* RESTRICT DestValues = (FFloat16Color*)StaticField->SourceData.Realloc((int64)DestBufferSize)
55 Цикл — for (uint32 VectorIndex = 0; VectorIndex < VectorCount; ++VectorIndex)
57   Записывает в *DestValues значение RepeatColor
58   Операция — DestValues++
60 Вызывает StaticField->SourceData.Unlock()
62 Вызывает StaticField->UpdateCPUData(true)
63 Записывает в VectorField->Field значение StaticField
70 Объявляет — FVectorVMExternalFunctionContext FunctionContext;
71 Вызывает FMemory::Memset(&FunctionContext, 0, sizeof(FunctionContext))
72 Объявляет — const int32 RegisterCount = 6;
73 Записывает в FunctionContext.RegReadCount значение 0
74 Записывает в FunctionContext.NumInstances значение 1
75 Записывает в FunctionContext.NumRegisters значение RegisterCount
76 Записывает в FunctionContext.PerInstanceFnInstanceIdx значение 0
77 Объявляет — float* Values[RegisterCount];
78 Записывает в Values[0] значение &InX
79 Записывает в Values[1] значение &InY
80 Записывает в Values[2] значение &InZ
81 Записывает в Values[3] значение &ISPCOutX
82 Записывает в Values[4] значение &ISPCOutY
83 Записывает в Values[5] значение &ISPCOutZ
84 Объявляет — float** ValuePtr = Values;
85 Записывает в FunctionContext.RegisterData значение (uint32**)ValuePtr
86 Объявляет — uint8 IncJunk[RegisterCount] = { 0, 1, 2, 3, 4, 5 };
87 Объявляет — uint16 VecJunk[RegisterCount] = { 0, 1, 2, 3, 4, 5 };
88 Записывает в FunctionContext.RegInc значение IncJunk
89 Вызывает VectorField->SampleVectorField(FunctionContext)
92 Записывает в GNiagaraVectorFieldUseIspc значение false
93 Объявляет — float CPPOutX = 0.f;
94 Объявляет — float CPPOutY = 0.f;
95 Объявляет — float CPPOutZ = 0.f;
97 Объявляет — TObjectPtr<UNiagaraDataInterfaceVectorField> VectorField = NewObject<UNiagaraDataInterfaceVectorField>();
98 Объявляет — TObjectPtr<UVectorFieldStatic> StaticField = NewObject<UVectorFieldStatic>();
99 Если (!IsValid(VectorField) || !IsValid(StaticField))
101   Возвращает false
104 Записывает в StaticField->SizeX значение 10
105 Записывает в StaticField->SizeY значение 10
106 Записывает в StaticField->SizeZ значение 10
107 Записывает в StaticField->Intensity значение 10.f
108 Записывает в StaticField->Bounds значение FBox(FVector(10.f), FVector(50.f))
110 Вызывает StaticField->InitResource()
111 Записывает в StaticField->bAllowCPUAccess значение true
114 Объявляет — const uint32 VectorCount = (StaticField->SizeX * StaticField->SizeY * StaticField->SizeZ);
115 Объявляет — const uint32 DestBufferSize = VectorCount * sizeof(FFloat16Color);
116 Вызывает StaticField->SourceData.Lock(LOCK_READ_WRITE)
117 Операция — FFloat16Color* RESTRICT DestValues = (FFloat16Color*)StaticField->SourceData.Realloc((int64)DestBufferSize)
118 Цикл — for (uint32 VectorIndex = 0; VectorIndex < VectorCount; ++VectorIndex)
120   Записывает в *DestValues значение RepeatColor
121   Операция — DestValues++
123 Вызывает StaticField->SourceData.Unlock()
125 Вызывает StaticField->UpdateCPUData(true)
126 Записывает в VectorField->Field значение StaticField
133 Объявляет — FVectorVMExternalFunctionContext FunctionContext;
134 Вызывает FMemory::Memset(&FunctionContext, 0, sizeof(FunctionContext))
135 Объявляет — const int32 RegisterCount = 6;
136 Записывает в FunctionContext.RegReadCount значение 0
137 Записывает в FunctionContext.NumInstances значение 1
138 Записывает в FunctionContext.NumRegisters значение RegisterCount
139 Записывает в FunctionContext.PerInstanceFnInstanceIdx значение 0
140 Объявляет — float* Values[RegisterCount];
141 Записывает в Values[0] значение &InX
142 Записывает в Values[1] значение &InY
143 Записывает в Values[2] значение &InZ
144 Записывает в Values[3] значение &CPPOutX
145 Записывает в Values[4] значение &CPPOutY
146 Записывает в Values[5] значение &CPPOutZ
147 Объявляет — float** ValuePtr = Values;
148 Записывает в FunctionContext.RegisterData значение (uint32**)ValuePtr
149 Объявляет — uint8 IncJunk[RegisterCount] = { 0, 1, 2, 3, 4, 5 };
150 Объявляет — uint16 VecJunk[RegisterCount] = { 0, 1, 2, 3, 4, 5 };
151 Записывает в FunctionContext.RegInc значение IncJunk
152 Вызывает VectorField->SampleVectorField(FunctionContext)
155 Записывает в GNiagaraVectorFieldUseIspc значение InitialState
157 Вызывает TestEqual(TEXT("X"), ISPCOutX, CPPOutX)
158 Вызывает TestEqual(TEXT("Y"), ISPCOutY, CPPOutY)
159 Вызывает TestEqual(TEXT("Z"), ISPCOutZ, CPPOutZ)
161 Возвращает true
```

<a id="sym-369096"></a>

## UMovieSceneNiagaraSystemSpawnSection::UMovieSceneNiagaraSystemSpawnSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 8 · function

```
UMovieSceneNiagaraSystemSpawnSection::UMovieSceneNiagaraSystemSpawnSection()
```

AST · строки 8–16

```
10 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
11 Записывает в SectionStartBehavior значение ENiagaraSystemSpawnSectionStartBehavior::Activate
12 Записывает в SectionEvaluateBehavior значение ENiagaraSystemSpawnSectionEvaluateBehavior::ActivateIfInactive
13 Записывает в SectionEndBehavior значение ENiagaraSystemSpawnSectionEndBehavior::SetSystemInactive
14 Записывает в AgeUpdateMode значение ENiagaraAgeUpdateMode::TickDeltaTime
15 Записывает в bAllowScalability значение false
```

<a id="sym-369097"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionStartBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 18 · function

```
ENiagaraSystemSpawnSectionStartBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionStartBehavior() const
```

AST · строки 18–21

```
20 Возвращает SectionStartBehavior
```

<a id="sym-369098"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionStartBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 23 · function

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionStartBehavior(ENiagaraSystemSpawnSectionStartBehavior InBehavior)
```

Выполняет присваивание SectionStartBehavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в SectionStartBehavior значение InBehavior
```

<a id="sym-369099"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionEvaluateBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 28 · function

```
ENiagaraSystemSpawnSectionEvaluateBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionEvaluateBehavior() const
```

AST · строки 28–31

```
30 Возвращает SectionEvaluateBehavior
```

<a id="sym-369100"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionEvaluateBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 33 · function

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionEvaluateBehavior(ENiagaraSystemSpawnSectionEvaluateBehavior InBehavior)
```

Выполняет присваивание SectionEvaluateBehavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в SectionEvaluateBehavior значение InBehavior
```

<a id="sym-369101"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionEndBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 38 · function

```
ENiagaraSystemSpawnSectionEndBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionEndBehavior() const
```

AST · строки 38–41

```
40 Возвращает SectionEndBehavior
```

<a id="sym-369102"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionEndBehavior

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 43 · function

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionEndBehavior(ENiagaraSystemSpawnSectionEndBehavior InBehavior)
```

Выполняет присваивание SectionEndBehavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в SectionEndBehavior значение InBehavior
```

<a id="sym-369103"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 49 · function

```
ENiagaraAgeUpdateMode UMovieSceneNiagaraSystemSpawnSection::GetAgeUpdateMode() const
```

AST · строки 49–52

```
51 Возвращает AgeUpdateMode
```

<a id="sym-369104"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 54 · function

```
void UMovieSceneNiagaraSystemSpawnSection::SetAgeUpdateMode(ENiagaraAgeUpdateMode InMode)
```

Выполняет присваивание AgeUpdateMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в AgeUpdateMode значение InMode
```

<a id="sym-369105"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 59 · function

```
bool UMovieSceneNiagaraSystemSpawnSection::GetAllowScalability() const
```

AST · строки 59–62

```
61 Возвращает bAllowScalability
```

<a id="sym-369106"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemSpawnSection.cpp, строка 64 · function

```
void UMovieSceneNiagaraSystemSpawnSection::SetAllowScalability(bool bInAllowScalability)
```

Выполняет присваивание bAllowScalability из bInAllowScalability. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в bAllowScalability значение bInAllowScalability
```

<a id="sym-369107"></a>

## UMovieSceneNiagaraSystemTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 14 · function

```
bool UMovieSceneNiagaraSystemTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 14–17

```
16 Возвращает SectionClass == UMovieSceneNiagaraSystemSpawnSection::StaticClass()
```

<a id="sym-369108"></a>

## UMovieSceneNiagaraSystemTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 19 · function

```
UMovieSceneSection * UMovieSceneNiagaraSystemTrack::CreateNewSection()
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneNiagaraSystemSpawnSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-369109"></a>

## UMovieSceneNiagaraSystemTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 24 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraSystemTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

Возвращает результат FMovieSceneEvalTemplatePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369110"></a>

## UMovieSceneNiagaraSystemTrack::PostCompile

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 29 · function

```
void UMovieSceneNiagaraSystemTrack::PostCompile(FMovieSceneEvaluationTrack & OutTrack,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 29–40

```
31 Объявляет — TObjectPtr<UMovieSceneSection> const* SpawnSectionPtr = Sections.FindByPredicate([](const UMovieSceneSection* Section) { return Section->GetClass() == UMovieSceneNiagaraSystemSpawnSection::StaticClass(); });
32 Если (SpawnSectionPtr != nullptr)
34   Объявляет — UMovieSceneNiagaraSystemSpawnSection* SpawnSection = CastChecked<UMovieSceneNiagaraSystemSpawnSection>(*SpawnSectionPtr);
35   Вызывает OutTrack.SetTrackImplementation(FMovieSceneNiagaraSystemTrackImplementation( SpawnSection->GetInclusiveStartFrame(), SpawnSection->GetExclusiveEndFrame(), SpawnSection->GetSectionStartBehavior(), SpawnSection->GetSectionEvaluateBehavior(), SpawnSection->GetSectionEndBehavior(), SpawnSection->GetAgeUpdateMode(), SpawnSection->GetAllowScalability()))
```

<a id="sym-369111"></a>

## UMovieSceneNiagaraSystemTrack::PostCompile::__anonf5e36ffa0102

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 31 · function

```
UMovieSceneNiagaraSystemTrack::PostCompile::__anonf5e36ffa0102(const UMovieSceneSection* Section)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает Section->GetClass() == UMovieSceneNiagaraSystemSpawnSection::StaticClass()
```

<a id="sym-369112"></a>

## UMovieSceneNiagaraSystemTrack::PopulateEvaluationTree

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrack.cpp, строка 42 · function

```
bool UMovieSceneNiagaraSystemTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

AST · строки 42–49

```
44 Объявляет — UMovieSceneNiagaraSystemTrack* This = const_cast<UMovieSceneNiagaraSystemTrack*>(this);
46 Вызывает OutData.Add(TRange<FFrameNumber>::All(), FMovieSceneTrackEvaluationData::FromTrack(This))
48 Возвращает true
```

<a id="sym-369113"></a>

## FPreAnimatedNiagaraComponentToken::FPreAnimatedNiagaraComponentToken

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 21 · function

```
FPreAnimatedNiagaraComponentToken::FPreAnimatedNiagaraComponentToken(bool bInComponentIsActive,bool bInComponentForceSolo,bool bInComponentRenderingEnabled,TOptional<ENiagaraExecutionState> InSystemInstanceExecutionState,ENiagaraAgeUpdateMode InComponentAgeUpdateMode,bool bInComponentAllowScalability,float InComponentSeekDelta,float InComponentDesiredAge,bool bInComponentLockDesiredAgeDeltaTimeToSeekDelta)
```

AST · строки 21–41

```
32 Инициализирует — : bComponentIsActive(bInComponentIsActive) , bComponentForceSolo(bInComponentForceSolo) , bComponentRenderingEnabled(bInComponentRenderingEnabled) , SystemInstanceExecutionState(InSystemInstanceExecutionState) , ComponentAgeUpdateMode(InComponentAgeUpdateMode) , bComponentAllowScalability(bInComponentAllowScalability) , ComponentSeekDelta(InComponentSeekDelta) , ComponentDesiredAge(InComponentDesiredAge) , bComponentLockDesiredAgeDeltaTimeToSeekDelta(bInComponentLockDesiredAgeDeltaTimeToSeekDelta)
41 Пустое тело функции.
```

<a id="sym-369114"></a>

## FPreAnimatedNiagaraComponentToken::RestoreState

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 43 · function

```
void FPreAnimatedNiagaraComponentToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 43–77

```
45 Объявляет — UNiagaraComponent* NiagaraComponent = CastChecked<UNiagaraComponent>(&InObject);
46 Если (bComponentIsActive)
48   Вызывает NiagaraComponent->Activate()
50 Иначе
53   Если (auto SystemInstanceController = NiagaraComponent->GetSystemInstanceController())
55     Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetSystem)
57   Вызывает NiagaraComponent->Deactivate()
59 Вызывает NiagaraComponent->SetForceSolo(bComponentForceSolo)
60 Вызывает NiagaraComponent->SetRenderingEnabled(bComponentRenderingEnabled)
61 Вызывает NiagaraComponent->SetAgeUpdateMode(ComponentAgeUpdateMode)
62 Вызывает NiagaraComponent->SetAllowScalability(bComponentAllowScalability)
63 Вызывает NiagaraComponent->SetSeekDelta(ComponentSeekDelta)
64 Вызывает NiagaraComponent->SetDesiredAge(ComponentDesiredAge)
65 Вызывает NiagaraComponent->SetAllowScalability(bComponentAllowScalability)
66 Вызывает NiagaraComponent->SetLockDesiredAgeDeltaTimeToSeekDelta(bComponentLockDesiredAgeDeltaTimeToSeekDelta)
69 Если (SystemInstanceExecutionState.IsSet())
72   Если (auto SystemInstanceController = NiagaraComponent->GetSystemInstanceController())
74     Вызывает SystemInstanceController->SetRequestedExecutionState_Deferred(SystemInstanceExecutionState.GetValue())
```

<a id="sym-369115"></a>

## FPreAnimatedNiagaraComponentTokenProducer::CacheExistingState

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 92 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedNiagaraComponentTokenProducer::CacheExistingState(UObject & InObject) const
```

AST · строки 92–107

```
94 Объявляет — UNiagaraComponent* NiagaraComponent = CastChecked<UNiagaraComponent>(&InObject);
96 Объявляет — FNiagaraSystemInstanceControllerPtr SystemInstanceController = NiagaraComponent->GetSystemInstanceController();
97 Возвращает FPreAnimatedNiagaraComponentToken( NiagaraComponent->IsActive(), NiagaraComponent->GetForceSolo(), NiagaraComponent->GetRenderingEnabled(), SystemInstanceController.IsValid() ? SystemInstanceController->GetRequestedExecutionState() : TOptional<ENiagaraExecutionState>(), NiagaraComponent->GetAgeUpdateMode(), NiagaraComponent->GetAllowScalability(), NiagaraComponent->GetSeekDelta(), NiagaraComponent->GetDesiredAge(), NiagaraComponent->GetLockDesiredAgeDeltaTimeToSeekDelta())
```

<a id="sym-369116"></a>

## FNiagaraSystemUpdateDesiredAgeExecutionToken::FNiagaraSystemUpdateDesiredAgeExecutionToken

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 112 · function

```
FNiagaraSystemUpdateDesiredAgeExecutionToken::FNiagaraSystemUpdateDesiredAgeExecutionToken(FFrameNumber InSpawnSectionStartFrame,FFrameNumber InSpawnSectionEndFrame,ENiagaraSystemSpawnSectionStartBehavior InSpawnSectionStartBehavior,ENiagaraSystemSpawnSectionEvaluateBehavior InSpawnSectionEvaluateBehavior,ENiagaraSystemSpawnSectionEndBehavior InSpawnSectionEndBehavior,ENiagaraAgeUpdateMode InAgeUpdateMode,bool bInAllowScalability)
```

AST · строки 112–123

```
116 Инициализирует — : SpawnSectionStartFrame(InSpawnSectionStartFrame) , SpawnSectionEndFrame(InSpawnSectionEndFrame) , SpawnSectionStartBehavior(InSpawnSectionStartBehavior) , SpawnSectionEvaluateBehavior(InSpawnSectionEvaluateBehavior) , SpawnSectionEndBehavior(InSpawnSectionEndBehavior) , AgeUpdateMode(InAgeUpdateMode) , bAllowScalability(bInAllowScalability)
123 Пустое тело функции.
```

<a id="sym-369117"></a>

## FNiagaraSystemUpdateDesiredAgeExecutionToken::Execute

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 125 · function

```
void FNiagaraSystemUpdateDesiredAgeExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 125–248

```
127 Перебор — for (TWeakObjectPtr<> Object : Player.FindBoundObjects(Operand))
129   Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(Object);
130   Если (!NiagaraComponent)
132     Переходит к следующей итерации — continue;
136   Объявляет — static FMovieSceneAnimTypeID TypeID = TMovieSceneAnimTypeID<FNiagaraSystemUpdateDesiredAgeExecutionToken, 0>();
138   Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, PersistentData.GetTrackKey(), true);
139   Вызывает Player.PreAnimatedState.SavePreAnimatedState(*NiagaraComponent, TypeID, FPreAnimatedNiagaraComponentTokenProducer())
142   Вызывает NiagaraComponent->SetForceSolo(true)
143   Вызывает NiagaraComponent->SetAgeUpdateMode(AgeUpdateMode)
144   Вызывает NiagaraComponent->SetAllowScalability(bAllowScalability)
146   Объявляет — UMovieSceneSequence* MovieSceneSequence = Player.GetEvaluationTemplate().GetSequence(Operand.SequenceID);
147   Если (MovieSceneSequence != nullptr)
149     Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
150     Если (MovieScene != nullptr)
152       Вызывает NiagaraComponent->SetSeekDelta((float)MovieScene->GetDisplayRate().Denominator / MovieScene->GetDisplayRate().Numerator)
153       Вызывает NiagaraComponent->SetLockDesiredAgeDeltaTimeToSeekDelta(MovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked)
157   Объявляет — FNiagaraSystemInstanceControllerPtr SystemInstanceController = NiagaraComponent->GetSystemInstanceController();
159   Если (Context.GetTime() < SpawnSectionStartFrame)
161     Если (SpawnSectionStartBehavior == ENiagaraSystemSpawnSectionStartBehavior::Activate)
163       Если (NiagaraComponent->IsActive())
166         Вызывает NiagaraComponent->DeactivateImmediate()
167         Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid())
169           Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
174   Иначе
174     Если (Context.GetRange().Overlaps(TRange<FFrameTime>(FFrameTime(SpawnSectionStartFrame))))
176       Если (SpawnSectionStartBehavior == ENiagaraSystemSpawnSectionStartBehavior::Activate)
178         Если (NiagaraComponent->IsActive())
181           Вызывает NiagaraComponent->DeactivateImmediate()
182           Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid())
184             Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
187         Вызывает NiagaraComponent->Activate()
188         Записывает в SystemInstanceController значение NiagaraComponent->GetSystemInstanceController()
191     Иначе
191       Если (Context.GetTime() < SpawnSectionEndFrame)
193         Если (SpawnSectionEvaluateBehavior == ENiagaraSystemSpawnSectionEvaluateBehavior::ActivateIfInactive)
195           Если (NiagaraComponent->IsActive() == false)
197             Вызывает NiagaraComponent->Activate()
198             Записывает в SystemInstanceController значение NiagaraComponent->GetSystemInstanceController()
202           Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid())
204             Вызывает SystemInstanceController->SetRequestedExecutionState_Deferred(ENiagaraExecutionState::Active)
208       Иначе
210         Если (SpawnSectionEndBehavior == ENiagaraSystemSpawnSectionEndBehavior::SetSystemInactive)
213           Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid())
215             Вызывает SystemInstanceController->SetRequestedExecutionState_Deferred(ENiagaraExecutionState::Inactive)
218         Иначе
218           Если (SpawnSectionEndBehavior == ENiagaraSystemSpawnSectionEndBehavior::Deactivate)
220             Если (NiagaraComponent->IsActive())
223               Вызывает NiagaraComponent->DeactivateImmediate()
224               Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid())
226                 Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
232   Объявляет — bool bRenderingEnabled = Context.IsPreRoll() == false;
233   Вызывает NiagaraComponent->SetRenderingEnabled(bRenderingEnabled)
235   Если (SystemInstanceController.IsValid() && SystemInstanceController->IsValid() && SystemInstanceController->IsComplete() == false)
237     Объявляет — const float DesiredAge = FMath::RoundToFloat(static_cast<float>(Context.GetFrameRate().AsSeconds(Context.GetTime() - SpawnSectionStartFrame)) * MinAgeResolution) / MinAgeResolution;
238     Если (DesiredAge >= 0)
243       Объявляет — const float FrameOffset = NiagaraComponent->GetLockDesiredAgeDeltaTimeToSeekDelta() ? (NiagaraComponent->GetSeekDelta() / 4.0f) : 0.0f;
244       Вызывает NiagaraComponent->SetDesiredAge(DesiredAge + FrameOffset)
```

<a id="sym-369118"></a>

## FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 262 · function

```
FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation(FFrameNumber InSpawnSectionStartFrame,FFrameNumber InSpawnSectionEndFrame,ENiagaraSystemSpawnSectionStartBehavior InSpawnSectionStartBehavior,ENiagaraSystemSpawnSectionEvaluateBehavior InSpawnSectionEvaluateBehavior,ENiagaraSystemSpawnSectionEndBehavior InSpawnSectionEndBehavior,ENiagaraAgeUpdateMode InAgeUpdateMode,bool bInAllowScalability)
```

AST · строки 262–275

```
266 Инициализирует — : SpawnSectionStartFrame(InSpawnSectionStartFrame) , SpawnSectionEndFrame(InSpawnSectionEndFrame) , SpawnSectionStartBehavior(InSpawnSectionStartBehavior) , SpawnSectionEvaluateBehavior(InSpawnSectionEvaluateBehavior) , SpawnSectionEndBehavior(InSpawnSectionEndBehavior) , AgeUpdateMode(InAgeUpdateMode) , bAllowScalability(bInAllowScalability)
274 Пустое тело функции.
```

<a id="sym-369119"></a>

## FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 277 · function

```
FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation()
```

AST · строки 277–286

```
278 Инициализирует — : SpawnSectionStartFrame(FFrameNumber()) , SpawnSectionEndFrame(FFrameNumber()) , SpawnSectionStartBehavior(ENiagaraSystemSpawnSectionStartBehavior::Activate) , SpawnSectionEvaluateBehavior(ENiagaraSystemSpawnSectionEvaluateBehavior::None) , SpawnSectionEndBehavior(ENiagaraSystemSpawnSectionEndBehavior::SetSystemInactive) , AgeUpdateMode(ENiagaraAgeUpdateMode::TickDeltaTime) , bAllowScalability(false)
285 Пустое тело функции.
```

<a id="sym-369120"></a>

## FMovieSceneNiagaraSystemTrackImplementation::Evaluate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.cpp, строка 288 · function

```
void FMovieSceneNiagaraSystemTrackImplementation::Evaluate(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 288–302

```
290 Вызывает ExecutionTokens.SetContext(Context)
293 Объявляет — FMovieSceneSharedDataId TokenID = UMovieSceneNiagaraSystemTrack::SharedDataId;
294 Объявляет — FNiagaraSharedMarkerToken* SharedCacheToken = static_cast<FNiagaraSharedMarkerToken*>(ExecutionTokens.FindShared(TokenID));
295 Если (SharedCacheToken == nullptr || !SharedCacheToken->BoundObjectIDs.Contains(Operand.ObjectBindingID))
297   Вызывает ExecutionTokens.Add(FNiagaraSystemUpdateDesiredAgeExecutionToken( SpawnSectionStartFrame, SpawnSectionEndFrame, SpawnSectionStartBehavior, SpawnSectionEvaluateBehavior, SpawnSectionEndBehavior, AgeUpdateMode, bAllowScalability))
```

<a id="sym-369121"></a>

## FMovieSceneNiagaraSystemTrackTemplate::FMovieSceneNiagaraSystemTrackTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 20 · function

```
FMovieSceneNiagaraSystemTrackTemplate::FMovieSceneNiagaraSystemTrackTemplate()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-369122"></a>

## FMovieSceneNiagaraSystemTrackTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraSystemTrackTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369123"></a>

## FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 32 · prototype

```
FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation()
```

[Разбор связанной реализации](symbols-0370.md#sym-369119)

<a id="sym-369124"></a>

## FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 33 · prototype

```
FMovieSceneNiagaraSystemTrackImplementation::FMovieSceneNiagaraSystemTrackImplementation(FFrameNumber InSpawnSectionStartFrame,FFrameNumber InSpawnSectionEndFrame,ENiagaraSystemSpawnSectionStartBehavior InSectionStartBehavior,ENiagaraSystemSpawnSectionEvaluateBehavior InSectionEvaluateBehavior,ENiagaraSystemSpawnSectionEndBehavior InSectionEndBehavior,ENiagaraAgeUpdateMode InAgeUpdateMode,bool bInAllowScalability)
```

[Разбор связанной реализации](symbols-0370.md#sym-369118)

<a id="sym-369125"></a>

## FMovieSceneNiagaraSystemTrackImplementation::SetupOverrides

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 38 · function

```
void FMovieSceneNiagaraSystemTrackImplementation::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами CustomEvaluateFlag. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает EnableOverrides(CustomEvaluateFlag)
```

<a id="sym-369126"></a>

## FMovieSceneNiagaraSystemTrackImplementation::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 44 · function

```
UScriptStruct & FMovieSceneNiagaraSystemTrackImplementation::GetScriptStructImpl() const
```

Границы Ctags · строки 44–44

```
44 Возвращает *StaticStruct()
```

<a id="sym-369127"></a>

## FMovieSceneNiagaraSystemTrackImplementation::Evaluate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraSystemTrackTemplate.h, строка 45 · prototype

```
void FMovieSceneNiagaraSystemTrackImplementation::Evaluate(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369120)

<a id="sym-369128"></a>

## UMovieSceneNiagaraTrack::AddSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 7 · function

```
void UMovieSceneNiagaraTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает Sections.Add(&Section)
```

<a id="sym-369129"></a>

## UMovieSceneNiagaraTrack::GetAllSections

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 12 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraTrack::GetAllSections() const
```

Границы Ctags · строки 12–15

```
14 Возвращает Sections
```

<a id="sym-369130"></a>

## UMovieSceneNiagaraTrack::HasSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 17 · function

```
bool UMovieSceneNiagaraTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Sections.Contains(&Section)
```

<a id="sym-369131"></a>

## UMovieSceneNiagaraTrack::IsEmpty

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 22 · function

```
bool UMovieSceneNiagaraTrack::IsEmpty() const
```

AST · строки 22–25

```
24 Возвращает Sections.Num() == 0
```

<a id="sym-369132"></a>

## UMovieSceneNiagaraTrack::RemoveAllAnimationData

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 27 · function

```
void UMovieSceneNiagaraTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Sections.Empty()
```

<a id="sym-369133"></a>

## UMovieSceneNiagaraTrack::RemoveSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 32 · function

```
void UMovieSceneNiagaraTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Sections.Remove(&Section)
```

<a id="sym-369134"></a>

## UMovieSceneNiagaraTrack::RemoveSectionAt

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/MovieSceneNiagaraTrack.cpp, строка 37 · function

```
void UMovieSceneNiagaraTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-369135"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.cpp, строка 8 · function

```
FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-369136"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.cpp, строка 12 · function

```
FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneBoolChannel & InBoolChannel)
```

AST · строки 12–16

```
13 Инициализирует — : FMovieSceneNiagaraParameterSectionTemplate(InParameter) , BoolChannel(InBoolChannel)
15 Пустое тело функции.
```

<a id="sym-369137"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.cpp, строка 18 · function

```
void FMovieSceneNiagaraBoolParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

AST · строки 18–31

```
20 Объявляет — FNiagaraBool AnimatedNiagaraValue;
21 Вызывает FMemory::Memcpy(&AnimatedNiagaraValue, InCurrentValueData.GetData(), sizeof(FNiagaraBool))
23 Объявляет — bool AnimatedValue;
24 Если (BoolChannel.Evaluate(InTime, AnimatedValue))
26   Вызывает AnimatedNiagaraValue.SetValue(AnimatedValue)
29 Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FNiagaraBool))
30 Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedNiagaraValue, sizeof(FNiagaraBool))
```

<a id="sym-369138"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.h, строка 18 · prototype

```
FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369135)

<a id="sym-369139"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.h, строка 20 · prototype

```
FMovieSceneNiagaraBoolParameterSectionTemplate::FMovieSceneNiagaraBoolParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneBoolChannel & InBoolChannel)
```

[Разбор связанной реализации](symbols-0370.md#sym-369136)

<a id="sym-369140"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraBoolParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369141"></a>

## FMovieSceneNiagaraBoolParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraBoolParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369137)

<a id="sym-369142"></a>

## UMovieSceneNiagaraBoolParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.cpp, строка 12 · function

```
bool UMovieSceneNiagaraBoolParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 12–15

```
14 Возвращает SectionClass == UMovieSceneBoolSection::StaticClass()
```

<a id="sym-369143"></a>

## UMovieSceneNiagaraBoolParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.cpp, строка 17 · function

```
UMovieSceneSection * UMovieSceneNiagaraBoolParameterTrack::CreateNewSection()
```

AST · строки 17–20

```
19 Возвращает NewObject<UMovieSceneBoolSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-369144"></a>

## UMovieSceneNiagaraBoolParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.cpp, строка 22 · function

```
void UMovieSceneNiagaraBoolParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 22–32

```
24 Объявляет — UMovieSceneBoolSection* BoolSection = Cast<UMovieSceneBoolSection>(Section);
25 Если (ensureMsgf(BoolSection != nullptr, TEXT("Section must be a bool section.")) && ensureMsgf(DefaultValueData.Num() == sizeof(FNiagaraBool), TEXT("DefaultValueData must be a FNiagaraBool.")))
27   Объявляет — FMovieSceneChannelProxy& BoolChannelProxy = BoolSection->GetChannelProxy();
28   Объявляет — FNiagaraBool DefaultValue;
29   Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(FNiagaraBool))
30   Вызывает SetChannelDefault(BoolChannelProxy, BoolSection->GetChannel(), DefaultValue.GetValue())
```

<a id="sym-369145"></a>

## UMovieSceneNiagaraBoolParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.cpp, строка 34 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraBoolParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 34–42

```
36 Объявляет — const UMovieSceneBoolSection* BoolSection = Cast<UMovieSceneBoolSection>(&InSection);
37 Если (BoolSection != nullptr)
39   Возвращает FMovieSceneNiagaraBoolParameterSectionTemplate(GetParameter(), BoolSection->GetChannel())
41 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369146"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.cpp, строка 8 · function

```
FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-369147"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.cpp, строка 12 · function

```
FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneFloatChannel & InRedChannel,const FMovieSceneFloatChannel & InGreenChannel,const FMovieSceneFloatChannel & InBlueChannel,const FMovieSceneFloatChannel & InAlphaChannel)
```

AST · строки 12–19

```
13 Инициализирует — : FMovieSceneNiagaraParameterSectionTemplate(InParameter) , RedChannel(InRedChannel) , GreenChannel(InGreenChannel) , BlueChannel(InBlueChannel) , AlphaChannel(InAlphaChannel)
18 Пустое тело функции.
```

<a id="sym-369148"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.cpp, строка 21 · function

```
void FMovieSceneNiagaraColorParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

AST · строки 21–33

```
23 Объявляет — FLinearColor AnimatedValue;
24 Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FLinearColor))
26 Вызывает RedChannel.Evaluate(InTime, AnimatedValue.R)
27 Вызывает GreenChannel.Evaluate(InTime, AnimatedValue.G)
28 Вызывает BlueChannel.Evaluate(InTime, AnimatedValue.B)
29 Вызывает AlphaChannel.Evaluate(InTime, AnimatedValue.A)
31 Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FLinearColor))
32 Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FLinearColor))
```

<a id="sym-369149"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.h, строка 18 · prototype

```
FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369146)

<a id="sym-369150"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.h, строка 20 · prototype

```
FMovieSceneNiagaraColorParameterSectionTemplate::FMovieSceneNiagaraColorParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneFloatChannel & InRedChannel,const FMovieSceneFloatChannel & InGreenChannel,const FMovieSceneFloatChannel & InBlueChannel,const FMovieSceneFloatChannel & InAlphaChannel)
```

[Разбор связанной реализации](symbols-0370.md#sym-369147)

<a id="sym-369151"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraColorParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369152"></a>

## FMovieSceneNiagaraColorParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraColorParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369148)

<a id="sym-369153"></a>

## UMovieSceneNiagaraColorParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.cpp, строка 11 · function

```
bool UMovieSceneNiagaraColorParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 11–14

```
13 Возвращает SectionClass == UMovieSceneColorSection::StaticClass()
```

<a id="sym-369154"></a>

## UMovieSceneNiagaraColorParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneNiagaraColorParameterTrack::CreateNewSection()
```

AST · строки 16–19

```
18 Возвращает NewObject<UMovieSceneColorSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-369155"></a>

## UMovieSceneNiagaraColorParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.cpp, строка 21 · function

```
void UMovieSceneNiagaraColorParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 21–35

```
23 Объявляет — UMovieSceneColorSection* ColorSection = Cast<UMovieSceneColorSection>(Section);
24 Если (ensureMsgf(ColorSection != nullptr, TEXT("Section must be a color section.")) && ensureMsgf(DefaultValueData.Num() == sizeof(FLinearColor), TEXT("DefaultValueData must be a FLinearColor.")))
26   Объявляет — FLinearColor DefaultValue;
27   Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(FLinearColor))
29   Объявляет — FMovieSceneChannelProxy& ColorChannelProxy = ColorSection->GetChannelProxy();
30   Вызывает SetChannelDefault(ColorChannelProxy, ColorSection->GetRedChannel(), DefaultValue.R)
31   Вызывает SetChannelDefault(ColorChannelProxy, ColorSection->GetGreenChannel(), DefaultValue.G)
32   Вызывает SetChannelDefault(ColorChannelProxy, ColorSection->GetBlueChannel(), DefaultValue.B)
33   Вызывает SetChannelDefault(ColorChannelProxy, ColorSection->GetAlphaChannel(), DefaultValue.A)
```

<a id="sym-369156"></a>

## UMovieSceneNiagaraColorParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.cpp, строка 37 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraColorParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 37–45

```
39 Объявляет — const UMovieSceneColorSection* ColorSection = Cast<UMovieSceneColorSection>(&InSection);
40 Если (ColorSection != nullptr)
42   Возвращает FMovieSceneNiagaraColorParameterSectionTemplate(GetParameter(), ColorSection->GetRedChannel(), ColorSection->GetGreenChannel(), ColorSection->GetBlueChannel(), ColorSection->GetAlphaChannel())
44 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369157"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.cpp, строка 8 · function

```
FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-369158"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.cpp, строка 12 · function

```
FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneFloatChannel & InFloatChannel)
```

AST · строки 12–16

```
13 Инициализирует — : FMovieSceneNiagaraParameterSectionTemplate(InParameter) , FloatChannel(InFloatChannel)
15 Пустое тело функции.
```

<a id="sym-369159"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.cpp, строка 18 · function

```
void FMovieSceneNiagaraFloatParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

AST · строки 18–27

```
20 Объявляет — FNiagaraFloat AnimatedValue;
21 Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FNiagaraFloat))
23 Вызывает FloatChannel.Evaluate(InTime, AnimatedValue.Value)
25 Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FNiagaraFloat))
26 Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FNiagaraFloat))
```

<a id="sym-369160"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.h, строка 18 · prototype

```
FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369157)

<a id="sym-369161"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.h, строка 20 · prototype

```
FMovieSceneNiagaraFloatParameterSectionTemplate::FMovieSceneNiagaraFloatParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneFloatChannel & InFloatChannel)
```

[Разбор связанной реализации](symbols-0370.md#sym-369158)

<a id="sym-369162"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraFloatParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369163"></a>

## FMovieSceneNiagaraFloatParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraFloatParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369159)

<a id="sym-369164"></a>

## UMovieSceneNiagaraFloatParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.cpp, строка 12 · function

```
bool UMovieSceneNiagaraFloatParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 12–15

```
14 Возвращает SectionClass == UMovieSceneFloatSection::StaticClass()
```

<a id="sym-369165"></a>

## UMovieSceneNiagaraFloatParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.cpp, строка 17 · function

```
UMovieSceneSection * UMovieSceneNiagaraFloatParameterTrack::CreateNewSection()
```

AST · строки 17–20

```
19 Возвращает NewObject<UMovieSceneFloatSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-369166"></a>

## UMovieSceneNiagaraFloatParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.cpp, строка 22 · function

```
void UMovieSceneNiagaraFloatParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 22–33

```
24 Объявляет — UMovieSceneFloatSection* FloatSection = Cast<UMovieSceneFloatSection>(Section);
25 Если (ensureMsgf(FloatSection != nullptr, TEXT("Section must be a float section.")) && ensureMsgf(DefaultValueData.Num() == sizeof(float), TEXT("DefaultValueData must be a float.")))
27   Объявляет — FMovieSceneChannelProxy& FloatChannelProxy = FloatSection->GetChannelProxy();
28   Объявляет — float DefaultValue;
29   Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(float))
31   Вызывает SetChannelDefault(FloatChannelProxy, FloatSection->GetChannel(), DefaultValue)
```

<a id="sym-369167"></a>

## UMovieSceneNiagaraFloatParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.cpp, строка 35 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraFloatParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 35–43

```
37 Объявляет — const UMovieSceneFloatSection* FloatSection = Cast<UMovieSceneFloatSection>(&InSection);
38 Если (FloatSection != nullptr)
40   Возвращает FMovieSceneNiagaraFloatParameterSectionTemplate(GetParameter(), FloatSection->GetChannel())
42 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369168"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.cpp, строка 8 · function

```
FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-369169"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.cpp, строка 12 · function

```
FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneIntegerChannel & InIntegerChannel)
```

AST · строки 12–16

```
13 Инициализирует — : FMovieSceneNiagaraParameterSectionTemplate(InParameter) , IntegerChannel(InIntegerChannel)
15 Пустое тело функции.
```

<a id="sym-369170"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.cpp, строка 18 · function

```
void FMovieSceneNiagaraIntegerParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

AST · строки 18–27

```
20 Объявляет — FNiagaraInt32 AnimatedValue;
21 Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FNiagaraInt32))
23 Вызывает IntegerChannel.Evaluate(InTime, AnimatedValue.Value)
25 Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FNiagaraInt32))
26 Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FNiagaraInt32))
```

<a id="sym-369171"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.h, строка 18 · prototype

```
FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369168)

<a id="sym-369172"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.h, строка 20 · prototype

```
FMovieSceneNiagaraIntegerParameterSectionTemplate::FMovieSceneNiagaraIntegerParameterSectionTemplate(FNiagaraVariable InParameter,const FMovieSceneIntegerChannel & InIntegerChannel)
```

[Разбор связанной реализации](symbols-0370.md#sym-369169)

<a id="sym-369173"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraIntegerParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369174"></a>

## FMovieSceneNiagaraIntegerParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraIntegerParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369170)

<a id="sym-369175"></a>

## UMovieSceneNiagaraIntegerParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.cpp, строка 11 · function

```
bool UMovieSceneNiagaraIntegerParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 11–14

```
13 Возвращает SectionClass == UMovieSceneIntegerSection::StaticClass()
```

<a id="sym-369176"></a>

## UMovieSceneNiagaraIntegerParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneNiagaraIntegerParameterTrack::CreateNewSection()
```

AST · строки 16–19

```
18 Возвращает NewObject<UMovieSceneIntegerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-369177"></a>

## UMovieSceneNiagaraIntegerParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.cpp, строка 21 · function

```
void UMovieSceneNiagaraIntegerParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 21–32

```
23 Объявляет — UMovieSceneIntegerSection* IntegerSection = Cast<UMovieSceneIntegerSection>(Section);
24 Если (ensureMsgf(IntegerSection != nullptr, TEXT("Section must be an integer section.")) && ensureMsgf(DefaultValueData.Num() == sizeof(int32), TEXT("DefaultValueData must be an int32.")))
26   Объявляет — FMovieSceneChannelProxy& IntegerChannelProxy = IntegerSection->GetChannelProxy();
27   Объявляет — int32 DefaultValue;
28   Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(int32))
30   Вызывает SetChannelDefault(IntegerChannelProxy, IntegerSection->GetChannel(), DefaultValue)
```

<a id="sym-369178"></a>

## UMovieSceneNiagaraIntegerParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.cpp, строка 34 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraIntegerParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 34–42

```
36 Объявляет — const UMovieSceneIntegerSection* IntegerSection = Cast<UMovieSceneIntegerSection>(&InSection);
37 Если (IntegerSection != nullptr)
39   Возвращает FMovieSceneNiagaraIntegerParameterSectionTemplate(GetParameter(), IntegerSection->GetChannel())
41 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369179"></a>

## FPreAnimatedParameterValueToken::FPreAnimatedParameterValueToken

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 26 · function

```
FPreAnimatedParameterValueToken::FPreAnimatedParameterValueToken(FNiagaraVariable InParameter,TOptional<TArray<uint8>> && InPreviousValueData)
```

AST · строки 26–30

```
27 Инициализирует — : Parameter(InParameter) , PreviousValueData(InPreviousValueData)
29 Пустое тело функции.
```

<a id="sym-369180"></a>

## FPreAnimatedParameterValueToken::RestoreState

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 32 · function

```
void FPreAnimatedParameterValueToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 32–43

```
34 Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(&InObject);
35 Если (PreviousValueData.IsSet() == false)
37   Вызывает NiagaraComponent->GetOverrideParameters().RemoveParameter(Parameter)
39 Иначе
41   Вызывает NiagaraComponent->GetOverrideParameters().SetParameterData(PreviousValueData.GetValue().GetData(), Parameter)
```

<a id="sym-369181"></a>

## FPreAnimatedParameterValueTokenProducer::FPreAnimatedParameterValueTokenProducer

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 51 · function

```
FPreAnimatedParameterValueTokenProducer::FPreAnimatedParameterValueTokenProducer(FNiagaraVariable InParameter)
```

AST · строки 51–54

```
52 Инициализирует — : Parameter(InParameter)
53 Пустое тело функции.
```

<a id="sym-369182"></a>

## FPreAnimatedParameterValueTokenProducer::CacheExistingState

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 56 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedParameterValueTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 56–69

```
58 Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(&Object);
59 Объявляет — const uint8* ParameterData = NiagaraComponent->GetOverrideParameters().GetParameterData(Parameter);
60 Объявляет — TOptional<TArray<uint8>> PreviousValue;
61 Если (ParameterData != nullptr)
63   Объявляет — TArray<uint8> ParameterDataArray;
64   Вызывает ParameterDataArray.AddUninitialized(Parameter.GetSizeInBytes())
65   Вызывает FMemory::Memcpy(ParameterDataArray.GetData(), ParameterData, Parameter.GetSizeInBytes())
66   Вызывает PreviousValue.Emplace(MoveTemp(ParameterDataArray))
68 Возвращает FPreAnimatedParameterValueToken(Parameter, MoveTemp(PreviousValue))
```

<a id="sym-369183"></a>

## FSetParameterValueExecutionToken::FSetParameterValueExecutionToken

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 76 · function

```
FSetParameterValueExecutionToken::FSetParameterValueExecutionToken(TWeakObjectPtr<UNiagaraComponent> InComponentPtr,FNiagaraVariable InParameter,TArray<uint8> && InData)
```

AST · строки 76–81

```
77 Инициализирует — : ComponentPtr(InComponentPtr) , Parameter(InParameter) , Data(InData)
80 Пустое тело функции.
```

<a id="sym-369184"></a>

## FSetParameterValueExecutionToken::Execute

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 83 · function

```
void FSetParameterValueExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 83–102

```
85 Объявляет — static TMovieSceneAnimTypeIDContainer<FNiagaraVariableBase> ParameterToTypeID;
86 Объявляет — FMovieSceneAnimTypeID TypeID = ParameterToTypeID.GetAnimTypeID(Parameter);
87 Объявляет — UNiagaraComponent* NiagaraComponent = ComponentPtr.Get();
88 Если (NiagaraComponent != nullptr)
90   Вызывает Player.PreAnimatedState.SavePreAnimatedState(*NiagaraComponent, TypeID, FPreAnimatedParameterValueTokenProducer(Parameter))
91   Вызывает NiagaraComponent->GetOverrideParameters().AddParameter(Parameter, false)
92   Если (Parameter.GetType() == FNiagaraTypeDefinition::GetPositionDef())
94     Объявляет — FVector* PositionValue = reinterpret_cast<FVector*>(Data.GetData());
95     Вызывает NiagaraComponent->GetOverrideParameters().SetPositionParameterValue(*PositionValue, Parameter.GetName(), false)
97   Иначе
99     Вызывает NiagaraComponent->GetOverrideParameters().SetParameterData(Data.GetData(), Parameter)
```

<a id="sym-369185"></a>

## FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 109 · function

```
FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-369186"></a>

## FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 113 · function

```
FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate(FNiagaraVariable InParameter)
```

AST · строки 113–115

```
114 Инициализирует — : Parameter(InParameter)
115 Пустое тело функции.
```

<a id="sym-369187"></a>

## FMovieSceneNiagaraParameterSectionTemplate::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 117 · function

```
void FMovieSceneNiagaraParameterSectionTemplate::Initialize(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 117–173

```
119 Объявляет — FParameterSectionData& SectionData = PersistentData.GetOrAddSectionData<FParameterSectionData>();
120 Вызывает SectionData.CachedComponentData.Empty()
122 Перебор — for (TWeakObjectPtr<> ObjectPtr : Player.FindBoundObjects(Operand))
124   Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(ObjectPtr.Get());
125   Если (NiagaraComponent != nullptr && NiagaraComponent->GetAsset() != nullptr)
127     Объявляет — FNiagaraVariableBase TargetParameter;
128     Объявляет — const uint8* ParameterData = NiagaraComponent->GetOverrideParameters().GetParameterData(Parameter);
129     Если (ParameterData == nullptr)
131       Записывает в ParameterData значение NiagaraComponent->GetAsset()->GetExposedParameters().GetParameterData(Parameter)
132     Операция — ;
134     Если (ParameterData != nullptr)
136       Записывает в TargetParameter значение Parameter
138     Иначе
142       Перебор — for (const FNiagaraTypeDefinition& AlternateParameterType : GetAlternateParameterTypes())
144         Объявляет — FNiagaraVariable AlternateParameter(AlternateParameterType, Parameter.GetName());
145         Записывает в ParameterData значение NiagaraComponent->GetOverrideParameters().GetParameterData(AlternateParameter)
146         Если (ParameterData == nullptr)
148           Записывает в ParameterData значение NiagaraComponent->GetAsset()->GetExposedParameters().GetParameterData(AlternateParameter)
151         Если (ParameterData != nullptr)
153           Записывает в TargetParameter значение AlternateParameter
154           Выходит из ближайшего цикла или switch — break;
159     Если (TargetParameter.IsValid() && ParameterData != nullptr)
161       Объявляет — TArray<uint8> CurrentValueData;
162       Вызывает CurrentValueData.AddUninitialized(Parameter.GetSizeInBytes())
163       Вызывает FMemory::Memcpy(CurrentValueData.GetData(), ParameterData, Parameter.GetSizeInBytes())
165       Объявляет — FComponentData Data;
166       Записывает в Data.Component значение NiagaraComponent
167       Записывает в Data.TargetParameter значение TargetParameter
168       Вызывает Data.CurrentValue.Emplace(CurrentValueData)
169       Вызывает SectionData.CachedComponentData.Add(Data)
```

<a id="sym-369188"></a>

## FMovieSceneNiagaraParameterSectionTemplate::Evaluate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.cpp, строка 175 · function

```
void FMovieSceneNiagaraParameterSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 175–190

```
177 Объявляет — FParameterSectionData const* SectionData = PersistentData.FindSectionData<FParameterSectionData>();
178 Если (SectionData != nullptr)
180   Перебор — for (const FComponentData& ComponentData : SectionData->CachedComponentData)
182     Если (ComponentData.CurrentValue.IsSet())
184       Объявляет — TArray<uint8> AnimatedValueData;
185       Вызывает GetAnimatedParameterValue(Context.GetTime(), ComponentData.TargetParameter, ComponentData.CurrentValue.GetValue(), AnimatedValueData)
186       Вызывает ExecutionTokens.Add(FSetParameterValueExecutionToken(ComponentData.Component, ComponentData.TargetParameter, MoveTemp(AnimatedValueData)))
```

<a id="sym-369189"></a>

## FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 15 · prototype

```
FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369185)

<a id="sym-369190"></a>

## FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 17 · prototype

```
FMovieSceneNiagaraParameterSectionTemplate::FMovieSceneNiagaraParameterSectionTemplate(FNiagaraVariable InParameter)
```

[Разбор связанной реализации](symbols-0370.md#sym-369186)

<a id="sym-369191"></a>

## FMovieSceneNiagaraParameterSectionTemplate::SetupOverrides

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 19 · function

```
void FMovieSceneNiagaraParameterSectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresInitializeFlag. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает EnableOverrides(RequiresInitializeFlag)
```

<a id="sym-369192"></a>

## FMovieSceneNiagaraParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 25 · function

```
UScriptStruct & FMovieSceneNiagaraParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *StaticStruct()
```

<a id="sym-369193"></a>

## FMovieSceneNiagaraParameterSectionTemplate::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraParameterSectionTemplate::Initialize(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369187)

<a id="sym-369194"></a>

## FMovieSceneNiagaraParameterSectionTemplate::Evaluate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 27 · prototype

```
void FMovieSceneNiagaraParameterSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369188)

<a id="sym-369195"></a>

## FMovieSceneNiagaraParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 30 · function

```
void FMovieSceneNiagaraParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

Границы Ctags · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-369196"></a>

## FMovieSceneNiagaraParameterSectionTemplate::GetAlternateParameterTypes

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterSectionTemplate.h, строка 33 · function

```
TArrayView<FNiagaraTypeDefinition> FMovieSceneNiagaraParameterSectionTemplate::GetAlternateParameterTypes() const
```

AST · строки 33–33

```
33 Возвращает TArrayView<FNiagaraTypeDefinition>()
```

<a id="sym-369197"></a>

## UMovieSceneNiagaraParameterTrack::GetParameter

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.cpp, строка 7 · function

```
const FNiagaraVariable & UMovieSceneNiagaraParameterTrack::GetParameter() const
```

Границы Ctags · строки 7–10

```
9 Возвращает Parameter
```

<a id="sym-369198"></a>

## UMovieSceneNiagaraParameterTrack::SetParameter

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.cpp, строка 12 · function

```
void UMovieSceneNiagaraParameterTrack::SetParameter(FNiagaraVariable InParameter)
```

Выполняет присваивание Parameter из InParameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Parameter значение InParameter
```

<a id="sym-369199"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.cpp, строка 8 · function

```
FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate()
```

AST · строки 8–10

```
8 Инициализирует — : ChannelsUsed(0)
9 Пустое тело функции.
```

<a id="sym-369200"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.cpp, строка 12 · function

```
FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate(FNiagaraVariable InParameter,TArray<FMovieSceneFloatChannel> && InVectorChannels,int32 InChannelsUsed)
```

AST · строки 12–20

```
13 Инициализирует — : FMovieSceneNiagaraParameterSectionTemplate(InParameter) , ChannelsUsed(InChannelsUsed)
16 Цикл — for (int32 i = 0; i < ChannelsUsed; i++)
18   Записывает в VectorChannels[i] значение InVectorChannels[i]
```

<a id="sym-369201"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.cpp, строка 22 · function

```
void FMovieSceneNiagaraVectorParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

AST · строки 22–71

```
24 Если (ChannelsUsed == 2)
26   Объявляет — FVector2f AnimatedValue;
27   Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FVector2f))
29   Вызывает VectorChannels[0].Evaluate(InTime, AnimatedValue.X)
30   Вызывает VectorChannels[1].Evaluate(InTime, AnimatedValue.Y)
32   Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FVector2f))
33   Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FVector2f))
35 Иначе
35   Если (ChannelsUsed == 3)
37     Объявляет — FVector3f AnimatedValue;
38     Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FVector3f))
40     Вызывает VectorChannels[0].Evaluate(InTime, AnimatedValue.X)
41     Вызывает VectorChannels[1].Evaluate(InTime, AnimatedValue.Y)
42     Вызывает VectorChannels[2].Evaluate(InTime, AnimatedValue.Z)
44     Если (InTargetParameter.GetType() != FNiagaraTypeDefinition::GetPositionDef())
46       Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FVector3f))
47       Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FVector3f))
49     Иначе
51       Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FVector))
52       Объявляет — FVector* PositionVector = (FVector*)OutAnimatedValueData.GetData();
53       Записывает в PositionVector->X значение AnimatedValue.X
54       Записывает в PositionVector->Y значение AnimatedValue.Y
55       Записывает в PositionVector->Z значение AnimatedValue.Z
58   Иначе
58     Если (ChannelsUsed == 4)
60       Объявляет — FVector4f AnimatedValue;
61       Вызывает FMemory::Memcpy(&AnimatedValue, InCurrentValueData.GetData(), sizeof(FVector4f))
63       Вызывает VectorChannels[0].Evaluate(InTime, AnimatedValue.X)
64       Вызывает VectorChannels[1].Evaluate(InTime, AnimatedValue.Y)
65       Вызывает VectorChannels[2].Evaluate(InTime, AnimatedValue.Z)
66       Вызывает VectorChannels[3].Evaluate(InTime, AnimatedValue.W)
68       Вызывает OutAnimatedValueData.AddUninitialized(sizeof(FVector4f))
69       Вызывает FMemory::Memcpy(OutAnimatedValueData.GetData(), (uint8*)&AnimatedValue, sizeof(FVector4f))
```

<a id="sym-369202"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::GetAlternateParameterTypes

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.cpp, строка 73 · function

```
TArrayView<FNiagaraTypeDefinition> FMovieSceneNiagaraVectorParameterSectionTemplate::GetAlternateParameterTypes() const
```

AST · строки 73–84

```
75 Если (ChannelsUsed == 3)
77   Объявляет — static TArray<FNiagaraTypeDefinition> AlternateParameterTypes = { FNiagaraTypeDefinition::GetPositionDef() };
78   Возвращает TArrayView<FNiagaraTypeDefinition>(AlternateParameterTypes)
80 Иначе
82   Возвращает TArrayView<FNiagaraTypeDefinition>()
```

<a id="sym-369203"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.h, строка 18 · prototype

```
FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369199)

<a id="sym-369204"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.h, строка 20 · prototype

```
FMovieSceneNiagaraVectorParameterSectionTemplate::FMovieSceneNiagaraVectorParameterSectionTemplate(FNiagaraVariable InParameter,TArray<FMovieSceneFloatChannel> && InVectorChannels,int32 InChannelsUsed)
```

[Разбор связанной реализации](symbols-0370.md#sym-369200)

<a id="sym-369205"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::GetScriptStructImpl

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.h, строка 23 · function

```
UScriptStruct & FMovieSceneNiagaraVectorParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 23–23

```
23 Возвращает *StaticStruct()
```

<a id="sym-369206"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::GetAnimatedParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.h, строка 26 · prototype

```
void FMovieSceneNiagaraVectorParameterSectionTemplate::GetAnimatedParameterValue(FFrameTime InTime,const FNiagaraVariableBase & InTargetParameter,const TArray<uint8> & InCurrentValueData,TArray<uint8> & OutAnimatedValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369201)

<a id="sym-369207"></a>

## FMovieSceneNiagaraVectorParameterSectionTemplate::GetAlternateParameterTypes

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterSectionTemplate.h, строка 27 · prototype

```
TArrayView<FNiagaraTypeDefinition> FMovieSceneNiagaraVectorParameterSectionTemplate::GetAlternateParameterTypes() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369202)

<a id="sym-369208"></a>

## UMovieSceneNiagaraVectorParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 11 · function

```
bool UMovieSceneNiagaraVectorParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 11–14

```
13 Возвращает SectionClass == UMovieSceneFloatVectorSection::StaticClass()
```

<a id="sym-369209"></a>

## UMovieSceneNiagaraVectorParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMovieSceneNiagaraVectorParameterTrack::CreateNewSection()
```

AST · строки 16–21

```
18 Объявляет — UMovieSceneFloatVectorSection* VectorSection = NewObject<UMovieSceneFloatVectorSection>(this, NAME_None, RF_Transactional);
19 Вызывает VectorSection->SetChannelsUsed(ChannelsUsed)
20 Возвращает VectorSection
```

<a id="sym-369210"></a>

## UMovieSceneNiagaraVectorParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 23 · function

```
void UMovieSceneNiagaraVectorParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 23–58

```
25 Объявляет — UMovieSceneFloatVectorSection* VectorSection = Cast<UMovieSceneFloatVectorSection>(Section);
26 Если (ensureMsgf(VectorSection != nullptr, TEXT("Section must be a color section.")) && ensureMsgf(DefaultValueData.Num() == sizeof(float) * VectorSection->GetChannelsUsed(), TEXT("DefaultValueData must be the correct vector type.")))
28   Объявляет — FMovieSceneChannelProxy& VectorChannelProxy = VectorSection->GetChannelProxy();
30   Если (VectorSection->GetChannelsUsed() == 2 && ensureMsgf(DefaultValueData.Num() == sizeof(FVector2f), TEXT("DefaultValueData must be a FVector2f when channels used is 2")))
32     Объявляет — FVector2f DefaultValue;
33     Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(FVector2f))
35     Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(0), DefaultValue.X)
36     Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(1), DefaultValue.Y)
38   Иначе
38     Если (VectorSection->GetChannelsUsed() == 3 && ensureMsgf(DefaultValueData.Num() == sizeof(FVector3f), TEXT("DefaultValueData must be a FVector3f when channels used is 3")))
40       Объявляет — FVector3f DefaultValue;
41       Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(FVector3f))
43       Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(0), DefaultValue.X)
44       Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(1), DefaultValue.Y)
45       Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(2), DefaultValue.Z)
47     Иначе
47       Если (VectorSection->GetChannelsUsed() == 4 && ensureMsgf(DefaultValueData.Num() == sizeof(FVector4f), TEXT("DefaultValueData must be a FVector4f when channels used is 4")))
49         Объявляет — FVector4f DefaultValue;
50         Вызывает FMemory::Memcpy(&DefaultValue, DefaultValueData.GetData(), sizeof(FVector4f))
52         Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(0), DefaultValue.X)
53         Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(1), DefaultValue.Y)
54         Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(2), DefaultValue.Z)
55         Вызывает SetChannelDefault(VectorChannelProxy, VectorSection->GetChannel(3), DefaultValue.W)
```

<a id="sym-369211"></a>

## UMovieSceneNiagaraVectorParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 60 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraVectorParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 60–73

```
62 Объявляет — const UMovieSceneFloatVectorSection* VectorSection = Cast<UMovieSceneFloatVectorSection>(&InSection);
63 Если (VectorSection != nullptr)
65   Объявляет — TArray<FMovieSceneFloatChannel> ComponentChannels;
66   Цикл — for (int32 i = 0; i < VectorSection->GetChannelsUsed(); i++)
68     Вызывает ComponentChannels.Add(VectorSection->GetChannel(i))
70   Возвращает FMovieSceneNiagaraVectorParameterSectionTemplate(GetParameter(), MoveTemp(ComponentChannels), VectorSection->GetChannelsUsed())
72 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-369212"></a>

## UMovieSceneNiagaraVectorParameterTrack::GetChannelsUsed

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 75 · function

```
int32 UMovieSceneNiagaraVectorParameterTrack::GetChannelsUsed() const
```

AST · строки 75–78

```
77 Возвращает ChannelsUsed
```

<a id="sym-369213"></a>

## UMovieSceneNiagaraVectorParameterTrack::SetChannelsUsed

Plugins/FX/Niagara/Source/Niagara/Private/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.cpp, строка 80 · function

```
void UMovieSceneNiagaraVectorParameterTrack::SetChannelsUsed(int32 InChannelsUsed)
```

Выполняет присваивание ChannelsUsed из InChannelsUsed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ChannelsUsed значение InChannelsUsed
```

<a id="sym-369214"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 15 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetSkinnedBoneData)
```

[Одноимённые определения макроса](macros.md#macro-430)

Комментарий исходника

```
Final binders for all static mesh interface functions.
```

<a id="sym-369215"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkeletonSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 49 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetSkeletonSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 49–235

```
51 Объявляет — FNiagaraFunctionSignature DefaultSig;
52 Вызывает DefaultSig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
53 Записывает в DefaultSig.bMemberFunction значение true
54 Записывает в DefaultSig.bRequiresContext значение false
59 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
60 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataName
61 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
62 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
63 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
64 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
65 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
66 Вызывает Sig.SetDescription(LOCTEXT("GetOptionalSkinnedBoneDataDesc", "Returns skinning dependant data for the bone in local space. All outputs are optional and you will incur zero to minimal cost if they are not connected."))
70 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
71 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataWSName
72 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
73 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
74 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
75 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
76 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
77 Вызывает Sig.SetDescription(LOCTEXT("GetOptionalSkinnedBoneDataWSDesc", "Returns skinning dependant data for the bone in world space. All outputs are optional and you will incur zero to minimal cost if they are not connected."))
82 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
83 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataInterpolatedName
84 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
85 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interpolation")))
86 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
87 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
88 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
89 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
90 Вызывает Sig.SetDescription(LOCTEXT("GetSkinnedBoneDataDesc", "Returns skinning dependant data for the bone in local space. Interpolated between this frame and the previous based on passed interpolation factor. All outputs are optional and you will incur zero to minimal cost if they are not connected."))
94 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
95 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataWSInterpolatedName
96 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
97 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interpolation")))
98 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
99 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
100 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
101 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
102 Вызывает Sig.SetDescription(LOCTEXT("GetSkinnedBoneDataWSDesc", "Returns skinning dependant data for the bone in world space. Interpolated between this frame and the previous based on passed interpolation factor. All outputs are optional and you will incur zero to minimal cost if they are not connected."))
106 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
107 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::IsValidBoneName
108 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
109 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
110 Вызывает Sig.SetDescription(LOCTEXT("IsValidBoneDesc", "Determine if this bone index is valid for this mesh's skeleton."))
114 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
115 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomBoneName
116 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
117 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
120 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
121 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetBoneCountName
122 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
123 Вызывает Sig.SetDescription(LOCTEXT("GetBoneCountDesc", "Returns the number of bones in the skeletal mesh."))
126 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
127 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetParentBoneName
128 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("BoneIndex")))
129 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParentIndex")))
130 Вызывает Sig.SetDescription(LOCTEXT("GetParentBoneDesc", "Returns the parent bone index for the given bone, -1 if no parent exists."))
134 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
135 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomFilteredBoneName
136 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
137 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
141 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
142 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredBoneCountName
143 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
144 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredBoneCountDesc", "Returns the number of filtered bones in the DI list."))
148 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
149 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredBoneAtName
150 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone Index")))
151 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
152 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredBoneAtDesc", "Gets the bone at the passed index in the DI's filter bones list."))
156 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
157 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomUnfilteredBoneName
158 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
159 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
163 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
164 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetUnfilteredBoneCountName
165 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
166 Вызывает Sig.SetDescription(LOCTEXT("GetUnfilteredBoneCountDesc", "Returns the number of unfiltered bones (i.e. the exclusion of filtered bones) in the DI list."))
170 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
171 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetUnfilteredBoneAtName
172 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone Index")))
173 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
174 Вызывает Sig.SetDescription(LOCTEXT("GetUnfilteredBoneAtDesc", "Gets the bone at the passed index from the exlusion of the DI's filter bones list."))
180 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
181 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomFilteredSocketName
182 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
183 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Socket Bone")))
184 Вызывает Sig.SetDescription(LOCTEXT("RandomFilteredSocketDesc", "Gets the bone for a random socket in the DI's filtered socket list."))
188 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
189 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredSocketCountName
190 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
191 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredSocketCountDesc", "Returns the number of filtered Sockets in the DI list."))
195 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
196 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredSocketBoneAtName
197 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Socket Index")))
198 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Socket Bone")))
199 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredSocketBoneAtDesc", "Gets the bone for the socket at the passed index in the DI's filtered socket list."))
203 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
204 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredSocketTransformName
205 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Socket Index")))
206 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Apply World Transform")))
207 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Socket Translation")))
208 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Socket Rotation")))
209 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Socket Scale")))
210 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredSocketTransformDesc", "Gets the transform for the socket at the passed index in the DI's filtered socket list. If the Source component is set it will respect the Relative Transform Space as well.."))
216 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
217 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomFilteredSocketOrBoneName
218 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
219 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
220 Вызывает Sig.SetDescription(LOCTEXT("RandomFilteredSocketOrBoneDesc", "Gets the bone for a random filtered socket or bone from the DI's list."))
223 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
224 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredSocketOrBoneCountName
225 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
226 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredSocketOrBoneCountDesc", "Gets the total filtered socket and bone count from the DI's list."))
229 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSig);
230 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredSocketOrBoneAtName
231 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Socket Or Bone Index")))
232 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Bone")))
233 Вызывает Sig.SetDescription(LOCTEXT("GetFilteredSocketOrBoneAtDesc", "Gets a filtered socket or bone count from the DI's list."))
```

<a id="sym-369216"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindSkeletonSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 238 · function

```
void UNiagaraDataInterfaceSkeletalMesh::BindSkeletonSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 238–351

```
240 Операция — using TInterpOff = TIntegralConstant<bool, false>;
241 Операция — using TInterpOn = TIntegralConstant<bool, true>;
244 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataName)
246   Вызывает ensure(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 13)
247   Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TNDIExplicitBinder<TInterpOff, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetSkinnedBoneData)>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
249 Иначе
249   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataWSName)
251     Вызывает ensure(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 13)
252     Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TNDIExplicitBinder<TInterpOff, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetSkinnedBoneData)>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
254   Иначе
254     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataInterpolatedName)
256       Вызывает ensure(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 13)
257       Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TNDIExplicitBinder<TInterpOn, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetSkinnedBoneData)>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
259     Иначе
259       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedBoneDataWSInterpolatedName)
261         Вызывает ensure(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 13)
262         Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TNDIExplicitBinder<TInterpOn, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetSkinnedBoneData)>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
264       Иначе
264         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::IsValidBoneName)
266           Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
267           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, IsValidBone)::Bind(this, OutFunc)
267           Операция — ;
269         Иначе
269           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomBoneName)
271             Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
272             Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomBone)
274           Иначе
274             Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetBoneCountName)
276               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
277               Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetBoneCount)
279             Иначе
279               Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetParentBoneName)
281                 Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
282                 Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetParentBone)
284               Иначе
284                 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomFilteredBoneName)
286                   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
287                   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomFilteredBone)
289                 Иначе
289                   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredBoneCountName)
291                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
292                     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneCount)
294                   Иначе
294                     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredBoneAtName)
296                       Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
297                       Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneAt)
299                     Иначе
299                       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomUnfilteredBoneName)
301                         Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
302                         Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomUnfilteredBone)
304                       Иначе
304                         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetUnfilteredBoneCountName)
306                           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
307                           Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneCount)
309                         Иначе
309                           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetUnfilteredBoneAtName)
311                             Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
312                             Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneAt)
315                           Иначе
315                             Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomFilteredSocketName)
317                               Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
318                               Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocket)
320                             Иначе
320                               Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredSocketCountName)
322                                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
323                                 Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketCount)
325                               Иначе
325                                 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredSocketBoneAtName)
327                                   Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
328                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredSocketBoneAt)::Bind(this, OutFunc)
328                                   Операция — ;
330                                 Иначе
330                                   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredSocketTransformName)
332                                     Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 10)
333                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredSocketTransform)::Bind(this, OutFunc)
333                                     Операция — ;
336                                   Иначе
336                                     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomFilteredSocketOrBoneName)
338                                       Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
339                                       Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocketOrBone)
341                                     Иначе
341                                       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredSocketOrBoneCountName)
343                                         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
344                                         Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneCount)
346                                       Иначе
346                                         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredSocketOrBoneAtName)
348                                           Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
349                                           Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneBoneAt)
```

<a id="sym-369217"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 356 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 356–369

```
358 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Bone_Sample)
360 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
362 Объявляет — FNDIOutputParam<int32> OutCount(Context);
364 Объявляет — const int32 Num = InstData->NumFilteredBones;
365 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
367   Вызывает OutCount.SetAndAdvance(Num)
```

<a id="sym-369218"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 371 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 371–394

```
373 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
374 Объявляет — FNDIInputParam<int32> BoneParam(Context);
376 Объявляет — FNDIOutputParam<int32> OutBone(Context);
378 Объявляет — const int32 Max = InstData->NumFilteredBones - 1;
379 Если (Max >= 0)
381   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
383     Объявляет — const int32 BoneIndex = FMath::Clamp(BoneParam.GetAndAdvance(), 0, Max);
384     Вызывает OutBone.SetAndAdvance(InstData->FilteredAndUnfilteredBones[BoneIndex])
387 Иначе
389   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
391     Вызывает OutBone.SetAndAdvance(-1)
```

<a id="sym-369219"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 396 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 396–420

```
398 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
399 Объявляет — FNDIRandomHelper RandHelper(Context);
401 Объявляет — FNDIOutputParam<int32> OutBone(Context);
403 Объявляет — const int32 Max = InstData->NumFilteredBones - 1;
404 Если (Max >= 0)
406   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
408     Вызывает RandHelper.GetAndAdvance()
409     Объявляет — const int32 BoneIndex = RandHelper.RandRange(i, 0, Max);
410     Вызывает OutBone.SetAndAdvance(InstData->FilteredAndUnfilteredBones[BoneIndex])
413 Иначе
415   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
417     Вызывает OutBone.SetAndAdvance(-1)
```

<a id="sym-369220"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 422 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 422–434

```
424 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Bone_Sample)
425 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
427 Объявляет — FNDIOutputParam<int32> OutCount(Context);
429 Объявляет — const int32 Num = InstData->NumUnfilteredBones;
430 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
432   Вызывает OutCount.SetAndAdvance(Num)
```

<a id="sym-369221"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 436 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 436–470

```
438 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
439 Объявляет — FNDIInputParam<int32> BoneParam(Context);
441 Объявляет — FNDIOutputParam<int32> OutBone(Context);
443 Объявляет — const int32 Max = InstData->NumUnfilteredBones - 1;
444 Если (Max >= 0)
446   Если (InstData->NumFilteredBones == 0)
448     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
450       Объявляет — const int32 BoneIndex = FMath::Clamp(BoneParam.GetAndAdvance(), 0, Max);
451       Вызывает OutBone.SetAndAdvance(BoneIndex)
454   Иначе
456     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
458       Объявляет — const int32 BoneIndex = FMath::Clamp(BoneParam.GetAndAdvance(), 0, Max);
459       Вызывает OutBone.SetAndAdvance(InstData->FilteredAndUnfilteredBones[BoneIndex + InstData->NumFilteredBones])
463 Иначе
465   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
467     Вызывает OutBone.SetAndAdvance(-1)
```

<a id="sym-369222"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomUnfilteredBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 471 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomUnfilteredBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 471–519

```
473 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
474 Объявляет — FNDIRandomHelper RandHelper(Context);
476 Объявляет — FNDIOutputParam<int32> OutBone(Context);
478 Объявляет — const int32 UnfilteredMax = InstData->NumUnfilteredBones - 1;
479 Если (UnfilteredMax >= 0)
481   Если (InstData->NumFilteredBones == 0)
483     Объявляет — const int32 ExcludedBoneIndex = InstData->ExcludedBoneIndex;
484     Объявляет — const int32 NumBones = InstData->NumUnfilteredBones - (ExcludedBoneIndex >= 0 ? 2 : 1);
485     Если (NumBones >= 0)
487       Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
489         Вызывает RandHelper.GetAndAdvance()
490         Объявляет — const int32 BoneIndex = RandHelper.RandRange(i, 0, NumBones);
491         Вызывает OutBone.SetAndAdvance(BoneIndex != ExcludedBoneIndex ? BoneIndex : BoneIndex + 1)
494     Иначе
496       Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
498         Вызывает OutBone.SetAndAdvance(-1)
502   Иначе
504     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
506       Вызывает RandHelper.GetAndAdvance()
507       Объявляет — const int32 BoneIndex = RandHelper.RandRange(i, 0, UnfilteredMax);
508       Вызывает OutBone.SetAndAdvance(InstData->FilteredAndUnfilteredBones[BoneIndex + InstData->NumFilteredBones])
512 Иначе
514   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
516     Вызывает OutBone.SetAndAdvance(-1)
```

<a id="sym-369223"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 521 · function

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 521–550

```
523 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
524 Объявляет — FNDIInputParam<int32> BoneParam(Context);
526 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
528 Объявляет — FNDIOutputParam<FNiagaraBool> OutValid(Context);
530 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
531 Вызывает MeshAccessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
533 Если (MeshAccessor.AreBonesAccessible())
535   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshAccessor.Mesh->GetRefSkeleton();
536   Объявляет — int32 NumBones = RefSkeleton.GetNum();
537   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
539     Объявляет — int32 RequestedIndex = BoneParam.GetAndAdvance();
540     Вызывает OutValid.SetAndAdvance(RequestedIndex >= 0 && RequestedIndex < NumBones)
543 Иначе
545   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
547     Вызывает OutValid.SetAndAdvance(false)
```

<a id="sym-369224"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 552 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 552–585

```
554 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
555 Объявляет — FNDIRandomHelper RandHelper(Context);
556 Объявляет — FNDIOutputParam<int32> OutBone(Context);
558 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
559 Вызывает MeshAccessor.Init<TIntegralConstant<int32, 0>, TIntegralConstant<int32, 0>>(InstData)
561 Объявляет — const int32 ExcludedBoneIndex = InstData->ExcludedBoneIndex;
562 Объявляет — int32 NumBones = 0;
563 Если (MeshAccessor.AreBonesAccessible())
565   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshAccessor.Mesh->GetRefSkeleton();
566   Записывает в NumBones значение RefSkeleton.GetNum() - (ExcludedBoneIndex >= 0 ? 2 : 1)
569 Если (NumBones >= 0)
571   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
573     Вызывает RandHelper.GetAndAdvance()
574     Объявляет — const int32 BoneIndex = RandHelper.RandRange(i, 0, NumBones);
575     Вызывает OutBone.SetAndAdvance(BoneIndex != ExcludedBoneIndex ? BoneIndex : BoneIndex + 1)
578 Иначе
580   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
582     Вызывает OutBone.SetAndAdvance(-1)
```

<a id="sym-369225"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 587 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetBoneCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 587–608

```
589 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Bone_Sample)
591 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
592 Объявляет — FNDIOutputParam<int32> OutCount(Context);
594 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
595 Вызывает MeshAccessor.Init<TIntegralConstant<int32, 0>, TIntegralConstant<int32, 0>>(InstData)
597 Объявляет — int32 NumBones = 0;
598 Если (MeshAccessor.AreBonesAccessible())
600   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshAccessor.Mesh->GetRefSkeleton();
601   Записывает в NumBones значение RefSkeleton.GetNum()
604 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
606   Вызывает OutCount.SetAndAdvance(NumBones)
```

<a id="sym-369226"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetParentBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 610 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetParentBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 610–639

```
612 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Bone_Sample)
614 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
615 Объявляет — FNDIInputParam<int32> InBoneIndex(Context);
616 Объявляет — FNDIOutputParam<int32> OutParentIndex(Context);
618 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
619 Вызывает MeshAccessor.Init<TIntegralConstant<int32, 0>, TIntegralConstant<int32, 0>>(InstData)
621 Если (MeshAccessor.AreBonesAccessible())
623   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshAccessor.Mesh->GetRefSkeleton();
624   Объявляет — const int32 NumBones = RefSkeleton.GetNum();
625   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
627     Объявляет — const int32 BoneIndex = InBoneIndex.GetAndAdvance();
628     Объявляет — const int32 ParentIndex = BoneIndex >= 0 && BoneIndex < NumBones ? RefSkeleton.GetParentIndex(BoneIndex) : INDEX_NONE;
629     Вызывает OutParentIndex.SetAndAdvance(ParentIndex)
632 Иначе
634   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
636     Вызывает OutParentIndex.SetAndAdvance(INDEX_NONE)
```

<a id="sym-369227"></a>

## FBoneSocketSkinnedDataOutputHandler::FBoneSocketSkinnedDataOutputHandler

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 643 · function

```
FBoneSocketSkinnedDataOutputHandler::FBoneSocketSkinnedDataOutputHandler(FVectorVMExternalFunctionContext & Context)
```

AST · строки 643–653

```
644 Инициализирует — : Position(Context) , Rotation(Context) , Scale(Context) , Velocity(Context) , bNeedsPosition(Position.IsValid()) , bNeedsRotation(Rotation.IsValid()) , bNeedsScale(Scale.IsValid()) , bNeedsVelocity(Velocity.IsValid())
652 Пустое тело функции.
```

<a id="sym-369228"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkinnedBoneData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 669 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetSkinnedBoneData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 669–874

```
671 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
673 Объявляет — SkinningHandlerType SkinningHandler;
674 Объявляет — TransformHandlerType TransformHandler;
675 Объявляет — FNDIInputParam<int32> BoneParam(Context);
676 Объявляет — VectorVM::FExternalFuncInputHandler<float> InterpParam;
678 Если (bInterpolated::Value)
680   Вызывает InterpParam.Init(Context)
683 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
685 Объявляет — FBoneSocketSkinnedDataOutputHandler Output(Context);
689 Объявляет — const FMatrix44f InstanceTransform(InstData->Transform);
690 Объявляет — const FMatrix44f PrevInstanceTransform(InstData->PrevTransform);
691 Объявляет — const FQuat4f InstanceRotation = Output.bNeedsRotation ? FQuat4f(InstanceTransform.GetMatrixWithoutScale().ToQuat()) : FQuat4f::Identity;
692 Объявляет — const FQuat4f PrevInstanceRotation = Output.bNeedsRotation ? FQuat4f(PrevInstanceTransform.GetMatrixWithoutScale().ToQuat()) : FQuat4f::Identity;
694 Объявляет — FSkeletalMeshAccessorHelper Accessor;
695 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
696 Если (Accessor.AreBonesAccessible())
698   Объявляет — const int32 BoneCount = SkinningHandler.GetBoneCount(Accessor, bInterpolated::Value);
699   Объявляет — const int32 BoneAndSocketCount = BoneCount + InstData->FilteredSocketInfo.Num();
700   Объявляет — float InvDt = 1.0f / InstData->DeltaSeconds;
702   Объявляет — const TArray<FTransform3f>& FilteredSocketCurrTransforms = InstData->GetFilteredSocketsCurrBuffer();
703   Объявляет — const TArray<FTransform3f>& FilteredSocketPrevTransforms = InstData->GetFilteredSocketsPrevBuffer();
705   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
707     Объявляет — const float Interp = bInterpolated::Value ? InterpParam.GetAndAdvance() : 1.0f;
710     Объявляет — const int32 Bone = BoneParam.GetAndAdvance();
711     Объявляет — const bool bIsSocket = Bone >= BoneCount;
712     Объявляет — const int32 Socket = Bone - BoneCount;
714     Объявляет — FVector3f Pos;
715     Объявляет — FVector3f Prev;
718     Если (Bone < 0 || Bone >= BoneAndSocketCount)
720       Записывает в Pos значение FVector3f::ZeroVector
721       Вызывает TransformHandler.TransformPosition(Pos, InstanceTransform)
723       Если (Output.bNeedsVelocity || bInterpolated::Value)
725         Записывает в Prev значение FVector3f::ZeroVector
726         Вызывает TransformHandler.TransformPosition(Prev, PrevInstanceTransform)
728       Если (Output.bNeedsRotation)
730         Вызывает Output.Rotation.SetAndAdvance(FQuat4f::Identity)
732       Если (Output.bNeedsScale)
734         Вызывает Output.Scale.SetAndAdvance(FVector3f::ZeroVector)
737     Иначе
737       Если (bIsSocket)
739         Объявляет — FTransform3f CurrSocketTransform = FilteredSocketCurrTransforms[Socket];
740         Объявляет — FTransform3f PrevSocketTransform = FilteredSocketPrevTransforms[Socket];
742         Записывает в Pos значение CurrSocketTransform.GetLocation()
743         Вызывает TransformHandler.TransformPosition(Pos, InstanceTransform)
745         Если (Output.bNeedsVelocity || bInterpolated::Value)
747           Записывает в Prev значение PrevSocketTransform.GetLocation()
748           Вызывает TransformHandler.TransformPosition(Prev, PrevInstanceTransform)
751         Если (Output.bNeedsRotation)
753           Объявляет — FQuat4f Rotation = CurrSocketTransform.GetRotation();
754           Вызывает TransformHandler.TransformRotation(Rotation, InstanceRotation)
755           Если (bInterpolated::Value)
757             Объявляет — FQuat4f PrevRotation = PrevSocketTransform.GetRotation();
758             Вызывает TransformHandler.TransformRotation(PrevRotation, PrevInstanceRotation)
759             Записывает в Rotation значение FQuat4f::Slerp(PrevRotation, Rotation, Interp)
762           Вызывает Output.Rotation.SetAndAdvance(Rotation)
764         Если (Output.bNeedsScale)
766           Объявляет — FVector3f Scale = CurrSocketTransform.GetScale3D();
767           Вызывает TransformHandler.TransformNotUnitVector(Scale, InstanceTransform)
768           Если (bInterpolated::Value)
770             Объявляет — FVector3f PrevScale = PrevSocketTransform.GetScale3D();
771             Вызывает TransformHandler.TransformNotUnitVector(PrevScale, PrevInstanceTransform)
772             Записывает в Scale значение FMath::Lerp(PrevScale, Scale, Interp)
774           Вызывает Output.Scale.SetAndAdvance(Scale)
778       Иначе
780         Записывает в Pos значение SkinningHandler.GetSkinnedBonePosition(Accessor, Bone)
781         Вызывает TransformHandler.TransformPosition(Pos, InstanceTransform)
783         Если (Output.bNeedsVelocity || bInterpolated::Value)
785           Записывает в Prev значение SkinningHandler.GetSkinnedBonePreviousPosition(Accessor, Bone)
786           Вызывает TransformHandler.TransformPosition(Prev, PrevInstanceTransform)
789         Если (Output.bNeedsRotation)
791           Объявляет — FQuat4f Rotation = SkinningHandler.GetSkinnedBoneRotation(Accessor, Bone);
792           Вызывает TransformHandler.TransformRotation(Rotation, InstanceRotation)
793           Если (bInterpolated::Value)
795             Объявляет — FQuat4f PrevRotation = SkinningHandler.GetSkinnedBonePreviousRotation(Accessor, Bone);
796             Вызывает TransformHandler.TransformRotation(PrevRotation, PrevInstanceRotation)
797             Записывает в Rotation значение FQuat4f::Slerp(PrevRotation, Rotation, Interp)
800           Вызывает Output.Rotation.SetAndAdvance(Rotation)
803         Если (Output.bNeedsScale)
805           Объявляет — FVector3f Scale = SkinningHandler.GetSkinnedBoneScale(Accessor, Bone);
806           Вызывает TransformHandler.TransformNotUnitVector(Scale, InstanceTransform)
807           Если (bInterpolated::Value)
809             Объявляет — FVector3f PrevScale = SkinningHandler.GetSkinnedBonePreviousScale(Accessor, Bone);
810             Вызывает TransformHandler.TransformNotUnitVector(PrevScale, PrevInstanceTransform)
811             Записывает в Scale значение FMath::Lerp(PrevScale, Scale, Interp)
813           Вызывает Output.Scale.SetAndAdvance(Scale)
817     Если (Output.bNeedsVelocity || bInterpolated::Value)
819       Записывает в Pos значение FMath::Lerp(Prev, Pos, Interp)
822     Если (Output.bNeedsPosition)
824       Вызывает Output.Position.SetAndAdvance(Pos)
827     Если (Output.bNeedsVelocity)
830       Объявляет — FVector3f Velocity = (Pos - Prev) * InvDt;
831       Вызывает Output.Velocity.SetAndAdvance(Velocity)
835 Иначе
837   Объявляет — const float InvDt = 1.0f / InstData->DeltaSeconds;
839   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
841     Объявляет — const float Interp = bInterpolated::Value ? InterpParam.GetAndAdvance() : 1.0f;
843     Объявляет — FVector3f Prev = FVector3f::ZeroVector;
844     Объявляет — FVector3f Pos = FVector3f::ZeroVector;
845     Вызывает TransformHandler.TransformPosition(Pos, InstanceTransform)
847     Если (Output.bNeedsVelocity || bInterpolated::Value)
849       Вызывает TransformHandler.TransformPosition(Prev, PrevInstanceTransform)
852     Если (Output.bNeedsRotation)
854       Вызывает Output.Rotation.SetAndAdvance(FQuat4f::Identity)
857     Если (Output.bNeedsVelocity || bInterpolated::Value)
859       Записывает в Pos значение FMath::Lerp(Prev, Pos, Interp)
862     Если (Output.bNeedsPosition)
864       Вызывает Output.Position.SetAndAdvance(Pos)
867     Если (Output.bNeedsVelocity)
869       Объявляет — FVector3f Velocity = (Pos - Prev) * InvDt;
870       Вызывает Output.Velocity.SetAndAdvance(Velocity)
```

<a id="sym-369229"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 879 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 879–890

```
881 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
883 Объявляет — FNDIOutputParam<int32> OutCount(Context);
885 Объявляет — const int32 Num = InstData->FilteredSocketInfo.Num();
886 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
888   Вызывает OutCount.SetAndAdvance(Num)
```

<a id="sym-369230"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketBoneAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 892 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketBoneAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 892–916

```
894 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
895 Объявляет — FNDIInputParam<int32> SocketParam(Context);
897 Объявляет — FNDIOutputParam<int32> OutSocketBone(Context);
898 Объявляет — const int32 FilteredSocketBoneOffset = InstData->FilteredSocketBoneOffset;
899 Объявляет — const int32 Max = FilteredSockets.Num() - 1;
901 Если (Max != INDEX_NONE)
903   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
905     Объявляет — const int32 SocketIndex = FMath::Clamp(SocketParam.GetAndAdvance(), 0, Max);
906     Вызывает OutSocketBone.SetAndAdvance(FilteredSocketBoneOffset + SocketIndex)
909 Иначе
911   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
913     Вызывает OutSocketBone.SetAndAdvance(-1)
```

<a id="sym-369231"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketTransform

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 918 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 918–965

```
920 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
921 Объявляет — FNDIInputParam<int32> SocketParam(Context);
922 Объявляет — FNDIInputParam<FNiagaraBool> ApplyWorldTransform(Context);
924 Объявляет — FNDIOutputParam<FVector3f> OutSocketTranslate(Context);
925 Объявляет — FNDIOutputParam<FQuat4f> OutSocketRotation(Context);
926 Объявляет — FNDIOutputParam<FVector3f> OutSocketScale(Context);
928 Объявляет — const TArray<FTransform3f>& CurrentFilteredSockets = InstData->GetFilteredSocketsCurrBuffer();
929 Объявляет — const int32 SocketMax = CurrentFilteredSockets.Num() - 1;
930 Если (SocketMax >= 0)
932   Объявляет — const bool bNeedsRotation = OutSocketRotation.IsValid();
933   Объявляет — const FMatrix InstanceTransform = InstData->Transform;
934   Объявляет — const FQuat4f InstanceRotation = bNeedsRotation ? FQuat4f(InstanceTransform.GetMatrixWithoutScale().ToQuat()) : FQuat4f::Identity;
936   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
938     Объявляет — const int32 SocketIndex = FMath::Clamp(SocketParam.GetAndAdvance(), 0, SocketMax);
939     Объявляет — FVector SocketTranslation = (FVector)CurrentFilteredSockets[SocketIndex].GetTranslation();
940     Объявляет — FQuat4f SocketRotation = CurrentFilteredSockets[SocketIndex].GetRotation();
941     Объявляет — FVector SocketScale = (FVector)CurrentFilteredSockets[SocketIndex].GetScale3D();
943     Объявляет — const bool bApplyTransform = ApplyWorldTransform.GetAndAdvance();
944     Если (bApplyTransform)
946       Записывает в SocketTranslation значение InstanceTransform.TransformPosition(SocketTranslation)
947       Записывает в SocketRotation значение InstanceRotation * SocketRotation
948       Записывает в SocketScale значение InstanceTransform.TransformVector(SocketScale)
951     Вызывает OutSocketTranslate.SetAndAdvance((FVector3f)SocketTranslation)
952     Вызывает OutSocketRotation.SetAndAdvance(SocketRotation)
953     Вызывает OutSocketScale.SetAndAdvance((FVector3f)SocketScale)
956 Иначе
958   Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
960     Вызывает OutSocketTranslate.SetAndAdvance(FVector3f::ZeroVector)
961     Вызывает OutSocketRotation.SetAndAdvance(FQuat4f::Identity)
962     Вызывает OutSocketScale.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-369232"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocket

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 967 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocket(FVectorVMExternalFunctionContext & Context)
```

AST · строки 967–992

```
969 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
970 Объявляет — FNDIRandomHelper RandHelper(Context);
972 Объявляет — FNDIOutputParam<int32> OutSocketBone(Context);
973 Объявляет — const int32 FilteredSocketBoneOffset = InstData->FilteredSocketBoneOffset;
975 Объявляет — int32 Max = FilteredSockets.Num() - 1;
976 Если (Max != INDEX_NONE)
978   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
980     Вызывает RandHelper.GetAndAdvance()
981     Объявляет — const int32 SocketIndex = RandHelper.RandRange(i, 0, Max);
982     Вызывает OutSocketBone.SetAndAdvance(FilteredSocketBoneOffset + SocketIndex)
985 Иначе
987   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
989     Вызывает OutSocketBone.SetAndAdvance(-1)
```

<a id="sym-369233"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocketOrBone

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 994 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocketOrBone(FVectorVMExternalFunctionContext & Context)
```

AST · строки 994–1027

```
996 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
997 Объявляет — FNDIRandomHelper RandHelper(Context);
999 Объявляет — FNDIOutputParam<int32> OutBoneIndex(Context);
1001 Объявляет — const int32 Max = FilteredSockets.Num() + InstData->NumFilteredBones - 1;
1002 Если (Max >= 0)
1004   Объявляет — const int32 NumFilteredBones = InstData->NumFilteredBones;
1005   Объявляет — const int32 FilteredSocketBoneOffset = InstData->FilteredSocketBoneOffset;
1006   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1008     Вызывает RandHelper.GetAndAdvance()
1009     Объявляет — const int32 FilteredIndex = RandHelper.RandRange(i, 0, Max);
1010     Если (FilteredIndex < NumFilteredBones)
1012       Вызывает OutBoneIndex.SetAndAdvance(InstData->FilteredAndUnfilteredBones[FilteredIndex])
1014     Иначе
1016       Вызывает OutBoneIndex.SetAndAdvance(FilteredSocketBoneOffset + FilteredIndex - NumFilteredBones)
1020 Иначе
1022   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1024     Вызывает OutBoneIndex.SetAndAdvance(-1)
```

<a id="sym-369234"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 1029 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1029–1039

```
1031 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1033 Объявляет — FNDIOutputParam<int32> OutCount(Context);
1034 Объявляет — const int32 Count = FilteredSockets.Num() + InstData->NumFilteredBones;
1035 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
1037   Вызывает OutCount.SetAndAdvance(Count)
```

<a id="sym-369235"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneBoneAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_BoneSampling.cpp, строка 1041 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneBoneAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1041–1076

```
1043 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1044 Объявляет — FNDIInputParam<int32> IndexParam(Context);
1045 Объявляет — FNDIOutputParam<int32> OutBoneIndex(Context);
1047 Объявляет — const int32 Max = FilteredSockets.Num() + InstData->NumFilteredBones - 1;
1048 Если (Max >= 0)
1050   Объявляет — const int32 NumFilteredBones = InstData->NumFilteredBones;
1051   Объявляет — const int32 FilteredSocketBoneOffset = InstData->FilteredSocketBoneOffset;
1052   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1054     Объявляет — const int32 FilteredIndex = IndexParam.GetAndAdvance();
1055     Если (FilteredIndex < 0)
1057       Вызывает OutBoneIndex.SetAndAdvance(-1)
1059     Иначе
1059       Если (FilteredIndex < NumFilteredBones)
1061         Вызывает OutBoneIndex.SetAndAdvance(InstData->FilteredAndUnfilteredBones[FilteredIndex])
1063       Иначе
1065         Вызывает OutBoneIndex.SetAndAdvance(FilteredSocketBoneOffset + FilteredIndex - NumFilteredBones)
1069 Иначе
1071   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1073     Вызывает OutBoneIndex.SetAndAdvance(-1)
```

<a id="sym-369236"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 19 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,RandomTriCoord)
```

[Одноимённые определения макроса](macros.md#macro-430)

Комментарий исходника

```
Final binders for all static mesh interface functions.
```

<a id="sym-369237"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 20 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriCoordSkinnedData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369238"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 21 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriCoordSkinnedDataFallback)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369239"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 22 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,VMGetSkinnedTriangleVertexData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369240"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 23 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriCoordColor)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-369241"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 24 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriCoordColorFallback)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-369242"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 25 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriCoordUV)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369243"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 26 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,IsValidTriCoord)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369244"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 27 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetFilteredTriangleCount)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369245"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 28 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetFilteredTriangleAt)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369246"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 29 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriangleCoordAtUV)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369247"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 30 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetTriangleCoordInAabb)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369248"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 58 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 58–346

```
62 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
63 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomTriCoordName
64 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
65 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
66 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
67 Записывает в Sig.bMemberFunction значение true
68 Записывает в Sig.bRequiresContext значение false
72 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
73 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::IsValidTriCoordName
74 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
75 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
76 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
77 Записывает в Sig.bMemberFunction значение true
78 Записывает в Sig.bRequiresContext значение false
79 Записывает в Sig.Description значение LOCTEXT("IsValidDesc", "Determine if this tri coordinate's triangle index is valid for this mesh. Note that this only checks the mesh index buffer size and does not include any filtering settings.")
83 Объявляет — FNiagaraFunctionSignature & Sig = OutFunctions.AddDefaulted_GetRef();
84 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleDataName
85 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
86 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
87 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
88 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
89 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
90 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
91 Записывает в Sig.bMemberFunction значение true
92 Записывает в Sig.bRequiresContext значение false
93 Записывает в Sig.Description значение LOCTEXT("GetTriangleDataDesc", "Returns bind pose triangle data.")
97 Объявляет — FNiagaraFunctionSignature & Sig = OutFunctions.AddDefaulted_GetRef();
98 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleIndicesName
99 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh"))
100 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Triangle"))
101 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index0"))
102 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index1"))
103 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index2"))
104 Записывает в Sig.bMemberFunction значение true
105 Записывает в Sig.bRequiresContext значение false
106 Записывает в Sig.Description значение LOCTEXT("GetTriangleDataDesc", "Returns bind pose triangle data.")
110 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
111 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataName
112 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
113 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
114 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
115 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
116 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
117 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
118 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
119 Записывает в Sig.bMemberFunction значение true
120 Записывает в Sig.bRequiresContext значение false
121 Записывает в Sig.Description значение LOCTEXT("GetOptionalSkinnedDataDesc", "Returns skinning dependant data for the pased MeshTriCoord in local space. All outputs are optional and you will incur zerp minimal cost if they are not connected.")
125 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
126 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataWSName
127 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
128 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
129 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
130 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
131 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
132 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
133 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
134 Записывает в Sig.bMemberFunction значение true
135 Записывает в Sig.bRequiresContext значение false
136 Записывает в Sig.Description значение LOCTEXT("GetOptionalSkinnedDataWSDesc", "Returns skinning dependant data for the pased MeshTriCoord in world space. All outputs are optional and you will incur zerp minimal cost if they are not connected.")
140 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
141 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataInterpName
142 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
143 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
144 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interp")))
145 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
146 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
147 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
148 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
149 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
150 Записывает в Sig.bMemberFunction значение true
151 Записывает в Sig.bRequiresContext значение false
152 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataDesc", "Returns skinning dependant data for the pased MeshTriCoord in local space. Interpolates between previous and current frame. All outputs are optional and you will incur zerp minimal cost if they are not connected.")
156 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
157 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataWSInterpName
158 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
159 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
160 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interp")))
161 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
162 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
163 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
164 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
165 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
166 Записывает в Sig.bMemberFunction значение true
167 Записывает в Sig.bRequiresContext значение false
168 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataWSDesc", "Returns skinning dependant data for the pased MeshTriCoord in world space. Interpolates between previous and current frame. All outputs are optional and you will incur zerp minimal cost if they are not connected.")
172 Объявляет — FNiagaraFunctionSignature BaseSig;
173 Вызывает BaseSig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh"))
174 Вызывает BaseSig.Inputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Triangle"))
175 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position 0"))
176 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity 0"))
177 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal 0"))
178 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal 0"))
179 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent 0"))
180 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position 1"))
181 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity 1"))
182 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal 1"))
183 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal 1"))
184 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent 1"))
185 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position 2"))
186 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity 2"))
187 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal 2"))
188 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal 2"))
189 Вызывает BaseSig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent 2"))
190 Записывает в BaseSig.bMemberFunction значение true
191 Записывает в BaseSig.bRequiresContext значение false
193 Записывает в OutFunctions.Add_GetRef(BaseSig).Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataName
194 Записывает в OutFunctions.Add_GetRef(BaseSig).Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataWSName
196 Вызывает BaseSig.Inputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interp"))
197 Записывает в OutFunctions.Add_GetRef(BaseSig).Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataInterpName
198 Записывает в OutFunctions.Add_GetRef(BaseSig).Name значение FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataWSInterpName
202 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
203 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriColorName
204 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
205 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
206 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetColorDef(), TEXT("Color")))
207 Записывает в Sig.bMemberFunction значение true
208 Записывает в Sig.bRequiresContext значение false
212 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
213 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriUVName
214 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
215 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
216 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("UV Set")))
218 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec2Def(), TEXT("UV")))
219 Записывает в Sig.bMemberFunction значение true
220 Записывает в Sig.bRequiresContext значение false
224 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
225 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriCoordVerticesName
226 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
227 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("TriangleIndex")))
228 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex 0")))
229 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex 1")))
230 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex 2")))
231 Записывает в Sig.bMemberFunction значение true
232 Записывает в Sig.bRequiresContext значение false
233 Записывает в Sig.Description значение LOCTEXT("GetTriCoordVetsName", "Takes the TriangleIndex from a MeshTriCoord and returns the vertices for that triangle.")
237 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
238 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomTriangleName
239 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
240 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
241 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
242 Записывает в Sig.bMemberFunction значение true
243 Записывает в Sig.bRequiresContext значение false
246 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
247 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleCountName
248 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
249 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
250 Записывает в Sig.bMemberFunction значение true
251 Записывает в Sig.bRequiresContext значение false
255 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
256 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomFilteredTriangleName
257 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
258 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
259 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
260 Записывает в Sig.bMemberFunction значение true
261 Записывает в Sig.bRequiresContext значение false
264 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
265 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredTriangleCountName
266 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
267 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
268 Записывает в Sig.bMemberFunction значение true
269 Записывает в Sig.bRequiresContext значение false
272 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
273 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredTriangleAtName
274 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
275 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index")))
276 Вызывает Sig.Inputs.Add_GetRef(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("BaryCoord"))).SetValue(FVector3f(1.0f / 3.0f))
277 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
278 Записывает в Sig.bMemberFunction значение true
279 Записывает в Sig.bRequiresContext значение false
283 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
284 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleCoordAtUVName
285 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
287 Объявляет — FNiagaraVariable EnabledVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Enabled"));
288 Вызывает EnabledVariable.SetValue(true)
289 Вызывает Sig.Inputs.Add(EnabledVariable)
291 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec2Def(), TEXT("UV")))
293 Объявляет — FNiagaraVariable ToleranceVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Tolerance"));
294 Вызывает ToleranceVariable.SetValue(KINDA_SMALL_NUMBER)
295 Вызывает Sig.Inputs.Add(ToleranceVariable)
297 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
298 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
299 Записывает в Sig.bMemberFunction значение true
300 Записывает в Sig.bRequiresContext значение false
304 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
305 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleCoordInAabbName
306 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
308 Объявляет — FNiagaraVariable EnabledVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Enabled"));
309 Вызывает EnabledVariable.SetValue(true)
310 Вызывает Sig.Inputs.Add(EnabledVariable)
312 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec2Def(), TEXT("UvMin")))
313 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec2Def(), TEXT("UvMax")))
314 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FMeshTriCoordinate::StaticStruct()), TEXT("Coord")))
315 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
316 Записывает в Sig.bMemberFunction значение true
317 Записывает в Sig.bRequiresContext значение false
321 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
322 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetAdjacentTriangleIndexName
323 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
324 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex ID")))
325 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Adjacency Index")))
326 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Triangle Index")))
327 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
328 Записывает в Sig.bMemberFunction значение true
329 Записывает в Sig.bRequiresContext значение false
330 Записывает в Sig.bSupportsCPU значение false
334 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
335 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetTriangleNeighborName
336 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
337 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Triangle Index")))
338 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Edge Index")))
339 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Neighbor Triangle Index")))
340 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Neighbor Edge Index")))
341 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
342 Записывает в Sig.bMemberFunction значение true
343 Записывает в Sig.bRequiresContext значение false
344 Записывает в Sig.bSupportsCPU значение false
```

<a id="sym-369249"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 349 · function

```
void UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 349–493

```
351 Операция — using TInterpOff = TIntegralConstant<bool, false>;
352 Операция — using TInterpOn = TIntegralConstant<bool, true>;
354 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomTriCoordName)
356   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 4)
357   Вызывает TFilterModeBinder<TAreaWeightingModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, RandomTriCoord)>>::Bind(this, BindingInfo, InstanceData, OutFunc)
359 Иначе
359   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::IsValidTriCoordName)
361     Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
362     Вызывает TFilterModeBinder<TAreaWeightingModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, IsValidTriCoord)>>::Bind(this, BindingInfo, InstanceData, OutFunc)
364   Иначе
364     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriangleDataName)
366       Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 12)
367       Записывает в OutFunc значение FVMExternalFunction::CreateLambda([this](FVectorVMExternalFunctionContext& Context) {this->GetTriangleData(Context);})
369     Иначе
369       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriangleIndicesName)
371         Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices)
373       Иначе
373         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataName)
375           Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 15)
376           Если (InstanceData->bAllowCPUMeshDataAccess)
378             Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TVertexAccessorBinder<TNDIExplicitBinder<TInterpOff, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
380           Иначе
382             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedDataFallback)::Bind<FNDITransformHandlerNoop, TInterpOff>(this, BindingInfo, InstanceData, OutFunc)
382             Операция — ;
385         Иначе
385           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataWSName)
387             Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 15)
388             Если (InstanceData->bAllowCPUMeshDataAccess)
390               Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, false>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
392             Иначе
394               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedDataFallback)::Bind<FNDITransformHandler, TInterpOff>(this, BindingInfo, InstanceData, OutFunc)
394               Операция — ;
397           Иначе
397             Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataInterpName)
399               Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 15)
400               Если (InstanceData->bAllowCPUMeshDataAccess)
402                 Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TVertexAccessorBinder<TNDIExplicitBinder<TInterpOn, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
404               Иначе
406                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedDataFallback)::Bind<FNDITransformHandlerNoop, TInterpOn>(this, BindingInfo, InstanceData, OutFunc)
406                 Операция — ;
409             Иначе
409               Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleDataWSInterpName)
411                 Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 15)
412                 Если (InstanceData->bAllowCPUMeshDataAccess)
414                   Вызывает TSkinningModeBinder<TNDIExplicitBinder< FNDITransformHandler, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, true>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
416                 Иначе
418                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordSkinnedDataFallback)::Bind<FNDITransformHandler, TInterpOn>(this, BindingInfo, InstanceData, OutFunc)
418                   Операция — ;
421               Иначе
421                 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataName)
423                   Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, false>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, VMGetSkinnedTriangleVertexData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
425                 Иначе
425                   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataWSName)
427                     Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, false>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, VMGetSkinnedTriangleVertexData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
429                   Иначе
429                     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataInterpName)
431                       Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, true>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, VMGetSkinnedTriangleVertexData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
433                     Иначе
433                       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedTriangleVertexDataWSInterpName)
435                         Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TVertexAccessorBinder<TNDIExplicitBinder<TIntegralConstant<bool, true>, NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, VMGetSkinnedTriangleVertexData)>>>>::BindIgnoreCPUAccess(this, BindingInfo, InstanceData, OutFunc)
437                       Иначе
437                         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriColorName)
439                           Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 4)
440                           Если (InstanceData->HasColorData())
442                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordColor)::Bind(this, OutFunc)
442                             Операция — ;
444                           Иначе
446                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordColorFallback)::Bind(this, OutFunc)
446                             Операция — ;
449                         Иначе
449                           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriUVName)
451                             Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 2)
452                             Вызывает TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriCoordUV)>::Bind(this, BindingInfo, InstanceData, OutFunc)
454                           Иначе
454                             Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriCoordVerticesName)
456                               Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices)
458                             Иначе
458                               Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomTriangleName)
460                                 Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 4)
461                                 Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomTriangle)
463                               Иначе
463                                 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriangleCountName)
465                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
466                                   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetTriangleCount)
468                                 Иначе
468                                   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomFilteredTriangleName)
470                                     Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 4)
471                                     Вызывает TFilterModeBinder<TAreaWeightingModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, RandomTriCoord)>>::Bind(this, BindingInfo, InstanceData, OutFunc)
473                                   Иначе
473                                     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredTriangleCountName)
475                                       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
476                                       Вызывает TFilterModeBinder<TAreaWeightingModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredTriangleCount)>>::Bind(this, BindingInfo, InstanceData, OutFunc)
478                                     Иначе
478                                       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredTriangleAtName)
480                                         Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 4)
481                                         Вызывает TFilterModeBinder<TAreaWeightingModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredTriangleAt)>>::Bind(this, BindingInfo, InstanceData, OutFunc)
483                                       Иначе
483                                         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriangleCoordAtUVName)
485                                           Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 5)
486                                           Вызывает TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriangleCoordAtUV)>::Bind(this, BindingInfo, InstanceData, OutFunc)
488                                         Иначе
488                                           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetTriangleCoordInAabbName)
490                                             Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 5)
491                                             Вызывает TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetTriangleCoordInAabb)>::Bind(this, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-369250"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction::__anon6382958f0102

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 367 · function

```
UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction::__anon6382958f0102(FVectorVMExternalFunctionContext& Context)
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [this]
367 Вызывает this->GetTriangleData(Context)
```

<a id="sym-369251"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 496 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

AST · строки 496–500

```
498 Вызывает checkf(false, TEXT("Invalid template call for RandomTriIndex. Bug in Filter binding or Area Weighting binding. Contact code team."))
499 Возвращает 0
```

<a id="sym-369252"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 503 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 503–515

```
506 Объявляет — int32 Tri = -1;
507 Объявляет — const int NumSections = Accessor.LODData->RenderSections.Num();
508 Если ( NumSections > 0 )
510   Объявляет — const int32 SectionIndex = RandHelper.RandRange(InstanceIndex, 0, NumSections - 1);
511   Объявляет — const FSkelMeshRenderSection& Section = Accessor.LODData->RenderSections[SectionIndex];
512   Записывает в Tri значение (Section.BaseIndex / 3) + RandHelper.RandRange(InstanceIndex, 0, Section.NumTriangles - 1)
514 Возвращает Tri
```

<a id="sym-369253"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 518 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 518–530

```
521 Вызывает check(Accessor.Mesh)
522 Объявляет — int32 Tri = -1;
523 Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = Accessor.Mesh->GetSamplingInfo();
524 Объявляет — const FSkeletalMeshSamplingLODBuiltData& WholeMeshBuiltData = SamplingInfo.GetWholeMeshLODBuiltData(InstData->GetLODIndex());
525 Если (WholeMeshBuiltData.AreaWeightedTriangleSampler.GetNumEntries() > 0 )
527   Записывает в Tri значение WholeMeshBuiltData.AreaWeightedTriangleSampler.GetEntryIndex(RandHelper.Rand(InstanceIndex), RandHelper.Rand(InstanceIndex))
529 Возвращает Tri
```

<a id="sym-369254"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 533 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 533–544

```
536 Объявляет — int32 Tri = -1;
537 Объявляет — const int32 SectionNumTriangles = Accessor.SamplingRegionBuiltData->TriangleIndices.Num();
538 Если (SectionNumTriangles > 0)
540   Объявляет — const int32 Idx = RandHelper.RandRange(InstanceIndex, 0, SectionNumTriangles - 1);
541   Записывает в Tri значение Accessor.SamplingRegionBuiltData->TriangleIndices[Idx] / 3
543 Возвращает Tri
```

<a id="sym-369255"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 547 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 547–557

```
550 Объявляет — int32 Tri = -1;
551 Если (Accessor.SamplingRegionBuiltData->AreaWeightedSampler.GetNumEntries() > 0)
553   Объявляет — const int32 Idx = Accessor.SamplingRegionBuiltData->AreaWeightedSampler.GetEntryIndex(RandHelper.Rand(InstanceIndex), RandHelper.Rand(InstanceIndex));
554   Записывает в Tri значение Accessor.SamplingRegionBuiltData->TriangleIndices[Idx] / 3
556 Возвращает Tri
```

<a id="sym-369256"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 560 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 560–579

```
563 Вызывает check(Accessor.Mesh)
564 Объявляет — int32 Tri = -1;
565 Объявляет — const int32 NumRegions = InstData->SamplingRegionIndices.Num();
566 Если (NumRegions > 0)
568   Объявляет — const int32 RegionIdx = RandHelper.RandRange(InstanceIndex, 0, NumRegions - 1);
569   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = Accessor.Mesh->GetSamplingInfo();
570   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
571   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
572   Если (RegionBuiltData.TriangleIndices.Num() > 0)
574     Объявляет — const int32 Idx = RandHelper.RandRange(InstanceIndex, 0, RegionBuiltData.TriangleIndices.Num() - 1);
575     Записывает в Tri значение RegionBuiltData.TriangleIndices[Idx] / 3
578 Возвращает Tri
```

<a id="sym-369257"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 582 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Границы Ctags · строки 582–600

```
585 Вызывает check(Accessor.Mesh)
586 Объявляет — int32 Tri = -1;
587 Если ( InstData->SamplingRegionAreaWeightedSampler.GetNumEntries() > 0 )
589   Объявляет — const int32 RegionIdx = InstData->SamplingRegionAreaWeightedSampler.GetEntryIndex(RandHelper.Rand(InstanceIndex), RandHelper.Rand(InstanceIndex));
590   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = Accessor.Mesh->GetSamplingInfo();
591   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
592   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
593   Если (RegionBuiltData.AreaWeightedSampler.GetNumEntries() > 0)
595     Объявляет — const int32 Idx = RegionBuiltData.AreaWeightedSampler.GetEntryIndex(RandHelper.Rand(InstanceIndex), RandHelper.Rand(InstanceIndex));
596     Записывает в Tri значение RegionBuiltData.TriangleIndices[Idx] / 3
599 Возвращает Tri
```

<a id="sym-369258"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriCoord

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 603 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomTriCoord(FVectorVMExternalFunctionContext & Context)
```

AST · строки 603–636

```
605 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
607 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
609 Объявляет — FNDIRandomHelper RandHelper(Context);
611 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
613 Объявляет — FNDIOutputParam<int32> OutTri(Context);
614 Объявляет — FNDIOutputParam<FVector3f> OutBary(Context);
616 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
617 Вызывает MeshAccessor.Init<FilterMode, AreaWeightingMode>(InstData)
619 Если (MeshAccessor.IsLODAccessible())
621   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
623     Вызывает RandHelper.GetAndAdvance()
624     Вызывает OutTri.SetAndAdvance(RandomTriIndex<FilterMode, AreaWeightingMode>(RandHelper, MeshAccessor, InstData, i))
625     Вызывает OutBary.SetAndAdvance(RandomBarycentricCoord(Context.GetRandStream()))
628 Иначе
630   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
632     Вызывает OutTri.SetAndAdvance(-1)
633     Вызывает OutBary.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-369259"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidTriCoord

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 639 · function

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidTriCoord(FVectorVMExternalFunctionContext & Context)
```

AST · строки 639–672

```
641 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
643 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
645 Объявляет — VectorVM::FExternalFuncInputHandler<int32> TriParam(Context);
646 Объявляет — VectorVM::FExternalFuncInputHandler<float> BaryXParam(Context);
647 Объявляет — VectorVM::FExternalFuncInputHandler<float> BaryYParam(Context);
648 Объявляет — VectorVM::FExternalFuncInputHandler<float> BaryZParam(Context);
650 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
652 Объявляет — FNDIOutputParam<FNiagaraBool> OutValid(Context);
654 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
655 Вызывает MeshAccessor.Init<FilterMode, AreaWeightingMode>(InstData)
657 Если (MeshAccessor.IsLODAccessible())
659   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
661     Объявляет — const int32 RequestedIndex = (TriParam.GetAndAdvance() * 3) + 2;
662     Вызывает OutValid.SetAndAdvance(MeshAccessor.IndexBuffer != nullptr && MeshAccessor.IndexBuffer->Num() > RequestedIndex)
665 Иначе
667   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
669     Вызывает OutValid.SetAndAdvance(false)
```

<a id="sym-369260"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriangle

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 676 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomTriangle(FVectorVMExternalFunctionContext & Context)
```

AST · строки 676–743

```
678 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
680 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
681 Объявляет — FNDIRandomHelper RandHelper(Context);
682 Объявляет — FNDIOutputParam<int32> OutTri(Context);
683 Объявляет — FNDIOutputParam<FVector3f> OutBary(Context);
685 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
686 Вызывает MeshAccessor.Init<TIntegralConstant<int32, 0>, TIntegralConstant<int32, 0>>(InstData)
688 Если (!MeshAccessor.IsLODAccessible())
690   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
692     Вызывает OutTri.SetAndAdvance(-1)
693     Вызывает OutBary.SetAndAdvance(FVector3f::ZeroVector)
695   Завершает вызов без значения
698 Если (USkeletalMesh* SkelMesh = MeshAccessor.Mesh)
700   Объявляет — const int32 LODIndex = InstData->GetLODIndex();
701   Объявляет — const bool bAreaWeighted = SkelMesh->GetLODInfo(LODIndex)->bSupportUniformlyDistributedSampling;
703   Если (bAreaWeighted)
705     Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
706     Объявляет — const FSkeletalMeshSamplingBuiltData& SamplingInfoBuiltData = SamplingInfo.GetBuiltData();
707     Если (SamplingInfoBuiltData.WholeMeshBuiltData.IsValidIndex(LODIndex))
710       Объявляет — const FSkeletalMeshSamplingLODBuiltData& WholeMeshBuiltData = SamplingInfoBuiltData.WholeMeshBuiltData[LODIndex];
711       Если (WholeMeshBuiltData.AreaWeightedTriangleSampler.GetNumEntries() > 0)
713         Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
715           Вызывает RandHelper.GetAndAdvance()
716           Вызывает OutTri.SetAndAdvance(WholeMeshBuiltData.AreaWeightedTriangleSampler.GetEntryIndex(RandHelper.Rand(i), RandHelper.Rand(i)))
717           Вызывает OutBary.SetAndAdvance(RandHelper.RandomBarycentricCoord(i))
719         Завершает вызов без значения
725 Объявляет — const int32 MaxTriangle = (MeshAccessor.IndexBuffer->Num() / 3) - 1;
726 Если (MaxTriangle >= 0)
728   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
730     Вызывает RandHelper.GetAndAdvance()
731     Вызывает OutTri.SetAndAdvance(RandHelper.RandRange(i, 0, MaxTriangle))
732     Вызывает OutBary.SetAndAdvance(RandHelper.RandomBarycentricCoord(i))
735 Иначе
737   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
739     Вызывает OutTri.SetAndAdvance(-1)
740     Вызывает OutBary.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-369261"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 745 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 745–760

```
747 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
749 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
750 Объявляет — FNDIOutputParam<int32> OutCount(Context);
752 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
753 Вызывает MeshAccessor.Init<TIntegralConstant<int32, 0>, TIntegralConstant<int32, 0>>(InstData)
755 Объявляет — const int32 NumTriangles = MeshAccessor.IsLODAccessible() ? MeshAccessor.IndexBuffer->Num() / 3 : 0;
756 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
758   Вызывает OutCount.SetAndAdvance(NumTriangles)
```

<a id="sym-369262"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 763 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

AST · строки 763–767

```
765 Вызывает checkf(false, TEXT("Invalid template call for GetFilteredTriangleCount. Bug in Filter binding or Area Weighting binding. Contact code team."))
766 Возвращает 0
```

<a id="sym-369263"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 770 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 770–779

```
773 Объявляет — int32 NumTris = 0;
774 Цикл — for (int32 i = 0; i < Accessor.LODData->RenderSections.Num(); i++)
776   Обновляет NumTris операцией += с Accessor.LODData->RenderSections[i].NumTriangles
778 Возвращает NumTris
```

<a id="sym-369264"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 782 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 782–789

```
785 Вызывает check(Accessor.Mesh)
786 Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = Accessor.Mesh->GetSamplingInfo();
787 Объявляет — const FSkeletalMeshSamplingLODBuiltData& WholeMeshBuiltData = SamplingInfo.GetWholeMeshLODBuiltData(InstData->GetLODIndex());
788 Возвращает WholeMeshBuiltData.AreaWeightedTriangleSampler.GetNumEntries()
```

<a id="sym-369265"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 792 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Возвращает результат Accessor.SamplingRegionBuiltData->TriangleIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 792–796

```
795 Возвращает Accessor.SamplingRegionBuiltData->TriangleIndices.Num()
```

<a id="sym-369266"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 799 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Возвращает результат Accessor.SamplingRegionBuiltData->AreaWeightedSampler.GetNumEntries без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 799–803

```
802 Возвращает Accessor.SamplingRegionBuiltData->AreaWeightedSampler.GetNumEntries()
```

<a id="sym-369267"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 806 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 806–821

```
809 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
810 Вызывает check(SkelMesh)
811 Объявляет — int32 NumTris = 0;
813 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
815   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
816   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
817   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
818   Обновляет NumTris операцией += с RegionBuiltData.TriangleIndices.Num()
820 Возвращает NumTris
```

<a id="sym-369268"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 824 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 824–839

```
827 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
828 Вызывает check(SkelMesh)
829 Объявляет — int32 NumTris = 0;
831 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
833   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
834   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
835   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
836   Обновляет NumTris операцией += с RegionBuiltData.TriangleIndices.Num()
838 Возвращает NumTris
```

<a id="sym-369269"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 842 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 842–858

```
844 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
845 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
846 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
848 Объявляет — FNDIOutputParam<int32> OutTri(Context);
850 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
851 Вызывает MeshAccessor.Init<FilterMode, AreaWeightingMode>(InstData)
853 Объявляет — int32 Count = MeshAccessor.IsLODAccessible() ? GetFilteredTriangleCount<FilterMode, AreaWeightingMode>(MeshAccessor, InstData) : 0;
854 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
856   Вызывает OutTri.SetAndAdvance(Count)
```

<a id="sym-369270"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 863 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

AST · строки 863–867

```
865 Вызывает checkf(false, TEXT("Invalid template call for GetFilteredTriangleAt. Bug in Filter binding or Area Weighting binding. Contact code team."))
866 Возвращает 0
```

<a id="sym-369271"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 870 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 870–883

```
873 Цикл — for (int32 i = 0; i < Accessor.LODData->RenderSections.Num(); i++)
875   Если (Accessor.LODData->RenderSections[i].NumTriangles > (uint32)FilteredIndex)
877     Объявляет — const FSkelMeshRenderSection& Sec = Accessor.LODData->RenderSections[i];
878     Возвращает Sec.BaseIndex + FilteredIndex
880   Обновляет FilteredIndex операцией -= с Accessor.LODData->RenderSections[i].NumTriangles
882 Возвращает 0
```

<a id="sym-369272"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 886 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 886–891

```
889 Объявляет — int32 TriIdx = FilteredIndex;
890 Возвращает TriIdx
```

<a id="sym-369273"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 894 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 894–900

```
897 Объявляет — int32 MaxIdx = Accessor.SamplingRegionBuiltData->TriangleIndices.Num() - 1;
898 Записывает в FilteredIndex значение FMath::Min(FilteredIndex, MaxIdx)
899 Возвращает Accessor.SamplingRegionBuiltData->TriangleIndices[FilteredIndex] / 3
```

<a id="sym-369274"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 903 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 903–911

```
906 Объявляет — int32 Idx = FilteredIndex;
907 Объявляет — int32 MaxIdx = Accessor.SamplingRegionBuiltData->TriangleIndices.Num() - 1;
908 Записывает в Idx значение FMath::Min(Idx, MaxIdx)
910 Возвращает Accessor.SamplingRegionBuiltData->TriangleIndices[Idx] / 3
```

<a id="sym-369275"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 914 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 914–933

```
917 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
918 Вызывает check(SkelMesh)
920 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
922   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
923   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
924   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
925   Если (FilteredIndex < RegionBuiltData.TriangleIndices.Num())
927     Возвращает RegionBuiltData.TriangleIndices[FilteredIndex] / 3
930   Обновляет FilteredIndex операцией -= с RegionBuiltData.TriangleIndices.Num()
932 Возвращает 0
```

<a id="sym-369276"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 936 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 936–954

```
939 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
940 Вызывает check(SkelMesh)
942 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
944   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
945   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
946   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
947   Если (FilteredIndex < RegionBuiltData.TriangleIndices.Num())
949     Возвращает RegionBuiltData.TriangleIndices[FilteredIndex] / 3
951   Обновляет FilteredIndex операцией -= с RegionBuiltData.TriangleIndices.Num()
953 Возвращает 0
```

<a id="sym-369277"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 957 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 957–995

```
959 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
961 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
962 Объявляет — VectorVM::FExternalFuncInputHandler<int32> TriParam(Context);
963 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
965 Объявляет — FNDIInputParam<FVector3f> InBary(Context);
966 Объявляет — FNDIOutputParam<int32> OutTri(Context);
967 Объявляет — FNDIOutputParam<FVector3f> OutBary(Context);
969 Объявляет — FSkeletalMeshAccessorHelper Accessor;
970 Вызывает Accessor.Init<FilterMode, AreaWeightingMode>(InstData)
972 Если (Accessor.IsLODAccessible())
974   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
976     Объявляет — int32 Tri = TriParam.GetAndAdvance();
977     Объявляет — int32 RealIdx = 0;
978     Записывает в RealIdx значение GetFilteredTriangleAt<FilterMode, AreaWeightingMode>(Accessor, InstData, Tri)
980     Объявляет — const int32 TriMax = (Accessor.IndexBuffer->Num() / 3) - 1;
981     Записывает в RealIdx значение FMath::Clamp(RealIdx, 0, TriMax)
983     Вызывает OutTri.SetAndAdvance(RealIdx)
984     Вызывает OutBary.SetAndAdvance(InBary.GetAndAdvance())
987 Иначе
989   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
991     Вызывает OutTri.SetAndAdvance(-1)
992     Вызывает OutBary.SetAndAdvance(InBary.GetAndAdvance())
```

<a id="sym-369278"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColor

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 997 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColor(FVectorVMExternalFunctionContext & Context)
```

AST · строки 997–1035

```
999 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1000 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1001 Объявляет — FNDIInputParam<int32> TriParam(Context);
1002 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1004 Объявляет — FNDIOutputParam<FLinearColor> OutColor(Context);
1006 Если ( const FSkeletalMeshLODRenderData* LODData = InstData->CachedLODData )
1008   Объявляет — const FColorVertexBuffer& Colors = LODData->StaticVertexBuffers.ColorVertexBuffer;
1010   Объявляет — const FMultiSizeIndexContainer& Indices = LODData->MultiSizeIndexContainer;
1011   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = Indices.GetIndexBuffer();
1012   Объявляет — const int32 TriMax = (IndexBuffer->Num() / 3) - 1;
1013   Если (TriMax >= 0 && (Colors.GetNumVertices() > 0) && (Colors.GetVertexData() != nullptr) && Colors.GetAllowCPUAccess() )
1015     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1017       Объявляет — const int32 Tri = FMath::Clamp(TriParam.GetAndAdvance(), 0, TriMax) * 3;
1018       Объявляет — const int32 Idx0 = IndexBuffer->Get(Tri);
1019       Объявляет — const int32 Idx1 = IndexBuffer->Get(Tri + 1);
1020       Объявляет — const int32 Idx2 = IndexBuffer->Get(Tri + 2);
1022       Объявляет — FLinearColor Color = BarycentricInterpolate(BaryParam.GetAndAdvance(), Colors.VertexColor(Idx0).ReinterpretAsLinear(), Colors.VertexColor(Idx1).ReinterpretAsLinear(), Colors.VertexColor(Idx2).ReinterpretAsLinear());
1023       Вызывает OutColor.SetAndAdvance(Color)
1026     Завершает вызов без значения
1031 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1033   Вызывает OutColor.SetAndAdvance(FLinearColor::White)
```

<a id="sym-369279"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColorFallback

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1038 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColorFallback(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1038–1050

```
1040 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1041 Объявляет — FNDIInputParam<int32> TriParam(Context);
1042 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1044 Объявляет — FNDIOutputParam<FLinearColor> OutColor(Context);
1046 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1048   Вызывает OutColor.SetAndAdvance(FLinearColor::White)
```

<a id="sym-369280"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1053 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1053–1101

```
1055 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1056 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1057 Объявляет — VertexAccessorType VertAccessor;
1058 Объявляет — FNDIInputParam<int32> TriParam(Context);
1059 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1060 Объявляет — FNDIInputParam<int32> UVSetParam(Context);
1062 Вызывает checkf(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
1063 Вызывает checkf(InstData->bMeshValid, TEXT("Skeletal Mesh Interface has invalid mesh. %s"), *GetPathName())
1065 Объявляет — FNDIOutputParam<FVector2f> OutUV(Context);
1067 Если ( const FSkeletalMeshLODRenderData* LODData = InstData->CachedLODData )
1069   Объявляет — const FMultiSizeIndexContainer& Indices = LODData->MultiSizeIndexContainer;
1070   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = Indices.GetIndexBuffer();
1071   Объявляет — const int32 TriMax = (IndexBuffer->Num() / 3) - 1;
1072   Если (TriMax >= 0)
1074     Объявляет — const int32 UVSetMax = LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() - 1;
1075     Объявляет — const float InvDt = 1.0f / InstData->DeltaSeconds;
1076     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1078       Объявляет — const int32 Tri = FMath::Clamp(TriParam.GetAndAdvance(), 0, TriMax) * 3;
1079       Объявляет — const int32 Idx0 = IndexBuffer->Get(Tri);
1080       Объявляет — const int32 Idx1 = IndexBuffer->Get(Tri + 1);
1081       Объявляет — const int32 Idx2 = IndexBuffer->Get(Tri + 2);
1082       Объявляет — const int32 UVSet = FMath::Clamp(UVSetParam.GetAndAdvance(), 0, UVSetMax);
1083       Объявляет — const FVector2f UV0 = FVector2f(VertAccessor.GetVertexUV(LODData, Idx0, UVSet));
1084       Объявляет — const FVector2f UV1 = FVector2f(VertAccessor.GetVertexUV(LODData, Idx1, UVSet));
1085       Объявляет — const FVector2f UV2 = FVector2f(VertAccessor.GetVertexUV(LODData, Idx2, UVSet));
1087       Объявляет — FVector2f UV = BarycentricInterpolate(BaryParam.GetAndAdvance(), UV0, UV1, UV2);
1088       Вызывает OutUV.SetAndAdvance(UV)
1092     Завершает вызов без значения
1097 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
1099   Вызывает OutUV.SetAndAdvance(FVector2f::ZeroVector)
```

<a id="sym-369281"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1105 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV(FVectorVMExternalFunctionContext & Context)
```

Границы Ctags · строки 1105–1118

```
1107 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1108 Объявляет — FNDIInputParam<int32> TriParam(Context);
1109 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1110 Объявляет — FNDIInputParam<int32> UVSetParam(Context);
1112 Объявляет — FNDIOutputParam<FVector2f> OutUV(Context);
1114 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1116   Вызывает OutUV.SetAndAdvance(FVector2f::ZeroVector)
```

<a id="sym-369282"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1121 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1121–1170

```
1123 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1124 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1125 Объявляет — FNDIInputParam<bool> InEnabled(Context);
1126 Объявляет — FNDIInputParam<FVector2f> InUV(Context);
1127 Объявляет — FNDIInputParam<float> InTolerance(Context);
1129 Объявляет — FNDIOutputParam<int32> OutTriangleIndex(Context);
1130 Объявляет — FNDIOutputParam<FVector3f> OutBaryCoord(Context);
1131 Объявляет — FNDIOutputParam<FNiagaraBool> OutIsValid(Context);
1133 Вызывает checkf(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
1134 Вызывает checkf(InstData->bMeshValid, TEXT("Skeletal Mesh Interface has invalid mesh. %s"), *GetPathName())
1136 Объявляет — const FSkeletalMeshUvMapping* UvMapping = InstData->UvMapping ? InstData->UvMapping.GetMappingData() : nullptr;
1138 Если (UvMapping)
1140   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1142     Объявляет — const bool Enabled = InEnabled.GetAndAdvance();
1143     Объявляет — const FVector2D SourceUv = FVector2D(InUV.GetAndAdvance());
1144     Объявляет — const float Tolerance = InTolerance.GetAndAdvance();
1146     Объявляет — FVector3f BaryCoord(ForceInitToZero);
1147     Объявляет — int32 TriangleIndex = INDEX_NONE;
1149     Если (Enabled)
1151       Объявляет — FVector BaryCoordD;
1152       Записывает в TriangleIndex значение UvMapping->FindFirstTriangle(SourceUv, Tolerance, BaryCoordD)
1153       Записывает в BaryCoord значение FVector3f(BaryCoordD)
1156     Вызывает OutTriangleIndex.SetAndAdvance(TriangleIndex)
1157     Вызывает OutBaryCoord.SetAndAdvance(BaryCoord)
1158     Вызывает OutIsValid.SetAndAdvance(TriangleIndex != INDEX_NONE)
1161 Иначе
1163   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1165     Вызывает OutTriangleIndex.SetAndAdvance(INDEX_NONE)
1166     Вызывает OutBaryCoord.SetAndAdvance(FVector3f::ZeroVector)
1167     Вызывает OutIsValid.SetAndAdvance(false)
```

<a id="sym-369283"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1174 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV(FVectorVMExternalFunctionContext & Context)
```

Границы Ctags · строки 1174–1191

```
1176 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1177 Объявляет — FNDIInputParam<bool> InEnabled(Context);
1178 Объявляет — FNDIInputParam<FVector2f> InUV(Context);
1179 Объявляет — FNDIInputParam<float> InTolerance(Context);
1181 Объявляет — FNDIOutputParam<int32> OutTriangleIndex(Context);
1182 Объявляет — FNDIOutputParam<FVector3f> OutBaryCoord(Context);
1183 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
1185 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1187   Вызывает OutTriangleIndex.SetAndAdvance(INDEX_NONE)
1188   Вызывает OutBaryCoord.SetAndAdvance(FVector3f::ZeroVector)
1189   Вызывает OutIsValid.SetAndAdvance(false)
```

<a id="sym-369284"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1195 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1195–1243

```
1197 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1198 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1199 Объявляет — FNDIInputParam<bool> InEnabled(Context);
1200 Объявляет — FNDIInputParam<FVector2f> InMinExtent(Context);
1201 Объявляет — FNDIInputParam<FVector2f> InMaxExtent(Context);
1203 Объявляет — FNDIOutputParam<int32> OutTriangleIndex(Context);
1204 Объявляет — FNDIOutputParam<FVector3f> OutBaryCoord(Context);
1205 Объявляет — FNDIOutputParam<FNiagaraBool> OutIsValid(Context);
1207 Вызывает checkf(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
1208 Вызывает checkf(InstData->bMeshValid, TEXT("Skeletal Mesh Interface has invalid mesh. %s"), *GetPathName())
1210 Объявляет — const FSkeletalMeshUvMapping* UvMapping = InstData->UvMapping ? InstData->UvMapping.GetMappingData() : nullptr;
1212 Если (UvMapping)
1214   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1216     Объявляет — const bool Enabled = InEnabled.GetAndAdvance();
1217     Объявляет — const FVector2D MinExtent = FVector2D(InMinExtent.GetAndAdvance());
1218     Объявляет — const FVector2D MaxExtent = FVector2D(InMaxExtent.GetAndAdvance());
1220     Объявляет — FVector3f BaryCoord(ForceInitToZero);
1221     Объявляет — int32 TriangleIndex = INDEX_NONE;
1222     Если (Enabled)
1224       Объявляет — FVector BaryCoordD;
1225       Записывает в TriangleIndex значение UvMapping->FindFirstTriangle(FBox2D(MinExtent, MaxExtent), BaryCoordD)
1226       Записывает в BaryCoord значение FVector3f(BaryCoordD)
1229     Вызывает OutTriangleIndex.SetAndAdvance(TriangleIndex)
1230     Вызывает OutBaryCoord.SetAndAdvance(BaryCoord)
1231     Вызывает OutIsValid.SetAndAdvance(TriangleIndex != INDEX_NONE)
1234 Иначе
1236   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1238     Вызывает OutTriangleIndex.SetAndAdvance(INDEX_NONE)
1239     Вызывает OutBaryCoord.SetAndAdvance(FVector3f::ZeroVector)
1240     Вызывает OutIsValid.SetAndAdvance(false)
```

<a id="sym-369285"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1246 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb(FVectorVMExternalFunctionContext & Context)
```

Границы Ctags · строки 1246–1263

```
1248 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1249 Объявляет — FNDIInputParam<bool> InEnabled(Context);
1250 Объявляет — FNDIInputParam<FVector2f> InMinExtent(Context);
1251 Объявляет — FNDIInputParam<FVector2f> InMaxExtent(Context);
1253 Объявляет — FNDIOutputParam<int32> OutTriangleIndex(Context);
1254 Объявляет — FNDIOutputParam<FVector3f> OutBaryCoord(Context);
1255 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
1257 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1259   Вызывает OutTriangleIndex.SetAndAdvance(INDEX_NONE)
1260   Вызывает OutBaryCoord.SetAndAdvance(FVector3f::ZeroVector)
1261   Вызывает OutIsValid.SetAndAdvance(false)
```

<a id="sym-369286"></a>

## FGetTriCoordSkinnedDataOutputHandler::FGetTriCoordSkinnedDataOutputHandler

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1267 · function

```
FGetTriCoordSkinnedDataOutputHandler::FGetTriCoordSkinnedDataOutputHandler(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1267–1279

```
1268 Инициализирует — : Position(Context) , Velocity(Context) , Normal(Context) , Binormal(Context) , Tangent(Context) , bNeedsPosition(Position.IsValid()) , bNeedsVelocity(Velocity.IsValid()) , bNeedsNorm(Normal.IsValid()) , bNeedsBinorm(Binormal.IsValid()) , bNeedsTangent(Tangent.IsValid())
1278 Пустое тело функции.
```

<a id="sym-369287"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1294 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1294–1350

```
1296 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1297 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstanceData(Context);
1298 Объявляет — FNDIInputParam<int32> TriParam(Context);
1299 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1301 Объявляет — FNDIOutputParam<FVector3f> OutPositionParam(Context);
1302 Объявляет — FNDIOutputParam<FVector3f> OutTangentZParam(Context);
1303 Объявляет — FNDIOutputParam<FVector3f> OutTangentYParam(Context);
1304 Объявляет — FNDIOutputParam<FVector3f> OutTangentXParam(Context);
1306 Объявляет — FSkeletalMeshAccessorHelper Accessor;
1307 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstanceData)
1310 Если (!InstanceData->bAllowCPUMeshDataAccess || !Accessor.IsLODAccessible())
1312   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1314     Вызывает OutPositionParam.SetAndAdvance(FVector3f::ZeroVector)
1315     Вызывает OutTangentZParam.SetAndAdvance(FVector3f::ZAxisVector)
1316     Вызывает OutTangentYParam.SetAndAdvance(FVector3f::YAxisVector)
1317     Вызывает OutTangentXParam.SetAndAdvance(FVector3f::XAxisVector)
1319   Завершает вызов без значения
1323 Объявляет — const FSkeletalMeshLODRenderData* LODData = Accessor.LODData;
1324 Объявляет — const int32 TriMax = (Accessor.IndexBuffer->Num() / 3) - 1;
1325 Объявляет — FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeNone> SkinningHandler;
1327 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1329   Объявляет — const int Triangle = FMath::Clamp(TriParam.GetAndAdvance(), 0, TriMax);
1330   Объявляет — const FVector3f BaryCoord = BaryParam.GetAndAdvance();
1332   Объявляет — int32 Indices[3];
1333   Вызывает SkinningHandler.GetTriangleIndices(Accessor, Triangle, Indices[0], Indices[1], Indices[2])
1335   Объявляет — FVector3f Positions[3];
1336   Вызывает SkinningHandler.GetSkinnedTrianglePositions(Accessor, Indices[0], Indices[1], Indices[2], Positions[0], Positions[1], Positions[2])
1338   Объявляет — FVector3f TangentsX[3];
1339   Объявляет — FVector3f TangentsY[3];
1340   Объявляет — FVector3f TangentsZ[3];
1341   Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Indices[0], TangentsX[0], TangentsY[0], TangentsZ[0])
1342   Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Indices[1], TangentsX[1], TangentsY[1], TangentsZ[1])
1343   Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Indices[2], TangentsX[2], TangentsY[2], TangentsZ[2])
1345   Вызывает OutPositionParam.SetAndAdvance(BarycentricInterpolate(BaryCoord, Positions[0], Positions[1], Positions[2]))
1346   Вызывает OutTangentZParam.SetAndAdvance(BarycentricInterpolate(BaryCoord, TangentsX[0], TangentsX[1], TangentsX[2]))
1347   Вызывает OutTangentYParam.SetAndAdvance(BarycentricInterpolate(BaryCoord, TangentsY[0], TangentsY[1], TangentsY[2]))
1348   Вызывает OutTangentXParam.SetAndAdvance(BarycentricInterpolate(BaryCoord, TangentsZ[0], TangentsZ[1], TangentsZ[2]))
```

<a id="sym-369288"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1352 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1352–1392

```
1354 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1355 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstanceData(Context);
1356 Объявляет — FNDIInputParam<int32> TriParam(Context);
1357 Объявляет — FNDIOutputParam<int32> OutIndex0Param(Context);
1358 Объявляет — FNDIOutputParam<int32> OutIndex1Param(Context);
1359 Объявляет — FNDIOutputParam<int32> OutIndex2Param(Context);
1361 Объявляет — FSkeletalMeshAccessorHelper Accessor;
1362 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstanceData)
1365 Если (!InstanceData->bAllowCPUMeshDataAccess || !Accessor.IsLODAccessible())
1367   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1369     Вызывает OutIndex0Param.SetAndAdvance(0)
1370     Вызывает OutIndex1Param.SetAndAdvance(0)
1371     Вызывает OutIndex2Param.SetAndAdvance(0)
1373   Завершает вызов без значения
1377 Объявляет — const FSkeletalMeshLODRenderData* LODData = Accessor.LODData;
1378 Объявляет — const int32 TriMax = (Accessor.IndexBuffer->Num() / 3) - 1;
1379 Объявляет — FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeNone> SkinningHandler;
1381 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1383   Объявляет — const int Triangle = FMath::Clamp(TriParam.GetAndAdvance(), 0, TriMax);
1385   Объявляет — int32 Indices[3];
1386   Вызывает SkinningHandler.GetTriangleIndices(Accessor, Triangle, Indices[0], Indices[1], Indices[2])
1388   Вызывает OutIndex0Param.SetAndAdvance(Indices[0])
1389   Вызывает OutIndex1Param.SetAndAdvance(Indices[1])
1390   Вызывает OutIndex2Param.SetAndAdvance(Indices[2])
```

<a id="sym-369289"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1395 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1395–1569

```
1397 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1398 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1400 Объявляет — SkinningHandlerType SkinningHandler;
1401 Объявляет — TransformHandlerType TransformHandler;
1402 Объявляет — FNDIInputParam<int32> TriParam(Context);
1403 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1404 Объявляет — VectorVM::FExternalFuncInputHandler<float> InterpParam;
1406 Если (bInterpolated::Value)
1408   Вызывает InterpParam.Init(Context)
1411 Вызывает checkf(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
1412 Вызывает checkf(InstData->bMeshValid, TEXT("Skeletal Mesh Interface has invalid mesh. %s"), *GetPathName())
1416 Объявляет — const FMatrix44f Transform(InstData->Transform);
1417 Объявляет — const FMatrix44f PrevTransform(InstData->PrevTransform);
1419 Объявляет — FGetTriCoordSkinnedDataOutputHandler Output(Context);
1421 Объявляет — FSkeletalMeshAccessorHelper Accessor;
1422 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
1424 Объявляет — const bool bNeedsCurr = bInterpolated::Value || Output.bNeedsPosition || Output.bNeedsVelocity || Output.bNeedsNorm || Output.bNeedsBinorm || Output.bNeedsTangent;
1425 Объявляет — const bool bNeedsPrev = bInterpolated::Value || Output.bNeedsVelocity;
1426 Объявляет — const bool bNeedsTangentBasis = Output.bNeedsNorm || Output.bNeedsBinorm || Output.bNeedsTangent;
1428 Объявляет — const float InvDt = 1.0f / InstData->DeltaSeconds;
1431 Если ( !Accessor.IsLODAccessible() )
1433   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1435     Объявляет — const float Interp = bInterpolated::Value ? InterpParam.GetAndAdvance() : 1.0f;
1436     Объявляет — FVector3f PrevPosition = FVector3f::ZeroVector;
1437     Если (bNeedsPrev)
1439       Вызывает TransformHandler.TransformPosition(PrevPosition, PrevTransform)
1441     Объявляет — FVector3f CurrPosition = FVector3f::ZeroVector;
1442     Если (Output.bNeedsPosition || Output.bNeedsVelocity)
1444       Вызывает TransformHandler.TransformPosition(CurrPosition, Transform)
1446     Объявляет — const FVector3f LerpPosition = bInterpolated::Value ? FMath::Lerp(PrevPosition, CurrPosition, Interp) : CurrPosition;
1448     Вызывает Output.Position.SetAndAdvance(LerpPosition)
1449     Вызывает Output.Velocity.SetAndAdvance((LerpPosition - PrevPosition) * InvDt)
1450     Вызывает Output.Normal.SetAndAdvance(FVector3f::ZAxisVector)
1451     Вызывает Output.Binormal.SetAndAdvance(FVector3f::YAxisVector)
1452     Вызывает Output.Tangent.SetAndAdvance(FVector3f::XAxisVector)
1455   Завершает вызов без значения
1458 Объявляет — const FSkeletalMeshLODRenderData* LODData = Accessor.LODData;
1459 Объявляет — const int32 TriMax = (Accessor.IndexBuffer->Num() / 3) - 1;
1461 Объявляет — FVector3f Pos0 = FVector3f::ZeroVector;
1461 Объявляет — FVector3f Pos1 = FVector3f::ZeroVector;
1461 Объявляет — FVector3f Pos2 = FVector3f::ZeroVector;
1462 Объявляет — FVector3f Prev0;
1462 Объявляет — FVector3f Prev1;
1462 Объявляет — FVector3f Prev2;
1463 Объявляет — int32 Idx0;
1463 Объявляет — int32 Idx1;
1463 Объявляет — int32 Idx2;
1464 Объявляет — FVector3f Pos;
1465 Объявляет — FVector3f Prev;
1466 Объявляет — FVector3f Velocity;
1468 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1470   Объявляет — FMeshTriCoordinate MeshTriCoord(TriParam.GetAndAdvance(), BaryParam.GetAndAdvance());
1472   Объявляет — float Interp = 1.0f;
1473   Если (bInterpolated::Value)
1475     Записывает в Interp значение InterpParam.GetAndAdvance()
1478   Если (MeshTriCoord.Tri < 0 || MeshTriCoord.Tri > TriMax)
1480     Записывает в MeshTriCoord значение FMeshTriCoordinate(0, FVector3f(1.0f, 0.0f, 0.0f))
1483   Вызывает SkinningHandler.GetTriangleIndices(Accessor, MeshTriCoord.Tri, Idx0, Idx1, Idx2)
1485   Если (bNeedsCurr)
1487     Вызывает SkinningHandler.GetSkinnedTrianglePositions(Accessor, Idx0, Idx1, Idx2, Pos0, Pos1, Pos2)
1490   Если (bNeedsPrev)
1492     Вызывает SkinningHandler.GetSkinnedTrianglePreviousPositions(Accessor, Idx0, Idx1, Idx2, Prev0, Prev1, Prev2)
1493     Записывает в Prev значение BarycentricInterpolate(MeshTriCoord.BaryCoord, Prev0, Prev1, Prev2)
1494     Вызывает TransformHandler.TransformPosition(Prev, PrevTransform)
1497   Если (Output.bNeedsPosition || Output.bNeedsVelocity)
1499     Записывает в Pos значение BarycentricInterpolate(MeshTriCoord.BaryCoord, Pos0, Pos1, Pos2)
1500     Вызывает TransformHandler.TransformPosition(Pos, Transform)
1502     Если (bInterpolated::Value)
1504       Записывает в Pos значение FMath::Lerp(Prev, Pos, Interp)
1507     Вызывает Output.Position.SetAndAdvance(Pos)
1510   Если (Output.bNeedsVelocity)
1512     Записывает в Velocity значение (Pos - Prev) * InvDt
1515     Вызывает Output.Velocity.SetAndAdvance(Velocity)
1519   Если (bNeedsTangentBasis)
1521     Объявляет — FVector3f VertexTangentX[3];
1522     Объявляет — FVector3f VertexTangentY[3];
1523     Объявляет — FVector3f VertexTangentZ[3];
1524     Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Idx0, VertexTangentX[0], VertexTangentY[0], VertexTangentZ[0])
1525     Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Idx1, VertexTangentX[1], VertexTangentY[1], VertexTangentZ[1])
1526     Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Idx2, VertexTangentX[2], VertexTangentY[2], VertexTangentZ[2])
1528     Объявляет — FVector3f TangentX = BarycentricInterpolate(MeshTriCoord.BaryCoord, VertexTangentX[0], VertexTangentX[1], VertexTangentX[2]);
1529     Объявляет — FVector3f TangentY = BarycentricInterpolate(MeshTriCoord.BaryCoord, VertexTangentY[0], VertexTangentY[1], VertexTangentY[2]);
1530     Объявляет — FVector3f TangentZ = BarycentricInterpolate(MeshTriCoord.BaryCoord, VertexTangentZ[0], VertexTangentZ[1], VertexTangentZ[2]);
1532     Если (bInterpolated::Value)
1534       Объявляет — FVector3f PrevVertexTangentX[3];
1535       Объявляет — FVector3f PrevVertexTangentY[3];
1536       Объявляет — FVector3f PrevVertexTangentZ[3];
1537       Вызывает SkinningHandler.GetSkinnedPreviousTangentBasis(Accessor, Idx0, PrevVertexTangentX[0], PrevVertexTangentY[0], PrevVertexTangentZ[0])
1538       Вызывает SkinningHandler.GetSkinnedPreviousTangentBasis(Accessor, Idx1, PrevVertexTangentX[1], PrevVertexTangentY[1], PrevVertexTangentZ[1])
1539       Вызывает SkinningHandler.GetSkinnedPreviousTangentBasis(Accessor, Idx2, PrevVertexTangentX[2], PrevVertexTangentY[2], PrevVertexTangentZ[2])
1541       Объявляет — FVector3f PrevTangentX = BarycentricInterpolate(MeshTriCoord.BaryCoord, PrevVertexTangentX[0], PrevVertexTangentX[1], PrevVertexTangentX[2]);
1542       Объявляет — FVector3f PrevTangentY = BarycentricInterpolate(MeshTriCoord.BaryCoord, PrevVertexTangentY[0], PrevVertexTangentY[1], PrevVertexTangentY[2]);
1543       Объявляет — FVector3f PrevTangentZ = BarycentricInterpolate(MeshTriCoord.BaryCoord, PrevVertexTangentZ[0], PrevVertexTangentZ[1], PrevVertexTangentZ[2]);
1545       Записывает в TangentX значение FMath::Lerp(PrevTangentX, TangentX, Interp)
1546       Записывает в TangentY значение FMath::Lerp(PrevTangentY, TangentY, Interp)
1547       Записывает в TangentZ значение FMath::Lerp(PrevTangentZ, TangentZ, Interp)
1550     Если (Output.bNeedsNorm)
1552       Вызывает TransformHandler.TransformUnitVector(TangentZ, Transform)
1553       Вызывает Output.Normal.SetAndAdvance(TangentZ.GetSafeNormal())
1556     Если (Output.bNeedsBinorm)
1558       Вызывает TransformHandler.TransformUnitVector(TangentY, Transform)
1559       Вызывает Output.Binormal.SetAndAdvance(TangentY.GetSafeNormal())
1562     Если (Output.bNeedsTangent)
1564       Вызывает TransformHandler.TransformUnitVector(TangentX, Transform)
1565       Вызывает Output.Tangent.SetAndAdvance(TangentX.GetSafeNormal())
```

<a id="sym-369290"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedDataFallback

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1573 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedDataFallback(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1573–1648

```
1575 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1576 Объявляет — TransformHandlerType TransformHandler;
1578 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1579 Объявляет — FNDIInputParam<int32> TriParam(Context);
1580 Объявляет — FNDIInputParam<FVector3f> BaryParam(Context);
1581 Объявляет — VectorVM::FExternalFuncInputHandler<float> InterpParam;
1583 Если (bInterpolated::Value)
1585   Вызывает InterpParam.Init(Context)
1588 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
1592 Объявляет — const FMatrix& Transform = InstData->Transform;
1593 Объявляет — const FMatrix& PrevTransform = InstData->PrevTransform;
1595 Объявляет — FGetTriCoordSkinnedDataOutputHandler Output(Context);
1596 Объявляет — bool bNeedsPrev = bInterpolated::Value || Output.bNeedsVelocity;
1598 Объявляет — const float InvDt = 1.0f / InstData->DeltaSeconds;
1600 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1602   Объявляет — float Interp = 1.0f;
1603   Если (bInterpolated::Value)
1605     Записывает в Interp значение InterpParam.GetAndAdvance()
1608   Объявляет — FVector3f Prev(0.0f);
1609   Объявляет — FVector3f Pos(0.0f);
1610   Если (bNeedsPrev)
1612     Вызывает TransformHandler.TransformPosition(Prev, FMatrix44f(PrevTransform))
1615   Если (Output.bNeedsPosition || Output.bNeedsVelocity)
1617     Вызывает TransformHandler.TransformPosition(Pos, FMatrix44f(Transform))
1619     Если (bInterpolated::Value)
1621       Записывает в Pos значение FMath::Lerp(Prev, Pos, Interp)
1624     Вызывает Output.Position.SetAndAdvance(Pos)
1627   Если (Output.bNeedsVelocity)
1629     Объявляет — FVector3f Velocity = (Pos - Prev) * InvDt;
1630     Вызывает Output.Velocity.SetAndAdvance(Velocity)
1633   Если (Output.bNeedsNorm)
1635     Вызывает Output.Normal.SetAndAdvance(FVector3f(0.0f, 0.0f, 1.0f))
1638   Если (Output.bNeedsBinorm)
1640     Вызывает Output.Binormal.SetAndAdvance(FVector3f(0.0f, 1.0f, 0.0f))
1643   Если (Output.bNeedsTangent)
1645     Вызывает Output.Tangent.SetAndAdvance(FVector3f(1.0f, 0.0f, 0.0f))
```

<a id="sym-369291"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1651 · function

```
void UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1651–1800

```
1653 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Sample)
1655 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
1656 Объявляет — FNDIInputParam<int32> TriangleParam(Context);
1657 Объявляет — FNDIInputParam<float> InterpParam;
1658 Если (bInterpolated::Value)
1660   Вызывает InterpParam.Init(Context)
1663 Операция — struct FVertexOutput { explicit FVertexOutput(FVectorVMExternalFunctionContext& Context) : OutPosition(Context) , OutVelocity(Context) , OutNormal(Context) , OutBinormal(Context) , OutTangent(Context) { } bool WritesPosition() const { return OutPosition.IsValid(); } bool WritesVelocity() const { return OutVelocity.IsValid(); } bool WritesTangents() const { return OutNormal.IsValid() || OutBinormal.IsValid() || OutTangent.IsValid(); } FNDIOutputParam<FVector3f> OutPosition; FNDIOutputParam<FVector3f> OutVelocity; FNDIOutputParam<FVector3f> OutNormal; FNDIOutputParam<FVector3f> OutBinormal; FNDIOutputParam<FVector3f> OutTangent; }
1684 Объявляет — FVertexOutput VertexOutput[] = {FVertexOutput(Context), FVertexOutput(Context), FVertexOutput(Context)};
1686 Объявляет — const bool bWritesCurrPos = VertexOutput[0].WritesPosition() || VertexOutput[1].WritesPosition() || VertexOutput[2].WritesPosition();
1687 Объявляет — const bool bWritesVelocity = VertexOutput[0].WritesVelocity() || VertexOutput[1].WritesVelocity() || VertexOutput[2].WritesVelocity();
1688 Объявляет — const bool bWritesTangentBasis = VertexOutput[0].WritesTangents() || VertexOutput[1].WritesTangents() || VertexOutput[2].WritesTangents();
1689 Объявляет — const bool bNeedsPrevPos = bInterpolated::Value || bWritesVelocity;
1690 Объявляет — const float InvDt = InstData->DeltaSeconds > 0.0f ? 1.0f / InstData->DeltaSeconds : 0.0f;
1692 Объявляет — SkinningHandlerType SkinningHandler;
1693 Объявляет — TransformHandlerType TransformHandler;
1694 Объявляет — const FMatrix44f Transform(InstData->Transform);
1695 Объявляет — const FMatrix44f PrevTransform(InstData->PrevTransform);
1697 Объявляет — FSkeletalMeshAccessorHelper Accessor;
1698 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
1701 Если (!Accessor.IsLODAccessible())
1703   Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
1705     Объявляет — const int32 Triangle = TriangleParam.GetAndAdvance();
1706     Объявляет — const float Interp = bInterpolated::Value ? InterpParam.GetAndAdvance() : 1.0f;
1708     Цикл — for (int32 Vertex=0; Vertex < 3; ++Vertex)
1710       Объявляет — FVector3f CurrPosition = FVector3f::ZeroVector;
1711       Если (bWritesCurrPos || bWritesVelocity)
1713         Вызывает TransformHandler.TransformPosition(CurrPosition, Transform)
1716       Объявляет — FVector3f PrevPosition = FVector3f::ZeroVector;
1717       Если (bNeedsPrevPos)
1719         Вызывает TransformHandler.TransformPosition(PrevPosition, PrevTransform)
1722       Если (bWritesCurrPos)
1724         Если (bInterpolated::Value)
1726           Вызывает VertexOutput[Vertex].OutPosition.SetAndAdvance(FMath::Lerp(PrevPosition, CurrPosition, Interp))
1728         Иначе
1730           Вызывает VertexOutput[Vertex].OutPosition.SetAndAdvance(CurrPosition)
1733       Если (bWritesVelocity)
1735         Вызывает VertexOutput[Vertex].OutVelocity.SetAndAdvance((CurrPosition - PrevPosition)* InvDt)
1737       Если (bWritesTangentBasis)
1739         Вызывает VertexOutput[Vertex].OutNormal.SetAndAdvance(FVector3f::ZAxisVector)
1740         Вызывает VertexOutput[Vertex].OutBinormal.SetAndAdvance(FVector3f::YAxisVector)
1741         Вызывает VertexOutput[Vertex].OutTangent.SetAndAdvance(FVector3f::XAxisVector)
1745   Завершает вызов без значения
1749 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
1751   Объявляет — const int32 Triangle = TriangleParam.GetAndAdvance();
1752   Объявляет — const float Interp = bInterpolated::Value ? InterpParam.GetAndAdvance() : 1.0f;
1754   Объявляет — int32 Indices[3];
1755   Вызывает SkinningHandler.GetTriangleIndices(Accessor, Triangle, Indices[0], Indices[1], Indices[2])
1757   Цикл — for (int32 Index=0; Index < 3; ++Index)
1759     Объявляет — const int32 Vertex = Indices[Index];
1761     Объявляет — FVector3f CurrPosition = FVector3f::ZeroVector;
1762     Если (bWritesCurrPos || bWritesVelocity)
1764       Записывает в CurrPosition значение SkinningHandler.GetSkinnedVertexPosition(Accessor, Vertex)
1765       Вызывает TransformHandler.TransformPosition(CurrPosition, Transform)
1768     Объявляет — FVector3f PrevPosition = FVector3f::ZeroVector;
1769     Если (bNeedsPrevPos)
1771       Записывает в PrevPosition значение SkinningHandler.GetSkinnedVertexPreviousPosition(Accessor, Vertex)
1772       Вызывает TransformHandler.TransformPosition(PrevPosition, PrevTransform)
1775     Если (bWritesCurrPos)
1777       Объявляет — const FVector3f InterpPosition = bInterpolated::Value ? FMath::Lerp(PrevPosition, CurrPosition, Interp) : CurrPosition;
1778       Вызывает VertexOutput[Index].OutPosition.SetAndAdvance(InterpPosition)
1780     Если (bWritesVelocity)
1782       Вызывает VertexOutput[Index].OutVelocity.SetAndAdvance((CurrPosition - PrevPosition)* InvDt)
1784     Если (bWritesTangentBasis)
1786       Объявляет — FVector3f TangentX = FVector3f::ZeroVector;
1787       Объявляет — FVector3f TangentY = FVector3f::ZeroVector;
1788       Объявляет — FVector3f TangentZ = FVector3f::ZeroVector;
1789       Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Vertex, TangentX, TangentY, TangentZ)
1791       Вызывает TransformHandler.TransformUnitVector(TangentX, Transform)
1792       Вызывает TransformHandler.TransformUnitVector(TangentY, Transform)
1793       Вызывает TransformHandler.TransformUnitVector(TangentZ, Transform)
1794       Вызывает VertexOutput[Index].OutNormal.SetAndAdvance(TangentX)
1795       Вызывает VertexOutput[Index].OutBinormal.SetAndAdvance(TangentY)
1796       Вызывает VertexOutput[Index].OutTangent.SetAndAdvance(TangentZ)
```

<a id="sym-369292"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::FVertexOutput

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1665 · function

```
UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::FVertexOutput(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1665–1672

```
1666 Инициализирует — : OutPosition(Context) , OutVelocity(Context) , OutNormal(Context) , OutBinormal(Context) , OutTangent(Context)
1671 Пустое тело функции.
```

<a id="sym-369293"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesPosition

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1674 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesPosition() const
```

Возвращает результат OutPosition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1674

```
1674 Возвращает OutPosition.IsValid()
```

<a id="sym-369294"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesVelocity

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1675 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesVelocity() const
```

Возвращает результат OutVelocity.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1675–1675

```
1675 Возвращает OutVelocity.IsValid()
```

<a id="sym-369295"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesTangents

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_TriangleSampling.cpp, строка 1676 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData::FVertexOutput::WritesTangents() const
```

AST · строки 1676–1676

```
1676 Возвращает OutNormal.IsValid() || OutBinormal.IsValid() || OutTangent.IsValid()
```

<a id="sym-369296"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 15 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetVertexData)
```

[Одноимённые определения макроса](macros.md#macro-430)

Комментарий исходника

```
Final binders for all static mesh interface functions.
```

<a id="sym-369297"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 16 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetVertexSkinnedData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369298"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 17 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetVertexColor)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-369299"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 18 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetVertexColorFallback)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-369300"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 19 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetVertexUV)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369301"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 21 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,IsValidFilteredVertex)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369302"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 22 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,RandomFilteredVertex)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369303"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 23 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetFilteredVertexCount)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369304"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 24 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh,GetFilteredVertexAt)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-369305"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 44 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 44–219

```
47 Объявляет — FNiagaraFunctionSignature Sig;
48 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetVertexDataName
49 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
50 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
51 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
52 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
53 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
54 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
55 Записывает в Sig.bMemberFunction значение true
56 Записывает в Sig.bRequiresContext значение false
57 Записывает в Sig.Description значение LOCTEXT("GetVertexDataDesc", "Returns bind pose for the vertex")
58 Вызывает OutFunctions.Add(Sig)
61 Объявляет — FNiagaraFunctionSignature Sig;
62 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataName
63 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
64 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
65 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
66 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
67 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
68 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
69 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
70 Записывает в Sig.bMemberFunction значение true
71 Записывает в Sig.bRequiresContext значение false
72 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataDesc", "Returns skinning dependant data for the pased vertex in local space. All outputs are optional and you will incur zero to minimal cost if they are not connected.")
73 Вызывает OutFunctions.Add(Sig)
77 Объявляет — FNiagaraFunctionSignature Sig;
78 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataWSName
79 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
80 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
81 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
82 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
83 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
84 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
85 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
86 Записывает в Sig.bMemberFunction значение true
87 Записывает в Sig.bRequiresContext значение false
88 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataWSDesc", "Returns skinning dependant data for the pased vertex in world space. All outputs are optional and you will incur zero to minimal cost if they are not connected.")
89 Вызывает OutFunctions.Add(Sig)
93 Объявляет — FNiagaraFunctionSignature Sig;
94 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataInterpolatedName
95 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
96 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
97 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interp")))
98 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
99 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
100 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
101 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
102 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
103 Записывает в Sig.bMemberFunction значение true
104 Записывает в Sig.bRequiresContext значение false
105 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataDesc", "Returns skinning dependant data for the pased vertex in local space. All outputs are optional and you will incur zero to minimal cost if they are not connected.")
106 Вызывает OutFunctions.Add(Sig)
110 Объявляет — FNiagaraFunctionSignature Sig;
111 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataInterpolatedWSName
112 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
113 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
114 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Interp")))
115 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position")))
116 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
117 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
118 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Binormal")))
119 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Tangent")))
120 Записывает в Sig.bMemberFunction значение true
121 Записывает в Sig.bRequiresContext значение false
122 Записывает в Sig.Description значение LOCTEXT("GetSkinnedDataWSDesc", "Returns skinning dependant data for the pased vertex in world space. All outputs are optional and you will incur zero to minimal cost if they are not connected.")
123 Вызывает OutFunctions.Add(Sig)
127 Объявляет — FNiagaraFunctionSignature Sig;
128 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetVertexColorName
129 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
130 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
131 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetColorDef(), TEXT("Color")))
132 Записывает в Sig.bMemberFunction значение true
133 Записывает в Sig.bRequiresContext значение false
134 Вызывает OutFunctions.Add(Sig)
138 Объявляет — FNiagaraFunctionSignature Sig;
139 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetVertexUVName
140 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
141 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
142 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("UV Set")))
144 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec2Def(), TEXT("UV")))
145 Записывает в Sig.bMemberFunction значение true
146 Записывает в Sig.bRequiresContext значение false
147 Вызывает OutFunctions.Add(Sig)
151 Объявляет — FNiagaraFunctionSignature Sig;
152 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::IsValidVertexName
153 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
154 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
155 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
156 Записывает в Sig.bMemberFunction значение true
157 Записывает в Sig.bRequiresContext значение false
158 Вызывает OutFunctions.Add(Sig)
161 Объявляет — FNiagaraFunctionSignature Sig;
162 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomVertexName
163 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
164 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
165 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
166 Записывает в Sig.bMemberFunction значение true
167 Записывает в Sig.bRequiresContext значение false
168 Вызывает OutFunctions.Add(Sig)
171 Объявляет — FNiagaraFunctionSignature Sig;
172 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetVertexCountName
173 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
174 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
175 Записывает в Sig.bMemberFunction значение true
176 Записывает в Sig.bRequiresContext значение false
177 Вызывает OutFunctions.Add(Sig)
181 Объявляет — FNiagaraFunctionSignature Sig;
182 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::IsValidFilteredVertexName
183 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
184 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
185 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid")))
186 Записывает в Sig.bMemberFunction значение true
187 Записывает в Sig.bRequiresContext значение false
188 Вызывает OutFunctions.Add(Sig)
191 Объявляет — FNiagaraFunctionSignature Sig;
192 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::RandomFilteredVertexName
193 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
194 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo")))
195 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
196 Записывает в Sig.bMemberFunction значение true
197 Записывает в Sig.bRequiresContext значение false
198 Вызывает OutFunctions.Add(Sig)
201 Объявляет — FNiagaraFunctionSignature Sig;
202 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredVertexCountName
203 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
204 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
205 Записывает в Sig.bMemberFunction значение true
206 Записывает в Sig.bRequiresContext значение false
207 Вызывает OutFunctions.Add(Sig)
210 Объявляет — FNiagaraFunctionSignature Sig;
211 Записывает в Sig.Name значение FSkeletalMeshInterfaceHelper::GetFilteredVertexAtName
212 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("SkeletalMesh")))
213 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Filtered Index")))
214 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Vertex")))
215 Записывает в Sig.bMemberFunction значение true
216 Записывает в Sig.bRequiresContext значение false
217 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-369306"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindVertexSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 222 · function

```
void UNiagaraDataInterfaceSkeletalMesh::BindVertexSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 222–307

```
224 Операция — using TInterpOff = TIntegralConstant<bool, false>;
225 Операция — using TInterpOn = TIntegralConstant<bool, true>;
228 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetVertexDataName)
230   Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 12)
231   Вызывает TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexData)>::Bind(this, BindingInfo, InstanceData, OutFunc)
233 Иначе
233   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataName)
235     Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 15)
236     Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TNDIExplicitBinder<TInterpOff, TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexSkinnedData)>>>>::BindCheckCPUAccess(this, BindingInfo, InstanceData, OutFunc)
238   Иначе
238     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataWSName)
240       Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 15)
241       Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TNDIExplicitBinder<TInterpOff, TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexSkinnedData)>>>>::BindCheckCPUAccess(this, BindingInfo, InstanceData, OutFunc)
243     Иначе
243       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataInterpolatedName)
245         Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 15)
246         Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandlerNoop, TNDIExplicitBinder<TInterpOn, TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexSkinnedData)>>>>::BindCheckCPUAccess(this, BindingInfo, InstanceData, OutFunc)
248       Иначе
248         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetSkinnedVertexDataInterpolatedWSName)
250           Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 15)
251           Вызывает TSkinningModeBinder<TNDIExplicitBinder<FNDITransformHandler, TNDIExplicitBinder<TInterpOn, TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexSkinnedData)>>>>::BindCheckCPUAccess(this, BindingInfo, InstanceData, OutFunc)
253         Иначе
253           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetVertexColorName)
255             Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 4)
256             Если (InstanceData->HasColorData())
258               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexColor)::Bind(this, OutFunc)
258               Операция — ;
260             Иначе
262               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexColorFallback)::Bind(this, OutFunc)
262               Операция — ;
265           Иначе
265             Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetVertexUVName)
267               Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 2)
268               Вызывает TVertexAccessorBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetVertexUV)>::Bind(this, BindingInfo, InstanceData, OutFunc)
271             Иначе
271               Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::IsValidVertexName)
273                 Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
274                 Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::IsValidVertex)
276               Иначе
276                 Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomVertexName)
278                   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
279                   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::RandomVertex)
281                 Иначе
281                   Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetVertexCountName)
283                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
284                     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceSkeletalMesh::GetVertexCount)
287                   Иначе
287                     Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::IsValidFilteredVertexName)
289                       Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
290                       Вызывает TFilterModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, IsValidFilteredVertex)>::Bind(this, BindingInfo, InstanceData, OutFunc)
292                     Иначе
292                       Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::RandomFilteredVertexName)
294                         Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
295                         Вызывает TFilterModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, RandomFilteredVertex)>::Bind(this, BindingInfo, InstanceData, OutFunc)
297                       Иначе
297                         Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredVertexCountName)
299                           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
300                           Вызывает TFilterModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredVertexCount)>::Bind(this, BindingInfo, InstanceData, OutFunc)
302                         Иначе
302                           Если (BindingInfo.Name == FSkeletalMeshInterfaceHelper::GetFilteredVertexAtName)
304                             Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
305                             Вызывает TFilterModeBinder<NDI_FUNC_BINDER(UNiagaraDataInterfaceSkeletalMesh, GetFilteredVertexAt)>::Bind(this, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-369307"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidVertex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 311 · function

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidVertex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 311–328

```
313 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
315 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
316 Объявляет — FNDIInputParam<int32> VertexParam(Context);
317 Объявляет — FNDIOutputParam<FNiagaraBool> OutValid(Context);
319 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
320 Вызывает MeshAccessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
322 Объявляет — const int32 MaxVertex = MeshAccessor.IsLODAccessible() ? MeshAccessor.LODData->GetNumVertices() : 0;
323 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
325   Объявляет — const int32 VertexIndex = VertexParam.GetAndAdvance();
326   Вызывает OutValid.SetAndAdvance(VertexIndex < MaxVertex)
```

<a id="sym-369308"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomVertex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 330 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomVertex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 330–357

```
332 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
334 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
335 Объявляет — FNDIRandomHelper RandHelper(Context);
336 Объявляет — FNDIOutputParam<int32> OutVertex(Context);
338 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
339 Вызывает MeshAccessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
341 Объявляет — const int32 MaxVertex = MeshAccessor.IsLODAccessible() ? MeshAccessor.LODData->GetNumVertices() - 1 : -1;
342 Если (MaxVertex >= 0)
344   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
346     Вызывает RandHelper.GetAndAdvance()
347     Вызывает OutVertex.SetAndAdvance(RandHelper.RandRange(i, 0, MaxVertex))
350 Иначе
352   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
354     Вызывает OutVertex.SetAndAdvance(-1)
```

<a id="sym-369309"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 359 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 359–374

```
361 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
363 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
364 Объявляет — FNDIOutputParam<int32> OutVertexCount(Context);
366 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
367 Вызывает MeshAccessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
369 Объявляет — const int32 MaxVertex = MeshAccessor.IsLODAccessible() ? MeshAccessor.LODData->GetNumVertices() : 0;
370 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
372   Вызывает OutVertexCount.SetAndAdvance(MaxVertex)
```

<a id="sym-369310"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 378 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex(FNDIRandomHelper & RandHelper,int32 Instance,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

AST · строки 378–382

```
380 Вызывает checkf(false, TEXT("Invalid template call for RandomVertIndex. Bug in Filter binding or Area Weighting binding. Contact code team."))
381 Возвращает 0
```

<a id="sym-369311"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 385 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex(FNDIRandomHelper & RandHelper,int32 Instance,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 385–389

```
388 Возвращает RandHelper.RandRange(Instance, 0, Accessor.LODData->GetNumVertices() - 1)
```

<a id="sym-369312"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 392 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex(FNDIRandomHelper & RandHelper,int32 Instance,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 392–397

```
395 Объявляет — int32 Idx = RandHelper.RandRange(Instance, 0, Accessor.SamplingRegionBuiltData->Vertices.Num() - 1);
396 Возвращает Accessor.SamplingRegionBuiltData->Vertices[Idx]
```

<a id="sym-369313"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 400 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex(FNDIRandomHelper & RandHelper,int32 Instance,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 400–412

```
403 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
404 Вызывает check(SkelMesh)
406 Объявляет — int32 RegionIdx = RandHelper.RandRange(Instance, 0, InstData->SamplingRegionIndices.Num() - 1);
407 Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
408 Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
409 Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
410 Объявляет — int32 Idx = RandHelper.RandRange(Instance, 0, RegionBuiltData.Vertices.Num() - 1);
411 Возвращает RegionBuiltData.Vertices[Idx]
```

<a id="sym-369314"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 415 · function

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 415–443

```
417 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
419 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
420 Объявляет — FNDIRandomHelper RandHelper(Context);
421 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
423 Объявляет — FNDIOutputParam<int32> OutVert(Context);
425 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
426 Вызывает MeshAccessor.Init<FilterMode, TIntegralConstant<ENDISkelMesh_AreaWeightingMode, ENDISkelMesh_AreaWeightingMode::None>>(InstData)
428 Если (MeshAccessor.IsLODAccessible())
430   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
432     Вызывает RandHelper.GetAndAdvance()
433     Вызывает OutVert.SetAndAdvance(RandomFilteredVertIndex<FilterMode>(RandHelper, i, MeshAccessor, InstData))
436 Иначе
438   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
440     Вызывает OutVert.SetAndAdvance(-1)
```

<a id="sym-369315"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidFilteredVertex

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 446 · function

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidFilteredVertex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 446–467

```
448 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
450 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
451 Объявляет — FNDIInputParam<int32> VertexParam(Context);
453 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
455 Объявляет — FNDIOutputParam<FNiagaraBool> OutValid(Context);
457 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
458 Вызывает MeshAccessor.Init<FilterMode, TNDISkelMesh_AreaWeightingOff>(InstData)
460 Объявляет — const int32 MaxVertex = MeshAccessor.IsLODAccessible() ? MeshAccessor.LODData->GetNumVertices() : 0;
462 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
464   Объявляет — const int32 RequestedIndex = VertexParam.GetAndAdvance();
465   Вызывает OutValid.SetAndAdvance(RequestedIndex < MaxVertex)
```

<a id="sym-369316"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 472 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

AST · строки 472–476

```
474 Вызывает checkf(false, TEXT("Invalid template call for GetFilteredVertexCount. Bug in Filter binding or Area Weighting binding. Contact code team."))
475 Возвращает 0
```

<a id="sym-369317"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 479 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 479–483

```
482 Возвращает Accessor.LODData->GetNumVertices()
482 Операция — ;
```

<a id="sym-369318"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 486 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Возвращает результат Accessor.SamplingRegionBuiltData->Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 486–490

```
489 Возвращает Accessor.SamplingRegionBuiltData->Vertices.Num()
```

<a id="sym-369319"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 493 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Границы Ctags · строки 493–508

```
496 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
497 Вызывает check(SkelMesh)
499 Объявляет — int32 NumVerts = 0;
500 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
502   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
503   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
504   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
505   Обновляет NumVerts операцией += с RegionBuiltData.Vertices.Num()
507 Возвращает NumVerts
```

<a id="sym-369320"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 511 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 511–527

```
513 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
514 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
515 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
517 Объявляет — FNDIOutputParam<int32> OutVert(Context);
519 Объявляет — FSkeletalMeshAccessorHelper MeshAccessor;
520 Вызывает MeshAccessor.Init<FilterMode, TNDISkelMesh_AreaWeightingOff>(InstData)
522 Объявляет — const int32 Count = MeshAccessor.IsLODAccessible() ? GetFilteredVertexCount<FilterMode>(MeshAccessor, InstData) : 0;
523 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
525   Вызывает OutVert.SetAndAdvance(Count)
```

<a id="sym-369321"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 532 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

AST · строки 532–536

```
534 Вызывает checkf(false, TEXT("Invalid template call for GetFilteredVertexAt. Bug in Filter binding. Contact code team."))
535 Возвращает 0
```

<a id="sym-369322"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 539 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 539–543

```
542 Возвращает FilteredIndex
```

<a id="sym-369323"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 546 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 546–552

```
549 Объявляет — int32 MaxIdx = Accessor.SamplingRegionBuiltData->Vertices.Num() - 1;
550 Записывает в FilteredIndex значение FMath::Min(FilteredIndex, MaxIdx)
551 Возвращает Accessor.SamplingRegionBuiltData->Vertices[FilteredIndex]
```

<a id="sym-369324"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 555 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIndex)
```

Границы Ctags · строки 555–574

```
558 Объявляет — USkeletalMesh* SkelMesh = Accessor.Mesh;
559 Вызывает check(SkelMesh)
561 Цикл — for (int32 RegionIdx = 0; RegionIdx < InstData->SamplingRegionIndices.Num(); RegionIdx++)
563   Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkelMesh->GetSamplingInfo();
564   Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(InstData->SamplingRegionIndices[RegionIdx]);
565   Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(InstData->SamplingRegionIndices[RegionIdx]);
566   Если (FilteredIndex < RegionBuiltData.Vertices.Num())
568     Возвращает RegionBuiltData.Vertices[FilteredIndex]
571   Обновляет FilteredIndex операцией -= с RegionBuiltData.Vertices.Num()
573 Возвращает 0
```

<a id="sym-369325"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 577 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FVectorVMExternalFunctionContext & Context)
```

AST · строки 577–606

```
579 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
581 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
582 Объявляет — FNDIInputParam<int32> FilteredVertexParam(Context);
583 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
585 Объявляет — FNDIOutputParam<int32> OutVert(Context);
587 Объявляет — FSkeletalMeshAccessorHelper Accessor;
588 Вызывает Accessor.Init<FilterMode, TNDISkelMesh_AreaWeightingOff>(InstData)
590 Если (Accessor.IsLODAccessible())
592   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
594     Объявляет — const int32 FilteredVert = FilteredVertexParam.GetAndAdvance();
595     Объявляет — const int32 RealIdx = GetFilteredVertexAt<FilterMode>(Accessor, InstData, FilteredVert);
596     Вызывает OutVert.SetAndAdvance(RealIdx)
599 Иначе
601   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
603     Вызывает OutVert.SetAndAdvance(-1)
```

<a id="sym-369326"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexColor

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 610 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexColor(FVectorVMExternalFunctionContext & Context)
```

AST · строки 610–645

```
612 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
613 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
614 Объявляет — FNDIInputParam<int32> VertParam(Context);
616 Объявляет — FNDIOutputParam<FLinearColor> OutColor(Context);
618 Если ( const FSkeletalMeshLODRenderData* LODData = InstData->CachedLODData )
620   Объявляет — const FColorVertexBuffer& Colors = LODData->StaticVertexBuffers.ColorVertexBuffer;
621   Вызывает checkfSlow(Colors.GetNumVertices() != 0, TEXT("Trying to access vertex colors from mesh without any."))
623   Объявляет — const FMultiSizeIndexContainer& Indices = LODData->MultiSizeIndexContainer;
624   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = Indices.GetIndexBuffer();
625   Объявляет — const int32 VertMax = LODData->GetNumVertices() - 1;
626   Если ( VertMax >= 0 )
628     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
630       Объявляет — int32 Vertex = VertParam.GetAndAdvance();
631       Записывает в Vertex значение FMath::Clamp(VertMax, 0, Vertex)
633       Вызывает OutColor.SetAndAdvance(Colors.VertexColor(Vertex).ReinterpretAsLinear())
636     Завершает вызов без значения
641 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
643   Вызывает OutColor.SetAndAdvance(FLinearColor::White)
```

<a id="sym-369327"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexColorFallback

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 647 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexColorFallback(FVectorVMExternalFunctionContext & Context)
```

AST · строки 647–658

```
649 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
650 Объявляет — FNDIInputParam<int32> VertParam(Context);
652 Объявляет — FNDIOutputParam<FLinearColor> OutColor(Context);
654 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
656   Вызывает OutColor.SetAndAdvance(FLinearColor::White)
```

<a id="sym-369328"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 661 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexUV(FVectorVMExternalFunctionContext & Context)
```

AST · строки 661–698

```
663 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
664 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
665 Объявляет — VertexAccessorType VertAccessor;
666 Объявляет — FNDIInputParam<int32> VertParam(Context);
667 Объявляет — FNDIInputParam<int32> UVSetParam(Context);
669 Вызывает checkf(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
670 Вызывает checkf(InstData->bMeshValid, TEXT("Skeletal Mesh Interface has invalid mesh. %s"), *GetPathName())
672 Объявляет — FNDIOutputParam<FVector2f> OutUV(Context);
674 Если ( const FSkeletalMeshLODRenderData* LODData = InstData->CachedLODData )
676   Объявляет — const FMultiSizeIndexContainer& Indices = LODData->MultiSizeIndexContainer;
677   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = Indices.GetIndexBuffer();
678   Объявляет — const int32 VertMax = LODData->GetNumVertices() - 1;
679   Если (VertMax >= 0)
681     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
683       Объявляет — const int32 Vert = FMath::Clamp(VertParam.GetAndAdvance(), 0, VertMax);
684       Объявляет — const int32 UVSet = UVSetParam.GetAndAdvance();
685       Объявляет — const FVector2D UV = VertAccessor.GetVertexUV(LODData, Vert, UVSet);
686       Вызывает OutUV.SetAndAdvance(FVector2f(UV))
689     Завершает вызов без значения
694 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
696   Вызывает OutUV.SetAndAdvance(FVector2f::ZeroVector)
```

<a id="sym-369329"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 702 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexUV(FVectorVMExternalFunctionContext & Context)
```

Границы Ctags · строки 702–714

```
704 Объявляет — FNDIInputParam<int32> VertParam(Context);
705 Объявляет — FNDIInputParam<int32> UVSetParam(Context);
706 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
708 Объявляет — FNDIOutputParam<FVector2f> OutUV(Context);
710 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
712   Вызывает OutUV.SetAndAdvance(FVector2f::ZeroVector)
```

<a id="sym-369330"></a>

## FGetVertexSkinnedDataOutputHandler::FGetVertexSkinnedDataOutputHandler

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 718 · function

```
FGetVertexSkinnedDataOutputHandler::FGetVertexSkinnedDataOutputHandler(FVectorVMExternalFunctionContext & Context)
```

AST · строки 718–730

```
719 Инициализирует — : Position(Context) , Velocity(Context) , TangentZ(Context) , TangentY(Context) , TangentX(Context) , bNeedsPosition(Position.IsValid()) , bNeedsVelocity(Velocity.IsValid()) , bNeedsTangentX(TangentX.IsValid()) , bNeedsTangentY(TangentY.IsValid()) , bNeedsTangentZ(TangentZ.IsValid())
729 Пустое тело функции.
```

<a id="sym-369331"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 745 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 745–794

```
747 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
748 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
749 Объявляет — FNDIInputParam<int32> VertParam(Context);
751 Объявляет — FNDIOutputParam<FVector3f> OutPositionParam(Context);
752 Объявляет — FNDIOutputParam<FVector3f> OutTangentZParam(Context);
753 Объявляет — FNDIOutputParam<FVector3f> OutTangentYParam(Context);
754 Объявляет — FNDIOutputParam<FVector3f> OutTangentXParam(Context);
756 Объявляет — FSkeletalMeshAccessorHelper Accessor;
757 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
758 Если (Accessor.IsLODAccessible())
760   Объявляет — FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeNone> SkinningHandler;
762   Объявляет — const int32 VertMax = Accessor.LODData->GetNumVertices() - 1;
763   Если (VertMax >= 0)
765     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
767       Объявляет — const int32 Vertex = FMath::Clamp(VertParam.GetAndAdvance(), 0, VertMax);
769       Объявляет — FVector3f Position = SkinningHandler.GetSkinnedVertexPosition(Accessor, Vertex);
770       Объявляет — FVector3f TangentX = FVector3f::ZeroVector;
771       Объявляет — FVector3f TangentY = FVector3f::ZeroVector;
772       Объявляет — FVector3f TangentZ = FVector3f::ZeroVector;
773       Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Vertex, TangentX, TangentY, TangentZ)
775       Вызывает OutPositionParam.SetAndAdvance(Position)
776       Вызывает OutTangentXParam.SetAndAdvance(TangentX)
777       Вызывает OutTangentYParam.SetAndAdvance(TangentY)
778       Вызывает OutTangentZParam.SetAndAdvance(TangentZ)
782     Завершает вызов без значения
787 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
789   Вызывает OutPositionParam.SetAndAdvance(FVector3f::ZeroVector)
790   Вызывает OutTangentXParam.SetAndAdvance(FVector3f::ZeroVector)
791   Вызывает OutTangentYParam.SetAndAdvance(FVector3f::ZeroVector)
792   Вызывает OutTangentZParam.SetAndAdvance(FVector3f::ZeroVector)
```

<a id="sym-369332"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexSkinnedData

Plugins/FX/Niagara/Source/Niagara/Private/NDISkeletalMesh_VertexSampling.cpp, строка 797 · function

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexSkinnedData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 797–911

```
799 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSkel_Vertex_Sample)
800 Объявляет — VectorVM::FUserPtrHandler<FNDISkeletalMesh_InstanceData> InstData(Context);
802 Объявляет — SkinningHandlerType SkinningHandler;
803 Объявляет — TransformHandlerType TransformHandler;
804 Объявляет — FNDIInputParam<int32> VertParam(Context);
805 Объявляет — FNDIInputParam<float> InterpParam;
807 Если (Interpolated::Value)
809   Вызывает InterpParam.Init(Context)
812 Вызывает checkfSlow(InstData.Get(), TEXT("Skeletal Mesh Interface has invalid instance data. %s"), *GetPathName())
814 Объявляет — const FMatrix44f Transform(InstData->Transform);
815 Объявляет — const FMatrix44f PrevTransform(InstData->PrevTransform);
817 Объявляет — FGetVertexSkinnedDataOutputHandler Output(Context);
819 Объявляет — FSkeletalMeshAccessorHelper Accessor;
820 Вызывает Accessor.Init<TNDISkelMesh_FilterModeNone, TNDISkelMesh_AreaWeightingOff>(InstData)
821 Если ( Accessor.IsLODAccessible() )
823   Объявляет — const int32 VertMax = Accessor.LODData->GetNumVertices() - 1;
824   Если ( VertMax >= 0 )
826     Объявляет — const float InvDt = 1.0f / InstData->DeltaSeconds;
827     Объявляет — const bool bNeedsTangentBasis = Output.bNeedsTangentX || Output.bNeedsTangentY || Output.bNeedsTangentZ;
829     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
831       Объявляет — const int32 Vertex = FMath::Clamp(VertParam.GetAndAdvance(), 0, VertMax);
832       Объявляет — float Interp = 1.0f;
833       Если (Interpolated::Value)
835         Записывает в Interp значение InterpParam.GetAndAdvance()
838       Объявляет — FVector3f CurrPos = FVector3f::ZeroVector;
839       Объявляет — FVector3f PrevPos = FVector3f::ZeroVector;
840       Если (Output.bNeedsPosition || Output.bNeedsVelocity)
842         Записывает в CurrPos значение SkinningHandler.GetSkinnedVertexPosition(Accessor, Vertex)
843         Вызывает TransformHandler.TransformPosition(CurrPos, Transform)
844         Если (Output.bNeedsVelocity || Interpolated::Value)
846           Записывает в PrevPos значение SkinningHandler.GetSkinnedVertexPreviousPosition(Accessor, Vertex)
847           Вызывает TransformHandler.TransformPosition(PrevPos, PrevTransform)
850         Если (Interpolated::Value)
852           Вызывает Output.Position.SetAndAdvance(FMath::Lerp(PrevPos, CurrPos, Interp))
854         Иначе
856           Вызывает Output.Position.SetAndAdvance(CurrPos)
860       Если (Output.bNeedsVelocity)
862         Объявляет — const FVector3f Velocity = (CurrPos - PrevPos) * InvDt;
863         Вызывает Output.Velocity.SetAndAdvance(Velocity)
866       Если (bNeedsTangentBasis)
868         Объявляет — FVector3f TangentX = FVector3f::ZeroVector;
869         Объявляет — FVector3f TangentY = FVector3f::ZeroVector;
870         Объявляет — FVector3f TangentZ = FVector3f::ZeroVector;
871         Вызывает SkinningHandler.GetSkinnedTangentBasis(Accessor, Vertex, TangentX, TangentY, TangentZ)
873         Если (Output.bNeedsTangentX)
875           Вызывает TransformHandler.TransformUnitVector(TangentX, Transform)
876           Вызывает Output.TangentX.SetAndAdvance(TangentX)
879         Если (Output.bNeedsTangentY)
881           Вызывает TransformHandler.TransformUnitVector(TangentY, Transform)
882           Вызывает Output.TangentY.SetAndAdvance(TangentY)
885         Если (Output.bNeedsTangentZ)
887           Вызывает TransformHandler.TransformUnitVector(TangentZ, Transform)
888           Вызывает Output.TangentZ.SetAndAdvance(TangentZ)
893     Завершает вызов без значения
898 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
900   Объявляет — FVector3f Position = FVector3f::ZeroVector;
901   Если (Output.bNeedsPosition || Output.bNeedsVelocity)
903     Вызывает TransformHandler.TransformPosition(Position, Transform)
905   Вызывает Output.Position.SetAndAdvance(Position)
906   Вызывает Output.Velocity.SetAndAdvance(FVector3f::ZeroVector)
907   Вызывает Output.TangentX.SetAndAdvance(FVector3f::XAxisVector)
908   Вызывает Output.TangentY.SetAndAdvance(FVector3f::YAxisVector)
909   Вызывает Output.TangentZ.SetAndAdvance(FVector3f::ZAxisVector)
```

<a id="sym-369333"></a>

## ANiagaraActor::ANiagaraActor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 14 · function

```
ANiagaraActor::ANiagaraActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–71

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в NiagaraComponent значение CreateDefaultSubobject<UNiagaraComponent>(TEXT("NiagaraComponent0"))
19 Записывает в RootComponent значение NiagaraComponent
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
23   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
25   Если (!IsRunningCommandlet())
28     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject; FName ID_Effects; FText NAME_Effects; FConstructorStatics() : SpriteTextureObject(TEXT("/Niagara/Icons/S_ParticleSystem")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects")) { } }
40     Объявляет — static FConstructorStatics ConstructorStatics;
42     Если (SpriteComponent)
44       Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTextureObject.Get()
45       Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
46       Записывает в SpriteComponent->bHiddenInGame значение true
47       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
48       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Effects
49       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Effects
50       Вызывает SpriteComponent->SetupAttachment(NiagaraComponent)
51       Записывает в SpriteComponent->bReceivesDecals значение false
54     Если (ArrowComponent)
56       Записывает в ArrowComponent->ArrowColor значение FColor(0, 255, 128)
58       Записывает в ArrowComponent->ArrowSize значение 1.5f
59       Записывает в ArrowComponent->bTreatAsASprite значение true
60       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
61       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Effects
62       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Effects
63       Вызывает ArrowComponent->SetupAttachment(NiagaraComponent)
64       Вызывает ArrowComponent->SetUsingAbsoluteScale(true)
65       Ветка препроцессора — #if WITH_EDITOR
66         Вызывает ArrowComponent->SetIgnoreBoundsForEditorFocus(true)
```

<a id="sym-369334"></a>

## ANiagaraActor::ANiagaraActor::FConstructorStatics::FConstructorStatics

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 33 · function

```
ANiagaraActor::ANiagaraActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 33–38

```
34 Инициализирует — : SpriteTextureObject(TEXT("/Niagara/Icons/S_ParticleSystem")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects"))
37 Пустое тело функции.
```

<a id="sym-369335"></a>

## ANiagaraActor::PostRegisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 73 · function

```
void ANiagaraActor::PostRegisterAllComponents()
```

AST · строки 73–82

```
75 Вызывает Super::PostRegisterAllComponents()
78 Если (NiagaraComponent)
80   Вызывает NiagaraComponent->OnSystemFinished.AddUniqueDynamic(this, &ANiagaraActor::OnNiagaraSystemFinished)
```

<a id="sym-369336"></a>

## ANiagaraActor::PostUnregisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 84 · function

```
void ANiagaraActor::PostUnregisterAllComponents()
```

AST · строки 84–93

```
86 Вызывает Super::PostUnregisterAllComponents()
89 Если (NiagaraComponent)
91   Вызывает NiagaraComponent->OnSystemFinished.RemoveAll(this)
```

<a id="sym-369337"></a>

## ANiagaraActor::SetDestroyOnSystemFinish

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 95 · function

```
void ANiagaraActor::SetDestroyOnSystemFinish(bool bShouldDestroyOnSystemFinish)
```

AST · строки 95–98

```
97 Записывает в bDestroyOnSystemFinish значение bShouldDestroyOnSystemFinish ? 1 : 0
```

<a id="sym-369338"></a>

## ANiagaraActor::OnNiagaraSystemFinished

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 100 · function

```
void ANiagaraActor::OnNiagaraSystemFinished(UNiagaraComponent * FinishedComponent)
```

AST · строки 100–106

```
102 Если (bDestroyOnSystemFinish)
104   Вызывает SetLifeSpan(0.0001f)
```

<a id="sym-369339"></a>

## ANiagaraActor::GetReferencedContentObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 109 · function

```
bool ANiagaraActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 109–122

```
111 Вызывает Super::GetReferencedContentObjects(Objects)
113 Если (NiagaraComponent)
115   Если (UNiagaraSystem* System = NiagaraComponent->GetAsset())
117     Вызывает Objects.Add(System)
121 Возвращает true
```

<a id="sym-369340"></a>

## ANiagaraActor::ResetInLevel

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActor.cpp, строка 124 · function

```
void ANiagaraActor::ResetInLevel()
```

AST · строки 124–131

```
126 Если (NiagaraComponent)
128   Вызывает NiagaraComponent->Activate(true)
129   Вызывает NiagaraComponent->ReregisterComponent()
```

<a id="sym-369341"></a>

## FNiagaraActorSceneComponentSocketUtils::FNiagaraActorSceneComponentSocketUtils

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 19 · function

```
FNiagaraActorSceneComponentSocketUtils::FNiagaraActorSceneComponentSocketUtils(TWeakObjectPtr<UObject> InWeakOwnerComponent)
```

AST · строки 19–22

```
20 Инициализирует — : FNiagaraSceneComponentSocketUtils(InWeakOwnerComponent)
21 Пустое тело функции.
```

<a id="sym-369342"></a>

## FNiagaraActorSceneComponentSocketUtils::GetLocalToWorldTransform

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 24 · function

```
FTransform FNiagaraActorSceneComponentSocketUtils::GetLocalToWorldTransform() const
```

AST · строки 24–32

```
26 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(WeakResolvedObject.Get());
27 Если (SceneComponent == nullptr)
29   Записывает в SceneComponent значение Cast<USceneComponent>(WeakOwnerComponent.Get())
31 Возвращает SceneComponent ? SceneComponent->GetComponentToWorld() : FTransform::Identity
```

<a id="sym-369343"></a>

## FNiagaraActorSceneComponentSocketUtils::ResolveAttachParentInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 34 · function

```
UObject * FNiagaraActorSceneComponentSocketUtils::ResolveAttachParentInternal() const
```

AST · строки 34–58

```
36 Объявляет — USceneComponent* AttachComponent = Cast<USceneComponent>(WeakOwnerComponent.Get());
37 Если (AttachComponent && AttachComponent->IsA<UNiagaraComponent>())
39   Записывает в AttachComponent значение AttachComponent->GetAttachParent()
43 Объявляет — UClass* AttachComponentClass = WeakAttachComponentClass.Get();
44 Если (AttachComponentClass || !AttachComponentTag.IsNone())
46   Цикл с условием — while (AttachComponent)
48     Если ((!AttachComponentClass || AttachComponent->IsA(AttachComponentClass)) && (AttachComponentTag.IsNone() || AttachComponent->ComponentHasTag(AttachComponentTag)))
51       Выходит из ближайшего цикла или switch — break;
53     Записывает в AttachComponent значение AttachComponent->GetAttachParent()
57 Возвращает AttachComponent
```

<a id="sym-369344"></a>

## FNiagaraActorSceneComponentSocketUtils::ResolveSourceInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 60 · function

```
UObject * FNiagaraActorSceneComponentSocketUtils::ResolveSourceInternal() const
```

AST · строки 60–75

```
62 Объявляет — UObject* ResolvedObject = SourceActor.Get();
63 Если (ResolvedObject)
65   Если (AActor* AsActor = Cast<AActor>(ResolvedObject))
67     Записывает в ResolvedObject значение AsActor->GetRootComponent()
70 Если (!ResolvedObject)
72   Записывает в ResolvedObject значение SourceAsset.Get()
74 Возвращает ResolvedObject
```

<a id="sym-369345"></a>

## FNiagaraActorSceneComponentSocketUtils::CacheSocketNamesInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 77 · function

```
bool FNiagaraActorSceneComponentSocketUtils::CacheSocketNamesInternal(UObject * ResolvedObject)
```

AST · строки 77–85

```
79 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ResolvedObject))
81   Записывает в SocketNames значение SceneComponent->GetAllSocketNames()
82   Возвращает true
84 Возвращает false
```

<a id="sym-369346"></a>

## FNiagaraActorSceneComponentSocketUtils::GetSocketTransformsInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraActorSceneComponentSocketUtils.h, строка 87 · function

```
bool FNiagaraActorSceneComponentSocketUtils::GetSocketTransformsInternal(UObject * ResolvedObject,TArray<FTransform3f> & OutSocketTransforms,TOptional<TConstArrayView<int32>> SocketIndices) const
```

AST · строки 87–106

```
89 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ResolvedObject))
91   Объявляет — const bool bIndirect = SocketIndices.IsSet();
92   Объявляет — const int32 NumIndicies = bIndirect ? SocketIndices.GetValue().Num() : SocketNames.Num();
93   Цикл — for (int iIndex = 0; iIndex < NumIndicies; ++iIndex)
95     Объявляет — const int32 iSocketIndex = bIndirect ? SocketIndices.GetValue()[iIndex] : iIndex;
96     Если (SocketNames.IsValidIndex(iSocketIndex))
98       Объявляет — const FTransform SocketTransform = SceneComponent->GetSocketTransform(SocketNames[iSocketIndex], ERelativeTransformSpace::RTS_Component);
99       Записывает в OutSocketTransforms[iSocketIndex] значение FTransform3f(SocketTransform)
103   Возвращает true
105 Возвращает false
```

<a id="sym-369347"></a>

## FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 15 · function

```
FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition(FText InAssetTag,int32 InAssetFlags,FText InDescription,ENiagaraAssetTagDefinitionImportance InDisplayType,FLinearColor InColor,FGuid InTagGuid)
```

AST · строки 15–18

```
16 Инициализирует — : AssetTag(InAssetTag), AssetFlags(InAssetFlags), Description(InDescription), DisplayType(InDisplayType), Color(InColor), TagGuid(InTagGuid)
17 Пустое тело функции.
```

<a id="sym-369348"></a>

## FNiagaraAssetTagDefinition::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 20 · function

```
bool FNiagaraAssetTagDefinition::IsValid() const
```

AST · строки 20–23

```
22 Возвращает TagGuid.IsValid() && AssetTag.IsEmpty() == false
```

<a id="sym-369349"></a>

## FNiagaraAssetTagDefinition::SupportsEmitters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 25 · function

```
bool FNiagaraAssetTagDefinition::SupportsEmitters() const
```

AST · строки 25–28

```
27 Возвращает (AssetFlags & (int32) ENiagaraAssetLibraryAssetTypes::Emitters) != 0
```

<a id="sym-369350"></a>

## FNiagaraAssetTagDefinition::SupportsSystems

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 30 · function

```
bool FNiagaraAssetTagDefinition::SupportsSystems() const
```

AST · строки 30–33

```
32 Возвращает (AssetFlags & (int32) ENiagaraAssetLibraryAssetTypes::Systems) != 0
```

<a id="sym-369351"></a>

## FNiagaraAssetTagDefinition::SupportsScripts

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 35 · function

```
bool FNiagaraAssetTagDefinition::SupportsScripts() const
```

AST · строки 35–38

```
37 Возвращает (AssetFlags & (int32) ENiagaraAssetLibraryAssetTypes::Scripts) != 0
```

<a id="sym-369352"></a>

## FNiagaraAssetTagDefinition::GetSupportedClasses

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 40 · function

```
TArray<UClass * > FNiagaraAssetTagDefinition::GetSupportedClasses() const
```

AST · строки 40–60

```
42 Объявляет — TArray<UClass*> Result;
44 Если (SupportsEmitters())
46   Вызывает Result.Add(UNiagaraEmitter::StaticClass())
49 Если (SupportsSystems())
51   Вызывает Result.Add(UNiagaraSystem::StaticClass())
54 Если (SupportsScripts())
56   Вызывает Result.Add(UNiagaraScript::StaticClass())
59 Возвращает Result
```

<a id="sym-369353"></a>

## FNiagaraAssetTagDefinition::DoesAssetDataContainTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 62 · function

```
bool FNiagaraAssetTagDefinition::DoesAssetDataContainTag(const FAssetData & AssetData) const
```

AST · строки 62–65

```
64 Возвращает AssetData.FindTag(FName(GetGuidAsString()))
```

<a id="sym-369354"></a>

## FNiagaraAssetTagDefinition::GetGuidAsString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 67 · function

```
FString FNiagaraAssetTagDefinition::GetGuidAsString() const
```

Возвращает результат TagGuid.ToString с аргументами EGuidFormats::DigitsWithHyphens. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TagGuid.ToString(EGuidFormats::DigitsWithHyphens)
```

<a id="sym-369355"></a>

## FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 72 · function

```
FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference(const FNiagaraAssetTagDefinition & InTagDefinition)
```

Передаёт управление SetTagDefinitionReference с аргументами InTagDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает SetTagDefinitionReference(InTagDefinition)
```

<a id="sym-369356"></a>

## FNiagaraAssetTagDefinitionReference::GetGuidAsString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 77 · function

```
FString FNiagaraAssetTagDefinitionReference::GetGuidAsString() const
```

Возвращает результат AssetTagDefinitionGuid.ToString с аргументами EGuidFormats::DigitsWithHyphens. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AssetTagDefinitionGuid.ToString(EGuidFormats::DigitsWithHyphens)
```

<a id="sym-369357"></a>

## FNiagaraAssetTagDefinitionReference::AddTagToAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 82 · function

```
void FNiagaraAssetTagDefinitionReference::AddTagToAssetRegistryTags(FAssetRegistryTagsContext & Context) const
```

AST · строки 82–95

```
84 Объявляет — UObject::FAssetRegistryTag* FoundAssetTag = Context.FindTag(FName(GetGuidAsString()));
86 Если (FoundAssetTag)
88   Завершает вызов без значения
90 Иначе
93   Вызывает Context.AddTag(UObject::FAssetRegistryTag(FName(GetGuidAsString()), "  ", UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-369358"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetDisplayName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 97 · function

```
FText UDEPRECATED_NiagaraAssetTagDefinitions::GetDisplayName() const
```

AST · строки 97–105

```
99 Если (DisplayName.IsEmptyOrWhitespace())
101   Возвращает FText::FromString(GetName())
104 Возвращает DisplayName
```

<a id="sym-369359"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetDescription

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 107 · function

```
FText UDEPRECATED_NiagaraAssetTagDefinitions::GetDescription() const
```

AST · строки 107–110

```
109 Возвращает Description
```

<a id="sym-369360"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::DoesAssetDataContainAnyTag

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAssetTagDefinitions.cpp, строка 112 · function

```
bool UDEPRECATED_NiagaraAssetTagDefinitions::DoesAssetDataContainAnyTag(const FAssetData & AssetData) const
```

AST · строки 112–123

```
114 Перебор — for(const FNiagaraAssetTagDefinition& AssetTagDefinition : TagDefinitions)
116   Если (AssetTagDefinition.DoesAssetDataContainTag(AssetData))
118     Возвращает true
122 Возвращает false
```

<a id="sym-369361"></a>

## FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 43 · function

```
FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference(UNiagaraSystem * InSystem,TConstArrayView<UNiagaraScript * > InScripts)
```

AST · строки 43–48

```
44 Инициализирует — : System(InSystem) , Scripts(InScripts)
47 Вызывает GenerateEmitterScriptIndexMap(EmitterScriptIndex)
```

<a id="sym-369362"></a>

## FNiagaraLazyPrecompileReference::GetPrecompileData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 50 · function

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> FNiagaraLazyPrecompileReference::GetPrecompileData(UNiagaraScript * ForScript)
```

AST · строки 50–94

```
52 Если (SystemPrecompiledData == nullptr)
54   Объявляет — UNiagaraPrecompileContainer* Container = NewObject<UNiagaraPrecompileContainer>(GetTransientPackage());
55   Записывает в Container->System значение System
56   Записывает в Container->Scripts значение Scripts
57   Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
58   Записывает в SystemPrecompiledData значение NiagaraModule.Precompile(Container, FGuid())
60   Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = System->GetEmitterHandles();
61   Цикл — for (int32 i = 0; i < EmitterHandles.Num(); i++)
63     Объявляет — const FNiagaraEmitterHandle& Handle = EmitterHandles[i];
64     Если (Handle.GetEmitterData() && Handle.GetIsEnabled())
66       Объявляет — TSharedPtr<FNiagaraCompileRequestDataBase, ESPMode::ThreadSafe> EmitterPrecompiledData = SystemPrecompiledData->GetDependentRequest(i);
67       Объявляет — TArray<UNiagaraScript*> EmitterScripts;
68       Вызывает Handle.GetEmitterData()->GetScripts(EmitterScripts, false, true)
69       Вызывает check(EmitterScripts.Num() > 0)
70       Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
72         Вызывает EmitterMapping.Add(EmitterScript, EmitterPrecompiledData)
77 Если (SystemPrecompiledData.IsValid() == false)
79   Вызывает UE_LOGF(LogNiagara, Error, "Failed to precompile %ls.  This is due to unexpected invalid or broken data.  Additional details should be in the log.", *System->GetPathName())
80   Возвращает nullptr
83 Если (ForScript->IsSystemSpawnScript() || ForScript->IsSystemUpdateScript())
85   Возвращает SystemPrecompiledData
87 Объявляет — TSharedPtr<FNiagaraCompileRequestDataBase, ESPMode::ThreadSafe>* EmitterPrecompileData = EmitterMapping.Find(ForScript);
88 Если (EmitterPrecompileData == nullptr)
90   Вызывает UE_LOGF(LogNiagara, Log, "Failed to precompile %ls. This is probably because the system was modified between the original compile request and now.", *System->GetPathName())
91   Возвращает nullptr
93 Возвращает *EmitterPrecompileData
```

<a id="sym-369363"></a>

## FNiagaraLazyPrecompileReference::GetPrecompileDuplicateData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 96 · function

```
TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> FNiagaraLazyPrecompileReference::GetPrecompileDuplicateData(UNiagaraEmitter * OwningEmitter,UNiagaraScript * TargetScript)
```

AST · строки 96–122

```
98 Объявляет — TSharedPtr<FNiagaraCompileRequestDuplicateDataBase, ESPMode::ThreadSafe> PrecompileDuplicateData;
99 Перебор — for (TSharedPtr<FNiagaraCompileRequestDuplicateDataBase, ESPMode::ThreadSafe> ExistingPrecompileDuplicateData : PrecompileDuplicateDatas)
101   Если (ExistingPrecompileDuplicateData->IsDuplicateDataFor(System, OwningEmitter, TargetScript))
103     Записывает в PrecompileDuplicateData значение ExistingPrecompileDuplicateData
107 Если (PrecompileDuplicateData.IsValid() == false)
109   Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
111   Записывает в PrecompileDuplicateData значение NiagaraModule.PrecompileDuplicate(SystemPrecompiledData.Get(), System, OwningEmitter, TargetScript, FGuid())
112   Вызывает PrecompileDuplicateDatas.Add(PrecompileDuplicateData)
114   Вызывает PrecompileDuplicateData->GetDuplicatedObjects(MutableView(CompilationRootObjects))
115   Цикл — for (int32 i = 0; i < PrecompileDuplicateData->GetDependentRequestCount(); i++)
117     Вызывает PrecompileDuplicateData->GetDependentRequest(i)->GetDuplicatedObjects(MutableView(CompilationRootObjects))
121 Возвращает PrecompileDuplicateData
```

<a id="sym-369364"></a>

## FNiagaraLazyPrecompileReference::IsValidForPrecompile

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 129 · function

```
bool FNiagaraLazyPrecompileReference::IsValidForPrecompile() const
```

AST · строки 129–143

```
131 Если (System)
133   Объявляет — FEmitterScriptIndexMap CurrentScriptIndexMap;
134   Вызывает GenerateEmitterScriptIndexMap(CurrentScriptIndexMap)
136   Если (!CurrentScriptIndexMap.OrderIndependentCompareEqual(EmitterScriptIndex))
138     Возвращает false
142 Возвращает true
```

<a id="sym-369365"></a>

## FNiagaraLazyPrecompileReference::GenerateEmitterScriptIndexMap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 145 · function

```
void FNiagaraLazyPrecompileReference::GenerateEmitterScriptIndexMap(FEmitterScriptIndexMap & OutIndexMap) const
```

AST · строки 145–167

```
147 Вызывает OutIndexMap.Reset()
149 Если (System)
151   Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = System->GetEmitterHandles();
152   Цикл — for (int32 i = 0; i < EmitterHandles.Num(); i++)
154     Объявляет — FNiagaraEmitterHandle Handle = EmitterHandles[i];
155     Если (Handle.GetIsEnabled() && Handle.GetEmitterData())
157       Объявляет — TArray<UNiagaraScript*> EmitterScripts;
158       Вызывает Handle.GetEmitterData()->GetScripts(EmitterScripts, false, true)
159       Вызывает check(EmitterScripts.Num() > 0)
160       Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
162         Вызывает OutIndexMap.Add(EmitterScript, i)
```

<a id="sym-369366"></a>

## FNiagaraAsyncCompileTask::FNiagaraAsyncCompileTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 169 · function

```
FNiagaraAsyncCompileTask::FNiagaraAsyncCompileTask(UNiagaraSystem * InOwningSystem,FString InAssetPath,const FEmitterCompiledScriptPair & InScriptPair)
```

AST · строки 169–178

```
171 Записывает в OwningSystem значение InOwningSystem
172 Записывает в AssetPath значение InAssetPath
173 Записывает в ScriptPair значение InScriptPair
175 Записывает в bCompilableScript значение InScriptPair.CompiledScript ? InScriptPair.CompiledScript->IsCompilable() : false
177 Записывает в CurrentState значение ENiagaraCompilationState::CheckDDC
```

<a id="sym-369367"></a>

## FNiagaraAsyncCompileTask::ProcessCurrentState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 180 · function

```
void FNiagaraAsyncCompileTask::ProcessCurrentState()
```

AST · строки 180–246

```
182 Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_System_CompileScriptTaskGT)
183 Если (IsDone())
185   Завершает вызов без значения
188 Если (CurrentState == ENiagaraCompilationState::CheckDDC)
191   Если (bCheckDDCEnabled)
194     Вызывает CheckDDCResult()
197 Иначе
197   Если (CurrentState == ENiagaraCompilationState::Precompile)
200     Записывает в StartCompileTime значение FPlatformTime::Seconds()
201     Вызывает PrecompileData()
202     Вызывает MoveToState(ENiagaraCompilationState::StartCompileJob)
204   Иначе
204     Если (CurrentState == ENiagaraCompilationState::StartCompileJob)
207       Если (bCompilableScript)
209         Вызывает StartCompileJob()
210         Вызывает MoveToState(ENiagaraCompilationState::AwaitResult)
212       Иначе
214         Вызывает ProcessNonCompilableScript()
215         Вызывает MoveToState(ENiagaraCompilationState::PutToDDC)
218     Иначе
218       Если (CurrentState == ENiagaraCompilationState::AwaitResult)
220         Если (AwaitResult())
222           Вызывает MoveToState(ENiagaraCompilationState::OptimizeByteCode)
225       Иначе
225         Если (CurrentState == ENiagaraCompilationState::OptimizeByteCode)
227           Вызывает OptimizeByteCode()
228           Вызывает MoveToState(ENiagaraCompilationState::ProcessResult)
230         Иначе
230           Если (CurrentState == ENiagaraCompilationState::ProcessResult)
233             Вызывает ProcessResult()
234             Вызывает MoveToState(ENiagaraCompilationState::PutToDDC)
236           Иначе
236             Если (CurrentState == ENiagaraCompilationState::PutToDDC)
239               Вызывает PutToDDC()
240               Вызывает MoveToState(ENiagaraCompilationState::Finished)
242             Иначе
244               Вызывает check(false)
```

<a id="sym-369368"></a>

## FNiagaraAsyncCompileTask::MoveToState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 248 · function

```
void FNiagaraAsyncCompileTask::MoveToState(ENiagaraCompilationState NewState)
```

AST · строки 248–290

```
250 Если (CurrentState == ENiagaraCompilationState::Finished || CurrentState == ENiagaraCompilationState::Aborted)
253   Завершает вызов без значения
257 Вызывает check(NewState != ENiagaraCompilationState::CheckDDC)
258 Если (NewState == ENiagaraCompilationState::Precompile)
260   Вызывает check(CurrentState == ENiagaraCompilationState::CheckDDC)
262 Если (NewState == ENiagaraCompilationState::StartCompileJob)
264   Вызывает check(CurrentState == ENiagaraCompilationState::Precompile)
266 Если (NewState == ENiagaraCompilationState::AwaitResult)
268   Вызывает check(CurrentState == ENiagaraCompilationState::StartCompileJob)
270 Если (NewState == ENiagaraCompilationState::OptimizeByteCode)
272   Вызывает check(CurrentState == ENiagaraCompilationState::AwaitResult)
274 Если (NewState == ENiagaraCompilationState::ProcessResult)
276   Вызывает check(CurrentState == ENiagaraCompilationState::OptimizeByteCode)
278 Если (NewState == ENiagaraCompilationState::PutToDDC)
280   Вызывает check(CurrentState == ENiagaraCompilationState::ProcessResult || CurrentState == ENiagaraCompilationState::StartCompileJob)
282 Если (NewState == ENiagaraCompilationState::Finished)
284   Записывает в CompileMetrics.TaskWallTime значение (float) (FPlatformTime::Seconds() - StartTaskTime)
285   Вызывает check(CurrentState == ENiagaraCompilationState::CheckDDC || CurrentState == ENiagaraCompilationState::PutToDDC)
288 Вызывает UE_LOGF(LogNiagara, Verbose, "Changing state %i -> %i for for %ls!", int(CurrentState), int(NewState), *AssetPath)
289 Записывает в CurrentState значение NewState
```

<a id="sym-369369"></a>

## FNiagaraAsyncCompileTask::IsDone

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 292 · function

```
bool FNiagaraAsyncCompileTask::IsDone() const
```

AST · строки 292–295

```
294 Возвращает CurrentState == ENiagaraCompilationState::Finished || CurrentState == ENiagaraCompilationState::Aborted
```

<a id="sym-369370"></a>

## LogVMID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 297 · function

```
void LogVMID(const FNiagaraVMExecutableDataId & ID,FString Name)
```

AST · строки 297–321

```
300 Вызывает UE_LOGF(LogNiagara, Display, "FNiagaraVMExecutableDataId %ls:", *Name)
301 Вызывает UE_LOGF(LogNiagara, Display, "  ScriptUsageType: %i", int(ID.ScriptUsageType))
302 Вызывает UE_LOGF(LogNiagara, Display, "  ScriptUsageTypeID: %ls", *ID.ScriptUsageTypeID.ToString())
303 Вызывает UE_LOGF(LogNiagara, Display, "  CompilerVersionID: %ls", *ID.CompilerVersionID.ToString())
304 Вызывает UE_LOGF(LogNiagara, Display, "  BaseScriptCompileHash: %ls", *ID.BaseScriptCompileHash.ToString())
305 Вызывает UE_LOGF(LogNiagara, Display, "  bUsesRapidIterationParams: %i", ID.bUsesRapidIterationParams)
306 Вызывает UE_LOGF(LogNiagara, Display, "  AdditionalDefines:")
307 Цикл — for (int32 Idx = 0; Idx < ID.AdditionalDefines.Num(); Idx++)
309   Вызывает UE_LOGF(LogNiagara, Display, "     %ls", *ID.AdditionalDefines[Idx])
311 Вызывает UE_LOGF(LogNiagara, Display, "  AdditionalVariables:")
312 Цикл — for (int32 Idx = 0; Idx < ID.AdditionalVariables.Num(); Idx++)
314   Вызывает UE_LOGF(LogNiagara, Display, "     %ls / %ls", *ID.AdditionalVariables[Idx].GetName().ToString(), *ID.AdditionalVariables[Idx].GetType().GetName())
316 Вызывает UE_LOGF(LogNiagara, Display, "  ReferencedCompileHashes:")
317 Цикл — for (int32 HashIndex = 0; HashIndex < ID.ReferencedCompileHashes.Num(); HashIndex++)
319   Вызывает UE_LOGF(LogNiagara, Display, "     %ls", *ID.ReferencedCompileHashes[HashIndex].ToString())
```

<a id="sym-369371"></a>

## FNiagaraAsyncCompileTask::PrecompileData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 323 · function

```
void FNiagaraAsyncCompileTask::PrecompileData()
```

AST · строки 323–382

```
325 Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_System_Precompile)
326 Вызывает UE_LOGF(LogNiagara, Verbose, "Getting precompile data for %ls!", *AssetPath)
329 Если (!CompilationIdMatchesRequest())
331   Вызывает AbortTask()
332   Завершает вызов без значения
336 Если (!PrecompileReference->IsValidForPrecompile())
338   Вызывает UE_LOGF(LogNiagara, Warning, "Unable to proceed with compilation due to changes to asset %ls.  Aborting.", *AssetPath)
339   Вызывает AbortTask()
340   Завершает вызов без значения
343 Записывает в ComputedPrecompileData значение PrecompileReference->GetPrecompileData(ScriptPair.CompiledScript)
344 Объявляет — TSharedPtr<FNiagaraCompileRequestDuplicateDataBase, ESPMode::ThreadSafe> SystemPrecompileDuplicateData = PrecompileReference->GetPrecompileDuplicateData(ScriptPair.VersionedEmitter.Emitter, ScriptPair.CompiledScript);
346 Если (ComputedPrecompileData == nullptr || SystemPrecompileDuplicateData == nullptr)
348   Вызывает AbortTask()
349   Завершает вызов без значения
353 Вызывает ComputedPrecompileData->GatherPreCompiledVariables(TEXT("User"), EncounteredExposedVars)
354 Цикл — for(int32 i = 0; i < ComputedPrecompileData->GetDependentRequestCount(); i++)
356   Вызывает ComputedPrecompileData->GetDependentRequest(i)->GatherPreCompiledVariables(TEXT("User"), EncounteredExposedVars)
360 Если (ScriptPair.CompiledScript->GetUsage() == ENiagaraScriptUsage::SystemSpawnScript || ScriptPair.CompiledScript->GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
362   Записывает в ComputedPrecompileDuplicateData значение SystemPrecompileDuplicateData
364 Иначе
366   Объявляет — UNiagaraEmitter* OwningEmitter = ScriptPair.VersionedEmitter.Emitter;
367   Объявляет — int32 EmitterIndex = OwningSystem->GetEmitterHandles().IndexOfByPredicate([OwningEmitter](const FNiagaraEmitterHandle& EmitterHandle) { return EmitterHandle.GetInstance().Emitter == OwningEmitter; });
368   Если (EmitterIndex != INDEX_NONE)
370     Записывает в ComputedPrecompileDuplicateData значение SystemPrecompileDuplicateData->GetDependentRequest(EmitterIndex)
377 Если (ComputedPrecompileDuplicateData == nullptr)
379   Вызывает AbortTask()
380   Завершает вызов без значения
```

<a id="sym-369372"></a>

## FNiagaraAsyncCompileTask::PrecompileData::__anon87b015bc0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 367 · function

```
FNiagaraAsyncCompileTask::PrecompileData::__anon87b015bc0102(const FNiagaraEmitterHandle& EmitterHandle)
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [OwningEmitter]
367 Возвращает EmitterHandle.GetInstance().Emitter == OwningEmitter
```

<a id="sym-369373"></a>

## FNiagaraAsyncCompileTask::StartCompileJob

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 384 · function

```
void FNiagaraAsyncCompileTask::StartCompileJob()
```

AST с фрагментами · строки 384–399

```
386 Вызывает UE_LOGF(LogNiagara, Verbose, "Starting compilation for %ls!", *AssetPath)
389 Если (ScriptPair.CompiledScript->RequestExternallyManagedAsyncCompile(ComputedPrecompileData, ComputedPrecompileDuplicateData, ScriptPair.CompileId, ScriptPair.PendingJobID))
391   Вызывает UE_LOGF(LogNiagara, Verbose, "Designated compilation ID %i for compilation of %ls!", ScriptPair.PendingJobID, *AssetPath)
392   Записывает в bUsedShaderCompilerWorker значение true
394 Иначе
396   Вызывает UE_LOGF(LogNiagara, Warning, "For some reason we are reporting that %ls is in sync even though AreScriptAndSourceSynchronized returned false!", *ScriptPair.CompiledScript->GetPathName())
397   Вызывает AbortTask()
```

<a id="sym-369374"></a>

## FNiagaraAsyncCompileTask::AwaitResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 401 · function

```
bool FNiagaraAsyncCompileTask::AwaitResult()
```

AST · строки 401–413

```
403 Вызывает UE_LOGF(LogNiagara, Verbose, "Waiting on compilation to finish for %ls!", *AssetPath)
405 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
407 Если (!ExeData.IsValid())
409   Записывает в ExeData значение NiagaraModule.GetCompileJobResult(ScriptPair.PendingJobID, bWaitForCompileJob, CompileMetrics)
412 Возвращает ExeData.IsValid()
```

<a id="sym-369375"></a>

## FNiagaraAsyncCompileTask::OptimizeByteCode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 415 · function

```
void FNiagaraAsyncCompileTask::OptimizeByteCode()
```

AST · строки 415–451

```
417 Вызывает check(ExeData)
419 Если (const uint8* ByteCode = ExeData->ByteCode.GetDataPtr())
421   Объявляет — const double OptimizeStartTime = FPlatformTime::Seconds();
424   Объявляет — const int32 NumExtFns = ExeData->CalledVMExternalFunctions.Num();
426   Объявляет — TArray<FVectorVMExtFunctionData> ExtFnTable;
427   Вызывает ExtFnTable.SetNumZeroed(NumExtFns)
428   Цикл — for (int i = 0; i < NumExtFns; ++i)
430     Записывает в ExtFnTable[i].NumInputs значение ExeData->CalledVMExternalFunctions[i].GetNumInputs()
431     Записывает в ExtFnTable[i].NumOutputs значение ExeData->CalledVMExternalFunctions[i].GetNumOutputs()
435   Объявляет — const uint64 AssetPathHash = CityHash64((char*)AssetPath.GetCharArray().GetData(), AssetPath.GetCharArray().Num());
437   Объявляет — VectorVM::Optimizer::FVectorVMOptimizerContext* OptimizerContext = VectorVM::Optimizer::AllocOptimizerContext();
438   Вызывает VectorVM::Optimizer::OptimizeVectorVMScript(ByteCode, ExeData->ByteCode.GetLength(), ExtFnTable.GetData(), ExtFnTable.Num(), OptimizerContext, AssetPathHash, VectorVM::VVMFlag_OptOmitStats | VectorVM::VVMFlag_OptSaveIntermediateState)
441   Вызывает VectorVM::Optimizer::GenerateHumanReadableScript(*OptimizerContext, ExeData->LastExperimentalAssemblyScript)
444   Вызывает VectorVM::Bridge::FreezeOptimizerContext(*OptimizerContext, ExeData->ExperimentalContextData)
446   Вызывает VectorVM::Optimizer::FreeOptimizerContext(OptimizerContext)
449   Записывает в CompileMetrics.ByteCodeOptimizeTime значение (float) (FPlatformTime::Seconds() - OptimizeStartTime)
```

<a id="sym-369376"></a>

## FNiagaraAsyncCompileTask::ProcessNonCompilableScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 453 · function

```
void FNiagaraAsyncCompileTask::ProcessNonCompilableScript()
```

AST · строки 453–460

```
455 Записывает в ExeData значение MakeShared<FNiagaraVMExecutableData>()
456 Записывает в ScriptPair.CompileResults значение ExeData
457 Записывает в ScriptPair.bResultsReady значение true
458 Записывает в ExeData->BakedRapidIterationParameters значение BakedRapidIterationParameters
459 Вызывает ScriptPair.CompiledScript->ExecToBinaryData(ScriptPair.CompiledScript, DDCOutData, *ExeData)
```

<a id="sym-369377"></a>

## FNiagaraAsyncCompileTask::ProcessResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 462 · function

```
void FNiagaraAsyncCompileTask::ProcessResult()
```

AST · строки 462–474

```
464 Вызывает check(ExeData)
465 Вызывает UE_LOGF(LogNiagara, Verbose, "Processing compilation results for %ls!", *AssetPath)
468 Записывает в ScriptPair.CompileResults значение ExeData
469 Записывает в ScriptPair.bResultsReady значение true
470 Записывает в ScriptPair.CompileTime значение float(FPlatformTime::Seconds() - StartCompileTime)
471 Записывает в ExeData->BakedRapidIterationParameters значение BakedRapidIterationParameters
472 Вызывает ScriptPair.CompiledScript->ExecToBinaryData(ScriptPair.CompiledScript, DDCOutData, *ExeData)
473 Вызывает UE_LOGF(LogNiagara, Verbose, "Got %i bytes in ddc data for %ls", DDCOutData.Num(), *AssetPath)
```

<a id="sym-369378"></a>

## FNiagaraAsyncCompileTask::WaitAndResolveResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 476 · function

```
void FNiagaraAsyncCompileTask::WaitAndResolveResult()
```

AST · строки 476–485

```
478 Вызывает check(IsInGameThread())
480 Записывает в bWaitForCompileJob значение true
481 Цикл с условием — while (!IsDone())
483   Вызывает ProcessCurrentState()
```

<a id="sym-369379"></a>

## FNiagaraAsyncCompileTask::AbortTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 487 · function

```
void FNiagaraAsyncCompileTask::AbortTask()
```

Передаёт управление MoveToState с аргументами ENiagaraCompilationState::Aborted. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает MoveToState(ENiagaraCompilationState::Aborted)
```

<a id="sym-369380"></a>

## FNiagaraAsyncCompileTask::CheckDDCResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 492 · function

```
void FNiagaraAsyncCompileTask::CheckDDCResult()
```

AST · строки 492–533

```
494 Объявляет — FDerivedDataCacheInterface* DDC = GetDerivedDataCache();
495 Если (bWaitForCompileJob)
497   Вызывает DDC->WaitAsynchronousCompletion(TaskHandle)
499 Если (DDC->PollAsynchronousCompletion(TaskHandle))
501   Объявляет — bool bHasResults = DDC->GetAsynchronousResults(TaskHandle, DDCOutData);
502   Если (bHasResults && DDCOutData.Num() > 0)
504     Записывает в ExeData значение MakeShared<FNiagaraVMExecutableData>()
505     Если (ScriptPair.CompiledScript->BinaryToExecData(ScriptPair.CompiledScript, DDCOutData, *ExeData))
507       Записывает в ScriptPair.CompileResults значение ExeData
508       Записывает в ScriptPair.bResultsReady значение true
509       Записывает в bResultsFromDDC значение true
510       Вызывает MoveToState(ENiagaraCompilationState::Finished)
511       Вызывает UE_LOGF(LogNiagara, Verbose, "Compilation data for %ls could be pulled from the ddc.", *AssetPath)
513     Иначе
515       Вызывает UE_LOGF(LogNiagara, Warning, "Unable to create exec data from ddc data for script %ls, going to recompile it from scratch. DDC might be corrupted or there is a problem with script serialization.", *AssetPath)
516       Вызывает ExeData.Reset()
517       Вызывает MoveToState(ENiagaraCompilationState::Precompile)
520   Иначе
522     Вызывает MoveToState(ENiagaraCompilationState::Precompile)
523     Вызывает UE_LOGF(LogNiagara, Verbose, "No compilation data for %ls found in the ddc.", *AssetPath)
525   Записывает в CompileMetrics.DDCFetchTime значение (float) (FPlatformTime::Seconds() - StartTaskTime)
526   Вызывает UE_LOGF(LogNiagara, VeryVerbose, "Compile task for %ls took %f seconds to fetch data from ddc.", *AssetPath, CompileMetrics.DDCFetchTime)
528 Иначе
528   Если ((FPlatformTime::Seconds() - StartTaskTime) > GNiagaraCompileDDCWaitTimeout)
530     Вызывает MoveToState(ENiagaraCompilationState::Precompile)
531     Вызывает UE_LOGF(LogNiagara, Log, "DDC timed out after %i seconds, starting compilation for %ls.", (int)GNiagaraCompileDDCWaitTimeout, *AssetPath)
```

<a id="sym-369381"></a>

## FNiagaraAsyncCompileTask::PutToDDC

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 535 · function

```
void FNiagaraAsyncCompileTask::PutToDDC()
```

AST · строки 535–547

```
537 Если (DDCOutData.Num() > 0)
539   Вызывает UE_LOGF(LogNiagara, Verbose, "Writing data for %ls to the ddc", *AssetPath)
540   Вызывает GetDerivedDataCache()->Put(*DDCKey, DDCOutData, *AssetPath, true)
542   Если (AlternateDDCKey.IsSet())
544     Вызывает GetDerivedDataCache()->Put(*(*AlternateDDCKey), DDCOutData, *AssetPath, true)
```

<a id="sym-369382"></a>

## FNiagaraAsyncCompileTask::AssignInitialCompilationId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 549 · function

```
void FNiagaraAsyncCompileTask::AssignInitialCompilationId(const FNiagaraVMExecutableDataId & InitialCompilationId)
```

Выполняет присваивание ScriptPair.CompileId из InitialCompilationId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в ScriptPair.CompileId значение InitialCompilationId
```

<a id="sym-369383"></a>

## FNiagaraAsyncCompileTask::UpdateCompilationId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 554 · function

```
void FNiagaraAsyncCompileTask::UpdateCompilationId(const FNiagaraVMExecutableDataId & UpdatedCompilationId)
```

AST · строки 554–559

```
557 Записывает в ScriptPair.CompileId значение UpdatedCompilationId
558 Записывает в AlternateDDCKey значение UNiagaraScript::BuildNiagaraDDCKeyString(UpdatedCompilationId, AssetPath)
```

<a id="sym-369384"></a>

## FNiagaraAsyncCompileTask::CompilationIdMatchesRequest

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 561 · function

```
bool FNiagaraAsyncCompileTask::CompilationIdMatchesRequest() const
```

AST · строки 561–579

```
563 Объявляет — FNiagaraVMExecutableDataId CompilationId;
564 Вызывает ScriptPair.CompiledScript->ComputeVMCompilationId(CompilationId, FGuid())
566 Объявляет — const bool IdMatches = CompilationId == ScriptPair.CompileId;
567 Если (!IdMatches)
569   Если (LogNiagara.GetVerbosity() >= ELogVerbosity::Verbose)
571     Вызывает UE_LOGF(LogNiagara, Warning, "Compile ID for %ls changed during the compilation task.", *AssetPath)
572     Объявляет — FNiagaraVMExecutableDataId OldID = ScriptPair.CompileId;
573     Вызывает LogVMID(ScriptPair.CompileId, "RequestedID")
574     Вызывает LogVMID(ScriptPair.CompiledScript->GetComputedVMCompilationId(), "CurrentID")
578 Возвращает IdMatches
```

<a id="sym-369385"></a>

## FNiagaraActiveCompilationDefault::~FNiagaraActiveCompilationDefault

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 581 · function

```
FNiagaraActiveCompilationDefault::~FNiagaraActiveCompilationDefault()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 581–585

```
584 Вызывает Reset()
```

<a id="sym-369386"></a>

## FNiagaraActiveCompilationDefault::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 587 · function

```
void FNiagaraActiveCompilationDefault::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddStableReferenceSet с аргументами &RootObjects. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает Collector.AddStableReferenceSet(&RootObjects)
```

<a id="sym-369387"></a>

## FNiagaraActiveCompilationDefault::Abort

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 592 · function

```
void FNiagaraActiveCompilationDefault::Abort()
```

AST · строки 592–598

```
594 Перебор — for (auto& AsyncTask : Tasks)
596   Вызывает AsyncTask->AbortTask()
```

<a id="sym-369388"></a>

## FNiagaraActiveCompilationDefault::ValidateConsistentResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 600 · function

```
bool FNiagaraActiveCompilationDefault::ValidateConsistentResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 600–665

```
604 Объявляет — const FAsyncTaskPtr* SpawnScriptRequest = FindTask(Options.System->GetSystemSpawnScript());
605 Объявляет — const FAsyncTaskPtr* UpdateScriptRequest = FindTask(Options.System->GetSystemUpdateScript());
607 Объявляет — const bool SpawnScriptValid = SpawnScriptRequest && SpawnScriptRequest->Get()->GetScriptPair().CompileResults.IsValid() && SpawnScriptRequest->Get()->GetScriptPair().CompileResults->LastCompileStatus != ENiagaraScriptCompileStatus::NCS_Error;
611 Объявляет — const bool UpdateScriptValid = UpdateScriptRequest && UpdateScriptRequest->Get()->GetScriptPair().CompileResults.IsValid() && UpdateScriptRequest->Get()->GetScriptPair().CompileResults->LastCompileStatus != ENiagaraScriptCompileStatus::NCS_Error;
615 Если (SpawnScriptValid && UpdateScriptValid)
617   Объявляет — const FEmitterCompiledScriptPair& SpawnScriptPair = SpawnScriptRequest->Get()->GetScriptPair();
618   Объявляет — const FEmitterCompiledScriptPair& UpdateScriptPair = UpdateScriptRequest->Get()->GetScriptPair();
619   Если (SpawnScriptPair.CompileResults->Attributes != UpdateScriptPair.CompileResults->Attributes)
625     Если (bForced)
627       Объявляет — FString MissingAttributes;
628       Объявляет — FString AdditionalAttributes;
630       Перебор — for (const auto& SpawnAttrib : SpawnScriptPair.CompileResults->Attributes)
632         Если (!UpdateScriptPair.CompileResults->Attributes.Contains(SpawnAttrib))
634           Вызывает MissingAttributes.Appendf(TEXT("%s%s"), MissingAttributes.Len() ? TEXT(", ") : TEXT(""), *SpawnAttrib.GetName().ToString())
638       Перебор — for (const auto& UpdateAttrib : UpdateScriptPair.CompileResults->Attributes)
640         Если (!SpawnScriptPair.CompileResults->Attributes.Contains(UpdateAttrib))
642           Вызывает AdditionalAttributes.Appendf(TEXT("%s%s"), AdditionalAttributes.Len() ? TEXT(", ") : TEXT(""), *UpdateAttrib.GetName().ToString())
646       Объявляет — FNiagaraCompileEvent AttributeMismatchEvent( FNiagaraCompileEventSeverity::Error, FText::Format(LOCTEXT("SystemScriptAttributeMismatchError", "System Spawn/Update scripts have attributes which don't match!\n\tMissing update attributes: {0}\n\tAdditional update attributes: {1}"), FText::FromString(MissingAttributes), FText::FromString(AdditionalAttributes)) .ToString());
653       Записывает в SpawnScriptPair.CompileResults->LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_Error
654       Вызывает SpawnScriptPair.CompileResults->LastCompileEvents.Add(AttributeMismatchEvent)
656     Иначе
658       Вызывает UE_LOGF(LogNiagara, Log, "Failed to generate consistent results for System spawn and update scripts for system %ls.", *Options.System->GetFullName())
661     Возвращает false
664 Возвращает true
```

<a id="sym-369389"></a>

## FNiagaraActiveCompilationDefault::FindTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 667 · function

```
FNiagaraActiveCompilationDefault::FAsyncTaskPtr * FNiagaraActiveCompilationDefault::FindTask(const UNiagaraScript * Script)
```

AST · строки 667–673

```
669 Возвращает Tasks.FindByPredicate([Script](const FAsyncTaskPtr& TaskPtr) -> bool { return TaskPtr->GetScriptPair().CompiledScript == Script; })
```

<a id="sym-369390"></a>

## FNiagaraActiveCompilationDefault::FindTask::__anon87b015bc0202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 670 · function

```
bool FNiagaraActiveCompilationDefault::FindTask::__anon87b015bc0202(const FAsyncTaskPtr& TaskPtr)
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [Script]
671 Возвращает TaskPtr->GetScriptPair().CompiledScript == Script
```

<a id="sym-369391"></a>

## FNiagaraActiveCompilationDefault::FindTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 675 · function

```
const FNiagaraActiveCompilationDefault::FAsyncTaskPtr * FNiagaraActiveCompilationDefault::FindTask(const UNiagaraScript * Script) const
```

AST · строки 675–681

```
677 Возвращает Tasks.FindByPredicate([Script](const FAsyncTaskPtr& TaskPtr) -> bool { return TaskPtr->GetScriptPair().CompiledScript == Script; })
```

<a id="sym-369392"></a>

## FNiagaraActiveCompilationDefault::FindTask::__anon87b015bc0302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 678 · function

```
bool FNiagaraActiveCompilationDefault::FindTask::__anon87b015bc0302(const FAsyncTaskPtr& TaskPtr)
```

Лямбда AST · строки 678–680

```
677 Захват лямбды — [Script]
679 Возвращает TaskPtr->GetScriptPair().CompiledScript == Script
```

<a id="sym-369393"></a>

## FNiagaraActiveCompilationDefault::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 683 · function

```
bool FNiagaraActiveCompilationDefault::QueryCompileComplete(const FNiagaraQueryCompilationOptions & Options)
```

AST · строки 683–833

```
685 Объявляет — const double QueryStartTime = FPlatformTime::Seconds();
687 Если (Options.bWait)
689   Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
691     Записывает в AsyncTask->bWaitForCompileJob значение true
695 Если (bEvaluateParametersPending)
697   Если (!bDDCGetCompleted)
699     Записывает в bDDCGetCompleted значение true
700     Объявляет — bool bAllTasksFinalized = true;
702     Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
704       Если (AsyncTask->CurrentState == ENiagaraCompilationState::CheckDDC)
706         Вызывает AsyncTask->CheckDDCResult()
707         Если (AsyncTask->CurrentState == ENiagaraCompilationState::CheckDDC)
709           Записывает в bDDCGetCompleted значение false
713       Если (AsyncTask->CurrentState != ENiagaraCompilationState::Finished)
715         Записывает в bAllTasksFinalized значение false
720     Если (bDDCGetCompleted && bEvaluateParametersPending && !bAllTasksFinalized)
724       Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
726         Если (AsyncTask->CurrentState == ENiagaraCompilationState::Finished)
728           Переходит к следующей итерации — continue;
731         Если (!AsyncTask->CompilationIdMatchesRequest())
733           Вызывает AsyncTask->AbortTask()
740       Вызывает Options.System->PrepareRapidIterationParametersForCompilation()
746       Объявляет — const int32 TaskCount = Tasks.Num();
747       Цикл — for (int32 TaskIt = 0; TaskIt < TaskCount; ++TaskIt)
749         Объявляет — FAsyncTaskPtr& AsyncTask = Tasks[TaskIt];
750         Если (AsyncTask->CurrentState == ENiagaraCompilationState::Finished)
752           Переходит к следующей итерации — continue;
755         Объявляет — const FEmitterCompiledScriptPair& ScriptPair = AsyncTask->GetScriptPair();
756         Если (UNiagaraScript* CompiledScript = ScriptPair.CompiledScript)
758           Объявляет — TConstArrayView<FNiagaraVariableWithOffset> RapidIterationParameters = CompiledScript->RapidIterationParameters.ReadParameterVariables();
760           Вызывает AsyncTask->BakedRapidIterationParameters.Reserve(RapidIterationParameters.Num())
761           Перебор — for (const FNiagaraVariableWithOffset& ParamWithOffset : RapidIterationParameters)
763             Объявляет — FNiagaraVariable& Parameter = AsyncTask->BakedRapidIterationParameters.Add_GetRef(ParamWithOffset);
764             Вызывает Parameter.SetData(CompiledScript->RapidIterationParameters.GetParameterData(ParamWithOffset))
770           Объявляет — FNiagaraVMExecutableDataId PostRapidIterationParameterID;
771           Вызывает CompiledScript->ComputeVMCompilationId(PostRapidIterationParameterID, FGuid())
773           Если (PostRapidIterationParameterID != ScriptPair.CompileId)
775             Вызывает AsyncTask->UpdateCompilationId(PostRapidIterationParameterID)
782   Если (!bDDCGetCompleted)
784     Возвращает false
788 Если (Options.bWait)
790   Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
793     Цикл с условием — while (!AsyncTask->IsDone() && AsyncTask->CurrentState < ENiagaraCompilationState::AwaitResult)
795       Вызывает AsyncTask->ProcessCurrentState()
801 Перебор — for (auto& AsyncTask : Tasks)
804   Если (FPlatformTime::Seconds() - QueryStartTime < Options.MaxWaitDuration)
806     Вызывает AsyncTask->ProcessCurrentState()
809   Если (AsyncTask->IsDone())
811     Переходит к следующей итерации — continue;
814   Если (!AsyncTask->bFetchedGCObjects && AsyncTask->CurrentState > ENiagaraCompilationState::Precompile && AsyncTask->CurrentState <= ENiagaraCompilationState::ProcessResult)
818     Вызывает RootObjects.Append(AsyncTask->PrecompileReference->CompilationRootObjects)
819     Записывает в AsyncTask->bFetchedGCObjects значение true
822   Если (Options.bWait)
824     Вызывает AsyncTask->WaitAndResolveResult()
826   Иначе
828     Возвращает false
832 Возвращает true
```

<a id="sym-369394"></a>

## FNiagaraActiveCompilationDefault::Apply

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 835 · function

```
void FNiagaraActiveCompilationDefault::Apply(const FNiagaraQueryCompilationOptions & Options)
```

AST · строки 835–991

```
837 Объявляет — auto ShouldApplyTask = [](const FAsyncTaskPtr& AsyncTask) -> bool { if (AsyncTask->CurrentState == ENiagaraCompilationState::Aborted || !AsyncTask->ScriptPair.bResultsReady) { return false; } // for now also check some common failure points (the ComputedPrecompileDuplicateData being cleaned up/incomplete) if (AsyncTask->ComputedPrecompileDuplicateData.IsValid()) { if (AsyncTask->ComputedPrecompileDuplicateData->GetScriptSource() == nullptr) { return false; } } return true; };
856 Если (bEvaluateParametersPending)
859   Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
861     Если (ShouldApplyTask(AsyncTask))
863       Объявляет — FEmitterCompiledScriptPair& EmitterCompiledScriptPair = AsyncTask->ScriptPair;
864       Если (TSharedPtr<FNiagaraVMExecutableData> ExeData = EmitterCompiledScriptPair.CompileResults)
866         Если (UNiagaraScript* CompiledScript = EmitterCompiledScriptPair.CompiledScript)
868           Вызывает CompiledScript->AssignRapidIterationParameters(*ExeData)
875 Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
877   Если (ShouldApplyTask(AsyncTask))
879     Объявляет — FEmitterCompiledScriptPair& EmitterCompiledScriptPair = AsyncTask->ScriptPair;
880     Объявляет — TSharedPtr<FNiagaraVMExecutableData> ExeData = EmitterCompiledScriptPair.CompileResults;
881     Объявляет — UNiagaraScript* CompiledScript = EmitterCompiledScriptPair.CompiledScript;
884     Объявляет — TMap<FName, UNiagaraDataInterface*> ObjectNameMap;
885     Если (AsyncTask->ComputedPrecompileDuplicateData.IsValid())
887       Если (const UNiagaraScriptSourceBase* ScriptSource = AsyncTask->ComputedPrecompileDuplicateData->GetScriptSource())
889         Записывает в ObjectNameMap значение ScriptSource->ComputeObjectNameMap(*Options.System, CompiledScript->GetUsage(), CompiledScript->GetUsageId(), AsyncTask->UniqueEmitterName)
891       Иначе
893         Вызывает checkf(false, TEXT("Failed to get ScriptSource from ComputedPrecompileDuplicateData"))
897       Объявляет — TMap<FName, UNiagaraDataInterface*> DuplicatedObjectNameMap = AsyncTask->ComputedPrecompileDuplicateData->GetObjectNameMap();
898       Цикл — for (auto ObjectMapIt = ObjectNameMap.CreateIterator(); ObjectMapIt; ++ObjectMapIt)
900         Если (UNiagaraDataInterface** Replacement = DuplicatedObjectNameMap.Find(ObjectMapIt.Key()))
902           Записывает в ObjectMapIt.Value() значение *Replacement
904         Иначе
906           Вызывает ObjectMapIt.RemoveCurrent()
910     Иначе
912       Объявляет — const UNiagaraScriptSourceBase* ScriptSource = CompiledScript->GetLatestSource();
913       Записывает в ObjectNameMap значение ScriptSource->ComputeObjectNameMap(*Options.System, CompiledScript->GetUsage(), CompiledScript->GetUsageId(), AsyncTask->UniqueEmitterName)
916     Вызывает EmitterCompiledScriptPair.CompiledScript->SetVMCompilationResults(EmitterCompiledScriptPair.CompileId, *ExeData, AsyncTask->UniqueEmitterName, ObjectNameMap, bEvaluateParametersPending)
919     Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = Options.System->GetExposedParameters();
921     Объявляет — auto AddUniqueExposedVariables = [&ExposedParameters](TConstArrayView<FNiagaraVariable> InVariables) -> void { for (const FNiagaraVariable& InVariable : InVariables) { if (!ExposedParameters.ReadParameterVariables().Contains(InVariable)) { // Just in case it wasn't added previously.. ExposedParameters.AddParameter(InVariable, true, false); } } };
933     Вызывает AddUniqueExposedVariables(AsyncTask->EncounteredExposedVars)
937     Если (AsyncTask->bResultsFromDDC)
939       Объявляет — auto IsValidUserVariable = [](const FNiagaraVariableBase& InVariable) -> bool { if (!InVariable.IsInNameSpace(FStringView(PARAM_MAP_USER_STR))) { return false; } // check if this is a struct type, if it is make sure that we ignore the SWC version if (const UStruct* Struct = InVariable.GetType().GetStruct()) { if (FNiagaraTypeHelper::IsConvertedSWCStructure(Struct)) { return false; } } return true; };
957       Объявляет — TArray<FNiagaraVariable> ScriptExposedVariables;
958       Перебор — for (const FNiagaraVariable& Parameter : ExeData->Parameters.Parameters)
960         Если (!Parameter.IsInNameSpace(FStringView(PARAM_MAP_USER_STR)))
962           Переходит к следующей итерации — continue;
966         Если (const UStruct* Struct = Parameter.GetType().GetStruct())
968           Если (FNiagaraTypeHelper::IsConvertedSWCStructure(Struct))
970             Объявляет — FNiagaraVariable ConvertedVariable(FNiagaraTypeHelper::GetLWCType(Parameter.GetType()), Parameter.GetName());
971             Вызывает ConvertedVariable.AllocateData()
973             Если (Parameter.IsDataAllocated())
975               Объявляет — FNiagaraLwcStructConverter DataConverter = FNiagaraTypeRegistry::GetStructConverter(ConvertedVariable.GetType());
976               Вызывает DataConverter.ConvertDataFromSimulation(ConvertedVariable.GetData(), Parameter.GetData())
978             Вызывает AddUniqueExposedVariables({ConvertedVariable})
981         Иначе
983           Вызывает AddUniqueExposedVariables({Parameter})
987       Вызывает AddUniqueExposedVariables(ScriptExposedVariables)
```

<a id="sym-369395"></a>

## FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 838 · function

```
bool FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0402(const FAsyncTaskPtr& AsyncTask)
```

Лямбда AST · строки 838–854

```
837 Захват лямбды — []
839 Если (AsyncTask->CurrentState == ENiagaraCompilationState::Aborted || !AsyncTask->ScriptPair.bResultsReady)
841   Возвращает false
845 Если (AsyncTask->ComputedPrecompileDuplicateData.IsValid())
847   Если (AsyncTask->ComputedPrecompileDuplicateData->GetScriptSource() == nullptr)
849     Возвращает false
853 Возвращает true
```

<a id="sym-369396"></a>

## FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 922 · function

```
void FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0502(TConstArrayView<FNiagaraVariable> InVariables)
```

Лямбда AST · строки 922–931

```
921 Захват лямбды — [&ExposedParameters]
923 Перебор — for (const FNiagaraVariable& InVariable : InVariables)
925   Если (!ExposedParameters.ReadParameterVariables().Contains(InVariable))
928     Вызывает ExposedParameters.AddParameter(InVariable, true, false)
```

<a id="sym-369397"></a>

## FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 940 · function

```
bool FNiagaraActiveCompilationDefault::Apply::__anon87b015bc0602(const FNiagaraVariableBase& InVariable)
```

Лямбда AST · строки 940–955

```
939 Захват лямбды — []
941 Если (!InVariable.IsInNameSpace(FStringView(PARAM_MAP_USER_STR)))
943   Возвращает false
947 Если (const UStruct* Struct = InVariable.GetType().GetStruct())
949   Если (FNiagaraTypeHelper::IsConvertedSWCStructure(Struct))
951     Возвращает false
954 Возвращает true
```

<a id="sym-369398"></a>

## FNiagaraActiveCompilationDefault::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 993 · function

```
void FNiagaraActiveCompilationDefault::Reset()
```

AST · строки 993–1005

```
996 Перебор — for (FAsyncTaskPtr& AsyncTask : Tasks)
998   Вызывает AsyncTask->ComputedPrecompileData.Reset()
999   Если (AsyncTask->ComputedPrecompileDuplicateData.IsValid())
1001     Вызывает AsyncTask->ComputedPrecompileDuplicateData->ReleaseCompilationCopies()
1002     Вызывает AsyncTask->ComputedPrecompileDuplicateData.Reset()
```

<a id="sym-369399"></a>

## FNiagaraActiveCompilationDefault::Launch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 1007 · function

```
bool FNiagaraActiveCompilationDefault::Launch(const FNiagaraCompilationOptions & Options)
```

AST · строки 1007–1141

```
1009 Записывает в bForced значение Options.bForced
1010 Записывает в StartTime значение FPlatformTime::Seconds()
1012 Вызывает check(Options.System->GetSystemSpawnScript()->GetLatestSource() == Options.System->GetSystemUpdateScript()->GetLatestSource())
1016 Объявляет — const bool UseRapidIterationParameters = Options.System->ShouldUseRapidIterationParameters();
1018 Если (UseRapidIterationParameters)
1020   Вызывает Options.System->PrepareRapidIterationParametersForCompilation()
1023 Объявляет — TArray<UNiagaraScript*> ScriptsNeedingCompile;
1024 Объявляет — bool bAnyCompiled = false;
1025 Объявляет — bool bAnyUnsynchronized = false;
1029 Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = Options.System->GetEmitterHandles();
1030 Цикл — for (int32 i = 0; i < EmitterHandles.Num(); i++)
1032   Объявляет — FNiagaraEmitterHandle Handle = EmitterHandles[i];
1033   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
1034   Если (EmitterData && Handle.GetIsEnabled())
1036     Объявляет — TArray<UNiagaraScript*> EmitterScripts;
1037     Вызывает EmitterData->GetScripts(EmitterScripts, false, true)
1038     Вызывает check(EmitterScripts.Num() > 0)
1039     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
1041       Объявляет — FEmitterCompiledScriptPair Pair;
1042       Записывает в Pair.VersionedEmitter значение Handle.GetInstance()
1043       Записывает в Pair.CompiledScript значение EmitterScript
1045       Объявляет — TSharedPtr<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe> AsyncTask = MakeShared<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe>(Options.System, EmitterScript->GetPathName(), Pair);
1046       Если (!EmitterScript->AreScriptAndSourceSynchronized())
1050         Вызывает AsyncTask->AssignInitialCompilationId(EmitterScript->GetComputedVMCompilationId())
1052         Вызывает ScriptsNeedingCompile.Add(EmitterScript)
1053         Записывает в bAnyUnsynchronized значение true
1055       Иначе
1057         Записывает в AsyncTask->CurrentState значение ENiagaraCompilationState::Finished
1059       Записывает в AsyncTask->UniqueEmitterName значение Handle.GetInstance().Emitter->GetUniqueEmitterName()
1060       Вызывает Tasks.Add(AsyncTask)
1065 Записывает в bAnyCompiled значение bAnyUnsynchronized || Options.bForced
1069 Объявляет — FEmitterCompiledScriptPair Pair;
1070 Записывает в Pair.VersionedEmitter значение FVersionedNiagaraEmitter()
1071 Записывает в Pair.CompiledScript значение Options.System->GetSystemSpawnScript()
1073 Объявляет — TSharedPtr<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe> AsyncTask = MakeShared<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe>(Options.System, Pair.CompiledScript->GetPathName(), Pair);
1074 Если (!Pair.CompiledScript->AreScriptAndSourceSynchronized())
1078   Вызывает AsyncTask->AssignInitialCompilationId(Pair.CompiledScript->GetComputedVMCompilationId())
1080   Вызывает ScriptsNeedingCompile.Add(Pair.CompiledScript)
1081   Записывает в bAnyCompiled значение true
1083 Иначе
1085   Записывает в AsyncTask->CurrentState значение ENiagaraCompilationState::Finished
1087 Вызывает Tasks.Add(AsyncTask)
1091 Объявляет — FEmitterCompiledScriptPair Pair;
1092 Записывает в Pair.VersionedEmitter значение FVersionedNiagaraEmitter()
1093 Записывает в Pair.CompiledScript значение Options.System->GetSystemUpdateScript()
1095 Объявляет — TSharedPtr<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe> AsyncTask = MakeShared<FNiagaraAsyncCompileTask, ESPMode::ThreadSafe>(Options.System, Pair.CompiledScript->GetPathName(), Pair);
1096 Если (!Pair.CompiledScript->AreScriptAndSourceSynchronized())
1100   Вызывает AsyncTask->AssignInitialCompilationId(Pair.CompiledScript->GetComputedVMCompilationId())
1102   Вызывает ScriptsNeedingCompile.Add(Pair.CompiledScript)
1103   Записывает в bAnyCompiled значение true
1105 Иначе
1107   Записывает в AsyncTask->CurrentState значение ENiagaraCompilationState::Finished
1109 Вызывает Tasks.Add(AsyncTask)
1114 Записывает в bEvaluateParametersPending значение !UseRapidIterationParameters
1117 Объявляет — TSharedPtr<FNiagaraLazyPrecompileReference, ESPMode::ThreadSafe> PrecompileReference = MakeShared<FNiagaraLazyPrecompileReference, ESPMode::ThreadSafe>(Options.System, ScriptsNeedingCompile);
1119 Перебор — for (UNiagaraScript* Script : ScriptsNeedingCompile)
1121   Если (FAsyncTaskPtr* AsyncTaskPtr = FindTask(Script))
1123     Если (ensure(*AsyncTaskPtr))
1125       Объявляет — FNiagaraAsyncCompileTask& CompileTask = *(*AsyncTaskPtr);
1126       Записывает в CompileTask.DDCKey значение UNiagaraScript::BuildNiagaraDDCKeyString(CompileTask.GetScriptPair().CompileId, CompileTask.AssetPath)
1127       Записывает в CompileTask.PrecompileReference значение PrecompileReference
1128       Записывает в CompileTask.StartTaskTime значение FPlatformTime::Seconds()
1129       Записывает в CompileTask.bCheckDDCEnabled значение !bEvaluateParametersPending
1132       Вызывает UE_LOGF(LogNiagara, Verbose, "Scheduling async get task for %ls", *CompileTask.AssetPath)
1133       Записывает в CompileTask.TaskHandle значение GetDerivedDataCacheRef().GetAsynchronous(*CompileTask.DDCKey, CompileTask.AssetPath)
1139 Записывает в bAllScriptsSynchronized значение !bAnyUnsynchronized
1140 Возвращает bAnyCompiled
```

<a id="sym-369400"></a>

## FNiagaraActiveCompilationDefault::ReportResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 1143 · function

```
void FNiagaraActiveCompilationDefault::ReportResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 1143–1184

```
1145 Объявляет — const float ElapsedWallTime = (float)(FPlatformTime::Seconds() - StartTime);
1146 Объявляет — bool bHasCompiledJobs = false;
1147 Объявляет — float CombinedCompileTime = 0.0f;
1149 Перебор — for (const FAsyncTaskPtr& AsyncTask : Tasks)
1151   Если (AsyncTask->bUsedShaderCompilerWorker)
1153     Записывает в bHasCompiledJobs значение true
1156   Обновляет CombinedCompileTime операцией += с AsyncTask->ScriptPair.CompileTime
1159 Если (bHasCompiledJobs)
1161   Вызывает UE_LOGF(LogNiagara, Log, "Compiling System %ls took %f sec (time since issued), %f sec (combined shader worker time).", *Options.System->GetFullName(), ElapsedWallTime, CombinedCompileTime)
1164 Иначе
1164   Если (bAllScriptsSynchronized == false)
1166     Вызывает UE_LOGF(LogNiagara, Verbose, "Retrieving %ls from DDC took %f sec.", *Options.System->GetFullName(), ElapsedWallTime)
1169 Если (Options.bGenerateTimingsFile)
1171   Объявляет — FNiagaraSystemCompileMetrics SystemMetrics;
1172   Записывает в SystemMetrics.SystemCompileWallTime значение ElapsedWallTime
1174   Перебор — for (const FAsyncTaskPtr& AsyncTask : Tasks)
1176     Если (AsyncTask->ScriptPair.bResultsReady)
1178       Вызывает SystemMetrics.ScriptMetrics.Add(AsyncTask->ScriptPair.CompiledScript, AsyncTask->CompileMetrics)
1182   Вызывает WriteTimingsEntry(TEXT("Default Compilation"), Options, SystemMetrics)
```

<a id="sym-369401"></a>

## FNiagaraActiveCompilationDefault::BlocksBeginCacheForCooked

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.cpp, строка 1186 · function

```
bool FNiagaraActiveCompilationDefault::BlocksBeginCacheForCooked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1186–1192

```
1191 Возвращает true
```

<a id="sym-369402"></a>

## FEmitterCompiledScriptPair::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 16 · prototype

```
FEmitterCompiledScriptPair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-369403"></a>

## FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 43 · prototype

```
FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference(UNiagaraSystem * InSystem,TConstArrayView<UNiagaraScript * > InScripts)
```

[Разбор связанной реализации](symbols-0370.md#sym-369361)

<a id="sym-369404"></a>

## FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 44 · prototype

```
FNiagaraLazyPrecompileReference::FNiagaraLazyPrecompileReference()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-369405"></a>

## FNiagaraLazyPrecompileReference::GetPrecompileData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 46 · prototype

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> FNiagaraLazyPrecompileReference::GetPrecompileData(UNiagaraScript * ForScript)
```

[Разбор связанной реализации](symbols-0370.md#sym-369362)

<a id="sym-369406"></a>

## FNiagaraLazyPrecompileReference::GetPrecompileDuplicateData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 47 · prototype

```
TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> FNiagaraLazyPrecompileReference::GetPrecompileDuplicateData(UNiagaraEmitter * OwningEmitter,UNiagaraScript * TargetScript)
```

[Разбор связанной реализации](symbols-0370.md#sym-369363)

<a id="sym-369407"></a>

## FNiagaraLazyPrecompileReference::IsValidForPrecompile

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 49 · prototype

```
bool FNiagaraLazyPrecompileReference::IsValidForPrecompile() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369364)

<a id="sym-369408"></a>

## FNiagaraLazyPrecompileReference::GenerateEmitterScriptIndexMap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 59 · prototype

```
void FNiagaraLazyPrecompileReference::GenerateEmitterScriptIndexMap(FEmitterScriptIndexMap & OutIndexMap) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369365)

<a id="sym-369409"></a>

## FNiagaraAsyncCompileTask::FNiagaraAsyncCompileTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 104 · prototype

```
FNiagaraAsyncCompileTask::FNiagaraAsyncCompileTask(UNiagaraSystem * InOwningSystem,FString InAssetPath,const FEmitterCompiledScriptPair & InScriptPair)
```

[Разбор связанной реализации](symbols-0370.md#sym-369366)

<a id="sym-369410"></a>

## FNiagaraAsyncCompileTask::GetScriptPair

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 106 · function

```
const FEmitterCompiledScriptPair & FNiagaraAsyncCompileTask::GetScriptPair() const
```

Границы Ctags · строки 106–106

```
106 Возвращает ScriptPair
```

<a id="sym-369411"></a>

## FNiagaraAsyncCompileTask::WaitAndResolveResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 107 · prototype

```
void FNiagaraAsyncCompileTask::WaitAndResolveResult()
```

[Разбор связанной реализации](symbols-0370.md#sym-369378)

<a id="sym-369412"></a>

## FNiagaraAsyncCompileTask::AbortTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 108 · prototype

```
void FNiagaraAsyncCompileTask::AbortTask()
```

[Разбор связанной реализации](symbols-0370.md#sym-369379)

<a id="sym-369413"></a>

## FNiagaraAsyncCompileTask::CheckDDCResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 110 · prototype

```
void FNiagaraAsyncCompileTask::CheckDDCResult()
```

[Разбор связанной реализации](symbols-0370.md#sym-369380)

<a id="sym-369414"></a>

## FNiagaraAsyncCompileTask::PutToDDC

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 111 · prototype

```
void FNiagaraAsyncCompileTask::PutToDDC()
```

[Разбор связанной реализации](symbols-0370.md#sym-369381)

<a id="sym-369415"></a>

## FNiagaraAsyncCompileTask::ProcessCurrentState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 112 · prototype

```
void FNiagaraAsyncCompileTask::ProcessCurrentState()
```

[Разбор связанной реализации](symbols-0370.md#sym-369367)

<a id="sym-369416"></a>

## FNiagaraAsyncCompileTask::MoveToState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 113 · prototype

```
void FNiagaraAsyncCompileTask::MoveToState(ENiagaraCompilationState NewState)
```

[Разбор связанной реализации](symbols-0370.md#sym-369368)

<a id="sym-369417"></a>

## FNiagaraAsyncCompileTask::IsDone

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 114 · prototype

```
bool FNiagaraAsyncCompileTask::IsDone() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369369)

<a id="sym-369418"></a>

## FNiagaraAsyncCompileTask::PrecompileData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 116 · prototype

```
void FNiagaraAsyncCompileTask::PrecompileData()
```

[Разбор связанной реализации](symbols-0370.md#sym-369371)

<a id="sym-369419"></a>

## FNiagaraAsyncCompileTask::StartCompileJob

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 117 · prototype

```
void FNiagaraAsyncCompileTask::StartCompileJob()
```

[Разбор связанной реализации](symbols-0370.md#sym-369373)

<a id="sym-369420"></a>

## FNiagaraAsyncCompileTask::AwaitResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 118 · prototype

```
bool FNiagaraAsyncCompileTask::AwaitResult()
```

[Разбор связанной реализации](symbols-0370.md#sym-369374)

<a id="sym-369421"></a>

## FNiagaraAsyncCompileTask::ProcessResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 119 · prototype

```
void FNiagaraAsyncCompileTask::ProcessResult()
```

[Разбор связанной реализации](symbols-0370.md#sym-369377)

<a id="sym-369422"></a>

## FNiagaraAsyncCompileTask::OptimizeByteCode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 120 · prototype

```
void FNiagaraAsyncCompileTask::OptimizeByteCode()
```

[Разбор связанной реализации](symbols-0370.md#sym-369375)

<a id="sym-369423"></a>

## FNiagaraAsyncCompileTask::ProcessNonCompilableScript

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 121 · prototype

```
void FNiagaraAsyncCompileTask::ProcessNonCompilableScript()
```

[Разбор связанной реализации](symbols-0370.md#sym-369376)

<a id="sym-369424"></a>

## FNiagaraAsyncCompileTask::AssignInitialCompilationId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 123 · prototype

```
void FNiagaraAsyncCompileTask::AssignInitialCompilationId(const FNiagaraVMExecutableDataId & InitialCompilationId)
```

[Разбор связанной реализации](symbols-0370.md#sym-369382)

<a id="sym-369425"></a>

## FNiagaraAsyncCompileTask::UpdateCompilationId

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 124 · prototype

```
void FNiagaraAsyncCompileTask::UpdateCompilationId(const FNiagaraVMExecutableDataId & UpdatedCompilationId)
```

[Разбор связанной реализации](symbols-0370.md#sym-369383)

<a id="sym-369426"></a>

## FNiagaraAsyncCompileTask::CompilationIdMatchesRequest

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 125 · prototype

```
bool FNiagaraAsyncCompileTask::CompilationIdMatchesRequest() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369384)

<a id="sym-369427"></a>

## FNiagaraActiveCompilationDefault::~FNiagaraActiveCompilationDefault

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 132 · prototype

```
FNiagaraActiveCompilationDefault::~FNiagaraActiveCompilationDefault()
```

[Разбор связанной реализации](symbols-0370.md#sym-369385)

<a id="sym-369428"></a>

## FNiagaraActiveCompilationDefault::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 133 · prototype

```
void FNiagaraActiveCompilationDefault::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0370.md#sym-369386)

<a id="sym-369429"></a>

## FNiagaraActiveCompilationDefault::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 134 · function

```
FString FNiagaraActiveCompilationDefault::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "NiagaraActiveCompilationDefault". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает TEXT("NiagaraActiveCompilationDefault")
```

<a id="sym-369430"></a>

## FNiagaraActiveCompilationDefault::Launch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 139 · prototype

```
bool FNiagaraActiveCompilationDefault::Launch(const FNiagaraCompilationOptions & Options)
```

[Разбор связанной реализации](symbols-0370.md#sym-369399)

<a id="sym-369431"></a>

## FNiagaraActiveCompilationDefault::Abort

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 140 · prototype

```
void FNiagaraActiveCompilationDefault::Abort()
```

[Разбор связанной реализации](symbols-0370.md#sym-369387)

<a id="sym-369432"></a>

## FNiagaraActiveCompilationDefault::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 141 · prototype

```
bool FNiagaraActiveCompilationDefault::QueryCompileComplete(const FNiagaraQueryCompilationOptions & Options)
```

[Разбор связанной реализации](symbols-0370.md#sym-369393)

<a id="sym-369433"></a>

## FNiagaraActiveCompilationDefault::ValidateConsistentResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 142 · prototype

```
bool FNiagaraActiveCompilationDefault::ValidateConsistentResults(const FNiagaraQueryCompilationOptions & Options) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369388)

<a id="sym-369434"></a>

## FNiagaraActiveCompilationDefault::Apply

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 143 · prototype

```
void FNiagaraActiveCompilationDefault::Apply(const FNiagaraQueryCompilationOptions & Options)
```

[Разбор связанной реализации](symbols-0370.md#sym-369394)

<a id="sym-369435"></a>

## FNiagaraActiveCompilationDefault::ReportResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 144 · prototype

```
void FNiagaraActiveCompilationDefault::ReportResults(const FNiagaraQueryCompilationOptions & Options) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369400)

<a id="sym-369436"></a>

## FNiagaraActiveCompilationDefault::BlocksBeginCacheForCooked

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 145 · prototype

```
bool FNiagaraActiveCompilationDefault::BlocksBeginCacheForCooked() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369401)

<a id="sym-369437"></a>

## FNiagaraActiveCompilationDefault::FindTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 153 · prototype

```
FAsyncTaskPtr * FNiagaraActiveCompilationDefault::FindTask(const UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0370.md#sym-369389)

<a id="sym-369438"></a>

## FNiagaraActiveCompilationDefault::FindTask

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 154 · prototype

```
const FAsyncTaskPtr * FNiagaraActiveCompilationDefault::FindTask(const UNiagaraScript * Script) const
```

Реализация для этой записи пока не установлена.

<a id="sym-369439"></a>

## FNiagaraActiveCompilationDefault::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncCompile.h, строка 155 · prototype

```
void FNiagaraActiveCompilationDefault::Reset()
```

[Разбор связанной реализации](symbols-0370.md#sym-369398)

<a id="sym-369440"></a>

## FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 29 · function

```
FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper(EShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

AST · строки 29–49

```
30 Инициализирует — : ShaderPlatform(InShaderPlatform) , FeatureLevel(InFeatureLevel) , TraceRequests(GNiagaraAsyncTraceScratchBucketSize, TEXT("NiagaraRayRequests")) , TraceResults(GNiagaraAsyncTraceScratchBucketSize, TEXT("NiagaraRayTraceIntersections")) , TraceCounts(GNiagaraAsyncTraceCountsScratchBucketSize, TEXT("NiagaraRayTraceCounts"), BUF_Static | BUF_DrawIndirect)
36 Вызывает InitProviders(Dispatcher)
38 Ветка препроцессора — #if NIAGARA_ASYNC_GPU_TRACE_COLLISION_GROUPS
40   Вызывает ENQUEUE_RENDER_COMMAND(NiagaraAsyncGpuTraceHelperSetupGPUSceneDelegates) ( [RT_Helper=this](FRHICommandListImmediate&) { FPrimitiveSceneInfo::OnGPUSceneInstancesAllocated.AddRaw(RT_Helper, &FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied); FPrimitiveSceneInfo::OnGPUSceneInstancesFreed.AddRaw(RT_Helper, &FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied); } )
```

<a id="sym-369441"></a>

## FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper::__anon2c7b2cce0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 43 · function

```
FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper::__anon2c7b2cce0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [RT_Helper=this]
44 Вызывает FPrimitiveSceneInfo::OnGPUSceneInstancesAllocated.AddRaw(RT_Helper, &FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied)
45 Вызывает FPrimitiveSceneInfo::OnGPUSceneInstancesFreed.AddRaw(RT_Helper, &FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied)
```

<a id="sym-369442"></a>

## FNiagaraAsyncGpuTraceHelper::~FNiagaraAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 51 · function

```
FNiagaraAsyncGpuTraceHelper::~FNiagaraAsyncGpuTraceHelper()
```

AST · строки 51–68

```
53 Ветка препроцессора — #if NIAGARA_ASYNC_GPU_TRACE_COLLISION_GROUPS
54   Вызывает FPrimitiveSceneInfo::OnGPUSceneInstancesAllocated.RemoveAll(this)
55   Вызывает FPrimitiveSceneInfo::OnGPUSceneInstancesFreed.RemoveAll(this)
58 Вызывает Reset()
59 Вызывает Dispatches.Reset()
61 Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceRequests.AllocatedBytes())
62 Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceResults.AllocatedBytes())
63 Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceCounts.AllocatedBytes())
65 Вызывает TraceRequests.Release()
66 Вызывает TraceResults.Release()
67 Вызывает TraceCounts.Release()
```

<a id="sym-369443"></a>

## FNiagaraAsyncGpuTraceHelper::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 70 · function

```
void FNiagaraAsyncGpuTraceHelper::Reset()
```

AST · строки 70–76

```
72 Перебор — for (const auto& TraceProvider : TraceProviders)
74   Вызывает TraceProvider->Reset()
```

<a id="sym-369444"></a>

## FNiagaraAsyncGpuTraceHelper::InitProviders

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 78 · function

```
void FNiagaraAsyncGpuTraceHelper::InitProviders(FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

AST · строки 78–83

```
80 Объявляет — const auto& ProviderPriorities = GetDefault<UNiagaraSettings>()->NDICollisionQuery_AsyncGpuTraceProviderOrder;
82 Записывает в TraceProviders значение FNiagaraAsyncGpuTraceProvider::CreateSupportedProviders(ShaderPlatform, Dispatcher, ProviderPriorities)
```

<a id="sym-369445"></a>

## FNiagaraAsyncGpuTraceHelper::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 85 · function

```
void FNiagaraAsyncGpuTraceHelper::BeginFrame(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

AST · строки 85–120

```
88 Записывает в PreviousFrameDispatches значение MoveTemp(Dispatches)
89 Вызывает Dispatches.Reset()
92 Вызывает TraceRequests.Transition(RHICmdList, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
93 Вызывает TraceResults.Transition(RHICmdList, ERHIAccess::Unknown, ERHIAccess::SRVCompute)
94 Вызывает TraceCounts.Transition(RHICmdList, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
97 Вызывает TraceRequests.Reset()
101 Вызывает TraceResults.Reset()
104 Вызывает TraceCounts.Reset(RHICmdList, true)
107 Вызывает DummyDispatch.Reset()
110 Записывает в ResolvedDefaultProviderType значение ENDICollisionQuery_AsyncGpuTraceProvider::None
112 Перебор — for (const auto& TraceProvider : TraceProviders)
114   Если (TraceProvider->IsAvailable())
116     Записывает в ResolvedDefaultProviderType значение TraceProvider->GetType()
117     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-369446"></a>

## FNiagaraAsyncGpuTraceHelper::PostRenderOpaque

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 122 · function

```
void FNiagaraAsyncGpuTraceHelper::PostRenderOpaque(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI)
```

AST · строки 122–141

```
124 Ветка препроцессора — #if NIAGARA_ASYNC_GPU_TRACE_COLLISION_GROUPS
125   Если (bCollisionGroupMapDirty)
127     Вызывает FNiagaraAsyncGpuTraceProvider::BuildCollisionGroupHashMap(RHICmdList, FeatureLevel, Dispatcher->GetSceneInterface(), CollisionGroupMap, CollisionGroupHashMapBuffer)
128     Записывает в bCollisionGroupMapDirty значение false
132 Объявляет — FNiagaraAsyncGpuTraceProvider::FCollisionGroupHashMap* CollisionHashMap = GetCollisionGroupHashMap();
134 Перебор — for (const TUniquePtr<FNiagaraAsyncGpuTraceProvider>& TraceProvider : TraceProviders)
136   Если (TraceProvider->IsAvailable())
138     Вызывает TraceProvider->PostRenderOpaque(RHICmdList, Views, SceneUniformBufferRHI, CollisionHashMap)
```

<a id="sym-369447"></a>

## FNiagaraAsyncGpuTraceHelper::GetTraceProvider

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 143 · function

```
FNiagaraAsyncGpuTraceProvider * FNiagaraAsyncGpuTraceHelper::GetTraceProvider(ENDICollisionQuery_AsyncGpuTraceProvider::Type ProviderType)
```

AST · строки 143–158

```
145 Объявляет — auto* FoundProvider = TraceProviders.FindByPredicate([&](const TUniquePtr<FNiagaraAsyncGpuTraceProvider>& TraceProvider) { return TraceProvider->GetType() == ProviderType || ((ProviderType == ENDICollisionQuery_AsyncGpuTraceProvider::Default) && (TraceProvider->GetType() == ResolvedDefaultProviderType)); });
152 Если (FoundProvider && (*FoundProvider)->IsAvailable())
154   Возвращает FoundProvider->Get()
157 Возвращает nullptr
```

<a id="sym-369448"></a>

## FNiagaraAsyncGpuTraceHelper::GetTraceProvider::__anon2c7b2cce0202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 146 · function

```
FNiagaraAsyncGpuTraceHelper::GetTraceProvider::__anon2c7b2cce0202(const TUniquePtr<FNiagaraAsyncGpuTraceProvider>& TraceProvider)
```

Лямбда AST · строки 146–150

```
145 Захват лямбды — [&]
147 Возвращает TraceProvider->GetType() == ProviderType || ((ProviderType == ENDICollisionQuery_AsyncGpuTraceProvider::Default) && (TraceProvider->GetType() == ResolvedDefaultProviderType))
```

<a id="sym-369449"></a>

## FNiagaraAsyncGpuTraceHelper::EndFrame

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 160 · function

```
void FNiagaraAsyncGpuTraceHelper::EndFrame(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI)
```

AST · строки 160–203

```
162 Если (!Dispatches.Num())
164   Завершает вызов без значения
167 Вызывает TraceRequests.Transition(RHICmdList, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute)
168 Вызывает TraceResults.Transition(RHICmdList, ERHIAccess::SRVCompute, ERHIAccess::UAVCompute)
169 Вызывает TraceCounts.Transition(RHICmdList, ERHIAccess::UAVCompute, ERHIAccess::IndirectArgs | ERHIAccess::SRVCompute)
171 Перебор — for (const auto& DispatchInfoPair : Dispatches)
173   Объявляет — const FNiagaraAsyncGpuTraceDispatchInfo& DispatchInfo = DispatchInfoPair.Value;
174   Если (DispatchInfo.MaxTraces)
176     Объявляет — FNiagaraAsyncGpuTraceProvider::FDispatchRequest Request;
177     Записывает в Request.TracesBuffer значение DispatchInfo.TraceRequests.Buffer
178     Записывает в Request.ResultsBuffer значение DispatchInfo.TraceResults.Buffer
179     Записывает в Request.TraceCountsBuffer значение DispatchInfo.TraceCounts.Buffer
180     Записывает в Request.MaxTraceCount значение DispatchInfo.MaxTraces
181     Записывает в Request.TracesOffset значение DispatchInfo.TraceRequests.Offset
182     Записывает в Request.ResultsOffset значение DispatchInfo.TraceResults.Offset
183     Записывает в Request.TraceCountsOffset значение DispatchInfo.TraceCounts.Offset
184     Записывает в Request.MaxRetraceCount значение DispatchInfo.MaxRetraces
186     Объявляет — FNiagaraAsyncGpuTraceProvider::FCollisionGroupHashMap* CollisionHashMap = GetCollisionGroupHashMap();
188     Если (FNiagaraAsyncGpuTraceProvider* TraceProvider = GetTraceProvider(DispatchInfo.ProviderType))
190       Вызывает TraceProvider->IssueTraces(RHICmdList, Request, SceneUniformBufferRHI, CollisionHashMap)
192     Иначе
195       Вызывает FNiagaraAsyncGpuTraceProvider::ClearResults(RHICmdList, ShaderPlatform, Request)
200 Вызывает TraceRequests.Transition(RHICmdList, ERHIAccess::SRVCompute, ERHIAccess::UAVCompute)
201 Вызывает TraceResults.Transition(RHICmdList, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute)
202 Вызывает TraceCounts.Transition(RHICmdList, ERHIAccess::IndirectArgs | ERHIAccess::SRVCompute, ERHIAccess::UAVCompute)
```

<a id="sym-369450"></a>

## FNiagaraAsyncGpuTraceHelper::AddToDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 205 · function

```
void FNiagaraAsyncGpuTraceHelper::AddToDispatch(FNiagaraDataInterfaceProxy * DispatchKey,uint32 MaxRays,int32 MaxRetraces,ENDICollisionQuery_AsyncGpuTraceProvider::Type ProviderType)
```

AST · строки 205–211

```
207 Объявляет — FNiagaraAsyncGpuTraceDispatchInfo& Dispatch = Dispatches.FindOrAdd(DispatchKey);
208 Обновляет Dispatch.MaxTraces операцией += с MaxRays
209 Записывает в Dispatch.MaxRetraces значение MaxRetraces
210 Записывает в Dispatch.ProviderType значение ProviderType
```

<a id="sym-369451"></a>

## FNiagaraAsyncGpuTraceHelper::BuildDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 213 · function

```
void FNiagaraAsyncGpuTraceHelper::BuildDispatch(FRHICommandList & RHICmdList,FNiagaraDataInterfaceProxy * DispatchKey)
```

AST · строки 213–245

```
215 Объявляет — FNiagaraAsyncGpuTraceDispatchInfo& Dispatch = Dispatches.FindChecked(DispatchKey);
218 Если (Dispatch.TraceRequests.IsValid() == false)
220   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceRequests.AllocatedBytes())
221   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceResults.AllocatedBytes())
222   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceCounts.AllocatedBytes())
224   Записывает в Dispatch.TraceRequests значение TraceRequests.Alloc(RHICmdList, Dispatch.MaxTraces)
225   Записывает в Dispatch.TraceResults значение TraceResults.Alloc(RHICmdList, Dispatch.MaxTraces)
226   Записывает в Dispatch.TraceCounts значение TraceCounts.Alloc<uint32>(3, RHICmdList, true)
228   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceRequests.AllocatedBytes())
229   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceResults.AllocatedBytes())
230   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceCounts.AllocatedBytes())
233   Объявляет — FNiagaraAsyncGpuTraceDispatchInfo* PrevDispatch = PreviousFrameDispatches.Find(DispatchKey);
234   Если (PrevDispatch && PrevDispatch->TraceResults.IsValid())
236     Записывает в Dispatch.LastFrameTraceResults значение PrevDispatch->TraceResults
238   Иначе
242     Записывает в Dispatch.LastFrameTraceResults значение Dispatch.TraceResults
```

<a id="sym-369452"></a>

## FNiagaraAsyncGpuTraceHelper::BuildDummyDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 247 · function

```
void FNiagaraAsyncGpuTraceHelper::BuildDummyDispatch(FRHICommandList & RHICmdList)
```

AST · строки 247–267

```
249 Если (DummyDispatch.IsValid() == false)
251   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceRequests.AllocatedBytes())
252   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceResults.AllocatedBytes())
253   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceCounts.AllocatedBytes())
255   Записывает в DummyDispatch.TraceRequests значение TraceRequests.Alloc(RHICmdList, 1)
256   Записывает в DummyDispatch.TraceResults значение TraceResults.Alloc(RHICmdList, 1)
257   Записывает в DummyDispatch.LastFrameTraceResults значение DummyDispatch.TraceResults
258   Записывает в DummyDispatch.TraceCounts значение TraceCounts.Alloc<uint32>(3, RHICmdList, true)
260   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceRequests.AllocatedBytes())
261   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceResults.AllocatedBytes())
262   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraGPUDataInterfaceMemory, TraceCounts.AllocatedBytes())
264   Записывает в DummyDispatch.MaxTraces значение 0
265   Записывает в DummyDispatch.MaxRetraces значение 0
```

<a id="sym-369453"></a>

## FNiagaraAsyncGpuTraceHelper::GetDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 269 · function

```
const FNiagaraAsyncGpuTraceDispatchInfo & FNiagaraAsyncGpuTraceHelper::GetDispatch(FNiagaraDataInterfaceProxy * DispatchKey) const
```

Границы Ctags · строки 269–277

```
271 Объявляет — const FNiagaraAsyncGpuTraceDispatchInfo& Dispatch = Dispatches.FindChecked(DispatchKey);
274 Вызывает check(Dispatch.TraceRequests.IsValid())
276 Возвращает Dispatch
```

<a id="sym-369454"></a>

## FNiagaraAsyncGpuTraceHelper::GetDummyDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 279 · function

```
const FNiagaraAsyncGpuTraceDispatchInfo & FNiagaraAsyncGpuTraceHelper::GetDummyDispatch() const
```

Границы Ctags · строки 279–285

```
282 Вызывает check(DummyDispatch.TraceRequests.IsValid())
284 Возвращает DummyDispatch
```

<a id="sym-369455"></a>

## FNiagaraAsyncGpuTraceHelper::ResolveSupportedType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 287 · function

```
ENDICollisionQuery_AsyncGpuTraceProvider::Type FNiagaraAsyncGpuTraceHelper::ResolveSupportedType(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

AST · строки 287–290

```
289 Возвращает FNiagaraAsyncGpuTraceProvider::ResolveSupportedType(InType, GetDefault<UNiagaraSettings>()->NDICollisionQuery_AsyncGpuTraceProviderOrder)
```

<a id="sym-369456"></a>

## FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 292 · function

```
bool FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

AST · строки 292–295

```
294 Возвращает FNiagaraAsyncGpuTraceProvider::RequiresGlobalDistanceField(InType, GetDefault<UNiagaraSettings>()->NDICollisionQuery_AsyncGpuTraceProviderOrder)
```

<a id="sym-369457"></a>

## FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 297 · function

```
bool FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

AST · строки 297–300

```
299 Возвращает FNiagaraAsyncGpuTraceProvider::RequiresRayTracingScene(InType, GetDefault<UNiagaraSettings>()->NDICollisionQuery_AsyncGpuTraceProviderOrder)
```

<a id="sym-369458"></a>

## FNiagaraAsyncGpuTraceHelper::GetCollisionGroupHashMap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 302 · function

```
FNiagaraAsyncGpuTraceProvider::FCollisionGroupHashMap * FNiagaraAsyncGpuTraceHelper::GetCollisionGroupHashMap()
```

AST · строки 302–309

```
304 Ветка препроцессора — #if NIAGARA_ASYNC_GPU_TRACE_COLLISION_GROUPS
305   Возвращает CollisionGroupMap.Num() > 0 ? &CollisionGroupHashMapBuffer : nullptr
306   Ветка препроцессора — #else
307     Возвращает nullptr
```

<a id="sym-369459"></a>

## FNiagaraAsyncGpuTraceHelper::SetPrimitiveCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 312 · function

```
void FNiagaraAsyncGpuTraceHelper::SetPrimitiveCollisionGroup(FPrimitiveSceneInfo & Primitive,uint32 CollisionGroup)
```

AST · строки 312–316

```
314 Записывает в CollisionGroupMap.FindOrAdd(Primitive.PrimitiveComponentId) значение CollisionGroup
315 Записывает в bCollisionGroupMapDirty значение true
```

<a id="sym-369460"></a>

## FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 318 · function

```
void FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT(UPrimitiveComponent * Primitive,uint32 Group)
```

AST · строки 318–332

```
320 Вызывает check(IsInGameThread())
321 Если (Primitive == nullptr || Primitive->SceneProxy == nullptr)
323   Завершает вызов без значения
326 Вызывает ENQUEUE_RENDER_COMMAND(NiagaraSetPrimHWRTCollisionGroup)( [RT_Helper = this, Proxy = Primitive->SceneProxy, CollisionGroup = Group](FRHICommandListImmediate& RHICmdList) { check(Proxy); RT_Helper->SetPrimitiveCollisionGroup(*Proxy->GetPrimitiveSceneInfo(), CollisionGroup); })
```

<a id="sym-369461"></a>

## FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT::__anon2c7b2cce0302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 328 · function

```
FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT::__anon2c7b2cce0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [RT_Helper = this, Proxy = Primitive->SceneProxy, CollisionGroup = Group]
329 Вызывает check(Proxy)
330 Вызывает RT_Helper->SetPrimitiveCollisionGroup(*Proxy->GetPrimitiveSceneInfo(), CollisionGroup)
```

<a id="sym-369462"></a>

## FNiagaraAsyncGpuTraceHelper::AcquireGPURayTracedCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 334 · function

```
int32 FNiagaraAsyncGpuTraceHelper::AcquireGPURayTracedCollisionGroup_GT()
```

AST · строки 334–343

```
336 Вызывает check(IsInGameThread())
337 Если (FreeGPURayTracedCollisionGroups.Num() > 0)
339   Возвращает FreeGPURayTracedCollisionGroups.Pop()
342 Возвращает NumGPURayTracedCollisionGroups++
```

<a id="sym-369463"></a>

## FNiagaraAsyncGpuTraceHelper::ReleaseGPURayTracedCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 345 · function

```
void FNiagaraAsyncGpuTraceHelper::ReleaseGPURayTracedCollisionGroup_GT(int32 CollisionGroup)
```

AST · строки 345–349

```
347 Вызывает check(IsInGameThread())
348 Вызывает FreeGPURayTracedCollisionGroups.Add(CollisionGroup)
```

<a id="sym-369464"></a>

## FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.cpp, строка 351 · function

```
void FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied()
```

Выполняет присваивание bCollisionGroupMapDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в bCollisionGroupMapDirty значение true
```

<a id="sym-369465"></a>

## FNiagaraAsyncGpuTraceDispatchInfo::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 46 · function

```
bool FNiagaraAsyncGpuTraceDispatchInfo::IsValid() const
```

Результат определяет оператор > для левого операнда MaxTraces и правого операнда 0.

AST · строки 46–46

```
46 Возвращает MaxTraces > 0
```

<a id="sym-369466"></a>

## FNiagaraAsyncGpuTraceDispatchInfo::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 47 · function

```
void FNiagaraAsyncGpuTraceDispatchInfo::Reset()
```

AST · строки 47–55

```
49 Записывает в TraceRequests значение FNiagaraGpuScratchPadStructured<FNiagaraAsyncGpuTrace>::FAllocation()
50 Записывает в TraceResults значение FNiagaraGpuScratchPadStructured<FNiagaraAsyncGpuTraceResult>::FAllocation()
51 Записывает в TraceCounts значение FNiagaraGpuScratchPad::FAllocation()
52 Записывает в MaxTraces значение 0
53 Записывает в MaxRetraces значение 0
54 Записывает в ProviderType значение ENDICollisionQuery_AsyncGpuTraceProvider::Default
```

<a id="sym-369467"></a>

## FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 61 · prototype

```
FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper(EShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

[Разбор связанной реализации](symbols-0370.md#sym-369440)

<a id="sym-369468"></a>

## FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 62 · prototype

```
FNiagaraAsyncGpuTraceHelper::FNiagaraAsyncGpuTraceHelper()
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-369469"></a>

## FNiagaraAsyncGpuTraceHelper::~FNiagaraAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 63 · prototype

```
FNiagaraAsyncGpuTraceHelper::~FNiagaraAsyncGpuTraceHelper()
```

[Разбор связанной реализации](symbols-0370.md#sym-369442)

<a id="sym-369470"></a>

## FNiagaraAsyncGpuTraceHelper::Reset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 65 · prototype

```
void FNiagaraAsyncGpuTraceHelper::Reset()
```

[Разбор связанной реализации](symbols-0370.md#sym-369443)

<a id="sym-369471"></a>

## FNiagaraAsyncGpuTraceHelper::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 67 · prototype

```
void FNiagaraAsyncGpuTraceHelper::BeginFrame(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

[Разбор связанной реализации](symbols-0370.md#sym-369445)

<a id="sym-369472"></a>

## FNiagaraAsyncGpuTraceHelper::PostRenderOpaque

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 68 · prototype

```
void FNiagaraAsyncGpuTraceHelper::PostRenderOpaque(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI)
```

[Разбор связанной реализации](symbols-0370.md#sym-369446)

<a id="sym-369473"></a>

## FNiagaraAsyncGpuTraceHelper::EndFrame

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 69 · prototype

```
void FNiagaraAsyncGpuTraceHelper::EndFrame(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * Dispatcher,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI)
```

[Разбор связанной реализации](symbols-0370.md#sym-369449)

<a id="sym-369474"></a>

## FNiagaraAsyncGpuTraceHelper::AddToDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 72 · prototype

```
void FNiagaraAsyncGpuTraceHelper::AddToDispatch(FNiagaraDataInterfaceProxy * DispatchKey,uint32 MaxRays,int32 MaxRetraces,ENDICollisionQuery_AsyncGpuTraceProvider::Type ProviderType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369450)

Комментарий исходника

```
Accumulates ray requests from user DIs into single dispatches per DI.
```

<a id="sym-369475"></a>

## FNiagaraAsyncGpuTraceHelper::BuildDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 75 · prototype

```
void FNiagaraAsyncGpuTraceHelper::BuildDispatch(FRHICommandList & RHICmdList,FNiagaraDataInterfaceProxy * DispatchKey)
```

[Разбор связанной реализации](symbols-0370.md#sym-369451)

Комментарий исходника

```
Ensures that the final buffers for the provided proxy have been allocated.
```

<a id="sym-369476"></a>

## FNiagaraAsyncGpuTraceHelper::BuildDummyDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 78 · prototype

```
void FNiagaraAsyncGpuTraceHelper::BuildDummyDispatch(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-0370.md#sym-369452)

Комментарий исходника

```
Ensures that buffers for a dummy buffer have been allocated.
```

<a id="sym-369477"></a>

## FNiagaraAsyncGpuTraceHelper::GetDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 81 · prototype

```
const FNiagaraAsyncGpuTraceDispatchInfo & FNiagaraAsyncGpuTraceHelper::GetDispatch(FNiagaraDataInterfaceProxy * DispatchKey) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369453)

Комментарий исходника

```
Returns the final buffers for each DI for use in simulations and RT dispatches.
```

<a id="sym-369478"></a>

## FNiagaraAsyncGpuTraceHelper::GetDummyDispatch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 84 · prototype

```
const FNiagaraAsyncGpuTraceDispatchInfo & FNiagaraAsyncGpuTraceHelper::GetDummyDispatch() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369454)

Комментарий исходника

```
Returns a dummy dispatch to allow shaders to still bind to valid buffers.
```

<a id="sym-369479"></a>

## FNiagaraAsyncGpuTraceHelper::GetRayRequests

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 86 · function

```
FNiagaraGpuScratchPadStructured<FNiagaraAsyncGpuTrace> & FNiagaraAsyncGpuTraceHelper::GetRayRequests()
```

Границы Ctags · строки 86–86

```
86 Возвращает TraceRequests
```

<a id="sym-369480"></a>

## FNiagaraAsyncGpuTraceHelper::GetRayTraceIntersections

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 87 · function

```
FNiagaraGpuScratchPadStructured<FNiagaraAsyncGpuTraceResult> FNiagaraAsyncGpuTraceHelper::GetRayTraceIntersections()
```

AST · строки 87–87

```
87 Возвращает TraceResults
```

<a id="sym-369481"></a>

## FNiagaraAsyncGpuTraceHelper::GetTraceCounts

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 88 · function

```
FNiagaraGpuScratchPad FNiagaraAsyncGpuTraceHelper::GetTraceCounts()
```

AST · строки 88–88

```
88 Возвращает TraceCounts
```

<a id="sym-369482"></a>

## FNiagaraAsyncGpuTraceHelper::ResolveSupportedType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 90 · prototype

```
ENDICollisionQuery_AsyncGpuTraceProvider::Type FNiagaraAsyncGpuTraceHelper::ResolveSupportedType(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369455)

<a id="sym-369483"></a>

## FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 91 · prototype

```
bool FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369456)

<a id="sym-369484"></a>

## FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 92 · prototype

```
bool FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene(ENDICollisionQuery_AsyncGpuTraceProvider::Type InType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369457)

<a id="sym-369485"></a>

## FNiagaraAsyncGpuTraceHelper::SetPrimitiveCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 96 · prototype

```
void FNiagaraAsyncGpuTraceHelper::SetPrimitiveCollisionGroup(FPrimitiveSceneInfo & Primitive,uint32 CollisionGroup)
```

[Разбор связанной реализации](symbols-0370.md#sym-369459)

Комментарий исходника

```
Adds a primitive to a collision group. This data is sent to the GPU on the start of the next frame.
```

<a id="sym-369486"></a>

## FNiagaraAsyncGpuTraceHelper::UpdateCollisionGroupMap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 99 · prototype

```
void FNiagaraAsyncGpuTraceHelper::UpdateCollisionGroupMap(FRHICommandList & RHICmdList,FScene * Scene,ERHIFeatureLevel::Type FeatureLevel)
```

Комментарий исходника

```
Pushes cpu side copy of the collision group map to the GPU.
```

<a id="sym-369487"></a>

## FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 103 · prototype

```
void FNiagaraAsyncGpuTraceHelper::SetPrimitiveRayTracingCollisionGroup_GT(UPrimitiveComponent * Primitive,uint32 Group)
```

[Разбор связанной реализации](symbols-0370.md#sym-369460)

Комментарий исходника

```
Set of functions for managing, from the game thread, the creation and assignment of collision groups; currently
only supported with ray traced collisions
```

<a id="sym-369488"></a>

## FNiagaraAsyncGpuTraceHelper::AcquireGPURayTracedCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 104 · prototype

```
int32 FNiagaraAsyncGpuTraceHelper::AcquireGPURayTracedCollisionGroup_GT()
```

[Разбор связанной реализации](symbols-0370.md#sym-369462)

<a id="sym-369489"></a>

## FNiagaraAsyncGpuTraceHelper::ReleaseGPURayTracedCollisionGroup_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 105 · prototype

```
void FNiagaraAsyncGpuTraceHelper::ReleaseGPURayTracedCollisionGroup_GT(int32 CollisionGroup)
```

[Разбор связанной реализации](symbols-0370.md#sym-369463)

<a id="sym-369490"></a>

## FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 107 · prototype

```
void FNiagaraAsyncGpuTraceHelper::OnPrimitiveGPUSceneInstancesDirtied()
```

[Разбор связанной реализации](symbols-0370.md#sym-369464)

<a id="sym-369491"></a>

## FNiagaraAsyncGpuTraceHelper::GetTraceProvider

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 134 · prototype

```
FNiagaraAsyncGpuTraceProvider * FNiagaraAsyncGpuTraceHelper::GetTraceProvider(ENDICollisionQuery_AsyncGpuTraceProvider::Type ProviderType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369447)

<a id="sym-369492"></a>

## FNiagaraAsyncGpuTraceHelper::InitProviders

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 135 · prototype

```
void FNiagaraAsyncGpuTraceHelper::InitProviders(FNiagaraGpuComputeDispatchInterface * Dispatcher)
```

[Разбор связанной реализации](symbols-0370.md#sym-369444)

<a id="sym-369493"></a>

## FNiagaraAsyncGpuTraceHelper::GetCollisionGroupHashMap

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraAsyncGpuTraceHelper.h, строка 137 · prototype

```
FNiagaraAsyncGpuTraceProvider::FCollisionGroupHashMap * FNiagaraAsyncGpuTraceHelper::GetCollisionGroupHashMap()
```

[Разбор связанной реализации](symbols-0370.md#sym-369458)

<a id="sym-369494"></a>

## UNiagaraBakerOutput::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 18 · function

```
FString UNiagaraBakerOutput::MakeOutputName() const
```

AST · строки 18–21

```
20 Возвращает SanitizeOutputName(GetFName().ToString())
```

<a id="sym-369495"></a>

## UNiagaraBakerOutput::SanitizeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 23 · function

```
FString UNiagaraBakerOutput::SanitizeOutputName(FString Name)
```

AST · строки 23–44

```
25 Объявляет — FString OutName;
26 Вызывает OutName.Reserve(Name.Len())
27 Перебор — for ( TCHAR ch : Name )
29   Выбор ветви — switch (ch)
31     Ветка TCHAR(' ')
32     Ветка TCHAR(';')
33     Ветка TCHAR(':')
34     Ветка TCHAR(',')
35       Записывает в ch значение TCHAR('_')
36       Выходит из ближайшего цикла или switch — break;
37     Ветка default
38       Выходит из ближайшего цикла или switch — break;
40   Вызывает OutName.AppendChar(ch)
43 Возвращает OutName
```

<a id="sym-369496"></a>

## UNiagaraBakerOutput::FindWarnings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 47 · function

```
void UNiagaraBakerOutput::FindWarnings(TArray<FText> & OutWarnings) const
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-369497"></a>

## UNiagaraBakerOutput::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 51 · function

```
FString UNiagaraBakerOutput::GetAssetPath(FString PathFormat,int32 FrameIndex) const
```

AST · строки 51–66

```
53 Объявляет — UNiagaraSystem* NiagaraSystem = GetTypedOuter<UNiagaraSystem>();
54 Вызывает check(NiagaraSystem)
56 Объявляет — const TMap<FString, FStringFormatArg> PathFormatArgs = { {TEXT("AssetFolder"), FString(FPathViews::GetPath(NiagaraSystem->GetPathName()))}, {TEXT("AssetName"), NiagaraSystem->GetName()}, {TEXT("OutputName"), SanitizeOutputName(OutputName)}, {TEXT("FrameIndex"), FString::Printf(TEXT("%03d"), FrameIndex)}, };
63 Объявляет — FString AssetPath = FString::Format(*PathFormat, PathFormatArgs);
64 Вызывает AssetPath.ReplaceInline(TEXT("//"), TEXT("/"))
65 Возвращает AssetPath
```

<a id="sym-369498"></a>

## UNiagaraBakerOutput::GetAssetFolder

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 68 · function

```
FString UNiagaraBakerOutput::GetAssetFolder(FString PathFormat,int32 FrameIndex) const
```

AST · строки 68–72

```
70 Объявляет — const FString AssetPath = GetAssetPath(PathFormat, FrameIndex);
71 Возвращает FString(FPathViews::GetPath(AssetPath))
```

<a id="sym-369499"></a>

## UNiagaraBakerOutput::GetExportPath

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 74 · function

```
FString UNiagaraBakerOutput::GetExportPath(FString PathFormat,int32 FrameIndex) const
```

AST · строки 74–90

```
76 Объявляет — UNiagaraSystem* NiagaraSystem = GetTypedOuter<UNiagaraSystem>();
77 Вызывает check(NiagaraSystem)
79 Объявляет — const TMap<FString, FStringFormatArg> PathFormatArgs = { {TEXT("SavedDir"), FPaths::ProjectSavedDir()}, {TEXT("ProjectDir"), FPaths::GetProjectFilePath()}, {TEXT("AssetName"), NiagaraSystem->GetName()}, {TEXT("OutputName"), SanitizeOutputName(OutputName)}, {TEXT("FrameIndex"), FString::Printf(TEXT("%03d"), FrameIndex)}, };
87 Объявляет — FString ExportPath = FString::Format(*PathFormat, PathFormatArgs);
88 Вызывает ExportPath.ReplaceInline(TEXT("//"), TEXT("/"))
89 Возвращает FPaths::ConvertRelativePathToFull(ExportPath)
```

<a id="sym-369500"></a>

## UNiagaraBakerOutput::GetExportFolder

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 92 · function

```
FString UNiagaraBakerOutput::GetExportFolder(FString PathFormat,int32 FrameIndex) const
```

AST · строки 92–96

```
94 Объявляет — const FString AssetPath = GetExportPath(PathFormat, FrameIndex);
95 Возвращает FString(FPathViews::GetPath(AssetPath))
```

<a id="sym-369501"></a>

## UNiagaraBakerOutput::GetOrCreateAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 98 · function

```
UObject * UNiagaraBakerOutput::GetOrCreateAsset(const FString & PackagePath,UClass * ObjectClass,UClass * FactoryClass)
```

AST · строки 98–127

```
101 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
102 Объявляет — TArray<FAssetData> FoundAssets;
103 Если (AssetRegistry->GetAssetsByPackageName(FName(PackagePath), FoundAssets))
105   Если (FoundAssets.Num() > 0)
107     Если (UObject* ExistingOject = StaticLoadObject(ObjectClass, nullptr, *PackagePath))
109       Возвращает ExistingOject
113     Объявляет — FText ErrorMessage = FText::Format( NSLOCTEXT("NiagarBaker", "GetOrCreateAsset_PackageExistsOfWrongType", "Could not bake asset '{0}' as package exists but is not a {1}.\nPlease delete the asset or the output to a different location."), FText::FromString(PackagePath), FText::FromName(ObjectClass->GetFName()) );
118     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
119     Возвращает nullptr
124 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
125 Объявляет — UFactory* NewFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClass);
126 Возвращает AssetTools.CreateAsset(FString(FPathViews::GetCleanFilename(PackagePath)), FString(FPathViews::GetPath(PackagePath)), ObjectClass, NewFactory)
```

<a id="sym-369502"></a>

## UNiagaraBakerOutput::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutput.cpp, строка 130 · function

```
void UNiagaraBakerOutput::PostInitProperties()
```

AST · строки 130–135

```
132 Вызывает Super::PostInitProperties()
134 Записывает в OutputName значение MakeOutputName()
```

<a id="sym-369503"></a>

## UNiagaraBakerOutputSimCache::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSimCache.cpp, строка 7 · function

```
bool UNiagaraBakerOutputSimCache::Equals(const UNiagaraBakerOutput & OtherBase) const
```

AST · строки 7–12

```
9 Объявляет — const UNiagaraBakerOutputSimCache& Other = *CastChecked<UNiagaraBakerOutputSimCache>(&OtherBase);
10 Возвращает Super::Equals(Other)
```

<a id="sym-369504"></a>

## UNiagaraBakerOutputSimCache::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSimCache.cpp, строка 15 · function

```
FString UNiagaraBakerOutputSimCache::MakeOutputName() const
```

AST · строки 15–18

```
17 Возвращает FString::Printf(TEXT("SimCache_%d"), GetFName().GetNumber())
```

<a id="sym-369505"></a>

## UNiagaraBakerOutputSimCache::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSimCache.cpp, строка 22 · function

```
void UNiagaraBakerOutputSimCache::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369506"></a>

## UNiagaraBakerOutputSparseVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSparseVolumeTexture.cpp, строка 7 · function

```
bool UNiagaraBakerOutputSparseVolumeTexture::Equals(const UNiagaraBakerOutput & OtherBase) const
```

AST · строки 7–19

```
9 Объявляет — const UNiagaraBakerOutputSparseVolumeTexture& Other = *CastChecked<UNiagaraBakerOutputSparseVolumeTexture>(&OtherBase);
10 Возвращает Super::Equals(Other) && SourceBinding.SourceName == Other.SourceBinding.SourceName && VolumeWorldSpaceSizeBinding == Other.VolumeWorldSpaceSizeBinding && SparseVolumeTextureAssetPathFormat == Other.SparseVolumeTextureAssetPathFormat && bEnableLoopedOutput == Other.bEnableLoopedOutput && LoopedSparseVolumeTextureAssetPathFormat == Other.LoopedSparseVolumeTextureAssetPathFormat && StartTime == Other.StartTime && BlendDuration == Other.BlendDuration
```

<a id="sym-369507"></a>

## UNiagaraBakerOutputSparseVolumeTexture::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSparseVolumeTexture.cpp, строка 22 · function

```
FString UNiagaraBakerOutputSparseVolumeTexture::MakeOutputName() const
```

AST · строки 22–25

```
24 Возвращает FString::Printf(TEXT("SparseVolume_%d"), GetFName().GetNumber())
```

<a id="sym-369508"></a>

## UNiagaraBakerOutputSparseVolumeTexture::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputSparseVolumeTexture.cpp, строка 29 · function

```
void UNiagaraBakerOutputSparseVolumeTexture::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369509"></a>

## UNiagaraBakerOutputStaticMesh::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputStaticMesh.cpp, строка 7 · function

```
bool UNiagaraBakerOutputStaticMesh::Equals(const UNiagaraBakerOutput & OtherBase) const
```

AST · строки 7–12

```
9 Объявляет — const UNiagaraBakerOutputStaticMesh& Other = *CastChecked<UNiagaraBakerOutputStaticMesh>(&OtherBase);
10 Возвращает Super::Equals(Other)
```

<a id="sym-369510"></a>

## UNiagaraBakerOutputStaticMesh::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputStaticMesh.cpp, строка 15 · function

```
FString UNiagaraBakerOutputStaticMesh::MakeOutputName() const
```

AST · строки 15–18

```
17 Возвращает FString::Printf(TEXT("StaticMesh_%d"), GetFName().GetNumber())
```

<a id="sym-369511"></a>

## UNiagaraBakerOutputStaticMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputStaticMesh.cpp, строка 22 · function

```
void UNiagaraBakerOutputStaticMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369512"></a>

## UNiagaraBakerOutputTexture2D::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputTexture2D.cpp, строка 10 · function

```
bool UNiagaraBakerOutputTexture2D::Equals(const UNiagaraBakerOutput & OtherBase) const
```

AST · строки 10–21

```
12 Объявляет — const UNiagaraBakerOutputTexture2D& Other = *CastChecked<UNiagaraBakerOutputTexture2D>(&OtherBase);
13 Возвращает Super::Equals(Other) && SourceBinding.SourceName == Other.SourceBinding.SourceName && bGenerateAtlas == Other.bGenerateAtlas && bGenerateFrames == Other.bGenerateFrames && bExportFrames == Other.bExportFrames && FrameSize == Other.FrameSize && AtlasTextureSize == Other.AtlasTextureSize
```

<a id="sym-369513"></a>

## UNiagaraBakerOutputTexture2D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputTexture2D.cpp, строка 23 · function

```
void UNiagaraBakerOutputTexture2D::PostInitProperties()
```

AST · строки 23–32

```
25 Вызывает Super::PostInitProperties()
27 Если ( UNiagaraBakerSettings* BakerSettings = GetTypedOuter<UNiagaraBakerSettings>() )
29   Записывает в AtlasTextureSize.X значение FrameSize.X * BakerSettings->FramesPerDimension.X
30   Записывает в AtlasTextureSize.Y значение FrameSize.Y * BakerSettings->FramesPerDimension.Y
```

<a id="sym-369514"></a>

## UNiagaraBakerOutputTexture2D::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputTexture2D.cpp, строка 35 · function

```
FString UNiagaraBakerOutputTexture2D::MakeOutputName() const
```

AST · строки 35–38

```
37 Возвращает FString::Printf(TEXT("Texture2D_%d"), GetFName().GetNumber())
```

<a id="sym-369515"></a>

## UNiagaraBakerOutputTexture2D::FindWarnings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputTexture2D.cpp, строка 40 · function

```
void UNiagaraBakerOutputTexture2D::FindWarnings(TArray<FText> & OutWarnings) const
```

AST · строки 40–58

```
42 Если ( bGenerateAtlas )
44   Если (const UNiagaraBakerSettings* BakerSettings = GetTypedOuter<UNiagaraBakerSettings>())
46     Объявляет — const FIntPoint ExpectedAtlasSize(FrameSize.X * BakerSettings->FramesPerDimension.X, FrameSize.Y * BakerSettings->FramesPerDimension.Y);
47     Если ( (AtlasTextureSize.X != ExpectedAtlasSize.X) || (AtlasTextureSize.Y != ExpectedAtlasSize.Y) )
49       Вызывает OutWarnings.Emplace( FText::Format(LOCTEXT("TextureSizeWarningFormat", "Output '{0}' expect atlas size ({1} x {2}) does not match atlas size ({3} x {4}), this can result in jitter on the flipbook if not taken into account"), FText::FromString(OutputName), ExpectedAtlasSize.X, ExpectedAtlasSize.Y, AtlasTextureSize.X, AtlasTextureSize.Y ))
```

<a id="sym-369516"></a>

## UNiagaraBakerOutputTexture2D::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputTexture2D.cpp, строка 62 · function

```
void UNiagaraBakerOutputTexture2D::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–94

```
64 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
66 Объявляет — UNiagaraBakerSettings* Settings = GetTypedOuter<UNiagaraBakerSettings>();
67 Если ( !ensure(Settings) )
69   Завершает вызов без значения
72 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
73 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
75 Если ( MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputTexture2D, FrameSize) )
77   Записывает в FrameSize.X значение FMath::Max(FrameSize.X, 1)
78   Записывает в FrameSize.Y значение FMath::Max(FrameSize.Y, 1)
79   Записывает в AtlasTextureSize.X значение FrameSize.X * Settings->FramesPerDimension.X
80   Записывает в AtlasTextureSize.Y значение FrameSize.Y * Settings->FramesPerDimension.Y
82 Иначе
82   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputTexture2D, AtlasTextureSize))
84     Записывает в AtlasTextureSize.X значение FMath::Max(AtlasTextureSize.X, 1)
85     Записывает в AtlasTextureSize.Y значение FMath::Max(AtlasTextureSize.Y, 1)
86     Записывает в FrameSize.X значение FMath::DivideAndRoundDown(AtlasTextureSize.X, Settings->FramesPerDimension.X)
87     Записывает в FrameSize.Y значение FMath::DivideAndRoundDown(AtlasTextureSize.Y, Settings->FramesPerDimension.Y)
89   Иначе
89     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerSettings, FramesPerDimension))
91       Записывает в FrameSize.X значение FMath::DivideAndRoundDown(AtlasTextureSize.X, Settings->FramesPerDimension.X)
92       Записывает в FrameSize.Y значение FMath::DivideAndRoundDown(AtlasTextureSize.Y, Settings->FramesPerDimension.Y)
```

<a id="sym-369517"></a>

## UNiagaraBakerOutputVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputVolumeTexture.cpp, строка 7 · function

```
bool UNiagaraBakerOutputVolumeTexture::Equals(const UNiagaraBakerOutput & OtherBase) const
```

AST · строки 7–18

```
9 Объявляет — const UNiagaraBakerOutputVolumeTexture& Other = *CastChecked<UNiagaraBakerOutputVolumeTexture>(&OtherBase);
10 Возвращает Super::Equals(Other) && SourceBinding.SourceName == Other.SourceBinding.SourceName
```

<a id="sym-369518"></a>

## UNiagaraBakerOutputVolumeTexture::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputVolumeTexture.cpp, строка 21 · function

```
FString UNiagaraBakerOutputVolumeTexture::MakeOutputName() const
```

AST · строки 21–24

```
23 Возвращает FString::Printf(TEXT("Volume_%d"), GetFName().GetNumber())
```

<a id="sym-369519"></a>

## UNiagaraBakerOutputVolumeTexture::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerOutputVolumeTexture.cpp, строка 28 · function

```
void UNiagaraBakerOutputVolumeTexture::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369520"></a>

## UNiagaraBakerSettings::UNiagaraBakerSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 16 · function

```
UNiagaraBakerSettings::UNiagaraBakerSettings(const FObjectInitializer & Init)
```

AST · строки 16–41

```
17 Инициализирует — : Super(Init)
19 Записывает в bLockToSimulationFrameRate значение false
20 Записывает в bPreviewLooping значение true
21 Записывает в bRenderComponentOnly значение true
22 Записывает в bPreviewLoopedOutput значение true
23 Вызывает Outputs.Add(Init.CreateDefaultSubobject<UNiagaraBakerOutputTexture2D>(this, "DefaultOutput"))
26 Вызывает CameraSettings.AddDefaulted(int(ENiagaraBakerViewMode::Num))
27 Цикл — for (int i=0; i < int(ENiagaraBakerViewMode::Num); ++i)
29   Записывает в CameraSettings[i].ViewMode значение ENiagaraBakerViewMode(i)
30   Вызывает CameraSettings[i].ResetToDefault()
34 Цикл — for ( int i=0; i < (int)ENiagaraBakerViewMode::Num; ++i )
36   Записывает в CameraViewportLocation_DEPRECATED[i] значение FVector::ZeroVector
37   Записывает в CameraViewportRotation_DEPRECATED[i] значение FRotator::ZeroRotator
39 Записывает в CameraViewportLocation_DEPRECATED[(int)ENiagaraBakerViewMode::Perspective] значение FVector(0.0f, -200.0f, 0.0f)
40 Записывает в CameraViewportRotation_DEPRECATED[(int)ENiagaraBakerViewMode::Perspective] значение FRotator(180.0f, 0.0f, 90.0f)
```

<a id="sym-369521"></a>

## UNiagaraBakerSettings::Equals

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 43 · function

```
bool UNiagaraBakerSettings::Equals(const UNiagaraBakerSettings & Other) const
```

AST · строки 43–75

```
45 Объявляет — auto OutputsEquals = [&]() -> bool { if (Outputs.Num() != Other.Outputs.Num()) { return false; } for (int i = 0; i < Outputs.Num(); ++i) { if ((Outputs[i]->GetClass() != Other.Outputs[i]->GetClass()) || (Outputs[i]->Equals(*Other.Outputs[i]) == false) ) { return false; } } return true; };
64 Возвращает CameraSettings == Other.CameraSettings && CurrentCameraIndex == Other.CurrentCameraIndex && OutputsEquals() && FMath::IsNearlyEqual(StartSeconds, Other.StartSeconds) && FMath::IsNearlyEqual(DurationSeconds, Other.DurationSeconds) && FramesPerSecond == Other.FramesPerSecond && FramesPerDimension == Other.FramesPerDimension && bPreviewLooping == Other.bPreviewLooping && bRenderComponentOnly == Other.bRenderComponentOnly && bPreviewLoopedOutput == Other.bPreviewLoopedOutput
```

<a id="sym-369522"></a>

## UNiagaraBakerSettings::Equals::__anon436c28cb0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 47 · function

```
bool UNiagaraBakerSettings::Equals::__anon436c28cb0102()
```

Лямбда AST · строки 47–62

```
46 Захват лямбды — [&]
48 Если (Outputs.Num() != Other.Outputs.Num())
50   Возвращает false
53 Цикл — for (int i = 0; i < Outputs.Num(); ++i)
55   Если ((Outputs[i]->GetClass() != Other.Outputs[i]->GetClass()) || (Outputs[i]->Equals(*Other.Outputs[i]) == false) )
58     Возвращает false
61 Возвращает true
```

<a id="sym-369523"></a>

## UNiagaraBakerSettings::GetCameraLocation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 77 · function

```
FVector UNiagaraBakerSettings::GetCameraLocation() const
```

AST · строки 77–89

```
79 Объявляет — const FNiagaraBakerCameraSettings& CurrentCamera = GetCurrentCamera();
80 Если (CurrentCamera.IsPerspective())
82   Объявляет — const FVector OrbitOffset = CurrentCamera.ViewportRotation.RotateVector(FVector(0.0f, 0.0f, CurrentCamera.OrbitDistance));
83   Возвращает CurrentCamera.ViewportLocation - OrbitOffset
85 Иначе
87   Возвращает CurrentCamera.ViewportLocation
```

<a id="sym-369524"></a>

## UNiagaraBakerSettings::GetCameraRotation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 91 · function

```
FRotator UNiagaraBakerSettings::GetCameraRotation() const
```

AST · строки 91–94

```
93 Возвращает GetCurrentCamera().ViewportRotation
```

<a id="sym-369525"></a>

## UNiagaraBakerSettings::GetViewportMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 96 · function

```
FMatrix UNiagaraBakerSettings::GetViewportMatrix() const
```

AST · строки 96–109

```
98 Выбор ветви — switch (GetCurrentCamera().ViewMode)
100   Ветка ENiagaraBakerViewMode::OrthoFront
100     Возвращает FMatrix(-FVector::ZAxisVector, -FVector::XAxisVector, FVector::YAxisVector, FVector::ZeroVector)
101   Ветка ENiagaraBakerViewMode::OrthoBack
101     Возвращает FMatrix( FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, FVector::ZeroVector)
102   Ветка ENiagaraBakerViewMode::OrthoLeft
102     Возвращает FMatrix(-FVector::XAxisVector, FVector::ZAxisVector, FVector::YAxisVector, FVector::ZeroVector)
103   Ветка ENiagaraBakerViewMode::OrthoRight
103     Возвращает FMatrix( FVector::XAxisVector, -FVector::ZAxisVector, FVector::YAxisVector, FVector::ZeroVector)
104   Ветка ENiagaraBakerViewMode::OrthoTop
104     Возвращает FMatrix( FVector::XAxisVector, -FVector::YAxisVector, -FVector::ZAxisVector, FVector::ZeroVector)
105   Ветка ENiagaraBakerViewMode::OrthoBottom
105     Возвращает FMatrix(-FVector::XAxisVector, -FVector::YAxisVector, FVector::ZAxisVector, FVector::ZeroVector)
107   Ветка default
107     Возвращает FMatrix::Identity
```

<a id="sym-369526"></a>

## UNiagaraBakerSettings::GetViewMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 111 · function

```
FMatrix UNiagaraBakerSettings::GetViewMatrix() const
```

AST · строки 111–114

```
113 Возвращает FInverseRotationMatrix(GetCameraRotation()) * GetViewportMatrix()
```

<a id="sym-369527"></a>

## UNiagaraBakerSettings::GetProjectionMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 116 · function

```
FMatrix UNiagaraBakerSettings::GetProjectionMatrix() const
```

AST · строки 116–131

```
118 Объявляет — const FNiagaraBakerCameraSettings& CurrentCamera = GetCurrentCamera();
119 Объявляет — const float AspectRatioY = CurrentCamera.bUseAspectRatio ? CurrentCamera.AspectRatio : 1.0f;
120 Если (CurrentCamera.ViewMode == ENiagaraBakerViewMode::Perspective)
122   Объявляет — const float HalfXFOV = FMath::DegreesToRadians(CurrentCamera.FOV) * 0.5f;
123   Объявляет — const float HalfYFOV = FMath::Atan(FMath::Tan(HalfXFOV) / AspectRatioY);
124   Возвращает FReversedZPerspectiveMatrix(HalfXFOV, HalfYFOV, 1.0f, 1.0, GNearClippingPlane, GNearClippingPlane)
126 Иначе
128   Объявляет — const FMatrix::FReal ZRange = UE_OLD_WORLD_MAX;
129   Возвращает FReversedZOrthoMatrix(CurrentCamera.OrthoWidth / 2.0f, CurrentCamera.OrthoWidth * AspectRatioY / 2.0f, 0.5f / ZRange, ZRange)
```

<a id="sym-369528"></a>

## UNiagaraBakerSettings::GetOutputNumFrames

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 133 · function

```
int UNiagaraBakerSettings::GetOutputNumFrames(UNiagaraBakerOutput * BakerOutput) const
```

AST · строки 133–136

```
135 Возвращает FramesPerDimension.X * FramesPerDimension.Y
```

<a id="sym-369529"></a>

## UNiagaraBakerSettings::GetOutputFrameIndices

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 138 · function

```
FNiagaraBakerOutputFrameIndices UNiagaraBakerSettings::GetOutputFrameIndices(UNiagaraBakerOutput * BakerOutput,float RelativeTime) const
```

AST · строки 138–151

```
140 Объявляет — FNiagaraBakerOutputFrameIndices DisplayInfo;
141 Записывает в DisplayInfo.NumFrames значение GetOutputNumFrames(BakerOutput)
142 Записывает в DisplayInfo.NormalizedTime значение FMath::Max(RelativeTime / DurationSeconds, 0.0f)
143 Записывает в DisplayInfo.NormalizedTime значение bPreviewLooping ? FMath::Fractional(DisplayInfo.NormalizedTime) : FMath::Min(DisplayInfo.NormalizedTime, 0.9999f)
145 Объявляет — const float FrameTime = DisplayInfo.NormalizedTime * float(DisplayInfo.NumFrames);
146 Записывает в DisplayInfo.FrameIndexA значение FMath::FloorToInt(FrameTime)
147 Записывает в DisplayInfo.FrameIndexB значение bPreviewLooping ? (DisplayInfo.FrameIndexA + 1) % DisplayInfo.NumFrames : FMath::Min(DisplayInfo.FrameIndexA + 1, DisplayInfo.NumFrames - 1)
148 Записывает в DisplayInfo.Interp значение FrameTime - float(DisplayInfo.FrameIndexA)
150 Возвращает DisplayInfo
```

<a id="sym-369530"></a>

## UNiagaraBakerSettings::GetOutputNumFrames

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 153 · function

```
int UNiagaraBakerSettings::GetOutputNumFrames(int OutputIndex) const
```

AST · строки 153–156

```
155 Возвращает Outputs.IsValidIndex(OutputIndex) ? GetOutputNumFrames(Outputs[OutputIndex]) : 0
```

<a id="sym-369531"></a>

## UNiagaraBakerSettings::GetOutputFrameIndices

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 158 · function

```
FNiagaraBakerOutputFrameIndices UNiagaraBakerSettings::GetOutputFrameIndices(int OutputIndex,float RelativeTime) const
```

AST · строки 158–161

```
160 Возвращает Outputs.IsValidIndex(OutputIndex) ? GetOutputFrameIndices(Outputs[OutputIndex], RelativeTime) : FNiagaraBakerOutputFrameIndices()
```

<a id="sym-369532"></a>

## UNiagaraBakerSettings::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 163 · function

```
void UNiagaraBakerSettings::PostLoad()
```

AST · строки 163–227

```
165 Вызывает Super::PostLoad()
167 Объявляет — const int32 NiagaraVersion = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
169 Если ( OutputTextures_DEPRECATED.Num() > 0 )
171   Вызывает Outputs.Empty()
172   Перебор — for (FNiagaraBakerTextureSettings& Texture : OutputTextures_DEPRECATED)
174     Объявляет — UNiagaraBakerOutputTexture2D* NewOutput = NewObject<UNiagaraBakerOutputTexture2D>(this);
175     Записывает в NewOutput->SourceBinding значение Texture.SourceBinding
177     Если ( Texture.bUseFrameSize )
179       Записывает в NewOutput->FrameSize значение Texture.FrameSize
180       Записывает в NewOutput->AtlasTextureSize значение FIntPoint(Texture.FrameSize.X * FramesPerDimension.X, Texture.FrameSize.Y * FramesPerDimension.Y)
182     Иначе
184       Записывает в NewOutput->FrameSize значение FIntPoint(Texture.TextureSize.X / FramesPerDimension.X, Texture.TextureSize.Y / FramesPerDimension.Y)
185       Записывает в NewOutput->AtlasTextureSize значение Texture.TextureSize
188     Если (!Texture.OutputName.IsNone())
190       Объявляет — const FString OutputName = Texture.OutputName.ToString();
191       Если (OutputName.Len() > 0)
193         Записывает в NewOutput->OutputName значение OutputName
197     Если ( Texture.GeneratedTexture )
199       Записывает в NewOutput->AtlasAssetPathFormat значение Texture.GeneratedTexture->GetPackage()->GetPathName()
202     Вызывает Outputs.Add(NewOutput)
205   Вызывает OutputTextures_DEPRECATED.Empty()
208 Если (NiagaraVersion < FNiagaraCustomVersion::AddBakerCameraBookmarks)
210   Цикл — for ( int32 i=0; i < int(ENiagaraBakerViewMode::Num); ++i )
212     Записывает в CameraSettings[i].ViewMode значение ENiagaraBakerViewMode(i)
213     Записывает в CameraSettings[i].ViewportLocation значение CameraViewportLocation_DEPRECATED[i]
214     Записывает в CameraSettings[i].ViewportRotation значение CameraViewportRotation_DEPRECATED[i]
215     Записывает в CameraSettings[i].OrbitDistance значение CameraOrbitDistance_DEPRECATED
216     Записывает в CameraSettings[i].FOV значение CameraFOV_DEPRECATED
217     Записывает в CameraSettings[i].OrthoWidth значение CameraOrthoWidth_DEPRECATED
218     Записывает в CameraSettings[i].bUseAspectRatio значение bUseCameraAspectRatio_DEPRECATED
219     Записывает в CameraSettings[i].AspectRatio значение CameraAspectRatio_DEPRECATED
221   Записывает в CurrentCameraIndex значение int(CameraViewportMode_DEPRECATED)
226 Вызывает Outputs.Remove(nullptr)
```

<a id="sym-369533"></a>

## UNiagaraBakerSettings::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 230 · function

```
void UNiagaraBakerSettings::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 230–234

```
232 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
233 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraBakerOutputTexture2D::StaticClass()))
```

<a id="sym-369534"></a>

## UNiagaraBakerSettings::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraBakerSettings.cpp, строка 238 · function

```
void UNiagaraBakerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 238–248

```
240 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
241 Перебор — for ( UNiagaraBakerOutput* Output : Outputs )
243   Если (Output)
245     Вызывает Output->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369535"></a>

## FNiagaraDICollisionQueryBatch::DispatchQueries

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCollision.cpp, строка 26 · function

```
void FNiagaraDICollisionQueryBatch::DispatchQueries()
```

AST · строки 26–59

```
28 Вызывает check(IsInGameThread())
29 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_Collision)
32 Вызывает FlipBuffers()
35 Если (CollisionWorld)
37   Объявляет — const int32 ReadBufferIdx = GetReadBufferIdx();
38   Объявляет — const int32 TraceCount = CollisionTraces[ReadBufferIdx].Num();
39   Если (TraceCount > 0)
41     Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraCollision)
43     Цикл — for (int32 TraceIt = 0; TraceIt < TraceCount; ++TraceIt)
45       Объявляет — FNiagaraCollisionTrace& CollisionTrace = CollisionTraces[ReadBufferIdx][TraceIt];
47       Записывает в CollisionTrace.CollisionTraceHandle значение CollisionWorld->AsyncLineTraceByChannel( EAsyncTraceType::Single, CollisionTrace.StartPos, CollisionTrace.EndPos, CollisionTrace.Channel, CollisionTrace.CollisionQueryParams, FCollisionResponseParams::DefaultResponseParam, nullptr, TraceIt)
```

<a id="sym-369536"></a>

## FNiagaraDICollisionQueryBatch::CollectResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCollision.cpp, строка 61 · function

```
void FNiagaraDICollisionQueryBatch::CollectResults()
```

AST · строки 61–112

```
63 Вызывает check(IsInGameThread())
64 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_Collision)
67 Если (CollisionWorld)
69   Объявляет — const int32 ReadBufferIdx = GetReadBufferIdx();
70   Объявляет — const int32 TraceCount = CollisionTraces[ReadBufferIdx].Num();
71   Если (TraceCount > 0 )
73     Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraCollision)
75     Вызывает CollisionResults.Reset(TraceCount)
77     Цикл — for (int32 TraceIt = 0; TraceIt < TraceCount; ++TraceIt)
79       Объявляет — FNiagaraCollisionTrace& CollisionTrace = CollisionTraces[ReadBufferIdx][TraceIt];
81       Объявляет — FTraceDatum TraceResult;
82       Объявляет — const bool TraceReady = CollisionWorld->QueryTraceData(CollisionTrace.CollisionTraceHandle, TraceResult);
84       Если (TraceReady && TraceResult.OutHits.Num())
86         Объявляет — FHitResult* Hit = FHitResult::GetFirstBlockingHit(TraceResult.OutHits);
87         Если (Hit && Hit->bBlockingHit)
89           Записывает в CollisionTrace.HitIndex значение CollisionResults.AddUninitialized()
90           Объявляет — FNiagaraDICollsionQueryResult& Result = CollisionResults[CollisionTrace.HitIndex];
92           Записывает в Result.IsInsideMesh значение Hit->bStartPenetrating
93           Записывает в Result.CollisionPos значение Hit->ImpactPoint
94           Записывает в Result.CollisionNormal значение Hit->ImpactNormal
95           Если (Hit->PhysMaterial.IsValid())
97             Записывает в Result.PhysicalMaterialIdx значение Hit->PhysMaterial->SurfaceType.GetValue()
98             Записывает в Result.Friction значение Hit->PhysMaterial->Friction
99             Записывает в Result.Restitution значение Hit->PhysMaterial->Restitution
101           Иначе
103             Записывает в Result.PhysicalMaterialIdx значение 0
104             Записывает в Result.Friction значение 0.0f
105             Записывает в Result.Restitution значение 0.0f
```

<a id="sym-369537"></a>

## FNiagaraDICollisionQueryBatch::SubmitQuery

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCollision.cpp, строка 114 · function

```
int32 FNiagaraDICollisionQueryBatch::SubmitQuery(FVector StartPos,FVector EndPos,ECollisionChannel TraceChannel,bool bTraceComplex)
```

AST · строки 114–141

```
116 Если (!GNiagaraCollisionCPUEnabled)
118   Возвращает INDEX_NONE
121 Объявляет — FCollisionQueryParams CollisionQueryParams(TraceTagName, StatId, false);
122 Записывает в CollisionQueryParams.OwnerTag значение CollisionTagName
123 Записывает в CollisionQueryParams.bFindInitialOverlaps значение false
124 Записывает в CollisionQueryParams.bReturnFaceIndex значение false
125 Записывает в CollisionQueryParams.bReturnPhysicalMaterial значение true
126 Записывает в CollisionQueryParams.bIgnoreTouches значение true
127 Записывает в CollisionQueryParams.bTraceComplex значение bTraceComplex
129 Объявляет — int32 TraceIdx = INDEX_NONE;
131 Если ((EndPos - StartPos).SizeSquared() > SMALL_NUMBER)
133   Объявляет — FRWScopeLock WriteScope(CollisionTraceLock, SLT_Write);
135   Объявляет — const int32 WriteBufferIdx = GetWriteBufferIdx();
137   Записывает в TraceIdx значение CollisionTraces[WriteBufferIdx].Emplace(StartPos, EndPos, TraceChannel, CollisionQueryParams)
140 Возвращает TraceIdx
```

<a id="sym-369538"></a>

## FNiagaraDICollisionQueryBatch::PerformQuery

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCollision.cpp, строка 144 · function

```
bool FNiagaraDICollisionQueryBatch::PerformQuery(FVector StartPos,FVector EndPos,FNiagaraDICollsionQueryResult & Result,ECollisionChannel TraceChannel,bool bTraceComplex)
```

AST · строки 144–183

```
146 Если (!CollisionWorld || !GNiagaraCollisionCPUEnabled)
148   Возвращает false
151 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraCollision)
152 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_Collision)
154 Объявляет — FCollisionQueryParams QueryParams(TraceTagName, StatId, false);
155 Записывает в QueryParams.OwnerTag значение CollisionTagName
156 Записывает в QueryParams.bFindInitialOverlaps значение false
157 Записывает в QueryParams.bReturnFaceIndex значение false
158 Записывает в QueryParams.bReturnPhysicalMaterial значение true
159 Записывает в QueryParams.bIgnoreTouches значение true
160 Записывает в QueryParams.bTraceComplex значение bTraceComplex
161 Объявляет — FHitResult TraceResult;
162 Объявляет — bool ValidHit = CollisionWorld->LineTraceSingleByChannel(TraceResult, StartPos, EndPos, TraceChannel, QueryParams);
163 Если (ValidHit)
165   Записывает в Result.IsInsideMesh значение TraceResult.bStartPenetrating
166   Записывает в Result.CollisionPos значение TraceResult.ImpactPoint
167   Записывает в Result.CollisionNormal значение TraceResult.ImpactNormal
168   Если (TraceResult.PhysMaterial.IsValid())
170     Записывает в Result.PhysicalMaterialIdx значение TraceResult.PhysMaterial->SurfaceType.GetValue()
171     Записывает в Result.Friction значение TraceResult.PhysMaterial->Friction
172     Записывает в Result.Restitution значение TraceResult.PhysMaterial->Restitution
174   Иначе
176     Записывает в Result.PhysicalMaterialIdx значение 0
177     Записывает в Result.Friction значение 0.0f
178     Записывает в Result.Restitution значение 0.0f
182 Возвращает ValidHit
```

<a id="sym-369539"></a>

## FNiagaraDICollisionQueryBatch::GetQueryResult

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCollision.cpp, строка 185 · function

```
bool FNiagaraDICollisionQueryBatch::GetQueryResult(uint32 InTraceID,FNiagaraDICollsionQueryResult & Result)
```

AST · строки 185–201

```
187 Объявляет — const int32 ReadBufferIdx = GetReadBufferIdx();
189 Если (CollisionTraces[ReadBufferIdx].IsValidIndex(InTraceID))
191   Объявляет — const int32 ResultIndex = CollisionTraces[ReadBufferIdx][InTraceID].HitIndex;
193   Если (CollisionResults.IsValidIndex(ResultIndex))
195     Записывает в Result значение CollisionResults[ResultIndex]
196     Возвращает true
200 Возвращает false
```

<a id="sym-369540"></a>

## FNiagaraSystemUpdateContext::~FNiagaraSystemUpdateContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 82 · function

```
FNiagaraSystemUpdateContext::~FNiagaraSystemUpdateContext()
```

AST · строки 82–89

```
87 Вызывает UE_TRACK_REFERENCING_OPNAME_SCOPED(PackageAccessTrackingOps::NAME_ResetContext)
88 Вызывает CommitUpdate()
```

<a id="sym-369541"></a>

## FNiagaraSystemUpdateContext::CommitUpdate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 91 · function

```
void FNiagaraSystemUpdateContext::CommitUpdate()
```

AST · строки 91–202

```
93 Объявляет — auto DestroyInstanceNotComponent = [this](UNiagaraComponent* Component) { // Destroy the instance not the component and if we are going to recache the simulation make sure to kill the render state // Not killing the render state can result in crashes if it's recached and we tick before flushing EOF updates Component->DestroyInstanceNotComponent(); if (Component->IsRenderStateCreated() && SystemSimsToRecache.Contains(Component->GetAsset())) { UPrimitiveComponent* PrimitiveComponent = static_cast<UPrimitiveComponent*>(Component); PrimitiveComponent->MarkRenderStateDirty(); PrimitiveComponent->DestroyRenderState_Concurrent(); } };
107 Если (SystemSimsToDestroy.Num() > 0)
109   Перебор — for (UNiagaraSystem* NiagaraSystem : SystemSimsToDestroy)
111     Если (NiagaraSystem)
113       Вызывает FNiagaraWorldManager::DestroyAllSystemSimulations(NiagaraSystem)
117   Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
119     Объявляет — UNiagaraComponent* Comp = *It;
121     Если ( ::IsValid(Comp) && SystemSimsToDestroy.Contains(Comp->GetAsset()) )
123       Объявляет — FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = Comp->GetSystemInstanceController();
124       Если (SystemInstanceController && SystemInstanceController->HasValidSimulation() && SystemInstanceController->IsSolo())
126         Объявляет — FNiagaraSystemSimulationPtr SoloSimulation = SystemInstanceController->GetSoloSystemSimulation();
127         Если (SoloSimulation.IsValid())
129           Вызывает DestroyInstanceNotComponent(Comp)
130           Вызывает SoloSimulation->Destroy()
136   Вызывает SystemSimsToDestroy.Empty()
139 Перебор — for (UNiagaraComponent* Comp : ComponentsToDestroyInstance)
141   Если (Comp)
143     Вызывает DestroyInstanceNotComponent(Comp)
144     Вызывает PostWork.ExecuteIfBound(Comp)
147 Вызывает ComponentsToDestroyInstance.Empty()
149 Объявляет — bool bNeedsWaitOnGpu = true;
150 Перебор — for (UNiagaraSystem* NiagaraSystem : SystemSimsToRecache)
152   Если (NiagaraSystem && NiagaraSystem->IsReadyToRun())
154     Если (bNeedsWaitOnGpu == true && NiagaraSystem->HasAnyGPUEmitters())
156       Записывает в bNeedsWaitOnGpu значение false
157       Вызывает FlushRenderingCommands()
160     Вызывает NiagaraSystem->ComputeEmittersExecutionOrder()
161     Вызывает NiagaraSystem->ComputeRenderersDrawOrder()
162     Вызывает NiagaraSystem->CacheFromCompiledData()
165 Вызывает SystemSimsToRecache.Empty()
167 Перебор — for (UNiagaraComponent* Comp : ComponentsToReInit)
169   Если (Comp)
171     Вызывает Comp->ReinitializeSystem()
172     Вызывает Comp->EndUpdateContextReset()
173     Вызывает PostWork.ExecuteIfBound(Comp)
176 Вызывает ComponentsToReInit.Empty()
178 Перебор — for (UNiagaraComponent* Comp : ComponentsToReset)
180   Если (Comp)
182     Вызывает Comp->ResetSystem()
183     Вызывает Comp->EndUpdateContextReset()
184     Вызывает PostWork.ExecuteIfBound(Comp)
187 Вызывает ComponentsToReset.Empty()
189 Перебор — for (UNiagaraComponent* Comp : ComponentsToNotifySimDestroy)
191   Если (Comp)
193     Если (FNiagaraSystemInstanceControllerPtr SystemInstanceController = Comp->GetSystemInstanceController())
195       Вызывает SystemInstanceController->OnSimulationDestroyed()
197     Вызывает Comp->EndUpdateContextReset()
198     Вызывает PostWork.ExecuteIfBound(Comp)
201 Вызывает ComponentsToNotifySimDestroy.Empty()
```

<a id="sym-369542"></a>

## FNiagaraSystemUpdateContext::CommitUpdate::__anon2afca2fe0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 95 · function

```
FNiagaraSystemUpdateContext::CommitUpdate::__anon2afca2fe0102(UNiagaraComponent* Component)
```

Лямбда AST · строки 95–105

```
94 Захват лямбды — [this]
98 Вызывает Component->DestroyInstanceNotComponent()
99 Если (Component->IsRenderStateCreated() && SystemSimsToRecache.Contains(Component->GetAsset()))
101   Объявляет — UPrimitiveComponent* PrimitiveComponent = static_cast<UPrimitiveComponent*>(Component);
102   Вызывает PrimitiveComponent->MarkRenderStateDirty()
103   Вызывает PrimitiveComponent->DestroyRenderState_Concurrent()
```

<a id="sym-369543"></a>

## FNiagaraSystemUpdateContext::AddAll

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 204 · function

```
void FNiagaraSystemUpdateContext::AddAll(bool bReInit)
```

AST · строки 204–213

```
206 Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
208   Объявляет — UNiagaraComponent* Comp = *It;
209   Вызывает check(Comp)
210   Объявляет — bool bAllowDestroySystemSim = true;
211   Вызывает AddInternal(Comp, bReInit, bAllowDestroySystemSim)
```

<a id="sym-369544"></a>

## FNiagaraSystemUpdateContext::AddSoloComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 215 · function

```
void FNiagaraSystemUpdateContext::AddSoloComponent(UNiagaraComponent * Component,bool bReInit)
```

AST · строки 215–223

```
217 Вызывает check(Component)
218 Если (ensureMsgf(Component->GetForceSolo(), TEXT("A component must have a solo system simulation when used with an update context.")))
220   Объявляет — bool bAllowDestroySystemSim = false;
221   Вызывает AddInternal(Component, bReInit, bAllowDestroySystemSim)
```

<a id="sym-369545"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 225 · function

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraSystem * System,bool bReInit)
```

AST · строки 225–232

```
227 Вызывает AddComponentsWithMatchingSystem(bReInit, [System](const UNiagaraSystem* SystemOnComponent) { return SystemOnComponent == System; })
```

<a id="sym-369546"></a>

## FNiagaraSystemUpdateContext::Add::__anon2afca2fe0202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 229 · function

```
FNiagaraSystemUpdateContext::Add::__anon2afca2fe0202(const UNiagaraSystem* SystemOnComponent)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [System]
230 Возвращает SystemOnComponent == System
```

<a id="sym-369547"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 235 · function

```
void FNiagaraSystemUpdateContext::Add(const FVersionedNiagaraEmitterBase & Emitter,bool bReInit)
```

AST · строки 235–243

```
237 Вызывает AddComponentsWithMatchingSystem(bReInit, [&Emitter](const UNiagaraSystem* System) { // only worry about systems that are fully loaded (and don't force it to be fully loaded just because it shows up in the iterator return System->bFullyLoaded && System->UsesEmitter(Emitter); })
```

<a id="sym-369548"></a>

## FNiagaraSystemUpdateContext::Add::__anon2afca2fe0302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 239 · function

```
FNiagaraSystemUpdateContext::Add::__anon2afca2fe0302(const UNiagaraSystem* System)
```

Лямбда AST · строки 239–242

```
238 Захват лямбды — [&Emitter]
241 Возвращает System->bFullyLoaded && System->UsesEmitter(Emitter)
```

<a id="sym-369549"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 245 · function

```
void FNiagaraSystemUpdateContext::Add(const FVersionedNiagaraEmitter & Emitter,bool bReInit)
```

AST · строки 245–253

```
247 Вызывает AddComponentsWithMatchingSystem(bReInit, [&Emitter](const UNiagaraSystem* System) { // only worry about systems that are fully loaded (and don't force it to be fully loaded just because it shows up in the iterator return System->bFullyLoaded && System->UsesEmitter(Emitter); })
```

<a id="sym-369550"></a>

## FNiagaraSystemUpdateContext::Add::__anon2afca2fe0402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 249 · function

```
FNiagaraSystemUpdateContext::Add::__anon2afca2fe0402(const UNiagaraSystem* System)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [&Emitter]
251 Возвращает System->bFullyLoaded && System->UsesEmitter(Emitter)
```

<a id="sym-369551"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 255 · function

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraScript * Script,bool bReInit)
```

AST · строки 255–263

```
257 Вызывает AddComponentsWithMatchingSystem(bReInit, [Script](const UNiagaraSystem* System) { // only worry about systems that are fully loaded (and don't force it to be fully loaded just because it shows up in the iterator) return System->bFullyLoaded && System->UsesScript(Script); })
```

<a id="sym-369552"></a>

## FNiagaraSystemUpdateContext::Add::__anon2afca2fe0502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 259 · function

```
FNiagaraSystemUpdateContext::Add::__anon2afca2fe0502(const UNiagaraSystem* System)
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [Script]
261 Возвращает System->bFullyLoaded && System->UsesScript(Script)
```

<a id="sym-369553"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 265 · function

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraParameterCollection * Collection,bool bReInit)
```

AST · строки 265–273

```
267 Вызывает AddComponentsWithMatchingSystem(bReInit, [Collection](const UNiagaraSystem* System) { // only worry about systems that are fully loaded (and don't force it to be fully loaded just because it shows up in the iterator) return System->bFullyLoaded && System->UsesCollection(Collection); })
```

<a id="sym-369554"></a>

## FNiagaraSystemUpdateContext::Add::__anon2afca2fe0602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 269 · function

```
FNiagaraSystemUpdateContext::Add::__anon2afca2fe0602(const UNiagaraSystem* System)
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [Collection]
271 Возвращает System->bFullyLoaded && System->UsesCollection(Collection)
```

<a id="sym-369555"></a>

## FNiagaraSystemUpdateContext::AddComponentsWithMatchingSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 278 · function

```
void FNiagaraSystemUpdateContext::AddComponentsWithMatchingSystem(bool bReInit,SystemMatchesFunc && SystemMatches)
```

AST · строки 278–296

```
284 Вызывает UE_TRACK_REFERENCING_OPNAME_SCOPED(PackageAccessTrackingOps::NAME_ResetContext)
285 Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
287   Объявляет — UNiagaraComponent* Comp = *It;
288   Вызывает check(Comp)
289   Объявляет — UNiagaraSystem* System = Comp->GetAsset();
290   Если (System && SystemMatches(System))
292     Объявляет — bool bAllowDestroySystemSim = true;
293     Вызывает AddInternal(Comp, bReInit, bAllowDestroySystemSim)
```

<a id="sym-369556"></a>

## FNiagaraSystemUpdateContext::AddInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 298 · function

```
void FNiagaraSystemUpdateContext::AddInternal(UNiagaraComponent * Comp,bool bReInit,bool bAllowDestroySystemSim)
```

AST · строки 298–371

```
300 Вызывает PreWork.ExecuteIfBound(Comp)
302 Вызывает Comp->BeginUpdateContextReset()
305 Если (FNiagaraSystemInstanceControllerPtr SystemInstanceController = Comp->GetSystemInstanceController())
307   Вызывает SystemInstanceController->WaitForConcurrentTickAndFinalize()
308   Если (!IsValidChecked(Comp))
310     Завершает вызов без значения
314 Если (bAllowDestroySystemSim)
316   Если (bReInit || bDestroySystemSim)
318     Вызывает SystemSimsToRecache.AddUnique(Comp->GetAsset())
321   Если (bReInit && bDestroySystemSim)
323     Вызывает SystemSimsToDestroy.AddUnique(Comp->GetAsset())
327 Объявляет — const bool bIsActive = Comp->IsActiveForUpdateContext();
329 Если (bDestroyOnAdd)
331   Вызывает Comp->DeactivateImmediate()
334 Если (bIsActive || (bOnlyActive == false && Comp->bAutoActivate))
336   Если (bReInit)
338     Вызывает ComponentsToReInit.AddUnique(Comp)
340   Иначе
342     Вызывает ComponentsToReset.AddUnique(Comp)
344   Завершает вызов без значения
346 Иначе
346   Если (bReInit)
350     Если (FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = Comp->GetSystemInstanceController())
352       Если (SystemInstanceController->HasValidSimulation())
354         Если (!SystemInstanceController->IsSolo())
356           Вызывает ComponentsToNotifySimDestroy.AddUnique(Comp)
360         Иначе
362           Вызывает ComponentsToDestroyInstance.AddUnique(Comp)
364         Завершает вызов без значения
370 Вызывает Comp->EndUpdateContextReset()
```

<a id="sym-369557"></a>

## FNiagaraScriptDataKey::FNiagaraScriptDataKey

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 373 · function

```
FNiagaraScriptDataKey::FNiagaraScriptDataKey(const FNiagaraEmitterHandle * EmitterHandle,const UNiagaraScript & Script)
```

AST · строки 373–378

```
374 Инициализирует — : EmitterHandleId(EmitterHandle != nullptr ? EmitterHandle->GetId() : FGuid()) , ScriptUsage(Script.GetUsage()) , ScriptUsageId(Script.GetUsageId())
377 Пустое тело функции.
```

<a id="sym-369558"></a>

## FStatExecutionTimer::FStatExecutionTimer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 383 · function

```
FStatExecutionTimer::FStatExecutionTimer()
```

Передаёт управление CapturedTimings.Reserve с аргументами GbMaxStatRecordedFrames. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает CapturedTimings.Reserve(GbMaxStatRecordedFrames)
```

<a id="sym-369559"></a>

## FStatExecutionTimer::AddTiming

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 388 · function

```
void FStatExecutionTimer::AddTiming(float NewTiming)
```

AST · строки 388–399

```
390 Если (CapturedTimings.Num() < GbMaxStatRecordedFrames)
392   Вызывает CapturedTimings.Add(NewTiming)
394 Иначе
394   Если (CapturedTimings.IsValidIndex(CurrentIndex))
396     Записывает в CapturedTimings[CurrentIndex] значение NewTiming
397     Записывает в CurrentIndex значение (CurrentIndex + 1) % GbMaxStatRecordedFrames
```

<a id="sym-369560"></a>

## FNiagaraStatDatabase::AddStatCapture

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 401 · function

```
void FNiagaraStatDatabase::AddStatCapture(FStatReportKey ReportKey,TMap<TStatIdData const *,float> CapturedData)
```

AST · строки 401–421

```
403 Если (CapturedData.Num() == 0)
405   Завершает вызов без значения
407 Объявляет — FScopeLock Lock(GetCriticalSection());
408 Если (StatCaptures.Num() > GNiagaraMaxStatInstanceReports)
411   Объявляет — TArray<FStatReportKey> Keys;
412   Вызывает StatCaptures.GetKeys(Keys)
413   Вызывает StatCaptures.Remove(Keys[FMath::RandHelper(Keys.Num())])
416 Объявляет — TMap<TStatIdData const*, FStatExecutionTimer>& InstanceData = StatCaptures.FindOrAdd(ReportKey);
417 Перебор — for (const auto& Entry : CapturedData)
419   Вызывает InstanceData.FindOrAdd(Entry.Key).AddTiming(Entry.Value)
```

<a id="sym-369561"></a>

## FNiagaraStatDatabase::ClearStatCaptures

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 423 · function

```
void FNiagaraStatDatabase::ClearStatCaptures()
```

AST · строки 423–427

```
425 Объявляет — FScopeLock Lock(GetCriticalSection());
426 Вызывает StatCaptures.Empty()
```

<a id="sym-369562"></a>

## FNiagaraStatDatabase::GetRuntimeStat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 429 · function

```
float FNiagaraStatDatabase::GetRuntimeStat(FName StatName,ENiagaraScriptUsage Usage,ENiagaraStatEvaluationType EvaluationType)
```

AST · строки 429–460

```
431 Объявляет — FScopeLock Lock(GetCriticalSection());
432 Объявляет — int32 ValueCount = 0;
433 Объявляет — float Sum = 0;
434 Объявляет — float Max = 0;
435 Перебор — for (const auto& EmitterEntry : StatCaptures)
437   Если (Usage != EmitterEntry.Key.Value)
439     Переходит к следующей итерации — continue;
441   Перебор — for (const TTuple<TStatIdData const*, FStatExecutionTimer>& StatEntry : EmitterEntry.Value)
443     Если (MinimalNameToName(StatEntry.Key->Name) == StatName)
445       Обновляет ValueCount операцией += с StatEntry.Value.CapturedTimings.Num()
446       Перебор — for (const float& Value : StatEntry.Value.CapturedTimings)
448         Записывает в Max значение FMath::Max(Max, Value)
449         Обновляет Sum операцией += с Value
451       Выходит из ближайшего цикла или switch — break;
455 Если (EvaluationType == ENiagaraStatEvaluationType::Maximum)
457   Возвращает Max
459 Возвращает ValueCount == 0 ? 0 : Sum / ValueCount
```

<a id="sym-369563"></a>

## FNiagaraStatDatabase::GetRuntimeStat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 462 · function

```
float FNiagaraStatDatabase::GetRuntimeStat(ENiagaraScriptUsage Usage,ENiagaraStatEvaluationType EvaluationType)
```

AST · строки 462–490

```
464 Объявляет — FScopeLock Lock(GetCriticalSection());
465 Объявляет — int32 ValueCount = 0;
466 Объявляет — float Sum = 0;
467 Объявляет — float Max = 0;
468 Перебор — for (const auto& EmitterEntry : StatCaptures)
470   Если (Usage != EmitterEntry.Key.Value)
472     Переходит к следующей итерации — continue;
474   Перебор — for (const TTuple<TStatIdData const*, FStatExecutionTimer>& StatEntry : EmitterEntry.Value)
476     Цикл — for (int i = 0; i < StatEntry.Value.CapturedTimings.Num(); i++)
478       Объявляет — float Value = StatEntry.Value.CapturedTimings[i];
479       Записывает в Max значение FMath::Max(Max, Value)
480       Обновляет Sum операцией += с Value
481       Операция — ValueCount++
485 Если (EvaluationType == ENiagaraStatEvaluationType::Maximum)
487   Возвращает Max
489 Возвращает ValueCount == 0 ? 0 : Sum / ValueCount
```

<a id="sym-369564"></a>

## FNiagaraStatDatabase::GetAvailableStatNames

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 492 · function

```
TMap<ENiagaraScriptUsage,TSet<FName>> FNiagaraStatDatabase::GetAvailableStatNames()
```

AST · строки 492–505

```
494 Объявляет — FScopeLock Lock(GetCriticalSection());
495 Объявляет — TMap<ENiagaraScriptUsage, TSet<FName>> Result;
496 Перебор — for (const auto& EmitterEntry : StatCaptures)
498   Перебор — for (const auto& StatEntry : EmitterEntry.Value)
500     Объявляет — ENiagaraScriptUsage Usage = EmitterEntry.Key.Value;
501     Вызывает Result.FindOrAdd(Usage).Add(MinimalNameToName(StatEntry.Key->Name))
504 Возвращает Result
```

<a id="sym-369565"></a>

## FNiagaraStatDatabase::Init

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 507 · function

```
void FNiagaraStatDatabase::Init()
```

AST · строки 507–513

```
509 Если (CriticalSection.IsValid() == false)
511   Записывает в CriticalSection значение MakeShared<FCriticalSection>()
```

<a id="sym-369566"></a>

## FNiagaraStatDatabase::GetCriticalSection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 515 · function

```
FCriticalSection * FNiagaraStatDatabase::GetCriticalSection() const
```

AST · строки 515–519

```
517 Вызывает ensure(CriticalSection.IsValid())
518 Возвращает CriticalSection.Get()
```

<a id="sym-369567"></a>

## FNiagaraVariableAttributeBinding::SetValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 522 · function

```
void FNiagaraVariableAttributeBinding::SetValue(const FName & InValue,const FVersionedNiagaraEmitterBase & InVersionedEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 522–590

```
524 Объявляет — UNiagaraEmitterBase* Emitter = InVersionedEmitter.Emitter;
525 Записывает в RootName значение InValue
527 Объявляет — FNiagaraVariableBase RootVariable = GetRootVariable();
529 Объявляет — const bool bIsRootParticleValue = RootVariable.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString);
530 Объявляет — const bool bIsRootUnaliasedEmitterValue = RootVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString);
531 Объявляет — const bool bIsAliasedEmitterValue = Emitter ? RootVariable.IsInNameSpace(Emitter->GetUniqueEmitterName()) : false;
532 Объявляет — const bool bIsRootSystemValue = RootVariable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString);
533 Объявляет — const bool bIsRootUserValue = RootVariable.IsInNameSpace(FNiagaraConstants::UserNamespaceString);
534 Объявляет — const bool bIsStackContextValue = RootVariable.IsInNameSpace(FNiagaraConstants::StackContextNamespaceString);
537 Если ((bIsStackContextValue || bIsRootParticleValue) && InSourceMode == ENiagaraRendererSourceDataMode::Particles)
539   Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsParticleDataSetKey(RootVariable).GetName())
540   Записывает в BindingSourceMode значение ENiagaraBindingSource::ImplicitFromSource
542 Иначе
542   Если ((bIsStackContextValue || bIsRootUnaliasedEmitterValue) && InSourceMode == ENiagaraRendererSourceDataMode::Emitter)
544     Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsEmitterDataSetKey(RootVariable).GetName())
545     Записывает в BindingSourceMode значение ENiagaraBindingSource::ImplicitFromSource
547   Иначе
547     Если (bIsAliasedEmitterValue && InSourceMode == ENiagaraRendererSourceDataMode::Emitter)
550       Записывает в RootVariable значение FNiagaraUtilities::ResolveAliases(RootVariable, FNiagaraAliasContext() .ChangeEmitterNameToEmitter(Emitter->GetUniqueEmitterName()))
554       Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsEmitterDataSetKey(RootVariable).GetName())
555       Записывает в BindingSourceMode значение ENiagaraBindingSource::ImplicitFromSource
557     Иначе
557       Если (bIsRootParticleValue)
559         Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsParticleDataSetKey(RootVariable).GetName())
560         Записывает в BindingSourceMode значение ENiagaraBindingSource::ExplicitParticles
562       Иначе
562         Если (bIsRootUnaliasedEmitterValue || bIsAliasedEmitterValue)
565           Если (Emitter != nullptr)
567             Записывает в RootVariable значение FNiagaraUtilities::ResolveAliases(RootVariable, FNiagaraAliasContext() .ChangeEmitterNameToEmitter(Emitter->GetUniqueEmitterName()))
572           Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsEmitterDataSetKey(RootVariable).GetName())
573           Записывает в BindingSourceMode значение ENiagaraBindingSource::ExplicitEmitter
575         Иначе
575           Если (bIsRootSystemValue)
577             Записывает в BindingSourceMode значение ENiagaraBindingSource::ExplicitSystem
579           Иначе
579             Если (bIsRootUserValue)
581               Записывает в BindingSourceMode значение ENiagaraBindingSource::ExplicitUser
583             Иначе
583               Если (bIsStackContextValue)
585                 Вызывает ensureMsgf(!bIsStackContextValue, TEXT("Should not get to this point! Should be covered by first two branch expresssions."))
587 Записывает в RootName значение RootVariable.GetName()
589 Вызывает CacheValues(InVersionedEmitter, InSourceMode)
```

<a id="sym-369568"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 592 · function

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableBase & Src,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 592–628

```
594 Объявляет — static const FString PreviousNamespace = FNiagaraConstants::PreviousNamespace.ToString();
596 Записывает в ParamMapVariable значение Src
597 Записывает в RootName значение Src.GetName()
598 Записывает в DataSetName значение Src.GetName()
601 Объявляет — TArray<FString> SplitName;
602 Вызывает Src.GetName().ToString().ParseIntoArray(SplitName, TEXT("."))
605 Объявляет — bool bIsPrev = false;
606 Перебор — for (const FString& Split : SplitName)
608   Если (Split.Equals(PreviousNamespace, ESearchCase::IgnoreCase))
610     Записывает в bIsPrev значение true
611     Выходит из ближайшего цикла или switch — break;
615 Если (bIsPrev)
617   Вызывает SetValue(Src.GetName(), InEmitter, InSourceMode)
619 Иначе
622   Объявляет — const int32 Location = SplitName.Num() > 1 ? 1 : 0;
623   Вызывает SplitName.Insert(PreviousNamespace, Location)
625   Объявляет — FString PrevName = FString::Join(SplitName, TEXT("."));
626   Вызывает SetValue(*PrevName, InEmitter, InSourceMode)
```

<a id="sym-369569"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 630 · function

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableAttributeBinding & Src,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 630–683

```
632 Объявляет — static const FString PreviousNamespace = FNiagaraConstants::PreviousNamespace.ToString();
634 Объявляет — const FNiagaraVariableBase SrcRootVariable = Src.GetRootVariable();
636 Записывает в ParamMapVariable значение SrcRootVariable
637 Записывает в RootName значение SrcRootVariable.GetName()
638 Записывает в DataSetName значение SrcRootVariable.GetName()
641 Объявляет — TStringBuilder<128> VarName;
642 Объявляет — TArray<FStringView, TInlineAllocator<16>> SplitName;
643 Вызывает SrcRootVariable.GetName().ToString(VarName)
644 Вызывает UE::String::ParseTokens(VarName, TEXT('.'), [&SplitName](FStringView Token) { SplitName.Emplace(Token); })
647 Объявляет — bool bIsPrev = false;
648 Перебор — for (const FStringView& Split : SplitName)
650   Если (Split.Equals(PreviousNamespace, ESearchCase::IgnoreCase))
652     Записывает в bIsPrev значение true
653     Выходит из ближайшего цикла или switch — break;
657 Если (bIsPrev)
659   Вызывает SetValue(SrcRootVariable.GetName(), InEmitter, InSourceMode)
661 Иначе
663   Объявляет — TStringBuilder<128> PreviousVarName;
664   Если ( SplitName.Num() > 1 )
666     Вызывает PreviousVarName.Append(SplitName[0])
667     Вызывает PreviousVarName.Append(TEXT("."))
668     Вызывает PreviousVarName.Append(PreviousNamespace)
669     Цикл — for ( int i=1; i < SplitName.Num(); ++i )
671       Вызывает PreviousVarName.Append(TEXT("."))
672       Вызывает PreviousVarName.Append(SplitName[i])
675   Иначе
677     Вызывает PreviousVarName.Append(PreviousNamespace)
678     Вызывает PreviousVarName.Append(TEXT("."))
679     Вызывает PreviousVarName.Append(SplitName[0])
681   Вызывает SetValue(PreviousVarName.ToString(), InEmitter, InSourceMode)
```

<a id="sym-369570"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue::__anon2afca2fe0702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 644 · function

```
FNiagaraVariableAttributeBinding::SetAsPreviousValue::__anon2afca2fe0702(FStringView Token)
```

Лямбда AST · строки 644–644

```
644 Захват лямбды — [&SplitName]
644 Вызывает SplitName.Emplace(Token)
```

<a id="sym-369571"></a>

## FNiagaraVariableAttributeBinding::Setup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 685 · function

```
void FNiagaraVariableAttributeBinding::Setup(const FNiagaraVariableBase & InRootVar,const FNiagaraVariable & InDefaultValue,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 685–694

```
687 Записывает в RootName значение InRootVar.GetName()
688 Вызывает ParamMapVariable.SetType(InRootVar.GetType())
689 Ветка препроцессора — #if WITH_EDITORONLY_DATA
690   Записывает в DefaultValue значение InDefaultValue
691   Записывает в BoundVariable значение FNiagaraVariable()
693 Вызывает SetValue(InRootVar.GetName(), FVersionedNiagaraEmitterBase(), InSourceMode)
```

<a id="sym-369572"></a>

## FNiagaraVariableAttributeBinding::GetDefaultValueString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 697 · function

```
FString FNiagaraVariableAttributeBinding::GetDefaultValueString() const
```

AST · строки 697–713

```
699 Объявляет — FString DefaultValueStr;
700 Если (DefaultValue.IsValid())
702   Если (DefaultValue.IsDataAllocated())
704     Записывает в DefaultValueStr значение DefaultValue.GetType().ToString(DefaultValue.GetData())
705     Вызывает DefaultValueStr.TrimEndInline()
707   Иначе
709     Записывает в DefaultValueStr значение DefaultValue.GetName().ToString()
712 Возвращает DefaultValueStr
```

<a id="sym-369573"></a>

## FNiagaraVariableAttributeBinding::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 716 · function

```
void FNiagaraVariableAttributeBinding::PostLoad(ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 716–734

```
718 Ветка препроцессора — #if WITH_EDITORONLY_DATA
719   Если (!RootVariable_DEPRECATED.GetName().IsNone())
721     Записывает в RootName значение RootVariable_DEPRECATED.GetName()
723   Если (BoundVariable.IsValid())
725     Вызывает SetValue(BoundVariable.GetName(), FVersionedNiagaraEmitterBase(), InSourceMode)
726     Записывает в BoundVariable значение FNiagaraVariable()
728   Если (!DataSetVariable_DEPRECATED.GetName().IsNone())
730     Записывает в DataSetName значение DataSetVariable_DEPRECATED.GetName()
```

<a id="sym-369574"></a>

## FNiagaraVariableAttributeBinding::Dump

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 736 · function

```
void FNiagaraVariableAttributeBinding::Dump() const
```

AST · строки 736–748

```
738 Вызывает UE_LOGF(LogNiagara, Log, "PostLoad for FNiagaraVariableAttributeBinding....")
739 Вызывает UE_LOGF(LogNiagara, Log, "ParamMapVariable: %ls %ls", *ParamMapVariable.GetName().ToString(), *ParamMapVariable.GetType().GetName())
740 Вызывает UE_LOGF(LogNiagara, Log, "DataSetName: %ls", *DataSetName.ToString())
741 Вызывает UE_LOGF(LogNiagara, Log, "RootVariable: %ls", *RootName.ToString())
742 Ветка препроцессора — #if WITH_EDITORONLY_DATA
743   Вызывает UE_LOGF(LogNiagara, Log, "BoundVariable: %ls %ls", *BoundVariable.GetName().ToString(), *BoundVariable.GetType().GetName())
744   Вызывает UE_LOGF(LogNiagara, Log, "CachedDisplayName: %ls", *CachedDisplayName.ToString())
746 Вызывает UE_LOGF(LogNiagara, Log, "BindingSourceMode: %d     bBindingExistsOnSource: %d     bIsCachedParticleValue: %d", (int32)BindingSourceMode.GetValue(), bBindingExistsOnSource ? 1 : 0, bIsCachedParticleValue ? 1 : 0 )
```

<a id="sym-369575"></a>

## FNiagaraVariableAttributeBinding::ResetToDefault

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 750 · function

```
void FNiagaraVariableAttributeBinding::ResetToDefault(const FNiagaraVariableAttributeBinding & InOther,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 750–775

```
752 Если (InOther.BindingSourceMode == ImplicitFromSource || InOther.BindingSourceMode == ENiagaraBindingSource::ExplicitEmitter || InOther.BindingSourceMode == ENiagaraBindingSource::ExplicitParticles)
755   Объявляет — FNiagaraVariableBase TempVar = InOther.GetRootVariable();
756   Если ((InSourceMode == ENiagaraRendererSourceDataMode::Emitter && InOther.BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource) || InOther.BindingSourceMode == ENiagaraBindingSource::ExplicitEmitter)
759     Вызывает ensure(!InOther.GetDataSetBindableVariable().IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
760     Вызывает TempVar.SetNamespacedName(FNiagaraConstants::EmitterNamespaceString, InOther.DataSetName)
762   Иначе
762     Если ((InSourceMode == ENiagaraRendererSourceDataMode::Particles && InOther.BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource) || InOther.BindingSourceMode == ENiagaraBindingSource::ExplicitParticles)
765       Вызывает ensure(!InOther.GetDataSetBindableVariable().IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
766       Вызывает TempVar.SetNamespacedName(FNiagaraConstants::ParticleAttributeNamespaceString, InOther.DataSetName)
769   Вызывает SetValue(TempVar.GetName(), FVersionedNiagaraEmitterBase(), InSourceMode)
771 Иначе
773   Вызывает SetValue(InOther.RootName, InEmitter, InSourceMode)
```

<a id="sym-369576"></a>

## FNiagaraVariableAttributeBinding::MatchesDefault

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 777 · function

```
bool FNiagaraVariableAttributeBinding::MatchesDefault(const FNiagaraVariableAttributeBinding & InOther,ENiagaraRendererSourceDataMode InSourceMode) const
```

AST · строки 777–784

```
779 Если (DataSetName != InOther.DataSetName)
780   Возвращает false
781 Если (RootName != InOther.RootName)
782   Возвращает false
783 Возвращает true
```

<a id="sym-369577"></a>

## FNiagaraVariableAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 787 · function

```
bool FNiagaraVariableAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 787–810

```
790 Если (OldVariable.GetName() == ParamMapVariable.GetName() && OldVariable.GetType() == ParamMapVariable.GetType())
792   Вызывает SetValue(NewVariable.GetName(), InEmitter, InSourceMode)
793   Возвращает true
797 Объявляет — FNiagaraVariable OldVarAliased = OldVariable;
798 Если (OldVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
801   Записывает в OldVarAliased значение FNiagaraUtilities::ResolveAliases(OldVariable, FNiagaraAliasContext() .ChangeEmitterToEmitterName(InEmitter.Emitter->GetUniqueEmitterName()))
804 Если (OldVarAliased.GetName() == ParamMapVariable.GetName() && OldVarAliased.GetType() == ParamMapVariable.GetType())
806   Вызывает SetValue(NewVariable.GetName(), InEmitter, InSourceMode)
807   Возвращает true
809 Возвращает false
```

<a id="sym-369578"></a>

## FNiagaraVariableAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 812 · function

```
bool FNiagaraVariableAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode) const
```

AST · строки 812–833

```
815 Если (OldVariable.GetName() == ParamMapVariable.GetName() && OldVariable.GetType() == ParamMapVariable.GetType())
817   Возвращает true
821 Объявляет — FNiagaraVariable OldVarAliased = OldVariable;
822 Если (InEmitter.Emitter && OldVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
825   Записывает в OldVarAliased значение FNiagaraUtilities::ResolveAliases(OldVariable, FNiagaraAliasContext() .ChangeEmitterToEmitterName(InEmitter.Emitter->GetUniqueEmitterName()))
828 Если (OldVarAliased.GetName() == ParamMapVariable.GetName() && OldVarAliased.GetType() == ParamMapVariable.GetType())
830   Возвращает true
832 Возвращает false
```

<a id="sym-369579"></a>

## FNiagaraVariableAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 835 · function

```
void FNiagaraVariableAttributeBinding::CacheValues(const FVersionedNiagaraEmitterBase & InVersionedEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 835–923

```
839 Объявляет — UNiagaraEmitterBase* Emitter = InVersionedEmitter.Emitter;
840 Объявляет — FNiagaraVariableBase RootVariable = GetRootVariable();
841 Если (Emitter && RootVariable.IsInNameSpace(Emitter->GetUniqueEmitterName()))
844   Записывает в RootVariable значение FNiagaraUtilities::ResolveAliases(RootVariable, FNiagaraAliasContext() .ChangeEmitterNameToEmitter(Emitter->GetUniqueEmitterName()))
848   Вызывает RootVariable.SetName(FNiagaraConstants::GetAttributeAsEmitterDataSetKey(RootVariable).GetName())
849   Записывает в RootName значение RootVariable.GetName()
852 Записывает в ParamMapVariable значение RootVariable
853 Записывает в DataSetName значение ParamMapVariable.GetName()
854 Записывает в bBindingExistsOnSource значение false
857 Если (BindingSourceMode == ENiagaraBindingSource::ExplicitParticles || (InSourceMode == ENiagaraRendererSourceDataMode::Particles && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource))
859   Записывает в bIsCachedParticleValue значение true
861 Иначе
863   Записывает в bIsCachedParticleValue значение false
867 Если (DataSetName.IsNone())
869   Вызывает ParamMapVariable.SetName(NAME_None)
871 Иначе
871   Если ((InSourceMode == ENiagaraRendererSourceDataMode::Emitter && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource) || BindingSourceMode == ENiagaraBindingSource::ExplicitEmitter)
874     Вызывает ensure(!GetDataSetBindableVariable().IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
875     Вызывает ParamMapVariable.SetNamespacedName(FNiagaraConstants::EmitterNamespaceString, DataSetName)
877   Иначе
877     Если ((InSourceMode == ENiagaraRendererSourceDataMode::Particles && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource) || BindingSourceMode == ENiagaraBindingSource::ExplicitParticles)
880       Вызывает ensure(!GetDataSetBindableVariable().IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
881       Вызывает ParamMapVariable.SetNamespacedName(FNiagaraConstants::ParticleAttributeNamespaceString, DataSetName)
884 Ветка препроцессора — #if WITH_EDITORONLY_DATA
885   Записывает в CachedDisplayName значение ParamMapVariable.GetName()
889 Если (Emitter)
891   Если (BindingSourceMode == ENiagaraBindingSource::ExplicitEmitter || (InSourceMode == ENiagaraRendererSourceDataMode::Emitter && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource))
894     Объявляет — FNiagaraAliasContext ResolveAliasesContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript);
895     Вызывает ResolveAliasesContext.ChangeEmitterToEmitterName(Emitter->GetUniqueEmitterName())
896     Записывает в ParamMapVariable значение FNiagaraUtilities::ResolveAliases(ParamMapVariable, ResolveAliasesContext)
897     Записывает в DataSetName значение FNiagaraUtilities::ResolveAliases(GetDataSetBindableVariable(), ResolveAliasesContext).GetName()
900   Объявляет — FNiagaraTypeDefinition BoundVarType = ParamMapVariable.GetType();
901   Если (BindingSourceMode == ENiagaraBindingSource::ExplicitParticles || (InSourceMode == ENiagaraRendererSourceDataMode::Particles && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource))
903     Записывает в bBindingExistsOnSource значение Emitter->CanObtainParticleAttribute(GetDataSetBindableVariable(), InVersionedEmitter.Version, BoundVarType)
905   Иначе
905     Если (BindingSourceMode == ENiagaraBindingSource::ExplicitEmitter || (InSourceMode == ENiagaraRendererSourceDataMode::Emitter && BindingSourceMode == ENiagaraBindingSource::ImplicitFromSource))
907       Записывает в bBindingExistsOnSource значение Emitter->CanObtainEmitterAttribute(ParamMapVariable, BoundVarType)
909     Иначе
909       Если (BindingSourceMode == ENiagaraBindingSource::ExplicitSystem)
911         Записывает в bBindingExistsOnSource значение Emitter->CanObtainSystemAttribute(ParamMapVariable, BoundVarType)
913       Иначе
913         Если (BindingSourceMode == ENiagaraBindingSource::ExplicitUser)
915           Записывает в bBindingExistsOnSource значение Emitter->CanObtainUserVariable(ParamMapVariable)
918   Если (bBindingExistsOnSource && BoundVarType != ParamMapVariable.GetType())
920     Вызывает ParamMapVariable.SetType(BoundVarType)
```

<a id="sym-369580"></a>

## FNiagaraVariableAttributeBinding::SetValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 925 · function

```
void FNiagaraVariableAttributeBinding::SetValue(const FName & InValue,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 925–928

```
927 Вызывает SetValue(InValue, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369581"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 930 · function

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableBase & Src,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 930–933

```
932 Вызывает SetAsPreviousValue(Src, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369582"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 935 · function

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableAttributeBinding & Src,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 935–938

```
937 Вызывает SetAsPreviousValue(Src, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369583"></a>

## FNiagaraVariableAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 940 · function

```
void FNiagaraVariableAttributeBinding::CacheValues(const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 940–943

```
942 Вызывает CacheValues(InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369584"></a>

## FNiagaraVariableAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 945 · function

```
bool FNiagaraVariableAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 945–948

```
947 Возвращает RenameVariableIfMatching(OldVariable, NewVariable, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369585"></a>

## FNiagaraVariableAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 950 · function

```
bool FNiagaraVariableAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode) const
```

AST · строки 950–953

```
952 Возвращает Matches(OldVariable, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369586"></a>

## FNiagaraVariableAttributeBinding::ResetToDefault

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 955 · function

```
void FNiagaraVariableAttributeBinding::ResetToDefault(const FNiagaraVariableAttributeBinding & InOther,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 955–958

```
957 Вызывает ResetToDefault(InOther, InEmitter.ToBase(), InSourceMode)
```

<a id="sym-369587"></a>

## FNiagaraMaterialAttributeBinding::GetParamMapBindableVariable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 962 · function

```
const FNiagaraVariableBase & FNiagaraMaterialAttributeBinding::GetParamMapBindableVariable() const
```

Границы Ctags · строки 962–965

```
964 Возвращает ResolvedNiagaraVariable
```

<a id="sym-369588"></a>

## FNiagaraMaterialAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 967 · function

```
bool FNiagaraMaterialAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const UNiagaraEmitterBase * InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 967–992

```
970 Если (OldVariable.GetName() == NiagaraVariable.GetName() && OldVariable.GetType() == NiagaraVariable.GetType())
972   Записывает в NiagaraVariable значение NewVariable
973   Вызывает CacheValues(InEmitter)
974   Возвращает true
978 Объявляет — FNiagaraVariable OldVarAliased = OldVariable;
979 Если (OldVariable.IsInNameSpace(InEmitter->GetUniqueEmitterName()))
982   Записывает в OldVarAliased значение FNiagaraUtilities::ResolveAliases(OldVariable, FNiagaraAliasContext() .ChangeEmitterNameToEmitter(InEmitter->GetUniqueEmitterName()))
985 Если (OldVarAliased.GetName() == NiagaraVariable.GetName() && OldVarAliased.GetType() == NiagaraVariable.GetType())
987   Записывает в NiagaraVariable значение NewVariable
988   Вызывает CacheValues(InEmitter)
989   Возвращает true
991 Возвращает false
```

<a id="sym-369589"></a>

## FNiagaraMaterialAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 994 · function

```
bool FNiagaraMaterialAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const UNiagaraEmitterBase * InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

AST · строки 994–1015

```
997 Если (OldVariable.GetName() == NiagaraVariable.GetName() && OldVariable.GetType() == NiagaraVariable.GetType())
999   Возвращает true
1003 Объявляет — FNiagaraVariable OldVarAliased = OldVariable;
1004 Если (OldVariable.IsInNameSpace(InEmitter->GetUniqueEmitterName()))
1007   Записывает в OldVarAliased значение FNiagaraUtilities::ResolveAliases(OldVariable, FNiagaraAliasContext() .ChangeEmitterNameToEmitter(InEmitter->GetUniqueEmitterName()))
1010 Если (OldVarAliased.GetName() == NiagaraVariable.GetName() && OldVarAliased.GetType() == NiagaraVariable.GetType())
1012   Возвращает true
1014 Возвращает false
```

<a id="sym-369590"></a>

## FNiagaraMaterialAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1017 · function

```
void FNiagaraMaterialAttributeBinding::CacheValues(const UNiagaraEmitterBase * InEmitter)
```

AST · строки 1017–1036

```
1019 Если (InEmitter != nullptr)
1022   Записывает в ResolvedNiagaraVariable значение FNiagaraUtilities::ResolveAliases(NiagaraVariable, FNiagaraAliasContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript) .ChangeEmitterToEmitterName(InEmitter->GetUniqueEmitterName()))
1027   Если (ResolvedNiagaraVariable.IsDataInterface())
1029     Записывает в ResolvedNiagaraVariable значение InEmitter->GetResolvedDIBinding(ResolvedNiagaraVariable)
1032 Иначе
1034   Записывает в ResolvedNiagaraVariable значение NiagaraVariable
```

<a id="sym-369591"></a>

## FNiagaraUtilities::LogVerboseWarnings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1041 · function

```
bool FNiagaraUtilities::LogVerboseWarnings()
```

Результат определяет оператор != для левого операнда GNiagaraLogVerboseWarnings и правого операнда 0.

AST · строки 1041–1044

```
1043 Возвращает GNiagaraLogVerboseWarnings != 0
```

<a id="sym-369592"></a>

## FNiagaraUtilities::AllowGPUParticles

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1047 · function

```
bool FNiagaraUtilities::AllowGPUParticles()
```

AST · строки 1047–1050

```
1049 Возвращает GNiagaraAllowGPUParticles && GNiagaraAllowComputeShaders && GRHISupportsDrawIndirect
```

<a id="sym-369593"></a>

## FNiagaraUtilities::AllowComputeShaders

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1052 · function

```
bool FNiagaraUtilities::AllowComputeShaders()
```

AST · строки 1052–1055

```
1054 Возвращает GNiagaraAllowComputeShaders && GRHISupportsDrawIndirect
```

<a id="sym-369594"></a>

## FNiagaraUtilities::AllowGPUSorting

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1057 · function

```
bool FNiagaraUtilities::AllowGPUSorting()
```

Результат определяет оператор != для левого операнда FXConsoleVariables::bAllowGPUSorting и правого операнда 0.

AST · строки 1057–1060

```
1059 Возвращает FXConsoleVariables::bAllowGPUSorting != 0
```

<a id="sym-369595"></a>

## FNiagaraUtilities::AllowGPUCulling

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1062 · function

```
bool FNiagaraUtilities::AllowGPUCulling()
```

AST · строки 1062–1065

```
1064 Возвращает GNiagaraGPUCulling && AllowGPUSorting() && AllowComputeShaders()
```

<a id="sym-369596"></a>

## FNiagaraUtilities::AreBufferSRVsAlwaysCreated

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1067 · function

```
bool FNiagaraUtilities::AreBufferSRVsAlwaysCreated(EShaderPlatform ShaderPlatform)
```

Возвращает результат AreBufferSRVsAlwaysCreatedByDefault с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1070

```
1069 Возвращает AreBufferSRVsAlwaysCreatedByDefault(ShaderPlatform)
```

<a id="sym-369597"></a>

## FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1072 · function

```
ENiagaraCompileUsageStaticSwitch FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(ENiagaraScriptUsage ScriptUsage)
```

AST · строки 1072–1091

```
1074 Если (ScriptUsage == ENiagaraScriptUsage::ParticleEventScript)
1076   Возвращает ENiagaraCompileUsageStaticSwitch::Event
1078 Если (ScriptUsage == ENiagaraScriptUsage::ParticleSimulationStageScript)
1080   Возвращает ENiagaraCompileUsageStaticSwitch::SimulationStage
1082 Если (ScriptUsage == ENiagaraScriptUsage::EmitterSpawnScript || ScriptUsage == ENiagaraScriptUsage::SystemSpawnScript || ScriptUsage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated || ScriptUsage == ENiagaraScriptUsage::ParticleSpawnScript)
1084   Возвращает ENiagaraCompileUsageStaticSwitch::Spawn
1086 Если (ScriptUsage == ENiagaraScriptUsage::EmitterUpdateScript || ScriptUsage == ENiagaraScriptUsage::SystemUpdateScript || ScriptUsage == ENiagaraScriptUsage::ParticleUpdateScript)
1088   Возвращает ENiagaraCompileUsageStaticSwitch::Update
1090 Возвращает ENiagaraCompileUsageStaticSwitch::Default
```

<a id="sym-369598"></a>

## FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1093 · function

```
ENiagaraScriptContextStaticSwitch FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(ENiagaraScriptUsage ScriptUsage)
```

AST · строки 1093–1104

```
1095 Если (ScriptUsage == ENiagaraScriptUsage::SystemSpawnScript || ScriptUsage == ENiagaraScriptUsage::SystemUpdateScript)
1097   Возвращает ENiagaraScriptContextStaticSwitch::System
1099 Если (ScriptUsage == ENiagaraScriptUsage::EmitterSpawnScript || ScriptUsage == ENiagaraScriptUsage::EmitterUpdateScript)
1101   Возвращает ENiagaraScriptContextStaticSwitch::Emitter
1103 Возвращает ENiagaraScriptContextStaticSwitch::Particle
```

<a id="sym-369599"></a>

## FNiagaraUtilities::GetUniqueName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1106 · function

```
FName FNiagaraUtilities::GetUniqueName(FName CandidateName,const TSet<FName> & ExistingNames)
```

Границы Ctags · строки 1106–1138

```
1110 Объявляет — TSet<FName> ExistingNamesWithIndexZero;
1111 Перебор — for (FName ExistingName : ExistingNames)
1113   Вызывает ExistingNamesWithIndexZero.Add(FName(ExistingName, 0))
1115 Объявляет — FName CandidateNameWithIndexZero = FName(CandidateName, 0);
1117 Если (ExistingNamesWithIndexZero.Contains(CandidateNameWithIndexZero) == false)
1119   Возвращает CandidateName
1122 Объявляет — FString CandidateNameString = CandidateNameWithIndexZero.ToString();
1123 Объявляет — FString BaseNameString = CandidateNameString;
1124 Если (CandidateNameString.Len() >= 3 && CandidateNameString.Right(3).IsNumeric())
1126   Записывает в BaseNameString значение CandidateNameString.Left(CandidateNameString.Len() - 3)
1129 Объявляет — FName UniqueName = FName(*BaseNameString);
1130 Объявляет — int32 NameIndex = 1;
1131 Цикл с условием — while (ExistingNamesWithIndexZero.Contains(UniqueName))
1133   Записывает в UniqueName значение FName(*FString::Printf(TEXT("%s%03i"), *BaseNameString, NameIndex))
1134   Операция — NameIndex++
1137 Возвращает UniqueName
```

<a id="sym-369600"></a>

## FNiagaraUtilities::CreateRapidIterationConstantName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1140 · function

```
FString FNiagaraUtilities::CreateRapidIterationConstantName(FName InVariableName,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

AST · строки 1140–1181

```
1142 Объявляет — FNameBuilder ConstantName;
1144 Вызывает ConstantName.Append(PARAM_MAP_RAPID_ITERATION_BASE_STR)
1145 Вызывает ConstantName.AppendChar(TCHAR('.'))
1147 Если (InEmitterName != nullptr)
1149   Объявляет — FNameBuilder VariableSource(InVariableName);
1150   Объявляет — FStringView VariableView(VariableSource);
1152   Объявляет — constexpr TCHAR EmitterNamespace[] = TEXT("Emitter.");
1153   Объявляет — constexpr int32 EmitterNamespaceLength = UE_ARRAY_COUNT(EmitterNamespace) - 1;
1155   Объявляет — const int32 EmitterLocation = VariableView.Find(EmitterNamespace);
1156   Объявляет — const bool HasEmitterNamespace = EmitterLocation != INDEX_NONE && (EmitterLocation == 0 || VariableView[EmitterLocation - 1] == TCHAR('.')) && (VariableView.Len() > (EmitterLocation + EmitterNamespaceLength));
1160   Вызывает ConstantName.Append(InEmitterName)
1161   Вызывает ConstantName.AppendChar(TCHAR('.'))
1163   Если (HasEmitterNamespace)
1165     Вызывает ConstantName.Append(VariableView.Left(EmitterLocation))
1166     Вызывает ConstantName.Append(InEmitterName)
1167     Вызывает ConstantName.AppendChar(TCHAR('.'))
1168     Вызывает ConstantName.Append(VariableView.RightChop(EmitterLocation + EmitterNamespaceLength))
1170   Иначе
1172     Вызывает ConstantName.Append(VariableView)
1175 Иначе
1177   Вызывает InVariableName.AppendString(ConstantName)
1180 Возвращает ConstantName.ToString()
```

<a id="sym-369601"></a>

## FNiagaraUtilities::ConvertVariableToRapidIterationConstantName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1183 · function

```
FNiagaraVariable FNiagaraUtilities::ConvertVariableToRapidIterationConstantName(FNiagaraVariable InVar,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

AST · строки 1183–1190

```
1185 Объявляет — FNiagaraVariable Var = InVar;
1187 Вызывает Var.SetName(*CreateRapidIterationConstantName(Var.GetName(), InEmitterName, InUsage))
1189 Возвращает Var
```

<a id="sym-369602"></a>

## FNiagaraScriptDataInterfaceInfo::IsUserDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1192 · function

```
bool FNiagaraScriptDataInterfaceInfo::IsUserDataInterface() const
```

AST · строки 1192–1197

```
1194 Объявляет — TStringBuilder<128> NameBuilder;
1195 Вызывает Name.ToString(NameBuilder)
1196 Возвращает FCString::Strnicmp(NameBuilder.ToString(), PARAM_MAP_USER_STR, 5) == 0
```

<a id="sym-369603"></a>

## FNiagaraScriptResolvedDataInterfaceInfo::NeedsPerInstanceBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1199 · function

```
bool FNiagaraScriptResolvedDataInterfaceInfo::NeedsPerInstanceBinding() const
```

AST · строки 1199–1205

```
1201 Объявляет — FNameBuilder NameBuilder;
1202 Вызывает Name.ToString(NameBuilder)
1203 Возвращает NameBuilder.ToView().StartsWith(PARAM_MAP_USER_STR) || (ResolvedDataInterface != nullptr && ResolvedDataInterface->PerInstanceDataSize() > 0)
```

<a id="sym-369604"></a>

## FNiagaraScriptDataInterfaceCompileInfo::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1207 · function

```
bool FNiagaraScriptDataInterfaceCompileInfo::CanExecuteOnTarget(ENiagaraSimTarget SimTarget) const
```

AST · строки 1207–1217

```
1210 Объявляет — UNiagaraDataInterface* Obj = GetDefaultDataInterface();
1211 Если (Obj)
1213   Возвращает Obj->CanExecuteOnTarget(SimTarget)
1215 Вызывает UE_LOGF(LogNiagara, Error, "Failed to call CanExecuteOnTarget for DataInterface \"%ls\". Perhaps missing a plugin for your project?", *Name.ToString())
1216 Возвращает false
```

<a id="sym-369605"></a>

## FNiagaraScriptDataInterfaceCompileInfo::GetDefaultDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1219 · function

```
UNiagaraDataInterface * FNiagaraScriptDataInterfaceCompileInfo::GetDefaultDataInterface() const
```

AST · строки 1219–1238

```
1222 Если (Type.IsDataInterface())
1224   Объявляет — const UClass* TargetClass = const_cast<UClass*>(Type.GetClass());
1225   Если (TargetClass)
1227     Объявляет — UNiagaraDataInterface* Obj = Cast<UNiagaraDataInterface>(TargetClass->GetDefaultObject(false));
1228     Если (Obj)
1229       Возвращает Obj
1231     Вызывает UE_LOGF(LogNiagara, Error, "Failed to create default object for class \"%ls\". Perhaps missing a plugin for your project?", *TargetClass->GetName())
1232     Возвращает nullptr
1236 Вызывает UE_LOGF(LogNiagara, Error, "Failed to create default object for compiled variable \"%ls\". Perhaps missing a plugin for your project?", *this->Name.ToString())
1237 Возвращает nullptr
```

<a id="sym-369606"></a>

## FNiagaraScriptDataInterfaceCompileInfo::NeedsPerInstanceBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1240 · function

```
bool FNiagaraScriptDataInterfaceCompileInfo::NeedsPerInstanceBinding() const
```

AST · строки 1240–1255

```
1242 Объявляет — FNameBuilder NameBuilder;
1243 Вызывает Name.ToString(NameBuilder)
1244 Если (NameBuilder.ToView().StartsWith(TEXT("User.")))
1246   Возвращает true
1249 Объявляет — UNiagaraDataInterface* Obj = GetDefaultDataInterface();
1250 Если (Obj && Obj->PerInstanceDataSize() > 0)
1252   Возвращает true
1254 Возвращает false
```

<a id="sym-369607"></a>

## FNiagaraScriptDataInterfaceCompileInfo::MatchesClass

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1257 · function

```
bool FNiagaraScriptDataInterfaceCompileInfo::MatchesClass(const UClass * InClass) const
```

AST · строки 1257–1263

```
1259 Объявляет — UNiagaraDataInterface* Obj = GetDefaultDataInterface();
1260 Если (Obj && Obj->GetClass() == InClass)
1261   Возвращает true
1262 Возвращает false
```

<a id="sym-369608"></a>

## FNiagaraUtilities::DumpHLSLText

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1266 · function

```
void FNiagaraUtilities::DumpHLSLText(const FString & SourceCode,const FString & DebugName)
```

AST · строки 1266–1277

```
1268 Вызывает UE_LOGF(LogNiagara, Display, "Compile output as text: %ls", *DebugName)
1269 Вызывает UE_LOGF(LogNiagara, Display, "===================================================================================")
1270 Объявляет — TArray<FString> OutputByLines;
1271 Вызывает SourceCode.ParseIntoArrayLines(OutputByLines, false)
1272 Цикл — for (int32 i = 0; i < OutputByLines.Num(); i++)
1274   Вызывает UE_LOGF(LogNiagara, Display, "/*%04d*/\t\t%ls", i + 1, *OutputByLines[i])
1276 Вызывает UE_LOGF(LogNiagara, Display, "===================================================================================")
```

<a id="sym-369609"></a>

## FNiagaraUtilities::SystemInstanceIDToString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1279 · function

```
FString FNiagaraUtilities::SystemInstanceIDToString(FNiagaraSystemInstanceID ID)
```

AST · строки 1279–1292

```
1281 Объявляет — TCHAR Buffer[17];
1282 Объявляет — uint64 Value = ID;
1283 Цикл — for (int i = 15; i >= 0; --i)
1285   Объявляет — TCHAR ch = Value & 0xf;
1286   Обновляет Value операцией >>= с 4
1287   Записывает в Buffer[i] значение (ch >= 10 ? TCHAR('A' - 10) : TCHAR('0')) + ch
1289 Записывает в Buffer[16] значение 0
1291 Возвращает FString(Buffer)
```

<a id="sym-369610"></a>

## FNiagaraUtilities::BufferFormatToPixelFormat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1294 · function

```
TOptional<EPixelFormat> FNiagaraUtilities::BufferFormatToPixelFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,int NumberOfChannels,UObject * RequesterForDebugging)
```

AST · строки 1294–1353

```
1296 Если (!ensure(NumberOfChannels >= 1 && NumberOfChannels <= 4))
1298   Вызывает UE_LOGF(LogNiagara, Error, "Invalid number of channels %d", NumberOfChannels)
1299   Возвращает TOptional<EPixelFormat>()
1302 Операция — static_assert(int(ENiagaraGpuBufferFormat::Float) == 0);
1303 Операция — static_assert(int(ENiagaraGpuBufferFormat::HalfFloat) == 1);
1304 Операция — static_assert(int(ENiagaraGpuBufferFormat::UnsignedNormalizedByte) == 2);
1305 Объявляет — static const EPixelFormat FormatTable[4][int(ENiagaraGpuBufferFormat::Max)] = { {EPixelFormat::PF_R32_FLOAT, EPixelFormat::PF_R16F, EPixelFormat::PF_R8}, {EPixelFormat::PF_G32R32F, EPixelFormat::PF_G16R16F, EPixelFormat::PF_R8G8}, {EPixelFormat::PF_A32B32G32R32F, EPixelFormat::PF_FloatRGBA, EPixelFormat::PF_R8G8B8A8}, {EPixelFormat::PF_A32B32G32R32F, EPixelFormat::PF_FloatRGBA, EPixelFormat::PF_R8G8B8A8}, };
1313 Объявляет — static const TPair<EPixelFormat, EPixelFormat> FormatFallbacks[] = { TPairInitializer(EPixelFormat::PF_R8, EPixelFormat::PF_R16F), TPairInitializer(EPixelFormat::PF_R16F, EPixelFormat::PF_R32_FLOAT), TPairInitializer(EPixelFormat::PF_R32_FLOAT, EPixelFormat::PF_G32R32F), TPairInitializer(EPixelFormat::PF_R8G8, EPixelFormat::PF_G16R16F), TPairInitializer(EPixelFormat::PF_G16R16F, EPixelFormat::PF_G32R32F), TPairInitializer(EPixelFormat::PF_G32R32F, EPixelFormat::PF_A32B32G32R32F), TPairInitializer(EPixelFormat::PF_R8G8B8A8, EPixelFormat::PF_FloatRGBA), TPairInitializer(EPixelFormat::PF_FloatRGBA, EPixelFormat::PF_A32B32G32R32F), };
1327 Объявляет — EPixelFormat CurrentFormat = FormatTable[NumberOfChannels - 1][int(NiagaraFormat)];
1328 Цикл с условием — while (true)
1330   Если (UE::PixelFormat::HasCapabilities(CurrentFormat, RequiredCapabilities))
1332     Возвращает CurrentFormat
1335   Объявляет — bool bKeepTrying = false;
1336   Перебор — for (const TPair<EPixelFormat, EPixelFormat>& Fallback : FormatFallbacks)
1338     Если (Fallback.Key == CurrentFormat)
1340       Записывает в CurrentFormat значение Fallback.Value
1341       Записывает в bKeepTrying значение true
1342       Выходит из ближайшего цикла или switch — break;
1345   Если (bKeepTrying == false)
1347     Выходит из ближайшего цикла или switch — break;
1349 Операция — ;
1351 Вызывает UE_LOGF(LogNiagara, Error, "Could not find a valid EPixelFormat for NiagaraFormat(%ls) Channels(%d) Caps(%08x) for (%ls)", *StaticEnum<ENiagaraGpuBufferFormat>()->GetNameStringByValue(int64(NiagaraFormat)), NumberOfChannels, int(RequiredCapabilities), *GetFullNameSafe(RequesterForDebugging))
1352 Возвращает TOptional<EPixelFormat>()
```

<a id="sym-369611"></a>

## FNiagaraUtilities::BufferFormatToRenderTargetFormat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1355 · function

```
TOptional<ETextureRenderTargetFormat> FNiagaraUtilities::BufferFormatToRenderTargetFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,UObject * RequesterForDebugging)
```

AST · строки 1355–1384

```
1357 Выбор ветви — switch (NiagaraFormat)
1359   Ветка ENiagaraGpuBufferFormat::UnsignedNormalizedByte
1360     Если (UE::PixelFormat::HasCapabilities(EPixelFormat::PF_R8, RequiredCapabilities))
1362       Возвращает ETextureRenderTargetFormat::RTF_R8
1366   Ветка ENiagaraGpuBufferFormat::HalfFloat
1367     Если (UE::PixelFormat::HasCapabilities(EPixelFormat::PF_R16F, RequiredCapabilities))
1369       Возвращает ETextureRenderTargetFormat::RTF_R16f
1373   Ветка ENiagaraGpuBufferFormat::Float
1374     Если (UE::PixelFormat::HasCapabilities(EPixelFormat::PF_R32_FLOAT, RequiredCapabilities))
1376       Возвращает ETextureRenderTargetFormat::RTF_R32f
1380   Ветка default
1381     Вызывает UE_LOGF(LogNiagara, Error, "Could not find a valid ETextureRenderTargetFormat for NiagaraFormat(%ls) Caps(%08x) for (%ls)", *StaticEnum<ENiagaraGpuBufferFormat>()->GetNameStringByValue(int64(NiagaraFormat)), int(RequiredCapabilities), *GetFullNameSafe(RequesterForDebugging))
1382     Возвращает TOptional<ETextureRenderTargetFormat>()
```

<a id="sym-369612"></a>

## FNiagaraUtilities::BufferFormatToPixelFormat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1386 · function

```
TOptional<EPixelFormat> FNiagaraUtilities::BufferFormatToPixelFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,int NumberOfChannels)
```

Возвращает результат BufferFormatToPixelFormat с аргументами NiagaraFormat, RequiredCapabilities, NumberOfChannels, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1389

```
1388 Возвращает BufferFormatToPixelFormat(NiagaraFormat, RequiredCapabilities, NumberOfChannels, nullptr)
```

<a id="sym-369613"></a>

## FNiagaraUtilities::BufferFormatToRenderTargetFormat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1391 · function

```
TOptional<ETextureRenderTargetFormat> FNiagaraUtilities::BufferFormatToRenderTargetFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities)
```

Возвращает результат BufferFormatToRenderTargetFormat с аргументами NiagaraFormat, RequiredCapabilities, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1391–1394

```
1393 Возвращает BufferFormatToRenderTargetFormat(NiagaraFormat, RequiredCapabilities, nullptr)
```

<a id="sym-369614"></a>

## FNiagaraUtilities::SanitizeNameForObjectsAndPackages

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1396 · function

```
FString FNiagaraUtilities::SanitizeNameForObjectsAndPackages(const FString & InName)
```

AST · строки 1396–1415

```
1398 Объявляет — FString SanitizedName = InName;
1400 Объявляет — const TCHAR* InvalidObjectChar = INVALID_OBJECTNAME_CHARACTERS;
1401 Цикл с условием — while (*InvalidObjectChar)
1403   Вызывает SanitizedName.ReplaceCharInline(*InvalidObjectChar, TCHAR('_'), ESearchCase::CaseSensitive)
1404   Операция — ++InvalidObjectChar
1407 Объявляет — const TCHAR* InvalidPackageChar = INVALID_LONGPACKAGE_CHARACTERS;
1408 Цикл с условием — while (*InvalidPackageChar)
1410   Вызывает SanitizedName.ReplaceCharInline(*InvalidPackageChar, TCHAR('_'), ESearchCase::CaseSensitive)
1411   Операция — ++InvalidPackageChar
1414 Возвращает SanitizedName
```

<a id="sym-369615"></a>

## FNiagaraAliasContext::ChangeEmitterToEmitterName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1417 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterToEmitterName(const FString & InEmitterName)
```

Границы Ctags · строки 1417–1422

```
1419 Записывает в EmitterMapping значение TPair<FString, FString>(FNiagaraConstants::EmitterNamespaceString, InEmitterName)
1420 Записывает в EmitterName значение InEmitterName
1421 Возвращает *this
```

<a id="sym-369616"></a>

## FNiagaraAliasContext::ChangeEmitterNameToEmitter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1424 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterNameToEmitter(const FString & InEmitterName)
```

Границы Ctags · строки 1424–1429

```
1426 Записывает в EmitterMapping значение TPair<FString, FString>(InEmitterName, FNiagaraConstants::EmitterNamespaceString)
1427 Записывает в EmitterName значение InEmitterName
1428 Возвращает *this
```

<a id="sym-369617"></a>

## FNiagaraAliasContext::ChangeEmitterName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1431 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterName(const FString & InOldEmitterName,const FString & InNewEmitterName)
```

Границы Ctags · строки 1431–1436

```
1433 Записывает в EmitterMapping значение TPair<FString, FString>(InOldEmitterName, InNewEmitterName)
1434 Записывает в EmitterName значение InNewEmitterName
1435 Возвращает *this
```

<a id="sym-369618"></a>

## FNiagaraAliasContext::ChangeModuleToModuleName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1438 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleToModuleName(const FString & InModuleName)
```

Границы Ctags · строки 1438–1443

```
1440 Записывает в ModuleMapping значение TPair<FString, FString>(FNiagaraConstants::ModuleNamespaceString, InModuleName)
1441 Записывает в ModuleName значение InModuleName
1442 Возвращает *this
```

<a id="sym-369619"></a>

## FNiagaraAliasContext::ChangeModuleNameToModule

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1445 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleNameToModule(const FString & InModuleName)
```

Границы Ctags · строки 1445–1450

```
1447 Записывает в ModuleMapping значение TPair<FString, FString>(InModuleName, FNiagaraConstants::ModuleNamespaceString)
1448 Записывает в ModuleName значение InModuleName
1449 Возвращает *this
```

<a id="sym-369620"></a>

## FNiagaraAliasContext::ChangeModuleName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1452 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleName(const FString & InOldModuleName,const FString & InNewModuleName)
```

Границы Ctags · строки 1452–1457

```
1454 Записывает в ModuleMapping значение TPair<FString, FString>(InOldModuleName, InNewModuleName)
1455 Записывает в ModuleName значение InNewModuleName
1456 Возвращает *this
```

<a id="sym-369621"></a>

## FNiagaraAliasContext::ChangeStackContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1459 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeStackContext(const FString & InStackContextName)
```

Границы Ctags · строки 1459–1464

```
1461 Записывает в StackContextMapping значение TPair<FString, FString>(FNiagaraConstants::StackContextNamespaceString, InStackContextName)
1462 Записывает в StackContextName значение InStackContextName
1463 Возвращает *this
```

<a id="sym-369622"></a>

## FNiagaraAliasContext::ChangeRapidIterationParameterMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1466 · function

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeRapidIterationParameterMode(ERapidIterationParameterMode InMode)
```

Границы Ctags · строки 1466–1470

```
1468 Записывает в RapidIterationParameterMode значение InMode
1469 Возвращает *this
```

<a id="sym-369623"></a>

## AliasRapidIterationConstant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1472 · function

```
void AliasRapidIterationConstant(const FNiagaraAliasContext & InContext,TArray<FStringView,TInlineAllocator<16>> & InOutSplitName,int32 & OutAssignmentNamespaceIndex)
```

AST · строки 1472–1521

```
1474 Если (ensureMsgf(InContext.GetRapidIterationParameterMode() != FNiagaraAliasContext::ERapidIterationParameterMode::None, TEXT("Can not resolve a rapid iteration variable without specifying the mode in the context.")))
1478   Объявляет — int32 MinParts;
1479   Объявляет — int32 EmitterNameIndex;
1480   Объявляет — int32 ModuleNameIndex;
1482   Объявляет — const FNiagaraAliasContext::ERapidIterationParameterMode Mode = InContext.GetRapidIterationParameterMode();
1487   Объявляет — const bool bTreatAsSystemVariable = (Mode == FNiagaraAliasContext::ERapidIterationParameterMode::SystemScript) || (Mode == FNiagaraAliasContext::ERapidIterationParameterMode::StaticVariables && InOutSplitName.Num() == 3);
1490   Если (bTreatAsSystemVariable)
1492     Записывает в MinParts значение 3
1493     Записывает в EmitterNameIndex значение INDEX_NONE
1494     Записывает в ModuleNameIndex значение 1
1496   Иначе
1498     Записывает в MinParts значение 4
1499     Записывает в EmitterNameIndex значение 1
1500     Записывает в ModuleNameIndex значение 2
1503   Если (ensureAlwaysMsgf(InOutSplitName.Num() >= MinParts, TEXT("Can not resolve malformed rapid iteration parameter '%s' we expect %d parts"), *FString::Join(InOutSplitName, TEXT(".")), MinParts))
1505     Объявляет — const TOptional<TPair<FString, FString>>& EmitterMapping = InContext.GetEmitterMapping();
1506     Объявляет — const TOptional<TPair<FString, FString>>& ModuleMapping = InContext.GetModuleMapping();
1507     Если (EmitterNameIndex != INDEX_NONE && EmitterMapping.IsSet() && InOutSplitName[EmitterNameIndex].Equals(EmitterMapping.GetValue().Key))
1510       Записывает в InOutSplitName[EmitterNameIndex] значение EmitterMapping.GetValue().Value
1512     Если (ModuleMapping.IsSet() && InOutSplitName[ModuleNameIndex].Equals(ModuleMapping.GetValue().Key))
1515       Записывает в InOutSplitName[ModuleNameIndex] значение ModuleMapping.GetValue().Value
1518     Записывает в OutAssignmentNamespaceIndex значение InOutSplitName[ModuleNameIndex].StartsWith(FNiagaraConstants::AssignmentNodePrefixString) ? ModuleNameIndex + 1 : INDEX_NONE
```

<a id="sym-369624"></a>

## AliasEngineSuppliedEmitterValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1523 · function

```
void AliasEngineSuppliedEmitterValue(const FNiagaraAliasContext & InContext,TArray<FStringView,TInlineAllocator<16>> & InOutSplitName)
```

AST · строки 1523–1532

```
1527 Объявляет — const TOptional<TPair<FString, FString>>& EmitterMapping = InContext.GetEmitterMapping();
1528 Если (EmitterMapping.IsSet() && InOutSplitName.Num() > 2 && InOutSplitName[1].Equals(EmitterMapping.GetValue().Key))
1530   Записывает в InOutSplitName[1] значение EmitterMapping.GetValue().Value
```

<a id="sym-369625"></a>

## AliasStandardParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1534 · function

```
void AliasStandardParameter(const FNiagaraAliasContext & InContext,TArray<FStringView,TInlineAllocator<16>> & InOutSplitName,int32 & OutAssignmentNamespaceIndex)
```

AST · строки 1534–1573

```
1538 Объявляет — const TOptional<TPair<FString, FString>>& EmitterMapping = InContext.GetEmitterMapping();
1539 Объявляет — const TOptional<TPair<FString, FString>>& ModuleMapping = InContext.GetModuleMapping();
1540 Объявляет — const TOptional<TPair<FString, FString>>& StackContextMapping = InContext.GetStackContextMapping();
1543 Если (StackContextMapping.IsSet() && InOutSplitName[0].Equals(StackContextMapping.GetValue().Key))
1546   Записывает в InOutSplitName[0] значение StackContextMapping.GetValue().Value
1550 Если (EmitterMapping.IsSet() && InOutSplitName[0] == EmitterMapping.GetValue().Key)
1553   Записывает в InOutSplitName[0] значение EmitterMapping.GetValue().Value
1555 Иначе
1555   Если (ModuleMapping.IsSet() && InOutSplitName[0] == ModuleMapping.GetValue().Key)
1558     Записывает в InOutSplitName[0] значение ModuleMapping.GetValue().Value
1566 Если (InOutSplitName.Num() > 2 && ModuleMapping.IsSet() && InOutSplitName[1] == ModuleMapping.GetValue().Key)
1569   Записывает в InOutSplitName[1] значение ModuleMapping.GetValue().Value
1572 Записывает в OutAssignmentNamespaceIndex значение InOutSplitName[0].StartsWith(FNiagaraConstants::AssignmentNodePrefixString) ? 1 : INDEX_NONE
```

<a id="sym-369626"></a>

## AliasAssignmentInputNamespace

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1575 · function

```
void AliasAssignmentInputNamespace(const FNiagaraAliasContext & InContext,int32 & InAssignmentNamespaceIndex,TArray<FStringView,TInlineAllocator<16>> & InOutSplitName)
```

AST · строки 1575–1594

```
1577 Если (InAssignmentNamespaceIndex < InOutSplitName.Num())
1579   Объявляет — const TOptional<TPair<FString, FString>>& EmitterMapping = InContext.GetEmitterMapping();
1580   Объявляет — const TOptional<TPair<FString, FString>>& StackContextMapping = InContext.GetStackContextMapping();
1582   Если (StackContextMapping.IsSet() && InOutSplitName[InAssignmentNamespaceIndex].Equals(StackContextMapping.GetValue().Key))
1585     Записывает в InOutSplitName[InAssignmentNamespaceIndex] значение StackContextMapping.GetValue().Value
1588   Если (EmitterMapping.IsSet() && InOutSplitName[InAssignmentNamespaceIndex].Equals(EmitterMapping.GetValue().Key))
1591     Записывает в InOutSplitName[InAssignmentNamespaceIndex] значение EmitterMapping.GetValue().Value
```

<a id="sym-369627"></a>

## FNiagaraUtilities::ResolveAliases

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1596 · function

```
FNiagaraVariable FNiagaraUtilities::ResolveAliases(const FNiagaraVariable & InVar,const FNiagaraAliasContext & InContext)
```

AST · строки 1596–1628

```
1598 Объявляет — FNiagaraVariable OutVar = InVar;
1600 Объявляет — TStringBuilder<128> VarName;
1601 Вызывает InVar.GetName().ToString(VarName)
1602 Объявляет — TArray<FStringView, TInlineAllocator<16>> SplitName;
1603 Вызывает UE::String::ParseTokens(VarName, TEXT('.'), [&SplitName](FStringView Token) { SplitName.Add(Token); })
1605 Объявляет — int32 AssignmentNamespaceIndex = INDEX_NONE;
1606 Если (SplitName[0].Equals(FNiagaraConstants::RapidIterationParametersNamespaceString))
1608   Вызывает AliasRapidIterationConstant(InContext, SplitName, AssignmentNamespaceIndex)
1610 Иначе
1610   Если (SplitName[0].Equals(FNiagaraConstants::EngineNamespaceString))
1612     Вызывает AliasEngineSuppliedEmitterValue(InContext, SplitName)
1614   Иначе
1616     Вызывает AliasStandardParameter(InContext, SplitName, AssignmentNamespaceIndex)
1618 Если (AssignmentNamespaceIndex != INDEX_NONE)
1620   Вызывает AliasAssignmentInputNamespace(InContext, AssignmentNamespaceIndex, SplitName)
1623 Объявляет — TStringBuilder<128> OutVarStrName;
1624 Вызывает OutVarStrName.Join(SplitName, TEXT("."))
1626 Вызывает OutVar.SetName(OutVarStrName.ToString())
1627 Возвращает OutVar
```

<a id="sym-369628"></a>

## FNiagaraUtilities::ResolveAliases::__anon2afca2fe0802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1603 · function

```
FNiagaraUtilities::ResolveAliases::__anon2afca2fe0802(FStringView Token)
```

Лямбда AST · строки 1603–1603

```
1603 Захват лямбды — [&SplitName]
1603 Вызывает SplitName.Add(Token)
```

<a id="sym-369629"></a>

## FNiagaraUtilities::PrepareRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1631 · function

```
void FNiagaraUtilities::PrepareRapidIterationParameters(const TArray<UNiagaraScript * > & Scripts,const TMap<UNiagaraScript *,UNiagaraScript * > & ScriptDependencyMap,const TMap<UNiagaraScript *,FVersionedNiagaraEmitter> & ScriptToEmitterMap)
```

AST · строки 1631–1713

```
1633 Вызывает SCOPE_CYCLE_COUNTER(STAT_Niagara_Utilities_PrepareRapidIterationParameters)
1635 Объявляет — TMap<UNiagaraScript*, FNiagaraParameterStore> ScriptToPreparedParameterStoreMap;
1638 Перебор — for (UNiagaraScript* Script : Scripts)
1640   Объявляет — FNiagaraParameterStore& ParameterStoreToPrepare = ScriptToPreparedParameterStoreMap.FindOrAdd(Script);
1641   Вызывает Script->RapidIterationParameters.CopyParametersTo(ParameterStoreToPrepare, false, FNiagaraParameterStore::EDataInterfaceCopyMethod::None)
1642   Записывает в ParameterStoreToPrepare.ParameterGuidMapping значение Script->RapidIterationParameters.ParameterGuidMapping
1643   Вызывает checkf(ScriptToEmitterMap.Find(Script) != nullptr, TEXT("Script to emitter name map must have an entry for each script to be processed."))
1644   Если (const FVersionedNiagaraEmitter* Emitter = ScriptToEmitterMap.Find(Script))
1646     Если (Script->GetLatestSource())
1648       Вызывает Script->GetLatestSource()->CleanUpOldAndInitializeNewRapidIterationParameters(*Emitter, Script->GetUsage(), Script->GetUsageId(), ParameterStoreToPrepare)
1654 Цикл — for (auto It = ScriptToPreparedParameterStoreMap.CreateIterator(); It; ++It)
1656   Объявляет — UNiagaraScript* Script = It.Key();
1657   Объявляет — FNiagaraParameterStore& PreparedParameterStore = It.Value();
1658   Объявляет — UNiagaraScript*const* DependentScriptPtr = ScriptDependencyMap.Find(Script);
1659   Если (DependentScriptPtr != nullptr)
1661     Объявляет — UNiagaraScript* DependentScript = *DependentScriptPtr;
1662     Объявляет — FNiagaraParameterStore* DependentPreparedParameterStore = ScriptToPreparedParameterStoreMap.Find(DependentScript);
1663     Вызывает checkf(DependentPreparedParameterStore != nullptr, TEXT("Dependent scripts must be one of the scripts being processed."))
1664     Вызывает PreparedParameterStore.CopyParametersTo(*DependentPreparedParameterStore, false, FNiagaraParameterStore::EDataInterfaceCopyMethod::None)
1669 Цикл — for (auto It = ScriptToPreparedParameterStoreMap.CreateIterator(); It; ++It)
1671   Объявляет — UNiagaraScript* Script = It.Key();
1672   Объявляет — FNiagaraParameterStore& PreparedParameterStore = It.Value();
1674   Объявляет — auto RapidIterationParameters = Script->RapidIterationParameters.ReadParameterVariables();
1676   Объявляет — bool bOverwriteParameters = false;
1677   Если (RapidIterationParameters.Num() != PreparedParameterStore.ReadParameterVariables().Num())
1679     Записывает в bOverwriteParameters значение true
1681   Иначе
1683     Перебор — for (const FNiagaraVariableWithOffset& ParamWithOffset : RapidIterationParameters)
1685       Объявляет — const FNiagaraVariable& SourceParameter = ParamWithOffset;
1686       Объявляет — const int32 SourceOffset = ParamWithOffset.Offset;
1688       Объявляет — int32 PreparedOffset = PreparedParameterStore.IndexOf(SourceParameter);
1689       Если (PreparedOffset == INDEX_NONE)
1691         Записывает в bOverwriteParameters значение true
1692         Выходит из ближайшего цикла или switch — break;
1694       Иначе
1696         Если (FMemory::Memcmp( Script->RapidIterationParameters.GetParameterData(SourceOffset, SourceParameter.GetType()), PreparedParameterStore.GetParameterData(PreparedOffset, SourceParameter.GetType()), SourceParameter.GetSizeInBytes()) != 0)
1701           Записывает в bOverwriteParameters значение true
1702           Выходит из ближайшего цикла или switch — break;
1708   Если (bOverwriteParameters)
1710     Записывает в Script->RapidIterationParameters значение PreparedParameterStore
```

<a id="sym-369630"></a>

## FNiagaraUtilities::AreTypesAssignable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1715 · function

```
bool FNiagaraUtilities::AreTypesAssignable(const FNiagaraTypeDefinition & FromType,const FNiagaraTypeDefinition & ToType)
```

AST · строки 1715–1726

```
1717 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
1718 Объявляет — bool bStrictAssignable = (FromType == ToType) || (FromType.IsStatic() && !ToType.IsStatic() && FromType == ToType.ToStaticDef());
1719 Если (Settings->bEnforceStrictStackTypes)
1721   Возвращает bStrictAssignable
1723 Возвращает bStrictAssignable || (FromType == FNiagaraTypeDefinition::GetPositionDef() && ToType == FNiagaraTypeDefinition::GetVec3Def()) || (ToType == FNiagaraTypeDefinition::GetPositionDef() && FromType == FNiagaraTypeDefinition::GetVec3Def())
```

<a id="sym-369631"></a>

## FNiagaraUserParameterBinding::FNiagaraUserParameterBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1732 · function

```
FNiagaraUserParameterBinding::FNiagaraUserParameterBinding()
```

AST · строки 1732–1736

```
1733 Инициализирует — : Parameter(FNiagaraTypeDefinition::GetUObjectDef(), NAME_None)
1734 Пустое тело функции.
```

<a id="sym-369632"></a>

## FNiagaraUserParameterBinding::FNiagaraUserParameterBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1738 · function

```
FNiagaraUserParameterBinding::FNiagaraUserParameterBinding(const FNiagaraTypeDefinition & InMaterialDef)
```

AST · строки 1738–1741

```
1739 Инициализирует — : Parameter(InMaterialDef, NAME_None)
1740 Пустое тело функции.
```

<a id="sym-369633"></a>

## FVMExternalFunctionBindingInfo::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1745 · function

```
bool FVMExternalFunctionBindingInfo::Serialize(FArchive & Ar)
```

AST · строки 1745–1768

```
1747 Вызывает Ar.UsingCustomVersion(FNiagaraCustomVersion::GUID)
1749 Если (Ar.IsLoading() || Ar.IsSaving())
1751   Объявляет — UScriptStruct* Struct = FVMExternalFunctionBindingInfo::StaticStruct();
1752   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
1755 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1756   Объявляет — const int32 NiagaraVersion = Ar.CustomVer(FNiagaraCustomVersion::GUID);
1758   Если (NiagaraVersion < FNiagaraCustomVersion::MemorySaving)
1760     Цикл — for (auto it = Specifiers_DEPRECATED.CreateConstIterator(); it; ++it)
1762       Вызывает FunctionSpecifiers.Emplace(it->Key, it->Value)
1767 Возвращает true
```

<a id="sym-369634"></a>

## FSynchronizeWithParameterDefinitionsArgs::FSynchronizeWithParameterDefinitionsArgs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1776 · function

```
FSynchronizeWithParameterDefinitionsArgs::FSynchronizeWithParameterDefinitionsArgs()
```

AST · строки 1776–1784

```
1777 Инициализирует — : SpecificDefinitionsUniqueIds(TArray<FGuid>()) , SpecificDestScriptVarIds(TArray<FGuid>()) , bForceGatherDefinitions(false) , bForceSynchronizeParameters(false) , bSubscribeAllNameMatchParameters(false) , AdditionalOldToNewNames()
1783 Пустое тело функции.
```

<a id="sym-369635"></a>

## ToNiagaraPooling

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1787 · function

```
ENCPoolMethod ToNiagaraPooling(EPSCPoolMethod PoolingMethod)
```

AST · строки 1787–1798

```
1789 Если (PoolingMethod == EPSCPoolMethod::AutoRelease)
1791   Возвращает ENCPoolMethod::AutoRelease
1793 Если (PoolingMethod == EPSCPoolMethod::ManualRelease)
1795   Возвращает ENCPoolMethod::ManualRelease
1797 Возвращает ENCPoolMethod::None
```

<a id="sym-369636"></a>

## ToPSCPoolMethod

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1800 · function

```
EPSCPoolMethod ToPSCPoolMethod(ENCPoolMethod PoolingMethod)
```

AST · строки 1800–1811

```
1802 Если (PoolingMethod == ENCPoolMethod::AutoRelease)
1804   Возвращает EPSCPoolMethod::AutoRelease
1806 Если (PoolingMethod == ENCPoolMethod::ManualRelease)
1808   Возвращает EPSCPoolMethod::ManualRelease
1810 Возвращает EPSCPoolMethod::None
```

<a id="sym-369637"></a>

## FNiagaraFunctionSignature::GetVariadicInputs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1816 · function

```
void FNiagaraFunctionSignature::GetVariadicInputs(TArray<FNiagaraVariableBase> & OutVariadicInputs) const
```

AST · строки 1816–1840

```
1818 Если (!VariadicInput())
1820   Завершает вызов без значения
1823 Объявляет — static const FNiagaraVariableBase InstDataVar(FNiagaraTypeDefinition::GetIntDef(), TEXT("InstanceData"));
1824 Вызывает OutVariadicInputs.Reset(NumOptionalInputs())
1825 Объявляет — int32 NumInputs = 0;
1826 Перебор — for (const FNiagaraVariableBase& Param : Inputs)
1828   Если (Param == InstDataVar)
1830     Переходит к следующей итерации — continue;
1833   Если (NumInputs++ < VariadicInputStartIndex())
1835     Переходит к следующей итерации — continue;
1838   Вызывает OutVariadicInputs.Emplace(Param)
```

<a id="sym-369638"></a>

## FNiagaraFunctionSignature::GetVariadicOutputs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCommon.cpp, строка 1842 · function

```
void FNiagaraFunctionSignature::GetVariadicOutputs(TArray<FNiagaraVariableBase> & OutVariadicOutputs) const
```

AST · строки 1842–1860

```
1844 Если (!VariadicOutput())
1846   Завершает вызов без значения
1849 Вызывает OutVariadicOutputs.Reset(NumOptionalOutputs())
1850 Объявляет — int32 NumOutputs = 0;
1851 Перебор — for (const FNiagaraVariableBase& Param : Outputs)
1853   Если (NumOutputs++ < VariadicOutputStartIndex())
1855     Переходит к следующей итерации — continue;
1858   Вызывает OutVariadicOutputs.Emplace(Param)
```

<a id="sym-369639"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 47 · function

```
bool operator ==(const FNiagaraVMExecutableByteCode & Lhs,const FNiagaraVMExecutableByteCode & Rhs)
```

AST · строки 47–50

```
49 Возвращает Lhs.GetData() == Rhs.GetData()
```

<a id="sym-369640"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 52 · function

```
bool operator ==(const FNiagaraParameters & Lhs,const FNiagaraParameters & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Parameters и правого операнда Rhs.Parameters.

AST · строки 52–55

```
54 Возвращает Lhs.Parameters == Rhs.Parameters
```

<a id="sym-369641"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 57 · function

```
bool operator ==(const FNiagaraScriptDataUsageInfo & Lhs,const FNiagaraScriptDataUsageInfo & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.bReadsAttributeData и правого операнда Rhs.bReadsAttributeData.

AST · строки 57–60

```
59 Возвращает Lhs.bReadsAttributeData == Rhs.bReadsAttributeData
```

<a id="sym-369642"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 63 · function

```
bool operator ==(const FShaderParametersMetadata & Lhs,const FShaderParametersMetadata & Rhs)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-369643"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 67 · function

```
bool operator ==(const FNiagaraDataInterfaceGPUParamInfo & Lhs,const FNiagaraDataInterfaceGPUParamInfo & Rhs)
```

AST · строки 67–73

```
69 Возвращает Lhs.DataInterfaceHLSLSymbol == Rhs.DataInterfaceHLSLSymbol && Lhs.DIClassName == Rhs.DIClassName && Lhs.ShaderParametersOffset == Rhs.ShaderParametersOffset && Lhs.GeneratedFunctions == Rhs.GeneratedFunctions
```

<a id="sym-369644"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 75 · function

```
bool operator ==(const FVMFunctionSpecifier & Lhs,const FVMFunctionSpecifier & Rhs)
```

AST · строки 75–79

```
77 Возвращает Lhs.Key == Rhs.Key && Lhs.Value == Rhs.Value
```

<a id="sym-369645"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 81 · function

```
bool operator ==(const FVMExternalFunctionBindingInfo & Lhs,const FVMExternalFunctionBindingInfo & Rhs)
```

AST · строки 81–88

```
83 Возвращает Lhs.Name == Rhs.Name && Lhs.OwnerName == Rhs.OwnerName && Lhs.InputParamLocations == Rhs.InputParamLocations && Lhs.NumOutputs == Rhs.NumOutputs && Lhs.FunctionSpecifiers == Rhs.FunctionSpecifiers
```

<a id="sym-369646"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 90 · function

```
bool operator ==(const FNiagaraScriptDataInterfaceCompileInfo & Lhs,const FNiagaraScriptDataInterfaceCompileInfo & Rhs)
```

AST · строки 90–99

```
92 Возвращает Lhs.Name == Rhs.Name && Lhs.UserPtrIdx == Rhs.UserPtrIdx && Lhs.Type == Rhs.Type && Lhs.RegisteredFunctions == Rhs.RegisteredFunctions && Lhs.RegisteredParameterMapRead == Rhs.RegisteredParameterMapRead && Lhs.RegisteredParameterMapWrite == Rhs.RegisteredParameterMapWrite && Lhs.bIsPlaceholder == Rhs.bIsPlaceholder
```

<a id="sym-369647"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 101 · function

```
bool operator ==(const FNiagaraShaderScriptParametersMetadata & Lhs,const FNiagaraShaderScriptParametersMetadata & Rhs)
```

AST · строки 101–107

```
103 Возвращает Lhs.DataInterfaceParamInfo == Rhs.DataInterfaceParamInfo && Lhs.LooseMetadataNames == Rhs.LooseMetadataNames && Lhs.StructIncludeInfos == Rhs.StructIncludeInfos && Lhs.ShaderParametersMetadata == Rhs.ShaderParametersMetadata
```

<a id="sym-369648"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 109 · function

```
bool operator ==(const FNiagaraCompileEvent & Lhs,const FNiagaraCompileEvent & Rhs)
```

AST · строки 109–118

```
111 Возвращает Lhs.Severity == Rhs.Severity && Lhs.Message == Rhs.Message && Lhs.ShortDescription == Rhs.ShortDescription && Lhs.NodeGuid == Rhs.NodeGuid && Lhs.PinGuid == Rhs.PinGuid && Lhs.StackGuids == Rhs.StackGuids && Lhs.Source == Rhs.Source
```

<a id="sym-369649"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 120 · function

```
bool operator ==(const FSimulationStageMetaData & Lhs,const FSimulationStageMetaData & Rhs)
```

AST · строки 120–146

```
122 Возвращает Lhs.SimulationStageName == Rhs.SimulationStageName && Lhs.EnabledBinding == Rhs.EnabledBinding && Lhs.ElementCount == Rhs.ElementCount && Lhs.ElementCountXBinding == Rhs.ElementCountXBinding && Lhs.ElementCountYBinding == Rhs.ElementCountYBinding && Lhs.ElementCountZBinding == Rhs.ElementCountZBinding && Lhs.IterationSourceType == Rhs.IterationSourceType && Lhs.IterationDataInterface == Rhs.IterationDataInterface && Lhs.IterationDirectBinding == Rhs.IterationDirectBinding && Lhs.ExecuteBehavior == Rhs.ExecuteBehavior && Lhs.bWritesParticles == Rhs.bWritesParticles && Lhs.bPartialParticleUpdate == Rhs.bPartialParticleUpdate && Lhs.bParticleIterationStateEnabled == Rhs.bParticleIterationStateEnabled && Lhs.bGpuIndirectDispatch == Rhs.bGpuIndirectDispatch && Lhs.ParticleIterationStateBinding == Rhs.ParticleIterationStateBinding && Lhs.ParticleIterationStateComponentIndex == Rhs.ParticleIterationStateComponentIndex && Lhs.ParticleIterationStateRange == Rhs.ParticleIterationStateRange && Lhs.OutputDestinations == Rhs.OutputDestinations && Lhs.InputDataInterfaces == Rhs.InputDataInterfaces && Lhs.NumIterations == Rhs.NumIterations && Lhs.NumIterationsBinding == Rhs.NumIterationsBinding && Lhs.GpuDispatchType == Rhs.GpuDispatchType && Lhs.GpuDirectDispatchElementType == Rhs.GpuDirectDispatchElementType && Lhs.GpuDispatchNumThreads == Rhs.GpuDispatchNumThreads
```

<a id="sym-369650"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 148 · function

```
bool operator ==(const FNiagaraDataSetProperties & Lhs,const FNiagaraDataSetProperties & Rhs)
```

AST · строки 148–152

```
150 Возвращает Lhs.ID == Rhs.ID && Lhs.Variables == Rhs.Variables
```

<a id="sym-369651"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 154 · function

```
bool operator ==(const FNiagaraCompilerTag & Lhs,const FNiagaraCompilerTag & Rhs)
```

AST · строки 154–158

```
156 Возвращает Lhs.Variable == Rhs.Variable && Lhs.StringValue == Rhs.StringValue
```

<a id="sym-369652"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 160 · function

```
bool operator ==(const FNiagaraDataInterfaceStructIncludeInfo & Lhs,const FNiagaraDataInterfaceStructIncludeInfo & Rhs)
```

AST · строки 160–164

```
162 Возвращает Lhs.StructMetadata == Rhs.StructMetadata && Lhs.ParamterOffset == Rhs.ParamterOffset
```

<a id="sym-369653"></a>

## operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 166 · function

```
bool operator ==(const FNiagaraShaderScriptExternalConstant & Lhs,const FNiagaraShaderScriptExternalConstant & Rhs)
```

AST · строки 166–170

```
168 Возвращает Lhs.Type == Rhs.Type && Lhs.Name == Rhs.Name
```

<a id="sym-369654"></a>

## FNiagaraActiveCompilationAsyncTask::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 175 · function

```
void FNiagaraActiveCompilationAsyncTask::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-369655"></a>

## FNiagaraActiveCompilationAsyncTask::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 178 · function

```
FString FNiagaraActiveCompilationAsyncTask::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraActiveCompilationAsyncTask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает TEXT("FNiagaraActiveCompilationAsyncTask")
```

<a id="sym-369656"></a>

## FNiagaraActiveCompilationAsyncTask::Launch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 183 · function

```
bool FNiagaraActiveCompilationAsyncTask::Launch(const FNiagaraCompilationOptions & Options)
```

AST · строки 183–193

```
185 Записывает в TaskStartTime значение FPlatformTime::Seconds()
186 Записывает в bForced значение Options.bForced
188 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
190 Записывает в CompileRequestHandle значение NiagaraModule.RequestCompileSystem(Options.System, bForced, Options.TargetPlatform)
192 Возвращает CompileRequestHandle != INDEX_NONE
```

<a id="sym-369657"></a>

## FNiagaraActiveCompilationAsyncTask::Abort

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 195 · function

```
void FNiagaraActiveCompilationAsyncTask::Abort()
```

AST · строки 195–201

```
197 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
198 Вызывает NiagaraModule.AbortSystemCompile(CompileRequestHandle)
200 Записывает в bShouldApply значение false
```

<a id="sym-369658"></a>

## FNiagaraActiveCompilationAsyncTask::ValidateConsistentResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 203 · function

```
bool FNiagaraActiveCompilationAsyncTask::ValidateConsistentResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 203–270

```
205 Объявляет — const UNiagaraScript* SystemSpawnScript = Options.System->GetSystemSpawnScript();
206 Объявляет — const UNiagaraScript* SystemUpdateScript = Options.System->GetSystemUpdateScript();
210 Объявляет — const FNiagaraScriptAsyncCompileData* SpawnScriptRequest = CompileResults.CompileResultMap.Find(SystemSpawnScript);
211 Объявляет — const FNiagaraScriptAsyncCompileData* UpdateScriptRequest = CompileResults.CompileResultMap.Find(SystemUpdateScript);
213 Объявляет — const bool SpawnScriptValid = SpawnScriptRequest && SpawnScriptRequest->ExeData.IsValid() && SpawnScriptRequest->ExeData->LastCompileStatus != ENiagaraScriptCompileStatus::NCS_Error;
217 Объявляет — const bool UpdateScriptValid = UpdateScriptRequest && UpdateScriptRequest->ExeData.IsValid() && UpdateScriptRequest->ExeData->LastCompileStatus != ENiagaraScriptCompileStatus::NCS_Error;
221 Если (SpawnScriptValid && UpdateScriptValid)
223   Если (SpawnScriptRequest->ExeData->Attributes != UpdateScriptRequest->ExeData->Attributes)
229     Если (bForced)
231       Объявляет — FString MissingAttributes;
232       Объявляет — FString AdditionalAttributes;
234       Перебор — for (const auto& SpawnAttrib : SpawnScriptRequest->ExeData->Attributes)
236         Если (!UpdateScriptRequest->ExeData->Attributes.Contains(SpawnAttrib))
238           Вызывает MissingAttributes.Appendf(TEXT("%s%s"), MissingAttributes.Len() ? TEXT(", ") : TEXT(""), *SpawnAttrib.GetName().ToString())
242       Перебор — for (const auto& UpdateAttrib : UpdateScriptRequest->ExeData->Attributes)
244         Если (!SpawnScriptRequest->ExeData->Attributes.Contains(UpdateAttrib))
246           Вызывает AdditionalAttributes.Appendf(TEXT("%s%s"), AdditionalAttributes.Len() ? TEXT(", ") : TEXT(""), *UpdateAttrib.GetName().ToString())
250       Объявляет — FNiagaraCompileEvent AttributeMismatchEvent( FNiagaraCompileEventSeverity::Error, FText::Format(LOCTEXT("SystemScriptAttributeMismatchError", "System Spawn/Update scripts have attributes which don't match!\n\tMissing update attributes: {0}\n\tAdditional update attributes: {1}"), FText::FromString(MissingAttributes), FText::FromString(AdditionalAttributes)) .ToString());
257       Записывает в SpawnScriptRequest->ExeData->LastCompileStatus значение ENiagaraScriptCompileStatus::NCS_Error
258       Вызывает SpawnScriptRequest->ExeData->LastCompileEvents.Add(AttributeMismatchEvent)
260     Иначе
262       Вызывает UE_LOGF(LogNiagara, Log, "Failed to generate consistent results for System spawn and update scripts for system %ls.", *Options.System->GetFullName())
265     Возвращает false
269 Возвращает true
```

<a id="sym-369659"></a>

## FNiagaraActiveCompilationAsyncTask::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 272 · function

```
bool FNiagaraActiveCompilationAsyncTask::QueryCompileComplete(const FNiagaraQueryCompilationOptions & Options)
```

AST · строки 272–289

```
274 Если (CompileRequestHandle == INDEX_NONE)
276   Возвращает true
279 Вызывает check(IsInGameThread())
280 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::Get().LoadModuleChecked<INiagaraModule>(TEXT("Niagara"));
282 Объявляет — constexpr bool bPeek = false;
283 Если (NiagaraModule.PollSystemCompile(CompileRequestHandle, CompileResults, Options.bWait, bPeek))
285   Записывает в CompileRequestHandle значение INDEX_NONE
286   Возвращает true
288 Возвращает false
```

<a id="sym-369660"></a>

## FNiagaraActiveCompilationAsyncTask::Apply

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 291 · function

```
void FNiagaraActiveCompilationAsyncTask::Apply(const FNiagaraQueryCompilationOptions & Options)
```

AST · строки 291–385

```
300 Объявляет — constexpr bool bAllowParameterRemoval = false;
302 Объявляет — auto GetValidTargetScript = [](UNiagaraScript* Script) -> UNiagaraScript* { return ::IsValid(Script) ? Script : nullptr; };
307 Цикл — for (FNiagaraSystemAsyncCompileResults::FCompileResultMap::TConstIterator ResultIt(CompileResults.CompileResultMap); ResultIt; ++ResultIt)
311   Объявляет — const FNiagaraScriptAsyncCompileData& ScriptCompileData = ResultIt->Value;
313   Если (UNiagaraScript* TargetScript = GetValidTargetScript(ResultIt->Key))
315     Вызывает TargetScript->ApplyRapidIterationParameters(ScriptCompileData.RapidIterationParameters, bAllowParameterRemoval)
320 Цикл — for (FNiagaraSystemAsyncCompileResults::FCompileResultMap::TConstIterator ResultIt(CompileResults.CompileResultMap); ResultIt; ++ResultIt)
324   Если (UNiagaraScript* TargetScript = GetValidTargetScript(ResultIt->Key))
326     Объявляет — const FNiagaraScriptAsyncCompileData& ScriptCompileData = ResultIt->Value;
328     Если (ScriptCompileData.ExeData.IsValid())
333       Объявляет — FNiagaraVMExecutableDataId UpdatedCompileId;
334       Вызывает TargetScript->ComputeVMCompilationId(UpdatedCompileId, FGuid())
336       Объявляет — TMap<FName, UNiagaraDataInterface*> ObjectNameMap;
343       Если (const UNiagaraScriptSourceBase* ScriptSource = TargetScript->GetLatestSource())
345         Записывает в ObjectNameMap значение ScriptSource->ComputeObjectNameMap(*Options.System, TargetScript->GetUsage(), TargetScript->GetUsageId(), ScriptCompileData.UniqueEmitterName)
348       Объявляет — constexpr bool bApplyRapidIterationParameters = false;
349       Вызывает TargetScript->SetVMCompilationResults( UpdatedCompileId, *ScriptCompileData.ExeData, ScriptCompileData.UniqueEmitterName, ObjectNameMap, bApplyRapidIterationParameters)
356       Если (!ScriptCompileData.CompiledShaders.IsEmpty())
358         Перебор — for (const FNiagaraCompiledShaderInfo& ShaderMapInfo : ScriptCompileData.CompiledShaders)
360           Вызывает TargetScript->SetComputeCompilationResults( ShaderMapInfo.TargetPlatform, ShaderMapInfo.ShaderPlatform, ShaderMapInfo.FeatureLevel, ScriptCompileData.ExeData->ShaderScriptParametersMetadata, ShaderMapInfo.CompiledShader, ShaderMapInfo.CompilationErrors)
375 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = Options.System->GetExposedParameters();
377 Перебор — for (const FNiagaraVariable& ExposedVariable : CompileResults.ExposedVariables)
379   Если (!ExposedParameters.FindParameterOffset(ExposedVariable))
381     Вызывает ExposedParameters.AddParameter(ExposedVariable, true, false)
```

<a id="sym-369661"></a>

## FNiagaraActiveCompilationAsyncTask::Apply::__anonb44e53a90102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 303 · function

```
UNiagaraScript * FNiagaraActiveCompilationAsyncTask::Apply::__anonb44e53a90102(UNiagaraScript* Script)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — []
304 Возвращает ::IsValid(Script) ? Script : nullptr
```

<a id="sym-369662"></a>

## FNiagaraActiveCompilationAsyncTask::ReportResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 387 · function

```
void FNiagaraActiveCompilationAsyncTask::ReportResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 387–409

```
389 Объявляет — const float ElapsedWallTime = (float)(FPlatformTime::Seconds() - TaskStartTime);
391 Вызывает UE_LOGF(LogNiagara, Log, "Compiling System %ls took %f sec (time since issued).", *Options.System->GetFullName(), ElapsedWallTime)
394 Если (Options.bGenerateTimingsFile)
396   Объявляет — FNiagaraSystemCompileMetrics SystemMetrics;
397   Записывает в SystemMetrics.SystemCompileWallTime значение ElapsedWallTime
398   Вызывает SystemMetrics.ScriptMetrics.Reserve(CompileResults.CompileResultMap.Num())
400   Цикл — for (FNiagaraSystemAsyncCompileResults::FCompileResultMap::TConstIterator ResultIt(CompileResults.CompileResultMap); ResultIt; ++ResultIt)
404     Вызывает SystemMetrics.ScriptMetrics.Add(ResultIt.Key(), ResultIt.Value().CompileMetrics)
407   Вызывает WriteTimingsEntry(TEXT("AsyncTask Compilation"), Options, SystemMetrics)
```

<a id="sym-369663"></a>

## FNiagaraActiveCompilationAsyncTask::BlocksGarbageCollection

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 411 · function

```
bool FNiagaraActiveCompilationAsyncTask::BlocksGarbageCollection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 411–414

```
413 Возвращает false
```

<a id="sym-369664"></a>

## FNiagaraActiveCompilationVerify::FNiagaraActiveCompilationVerify

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 423 · function

```
FNiagaraActiveCompilationVerify::FNiagaraActiveCompilationVerify()
```

AST · строки 423–427

```
425 Записывает в AsyncTaskRequest значение MakeUnique<FNiagaraActiveCompilationAsyncTask>()
426 Записывает в DefaultRequest значение MakeUnique<FNiagaraActiveCompilationDefault>()
```

<a id="sym-369665"></a>

## FNiagaraActiveCompilationVerify::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 429 · function

```
void FNiagaraActiveCompilationVerify::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 429–433

```
431 Вызывает AsyncTaskRequest->AddReferencedObjects(Collector)
432 Вызывает DefaultRequest->AddReferencedObjects(Collector)
```

<a id="sym-369666"></a>

## FNiagaraActiveCompilationVerify::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 434 · function

```
FString FNiagaraActiveCompilationVerify::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraActiveCompilationVerify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает TEXT("FNiagaraActiveCompilationVerify")
```

<a id="sym-369667"></a>

## FNiagaraActiveCompilationVerify::Launch

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 439 · function

```
bool FNiagaraActiveCompilationVerify::Launch(const FNiagaraCompilationOptions & Options)
```

AST · строки 439–449

```
441 Записывает в bForced значение Options.bForced
443 Объявляет — const bool AsyncLaunched = AsyncTaskRequest->Launch(Options);
444 Объявляет — const bool DefaultLaunched = DefaultRequest->Launch(Options);
446 Вызывает check(AsyncLaunched == DefaultLaunched)
448 Возвращает AsyncLaunched || DefaultLaunched
```

<a id="sym-369668"></a>

## FNiagaraActiveCompilationVerify::Abort

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 451 · function

```
void FNiagaraActiveCompilationVerify::Abort()
```

AST · строки 451–455

```
453 Вызывает AsyncTaskRequest->Abort()
454 Вызывает DefaultRequest->Abort()
```

<a id="sym-369669"></a>

## FNiagaraActiveCompilationVerify::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 457 · function

```
bool FNiagaraActiveCompilationVerify::QueryCompileComplete(const FNiagaraQueryCompilationOptions & Options)
```

AST · строки 457–463

```
459 Объявляет — const bool AsyncComplete = AsyncTaskRequest->QueryCompileComplete(Options);
460 Объявляет — const bool DefaultComplete = DefaultRequest->QueryCompileComplete(Options);
462 Возвращает AsyncComplete && DefaultComplete
```

<a id="sym-369670"></a>

## FNiagaraActiveCompilationVerify::ValidateConsistentResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 465 · function

```
bool FNiagaraActiveCompilationVerify::ValidateConsistentResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 465–472

```
467 Объявляет — bool DefaultValid = DefaultRequest->ValidateConsistentResults(Options);
468 Объявляет — bool AsyncTaskValid = AsyncTaskRequest->ValidateConsistentResults(Options);
471 Возвращает DefaultValid && AsyncTaskValid
```

<a id="sym-369671"></a>

## FNiagaraActiveCompilationVerify::Apply

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 474 · function

```
void FNiagaraActiveCompilationVerify::Apply(const FNiagaraQueryCompilationOptions & Options)
```

Передаёт управление DefaultRequest->Apply с аргументами Options. Сам вызов записан как отдельная инструкция.

AST · строки 474–478

```
477 Вызывает DefaultRequest->Apply(Options)
```

<a id="sym-369672"></a>

## FNiagaraActiveCompilationVerify::ReportResults

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 480 · function

```
void FNiagaraActiveCompilationVerify::ReportResults(const FNiagaraQueryCompilationOptions & Options) const
```

AST · строки 480–534

```
482 Объявляет — auto VariableLess = [](const FNiagaraVariableBase& Lhs, const FNiagaraVariableBase& Rhs) -> bool { return Lhs.GetName().LexicalLess(Rhs.GetName()); };
489 Объявляет — TArray<FNiagaraVariable> DefaultExposedVariables;
491 Объявляет — TSet<FNiagaraVariable> UniqueDefaultExposedVariables;
492 Перебор — for (FNiagaraActiveCompilationDefault::FAsyncTaskPtr TaskPtr : DefaultRequest->Tasks)
494   Вызывает UniqueDefaultExposedVariables.Append(TaskPtr->EncounteredExposedVars)
497 Записывает в DefaultExposedVariables значение UniqueDefaultExposedVariables.Array()
498 Вызывает DefaultExposedVariables.Sort(VariableLess)
501 Объявляет — TArray<FNiagaraVariable> AsyncTaskExposedVariables;
503 Объявляет — TSet<FNiagaraVariable> UniqueAsyncTaskExposedVariables(AsyncTaskRequest->CompileResults.ExposedVariables);
505 Записывает в AsyncTaskExposedVariables значение UniqueAsyncTaskExposedVariables.Array()
506 Вызывает AsyncTaskExposedVariables.Sort(VariableLess)
509 Вызывает EvaluateTest(Options, nullptr, DefaultExposedVariables == AsyncTaskExposedVariables, TEXT("Comparing ExposedVariables"))
514 Операция — using FExeDataPair = TTuple<TSharedPtr<FNiagaraVMExecutableData>, TSharedPtr<FNiagaraVMExecutableData>>;
515 Объявляет — TMap<UNiagaraScript*, FExeDataPair> MappedExeData;
517 Перебор — for (FNiagaraActiveCompilationDefault::FAsyncTaskPtr TaskPtr : DefaultRequest->Tasks)
519   Объявляет — FExeDataPair& DataPair = MappedExeData.FindOrAdd(TaskPtr->ScriptPair.CompiledScript);
520   Записывает в DataPair.Key значение TaskPtr->ExeData
523 Перебор — for (const auto& ResultIt : AsyncTaskRequest->CompileResults.CompileResultMap)
525   Объявляет — FExeDataPair& DataPair = MappedExeData.FindOrAdd(ResultIt.Key);
526   Записывает в DataPair.Value значение ResultIt.Value.ExeData
529 Перебор — for (const auto& ResultIt : MappedExeData)
531   Вызывает CompareExeData(Options, ResultIt.Key, ResultIt.Value.Key, ResultIt.Value.Value)
```

<a id="sym-369673"></a>

## FNiagaraActiveCompilationVerify::ReportResults::__anonb44e53a90202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 483 · function

```
bool FNiagaraActiveCompilationVerify::ReportResults::__anonb44e53a90202(const FNiagaraVariableBase& Lhs, const FNiagaraVariableBase& Rhs)
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — []
484 Возвращает Lhs.GetName().LexicalLess(Rhs.GetName())
```

<a id="sym-369674"></a>

## FNiagaraActiveCompilationVerify::BlocksBeginCacheForCooked

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 536 · function

```
bool FNiagaraActiveCompilationVerify::BlocksBeginCacheForCooked() const
```

AST · строки 536–539

```
538 Возвращает DefaultRequest->BlocksBeginCacheForCooked() || AsyncTaskRequest->BlocksBeginCacheForCooked()
```

<a id="sym-369675"></a>

## FNiagaraActiveCompilationVerify::EvaluateTest

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 542 · function

```
bool FNiagaraActiveCompilationVerify::EvaluateTest(const FNiagaraQueryCompilationOptions & Options,UNiagaraScript * Script,bool bTestSuccess,const TCHAR * TestDescription) const
```

AST · строки 542–577

```
544 Если (bTestSuccess || GNiagaraCompileValidateMode == (int32) ENiagaraCompilationValidateMode::Ignore)
546   Возвращает bTestSuccess
549 Объявляет — auto GetSystemScriptName = [](UNiagaraSystem* InSystem, UNiagaraScript* InScript) -> FString { FString SystemScriptName = GetPathNameSafe(InSystem); if (InScript && InSystem) { SystemScriptName.Append(TEXT(":")); SystemScriptName.Append(InScript->GetPathName(InSystem)); } return SystemScriptName; };
561 Выбор ветви — switch ((ENiagaraCompilationValidateMode)GNiagaraCompileValidateMode)
563   Ветка ENiagaraCompilationValidateMode::Warn
564     Вызывает UE_LOGF(LogNiagara, Warning, "%ls - Failed NiagaraCompile validation %ls", *GetSystemScriptName(Options.System, Script), TestDescription)
565     Выходит из ближайшего цикла или switch — break;
567   Ветка ENiagaraCompilationValidateMode::Ensure
568     Вызывает ensureMsgf(false, TEXT("%s - Failed NiagaraCompile validation %s"), *GetSystemScriptName(Options.System, Script), TestDescription)
569     Выходит из ближайшего цикла или switch — break;
571   Ветка ENiagaraCompilationValidateMode::Assert
572     Вызывает checkf(false, TEXT("%s - Failed NiagaraCompile validation %s"), *GetSystemScriptName(Options.System, Script), TestDescription)
573     Выходит из ближайшего цикла или switch — break;
576 Возвращает bTestSuccess
```

<a id="sym-369676"></a>

## FNiagaraActiveCompilationVerify::EvaluateTest::__anonb44e53a90302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 550 · function

```
FString FNiagaraActiveCompilationVerify::EvaluateTest::__anonb44e53a90302(UNiagaraSystem* InSystem, UNiagaraScript* InScript)
```

Лямбда AST · строки 550–559

```
549 Захват лямбды — []
551 Объявляет — FString SystemScriptName = GetPathNameSafe(InSystem);
552 Если (InScript && InSystem)
554   Вызывает SystemScriptName.Append(TEXT(":"))
555   Вызывает SystemScriptName.Append(InScript->GetPathName(InSystem))
558 Возвращает SystemScriptName
```

<a id="sym-369677"></a>

## FNiagaraActiveCompilationVerify::CompareExeData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 579 · function

```
void FNiagaraActiveCompilationVerify::CompareExeData(const FNiagaraQueryCompilationOptions & Options,UNiagaraScript * Script,TSharedPtr<FNiagaraVMExecutableData> DefaultExeData,TSharedPtr<FNiagaraVMExecutableData> AsyncTaskExeData) const
```

AST · строки 579–767

```
581 Объявляет — const bool HasDefaultData = DefaultExeData.IsValid();
582 Объявляет — const bool HasAsyncTaskData = AsyncTaskExeData.IsValid();
584 Если (!EvaluateTest(Options, Script, HasDefaultData == HasAsyncTaskData, TEXT("Missing script compilation result")))
586   Завершает вызов без значения
588 Если (!HasDefaultData && !HasAsyncTaskData)
590   Завершает вызов без значения
593 Объявляет — const bool ByteCodeMatches = DefaultExeData->ByteCode == AsyncTaskExeData->ByteCode;
594 Если (!EvaluateTest(Options, Script, ByteCodeMatches, TEXT("Comparing ByteCode")))
596   Объявляет — bool bSignificantSourceDiff = false;
598   Если (DefaultExeData->LastHlslTranslation != AsyncTaskExeData->LastHlslTranslation)
601     Объявляет — TArray<FString> ExeDataTextLines;
602     Вызывает DefaultExeData->LastHlslTranslation.ParseIntoArrayLines(ExeDataTextLines)
603     Объявляет — TArray<FString> ExeData2TextLines;
604     Вызывает AsyncTaskExeData->LastHlslTranslation.ParseIntoArrayLines(ExeData2TextLines)
606     Объявляет — auto IsAComment = [](const FString& TextLine) -> bool { return TextLine.TrimStart().StartsWith(TEXT("//")); };
611     Вызывает ExeDataTextLines.SetNum(Algo::StableRemoveIf(ExeDataTextLines, IsAComment))
612     Вызывает ExeData2TextLines.SetNum(Algo::StableRemoveIf(ExeData2TextLines, IsAComment))
614     Объявляет — const int32 LineCount = ExeDataTextLines.Num();
615     Если (LineCount == ExeData2TextLines.Num())
617       Цикл — for (int32 LineIt = 0; LineIt < LineCount; ++LineIt)
619         Объявляет — const FString& ExeDataLine = ExeDataTextLines[LineIt];
620         Объявляет — const FString& ExeData2Line = ExeData2TextLines[LineIt];
622         Если (ExeDataLine == ExeData2Line)
624           Переходит к следующей итерации — continue;
626         Иначе
636           Объявляет — FRegexPattern Pattern(TEXT("\\s*bool System_bCompleteOnInactive0 = (.*?);"));
637           Объявляет — FRegexMatcher ExeDataMatcher(Pattern, ExeDataLine);
638           Объявляет — FRegexMatcher ExeData2Matcher(Pattern, ExeData2Line);
639           Если (ExeDataMatcher.FindNext() && ExeData2Matcher.FindNext())
641             Если (ExeDataMatcher.GetCaptureGroup(1) == TEXT("false") && ExeData2Matcher.GetCaptureGroup(1) == TEXT("true"))
644               Переходит к следующей итерации — continue;
656           Объявляет — FRegexPattern Pattern(TEXT("\\s*bool Constant(\\d+) = (.*?);"));
657           Объявляет — FRegexMatcher ExeDataMatcher(Pattern, ExeDataLine);
658           Объявляет — FRegexMatcher ExeData2Matcher(Pattern, ExeData2Line);
659           Если (ExeDataMatcher.FindNext() && ExeData2Matcher.FindNext())
661             Объявляет — const FString& ExeDataConstantIndex = ExeDataMatcher.GetCaptureGroup(1);
662             Объявляет — const FString& ExeData2ConstantIndex = ExeData2Matcher.GetCaptureGroup(1);
663             Если (ExeDataConstantIndex == ExeData2ConstantIndex)
667               Объявляет — const FString& NextExeDataLine = ExeDataTextLines[LineIt + 1];
668               Объявляет — const FString& NextExeData2Line = ExeData2TextLines[LineIt + 1];
669               Если (NextExeDataLine == NextExeData2Line && NextExeDataLine.Contains(TEXT("bCompleteOnInactive")))
671                 Переходит к следующей итерации — continue;
683           Объявляет — FRegexPattern Pattern(TEXT("\t*float .*? = \\(?(.*?)\\)?;"));
684           Объявляет — FRegexMatcher ExeDataMatcher(Pattern, ExeDataLine);
685           Объявляет — FRegexMatcher ExeData2Matcher(Pattern, ExeData2Line);
686           Если (ExeDataMatcher.FindNext() && ExeData2Matcher.FindNext())
688             Объявляет — const FString& ExeDataValue = ExeDataMatcher.GetCaptureGroup(1);
689             Объявляет — const FString& ExeData2Value = ExeData2Matcher.GetCaptureGroup(1);
690             Если (ExeDataValue == ExeData2Value)
692               Переходит к следующей итерации — continue;
694             Объявляет — float ExeDataFloat = -1.0f;
695             Объявляет — float ExeData2Float = -1.0f;
696             Вызывает LexFromString(ExeDataFloat, *ExeDataValue)
697             Вызывает LexFromString(ExeData2Float, *ExeData2Value)
699             Если (ExeDataFloat == ExeData2Float)
701               Переходит к следующей итерации — continue;
706           Записывает в bSignificantSourceDiff значение true
707           Выходит из ближайшего цикла или switch — break;
711     Иначе
713       Записывает в bSignificantSourceDiff значение true
717   Вызывает EvaluateTest(Options, Script, !bSignificantSourceDiff, TEXT("Comparing HLSL source code"))
720 Вызывает EvaluateTest(Options, Script, DefaultExeData->NumTempRegisters == AsyncTaskExeData->NumTempRegisters, TEXT("NumTempRegisters"))
721 Вызывает EvaluateTest(Options, Script, DefaultExeData->NumUserPtrs == AsyncTaskExeData->NumUserPtrs, TEXT("NumUserPtrs"))
722 Вызывает EvaluateTest(Options, Script, DefaultExeData->Parameters == AsyncTaskExeData->Parameters, TEXT("Parameters"))
723 Вызывает EvaluateTest(Options, Script, DefaultExeData->InternalParameters == AsyncTaskExeData->InternalParameters, TEXT("InternalParameters"))
724 Вызывает EvaluateTest(Options, Script, DefaultExeData->ExternalDependencies == AsyncTaskExeData->ExternalDependencies, TEXT("ExternalDependencies"))
725 Вызывает EvaluateTest(Options, Script, DefaultExeData->CompileTags == AsyncTaskExeData->CompileTags, TEXT("CompileTags"))
726 Вызывает EvaluateTest(Options, Script, DefaultExeData->ScriptLiterals == AsyncTaskExeData->ScriptLiterals, TEXT("ScriptLiterals"))
727 Вызывает EvaluateTest(Options, Script, DefaultExeData->Attributes == AsyncTaskExeData->Attributes, TEXT("Attributes"))
728 Вызывает EvaluateTest(Options, Script, DefaultExeData->DataUsage == AsyncTaskExeData->DataUsage, TEXT("DataUsage"))
735 Вызывает EvaluateTest(Options, Script, DefaultExeData->DataSetToParameters.OrderIndependentCompareEqual(AsyncTaskExeData->DataSetToParameters), TEXT("DataSetToParameters"))
736 Вызывает EvaluateTest(Options, Script, DefaultExeData->AdditionalExternalFunctions == AsyncTaskExeData->AdditionalExternalFunctions, TEXT("AdditionalExternalFunctions"))
737 Вызывает EvaluateTest(Options, Script, DefaultExeData->DataInterfaceInfo == AsyncTaskExeData->DataInterfaceInfo, TEXT("DataInterfaceInfo"))
738 Вызывает EvaluateTest(Options, Script, DefaultExeData->CalledVMExternalFunctions == AsyncTaskExeData->CalledVMExternalFunctions, TEXT("CalledVMExternalFunctions"))
739 Вызывает EvaluateTest(Options, Script, DefaultExeData->ReadDataSets == AsyncTaskExeData->ReadDataSets, TEXT("ReadDataSets"))
740 Вызывает EvaluateTest(Options, Script, DefaultExeData->WriteDataSets == AsyncTaskExeData->WriteDataSets, TEXT("WriteDataSets"))
741 Вызывает EvaluateTest(Options, Script, DefaultExeData->StatScopes == AsyncTaskExeData->StatScopes, TEXT("StatScopes"))
742 Вызывает EvaluateTest(Options, Script, DefaultExeData->LastOpCount == AsyncTaskExeData->LastOpCount, TEXT("LastOpCount"))
743 Вызывает EvaluateTest(Options, Script, DefaultExeData->ShaderScriptParametersMetadata == AsyncTaskExeData->ShaderScriptParametersMetadata, TEXT("ShaderScirptParameterMetaData"))
744 Вызывает EvaluateTest(Options, Script, DefaultExeData->ParameterCollectionPaths == AsyncTaskExeData->ParameterCollectionPaths, TEXT("ParameterCollectionPaths"))
745 Вызывает EvaluateTest(Options, Script, DefaultExeData->SimulationStageMetaData == AsyncTaskExeData->SimulationStageMetaData, TEXT("SimulationStageMetaData"))
746 Вызывает EvaluateTest(Options, Script, DefaultExeData->bReadsAttributeData == AsyncTaskExeData->bReadsAttributeData, TEXT("bReadsAttributeData"))
747 Вызывает EvaluateTest(Options, Script, DefaultExeData->AttributesWritten == AsyncTaskExeData->AttributesWritten, TEXT("AttributesWritten"))
748 Вызывает EvaluateTest(Options, Script, DefaultExeData->StaticVariablesWritten == AsyncTaskExeData->StaticVariablesWritten, TEXT("StaticVaraiblesWritten"))
749 Вызывает EvaluateTest(Options, Script, DefaultExeData->ErrorMsg == AsyncTaskExeData->ErrorMsg, TEXT("ErrorMsg"))
750 Вызывает EvaluateTest(Options, Script, DefaultExeData->ExperimentalContextData == AsyncTaskExeData->ExperimentalContextData, TEXT("ExperimentalContextData"))
751 Вызывает EvaluateTest(Options, Script, DefaultExeData->bReadsSignificanceIndex == AsyncTaskExeData->bReadsSignificanceIndex, TEXT("bReadsSignificanceIndex"))
752 Вызывает EvaluateTest(Options, Script, DefaultExeData->bNeedsGPUContextInit == AsyncTaskExeData->bNeedsGPUContextInit, TEXT("bNeedsGPUContextInit"))
757 Перебор — for (const FNiagaraVariable& DefaultParameter : DefaultExeData->BakedRapidIterationParameters)
759   Объявляет — const int32 AsyncTaskIndex = AsyncTaskExeData->BakedRapidIterationParameters.IndexOfByKey(DefaultParameter);
760   Вызывает EvaluateTest(Options, Script, AsyncTaskIndex != INDEX_NONE, TEXT("Missing BakedRapidIterationParameter"))
761   Если (AsyncTaskIndex != INDEX_NONE)
763     Объявляет — const FNiagaraVariable& AsyncTaskParameter = AsyncTaskExeData->BakedRapidIterationParameters[AsyncTaskIndex];
764     Вызывает EvaluateTest(Options, Script, AsyncTaskParameter.HoldsSameData(DefaultParameter), TEXT("Mismatched BakedRapidIterationParmaeter data value"))
```

<a id="sym-369678"></a>

## FNiagaraActiveCompilationVerify::CompareExeData::__anonb44e53a90402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 607 · function

```
bool FNiagaraActiveCompilationVerify::CompareExeData::__anonb44e53a90402(const FString& TextLine)
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — []
608 Возвращает TextLine.TrimStart().StartsWith(TEXT("//"))
```

<a id="sym-369679"></a>

## FNiagaraActiveCompilation::CreateCompilation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 775 · function

```
TUniquePtr<FNiagaraActiveCompilation> FNiagaraActiveCompilation::CreateCompilation()
```

AST · строки 775–793

```
777 Ветка препроцессора — #if WITH_EDITORONLY_DATA
778   Объявляет — const ENiagaraCompilationMode CompilationMode = GetDefault<UNiagaraSettings>()->CompilationMode;
780   Если (CompilationMode == ENiagaraCompilationMode::AsyncTasks)
782     Возвращает MakeUnique<FNiagaraActiveCompilationAsyncTask>()
784   Иначе
784     Если (CompilationMode == ENiagaraCompilationMode::Verify)
786       Возвращает MakeUnique<FNiagaraActiveCompilationVerify>()
789   Возвращает MakeUnique<FNiagaraActiveCompilationDefault>()
790   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
791     Возвращает nullptr
```

<a id="sym-369680"></a>

## FNiagaraActiveCompilation::WriteTimingsEntry

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 795 · function

```
void FNiagaraActiveCompilation::WriteTimingsEntry(const TCHAR * TimingsSource,const FNiagaraQueryCompilationOptions & Options,const FNiagaraSystemCompileMetrics & SystemMetrics) const
```

AST · строки 795–847

```
797 Ветка препроцессора — #if WITH_EDITORONLY_DATA && ALLOW_DEBUG_FILES
798   Объявляет — static bool HasWrittenFile = false;
799   Объявляет — static FCriticalSection TimingLock;
800   Объявляет — static FString TimingFile;
802   Объявляет — FScopeLock Lock(&TimingLock);
804   Объявляет — uint32 WriteFlags = FILEWRITE_Append;
805   Если (!HasWrittenFile)
807     Записывает в WriteFlags значение FILEWRITE_None
808     Записывает в HasWrittenFile значение true
809     Записывает в TimingFile значение FPaths::ProjectSavedDir() / TEXT("Logs") / TEXT("NiagaraTimings_") + FDateTime::Now().ToString() + TEXT(".log")
812   Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*TimingFile, WriteFlags));
814   Объявляет — const int32 ScriptCount = SystemMetrics.ScriptMetrics.Num();
815   Объявляет — TArray<TObjectKey<UNiagaraScript>> SortedScripts;
816   Вызывает SystemMetrics.ScriptMetrics.GenerateKeyArray(SortedScripts)
818   Вызывает SortedScripts.Sort([](const TObjectKey<UNiagaraScript>& LhsScriptKey, const TObjectKey<UNiagaraScript>& RhsScriptKey) -> bool { return GetNameSafe(LhsScriptKey.ResolveObjectPtr()) < GetNameSafe(RhsScriptKey.ResolveObjectPtr()); })
823   Вызывает FileArchive->Logf(TEXT("============================================================================"))
824   Вызывает FileArchive->Logf(TEXT("==  Compiling %s using %s"), *Options.System->GetFullName(), TimingsSource)
825   Вызывает FileArchive->Logf(TEXT("============================================================================"))
826   Вызывает FileArchive->Logf(TEXT("== Task count: %d -> %fs for full task"), SortedScripts.Num(), SystemMetrics.SystemCompileWallTime)
828   Если (!SortedScripts.IsEmpty())
830     Вызывает FileArchive->Logf(TEXT("Script, Task Wall Time, DDC Fetch, Translate, Compile (Wall Time), Compile (Preprocess), Compile (Worker), Byte Code Optimize"))
831     Перебор — for (const TObjectKey<UNiagaraScript> ScriptKey : SortedScripts)
833       Объявляет — const FNiagaraScriptCompileMetrics& ScriptMetric = SystemMetrics.ScriptMetrics.FindRef(ScriptKey);
835       Вызывает FileArchive->Logf(TEXT("%s, %f, %f, %f, %f, %f, %f, %f"), *GetPathNameSafe(ScriptKey.ResolveObjectPtr()), ScriptMetric.TaskWallTime, ScriptMetric.DDCFetchTime, ScriptMetric.TranslateTime, ScriptMetric.CompilerWallTime, ScriptMetric.CompilerPreprocessTime, ScriptMetric.CompilerWorkerTime, ScriptMetric.ByteCodeOptimizeTime)
```

<a id="sym-369681"></a>

## FNiagaraActiveCompilation::WriteTimingsEntry::__anonb44e53a90502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 819 · function

```
bool FNiagaraActiveCompilation::WriteTimingsEntry::__anonb44e53a90502(const TObjectKey<UNiagaraScript>& LhsScriptKey, const TObjectKey<UNiagaraScript>& RhsScriptKey)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — []
820 Возвращает GetNameSafe(LhsScriptKey.ResolveObjectPtr()) < GetNameSafe(RhsScriptKey.ResolveObjectPtr())
```

<a id="sym-369682"></a>

## FNiagaraQueryCompilationOptions::FNiagaraQueryCompilationOptions

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompilationTypes.cpp, строка 849 · function

```
FNiagaraQueryCompilationOptions::FNiagaraQueryCompilationOptions()
```

Границы Ctags · строки 849–857

```
855 Пустое тело функции.
```

<a id="sym-369683"></a>

## NiagaraCompileHashVisitorInternal::CollectIncludesPlatformInvariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompileHashVisitor.cpp, строка 19 · function

```
void NiagaraCompileHashVisitorInternal::CollectIncludesPlatformInvariant(const TCHAR * VirtualFilePath,TArray<FString> & InOutVisited,uint32 DepthLimit)
```

AST · строки 19–106

```
21 Если (DepthLimit == 0 || InOutVisited.Contains(FString(VirtualFilePath)))
23   Завершает вызов без значения
26 Вызывает InOutVisited.Add(VirtualFilePath)
31 Объявляет — FShaderSharedStringPtr FileContents;
32 Если (!LoadCachedShaderSourceFile(VirtualFilePath, EShaderPlatform::SP_PCD3D_SM5, &FileContents, nullptr) || !FileContents.IsValid())
35   Завершает вызов без значения
38 Объявляет — const FString& Source = *FileContents;
39 Объявляет — const TCHAR* Pos = *Source;
43 Цикл с условием — while (const TCHAR* HashPos = FCString::Strstr(Pos, TEXT("#")))
45   Объявляет — const TCHAR* ParseHead = HashPos + 1;
48   Цикл с условием — while (*ParseHead == TEXT(' ') || *ParseHead == TEXT('\t'))
50     Операция — ++ParseHead
54   Объявляет — const bool bIsInclude = FCString::Strnicmp(ParseHead, TEXT("include"), 7) == 0;
55   Если (bIsInclude)
57     Обновляет ParseHead операцией += с 7
61   Если (bIsInclude && (*ParseHead == TEXT(' ') || *ParseHead == TEXT('\t')))
64     Цикл с условием — while (*ParseHead && *ParseHead != TEXT('"') && *ParseHead != TEXT('\n'))
66       Операция — ++ParseHead
69     Если (*ParseHead == TEXT('"'))
71       Объявляет — const TCHAR* QuoteStart = ParseHead + 1;
72       Объявляет — const TCHAR* QuoteEnd = QuoteStart;
73       Цикл с условием — while (*QuoteEnd && *QuoteEnd != TEXT('"') && *QuoteEnd != TEXT('\n'))
75         Операция — ++QuoteEnd
78       Если (*QuoteEnd == TEXT('"'))
80         Объявляет — FString IncludePath = FString::ConstructFromPtrSize(QuoteStart, (int32)(QuoteEnd - QuoteStart));
83         Если (!IncludePath.StartsWith(TEXT("/")))
85           Записывает в IncludePath значение FPaths::GetPath(VirtualFilePath) / IncludePath
86           Вызывает FPaths::CollapseRelativeDirectories(IncludePath)
94         Если (!IncludePath.StartsWith(TEXT("/Engine/Generated/")) && !IncludePath.StartsWith(TEXT("/Platform/")))
97           Вызывает CollectIncludesPlatformInvariant(*IncludePath, InOutVisited, DepthLimit - 1)
104   Записывает в Pos значение (*HashPos != TEXT('\0')) ? HashPos + 1 : HashPos
```

<a id="sym-369684"></a>

## NiagaraCompileHashVisitorInternal::GetShaderFileHashPlatformInvariant

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompileHashVisitor.cpp, строка 114 · function

```
FSHAHash NiagaraCompileHashVisitorInternal::GetShaderFileHashPlatformInvariant(const TCHAR * VirtualFilePath)
```

AST · строки 114–157

```
118 Объявляет — FRWScopeLock ReadLock(GCacheLock, SLT_ReadOnly);
119 Если (const FSHAHash* Cached = GCache.Find(VirtualFilePath))
121   Возвращает *Cached
126 Объявляет — FRWScopeLock WriteLock(GCacheLock, SLT_Write);
129 Если (const FSHAHash* Cached = GCache.Find(VirtualFilePath))
131   Возвращает *Cached
135 Объявляет — TArray<FString> AllFiles;
136 Вызывает CollectIncludesPlatformInvariant(VirtualFilePath, AllFiles, /*DepthLimit=*/100)
139 Объявляет — FSHA1 HashState;
140 Перебор — for (const FString& FilePath : AllFiles)
142   Объявляет — FShaderSharedStringPtr FileContents;
143   Если (LoadCachedShaderSourceFile(*FilePath, EShaderPlatform::SP_PCD3D_SM5, &FileContents, nullptr) && FileContents.IsValid())
146     Объявляет — const FString& Source = *FileContents;
147     Вызывает HashState.UpdateWithString(*Source, Source.Len())
150 Вызывает HashState.Final()
152 Объявляет — FSHAHash Result;
153 Вызывает HashState.GetHash(Result.Hash)
155 Вызывает GCache.Emplace(VirtualFilePath, Result)
156 Возвращает Result
```

<a id="sym-369685"></a>

## FNiagaraCompileHashVisitor::UpdateShaderFile

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompileHashVisitor.cpp, строка 160 · function

```
bool FNiagaraCompileHashVisitor::UpdateShaderFile(const TCHAR * ShaderFilePath)
```

AST · строки 160–167

```
162 Объявляет — const FSHAHash Hash = NiagaraCompileHashVisitorInternal::GetShaderFileHashPlatformInvariant(ShaderFilePath);
163 Объявляет — FString SanitizedShaderName(ShaderFilePath);
164 Вызывает SanitizedShaderName.ReplaceCharInline('/', '_')
165 Вызывает SanitizedShaderName.ReplaceCharInline('.', '_')
166 Возвращает UpdateString(*SanitizedShaderName, Hash.ToString())
```

<a id="sym-369686"></a>

## FNiagaraCompileHashVisitor::UpdateString

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraCompileHashVisitor.cpp, строка 169 · function

```
bool FNiagaraCompileHashVisitor::UpdateString(const TCHAR * InDebugName,FStringView InData)
```

AST · строки 169–180

```
171 Вызывает HashState.Update((const uint8*)InData.GetData(), sizeof(TCHAR) * InData.Len())
172 Ветка препроцессора — #if WITH_EDITORONLY_DATA
173   Если (LogCompileIdGeneration != 0)
175     Вызывает Values.Top().PropertyKeys.Push(InDebugName)
176     Вызывает Values.Top().PropertyValues.Push(FString(InData))
179 Возвращает true
```

<a id="sym-369687"></a>

## DEFINE_LOG_CATEGORY

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY(LogNiagara)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-369688"></a>

## DEFINE_RENDER_COMMAND_PIPE

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 58 · prototype

```
DEFINE_RENDER_COMMAND_PIPE(NiagaraDynamicData,ERenderCommandPipeFlags::None)
```

[Одноимённые определения макроса](macros.md#macro-446)

<a id="sym-369689"></a>

## NiagaraComponentPrivate::__anon228e0f080102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 134 · function

```
NiagaraComponentPrivate::__anon228e0f080102(IConsoleVariable* CVar)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Вызывает FNiagaraWorldManager::OnRefreshOwnerAllowsScalability()
```

<a id="sym-369690"></a>

## NiagaraComponentPrivate::__anon228e0f080202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 145 · function

```
NiagaraComponentPrivate::__anon228e0f080202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 145–201

```
144 Захват лямбды — []
146 Объявляет — const bool bFullDump = Args.Contains(TEXT("full"));
147 Объявляет — const bool bAllWorlds = (World == nullptr) || Args.Contains(TEXT("allworlds"));
148 Объявляет — const FString SystemFilter = [&]() -> FString { static const FString FilterPrefix(TEXT("filter=")); for ( const FString& Arg : Args ) { if ( Arg.StartsWith(FilterPrefix) ) { return Arg.Mid(FilterPrefix.Len()); } } return FString(); }();
162 Вызывает UE_LOGF(LogNiagara, Log, "=========================== Begin Niagara Dump ===========================")
163 Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
165   Объявляет — UNiagaraComponent* Component = *It;
166   Если ( !IsValid(Component) )
168     Переходит к следующей итерации — continue;
172   Если (!bAllWorlds && (Component->GetWorld() != World) )
174     Переходит к следующей итерации — continue;
178   Объявляет — UNiagaraSystem* NiagaraSystem = Component->GetAsset();
179   Если ( !SystemFilter.IsEmpty() )
181     Если (!NiagaraSystem || !NiagaraSystem->GetName().Contains(SystemFilter) )
183       Переходит к следующей итерации — continue;
187   Если (Component->PoolingMethod == ENCPoolMethod::FreeInPool)
189     Вызывает UE_LOGF(LogNiagara, Log, "Component '%ls' Asset '%ls' Free In Component Pool", *GetNameSafe(Component), *GetNameSafe(NiagaraSystem))
191   Иначе
193     Вызывает UE_LOGF(LogNiagara, Log, "Component '%ls' Asset '%ls' Actor '%ls' is %ls", *GetNameSafe(Component), *GetNameSafe(NiagaraSystem), *GetNameSafe(Component->GetTypedOuter<AActor>()), Component->IsActive() ? TEXT("Active") : TEXT("Inactive"))
194     Если (FNiagaraSystemInstanceControllerPtr SystemInstanceController = Component->GetSystemInstanceController())
196       Вызывает SystemInstanceController->DebugDump(bFullDump)
200 Вызывает UE_LOGF(LogNiagara, Log, "=========================== End Niagara Dump ===========================")
```

<a id="sym-369691"></a>

## NiagaraComponentPrivate::__anon228e0f080202::__anon228e0f080302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 150 · function

```
FString NiagaraComponentPrivate::__anon228e0f080202::__anon228e0f080302()
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [&]
151 Объявляет — static const FString FilterPrefix(TEXT("filter="));
152 Перебор — for ( const FString& Arg : Args )
154   Если ( Arg.StartsWith(FilterPrefix) )
156     Возвращает Arg.Mid(FilterPrefix.Len())
159 Возвращает FString()
```

<a id="sym-369692"></a>

## NiagaraComponentPrivate::ForEachComponentInWorld

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 205 · function

```
void NiagaraComponentPrivate::ForEachComponentInWorld(const TArray<FString> & InArgs,UWorld * World,TFunction<void (UNiagaraComponent *)> Callback)
```

AST · строки 205–228

```
207 Объявляет — const FString Command = FString::Join(InArgs, TEXT(" "));
209 Объявляет — FString SystemFilter;
210 Вызывает FParse::Value(*Command, TEXT("filter="), SystemFilter)
212 Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
214   Объявляет — UNiagaraComponent* Component = *It;
215   Если (!IsValid(Component) || Component->GetWorld() != World || !Component->IsActive() || !Component->GetAsset())
217     Переходит к следующей итерации — continue;
220   Объявляет — UNiagaraSystem* NiagaraSystem = Component->GetAsset();
221   Если (!SystemFilter.IsEmpty() && !NiagaraSystem->GetName().MatchesWildcard(SystemFilter))
223     Переходит к следующей итерации — continue;
226   Вызывает Callback(Component)
```

<a id="sym-369693"></a>

## NiagaraComponentPrivate::__anon228e0f080402

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 235 · function

```
NiagaraComponentPrivate::__anon228e0f080402(const TArray<FString>& InArgs, UWorld* World)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — []
236 Вызывает ForEachComponentInWorld(InArgs, World, [](UNiagaraComponent* Component) { Component->ReinitializeSystem(); })
```

<a id="sym-369694"></a>

## NiagaraComponentPrivate::__anon228e0f080402::__anon228e0f080502

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 236 · function

```
NiagaraComponentPrivate::__anon228e0f080402::__anon228e0f080502(UNiagaraComponent* Component)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Вызывает Component->ReinitializeSystem()
```

<a id="sym-369695"></a>

## NiagaraComponentPrivate::__anon228e0f080602

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 246 · function

```
NiagaraComponentPrivate::__anon228e0f080602(const TArray<FString>& InArgs, UWorld* World)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Вызывает ForEachComponentInWorld(InArgs, World, [](UNiagaraComponent* Component) { Component->DeactivateImmediate(); })
```

<a id="sym-369696"></a>

## NiagaraComponentPrivate::__anon228e0f080602::__anon228e0f080702

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 247 · function

```
NiagaraComponentPrivate::__anon228e0f080602::__anon228e0f080702(UNiagaraComponent* Component)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Вызывает Component->DeactivateImmediate()
```

<a id="sym-369697"></a>

## FitsIntoFloat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 253 · function

```
bool FitsIntoFloat(FVector InValue)
```

AST · строки 253–259

```
256 Возвращает (InValue.X < UE_OLD_HALF_WORLD_MAX && InValue.X > -UE_OLD_HALF_WORLD_MAX && InValue.Y < UE_OLD_HALF_WORLD_MAX && InValue.Y > -UE_OLD_HALF_WORLD_MAX && InValue.Z < UE_OLD_HALF_WORLD_MAX && InValue.Z > -UE_OLD_HALF_WORLD_MAX)
```

<a id="sym-369698"></a>

## FNiagaraSceneProxyDesc::FNiagaraSceneProxyDesc

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 261 · function

```
FNiagaraSceneProxyDesc::FNiagaraSceneProxyDesc()
```

AST · строки 261–265

```
263 Записывает в SystemAsset значение nullptr
264 Записывает в OcclusionQueryMode значение ENiagaraOcclusionQueryMode::Default
```

<a id="sym-369699"></a>

## FNiagaraSceneProxyDesc::FNiagaraSceneProxyDesc

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 267 · function

```
FNiagaraSceneProxyDesc::FNiagaraSceneProxyDesc(UNiagaraComponent & InComponent)
```

AST · строки 267–273

```
268 Инициализирует — : FPrimitiveSceneProxyDesc(&InComponent)
270 Записывает в SystemAsset значение InComponent.GetAsset()
271 Записывает в OcclusionQueryMode значение InComponent.GetOcclusionQueryMode()
272 Записывает в SystemInstanceController значение InComponent.GetSystemInstanceController()
```

<a id="sym-369700"></a>

## FNiagaraSceneProxyDesc::~FNiagaraSceneProxyDesc

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 275 · prototype

```
FNiagaraSceneProxyDesc::~FNiagaraSceneProxyDesc()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-369701"></a>

## FNiagaraSceneProxy::FNiagaraSceneProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 277 · function

```
FNiagaraSceneProxy::FNiagaraSceneProxy(const FNiagaraSceneProxyDesc & Desc)
```

AST · строки 277–319

```
278 Инициализирует — : FPrimitiveSceneProxy(Desc, Desc.SystemAsset ? Desc.SystemAsset->GetFName() : NAME_None) , OcclusionQueryMode(Desc.OcclusionQueryMode)
281 Вызывает SetWireframeColor(FLinearColor(3.0f, 0.0f, 0.0f))
284 Записывает в bHasDeformableMesh значение false
287 Записывает в bSupportsParallelGDME значение NiagaraComponentPrivate::GParallelGDMEEnabled
292 Записывает в bSupportsParallelGDRTI значение false
294 Объявляет — FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = Desc.SystemInstanceController;
295 Объявляет — UNiagaraSystem* NiagaraSystem = Desc.SystemAsset;
296 Если (SystemInstanceController && NiagaraSystem)
298   Вызывает LLM_SCOPE(ELLMTag::Niagara)
300   Записывает в RenderData значение SystemInstanceController->CreateSystemRenderData(GetScene().GetFeatureLevel())
301   Записывает в ComputeDispatchInterface значение SystemInstanceController->GetComputeDispatchInterface()
303   Записывает в bAlwaysHasVelocity значение RenderData->HasAnyMotionBlurEnabled()
304   Записывает в bIsHeterogeneousVolume значение RenderData->HasAnyHeterogeneousVolumesEnabled()
306   Записывает в SystemStatID значение NiagaraSystem->GetStatID(false, false)
307   Ветка препроцессора — #if NIAGARAPROXY_EVENTS_ENABLED
308     Записывает в SystemStatString значение NiagaraSystem->GetFName().ToString()
313   Объявляет — const ENiagaraGpuComputeTickStage::Type GpuComputeTickStage = SystemInstanceController->GetGpuComputeTickStage();
314   Если (GpuComputeTickStage == ENiagaraGpuComputeTickStage::PostInitViews )
316     Записывает в bSupportsParallelGDME значение false
```

<a id="sym-369702"></a>

## FNiagaraSceneProxy::GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 321 · function

```
SIZE_T FNiagaraSceneProxy::GetTypeHash() const
```

AST · строки 321–325

```
323 Объявляет — static size_t UniquePointer;
324 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-369703"></a>

## FNiagaraSceneProxy::DestroyRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 327 · function

```
void FNiagaraSceneProxy::DestroyRenderState_Concurrent()
```

AST · строки 327–333

```
329 Если (RenderData)
331   Вызывает RenderData->DestroyRenderState_Concurrent()
```

<a id="sym-369704"></a>

## FNiagaraSceneProxy::~FNiagaraSceneProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 335 · function

```
FNiagaraSceneProxy::~FNiagaraSceneProxy()
```

AST · строки 335–344

```
337 Если (RenderData)
339   Операция — delete RenderData
340   Записывает в RenderData значение nullptr
343 Вызывает ReleaseUniformBuffers(true)
```

<a id="sym-369705"></a>

## FNiagaraSceneProxy::ReleaseRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 346 · function

```
void FNiagaraSceneProxy::ReleaseRenderThreadResources()
```

AST · строки 346–354

```
348 Если (RenderData)
350   Вызывает RenderData->ReleaseRenderThreadResources()
353 Вызывает ReleaseUniformBuffers(true)
```

<a id="sym-369706"></a>

## FNiagaraSceneProxy::CreateRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 357 · function

```
void FNiagaraSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 357–364

```
359 Если (RenderData)
361   Вызывает LLM_SCOPE(ELLMTag::Niagara)
362   Вызывает RenderData->CreateRenderThreadResources(RHICmdList)
```

<a id="sym-369707"></a>

## FNiagaraSceneProxy::OnTransformChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 366 · function

```
void FNiagaraSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 366–373

```
368 Вызывает FPrimitiveSceneProxy::OnTransformChanged(RHICmdList)
370 Записывает в LocalToWorldInverse значение GetLocalToWorld().Inverse()
372 Вызывает ReleaseUniformBuffers(false)
```

<a id="sym-369708"></a>

## FNiagaraSceneProxy::GetViewRelevance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 375 · function

```
FPrimitiveViewRelevance FNiagaraSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 375–396

```
377 Объявляет — FPrimitiveViewRelevance Relevance;
379 Если (!RenderData || !RenderData->IsRenderingEnabled_RT() || !FNiagaraUtilities::SupportsNiagaraRendering(View->GetFeatureLevel()))
381   Возвращает Relevance
385 Записывает в Relevance значение RenderData->GetViewRelevance(*View, *this)
386 Записывает в Relevance.bDynamicRelevance значение true
387 Записывает в Relevance.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.Particles && View->Family->EngineShowFlags.Niagara
388 Записывает в Relevance.bRenderCustomDepth значение ShouldRenderCustomDepth()
389 Записывает в Relevance.bShadowRelevance значение IsShadowCast(View)
390 Записывает в Relevance.bRenderInMainPass значение ShouldRenderInMainPass()
391 Записывает в Relevance.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
392 Записывает в Relevance.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
393 Записывает в Relevance.bVelocityRelevance значение DrawsVelocity() && Relevance.bOpaque && Relevance.bRenderInMainPass
395 Возвращает Relevance
```

<a id="sym-369709"></a>

## FNiagaraSceneProxy::ReleaseUniformBuffers

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 398 · function

```
void FNiagaraSceneProxy::ReleaseUniformBuffers(bool bEmpty)
```

AST · строки 398–413

```
400 Перебор — for (auto& CustomUB : CustomUniformBuffers)
402   Если (CustomUB.Value != nullptr)
404     Вызывает CustomUB.Value->ReleaseResource()
405     Операция — delete CustomUB.Value
406     Записывает в CustomUB.Value значение nullptr
410 Объявляет — const int32 ExpectedRendererCount = RenderData ? RenderData->GetNumRenderers() : 0;
411 Объявляет — const int32 CurrentUBCount = CustomUniformBuffers.Num();
412 Вызывает CustomUniformBuffers.Empty(bEmpty ? 0 : FMath::Min(ExpectedRendererCount, CurrentUBCount))
```

<a id="sym-369710"></a>

## FNiagaraSceneProxy::GetCustomUniformBufferResource

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 415 · function

```
TUniformBuffer<FPrimitiveUniformShaderParameters> * FNiagaraSceneProxy::GetCustomUniformBufferResource(FRHICommandListBase & RHICmdList,bool bHasVelocity,const FBox & InstanceBounds) const
```

AST · строки 415–501

```
418 Объявляет — uint32 KeyHash = HashCombine(bHasVelocity, InstanceBounds.IsValid);
420 Объявляет — bool bHasPrecomputedVolumetricLightmap;
421 Объявляет — FMatrix PreviousLocalToWorld;
422 Объявляет — int32 SingleCaptureIndex;
423 Объявляет — bool bOutputVelocity;
424 Объявляет — FPrimitiveSceneInfo* LocalPrimitiveSceneInfo = GetPrimitiveSceneInfo();
425 Вызывает GetScene().GetPrimitiveUniformShaderParameters_RenderThread(LocalPrimitiveSceneInfo, bHasPrecomputedVolumetricLightmap, PreviousLocalToWorld, SingleCaptureIndex, bOutputVelocity)
426 Обновляет bOutputVelocity операцией |= с AlwaysHasVelocity()
430 Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(PreviousLocalToWorld.GetScaledAxis(EAxis::X)))
431 Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(PreviousLocalToWorld.GetScaledAxis(EAxis::Y)))
432 Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(PreviousLocalToWorld.GetScaledAxis(EAxis::Z)))
433 Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(PreviousLocalToWorld.GetOrigin()))
435 Если ( InstanceBounds.IsValid )
437   Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(InstanceBounds.Min))
438   Записывает в KeyHash значение HashCombine(KeyHash, UE::Math::GetTypeHash(InstanceBounds.Max))
441 Объявляет — const FCustomPrimitiveData* LocalCustomPrimitiveData = GetCustomPrimitiveData();
442 Если (LocalCustomPrimitiveData && LocalCustomPrimitiveData->Data.Num())
444   Объявляет — const uint32 CustomFloatHash = FCrc::MemCrc32(LocalCustomPrimitiveData->Data.GetData(), LocalCustomPrimitiveData->Data.Num() * LocalCustomPrimitiveData->Data.GetTypeSize());
445   Записывает в KeyHash значение HashCombine(KeyHash, CustomFloatHash)
448 Объявляет — UE::TScopeLock LockGuard(CustomUniformBuffersGuard);
449 Объявляет — TUniformBuffer<FPrimitiveUniformShaderParameters>*& CustomUBRef = CustomUniformBuffers.FindOrAdd(KeyHash);
450 Если (CustomUBRef == nullptr)
452   Ветка препроцессора — #if RHI_RAYTRACING
453     Объявляет — const bool bHasRayTracingRepresentation = IsRayTracingEnabled() ? HasRayTracingRepresentation() && IsVisibleInRayTracing() : HasDistanceFieldRepresentation();
456     Ветка препроцессора — #else
457       Объявляет — const bool bHasRayTracingRepresentation = HasDistanceFieldRepresentation();
460   Объявляет — FPrimitiveUniformShaderParametersBuilder UBBuilder = FPrimitiveUniformShaderParametersBuilder() .Defaults() .LocalToWorld(GetLocalToWorld()) .PreviousLocalToWorld(PreviousLocalToWorld) .ActorWorldPosition(GetActorPosition()) .WorldBounds(GetBounds()) .LocalBounds(GetLocalBounds()) .CustomPrimitiveData(LocalCustomPrimitiveData) .LightingChannelMask(GetLightingChannelMask()) .LightmapDataIndex(LocalPrimitiveSceneInfo ? LocalPrimitiveSceneInfo->GetLightmapDataOffset() : 0) .LightmapUVIndex(GetLightMapCoordinateIndex()) .SingleCaptureIndex(SingleCaptureIndex) .InstanceSceneDataOffset(LocalPrimitiveSceneInfo ? LocalPrimitiveSceneInfo->GetInstanceSceneDataOffset() : INDEX_NONE) .NumInstanceSceneDataEntries(LocalPrimitiveSceneInfo ? LocalPrimitiveSceneInfo->GetNumInstanceSceneDataEntries() : 0) .InstancePayloadDataOffset(LocalPrimitiveSceneInfo ? LocalPrimitiveSceneInfo->GetInstancePayloadDataOffset() : INDEX_NONE) .InstancePayloadDataStride(LocalPrimitiveSceneInfo ? LocalPrimitiveSceneInfo->GetInstancePayloadDataStride() : 0) .ReceivesDecals(ReceivesDecals()) .OutputVelocity(bOutputVelocity) .CastContactShadow(CastsContactShadow()) .CastShadow(CastsDynamicShadow()) .Holdout(Holdout()) .HasRayTracingRepresentation(bHasRayTracingRepresentation) .HasCapsuleRepresentation(HasDynamicIndirectShadowCasterRepresentation()) .UseVolumetricLightmap(bHasPrecomputedVolumetricLightmap) .UseSingleSampleShadowFromStationaryLights(UseSingleSampleShadowFromStationaryLights()) .HasPixelAnimation(AnyMaterialHasPixelAnimation()) .IsFirstPerson(IsFirstPerson());
487   Если ( InstanceBounds.IsValid )
489     Вызывает UBBuilder.InstanceLocalBounds(InstanceBounds)
492     Вызывает UBBuilder.PreSkinnedLocalBounds(InstanceBounds)
495   Записывает в CustomUBRef значение new TUniformBuffer<FPrimitiveUniformShaderParameters>()
496   Вызывает CustomUBRef->SetContents(RHICmdList, UBBuilder.Build())
497   Вызывает CustomUBRef->InitResource(RHICmdList)
500 Возвращает CustomUBRef
```

<a id="sym-369711"></a>

## FNiagaraSceneProxy::GetCustomUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 503 · function

```
FRHIUniformBuffer * FNiagaraSceneProxy::GetCustomUniformBuffer(FRHICommandListBase & RHICmdList,bool bHasVelocity,const FBox & InstanceBounds) const
```

AST · строки 503–512

```
506 Если (bHasVelocity && !InstanceBounds.IsValid)
508   Возвращает GetUniformBuffer()
511 Возвращает GetCustomUniformBufferResource(RHICmdList, bHasVelocity, InstanceBounds)->GetUniformBufferRHI()
```

<a id="sym-369712"></a>

## FNiagaraSceneProxy::GetMemoryFootprint

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 514 · function

```
uint32 FNiagaraSceneProxy::GetMemoryFootprint() const
```

AST · строки 514–517

```
516 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-369713"></a>

## FNiagaraSceneProxy::GetAllocatedSize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 519 · function

```
uint32 FNiagaraSceneProxy::GetAllocatedSize() const
```

AST · строки 519–527

```
521 Объявляет — uint32 Size = uint32(FPrimitiveSceneProxy::GetAllocatedSize());
522 Если (RenderData)
524   Обновляет Size операцией += с RenderData->GetDynamicDataSize()
526 Возвращает Size
```

<a id="sym-369714"></a>

## FNiagaraSceneProxy::SetRenderingEnabled_GT

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 529 · function

```
void FNiagaraSceneProxy::SetRenderingEnabled_GT(bool bInRenderingEnabled)
```

AST · строки 529–535

```
531 Если (RenderData)
533   Вызывает RenderData->SetRenderingEnabled_GT(bInRenderingEnabled)
```

<a id="sym-369715"></a>

## FNiagaraSceneProxy::CanBeOccluded

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 537 · function

```
bool FNiagaraSceneProxy::CanBeOccluded() const
```

AST · строки 537–548

```
539 Выбор ветви — switch (OcclusionQueryMode)
541   Ветка ENiagaraOcclusionQueryMode::AlwaysEnabled
541     Возвращает true
542   Ветка ENiagaraOcclusionQueryMode::AlwaysDisabled
542     Возвращает false
546   Ветка default
546     Возвращает !ShouldRenderCustomDepth()
```

<a id="sym-369716"></a>

## FNiagaraSceneProxy::GetDynamicMeshElements

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 550 · function

```
void FNiagaraSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST с фрагментами · строки 550–617

```
552 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_RT)
553 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentGetDynamicMeshElements)
555 Объявляет — FScopeCycleCounter SystemStatCounter(SystemStatID);
557 Ветка препроцессора — #if NIAGARAPROXY_EVENTS_ENABLED
558   Объявляет — bool bEndPlatformEvent = false;
559   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
560     Объявляет — bool bEndTraceEvent = false;
561     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
563       Записывает в bEndTraceEvent значение true
564       Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(GetResourceName())
567   Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS
568     Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
569       Фрагмент с неоднозначным синтаксисом — else
572     Записывает в bEndPlatformEvent значение true
573     Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), *SystemStatString)
576   Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT {
578   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
579     Если (bEndTraceEvent)
581       Вызывает FCpuProfilerTrace::OutputEndEvent()
584   Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS
585     Если (bEndPlatformEvent)
587       Вызывает FPlatformMisc::EndNamedEvent()
590   Фрагмент с неоднозначным синтаксисом — }
590   Операция — ;
593 Если (RenderData)
597   Если (ViewFamily.Scene->GetFXSystem() != nullptr)
599     Вызывает RenderData->GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector, *this)
603 Если (ViewFamily.EngineShowFlags.Bounds && ViewFamily.EngineShowFlags.Particles && ViewFamily.EngineShowFlags.Niagara)
605   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
607     Если (VisibilityMap & (1 << ViewIndex))
609       Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
610       Если (HasCustomOcclusionBounds())
612         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetCustomOcclusionBounds(), IsSelected())
```

<a id="sym-369717"></a>

## FNiagaraSceneProxy::GetDynamicRayTracingInstances

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 620 · function

```
void FNiagaraSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 620–626

```
622 Если (RenderData)
624   Вызывает RenderData->GetDynamicRayTracingInstances(Collector, *this)
```

<a id="sym-369718"></a>

## FNiagaraSceneProxy::GatherSimpleLights

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 629 · function

```
void FNiagaraSceneProxy::GatherSimpleLights(const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

AST · строки 629–635

```
631 Если (RenderData)
633   Вызывает RenderData->GatherSimpleLights(OutParticleLights)
```

<a id="sym-369719"></a>

## UNiagaraComponent::UNiagaraComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 639 · function

```
UNiagaraComponent::UNiagaraComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 639–696

```
640 Инициализирует — : Super(ObjectInitializer) , bForceSolo(false) , bOverrideWarmupSettings(false) , WarmupTickDelta(1.0f / 15.0f) , AgeUpdateMode(ENiagaraAgeUpdateMode::TickDeltaTime) , DesiredAge(0.0f) , LastHandledDesiredAge(0.0f) , bCanRenderWhileSeeking(true) , SeekDelta(1 / 30.0f) , bLockDesiredAgeDeltaTimeToSeekDelta(true) , MaxSimTime(33.0f / 1000.0f) , bIsSeeking(false) , bAutoDestroy(false) , MaxTimeBeforeForceUpdateTransform(5.0f) , PreviewLODDistance(0.0f) , PreviewMaxDistance(1.0f) , bEnablePreviewLODDistance(false) #if WITH_EDITORONLY_DATA , bWaitForCompilationOnActivate(false) #endif , bAwaitingActivationDueToNotReady(false) , bActivateShouldResetWhenReady(false) , bDidAutoAttach(false) , bAllowScalability(true) , bForceLocalPlayerEffect(false) , bIsCulledByScalability(false) , bIsFullyComplete(true) , bDuringUpdateContextReset(false) , bDesiredPauseState(false) , bRecachePSOs(false) //, bIsChangingAutoAttachment(false) , ScalabilityManagerHandle(INDEX_NONE) , ForceUpdateTransformTime(0.0f) , CurrLocalBounds(ForceInit) , SystemFixedBounds(ForceInit)
676 Вызывает OverrideParameters.SetOwner(this)
678 Записывает в PrimaryComponentTick.bCanEverTick значение true
679 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
680 Записывает в PrimaryComponentTick.EndTickGroup значение TG_LastDemotable
681 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
682 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
683 Вызывает PrimaryComponentTick.SetTickFunctionEnable(false)
684 Записывает в bTickInEditor значение true
685 Записывает в bAutoActivate значение true
686 Записывает в bRenderingEnabled значение true
687 Записывает в SavedAutoAttachRelativeScale3D значение FVector(1.f, 1.f, 1.f)
689 Вызывает SetGenerateOverlapEvents(false)
690 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
694 Записывает в bReceivesDecals значение false
```

<a id="sym-369720"></a>

## UNiagaraComponent::SetBoolParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 699 · function

```
void UNiagaraComponent::SetBoolParameter(FName Parametername,bool Param)
```

Передаёт управление SetVariableBool с аргументами Parametername, Param. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает SetVariableBool(Parametername, Param)
```

<a id="sym-369721"></a>

## UNiagaraComponent::SetIntParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 704 · function

```
void UNiagaraComponent::SetIntParameter(FName ParameterName,int Param)
```

Передаёт управление SetVariableInt с аргументами ParameterName, Param. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает SetVariableInt(ParameterName, Param)
```

<a id="sym-369722"></a>

## UNiagaraComponent::SetFloatParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 709 · function

```
void UNiagaraComponent::SetFloatParameter(FName ParameterName,float Param)
```

Передаёт управление SetVariableFloat с аргументами ParameterName, Param. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает SetVariableFloat(ParameterName, Param)
```

<a id="sym-369723"></a>

## UNiagaraComponent::SetVectorParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 714 · function

```
void UNiagaraComponent::SetVectorParameter(FName ParameterName,FVector Param)
```

Передаёт управление SetVariableVec3 с аргументами ParameterName, Param. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает SetVariableVec3(ParameterName, Param)
```

<a id="sym-369724"></a>

## UNiagaraComponent::SetColorParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 719 · function

```
void UNiagaraComponent::SetColorParameter(FName ParameterName,FLinearColor Param)
```

Передаёт управление SetVariableLinearColor с аргументами ParameterName, Param. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает SetVariableLinearColor(ParameterName, Param)
```

<a id="sym-369725"></a>

## UNiagaraComponent::SetActorParameter

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 724 · function

```
void UNiagaraComponent::SetActorParameter(FName ParameterName,class AActor * Param)
```

Передаёт управление SetVariableActor с аргументами ParameterName, Param. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает SetVariableActor(ParameterName, Param)
```

<a id="sym-369726"></a>

## UNiagaraComponent::GetFXSystemAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 729 · function

```
UFXSystemAsset * UNiagaraComponent::GetFXSystemAsset() const
```

AST · строки 729–732

```
731 Возвращает Asset
```

<a id="sym-369727"></a>

## UNiagaraComponent::InitForPerformanceBaseline

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 734 · function

```
void UNiagaraComponent::InitForPerformanceBaseline()
```

AST · строки 734–739

```
736 Записывает в bNeverDistanceCull значение true
737 Вызывает SetAllowScalability(false)
738 Вызывает SetPreviewLODDistance(true, 1.0f, 10000.0f)
```

<a id="sym-369728"></a>

## UNiagaraComponent::SetLODDistance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 741 · function

```
void UNiagaraComponent::SetLODDistance(float InLODDistance,float InMaxLODDistance)
```

AST · строки 741–747

```
743 Если (!bEnablePreviewLODDistance && SystemInstanceController)
745   Вызывает SystemInstanceController->SetLODDistance(InLODDistance, InMaxLODDistance, false)
```

<a id="sym-369729"></a>

## UNiagaraComponent::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 749 · function

```
void UNiagaraComponent::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

AST · строки 749–758

```
751 Объявляет — FEmitterOverrideInfo& EmitterOverrideInfo = FindOrAddEmitterOverrideInfo(EmitterName);
752 Записывает в EmitterOverrideInfo.bEnabled значение bNewEnableState
754 Если (SystemInstanceController.IsValid() && !SystemInstanceController->IsComplete())
756   Вызывает SystemInstanceController->SetEmitterEnable(EmitterName, bNewEnableState)
```

<a id="sym-369730"></a>

## UNiagaraComponent::SetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 760 · function

```
void UNiagaraComponent::SetSystemFixedBounds(FBox LocalBounds)
```

AST · строки 760–767

```
762 Записывает в SystemFixedBounds значение LocalBounds
763 Если ( SystemInstanceController.IsValid() )
765   Вызывает SystemInstanceController->SetSystemFixedBounds(LocalBounds)
```

<a id="sym-369731"></a>

## UNiagaraComponent::GetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 769 · function

```
FBox UNiagaraComponent::GetSystemFixedBounds() const
```

AST · строки 769–772

```
771 Возвращает SystemFixedBounds
```

<a id="sym-369732"></a>

## UNiagaraComponent::ClearSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 774 · function

```
void UNiagaraComponent::ClearSystemFixedBounds()
```

AST · строки 774–781

```
776 Вызывает SystemFixedBounds.Init()
777 Если (SystemInstanceController.IsValid())
779   Вызывает SystemInstanceController->SetSystemFixedBounds(FBox(EForceInit::ForceInit))
```

<a id="sym-369733"></a>

## UNiagaraComponent::SetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 783 · function

```
void UNiagaraComponent::SetEmitterFixedBounds(FName EmitterName,FBox LocalBounds)
```

AST · строки 783–792

```
785 Объявляет — FEmitterOverrideInfo& EmitterOverrideInfo = FindOrAddEmitterOverrideInfo(EmitterName);
786 Записывает в EmitterOverrideInfo.FixedBounds значение LocalBounds
788 Если (SystemInstanceController.IsValid())
790   Вызывает SystemInstanceController->SetEmitterFixedBounds(EmitterName, LocalBounds)
```

<a id="sym-369734"></a>

## UNiagaraComponent::GetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 794 · function

```
FBox UNiagaraComponent::GetEmitterFixedBounds(FName EmitterName) const
```

AST · строки 794–801

```
796 Если ( const FEmitterOverrideInfo* EmitterOverrideInfo = FindEmitterOverrideInfo(EmitterName) )
798   Возвращает EmitterOverrideInfo->FixedBounds
800 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-369735"></a>

## UNiagaraComponent::ClearEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 803 · function

```
void UNiagaraComponent::ClearEmitterFixedBounds(FName EmitterName)
```

AST · строки 803–814

```
805 Если (FEmitterOverrideInfo* EmitterOverrideInfo = FindEmitterOverrideInfo(EmitterName))
807   Записывает в EmitterOverrideInfo->FixedBounds значение FBox(EForceInit::ForceInit)
810 Если (SystemInstanceController.IsValid())
812   Вызывает SystemInstanceController->SetEmitterFixedBounds(EmitterName, FBox(EForceInit::ForceInit))
```

<a id="sym-369736"></a>

## UNiagaraComponent::ReleaseToPool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 816 · function

```
void UNiagaraComponent::ReleaseToPool()
```

AST · строки 816–857

```
820 Если ( !IsValidChecked(this) || IsUnreachable() )
822   Завершает вызов без значения
825 Если (PoolingMethod != ENCPoolMethod::ManualRelease)
828   Если (UNiagaraComponentPool::Enabled() && FNiagaraUtilities::LogVerboseWarnings())
830     Вызывает UE_LOGF(LogNiagara, Warning, "ReleaseToPool called but PoolingMethod is (%ls) when it should be ENCPoolMethod::ManualRelease. Asset=%ls Component=%ls", *StaticEnum<ENCPoolMethod>()->GetNameStringByValue(int64(PoolingMethod)), *GetPathNameSafe(Asset), *GetPathName())
832   Завершает вызов без значения
835 Если (!IsActive())
837   Вызывает UnregisterWithScalabilityManager()
840   Объявляет — UWorld* World = GetWorld();
841   Вызывает check(World)
842   Если ( FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World))
844     Вызывает WorldMan->GetComponentPool()->ReclaimWorldParticleSystem(this)
846   Иначе
848     Вызывает DestroyComponent()
851 Иначе
854   Записывает в PoolingMethod значение ENCPoolMethod::ManualRelease_OnComplete
855   Вызывает Deactivate()
```

<a id="sym-369737"></a>

## UNiagaraComponent::GetApproxMemoryUsage

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 859 · function

```
uint32 UNiagaraComponent::GetApproxMemoryUsage() const
```

AST · строки 859–868

```
861 Объявляет — uint32 MemoryBytes = sizeof(UNiagaraComponent);
862 Обновляет MemoryBytes операцией += с static_cast<uint32>(OverrideParameters.GetResourceSize())
863 Если (SystemInstanceController)
865   Обновляет MemoryBytes операцией += с static_cast<uint32>(SystemInstanceController->GetTotalBytesUsed())
867 Возвращает MemoryBytes
```

<a id="sym-369738"></a>

## UNiagaraComponent::ActivateSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 870 · function

```
void UNiagaraComponent::ActivateSystem(bool bFlagAsJustAttached)
```

AST · строки 870–886

```
873 Если (IsActive())
877   Объявляет — bool bResetSystem = true;
878   Объявляет — bool bIsFromScalability = false;
879   Вызывает ActivateInternal(bResetSystem, bIsFromScalability)
881 Иначе
884   Вызывает Activate()
```

<a id="sym-369739"></a>

## UNiagaraComponent::GetFNameForStatID

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 890 · function

```
FName UNiagaraComponent::GetFNameForStatID() const
```

AST · строки 890–893

```
892 Возвращает Asset ? Asset->GetFNameForStatID() : Super::GetFNameForStatID()
```

<a id="sym-369740"></a>

## UNiagaraComponent::RequiresGameThreadEndOfFrameRecreate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 895 · function

```
bool UNiagaraComponent::RequiresGameThreadEndOfFrameRecreate() const
```

AST · строки 895–904

```
897 Ветка препроцессора — #if WITH_EDITORONLY_DATA
900   Возвращает true
901   Ветка препроцессора — #else
902     Возвращает false
```

<a id="sym-369741"></a>

## UNiagaraComponent::TickComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 906 · function

```
void UNiagaraComponent::TickComponent(float DeltaSeconds,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 906–1070

```
908 Вызывает LLM_SCOPE(ELLMTag::Niagara)
909 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
910 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentTick)
912 Если (!::IsValid(Asset))
915   Завершает вызов без значения
918 Объявляет — FScopeCycleCounter SystemStatCounter(Asset->GetStatID(true, false));
920 Если (bAwaitingActivationDueToNotReady)
922   Вызывает UpdateInstanceSoloMode()
923   Вызывает Activate(bActivateShouldResetWhenReady)
924   Завершает вызов без значения
927 Если (!SystemInstanceController)
929   Завершает вызов без значения
936 Если (SystemInstanceController->IsSolo() == false)
938   Вызывает SetComponentTickEnabled(false)
939   Завершает вызов без значения
942 Если (Asset->HasFixedTickDelta() && Asset->GetFixedTickDeltaTime() <= 0)
944   Завершает вызов без значения
947 Если (!IsActive() && bAutoActivate && SystemInstanceController->GetAreDataInterfacesInitialized())
949   Вызывает Activate()
952 Если (IsActive() && SystemInstanceController.Get() && !SystemInstanceController->IsComplete())
954   Вызывает check(Asset != nullptr)
955   Вызывает Asset->AddToInstanceCountStat(1, true)
956   Вызывает INC_DWORD_STAT_BY(STAT_TotalNiagaraSystemInstances, 1)
957   Вызывает INC_DWORD_STAT_BY(STAT_TotalNiagaraSystemInstancesSolo, 1)
960   Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(GetWorld()))
962     Если (WorldManager->GetDebugPlaybackMode() == ENiagaraDebugPlaybackMode::Paused)
964       Завершает вызов без значения
967     Обновляет DeltaSeconds операцией *= с WorldManager->GetDebugPlaybackRate()
971   Если ( SimCache != nullptr )
973     Объявляет — float Age = SystemInstanceController->GetAge();
975     Если ((AgeUpdateMode == ENiagaraAgeUpdateMode::DesiredAge) || (AgeUpdateMode == ENiagaraAgeUpdateMode::DesiredAgeNoSeek))
977       Если ( DesiredAge < Age )
979         Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
981       Записывает в Age значение DesiredAge
983     Иначе
985       Обновляет Age операцией += с DeltaSeconds
988     Вызывает SystemInstanceController->SimCacheTick_GameThread(SimCache, Age, DeltaSeconds, (ThisTickFunction && ThisTickFunction->IsCompletionHandleValid()) ? ThisTickFunction->GetCompletionHandle() : nullptr)
991   Иначе
991     Если (AgeUpdateMode == ENiagaraAgeUpdateMode::TickDeltaTime)
993       Вызывает SystemInstanceController->ManualTick(DeltaSeconds * CustomTimeDilation, (ThisTickFunction && ThisTickFunction->IsCompletionHandleValid()) ? ThisTickFunction->GetCompletionHandle() : nullptr)
995     Иначе
995       Если (AgeUpdateMode == ENiagaraAgeUpdateMode::DesiredAge)
997         Объявляет — float AgeDiff = FMath::Max(DesiredAge, 0.0f) - SystemInstanceController->GetAge();
998         Записывает в bIsSeeking значение false
1000         Если (FMath::Abs(AgeDiff) >= UE_KINDA_SMALL_NUMBER)
1002           Если (AgeDiff < 0.0f)
1004             Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
1005             Записывает в AgeDiff значение DesiredAge - SystemInstanceController->GetAge()
1008           Если (SystemInstanceController->GetSoloSystemSimulation().IsValid())
1010             Объявляет — FGraphEventRef CompletionEvent = (ThisTickFunction && ThisTickFunction->IsCompletionHandleValid()) ? ThisTickFunction->GetCompletionHandle() : nullptr;
1012             Объявляет — const bool bFixedTickDelta = Asset->HasFixedTickDelta();
1013             Объявляет — const float TickDelta = bFixedTickDelta ? Asset->GetFixedTickDeltaTime() : SeekDelta;
1014             Если (bLockDesiredAgeDeltaTimeToSeekDelta || AgeDiff > TickDelta)
1017               Объявляет — const int32 TicksToProcess = FMath::FloorToInt(AgeDiff / TickDelta);
1018               Записывает в CompletionEvent значение TicksToProcess == 1 ? CompletionEvent : nullptr
1020               Записывает в bIsSeeking значение SystemInstanceController->MultiTick(TicksToProcess, TickDelta, MaxSimTime, CompletionEvent)
1022             Иначе
1025               Если (!bFixedTickDelta || AgeDiff >= TickDelta)
1027                 Вызывает SystemInstanceController->ManualTick(AgeDiff, CompletionEvent)
1033       Иначе
1033         Если (AgeUpdateMode == ENiagaraAgeUpdateMode::DesiredAgeNoSeek)
1035           Объявляет — FGraphEventRef CompletionEvent = (ThisTickFunction && ThisTickFunction->IsCompletionHandleValid()) ? ThisTickFunction->GetCompletionHandle() : nullptr;
1037           Объявляет — int32 MaxForwardFrames = 5;
1038           Объявляет — float AgeDiff = DesiredAge - LastHandledDesiredAge;
1039           Объявляет — float TickDelta = Asset->HasFixedTickDelta() ? Asset->GetFixedTickDeltaTime() : SeekDelta;
1040           Если (AgeDiff < 0)
1042             Если (FMath::Abs(AgeDiff) >= TickDelta)
1046               Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
1047               Вызывает SystemInstanceController->ManualTick(TickDelta, CompletionEvent)
1050           Иначе
1050             Если (AgeDiff < MaxForwardFrames * TickDelta)
1053               Вызывает SystemInstanceController->ManualTick(FMath::Min(AgeDiff, 2 * TickDelta), CompletionEvent)
1055             Иначе
1058               Вызывает SystemInstanceController->Reset(FNiagaraSystemInstance::EResetMode::ResetAll)
1059               Вызывает SystemInstanceController->ManualTick(TickDelta, CompletionEvent)
1061           Записывает в LastHandledDesiredAge значение DesiredAge
1064   Если (SceneProxy != nullptr)
1066     Объявляет — FNiagaraSceneProxy* NiagaraProxy = static_cast<FNiagaraSceneProxy*>(SceneProxy);
1067     Вызывает NiagaraProxy->SetRenderingEnabled_GT(bRenderingEnabled && (bCanRenderWhileSeeking || bIsSeeking == false))
```

<a id="sym-369742"></a>

## UNiagaraComponent::AdditionalStatObject

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1072 · function

```
const UObject * UNiagaraComponent::AdditionalStatObject() const
```

AST · строки 1072–1075

```
1074 Возвращает Asset
```

<a id="sym-369743"></a>

## UNiagaraComponent::ResetSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1077 · function

```
void UNiagaraComponent::ResetSystem()
```

Передаёт управление Activate с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает Activate(true)
```

<a id="sym-369744"></a>

## UNiagaraComponent::ReinitializeSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1082 · function

```
void UNiagaraComponent::ReinitializeSystem()
```

AST · строки 1082–1086

```
1084 Вызывает DestroyInstanceNotComponent()
1085 Вызывает Activate(true)
```

<a id="sym-369745"></a>

## UNiagaraComponent::GetRenderingEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1088 · function

```
bool UNiagaraComponent::GetRenderingEnabled() const
```

AST · строки 1088–1091

```
1090 Возвращает bRenderingEnabled
```

<a id="sym-369746"></a>

## UNiagaraComponent::SetRenderingEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1093 · function

```
void UNiagaraComponent::SetRenderingEnabled(bool bInRenderingEnabled)
```

Выполняет присваивание bRenderingEnabled из bInRenderingEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1093–1096

```
1095 Записывает в bRenderingEnabled значение bInRenderingEnabled
```

<a id="sym-369747"></a>

## UNiagaraComponent::AdvanceSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1098 · function

```
void UNiagaraComponent::AdvanceSimulation(int32 TickCount,float TickDeltaSeconds)
```

AST · строки 1098–1104

```
1100 Если (SystemInstanceController.IsValid() && TickDeltaSeconds > SMALL_NUMBER)
1102   Вызывает SystemInstanceController->AdvanceSimulation(TickCount, TickDeltaSeconds)
```

<a id="sym-369748"></a>

## UNiagaraComponent::AdvanceSimulationByTime

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1106 · function

```
void UNiagaraComponent::AdvanceSimulationByTime(float SimulateTime,float TickDeltaSeconds)
```

AST · строки 1106–1113

```
1108 Если (SystemInstanceController.IsValid() && TickDeltaSeconds > SMALL_NUMBER)
1110   Объявляет — const int32 TickCount = FMath::FloorToInt(SimulateTime / TickDeltaSeconds);
1111   Вызывает SystemInstanceController->AdvanceSimulation(TickCount, TickDeltaSeconds)
```

<a id="sym-369749"></a>

## UNiagaraComponent::SetPaused

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1115 · function

```
void UNiagaraComponent::SetPaused(bool bInPaused)
```

AST · строки 1115–1142

```
1117 Записывает в bDesiredPauseState значение bInPaused
1119 Объявляет — bool bIsActuallyActive = SystemInstanceController.IsValid() && SystemInstanceController->GetRequestedExecutionState() == ENiagaraExecutionState::Active && SystemInstanceController->GetActualExecutionState() == ENiagaraExecutionState::Active;
1123 Если (!bIsActuallyActive)
1127   Завершает вызов без значения
1130 Если (bIsActuallyActive && !bInPaused)
1133   Вызывает RegisterWithScalabilityManager()
1135 Иначе
1138   Вызывает UnregisterWithScalabilityManager()
1141 Вызывает SetPausedInternal(bDesiredPauseState, false)
```

<a id="sym-369750"></a>

## UNiagaraComponent::IsPaused

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1144 · function

```
bool UNiagaraComponent::IsPaused() const
```

AST · строки 1144–1152

```
1148 Объявляет — bool bIsInstanceValid = SystemInstanceController.IsValid();
1149 Объявляет — bool bIsInstanceRunning = bIsInstanceValid && SystemInstanceController->GetRequestedExecutionState() == ENiagaraExecutionState::Active && SystemInstanceController->GetActualExecutionState() == ENiagaraExecutionState::Active;
1150 Вызывает ensure(bIsInstanceRunning == false || bIsCulledByScalability || SystemInstanceController->IsPaused() == bDesiredPauseState)
1151 Возвращает bDesiredPauseState
```

<a id="sym-369751"></a>

## UNiagaraComponent::SetPausedInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1154 · function

```
void UNiagaraComponent::SetPausedInternal(bool bInPaused,bool bIsScalabilityCull)
```

AST · строки 1154–1171

```
1156 Если (bIsScalabilityCull)
1158   Записывает в bIsCulledByScalability значение bInPaused
1161 Если (SystemInstanceController.IsValid())
1163   Объявляет — bool bShouldPauseFromScalability = false;
1164   Вызывает check(GetAsset())
1165   Если (UNiagaraEffectType* FXType = GetAsset()->GetEffectType())
1167     Записывает в bShouldPauseFromScalability значение FXType->CullReaction == ENiagaraCullReaction::PauseResume && bIsCulledByScalability
1169   Вызывает SystemInstanceController->SetPaused(bShouldPauseFromScalability || bDesiredPauseState)
```

<a id="sym-369752"></a>

## UNiagaraComponent::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1173 · function

```
UNiagaraDataInterface * UNiagaraComponent::GetDataInterface(const FString & Name)
```

AST · строки 1173–1176

```
1175 Возвращает UNiagaraFunctionLibrary::GetDataInterface(UNiagaraDataInterface::StaticClass(), this, *Name)
```

<a id="sym-369753"></a>

## UNiagaraComponent::SetSystemSignificanceIndex

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1178 · function

```
void UNiagaraComponent::SetSystemSignificanceIndex(int32 InIndex)
```

AST · строки 1178–1181

```
1180 Если (SystemInstanceController)
1180   Вызывает SystemInstanceController->SetSystemSignificanceIndex(InIndex)
```

<a id="sym-369754"></a>

## UNiagaraComponent::IsWorldReadyToRun

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1183 · function

```
bool UNiagaraComponent::IsWorldReadyToRun() const
```

AST · строки 1183–1202

```
1186 Объявляет — UWorld* World = GetWorld();
1187 Если ( World == nullptr)
1189   Возвращает false
1192 Если ( FNiagaraGpuComputeDispatchInterface::Get(World) == nullptr )
1194   Возвращает false
1197 Если (FNiagaraWorldManager::Get(World) == nullptr)
1199   Возвращает false
1201 Возвращает true
```

<a id="sym-369755"></a>

## UNiagaraComponent::InitializeSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1204 · function

```
bool UNiagaraComponent::InitializeSystem()
```

AST · строки 1204–1272

```
1206 Если (SystemInstanceController.IsValid() == false)
1208   Вызывает LLM_SCOPE(ELLMTag::Niagara)
1209   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1211   Объявляет — UWorld* World = GetWorld();
1212   Вызывает check(World)
1213   Вызывает check(Asset)
1215   Объявляет — const bool bPooled = PoolingMethod != ENCPoolMethod::None;
1216   Вызывает OverrideParameters.MarkParametersDirty()
1218   Записывает в SystemInstanceController значение MakeShared<FNiagaraSystemInstanceController, ESPMode::ThreadSafe>()
1219   Вызывает SystemInstanceController->Initialize(*World, *Asset, &OverrideParameters, this, TickBehavior, bPooled, RandomSeedOffset, RequiresSoloMode(), bOverrideWarmupSettings ? WarmupTickCount : -1, WarmupTickDelta)
1220   Вызывает SystemInstanceController->SetOnPostTick(FNiagaraSystemInstance::FOnPostTick::CreateUObject(this, &UNiagaraComponent::PostSystemTick_GameThread))
1221   Вызывает SystemInstanceController->SetOnComplete(FNiagaraSystemInstance::FOnComplete::CreateUObject(this, &UNiagaraComponent::OnSystemComplete))
1224   Вызывает SystemInstanceController->SetOnMaterialsUpdated(FNiagaraSystemInstanceController::FOnMaterialsUpdated::CreateUObject(this, &UNiagaraComponent::MarkRenderStateDirty))
1226   Если (bEnableGpuComputeDebug)
1228     Вызывает SystemInstanceController->SetGpuComputeDebug(bEnableGpuComputeDebug != 0)
1231   Если (bEnablePreviewLODDistance)
1233     Вызывает SystemInstanceController->SetLODDistance(PreviewLODDistance, PreviewMaxDistance, true)
1236   Если (SystemFixedBounds.IsValid)
1238     Вызывает SystemInstanceController->SetSystemFixedBounds(SystemFixedBounds)
1240   Перебор — for ( const FEmitterOverrideInfo& EmitterOverrideInfo : EmitterOverrideInfos)
1242     Если (!EmitterOverrideInfo.bEnabled)
1244       Вызывает SystemInstanceController->SetEmitterEnable(EmitterOverrideInfo.EmitterName, EmitterOverrideInfo.bEnabled)
1246     Если (EmitterOverrideInfo.FixedBounds.IsValid)
1248       Вызывает SystemInstanceController->SetEmitterFixedBounds(EmitterOverrideInfo.EmitterName, EmitterOverrideInfo.FixedBounds)
1252   Объявляет — const FNiagaraReadinessSettings& ReadinessSettings = GetReadinessSettings();
1253   Если (ReadinessSettings.PSOPrecacheSettings.PrecachingTime == ENiagaraPSOPrecachingTime::OnInitialize || ReadinessSettings.PSOPrecacheSettings.PrecachingTime == ENiagaraPSOPrecachingTime::OnActivated)
1256     Вызывает PrecachePSOs()
1259   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1260     Вызывает OnSystemInstanceChangedDelegate.Broadcast()
1263   Вызывает MarkRenderStateDirty()
1265   Если (GIsAutomationTesting && GetAsset() != nullptr)
1267     Вызывает UE_LOGF(LogNiagara, Log, "UNiagaraComponent> System %ls initialized.", *GetAsset()->GetPathName())
1269   Возвращает true
1271 Возвращает false
```

<a id="sym-369756"></a>

## UNiagaraComponent::Activate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1274 · function

```
void UNiagaraComponent::Activate(bool bReset)
```

Передаёт управление ActivateInternal с аргументами bReset, false. Сам вызов записан как отдельная инструкция.

AST · строки 1274–1277

```
1276 Вызывает ActivateInternal(bReset, false)
```

<a id="sym-369757"></a>

## UNiagaraComponent::ActivateInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1279 · function

```
void UNiagaraComponent::ActivateInternal(bool bReset,bool bIsScalabilityCull)
```

AST с фрагментами · строки 1279–1558

```
1282 Операция — struct FScopedComponentTickEnabled { FScopedComponentTickEnabled(UNiagaraComponent* InComponent) : Component(InComponent) {} ~FScopedComponentTickEnabled() { Component->PrimaryComponentTick.bStartWithTickEnabled &= bTickEnabled; Component->SetComponentTickEnabled(bTickEnabled); } UNiagaraComponent* Component = nullptr; bool bTickEnabled = false; }
1289 Объявляет — FScopedComponentTickEnabled ScopedComponentTickEnabled(this);
1291 Операция — ON_SCOPE_EXIT { FNiagaraInsights::NotifyComponentActivate(this, bReset, bIsScalabilityCull, bAwaitingActivationDueToNotReady); }
1293 Записывает в bAwaitingActivationDueToNotReady значение false
1296 Если (bReset)
1298   Вызывает CurrLocalBounds.Init()
1301 Если (!NiagaraComponentPrivate::GbComponentsEnabled)
1303   Вызывает UnregisterWithScalabilityManager()
1304   Вызывает OnSystemComplete(true)
1305   Завершает вызов без значения
1308 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentActivate)
1309 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetWorld(), GetAsset(), this), Activation)
1311 Если (Asset == nullptr)
1313   Вызывает DestroyInstance()
1314   Если (NiagaraComponentPrivate::GWarnNullAsset && !HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject | RF_ClassDefaultObject))
1316     Вызывает UE_LOGF(LogNiagara, Warning, "Failed to activate Niagara Component due to missing or invalid asset! (%ls)", *GetFullName())
1318   Завершает вызов без значения
1321 Объявляет — UWorld* World = GetWorld();
1324 Если (!FApp::CanEverRender() || !World || World->IsNetMode(NM_DedicatedServer) || World->bIsTearingDown)
1328   Если (bAutoDestroy || (NiagaraComponentPrivate::bDestroyAllComponentsThatCantRender && IsRegistered()))
1330     Вызывает DestroyComponent()
1332   Завершает вызов без значения
1335 Если (!IsRegistered())
1337   Завершает вызов без значения
1341 Если (FNiagaraComponentSettings::IsSystemAllowedToRun(Asset) == false)
1343   Завершает вызов без значения
1348 Если (SystemInstanceController.IsValid() && SystemInstanceController->GetSystem() != Asset)
1350   Вызывает UnregisterWithScalabilityManager()
1351   Вызывает OnSystemComplete(true)
1354 Ветка препроцессора — #if WITH_EDITOR
1356   Если (Asset->HasOutstandingCompilationRequests(true))
1358     Если (bWaitForCompilationOnActivate || NiagaraComponentPrivate::GForceWaitForCompilationOnActivate || GIsAutomationTesting)
1360       Вызывает Asset->WaitForCompilationComplete(true)
1362     Вызывает Asset->PollForCompilationComplete()
1366 Объявляет — bool bIsReady = Asset->IsReadyToRun() && IsWorldReadyToRun();
1367 Обновляет bIsReady операцией &= с CheckPSOCacheIsReadyToRun()
1369 Если (!bIsReady)
1371   Записывает в bAwaitingActivationDueToNotReady значение true
1372   Записывает в bActivateShouldResetWhenReady значение bReset
1373   Записывает в ScopedComponentTickEnabled.bTickEnabled значение true
1374   Вызывает UpdateInstanceSoloMode()
1375   Завершает вызов без значения
1378 Если (bReset)
1380   Вызывает UnregisterWithScalabilityManager()
1383 Если (!bIsScalabilityCull && bIsCulledByScalability && ScalabilityManagerHandle != INDEX_NONE)
1387   Завершает вызов без значения
1390 Если (!Asset->IsAllowedByScalability())
1392   Вызывает OnSystemComplete(true)
1393   Завершает вызов без значения
1396 Записывает в bIsFullyComplete значение false
1397 Записывает в bIsCulledByScalability значение false
1400 Если (bIsScalabilityCull == false)
1402   Записывает в bDesiredPauseState значение false
1403   Вызывает SetPausedInternal(false, false)
1407 Вызывает ResolveOwnerAllowsScalability(false)
1412 Вызывает SetLastRenderTime(GetWorld()->GetTimeSeconds())
1415 Объявляет — const bool bWasAutoAttached = bDidAutoAttach;
1416 Записывает в bDidAutoAttach значение false
1417 Если (bAutoManageAttachment)
1419   Объявляет — USceneComponent* NewParent = AutoAttachParent.Get();
1420   Если (NewParent)
1422     Объявляет — const bool bAlreadyAttached = GetAttachParent() && (GetAttachParent() == NewParent) && (GetAttachSocketName() == AutoAttachSocketName) && GetAttachParent()->GetAttachChildren().Contains(this);
1423     Если (!bAlreadyAttached)
1425       Записывает в bDidAutoAttach значение bWasAutoAttached
1426       Вызывает CancelAutoAttachment(true)
1427       Записывает в SavedAutoAttachRelativeLocation значение GetRelativeLocation()
1428       Записывает в SavedAutoAttachRelativeRotation значение GetRelativeRotation()
1429       Записывает в SavedAutoAttachRelativeScale3D значение GetRelativeScale3D()
1431       Вызывает AttachToComponent(NewParent, FAttachmentTransformRules(AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule, bAutoAttachWeldSimulatedBodies), AutoAttachSocketName)
1435     Записывает в bDidAutoAttach значение true
1438   Иначе
1440     Вызывает CancelAutoAttachment(true)
1444 Если (ShouldPreCull())
1446   Ветка препроцессора — #if WITH_PARTICLE_PERF_CSV_STATS
1448     Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
1450       Если (CSVProfiler->IsCapturing() && FParticlePerfStats::GetCSVStatsEnabled())
1452         Объявляет — static FName PreCullStatName(TEXT("NiagaraCulled/PreCull"));
1453         Вызывает CSVProfiler->RecordCustomStat(PreCullStatName, CSV_CATEGORY_INDEX(Particles), 1, ECsvCustomStatOp::Accumulate)
1459   Вызывает OnSystemComplete(true)
1460   Завершает вызов без значения
1465 Если (bReset == false && IsActive() && SystemInstanceController != nullptr && SystemInstanceController->GetRequestedExecutionState() == ENiagaraExecutionState::Active && SystemInstanceController->GetActualExecutionState() == ENiagaraExecutionState::Active)
1472   Вызывает ensure(SystemInstanceController->IsSolo() == IsComponentTickEnabled())
1473   Записывает в ScopedComponentTickEnabled.bTickEnabled значение IsComponentTickEnabled()
1474   Завершает вызов без значения
1478 Вызывает checkf(!(bIsCulledByScalability && IsPaused()), TEXT("We should never be paused when being re-activated by scalability. We unregister from the manager when paused so we should never get here."))
1479 Вызывает SetPausedInternal(false, false)
1481 Вызывает DestroyCullProxy()
1484 Если (bReset || ShouldActivate() == true)
1486   Вызывает SetActiveFlag(true)
1487   Вызывает OnComponentActivated.Broadcast(this, bReset)
1490 Ветка препроцессора — #if WITH_EDITOR
1493   Если (!World->IsGameWorld())
1495     Вызывает ApplyOverridesToParameterStore()
1499 Объявляет — FNiagaraSystemInstance::EResetMode ResetMode = FNiagaraSystemInstance::EResetMode::ResetSystem;
1500 Если (InitializeSystem())
1502   Записывает в ResetMode значение FNiagaraSystemInstance::EResetMode::None
1505   Если (!CheckPSOCacheIsReadyToRun())
1507     Записывает в bAwaitingActivationDueToNotReady значение true
1508     Записывает в bActivateShouldResetWhenReady значение bReset
1509     Записывает в ScopedComponentTickEnabled.bTickEnabled значение true
1510     Вызывает UpdateInstanceSoloMode()
1511     Завершает вызов без значения
1515 Если (!SystemInstanceController)
1517   Вызывает OnSystemComplete(true)
1518   Завершает вызов без значения
1523 Вызывает SystemInstanceController->SetLastRenderTime(GetLastRenderTime())
1525 Вызывает RegisterWithScalabilityManager()
1528 Если (!IsRenderStateCreated())
1530   Вызывает CreateRenderState_Concurrent(nullptr)
1534 Вызывает SystemInstanceController->Activate(ResetMode)
1536 Если (SystemInstanceController.IsValid())
1538   Если (SystemInstanceController->IsComplete())
1540     Вызывает OnSystemComplete(true)
1542   Иначе
1542     Если (SystemInstanceController->IsSolo())
1544       Объявляет — const ETickingGroup SoloTickGroup = SystemInstanceController->CalculateTickGroup();
1545       Записывает в PrimaryComponentTick.TickGroup значение FMath::Max(TG_PrePhysics, SoloTickGroup)
1546       Записывает в PrimaryComponentTick.EndTickGroup значение TG_LastDemotable
1549       Записывает в ScopedComponentTickEnabled.bTickEnabled значение true
1553 Если (bIsScalabilityCull)
1556   Вызывает SetPausedInternal(bDesiredPauseState, false)
```

<a id="sym-369758"></a>

## UNiagaraComponent::ActivateInternal::FScopedComponentTickEnabled::FScopedComponentTickEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1284 · function

```
UNiagaraComponent::ActivateInternal::FScopedComponentTickEnabled::FScopedComponentTickEnabled(UNiagaraComponent * InComponent)
```

AST · строки 1284–1284

```
1284 Инициализирует — : Component(InComponent)
1284 Пустое тело функции.
```

<a id="sym-369759"></a>

## UNiagaraComponent::ActivateInternal::FScopedComponentTickEnabled::~FScopedComponentTickEnabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1285 · function

```
UNiagaraComponent::ActivateInternal::FScopedComponentTickEnabled::~FScopedComponentTickEnabled()
```

AST · строки 1285–1285

```
1285 Обновляет Component->PrimaryComponentTick.bStartWithTickEnabled операцией &= с bTickEnabled
1285 Вызывает Component->SetComponentTickEnabled(bTickEnabled)
```

<a id="sym-369760"></a>

## UNiagaraComponent::Deactivate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1560 · function

```
void UNiagaraComponent::Deactivate()
```

Передаёт управление DeactivateInternal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1560–1563

```
1562 Вызывает DeactivateInternal(false)
```

<a id="sym-369761"></a>

## UNiagaraComponent::DeactivateInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1565 · function

```
void UNiagaraComponent::DeactivateInternal(bool bIsScalabilityCull)
```

AST · строки 1565–1623

```
1567 Вызывает FNiagaraInsights::NotifyComponentDeactivate(this, false, bIsScalabilityCull)
1569 Объявляет — bool bWasCulledByScalabiltiy = bIsCulledByScalability;
1570 Записывает в bAwaitingActivationDueToNotReady значение false
1572 Если (bIsScalabilityCull)
1574   Записывает в bIsCulledByScalability значение true
1576   Если (!Asset->NeedsSortedSignificanceCull())
1579     Вызывает CreateCullProxy()
1582 Иначе
1586   Вызывает UnregisterWithScalabilityManager()
1589   Записывает в bDesiredPauseState значение false
1590   Вызывает SetPausedInternal(false, false)
1593 Если (IsActive() && SystemInstanceController)
1595   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentDeactivate)
1596   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1602   Если (SystemInstanceController->IsSolo() == false)
1604     Вызывает Super::Deactivate()
1607   Вызывает SystemInstanceController->Deactivate()
1611   Вызывает SetActiveFlag(SystemInstanceController ? !SystemInstanceController->IsComplete() : false)
1613 Иначе
1615   Вызывает Super::Deactivate()
1617   Если (bWasCulledByScalabiltiy && !bIsCulledByScalability)
1619     Вызывает OnSystemComplete(true)
1621   Вызывает SetActiveFlag(false)
```

<a id="sym-369762"></a>

## UNiagaraComponent::DeactivateImmediate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1625 · function

```
void UNiagaraComponent::DeactivateImmediate()
```

Передаёт управление DeactivateImmediateInternal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1625–1628

```
1627 Вызывает DeactivateImmediateInternal(false)
```

<a id="sym-369763"></a>

## UNiagaraComponent::GetRequestedExecutionState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1630 · function

```
ENiagaraExecutionState UNiagaraComponent::GetRequestedExecutionState() const
```

AST · строки 1630–1633

```
1632 Возвращает SystemInstanceController ? SystemInstanceController->GetRequestedExecutionState() : ENiagaraExecutionState::Complete
```

<a id="sym-369764"></a>

## UNiagaraComponent::GetExecutionState

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1635 · function

```
ENiagaraExecutionState UNiagaraComponent::GetExecutionState() const
```

AST · строки 1635–1638

```
1637 Возвращает SystemInstanceController ? SystemInstanceController->GetActualExecutionState() : ENiagaraExecutionState::Complete
```

<a id="sym-369765"></a>

## UNiagaraComponent::IsComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1640 · function

```
bool UNiagaraComponent::IsComplete() const
```

AST · строки 1640–1643

```
1642 Возвращает SystemInstanceController ? SystemInstanceController->IsComplete() : true
```

<a id="sym-369766"></a>

## UNiagaraComponent::DeactivateImmediateInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1645 · function

```
void UNiagaraComponent::DeactivateImmediateInternal(bool bIsScalabilityCull)
```

AST · строки 1645–1680

```
1647 Вызывает FNiagaraInsights::NotifyComponentDeactivate(this, true, bIsScalabilityCull)
1649 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentDeactivate)
1650 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
1652 Вызывает Super::Deactivate()
1660 Если (bIsScalabilityCull)
1662   Записывает в bIsCulledByScalability значение true
1664 Иначе
1666   Вызывает UnregisterWithScalabilityManager()
1669 Вызывает SetActiveFlag(false)
1671 Если (SystemInstanceController)
1673   Вызывает SystemInstanceController->Deactivate(true)
1676 Если (bIsFullyComplete == false)
1678   Вызывает OnSystemComplete(true)
```

<a id="sym-369767"></a>

## UNiagaraComponent::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1682 · function

```
bool UNiagaraComponent::ShouldPreCull()
```

AST · строки 1682–1703

```
1684 Если (bAllowScalability && bOwnerAllowsScalabiltiy)
1686   Если (UNiagaraSystem* System = GetAsset())
1688     Если (UNiagaraEffectType* EffectType = System->GetEffectType())
1690       Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(GetWorld()))
1692         Если (EffectType->UpdateFrequency == ENiagaraScalabilityUpdateFrequency::SpawnOnly)
1695           Возвращает WorldMan->ShouldPreCull(GetAsset(), this)
1702 Возвращает false
```

<a id="sym-369768"></a>

## UNiagaraComponent::RegisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1705 · function

```
void UNiagaraComponent::RegisterWithScalabilityManager()
```

AST · строки 1705–1721

```
1707 Если (ScalabilityManagerHandle == INDEX_NONE && bAllowScalability && bOwnerAllowsScalabiltiy)
1709   Если (UNiagaraSystem* System = GetAsset())
1711     Если (UNiagaraEffectType* EffectType = System->GetEffectType())
1713       Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(GetWorld()))
1715         Записывает в ScalabilityEffectType значение EffectType
1716         Вызывает WorldMan->RegisterWithScalabilityManager(this, ScalabilityEffectType)
```

<a id="sym-369769"></a>

## UNiagaraComponent::UnregisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1723 · function

```
void UNiagaraComponent::UnregisterWithScalabilityManager()
```

AST · строки 1723–1735

```
1725 Если (ScalabilityManagerHandle != INDEX_NONE)
1727   Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(GetWorld()))
1729     Вызывает WorldMan->UnregisterWithScalabilityManager(this, ScalabilityEffectType)
1732 Записывает в bIsCulledByScalability значение false
1733 Записывает в ScalabilityEffectType значение nullptr
1734 Записывает в ScalabilityManagerHandle значение INDEX_NONE
```

<a id="sym-369770"></a>

## UNiagaraComponent::PostSystemTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1737 · function

```
void UNiagaraComponent::PostSystemTick_GameThread()
```

AST · строки 1737–1800

```
1739 Вызывает check(SystemInstanceController.IsValid())
1741 Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
1744   Ветка препроцессора — #if WITH_EDITOR || DO_CHECK
1745     Вызывает UE_LOGF(LogNiagara, Warning, "Niagara component %ls PostSystemTick_GameThread was called during PostLoad. This should not happen, as it can lead to dangling RT pointers.", *GetPathName())
1746     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
1748   Завершает вызов без значения
1751 Ветка препроцессора — #if WITH_EDITOR
1752   Если (SystemInstanceController->HandleNeedsUIResync())
1754     Перебор — for (UNiagaraDataInterface* OverrideDataInterface : OverrideParameters.GetDataInterfaces())
1756       Если (OverrideDataInterface != nullptr)
1758         Вызывает OverrideDataInterface->RefreshErrors()
1765 Вызывает SystemInstanceController->SetLastRenderTime(GetLastRenderTime())
1767 Вызывает MarkRenderDynamicDataDirty()
1770 Объявляет — const FBox NewLocalBounds = SystemInstanceController->GetLocalBounds();
1771 Обновляет ForceUpdateTransformTime операцией += с GetWorld()->GetDeltaSeconds()
1772 Если (!CurrLocalBounds.IsValid || !CurrLocalBounds.IsInsideOrOn(NewLocalBounds.Min) || !CurrLocalBounds.IsInsideOrOn(NewLocalBounds.Max) || (ForceUpdateTransformTime > MaxTimeBeforeForceUpdateTransform))
1777   Записывает в CurrLocalBounds значение NewLocalBounds
1778   Записывает в ForceUpdateTransformTime значение 0.0f
1779   Вызывает UpdateComponentToWorld()
1783 Если (auto NiagaraProxy = static_cast<FNiagaraSceneProxy*>(SceneProxy))
1785   Если (auto RenderData = NiagaraProxy->GetSystemRenderData())
1787     Вызывает SystemInstanceController->PostTickRenderers(*RenderData)
1791 Если (bRecachePSOs)
1793   Объявляет — const FNiagaraReadinessSettings& ReadinessSettings = GetReadinessSettings();
1794   Если (ReadinessSettings.PSOPrecacheSettings.PrecachingTime != ENiagaraPSOPrecachingTime::None && UPSOPrecacheSettingsManager::GetSettings().ParticlePrecachingTime > 1)
1796     Вызывает PrecachePSOs()
1798   Записывает в bRecachePSOs значение false
```

<a id="sym-369771"></a>

## UNiagaraComponent::OnSystemComplete

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1802 · function

```
void UNiagaraComponent::OnSystemComplete(bool bExternalCompletion)
```

AST с фрагментами · строки 1802–1932

```
1804 Вызывает FNiagaraInsights::NotifyComponentComplete(this, bExternalCompletion)
1807 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1808   Если ( !bExternalCompletion && !bIsCulledByScalability )
1810     Если ( UWorld* World = GetWorld() )
1812       Объявляет — FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(GetWorld());
1813       Если ( WorldManager->GetDebugPlaybackMode() == ENiagaraDebugPlaybackMode::Loop )
1816         Объявляет — static const auto CVarGlobalLoopTime = IConsoleManager::Get().FindConsoleVariable(TEXT("fx.Niagara.Debug.GlobalLoopTime"));
1817         Если (CVarGlobalLoopTime && (CVarGlobalLoopTime->GetFloat() <= 0.0f))
1819           Вызывает Activate(true)
1821         Завершает вызов без значения
1828 Вызывает SetComponentTickEnabled(false)
1829 Вызывает SetActiveFlag(false)
1832 Если (SystemInstanceController)
1834   Если (auto NiagaraProxy = static_cast<FNiagaraSceneProxy*>(SceneProxy))
1836     Если (auto RenderData = NiagaraProxy->GetSystemRenderData())
1838       Вызывает SystemInstanceController->NotifyRenderersComplete(*RenderData)
1844 Вызывает MarkRenderDynamicDataDirty()
1849 Если (bIsCulledByScalability == false && bDuringUpdateContextReset == false)
1851   Записывает в bIsFullyComplete значение true
1852   Вызывает DestroyCullProxy()
1855   Ветка препроцессора — #if WITH_EDITOR
1858     Если (!GIsReconstructingBlueprintInstances)
1858       Операция — 
1861   Вызывает OnSystemFinished.Broadcast(this)
1865   Если (PoolingMethod == ENCPoolMethod::AutoRelease)
1867     Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(GetWorld()))
1869       Вызывает WorldManager->GetComponentPool()->ReclaimWorldParticleSystem(this)
1872   Иначе
1872     Если (PoolingMethod == ENCPoolMethod::ManualRelease_OnComplete)
1874       Записывает в PoolingMethod значение ENCPoolMethod::ManualRelease
1875       Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(GetWorld()))
1877         Вызывает WorldManager->GetComponentPool()->ReclaimWorldParticleSystem(this)
1880     Иначе
1880       Если (bAutoDestroy)
1883         Вызывает DestroyComponent()
1886       Иначе
1890         Если (IsRenderStateCreated())
1892           Вызывает DestroyRenderState_Concurrent()
1896   Если (!bAutoDestroy)
1898     Если (bAutoManageAttachment)
1900       Вызывает CancelAutoAttachment(/*bDetachFromParent=*/ true)
1904   Если (IsRegisteredWithScalabilityManager())
1906     Если (bExternalCompletion == false)
1909       Если (UNiagaraEffectType* EffectType = GetAsset()->GetEffectType())
1912         Если (EffectType->CullReaction == ENiagaraCullReaction::DeactivateImmediateResume || EffectType->CullReaction == ENiagaraCullReaction::DeactivateResume)
1914           Если (NiagaraComponentPrivate::GWarnAsleepCullReaction == 1 && GetAsset())
1917             Вызывает UE_LOGF(LogNiagara, Warning, "Niagara Effect has completed naturally but has an effect type with the \"Asleep\" cull reaction. If an effect like this is culled before it can complete then it could leak into the scalability manager and be reactivated incorrectly. Please verify this is using the correct EffectType.\nComponent:%ls\nSystem:%ls" , *GetFullName(), *GetFullNameSafe(GetAsset()))
1924     Вызывает UnregisterWithScalabilityManager()
1928 Если (GIsAutomationTesting && GetAsset() != nullptr)
1930   Вызывает UE_LOGF(LogNiagara, Log, "UNiagaraComponent> System %ls completed.", *GetAsset()->GetPathName())
```

<a id="sym-369772"></a>

## UNiagaraComponent::DestroyInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1934 · function

```
void UNiagaraComponent::DestroyInstance()
```

AST · строки 1934–1957

```
1939 Вызывает SetActiveFlag(false)
1940 Вызывает UnregisterWithScalabilityManager()
1942 Если (SystemInstanceController)
1944   Вызывает SystemInstanceController->Deactivate(true)
1946   Если (SystemInstanceController)
1948     Вызывает SystemInstanceController->Release()
1949     Записывает в SystemInstanceController значение nullptr
1953 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1954   Вызывает OnSystemInstanceChangedDelegate.Broadcast()
1956 Вызывает MarkRenderStateDirty()
```

<a id="sym-369773"></a>

## UNiagaraComponent::DestroyInstanceNotComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1959 · function

```
void UNiagaraComponent::DestroyInstanceNotComponent()
```

AST · строки 1959–1970

```
1961 Объявляет — const bool bCachedAutoDestroy = bAutoDestroy;
1962 Объявляет — const ENCPoolMethod CachedPoolMethod = PoolingMethod;
1963 Записывает в bAutoDestroy значение false
1964 Записывает в PoolingMethod значение ENCPoolMethod::None
1966 Вызывает DestroyInstance()
1968 Записывает в bAutoDestroy значение bCachedAutoDestroy
1969 Записывает в PoolingMethod значение CachedPoolMethod
```

<a id="sym-369774"></a>

## UNiagaraComponent::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 1972 · function

```
void UNiagaraComponent::OnPooledReuse(UWorld * NewWorld)
```

AST · строки 1972–2008

```
1974 Вызывает check(IsValidChecked(this))
1976 Вызывает ParameterCollectionOverrides.Reset()
1978 Вызывает SetUserParametersToDefaultValues()
1981 Вызывает SetVisibility(true)
1982 Вызывает SetHiddenInGame(false)
1984 Если (GetWorld() != NewWorld)
1988   Вызывает Rename(nullptr, NewWorld)
1993 Вызывает SetLastRenderTime(GetWorld()->GetTimeSeconds())
1995 Записывает в ForceUpdateTransformTime значение 0.0f
1996 Вызывает CurrLocalBounds.Init()
1997 Вызывает SystemFixedBounds.Init()
1998 Вызывает EmitterOverrideInfos.Empty()
2000 Вызывает PrimaryComponentTick.SetTickFunctionEnable(false)
2002 Если (SystemInstanceController != nullptr)
2004   Вызывает UpdateInstanceSoloMode()
2005   Вызывает SystemInstanceController->OnPooledReuse(*NewWorld)
2006   Вызывает SystemInstanceController->SetLastRenderTime(GetLastRenderTime())
```

<a id="sym-369775"></a>

## UNiagaraComponent::IsActiveForUpdateContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2010 · function

```
bool UNiagaraComponent::IsActiveForUpdateContext() const
```

AST · строки 2010–2019

```
2012 Возвращает // If we are activate and the execution state is also active (anything else means we were winding down / disabled) (IsActive() && GetRequestedExecutionState() == ENiagaraExecutionState::Active) || // We were waiting on compilation / DDC request to come back (bAwaitingActivationDueToNotReady && PrimaryComponentTick.IsTickFunctionEnabled()) || // We are registered with scalabilty, in which case allow it to take control IsRegisteredWithScalabilityManager()
```

<a id="sym-369776"></a>

## UNiagaraComponent::OnRegister

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2021 · function

```
void UNiagaraComponent::OnRegister()
```

AST · строки 2021–2082

```
2023 Если (IsActive() && SystemInstanceController.IsValid() == false)
2027   Вызывает SetActiveFlag(false)
2030 Если (bAutoManageAttachment && !IsActive())
2033   Если (GetAttachParent())
2036     Если (!AutoAttachParent.IsValid())
2038       Записывает в AutoAttachParent значение GetAttachParent()
2041     Если (AutoAttachSocketName == NAME_None)
2043       Записывает в AutoAttachSocketName значение GetAttachSocketName()
2047     Если (GetAttachParent()->GetAttachChildren().Contains(this))
2050       Если (!bAutoActivate || (AutoAttachLocationRule != EAttachmentRule::KeepRelative && AutoAttachRotationRule != EAttachmentRule::KeepRelative && AutoAttachScaleRule != EAttachmentRule::KeepRelative) || (AutoAttachSocketName != GetAttachSocketName()) || (AutoAttachParent != GetAttachParent()))
2052         Вызывает DetachFromComponent(FDetachmentTransformRules(EDetachmentRule::KeepRelative, /*bCallModify=*/ false))
2055     Иначе
2057       Вызывает SetupAttachment(nullptr, NAME_None)
2061   Записывает в SavedAutoAttachRelativeLocation значение GetRelativeLocation()
2062   Записывает в SavedAutoAttachRelativeRotation значение GetRelativeRotation()
2063   Записывает в SavedAutoAttachRelativeScale3D значение GetRelativeScale3D()
2066 Ветка препроцессора — #if WITH_EDITOR
2067   Если (Asset && !AssetExposedParametersChangedHandle.IsValid())
2069     Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
2074 Вызывает Super::OnRegister()
2077 Если (CachedLevelCollection == nullptr && GetOwner() == nullptr && IsValid(GetAttachParent()))
2079   Объявляет — const ULevel* const AttachParentLevel = GetAttachParent()->GetComponentLevel();
2080   Записывает в CachedLevelCollection значение AttachParentLevel ? AttachParentLevel->GetCachedLevelCollection() : nullptr
```

<a id="sym-369777"></a>

## UNiagaraComponent::IsReadyForOwnerToAutoDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2084 · function

```
bool UNiagaraComponent::IsReadyForOwnerToAutoDestroy() const
```

AST · строки 2084–2087

```
2086 Возвращает !IsActive()
```

<a id="sym-369778"></a>

## UNiagaraComponent::OnComponentDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2089 · function

```
void UNiagaraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 2089–2125

```
2094 Если (PoolingMethod != ENCPoolMethod::None)
2096   Если (UWorld* World = GetWorld())
2098     Если (FNiagaraUtilities::LogVerboseWarnings())
2100       Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponent::OnComponentDestroyed: Component (%p - %ls) Asset (%ls) is still pooled (%d) while destroying!", this, *GetFullNameSafe(this), *GetFullNameSafe(Asset), int(PoolingMethod))
2102     Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
2104       Если (UNiagaraComponentPool* ComponentPool = WorldManager->GetComponentPool())
2106         Вызывает ComponentPool->PooledComponentDestroyed(this)
2110   Иначе
2112     Если (FNiagaraUtilities::LogVerboseWarnings())
2114       Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponent::OnComponentDestroyed: Component (%p - %ls) Asset (%ls) is still pooled (%d) while destroying and world it nullptr!", this, *GetFullNameSafe(this), *GetFullNameSafe(Asset), int(PoolingMethod))
2119   Записывает в PoolingMethod значение ENCPoolMethod::None
2122 Вызывает UnregisterWithScalabilityManager()
2124 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-369779"></a>

## UNiagaraComponent::OnComponentCreated

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2127 · function

```
void UNiagaraComponent::OnComponentCreated()
```

AST · строки 2127–2141

```
2129 Вызывает Super::OnComponentCreated()
2130 Ветка препроцессора — #if WITH_EDITOR
2135   Если (Asset != nullptr && AssetExposedParametersChangedHandle.IsValid() == false)
2137     Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
```

<a id="sym-369780"></a>

## UNiagaraComponent::PostApplyToComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2148 · function

```
void UNiagaraComponent::PostApplyToComponent()
```

AST · строки 2148–2173

```
2150 Вызывает Super::PostApplyToComponent()
2152 Ветка препроцессора — #if WITH_EDITOR
2153   Объявляет — const bool bNeedsReactivate = IsRegistered() && IsActive() && NiagaraComponentPrivate::bAllowReactivateInPostApplyToComponent;
2157   Вызывает DestroyInstanceNotComponent()
2161   Если (Asset != nullptr)
2163     Вызывает CopyParametersFromAsset(false)
2165   Вызывает ApplyOverridesToParameterStore()
2166   Вызывает FixDataInterfaceOuters()
2168   Если (bNeedsReactivate)
2170     Вызывает Activate()
```

<a id="sym-369781"></a>

## UNiagaraComponent::OnUnregister

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2175 · function

```
void UNiagaraComponent::OnUnregister()
```

AST · строки 2175–2198

```
2177 Вызывает Super::OnUnregister()
2179 Вызывает SetActiveFlag(false)
2181 Вызывает UnregisterWithScalabilityManager()
2183 Если (SystemInstanceController)
2187   Вызывает SystemInstanceController->Deactivate(true)
2189   Если (PoolingMethod == ENCPoolMethod::None)
2191     Вызывает SystemInstanceController->Release()
2192     Записывает в SystemInstanceController значение nullptr
2193     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2194       Вызывает OnSystemInstanceChangedDelegate.Broadcast()
```

<a id="sym-369782"></a>

## UNiagaraComponent::ApplyWorldOffset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2200 · function

```
void UNiagaraComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 2200–2210

```
2202 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
2205 Если (IsActive())
2208   Вызывает Activate(true)
```

<a id="sym-369783"></a>

## UNiagaraComponent::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2213 · function

```
void UNiagaraComponent::BeginDestroy()
```

AST · строки 2213–2252

```
2217 Если (PoolingMethod != ENCPoolMethod::None)
2219   Если (UWorld* World = GetWorld())
2221     Если (FNiagaraUtilities::LogVerboseWarnings())
2223       Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponent::BeginDestroy: Component (%p - %ls) Asset (%ls) is still pooled (%d) while destroying!", this, *GetFullNameSafe(this), *GetFullNameSafe(Asset), int(PoolingMethod))
2226     Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
2228       Если (UNiagaraComponentPool* ComponentPool = WorldManager->GetComponentPool())
2230         Вызывает ComponentPool->PooledComponentDestroyed(this)
2234   Иначе
2236     Если (FNiagaraUtilities::LogVerboseWarnings())
2238       Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponent::BeginDestroy: Component (%p - %ls) Asset (%ls) is still pooled (%d) while destroying and world is nullptr!", this, *GetFullNameSafe(this), *GetFullNameSafe(Asset), int(PoolingMethod))
2243   Записывает в PoolingMethod значение ENCPoolMethod::None
2247 Вызывает UnregisterWithScalabilityManager()
2249 Вызывает DestroyInstance()
2251 Вызывает Super::BeginDestroy()
```

<a id="sym-369784"></a>

## UNiagaraComponent::GetResourceSizeEx

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2254 · function

```
void UNiagaraComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 2254–2261

```
2256 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
2257 Если (SystemInstanceController)
2259   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SystemInstanceController->GetTotalBytesUsed())
```

<a id="sym-369785"></a>

## UNiagaraComponent::FindEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2263 · function

```
const UNiagaraComponent::FEmitterOverrideInfo * UNiagaraComponent::FindEmitterOverrideInfo(FName EmitterName) const
```

AST · строки 2263–2273

```
2265 Перебор — for (const FEmitterOverrideInfo& Info : EmitterOverrideInfos)
2267   Если (Info.EmitterName == EmitterName)
2269     Возвращает &Info
2272 Возвращает nullptr
```

<a id="sym-369786"></a>

## UNiagaraComponent::FindEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2275 · function

```
UNiagaraComponent::FEmitterOverrideInfo * UNiagaraComponent::FindEmitterOverrideInfo(FName EmitterName)
```

AST · строки 2275–2285

```
2277 Перебор — for (FEmitterOverrideInfo& Info : EmitterOverrideInfos)
2279   Если (Info.EmitterName == EmitterName)
2281     Возвращает &Info
2284 Возвращает nullptr
```

<a id="sym-369787"></a>

## UNiagaraComponent::FindOrAddEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2287 · function

```
UNiagaraComponent::FEmitterOverrideInfo & UNiagaraComponent::FindOrAddEmitterOverrideInfo(FName EmitterName)
```

Границы Ctags · строки 2287–2297

```
2289 Перебор — for (FEmitterOverrideInfo& Info : EmitterOverrideInfos)
2291   Если (Info.EmitterName == EmitterName)
2293     Возвращает Info
2296 Возвращает EmitterOverrideInfos.Emplace_GetRef(EmitterName)
```

<a id="sym-369788"></a>

## UNiagaraComponent::CreateCullProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2299 · function

```
void UNiagaraComponent::CreateCullProxy(bool bForce)
```

AST · строки 2299–2314

```
2301 Если (Asset->GetCullProxyMode() != ENiagaraCullProxyMode::None && CullProxy == nullptr)
2303   Объявляет — FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(GetWorld());
2304   Вызывает check(WorldMan)
2306   Если ( UNiagaraCullProxyComponent* SystemCullProxy = WorldMan->GetCullProxy(this) )
2308     Если (SystemCullProxy->RegisterCulledComponent(this, bForce))
2310       Записывает в CullProxy значение SystemCullProxy
```

<a id="sym-369789"></a>

## UNiagaraComponent::DestroyCullProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2316 · function

```
void UNiagaraComponent::DestroyCullProxy()
```

AST · строки 2316–2324

```
2319 Если (CullProxy)
2321   Вызывает CullProxy->UnregisterCulledComponent(this)
2322   Записывает в CullProxy значение nullptr
```

<a id="sym-369790"></a>

## UNiagaraComponent::GetPerfStatsContext

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2326 · function

```
FParticlePerfStatsContext UNiagaraComponent::GetPerfStatsContext()
```

AST · строки 2326–2329

```
2328 Возвращает FParticlePerfStatsContext(GetWorld(), Asset, this)
```

<a id="sym-369791"></a>

## UNiagaraComponent::GetSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2331 · function

```
TSharedPtr<FNiagaraSystemSimulation,ESPMode::ThreadSafe> UNiagaraComponent::GetSystemSimulation()
```

AST · строки 2331–2339

```
2333 Если (SystemInstanceController)
2335   Возвращает SystemInstanceController->GetSystemSimulation_Unsafe()
2338 Возвращает nullptr
```

<a id="sym-369792"></a>

## UNiagaraComponent::OnEndOfFrameUpdateDuringTick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2341 · function

```
void UNiagaraComponent::OnEndOfFrameUpdateDuringTick()
```

AST · строки 2341–2348

```
2343 Вызывает Super::OnEndOfFrameUpdateDuringTick()
2344 Если (SystemInstanceController)
2346   Вызывает SystemInstanceController->WaitForConcurrentTickAndFinalize()
```

<a id="sym-369793"></a>

## UNiagaraComponent::CreateRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2350 · function

```
void UNiagaraComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 2350–2357

```
2352 Вызывает Super::CreateRenderState_Concurrent(Context)
2356 Вызывает FRegisterComponentContext::SendRenderDynamicData(Context, this)
```

<a id="sym-369794"></a>

## UNiagaraComponent::DestroyRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2359 · function

```
void UNiagaraComponent::DestroyRenderState_Concurrent()
```

AST · строки 2359–2367

```
2361 Если (SceneProxy)
2363   Вызывает static_cast<FNiagaraSceneProxy*>(SceneProxy)->DestroyRenderState_Concurrent()
2366 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-369795"></a>

## UNiagaraComponent::SendRenderDynamicData_Concurrent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2369 · function

```
void UNiagaraComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 2369–2424

```
2371 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2372 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Effects)
2373 Вызывает CSV_SCOPED_TIMING_STAT(Particles, CoreSystems_NiagaraSendRenderDynamicData)
2374 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraComponentSendRenderData)
2375 Вызывает PARTICLE_PERF_STAT_CYCLES_GT(FParticlePerfStatsContext(GetWorld(), GetAsset(), this), EndOfFrame)
2377 Вызывает Super::SendRenderDynamicData_Concurrent()
2379 Если (FNiagaraSceneProxy* NiagaraProxy = static_cast<FNiagaraSceneProxy*>(SceneProxy))
2381   Если (FNiagaraSystemRenderData* RenderData = NiagaraProxy->GetSystemRenderData())
2383     Объявляет — FNiagaraSceneProxy::FDynamicData NewProxyDynamicData;
2384     Записывает в NewProxyDynamicData.LWCRenderTile значение SystemInstanceController->GetSystemInstance_Unsafe()->GetLWCTile()
2385     Записывает в NewProxyDynamicData.LODDistanceOverride значение GetPreviewLODDistance()
2386     Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
2387       Записывает в NewProxyDynamicData.PerfStatsContext значение GetPerfStatsContext()
2390     Объявляет — FNiagaraSystemRenderData::FSetDynamicDataCommandList SetDataCommands;
2392     Если (bIsCulledByScalability && CullProxy)
2395       Записывает в NewProxyDynamicData.bUseCullProxy значение true
2398       Объявляет — FNiagaraSystemInstanceControllerPtr CullProxyController = CullProxy->GetSystemInstanceController();
2399       Если ( ensureMsgf(CullProxyController.IsValid(), TEXT("CullProxy is missing the system instance controller for System '%s' Component '%s'"), *GetNameSafe(Asset), *GetFullNameSafe(this)) )
2401         Вызывает CullProxyController->GetSystemInstance_Unsafe()->SetWorldTransform(SystemInstanceController->GetSystemInstance_Unsafe()->GetWorldTransform())
2402         Вызывает CullProxyController->GenerateSetDynamicDataCommands(SetDataCommands, *RenderData, *NiagaraProxy)
2403         Вызывает CullProxyController->GetSystemInstance_Unsafe()->SetWorldTransform(FTransform::Identity)
2406     Иначе
2408       Вызывает SystemInstanceController->GenerateSetDynamicDataCommands(SetDataCommands, *RenderData, *NiagaraProxy)
2411     Вызывает ENQUEUE_RENDER_COMMAND(NiagaraSetDynamicData)(UE::RenderCommandPipe::NiagaraDynamicData, [NiagaraProxy, CommandsRT = MoveTemp(SetDataCommands), NewProxyDynamicData] { SCOPE_CYCLE_COUNTER(STAT_NiagaraSetDynamicData); PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_RT(NewProxyDynamicData.PerfStatsContext, RenderUpdate, 1); FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread(CommandsRT); NiagaraProxy->SetProxyDynamicData(NewProxyDynamicData); } )
```

<a id="sym-369796"></a>

## UNiagaraComponent::SendRenderDynamicData_Concurrent::__anon228e0f080802

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2413 · function

```
UNiagaraComponent::SendRenderDynamicData_Concurrent::__anon228e0f080802
```

Лямбда AST · строки 2413–2420

```
2412 Захват лямбды — [NiagaraProxy, CommandsRT = MoveTemp(SetDataCommands), NewProxyDynamicData]
2414 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraSetDynamicData)
2415 Вызывает PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_RT(NewProxyDynamicData.PerfStatsContext, RenderUpdate, 1)
2417 Вызывает FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread(CommandsRT)
2419 Вызывает NiagaraProxy->SetProxyDynamicData(NewProxyDynamicData)
```

<a id="sym-369797"></a>

## UNiagaraComponent::GetNumMaterials

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2426 · function

```
int32 UNiagaraComponent::GetNumMaterials() const
```

AST · строки 2426–2431

```
2430 Возвращает 0
```

<a id="sym-369798"></a>

## UNiagaraComponent::CalcBounds

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2433 · function

```
FBoxSphereBounds UNiagaraComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 2433–2481

```
2435 Объявляет — FScopeCycleCounter SystemStatCounter(Asset ? Asset->GetStatID(true, false) : TStatId());
2439 Объявляет — const USceneComponent* UseAutoParent = (bAutoManageAttachment && GetAttachParent() == nullptr) ? AutoAttachParent.Get() : nullptr;
2440 Если (UseAutoParent && !IsActive())
2443   Возвращает UseAutoParent->Bounds
2446 Если (bIsCulledByScalability && CullProxy)
2448   Вызывает check(CullProxy->GetComponentLocation() == FVector::ZeroVector)
2449   Возвращает CullProxy->CalcBounds(LocalToWorld)
2452 Объявляет — FBoxSphereBounds SystemBounds;
2453 Если (CurrLocalBounds.IsValid)
2455   Вызывает ensureMsgf(!CurrLocalBounds.Min.ContainsNaN() && !CurrLocalBounds.Max.ContainsNaN(), TEXT("CurrLocalBounds contains NaN for System(%s)"), *GetNameSafe(Asset))
2457   Записывает в SystemBounds значение CurrLocalBounds
2458   Обновляет SystemBounds.BoxExtent операцией *= с BoundsScale
2459   Обновляет SystemBounds.SphereRadius операцией *= с BoundsScale
2461 Иначе
2463   Если (SystemFixedBounds.IsValid)
2465     Вызывает ensureMsgf(!SystemFixedBounds.Min.ContainsNaN() && !SystemFixedBounds.Max.ContainsNaN(), TEXT("SystemFixedBounds contains NaN for System(%s)"), *GetNameSafe(Asset))
2466     Записывает в SystemBounds значение FBoxSphereBounds(SystemFixedBounds)
2468   Иначе
2468     Если ( Asset && Asset->bFixedBounds )
2470       Объявляет — const FBox AssetFixedBounds = Asset->GetFixedBounds();
2471       Вызывает ensureMsgf(!AssetFixedBounds.Min.ContainsNaN() && !AssetFixedBounds.Max.ContainsNaN(), TEXT("AssetFixedBounds contains NaN for System(%s)"), *GetNameSafe(Asset))
2472       Записывает в SystemBounds значение FBoxSphereBounds(AssetFixedBounds)
2474     Иначе
2476       Записывает в SystemBounds значение FBoxSphereBounds(FVector::ZeroVector, FVector(1.0f), 1.0f)
2480 Возвращает SystemBounds.TransformBy(LocalToWorld)
```

<a id="sym-369799"></a>

## UNiagaraComponent::CreateSceneProxy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2483 · function

```
FPrimitiveSceneProxy * UNiagaraComponent::CreateSceneProxy()
```

AST · строки 2483–2529

```
2485 Вызывает LLM_SCOPE(ELLMTag::Niagara)
2486 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraCreateSceneProxy)
2487 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraOverview_GT)
2489 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
2490   Если (Asset != nullptr)
2493     Объявляет — const FNiagaraReadinessSettings& ReadinessSettings = GetReadinessSettings();
2494     Если (ReadinessSettings.PSOPrecacheSettings.PrecachingTime == ENiagaraPSOPrecachingTime::OnRenderStateCreation && !IsPSOPrecaching())
2497       Объявляет — TWeakObjectPtr<UNiagaraComponent> WeakThis(this);
2498       Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (WeakThis.IsValid()) { WeakThis->PrecachePSOs(); } })
2507     Если (IsPSOPrecaching() && SystemInstanceController.IsValid())
2510       Объявляет — EPSOPrecachePriority PSOPrecachePriority = ReadinessSettings.PSOPrecacheSettings.GetPriorityBoost();
2511       Если (CheckPSOPrecachingAndBoostPriority(PSOPrecachePriority) && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
2513         Вызывает UE_LOGF(LogNiagara, Verbose, "Skipping CreateSceneProxy for UNiagaraComponent %ls (UNiagaraSystem PSOs are still compiling)", *GetFullName())
2514         Возвращает nullptr
2520 Если (Asset == nullptr || !SystemInstanceController.IsValid() || !IsActive() || GetExecutionState() >= ENiagaraExecutionState::Complete)
2523   Возвращает nullptr
2527 Объявляет — FNiagaraSceneProxy* Proxy = new FNiagaraSceneProxy(FNiagaraSceneProxyDesc(*this));
2528 Возвращает Proxy
```

<a id="sym-369800"></a>

## UNiagaraComponent::CreateSceneProxy::__anon228e0f080902

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2499 · function

```
UNiagaraComponent::CreateSceneProxy::__anon228e0f080902()
```

Лямбда AST · строки 2499–2504

```
2498 Захват лямбды — [WeakThis]
2500 Если (WeakThis.IsValid())
2502   Вызывает WeakThis->PrecachePSOs()
```

<a id="sym-369801"></a>

## UNiagaraComponent::CollectPSOPrecacheData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2531 · function

```
void UNiagaraComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 2531–2545

```
2533 Если (SystemInstanceController.IsValid())
2535   Вызывает SystemInstanceController->CollectPSOPrecacheData(BasePrecachePSOParams, OutParams)
2537   Если (bRenderCustomDepth)
2539     Перебор — for (FMaterialInterfacePSOPrecacheParams& PrecacheParams : OutParams)
2541       Записывает в PrecacheParams.PSOPrecacheParams.bRenderCustomDepth значение bRenderCustomDepth
```

<a id="sym-369802"></a>

## UNiagaraComponent::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2547 · function

```
void UNiagaraComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 2547–2557

```
2549 Если (CullProxy)
2551   Вызывает CullProxy->GetUsedMaterials(OutMaterials, bGetDebugMaterials)
2553 Иначе
2553   Если (SystemInstanceController.IsValid())
2555     Вызывает SystemInstanceController->GetUsedMaterials(OutMaterials)
```

<a id="sym-369803"></a>

## UNiagaraComponent::GetStreamingRenderAssetInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2559 · function

```
void UNiagaraComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 2559–2598

```
2561 Если (SystemInstanceController.IsValid())
2563   Объявляет — FNiagaraMaterialAndScaleArray MaterialAndScales;
2564   Вызывает SystemInstanceController->GetMaterialStreamingInfo(MaterialAndScales)
2566   Вызывает LevelContext.BindBuildData(nullptr)
2569   Объявляет — FBoxSphereBounds StreamingBounds = Bounds;
2570   Если (Asset)
2572     Объявляет — const FBox InitialStreamingBounds = Asset->GetInitialStreamingBounds();
2573     Если (InitialStreamingBounds.IsValid)
2575       Объявляет — const FTransform& LocalToWorld = GetComponentTransform();
2576       Записывает в StreamingBounds значение StreamingBounds + InitialStreamingBounds.TransformBy(LocalToWorld)
2580   Если (MaterialAndScales.Num() > 0)
2582     Объявляет — static const FMeshUVChannelInfo UVChannelData(1.f);
2584     Объявляет — FPrimitiveMaterialInfo MaterialData;
2585     Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
2586     Записывает в MaterialData.UVChannelData значение &UVChannelData
2588     Перебор — for (const FNiagaraMaterialAndScale& MaterialAndScale : MaterialAndScales)
2590       Вызывает check(MaterialAndScale.Material != nullptr)
2591       Записывает в MaterialData.Material значение MaterialAndScale.Material
2592       Вызывает LevelContext.ProcessMaterial(StreamingBounds, MaterialData, StreamingBounds.SphereRadius * MaterialAndScale.Scale, OutStreamingRenderAssets, bIsValidTextureStreamingBuiltData)
2596   Вызывает SystemInstanceController->GetStreamingMeshInfo(StreamingBounds, LevelContext, OutStreamingRenderAssets)
```

<a id="sym-369804"></a>

## UNiagaraComponent::ResolveOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2600 · function

```
bool UNiagaraComponent::ResolveOwnerAllowsScalability(bool bRegister)
```

AST · строки 2600–2630

```
2602 Записывает в bOwnerAllowsScalabiltiy значение true
2604 Если (NiagaraComponentPrivate::GCanPreventScalabilityCullingOnPlayerFX && Asset && Asset->AllowScalabilityForLocalPlayerFX() == false)
2606   Записывает в bOwnerAllowsScalabiltiy значение IsLocalPlayerEffect() == false
2610 Если (bRegister)
2612   Если (bOwnerAllowsScalabiltiy)
2614     Если ( IsActive() )
2616       Вызывает RegisterWithScalabilityManager()
2619   Иначе
2621     Если (bIsCulledByScalability)
2623       Вызывает ActivateInternal(false, true)
2626     Вызывает UnregisterWithScalabilityManager()
2629 Возвращает bOwnerAllowsScalabiltiy
```

<a id="sym-369805"></a>

## UNiagaraComponent::OnAttachmentChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2632 · function

```
void UNiagaraComponent::OnAttachmentChanged()
```

AST · строки 2632–2642

```
2640 Вызывает ResolveOwnerAllowsScalability()
2641 Вызывает Super::OnAttachmentChanged()
```

<a id="sym-369806"></a>

## UNiagaraComponent::OnChildAttached

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2644 · function

```
void UNiagaraComponent::OnChildAttached(USceneComponent * ChildComponent)
```

Передаёт управление Super::OnChildAttached с аргументами ChildComponent. Сам вызов записан как отдельная инструкция.

AST · строки 2644–2648

```
2646 Вызывает Super::OnChildAttached(ChildComponent)
```

<a id="sym-369807"></a>

## UNiagaraComponent::OnChildDetached

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2650 · function

```
void UNiagaraComponent::OnChildDetached(USceneComponent * ChildComponent)
```

Передаёт управление Super::OnChildDetached с аргументами ChildComponent. Сам вызов записан как отдельная инструкция.

AST · строки 2650–2654

```
2652 Вызывает Super::OnChildDetached(ChildComponent)
```

<a id="sym-369808"></a>

## UNiagaraComponent::IsVisible

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2656 · function

```
bool UNiagaraComponent::IsVisible() const
```

AST · строки 2656–2672

```
2660 Если (PoolingMethod != ENCPoolMethod::None)
2662   Если (USceneComponent* OwnerComponent = GetAttachParent())
2664     Если (OwnerComponent->CachedLevelCollection && !OwnerComponent->CachedLevelCollection->IsVisible())
2666       Возвращает false
2671 Возвращает Super::IsVisible()
```

<a id="sym-369809"></a>

## UNiagaraComponent::SetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2674 · function

```
void UNiagaraComponent::SetTickBehavior(ENiagaraTickBehavior NewTickBehavior)
```

AST · строки 2674–2681

```
2676 Записывает в TickBehavior значение NewTickBehavior
2677 Если (SystemInstanceController.IsValid())
2679   Вызывает SystemInstanceController->SetTickBehavior(TickBehavior)
```

<a id="sym-369810"></a>

## UNiagaraComponent::SetRandomSeedOffset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2683 · function

```
void UNiagaraComponent::SetRandomSeedOffset(int32 NewRandomSeedOffset)
```

AST · строки 2683–2690

```
2685 Записывает в RandomSeedOffset значение NewRandomSeedOffset
2686 Если (SystemInstanceController.IsValid())
2688   Вызывает SystemInstanceController->SetRandomSeedOffset(RandomSeedOffset)
```

<a id="sym-369811"></a>

## UNiagaraComponent::SetVariableLinearColor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2692 · function

```
void UNiagaraComponent::SetVariableLinearColor(FName InVariableName,const FLinearColor & InValue)
```

AST · строки 2692–2706

```
2694 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetColorDef(), InVariableName);
2695 Если (SystemInstanceController.IsValid())
2697   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, InValue)
2699 Иначе
2701   Вызывает OverrideParameters.SetParameterValue(InValue, VariableDesc, true)
2703 Ветка препроцессора — #if WITH_EDITOR
2704   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&InValue, sizeof(FLinearColor)))
```

<a id="sym-369812"></a>

## UNiagaraComponent::SetNiagaraVariableLinearColor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2708 · function

```
void UNiagaraComponent::SetNiagaraVariableLinearColor(const FString & InVariableName,const FLinearColor & InValue)
```

AST · строки 2708–2711

```
2710 Вызывает SetVariableLinearColor(FName(*InVariableName), InValue)
```

<a id="sym-369813"></a>

## UNiagaraComponent::SetVariableQuat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2713 · function

```
void UNiagaraComponent::SetVariableQuat(FName InVariableName,const FQuat & InValue)
```

AST · строки 2713–2728

```
2715 Объявляет — FQuat4f AsFloat = (FQuat4f)InValue;
2716 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetQuatDef(), InVariableName);
2717 Если (SystemInstanceController.IsValid())
2719   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, AsFloat)
2721 Иначе
2723   Вызывает OverrideParameters.SetParameterValue(AsFloat, VariableDesc, true)
2725 Ветка препроцессора — #if WITH_EDITOR
2726   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&AsFloat, sizeof(FQuat4f)))
```

<a id="sym-369814"></a>

## UNiagaraComponent::SetNiagaraVariableQuat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2730 · function

```
void UNiagaraComponent::SetNiagaraVariableQuat(const FString & InVariableName,const FQuat & InValue)
```

AST · строки 2730–2733

```
2732 Вызывает SetVariableQuat(FName(*InVariableName), InValue)
```

<a id="sym-369815"></a>

## UNiagaraComponent::SetNiagaraVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2735 · function

```
void UNiagaraComponent::SetNiagaraVariableMatrix(const FString & InVariableName,const FMatrix & InValue)
```

AST · строки 2735–2738

```
2737 Вызывает SetVariableMatrix(FName(*InVariableName), InValue)
```

<a id="sym-369816"></a>

## UNiagaraComponent::SetVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2740 · function

```
void UNiagaraComponent::SetVariableMatrix(FName InVariableName,const FMatrix & InValue)
```

AST · строки 2740–2755

```
2742 Объявляет — FMatrix44f AsFloat = (FMatrix44f)InValue;
2743 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetMatrix4Def(), InVariableName);
2744 Если (SystemInstanceController.IsValid())
2746   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, AsFloat)
2748 Иначе
2750   Вызывает OverrideParameters.SetParameterValue(AsFloat, VariableDesc, true)
2752 Ветка препроцессора — #if WITH_EDITOR
2753   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&AsFloat, sizeof(FMatrix44f)))
```

<a id="sym-369817"></a>

## UNiagaraComponent::SetVariableVec4

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2757 · function

```
void UNiagaraComponent::SetVariableVec4(FName InVariableName,const FVector4 & InValue)
```

AST · строки 2757–2772

```
2759 Объявляет — FVector4f AsFloat = (FVector4f)InValue;
2760 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec4Def(), InVariableName);
2761 Если (SystemInstanceController.IsValid())
2763   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, AsFloat)
2765 Иначе
2767   Вызывает OverrideParameters.SetParameterValue(AsFloat, VariableDesc, true)
2769 Ветка препроцессора — #if WITH_EDITOR
2770   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&AsFloat, sizeof(FVector4f)))
```

<a id="sym-369818"></a>

## UNiagaraComponent::SetNiagaraVariableVec4

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2774 · function

```
void UNiagaraComponent::SetNiagaraVariableVec4(const FString & InVariableName,const FVector4 & InValue)
```

AST · строки 2774–2777

```
2776 Вызывает SetVariableVec4(FName(*InVariableName), InValue)
```

<a id="sym-369819"></a>

## UNiagaraComponent::SetVariableVec3

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2779 · function

```
void UNiagaraComponent::SetVariableVec3(FName InVariableName,FVector InValue)
```

AST · строки 2779–2807

```
2782 Если (OverrideParameters.GetPositionParameterValue(InVariableName))
2784   Вызывает SetVariablePosition(InVariableName, InValue)
2785   Завершает вызов без значения
2788 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2789   Если (!FitsIntoFloat(InValue))
2791     Вызывает UE_LOGF(LogNiagara, Warning, "Setting variable %ls on asset %ls with value (%f, %f, %f), which does not fit into a FVector3f without losing precision! Consider using a position type instead if the input is a location.", *InVariableName.ToString(), *GetPathName(), InValue.X, InValue.Y, InValue.Z)
2794 Объявляет — FVector3f AsFloat(InValue);
2795 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec3Def(), InVariableName);
2796 Если (SystemInstanceController.IsValid())
2798   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, AsFloat)
2800 Иначе
2802   Вызывает OverrideParameters.SetParameterValue(AsFloat, VariableDesc, true)
2804 Ветка препроцессора — #if WITH_EDITOR
2805   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&AsFloat, sizeof(FVector3f)))
```

<a id="sym-369820"></a>

## UNiagaraComponent::SetNiagaraVariableVec3

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2809 · function

```
void UNiagaraComponent::SetNiagaraVariableVec3(const FString & InVariableName,FVector InValue)
```

AST · строки 2809–2812

```
2811 Вызывает SetVariableVec3(FName(*InVariableName), InValue)
```

<a id="sym-369821"></a>

## UNiagaraComponent::SetVariablePosition

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2814 · function

```
void UNiagaraComponent::SetVariablePosition(FName InVariableName,FVector InValue)
```

AST · строки 2814–2835

```
2817 Если (!OverrideParameters.GetPositionParameterValue(InVariableName))
2819   Вызывает SetVariableVec3(InVariableName, InValue)
2820   Завершает вызов без значения
2823 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetPositionDef(), InVariableName);
2824 Если (SystemInstanceController.IsValid())
2826   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, InValue)
2828 Иначе
2830   Вызывает OverrideParameters.SetPositionParameterValue(InValue, InVariableName, true)
2832 Ветка препроцессора — #if WITH_EDITOR
2833   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&InValue, sizeof(FVector)))
```

<a id="sym-369822"></a>

## UNiagaraComponent::SetNiagaraVariablePosition

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2837 · function

```
void UNiagaraComponent::SetNiagaraVariablePosition(const FString & InVariableName,FVector InValue)
```

AST · строки 2837–2840

```
2839 Вызывает SetVariablePosition(FName(*InVariableName), InValue)
```

<a id="sym-369823"></a>

## UNiagaraComponent::SetVariableVec2

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2842 · function

```
void UNiagaraComponent::SetVariableVec2(FName InVariableName,FVector2D InValue)
```

AST · строки 2842–2857

```
2844 Объявляет — FVector2f AsFloat = (FVector2f)InValue;
2845 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetVec2Def(), InVariableName);
2846 Если (SystemInstanceController.IsValid())
2848   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, AsFloat)
2850 Иначе
2852   Вызывает OverrideParameters.SetParameterValue(AsFloat, VariableDesc, true)
2854 Ветка препроцессора — #if WITH_EDITOR
2855   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&AsFloat, sizeof(FVector2f)))
```

<a id="sym-369824"></a>

## UNiagaraComponent::SetNiagaraVariableVec2

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2859 · function

```
void UNiagaraComponent::SetNiagaraVariableVec2(const FString & InVariableName,FVector2D InValue)
```

AST · строки 2859–2862

```
2861 Вызывает SetVariableVec2(FName(*InVariableName), InValue)
```

<a id="sym-369825"></a>

## UNiagaraComponent::SetVariableFloat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2864 · function

```
void UNiagaraComponent::SetVariableFloat(FName InVariableName,float InValue)
```

AST · строки 2864–2878

```
2866 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetFloatDef(), InVariableName);
2867 Если (SystemInstanceController.IsValid())
2869   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, InValue)
2871 Иначе
2873   Вызывает OverrideParameters.SetParameterValue(InValue, VariableDesc, true)
2875 Ветка препроцессора — #if WITH_EDITOR
2876   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&InValue, sizeof(float)))
```

<a id="sym-369826"></a>

## UNiagaraComponent::SetNiagaraVariableFloat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2880 · function

```
void UNiagaraComponent::SetNiagaraVariableFloat(const FString & InVariableName,float InValue)
```

AST · строки 2880–2883

```
2882 Вызывает SetVariableFloat(FName(*InVariableName), InValue)
```

<a id="sym-369827"></a>

## UNiagaraComponent::SetVariableInt

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2885 · function

```
void UNiagaraComponent::SetVariableInt(FName InVariableName,int32 InValue)
```

AST · строки 2885–2899

```
2887 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetIntDef(), InVariableName);
2888 Если (SystemInstanceController.IsValid())
2890   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, InValue)
2892 Иначе
2894   Вызывает OverrideParameters.SetParameterValue(InValue, VariableDesc, true)
2896 Ветка препроцессора — #if WITH_EDITOR
2897   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&InValue, sizeof(int32)))
```

<a id="sym-369828"></a>

## UNiagaraComponent::SetNiagaraVariableInt

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2901 · function

```
void UNiagaraComponent::SetNiagaraVariableInt(const FString & InVariableName,int32 InValue)
```

AST · строки 2901–2904

```
2903 Вызывает SetVariableInt(FName(*InVariableName), InValue)
```

<a id="sym-369829"></a>

## UNiagaraComponent::SetVariableBool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2906 · function

```
void UNiagaraComponent::SetVariableBool(FName InVariableName,bool InValue)
```

AST · строки 2906–2921

```
2908 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetBoolDef(), InVariableName);
2909 Объявляет — const FNiagaraBool BoolValue(InValue);
2910 Если (SystemInstanceController.IsValid())
2912   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, InValue)
2914 Иначе
2916   Вызывает OverrideParameters.SetParameterValue(BoolValue, VariableDesc, true)
2918 Ветка препроцессора — #if WITH_EDITOR
2919   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(&BoolValue, sizeof(FNiagaraBool)))
```

<a id="sym-369830"></a>

## UNiagaraComponent::SetNiagaraVariableBool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2923 · function

```
void UNiagaraComponent::SetNiagaraVariableBool(const FString & InVariableName,bool InValue)
```

AST · строки 2923–2926

```
2925 Вызывает SetVariableBool(FName(*InVariableName), InValue)
```

<a id="sym-369831"></a>

## UNiagaraComponent::SetVariableActor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2928 · function

```
void UNiagaraComponent::SetVariableActor(FName InVariableName,AActor * InValue)
```

Передаёт управление SetVariableObject с аргументами InVariableName, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 2928–2931

```
2930 Вызывает SetVariableObject(InVariableName, InValue)
```

<a id="sym-369832"></a>

## UNiagaraComponent::SetNiagaraVariableActor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2933 · function

```
void UNiagaraComponent::SetNiagaraVariableActor(const FString & InVariableName,AActor * InValue)
```

AST · строки 2933–2936

```
2935 Вызывает SetVariableObject(FName(*InVariableName), InValue)
```

<a id="sym-369833"></a>

## UNiagaraComponent::SetVariableObject

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2938 · function

```
void UNiagaraComponent::SetVariableObject(FName InVariableName,UObject * InValue)
```

AST · строки 2938–2953

```
2940 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUObjectDef(), InVariableName);
2941 Если (SystemInstanceController.IsValid())
2943   Объявляет — TWeakObjectPtr<UObject> ObjPtr = InValue;
2944   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, ObjPtr)
2946 Иначе
2948   Вызывает OverrideParameters.SetUObject(InValue, VariableDesc)
2950 Ветка препроцессора — #if WITH_EDITOR
2951   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(InValue))
```

<a id="sym-369834"></a>

## UNiagaraComponent::SetNiagaraVariableObject

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2955 · function

```
void UNiagaraComponent::SetNiagaraVariableObject(const FString & InVariableName,UObject * InValue)
```

AST · строки 2955–2958

```
2957 Вызывает SetVariableObject(FName(*InVariableName), InValue)
```

<a id="sym-369835"></a>

## UNiagaraComponent::SetVariableMaterial

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2960 · function

```
void UNiagaraComponent::SetVariableMaterial(FName InVariableName,UMaterialInterface * InValue)
```

AST · строки 2960–2978

```
2962 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUMaterialDef(), InVariableName);
2963 Если (SystemInstanceController.IsValid())
2965   Объявляет — TWeakObjectPtr<UMaterialInterface> ObjPtr = InValue;
2966   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, ObjPtr)
2968 Иначе
2970   Вызывает OverrideParameters.SetUObject(InValue, VariableDesc)
2973 Записывает в bRecachePSOs значение true
2975 Ветка препроцессора — #if WITH_EDITOR
2976   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(InValue))
```

<a id="sym-369836"></a>

## UNiagaraComponent::SetVariableStaticMesh

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 2980 · function

```
void UNiagaraComponent::SetVariableStaticMesh(FName InVariableName,UStaticMesh * InValue)
```

AST · строки 2980–2998

```
2982 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUStaticMeshDef(), InVariableName);
2983 Если (SystemInstanceController.IsValid())
2985   Объявляет — TWeakObjectPtr<UStaticMesh> ObjPtr = InValue;
2986   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, ObjPtr)
2988 Иначе
2990   Вызывает OverrideParameters.SetUObject(InValue, VariableDesc)
2993 Записывает в bRecachePSOs значение true
2995 Ветка препроцессора — #if WITH_EDITOR
2996   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(InValue))
```

<a id="sym-369837"></a>

## UNiagaraComponent::SetVariableTexture

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3000 · function

```
void UNiagaraComponent::SetVariableTexture(FName InVariableName,UTexture * Texture)
```

AST · строки 3000–3015

```
3002 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUTextureDef(), InVariableName);
3003 Если (SystemInstanceController.IsValid())
3005   Объявляет — TWeakObjectPtr<UTexture> ObjPtr = Texture;
3006   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, ObjPtr)
3008 Иначе
3010   Вызывает OverrideParameters.SetUObject(Texture, VariableDesc)
3012 Ветка препроцессора — #if WITH_EDITOR
3013   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(Texture))
```

<a id="sym-369838"></a>

## UNiagaraComponent::SetVariableTextureRenderTarget

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3017 · function

```
void UNiagaraComponent::SetVariableTextureRenderTarget(FName InVariableName,UTextureRenderTarget * TextureRenderTarget)
```

AST · строки 3017–3032

```
3019 Объявляет — const FNiagaraVariable VariableDesc(FNiagaraTypeDefinition::GetUTextureRenderTargetDef(), InVariableName);
3020 Если (SystemInstanceController.IsValid())
3022   Объявляет — TWeakObjectPtr<UTextureRenderTarget> ObjPtr = TextureRenderTarget;
3023   Вызывает SystemInstanceController->SetVariable_Deferred(InVariableName, ObjPtr)
3025 Иначе
3027   Вызывает OverrideParameters.SetUObject(TextureRenderTarget, VariableDesc)
3029 Ветка препроцессора — #if WITH_EDITOR
3030   Вызывает SetParameterOverride(VariableDesc, FNiagaraVariant(TextureRenderTarget))
```

<a id="sym-369839"></a>

## UNiagaraComponent::SetVariable_InternalUseOnly

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3034 · function

```
void UNiagaraComponent::SetVariable_InternalUseOnly(const FNiagaraVariableBase & Variable,const FNiagaraVariant & Variant)
```

AST · строки 3034–3052

```
3036 Если (!Variant.IsValid())
3038   Завершает вызов без значения
3041 Если (SystemInstanceController.IsValid())
3043   Вызывает SystemInstanceController->SetVariable_InternalUseOnly_Deferred(Variable, Variant)
3045 Иначе
3047   Вызывает OverrideParameters.SetParameter_InternalUseOnly(Variable, Variant, true)
3049 Ветка препроцессора — #if WITH_EDITOR
3050   Вызывает SetParameterOverride(Variable, Variant)
```

<a id="sym-369840"></a>

## UNiagaraComponent::GetVariable_InternalUseOnly

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3054 · function

```
void UNiagaraComponent::GetVariable_InternalUseOnly(const FNiagaraVariableBase & Variable,FNiagaraVariant & Variant) const
```

AST · строки 3054–3058

```
3056 Вызывает Variant.Reset()
3057 Вызывает OverrideParameters.GetParameter_InternalUseOnly(Variable, Variant)
```

<a id="sym-369841"></a>

## UNiagaraComponent::GetVariableBool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3060 · function

```
bool UNiagaraComponent::GetVariableBool(FName InVariableName,bool & bIsValid) const
```

AST · строки 3060–3066

```
3062 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetBoolDef(), InVariableName);
3063 Объявляет — TOptional<FNiagaraBool> Value = OverrideParameters.GetParameterOptionalValue<FNiagaraBool>(Variable);
3064 Записывает в bIsValid значение Value.IsSet()
3065 Возвращает Value.Get(FNiagaraBool::False).GetValue()
```

<a id="sym-369842"></a>

## UNiagaraComponent::GetVariableInt

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3068 · function

```
int32 UNiagaraComponent::GetVariableInt(FName InVariableName,bool & bIsValid) const
```

AST · строки 3068–3074

```
3070 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetIntDef(), InVariableName);
3071 Объявляет — TOptional<int32> Value = OverrideParameters.GetParameterOptionalValue<int32>(Variable);
3072 Записывает в bIsValid значение Value.IsSet()
3073 Возвращает Value.Get(0)
```

<a id="sym-369843"></a>

## UNiagaraComponent::GetVariableFloat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3076 · function

```
float UNiagaraComponent::GetVariableFloat(FName InVariableName,bool & bIsValid) const
```

AST · строки 3076–3082

```
3078 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetFloatDef(), InVariableName);
3079 Объявляет — TOptional<float> Value = OverrideParameters.GetParameterOptionalValue<float>(Variable);
3080 Записывает в bIsValid значение Value.IsSet()
3081 Возвращает Value.Get(0.0f)
```

<a id="sym-369844"></a>

## UNiagaraComponent::GetVariableVec2

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3084 · function

```
FVector2D UNiagaraComponent::GetVariableVec2(FName InVariableName,bool & bIsValid) const
```

AST · строки 3084–3090

```
3086 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetVec2Def(), InVariableName);
3087 Объявляет — TOptional<FVector2f> Value = OverrideParameters.GetParameterOptionalValue<FVector2f>(Variable);
3088 Записывает в bIsValid значение Value.IsSet()
3089 Возвращает FVector2D(Value.Get(FVector2f::ZeroVector))
```

<a id="sym-369845"></a>

## UNiagaraComponent::GetVariableVec3

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3092 · function

```
FVector UNiagaraComponent::GetVariableVec3(FName InVariableName,bool & bIsValid) const
```

AST · строки 3092–3098

```
3094 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetVec3Def(), InVariableName);
3095 Объявляет — TOptional<FVector3f> Value = OverrideParameters.GetParameterOptionalValue<FVector3f>(Variable);
3096 Записывает в bIsValid значение Value.IsSet()
3097 Возвращает FVector(Value.Get(FVector3f::ZeroVector))
```

<a id="sym-369846"></a>

## UNiagaraComponent::GetVariableVec4

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3100 · function

```
FVector4 UNiagaraComponent::GetVariableVec4(FName InVariableName,bool & bIsValid) const
```

AST · строки 3100–3106

```
3102 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetVec4Def(), InVariableName);
3103 Объявляет — TOptional<FVector4f> Value = OverrideParameters.GetParameterOptionalValue<FVector4f>(Variable);
3104 Записывает в bIsValid значение Value.IsSet()
3105 Возвращает FVector4(Value.Get(FVector4f::Zero()))
```

<a id="sym-369847"></a>

## UNiagaraComponent::GetVariablePosition

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3108 · function

```
FVector UNiagaraComponent::GetVariablePosition(FName InVariableName,bool & bIsValid) const
```

AST · строки 3108–3113

```
3110 Объявляет — const FVector* Position = OverrideParameters.GetPositionParameterValue(InVariableName);
3111 Записывает в bIsValid значение Position != nullptr
3112 Возвращает Position ? *Position : FVector::ZeroVector
```

<a id="sym-369848"></a>

## UNiagaraComponent::GetVariableColor

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3115 · function

```
FLinearColor UNiagaraComponent::GetVariableColor(FName InVariableName,bool & bIsValid) const
```

AST · строки 3115–3121

```
3117 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetColorDef(), InVariableName);
3118 Объявляет — TOptional<FLinearColor> Value = OverrideParameters.GetParameterOptionalValue<FLinearColor>(Variable);
3119 Записывает в bIsValid значение Value.IsSet()
3120 Возвращает Value.Get(FLinearColor::White)
```

<a id="sym-369849"></a>

## UNiagaraComponent::GetVariableQuat

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3123 · function

```
FQuat UNiagaraComponent::GetVariableQuat(FName InVariableName,bool & bIsValid) const
```

AST · строки 3123–3129

```
3125 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetQuatDef(), InVariableName);
3126 Объявляет — TOptional<FQuat4f> Value = OverrideParameters.GetParameterOptionalValue<FQuat4f>(Variable);
3127 Записывает в bIsValid значение Value.IsSet()
3128 Возвращает FQuat(Value.Get(FQuat4f::Identity))
```

<a id="sym-369850"></a>

## UNiagaraComponent::GetVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3131 · function

```
FMatrix UNiagaraComponent::GetVariableMatrix(FName InVariableName,bool & bIsValid) const
```

AST · строки 3131–3137

```
3133 Объявляет — const FNiagaraVariableBase Variable(FNiagaraTypeDefinition::GetMatrix4Def(), InVariableName);
3134 Объявляет — TOptional<FMatrix44f> Value = OverrideParameters.GetParameterOptionalValue<FMatrix44f>(Variable);
3135 Записывает в bIsValid значение Value.IsSet()
3136 Возвращает FMatrix(Value.Get(FMatrix44f::Identity))
```

<a id="sym-369851"></a>

## UNiagaraComponent::SetParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3139 · function

```
void UNiagaraComponent::SetParameterCollectionOverride(UNiagaraParameterCollectionInstance * OverrideCollection)
```

AST · строки 3139–3179

```
3141 Если (OverrideCollection == nullptr)
3143   Завершает вызов без значения
3146 Объявляет — UNiagaraParameterCollection* OverrideCollectionParent = OverrideCollection->GetParent();
3147 Объявляет — UNiagaraParameterCollectionInstance* ExistingCollection = nullptr;
3148 Если (SystemInstanceController)
3151   Объявляет — const FNiagaraParameterCollectionResolver ParameterCollectionResolver = SystemInstanceController->CreateParameterCollectionResolver();
3152   Записывает в ExistingCollection значение ParameterCollectionResolver.ResolveInstance(OverrideCollectionParent)
3153   Если (ExistingCollection == OverrideCollection)
3155     Завершает вызов без значения
3160 Объявляет — const int32 ExistingIndex = ParameterCollectionOverrides.IndexOfByPredicate([OverrideCollectionParent](UNiagaraParameterCollectionInstance* Existing) { return Existing && Existing->GetParent() == OverrideCollectionParent; });
3161 Если (ExistingIndex == INDEX_NONE)
3163   Вызывает ParameterCollectionOverrides.Add(OverrideCollection)
3165 Иначе
3167   Записывает в ParameterCollectionOverrides[ExistingIndex] значение OverrideCollection
3172 Вызывает UpdateInstanceSoloMode()
3175 Если (SystemInstanceController)
3177   Вызывает SystemInstanceController->RebindParameterCollection(ExistingCollection, OverrideCollection)
```

<a id="sym-369852"></a>

## UNiagaraComponent::SetParameterCollectionOverride::__anon228e0f080a02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3160 · function

```
UNiagaraComponent::SetParameterCollectionOverride::__anon228e0f080a02(UNiagaraParameterCollectionInstance* Existing)
```

Лямбда AST · строки 3160–3160

```
3160 Захват лямбды — [OverrideCollectionParent]
3160 Возвращает Existing && Existing->GetParent() == OverrideCollectionParent
```

<a id="sym-369853"></a>

## UNiagaraComponent::RemoveParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3181 · function

```
void UNiagaraComponent::RemoveParameterCollectionOverride(UNiagaraParameterCollectionInstance * OverrideCollection)
```

AST · строки 3181–3205

```
3183 Если (OverrideCollection == nullptr)
3185   Завершает вызов без значения
3188 Если (ParameterCollectionOverrides.RemoveSwap(OverrideCollection) == 0)
3190   Завершает вызов без значения
3193 Если (SystemInstanceController)
3195   Объявляет — const FNiagaraParameterCollectionResolver ParameterCollectionResolver = SystemInstanceController->CreateParameterCollectionResolver();
3197   Объявляет — UNiagaraParameterCollection* OverrideCollectionParent = OverrideCollection->GetParent();
3198   Объявляет — UNiagaraParameterCollectionInstance* ReplacementCollection = ParameterCollectionResolver.ResolveInstance(OverrideCollectionParent);
3199   Вызывает SystemInstanceController->RebindParameterCollection(OverrideCollection, ReplacementCollection)
3204 Вызывает UpdateInstanceSoloMode()
```

<a id="sym-369854"></a>

## UNiagaraComponent::ClearParameterCollectionOverrides

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3207 · function

```
void UNiagaraComponent::ClearParameterCollectionOverrides()
```

AST · строки 3207–3213

```
3209 Цикл с условием — while (ParameterCollectionOverrides.Num() > 0)
3211   Вызывает RemoveParameterCollectionOverride(ParameterCollectionOverrides.Last())
```

<a id="sym-369855"></a>

## UNiagaraComponent::GetParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3215 · function

```
UNiagaraParameterCollectionInstance * UNiagaraComponent::GetParameterCollectionOverride(UNiagaraParameterCollection * ParameterCollection) const
```

AST · строки 3215–3225

```
3217 Объявляет — const int32 ExistingIndex = ParameterCollectionOverrides.IndexOfByPredicate( [Parent = ParameterCollection](const UNiagaraParameterCollectionInstance* Instance) { return Instance && Instance->GetParent() == Parent; } );
3224 Возвращает ExistingIndex == INDEX_NONE ? nullptr : ParameterCollectionOverrides[ExistingIndex]
```

<a id="sym-369856"></a>

## UNiagaraComponent::GetParameterCollectionOverride::__anon228e0f080b02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3219 · function

```
UNiagaraComponent::GetParameterCollectionOverride::__anon228e0f080b02(const UNiagaraParameterCollectionInstance* Instance)
```

Лямбда AST · строки 3219–3221

```
3218 Захват лямбды — [Parent = ParameterCollection]
3220 Возвращает Instance && Instance->GetParent() == Parent
```

<a id="sym-369857"></a>

## FixInvalidUserParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3227 · function

```
void FixInvalidUserParameters(FNiagaraUserRedirectionParameterStore & ParameterStore)
```

AST · строки 3227–3309

```
3229 Объявляет — static const FString UserPrefix = FNiagaraConstants::UserNamespace.ToString() + TEXT(".");
3231 Объявляет — TArray<FNiagaraVariable> Parameters;
3232 Вызывает ParameterStore.GetParameters(Parameters)
3233 Объявляет — TArray<FNiagaraVariable> IncorrectlyNamedParameters;
3234 Перебор — for (FNiagaraVariable& Parameter : Parameters)
3236   Если (Parameter.GetName().ToString().StartsWith(UserPrefix) == false)
3238     Вызывает IncorrectlyNamedParameters.Add(Parameter)
3242 Объявляет — bool bParameterRenamed = false;
3243 Перебор — for(FNiagaraVariable& IncorrectlyNamedParameter : IncorrectlyNamedParameters)
3245   Объявляет — FString FixedNameString = UserPrefix + IncorrectlyNamedParameter.GetName().ToString();
3246   Объявляет — FName FixedName = *FixedNameString;
3247   Объявляет — FNiagaraVariable FixedParameter(IncorrectlyNamedParameter.GetType(), FixedName);
3248   Если (Parameters.Contains(FixedParameter))
3252     Объявляет — UNiagaraDataInterface* DataInterfaceValue = nullptr;
3253     Объявляет — TObjectPtr<UObject> ObjectValue = nullptr;
3254     Объявляет — TArray<uint8> DataValue;
3255     Если (IncorrectlyNamedParameter.IsDataInterface())
3257       Записывает в DataInterfaceValue значение ParameterStore.GetDataInterface(IncorrectlyNamedParameter)
3259     Иначе
3259       Если (IncorrectlyNamedParameter.IsUObject())
3261         Записывает в ObjectValue значение ParameterStore.GetUObject(IncorrectlyNamedParameter)
3263       Иначе
3265         Объявляет — const uint8* DataValuePtr = ParameterStore.GetParameterData(IncorrectlyNamedParameter);
3266         Если (DataValuePtr != nullptr)
3268           Вызывает DataValue.AddUninitialized(IncorrectlyNamedParameter.GetSizeInBytes())
3269           Вызывает ParameterStore.CopyParameterData(IncorrectlyNamedParameter, DataValue.GetData())
3275     Вызывает ParameterStore.RemoveParameter(IncorrectlyNamedParameter)
3276     Вызывает ParameterStore.RemoveParameter(IncorrectlyNamedParameter)
3279     Вызывает ParameterStore.AddParameter(FixedParameter, false)
3280     Если (DataInterfaceValue != nullptr)
3282       Вызывает ParameterStore.SetDataInterface(DataInterfaceValue, FixedParameter)
3284     Иначе
3284       Если (ObjectValue != nullptr)
3286         Вызывает ParameterStore.SetUObject(ObjectValue, FixedParameter)
3288       Иначе
3290         Если (DataValue.Num() == FixedParameter.GetSizeInBytes())
3292           Вызывает ParameterStore.SetParameterData(DataValue.GetData(), FixedParameter)
3296   Иначе
3300     Вызывает ParameterStore.RenameParameter(IncorrectlyNamedParameter, FixedName)
3301     Записывает в bParameterRenamed значение true
3305 Если (bParameterRenamed)
3307   Вызывает ParameterStore.RecreateRedirections()
```

<a id="sym-369858"></a>

## UNiagaraComponent::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3311 · function

```
void UNiagaraComponent::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 3311–3333

```
3313 Вызывает Super::Serialize(Record)
3314 Ветка препроцессора — #if WITH_EDITOR
3315   Если (Record.GetUnderlyingArchive().IsLoading())
3317     Вызывает FixDataInterfaceOuters()
3318     Вызывает FixDataInterfaceObjectFlags()
3323     Если (!IsInAsyncLoadingThread() && !IsInParallelLoadingThread())
3325       Если (Asset != nullptr && AssetExposedParametersChangedHandle.IsValid() == false)
3327         Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
```

<a id="sym-369859"></a>

## UNiagaraComponent::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3335 · function

```
void UNiagaraComponent::PostLoad()
```

AST · строки 3335–3470

```
3337 Вызывает Super::PostLoad()
3339 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3340   Объявляет — auto PostLoadVariantDIs = [](auto& VariantMap) { for (const auto& Pair : VariantMap) { if (Pair.Value.GetMode() == ENiagaraVariantMode::DataInterface) { if (UNiagaraDataInterface* DI = Pair.Value.GetDataInterface()) { DI->ConditionalPostLoad(); } } } };
3353   Вызывает PostLoadVariantDIs(TemplateParameterOverrides)
3354   Вызывает PostLoadVariantDIs(InstanceParameterOverrides)
3357 Вызывает OverrideParameters.PostLoad(this)
3358 Вызывает OverrideParameters.SanityCheckData()
3360 Ветка препроцессора — #if WITH_EDITOR
3361   Если (Asset != nullptr)
3363     Вызывает Asset->ConditionalPostLoad()
3365     Вызывает FixInvalidUserParameters(OverrideParameters)
3366     Вызывает UpgradeDeprecatedParameterOverrides()
3368     Ветка препроцессора — #if WITH_EDITORONLY_DATA
3369       Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
3370       Если (NiagaraVer < FNiagaraCustomVersion::ComponentsOnlyHaveUserVariables)
3373         Объявляет — TArray<FNiagaraVariableBase> ToRemoveNonUser;
3374         Объявляет — TArray<FNiagaraVariableBase> ToAddNonUser;
3376         Объявляет — auto InstanceKeyIter = InstanceParameterOverrides.CreateConstIterator();
3377         Цикл с условием — while (InstanceKeyIter)
3379           Объявляет — FName KeyName = InstanceKeyIter.Key().GetName();
3380           Объявляет — FNiagaraVariableBase VarBase = InstanceKeyIter.Key();
3381           Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(VarBase)
3382           Объявляет — FName UserKeyName = VarBase.GetName();
3383           Если (KeyName != UserKeyName)
3385             Вызывает UE_LOGF(LogNiagara, Log, "InstanceParameterOverrides for %ls has non-user keys in it! %ls. Updating in PostLoad to User key.", *GetPathName(), *KeyName.ToString())
3386             Объявляет — const FNiagaraVariant* FoundVar = InstanceParameterOverrides.Find(VarBase);
3387             Если (FoundVar != nullptr)
3389               Вызывает UE_LOGF(LogNiagara, Warning, "InstanceParameterOverrides for %ls has values for both keys in it! %ls and %ls. PostLoad keeping User version.", *GetPathName(), *KeyName.ToString(), *UserKeyName.ToString())
3391             Иначе
3393               Вызывает ToAddNonUser.Add(InstanceKeyIter.Key())
3395             Вызывает ToRemoveNonUser.Add(InstanceKeyIter.Key())
3397           Операция — ++InstanceKeyIter
3400         Перебор — for (const FNiagaraVariableBase& Var : ToAddNonUser)
3402           Объявляет — const FNiagaraVariant FoundVar = InstanceParameterOverrides.FindRef(Var);
3403           Объявляет — FNiagaraVariableBase UserVar = Var;
3404           Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(UserVar)
3405           Вызывает InstanceParameterOverrides.Emplace(UserVar, FoundVar)
3408         Перебор — for (const FNiagaraVariableBase& Var : ToRemoveNonUser)
3410           Вызывает InstanceParameterOverrides.Remove(Var)
3415         Объявляет — TArray<FNiagaraVariableBase> ToRemoveNonUser;
3416         Объявляет — TArray<FNiagaraVariableBase> ToAddNonUser;
3418         Объявляет — auto TemplateKeyIter = TemplateParameterOverrides.CreateConstIterator();
3419         Цикл с условием — while (TemplateKeyIter)
3421           Объявляет — FName KeyName = TemplateKeyIter.Key().GetName();
3422           Объявляет — FNiagaraVariableBase VarBase = TemplateKeyIter.Key();
3423           Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(VarBase)
3424           Объявляет — FName UserKeyName = VarBase.GetName();
3425           Если (KeyName != UserKeyName)
3427             Вызывает UE_LOGF(LogNiagara, Log, "TemplateParameterOverrides for %ls has non-user keys in it! %ls. Updating in PostLoad to User key.", *GetPathName(), *KeyName.ToString())
3428             Объявляет — const FNiagaraVariant* FoundVar = TemplateParameterOverrides.Find(VarBase);
3429             Если (FoundVar != nullptr)
3431               Вызывает UE_LOGF(LogNiagara, Warning, "TemplateParameterOverrides for %ls has values for both keys in it! %ls and %ls.  PostLoad keeping User version.", *GetPathName(), *KeyName.ToString(), *UserKeyName.ToString())
3433             Иначе
3435               Вызывает ToAddNonUser.Add(TemplateKeyIter.Key())
3437             Вызывает ToRemoveNonUser.Add(TemplateKeyIter.Key())
3439           Операция — ++TemplateKeyIter
3442         Перебор — for (const FNiagaraVariableBase& Var : ToAddNonUser)
3444           Объявляет — const FNiagaraVariant FoundVar = TemplateParameterOverrides.FindRef(Var);
3445           Объявляет — FNiagaraVariableBase UserVar = Var;
3446           Вызывает FNiagaraUserRedirectionParameterStore::MakeUserVariable(UserVar)
3447           Вызывает TemplateParameterOverrides.Emplace(UserVar, FoundVar)
3450         Перебор — for (const FNiagaraVariableBase& Var : ToRemoveNonUser)
3452           Вызывает TemplateParameterOverrides.Remove(Var)
3458     Вызывает FixInvalidUserParameterOverrideData()
3459     Вызывает SynchronizeWithSourceSystem()
3460     Вызывает FixDataInterfaceOuters()
3461     Вызывает OverrideParameters.SanityCheckData()
3463     Если (AssetExposedParametersChangedHandle.IsValid() == false)
3465       Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
```

<a id="sym-369860"></a>

## UNiagaraComponent::PostLoad::__anon228e0f080c02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3341 · function

```
UNiagaraComponent::PostLoad::__anon228e0f080c02(auto& VariantMap)
```

Лямбда AST · строки 3341–3352

```
3340 Захват лямбды — []
3342 Перебор — for (const auto& Pair : VariantMap)
3344   Если (Pair.Value.GetMode() == ENiagaraVariantMode::DataInterface)
3346     Если (UNiagaraDataInterface* DI = Pair.Value.GetDataInterface())
3348       Вызывает DI->ConditionalPostLoad()
```

<a id="sym-369861"></a>

## UNiagaraComponent::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3473 · function

```
void UNiagaraComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 3473–3482

```
3475 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
3476 Объявляет — TArray<UClass*> DataInterfaceClasses;
3477 Вызывает GetDerivedClasses(UNiagaraDataInterface::StaticClass(), DataInterfaceClasses)
3478 Перебор — for (UClass* DataInterfaceClass : DataInterfaceClasses)
3480   Вызывает OutConstructClasses.Add(FTopLevelAssetPath(DataInterfaceClass))
```

<a id="sym-369862"></a>

## GetParameterValueFromStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3486 · function

```
FNiagaraVariant GetParameterValueFromStore(const FNiagaraVariableBase & Var,const FNiagaraParameterStore & Store)
```

AST · строки 3486–3518

```
3488 Если (Var.IsDataInterface())
3490   Объявляет — const int32 Index = Store.IndexOf(Var);
3491   Если (Index != INDEX_NONE)
3493     Возвращает FNiagaraVariant(Store.GetDataInterfaces()[Index])
3496 Иначе
3496   Если (Var.IsUObject())
3498     Объявляет — const int32 Index = Store.IndexOf(Var);
3499     Если (Index != INDEX_NONE)
3501       Возвращает FNiagaraVariant(Store.GetUObjects()[Index])
3505 Объявляет — const uint8* ParameterData = Store.GetParameterData(Var);
3506 Если (ParameterData == nullptr)
3508   Возвращает FNiagaraVariant()
3511 Объявляет — TArray<uint8> DataValue;
3512 Вызывает DataValue.AddUninitialized(Var.GetSizeInBytes())
3513 Если ( ensureMsgf(Store.CopyParameterData(Var, DataValue.GetData()), TEXT("Failed to copy parameter data for '%s'"), *Var.GetName().ToString()) )
3515   Возвращает FNiagaraVariant(DataValue)
3517 Возвращает FNiagaraVariant()
```

<a id="sym-369863"></a>

## UNiagaraComponent::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3521 · function

```
bool UNiagaraComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3521–3533

```
3523 Если (InProperty)
3526   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FTickFunction, bStartWithTickEnabled))
3528     Возвращает false
3532 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-369864"></a>

## UNiagaraComponent::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3535 · function

```
void UNiagaraComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 3535–3545

```
3537 Если (PropertyAboutToChange != nullptr && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraComponent, Asset) && Asset != nullptr)
3541   Вызывает Asset->GetExposedParameters().RemoveOnChangedHandler(AssetExposedParametersChangedHandle)
3542   Вызывает AssetExposedParametersChangedHandle.Reset()
3543   Вызывает DestroyInstance()
```

<a id="sym-369865"></a>

## UNiagaraComponent::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3547 · function

```
void UNiagaraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3547–3587

```
3549 Объявляет — FName PropertyName;
3550 Если (PropertyChangedEvent.Property)
3552   Записывает в PropertyName значение PropertyChangedEvent.Property->GetFName()
3555 Объявляет — bool bNeedsReinitialize = true;
3556 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraComponent, Asset))
3558   Вызывает SynchronizeWithSourceSystem()
3559   Если (Asset != nullptr)
3561     Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
3565 Иначе
3565   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraComponent, OverrideParameters))
3567     Вызывает SynchronizeWithSourceSystem()
3569     Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
3570     Записывает в bNeedsReinitialize значение NiagaraModule.GetEditorOnlyDataUtilities().GetResetSimulationOnParameterChange()
3572   Иначе
3572     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraComponent, TemplateParameterOverrides) || PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraComponent, InstanceParameterOverrides))
3575       Вызывает ApplyOverridesToParameterStore()
3577       Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
3578       Записывает в bNeedsReinitialize значение NiagaraModule.GetEditorOnlyDataUtilities().GetResetSimulationOnParameterChange()
3581 Если (bNeedsReinitialize)
3583   Вызывает ReinitializeSystem()
3586 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-369866"></a>

## UNiagaraComponent::SetUserParametersToDefaultValues

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3591 · function

```
void UNiagaraComponent::SetUserParametersToDefaultValues()
```

AST · строки 3591–3650

```
3593 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3594   Вызывает EditorOverridesValue_DEPRECATED.Empty()
3595   Вызывает TemplateParameterOverrides.Empty()
3596   Вызывает InstanceParameterOverrides.Empty()
3599 Если (Asset == nullptr)
3601   Вызывает OverrideParameters.Empty(false)
3602   Завершает вызов без значения
3605 Объявляет — const FNiagaraUserRedirectionParameterStore& SourceUserParameterStore = Asset->GetExposedParameters();
3606 Объявляет — TArrayView<const FNiagaraVariableWithOffset> DestParameters = OverrideParameters.ReadParameterVariables();
3608 Объявляет — TArray<FNiagaraVariableBase, TInlineAllocator<8>> ParametersToRemove;
3609 Объявляет — bool bInterfacesChanged = false;
3611 Цикл — for (int32 i=0; i < DestParameters.Num(); ++i)
3613   Объявляет — const FNiagaraVariableWithOffset& DestParameter = DestParameters[i];
3614   Объявляет — const int32 DestIndex = DestParameter.Offset;
3615   Объявляет — const int32 SourceIndex = SourceUserParameterStore.IndexOf(DestParameter);
3616   Если (SourceIndex != INDEX_NONE)
3618     Если (DestParameter.IsDataInterface())
3620       Вызывает check(OverrideParameters.GetDataInterface(DestIndex) != nullptr)
3621       Вызывает SourceUserParameterStore.GetDataInterface(SourceIndex)->CopyTo(OverrideParameters.GetDataInterface(DestIndex))
3622       Записывает в bInterfacesChanged значение true
3624     Иначе
3624       Если (DestParameter.IsUObject())
3626         Вызывает OverrideParameters.SetUObject(SourceUserParameterStore.GetUObject(SourceIndex), DestIndex)
3628       Иначе
3630         Вызывает OverrideParameters.SetParameterData(SourceUserParameterStore.GetParameterData(SourceIndex, DestParameter.GetType()), DestIndex, DestParameter.GetSizeInBytes())
3633   Иначе
3635     Вызывает ParametersToRemove.Add(DestParameter)
3639 Перебор — for (const FNiagaraVariableBase& ParameterToRemove : ParametersToRemove)
3641   Вызывает OverrideParameters.RemoveParameter(ParameterToRemove)
3644 Если (bInterfacesChanged)
3646   Вызывает OverrideParameters.OnInterfaceChange()
3649 Вызывает OverrideParameters.Rebind()
```

<a id="sym-369867"></a>

## UNiagaraComponent::IsLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3652 · function

```
bool UNiagaraComponent::IsLocalPlayerEffect() const
```

AST · строки 3652–3655

```
3654 Возвращает GetForceLocalPlayerEffect() || FNiagaraWorldManager::IsComponentLocalPlayerLinked(this)
```

<a id="sym-369868"></a>

## UNiagaraComponent::UpgradeDeprecatedParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3659 · function

```
void UNiagaraComponent::UpgradeDeprecatedParameterOverrides()
```

AST · строки 3659–3691

```
3661 Если (EditorOverridesValue_DEPRECATED.Num() == 0)
3663   Завершает вызов без значения
3666 Вызывает OverrideParameters.SanityCheckData()
3667 Вызывает PostLoadNormalizeOverrideNames()
3669 Объявляет — TArray<FNiagaraVariable> UserParameters;
3670 Вызывает OverrideParameters.GetUserParameters(UserParameters)
3672 Перебор — for (const TPair<FName, bool>& Pair : EditorOverridesValue_DEPRECATED)
3674   Объявляет — FNiagaraVariable* Found = UserParameters.FindByPredicate([Pair](const FNiagaraVariable& Var) { return Var.GetName() == Pair.Key; });
3679   Если (Found != nullptr)
3681     Объявляет — FNiagaraVariant StoredValue = GetParameterValueFromStore(*Found, OverrideParameters);
3683     Если (StoredValue.IsValid())
3685       Вызывает SetParameterOverride(*Found, StoredValue)
3690 Вызывает EditorOverridesValue_DEPRECATED.Empty()
```

<a id="sym-369869"></a>

## UNiagaraComponent::UpgradeDeprecatedParameterOverrides::__anon228e0f080d02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3675 · function

```
UNiagaraComponent::UpgradeDeprecatedParameterOverrides::__anon228e0f080d02(const FNiagaraVariable& Var)
```

Лямбда AST · строки 3675–3677

```
3674 Захват лямбды — [Pair]
3676 Возвращает Var.GetName() == Pair.Key
```

<a id="sym-369870"></a>

## UNiagaraComponent::EnsureOverrideParametersConsistent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3693 · function

```
void UNiagaraComponent::EnsureOverrideParametersConsistent() const
```

AST · строки 3693–3745

```
3695 Если (Asset == nullptr)
3697   Завершает вызов без значения
3700 Объявляет — TArray<FNiagaraVariable> UserParameters;
3701 Вызывает Asset->GetExposedParameters().GetUserParameters(UserParameters)
3703 Перебор — for (const FNiagaraVariable& Key : UserParameters)
3705   Объявляет — FNiagaraVariant OverrideValue = FindParameterOverride(Key);
3706   Если (OverrideValue.IsValid())
3708     Если (Key.IsDataInterface())
3710       Объявляет — const UNiagaraDataInterface* ActualDI = OverrideParameters.GetDataInterface(Key);
3711       Объявляет — const UNiagaraDataInterface* VariantDI = OverrideValue.GetDataInterface();
3712       Если (ActualDI != nullptr && VariantDI != nullptr)
3715         Вызывает ensureAlways(VariantDI->Equals(ActualDI))
3718     Иначе
3718       Если (Key.IsUObject())
3720         Объявляет — TObjectPtr<const UObject> ActualObj = OverrideParameters.GetUObject(Key);
3721         Если (ActualObj != nullptr)
3723           Вызывает ensureAlways(OverrideValue.GetUObject() == ActualObj)
3726       Иначе
3726         Если (Key.GetType() == FNiagaraTypeDefinition::GetPositionDef())
3728           Объявляет — const FVector* ActualData = OverrideParameters.GetPositionParameterValue(Key.GetName());
3729           Если (ActualData != nullptr)
3731             Вызывает ensureAlways(FMemory::Memcmp(ActualData, OverrideValue.GetBytes(), sizeof(FVector)) == 0)
3734         Иначе
3736           Объявляет — TArray<uint8> DataValue;
3737           Вызывает DataValue.AddUninitialized(Key.GetSizeInBytes())
3738           Если (OverrideParameters.CopyParameterData(Key, DataValue.GetData()))
3740             Вызывает ensureAlways(FMemory::Memcmp(DataValue.GetData(), OverrideValue.GetBytes(), Key.GetSizeInBytes()) == 0)
```

<a id="sym-369871"></a>

## UNiagaraComponent::ApplyOverridesToParameterStore

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3747 · function

```
void UNiagaraComponent::ApplyOverridesToParameterStore()
```

AST · строки 3747–3789

```
3749 Если (!IsTemplate())
3751   Если (UNiagaraComponent* Archetype = Cast<UNiagaraComponent>(GetArchetype()))
3753     Записывает в TemplateParameterOverrides значение Archetype->TemplateParameterOverrides
3757 Перебор — for (const auto& Pair : TemplateParameterOverrides)
3759   Если (!FNiagaraUserRedirectionParameterStore::IsUserParameter(Pair.Key))
3761     Переходит к следующей итерации — continue;
3764   Объявляет — const int32* ExistingParam = OverrideParameters.FindParameterOffset(Pair.Key);
3765   Если (ExistingParam != nullptr)
3767     Вызывает SetOverrideParameterStoreValue(Pair.Key, Pair.Value)
3771 Если (!IsTemplate())
3773   Перебор — for (const auto& Pair : InstanceParameterOverrides)
3775     Если (!FNiagaraUserRedirectionParameterStore::IsUserParameter(Pair.Key))
3777       Переходит к следующей итерации — continue;
3780     Объявляет — const int32* ExistingParam = OverrideParameters.FindParameterOffset(Pair.Key);
3781     Если (ExistingParam != nullptr)
3783       Вызывает SetOverrideParameterStoreValue(Pair.Key, Pair.Value)
3788 Вызывает EnsureOverrideParametersConsistent()
```

<a id="sym-369872"></a>

## UNiagaraComponent::FixDataInterfaceOuters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3791 · function

```
void UNiagaraComponent::FixDataInterfaceOuters()
```

AST · строки 3791–3839

```
3793 Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(this, RF_Transactional);
3795 Объявляет — auto FixParameterOverrides = [this, DataInterfaceObjectFlags](TMap<FNiagaraVariableBase, FNiagaraVariant>& ParameterOverrides, TMap<FNiagaraVariableBase, UNiagaraDataInterface*>& OutFixedDataInterfaces) { for (TPair<FNiagaraVariableBase, FNiagaraVariant>& VariableValuePair : ParameterOverrides) { if (VariableValuePair.Key.IsDataInterface() && VariableValuePair.Value.GetDataInterface() != nullptr) { if (VariableValuePair.Value.GetDataInterface()->GetOuter() != this) { UNiagaraDataInterface* FixedDataInterface = NewObject<UNiagaraDataInterface>(this, VariableValuePair.Value.GetDataInterface()->GetClass(), NAME_None, DataInterfaceObjectFlags); VariableValuePair.Value.GetDataInterface()->CopyTo(FixedDataInterface); VariableValuePair.Value.SetDataInterface(FixedDataInterface); OutFixedDataInterfaces.Add(VariableValuePair.Key, FixedDataInterface); } } } };
3813 Объявляет — TMap<FNiagaraVariableBase, UNiagaraDataInterface*> VariableToFixedDataInterfaces;
3814 Вызывает FixParameterOverrides(TemplateParameterOverrides, VariableToFixedDataInterfaces)
3815 Вызывает FixParameterOverrides(InstanceParameterOverrides, VariableToFixedDataInterfaces)
3819 Перебор — for (TPair<FNiagaraVariableBase, UNiagaraDataInterface*>& VariableFixedDataInterfacePair : VariableToFixedDataInterfaces)
3821   Объявляет — int32 OverrideParametersIndex = OverrideParameters.IndexOf(VariableFixedDataInterfacePair.Key);
3822   Если (OverrideParameters.GetDataInterfaces().IsValidIndex(OverrideParametersIndex))
3824     Вызывает OverrideParameters.SetDataInterface(VariableFixedDataInterfacePair.Value, OverrideParametersIndex)
3829 Цикл — for (int32 i = 0; i < OverrideParameters.Num(); i++)
3831   Объявляет — UNiagaraDataInterface* OverrideParameterDataInterface = OverrideParameters.GetDataInterface(i);
3832   Если (OverrideParameterDataInterface != nullptr && OverrideParameterDataInterface->GetOuter() != this)
3834     Объявляет — UNiagaraDataInterface* FixedDataInterface = NewObject<UNiagaraDataInterface>(this, OverrideParameterDataInterface->GetClass(), NAME_None, DataInterfaceObjectFlags);
3835     Вызывает OverrideParameterDataInterface->CopyTo(FixedDataInterface)
3836     Вызывает OverrideParameters.SetDataInterface(FixedDataInterface, i)
```

<a id="sym-369873"></a>

## UNiagaraComponent::FixDataInterfaceOuters::__anon228e0f080e02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3796 · function

```
UNiagaraComponent::FixDataInterfaceOuters::__anon228e0f080e02(TMap<FNiagaraVariableBase, FNiagaraVariant>& ParameterOverrides, TMap<FNiagaraVariableBase, UNiagaraDataInterface*>& OutFixedDataInterfaces)
```

Лямбда AST · строки 3796–3810

```
3795 Захват лямбды — [this, DataInterfaceObjectFlags]
3797 Перебор — for (TPair<FNiagaraVariableBase, FNiagaraVariant>& VariableValuePair : ParameterOverrides)
3799   Если (VariableValuePair.Key.IsDataInterface() && VariableValuePair.Value.GetDataInterface() != nullptr)
3801     Если (VariableValuePair.Value.GetDataInterface()->GetOuter() != this)
3803       Объявляет — UNiagaraDataInterface* FixedDataInterface = NewObject<UNiagaraDataInterface>(this, VariableValuePair.Value.GetDataInterface()->GetClass(), NAME_None, DataInterfaceObjectFlags);
3804       Вызывает VariableValuePair.Value.GetDataInterface()->CopyTo(FixedDataInterface)
3805       Вызывает VariableValuePair.Value.SetDataInterface(FixedDataInterface)
3806       Вызывает OutFixedDataInterfaces.Add(VariableValuePair.Key, FixedDataInterface)
```

<a id="sym-369874"></a>

## NiagaraComponentImpl::SetDataInterfaceFlags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3844 · function

```
void NiagaraComponentImpl::SetDataInterfaceFlags(UNiagaraDataInterface * DataInterface,bool bPublicDataInterfaces)
```

AST · строки 3844–3860

```
3846 Если (DataInterface != nullptr)
3848   Если (DataInterface->HasAnyFlags(RF_Public) != bPublicDataInterfaces)
3850     Если (bPublicDataInterfaces)
3852       Вызывает DataInterface->SetFlags(RF_Public)
3854     Иначе
3856       Вызывает DataInterface->ClearFlags(RF_Public)
```

<a id="sym-369875"></a>

## UNiagaraComponent::FixDataInterfaceObjectFlags

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3864 · function

```
void UNiagaraComponent::FixDataInterfaceObjectFlags()
```

AST · строки 3864–3888

```
3866 Объявляет — const bool bPublicDataInterfaces = !!(UNiagaraDataInterface::BuildObjectFlagsForOwner(this) & RF_Public);
3868 Объявляет — auto FixParameterOverrides = [](TMap<FNiagaraVariableBase, FNiagaraVariant>& ParameterOverrides, bool bPublicDataInterfaces) { for (TPair<FNiagaraVariableBase, FNiagaraVariant>& VariableValuePair : ParameterOverrides) { if (VariableValuePair.Key.IsDataInterface()) { NiagaraComponentImpl::SetDataInterfaceFlags(VariableValuePair.Value.GetDataInterface(), bPublicDataInterfaces); } } };
3880 Вызывает FixParameterOverrides(TemplateParameterOverrides, bPublicDataInterfaces)
3881 Вызывает FixParameterOverrides(InstanceParameterOverrides, bPublicDataInterfaces)
3884 Цикл — for (int32 i = 0; i < OverrideParameters.Num(); i++)
3886   Вызывает NiagaraComponentImpl::SetDataInterfaceFlags(OverrideParameters.GetDataInterface(i), bPublicDataInterfaces)
```

<a id="sym-369876"></a>

## UNiagaraComponent::FixDataInterfaceObjectFlags::__anon228e0f080f02

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3869 · function

```
UNiagaraComponent::FixDataInterfaceObjectFlags::__anon228e0f080f02(TMap<FNiagaraVariableBase, FNiagaraVariant>& ParameterOverrides, bool bPublicDataInterfaces)
```

Лямбда AST · строки 3869–3877

```
3868 Захват лямбды — []
3870 Перебор — for (TPair<FNiagaraVariableBase, FNiagaraVariant>& VariableValuePair : ParameterOverrides)
3872   Если (VariableValuePair.Key.IsDataInterface())
3874     Вызывает NiagaraComponentImpl::SetDataInterfaceFlags(VariableValuePair.Value.GetDataInterface(), bPublicDataInterfaces)
```

<a id="sym-369877"></a>

## UNiagaraComponent::CopyParametersFromAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3892 · function

```
void UNiagaraComponent::CopyParametersFromAsset(bool bResetExistingOverrideParameters)
```

AST · строки 3892–3954

```
3895 Объявляет — const FNiagaraUserRedirectionParameterStore& AssetExposedParameters = Asset->GetExposedParameters();
3897 Объявляет — FNiagaraUserRedirectionParameterStore ExistingOverrideParameters;
3898 Вызывает Swap(ExistingOverrideParameters, OverrideParameters)
3899 Записывает в OverrideParameters значение AssetExposedParameters
3900 Вызывает OverrideParameters.SetOwner(this)
3903 Вызывает ExistingOverrideParameters.TransferBindings(OverrideParameters)
3906 Если (bResetExistingOverrideParameters == false)
3908   Перебор — for (const FNiagaraVariableWithOffset& ExistingOverrideVar : ExistingOverrideParameters.ReadParameterVariables())
3910     Вызывает OverrideParameters.AddParameter(ExistingOverrideVar, true)
3911     Если (ExistingOverrideVar.IsDataInterface())
3913       Объявляет — UNiagaraDataInterface* ExistingDataInterface = ExistingOverrideParameters.GetDataInterface(ExistingOverrideVar.Offset);
3914       Вызывает OverrideParameters.SetDataInterface(ExistingDataInterface, ExistingOverrideVar)
3916     Иначе
3916       Если (ExistingOverrideVar.IsUObject())
3918         Объявляет — TObjectPtr<UObject> ExistingUObject = ExistingOverrideParameters.GetUObject(ExistingOverrideVar.Offset);
3919         Вызывает OverrideParameters.SetUObject(ExistingUObject, ExistingOverrideVar)
3921       Иначе
3923         Вызывает ExistingOverrideParameters.CopyParameterData(OverrideParameters, ExistingOverrideVar)
3929 Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(this, RF_Transactional);
3931 Цикл — for (int32 i = 0; i < AssetExposedParameters.GetDataInterfaces().Num(); ++i)
3933   Объявляет — UNiagaraDataInterface* AssetDataInterface = AssetExposedParameters.GetDataInterface(i);
3934   Объявляет — UNiagaraDataInterface* OverrideDataInterface = OverrideParameters.GetDataInterface(i);
3935   Если (!AssetDataInterface || !OverrideDataInterface)
3937     Объявляет — const FNiagaraVariableBase* DIVariable = AssetExposedParameters.FindVariableFromDataInterfaceIndex(i);
3938     Вызывает UE_LOGF(LogNiagara, Error, "null data interface found for Variable(%ls) System(%ls) will not run.", DIVariable ? *DIVariable->GetName().ToString() : TEXT("Unknown"), *GetNameSafe(Asset))
3939     Переходит к следующей итерации — continue;
3942   Если (AssetDataInterface != OverrideDataInterface)
3945     Вызывает AssetDataInterface->CopyTo(OverrideDataInterface)
3947   Иначе
3949     Записывает в OverrideDataInterface значение NewObject<UNiagaraDataInterface>(this, AssetDataInterface->GetClass(), NAME_None, DataInterfaceObjectFlags)
3950     Вызывает AssetDataInterface->CopyTo(OverrideDataInterface)
3951     Вызывает OverrideParameters.SetDataInterface(OverrideDataInterface, i)
```

<a id="sym-369878"></a>

## UNiagaraComponent::SynchronizeWithSourceSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3956 · function

```
void UNiagaraComponent::SynchronizeWithSourceSystem()
```

AST · строки 3956–3988

```
3961 Вызывает DestroyInstanceNotComponent()
3964 Если (Asset == nullptr)
3966   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3967     Вызывает OverrideParameters.Empty()
3968     Вызывает EditorOverridesValue_DEPRECATED.Empty()
3969     Вызывает CacheAndClearEditorParameterOverrides()
3971     Вызывает OnSynchronizedWithAssetParametersDelegate.Broadcast()
3973   Завершает вызов без значения
3976 Ветка препроцессора — #if WITH_EDITOR
3977   Вызывает CacheAndClearEditorParameterOverrides()
3978   Вызывает CopyParametersFromAsset()
3979   Вызывает CopyCachedEditorParameterOverrides()
3980   Вызывает ApplyOverridesToParameterStore()
3983 Вызывает OverrideParameters.Rebind()
3985 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3986   Вызывает OnSynchronizedWithAssetParametersDelegate.Broadcast()
```

<a id="sym-369879"></a>

## FixInvalidDataInterfaceOverrides

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 3991 · function

```
void FixInvalidDataInterfaceOverrides(TMap<FNiagaraVariableBase,FNiagaraVariant> & ParameterOverrides,const FString & OverrideSource,UNiagaraComponent * OwningComponent)
```

AST · строки 3991–4027

```
3993 Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(OwningComponent, RF_Transactional);
3995 Перебор — for (TPair<FNiagaraVariableBase, FNiagaraVariant>& VariableValuePair : ParameterOverrides)
3997   Объявляет — FNiagaraVariableBase& Variable = VariableValuePair.Key;
3998   Объявляет — FNiagaraVariant& Value = VariableValuePair.Value;
3999   Если (Variable.IsDataInterface())
4001     Объявляет — UNiagaraDataInterface* DataInterface = Value.GetDataInterface();
4002     Если (DataInterface == nullptr)
4004       Вызывает UE_LOGF(LogNiagara, Warning, "Replaced null user parameter data interface with it's default.  Component: %ls Override Source: %ls Parameter Name: %ls.", *OwningComponent->GetPathName(), *OverrideSource, *Variable.GetName().ToString())
4006     Иначе
4006       Если (DataInterface->GetClass() != Variable.GetType().GetClass())
4008         Вызывает UE_LOGF(LogNiagara, Warning, "Replaced invalid class '%ls' user parameter data interface '%ls' with it's default.  Component: %ls Override Source: %ls Parameter Name: %ls.", *DataInterface->GetClass()->GetName(), *Variable.GetType().GetClass()->GetName(), *OwningComponent->GetPathName(), *OverrideSource, *Variable.GetName().ToString())
4009         Записывает в DataInterface значение nullptr
4011     Если (DataInterface == nullptr)
4013       Записывает в DataInterface значение NewObject<UNiagaraDataInterface>(OwningComponent, Variable.GetType().GetClass(), NAME_None, DataInterfaceObjectFlags)
4014       Если (UNiagaraSystem* NiagaraSystem = OwningComponent->GetAsset())
4016         Объявляет — const int32* DataInterfaceOffset = NiagaraSystem->GetExposedParameters().FindParameterOffset(Variable);
4017         Объявляет — UNiagaraDataInterface* SourceDataInterface = DataInterfaceOffset ? NiagaraSystem->GetExposedParameters().GetDataInterface(*DataInterfaceOffset) : nullptr;
4018         Если (DataInterfaceOffset != nullptr)
4020           Вызывает SourceDataInterface->CopyTo(DataInterface)
4023       Вызывает Value.SetDataInterface(DataInterface)
```

<a id="sym-369880"></a>

## UNiagaraComponent::FixInvalidUserParameterOverrideData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4029 · function

```
void UNiagaraComponent::FixInvalidUserParameterOverrideData()
```

AST · строки 4029–4099

```
4031 Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(this, RF_Transactional);
4033 Вызывает FixInvalidDataInterfaceOverrides(TemplateParameterOverrides, TEXT("Template"), this)
4034 Вызывает FixInvalidDataInterfaceOverrides(InstanceParameterOverrides, TEXT("Instance"), this)
4036 Объявляет — TArray<FNiagaraVariable> ExistingVars;
4037 Объявляет — TArray<FNiagaraVariable> SourceVars;
4038 Вызывает OverrideParameters.GetParameters(ExistingVars)
4039 Вызывает Asset->GetExposedParameters().GetParameters(SourceVars)
4042 Перебор — for (FNiagaraVariable& ExistingVar : ExistingVars)
4044   Если (ExistingVar.GetType() == FNiagaraTypeDefinition::GetVec3Def() && !SourceVars.Contains(ExistingVar))
4046     Объявляет — FNiagaraVariable PositionVar(FNiagaraTypeDefinition::GetPositionDef(), ExistingVar.GetName());
4047     Если (SourceVars.Contains(PositionVar))
4049       Вызывает OverrideParameters.ChangeParameterType(ExistingVar, FNiagaraTypeDefinition::GetPositionDef())
4051       Объявляет — auto ConvertOverrideToPosition = [&ExistingVar, &PositionVar](auto & Params) { FNiagaraVariant VariantData; if (Params.RemoveAndCopyValue(ExistingVar, VariantData)) { // Convert the old float data to doubles. check(VariantData.GetNumBytes() == sizeof(FVector3f)); FVector3f ExistingData = *((FVector3f*)(VariantData.GetBytes())); FVector NewData(ExistingData); VariantData.SetBytes((uint8*)&NewData, sizeof(NewData)); Params.Add(PositionVar, VariantData); } };
4065       Вызывает ConvertOverrideToPosition(InstanceParameterOverrides)
4066       Вызывает ConvertOverrideToPosition(TemplateParameterOverrides)
4068       Записывает в ExistingVar значение PositionVar
4072   Иначе
4072     Если (ExistingVar.IsDataInterface())
4074       Объявляет — UNiagaraDataInterface* DataInterface = OverrideParameters.GetDataInterface(ExistingVar);
4075       Если (DataInterface == nullptr)
4077         Вызывает UE_LOGF(LogNiagara, Log, "ParameterStore has null data interface '%ls' for variable '%ls' asset '%ls', making a default.", *ExistingVar.GetType().GetClass()->GetName(), *ExistingVar.GetName().ToString(), *GetNameSafe(Asset))
4079       Иначе
4079         Если (DataInterface->GetClass() != ExistingVar.GetType().GetClass())
4081           Вызывает UE_LOGF(LogNiagara, Log, "ParameterStore has invalid type '%ls' data interface '%ls' for variable '%ls' asset '%ls', making a default.", *DataInterface->GetClass()->GetName(), *ExistingVar.GetType().GetClass()->GetName(), *ExistingVar.GetName().ToString(), *GetNameSafe(Asset))
4082           Записывает в DataInterface значение nullptr
4085       Если (DataInterface == nullptr)
4087         Записывает в DataInterface значение NewObject<UNiagaraDataInterface>(this, ExistingVar.GetType().GetClass(), NAME_None, DataInterfaceObjectFlags)
4088         Если ( SourceVars.Contains(ExistingVar) )
4090           Если ( UNiagaraDataInterface* SourceDataInterface = Asset->GetExposedParameters().GetDataInterface(ExistingVar) )
4092             Вызывает SourceDataInterface->CopyTo(DataInterface)
4095         Вызывает OverrideParameters.SetDataInterface(DataInterface, ExistingVar)
```

<a id="sym-369881"></a>

## UNiagaraComponent::FixInvalidUserParameterOverrideData::__anon228e0f081002

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4052 · function

```
UNiagaraComponent::FixInvalidUserParameterOverrideData::__anon228e0f081002(auto & Params)
```

Лямбда AST · строки 4052–4063

```
4051 Захват лямбды — [&ExistingVar, &PositionVar]
4053 Объявляет — FNiagaraVariant VariantData;
4054 Если (Params.RemoveAndCopyValue(ExistingVar, VariantData))
4057   Вызывает check(VariantData.GetNumBytes() == sizeof(FVector3f))
4058   Объявляет — FVector3f ExistingData = *((FVector3f*)(VariantData.GetBytes()));
4059   Объявляет — FVector NewData(ExistingData);
4060   Вызывает VariantData.SetBytes((uint8*)&NewData, sizeof(NewData))
4061   Вызывает Params.Add(PositionVar, VariantData)
```

<a id="sym-369882"></a>

## UNiagaraComponent::AssetExposedParametersChanged

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4102 · function

```
void UNiagaraComponent::AssetExposedParametersChanged()
```

AST с фрагментами · строки 4102–4149

```
4104 Если (HasAnyFlags(RF_NeedPostLoad))
4108   Завершает вызов без значения
4111 Ветка препроцессора — #if WITH_EDITOR
4114   Объявляет — TWeakObjectPtr<ANiagaraActor> WeakNiagaraActor = Cast<ANiagaraActor>(GetOwner());
4115   Объявляет — bool bDestroyOnSystemFinish = false;
4116   Если (ANiagaraActor* NiagaraActor = WeakNiagaraActor.Get())
4118     Если (NiagaraActor->GetDestroyOnSystemFinish())
4120       Записывает в bDestroyOnSystemFinish значение true
4121       Вызывает NiagaraActor->SetDestroyOnSystemFinish(false)
4126 Объявляет — const bool bCurrentlyActive = IsActive();
4128 Вызывает SynchronizeWithSourceSystem()
4129 Ветка препроцессора — #if WITH_EDITOR
4130   Если ( !GIsTransacting )
4130     Операция — 
4133 Если (bCurrentlyActive)
4136   Вызывает ReinitializeSystem()
4139 Ветка препроцессора — #if WITH_EDITOR
4140   Если (bDestroyOnSystemFinish)
4142     Если (ANiagaraActor* NiagaraActor = WeakNiagaraActor.Get())
4144       Вызывает NiagaraActor->SetDestroyOnSystemFinish(true)
```

<a id="sym-369883"></a>

## UNiagaraComponent::HasParameterOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4153 · function

```
bool UNiagaraComponent::HasParameterOverride(const FNiagaraVariableBase & InKey) const
```

AST · строки 4153–4199

```
4155 Объявляет — FNiagaraVariableBase UserVariable = InKey;
4157 Если (Asset)
4159   Если (!Asset->GetExposedParameters().RedirectUserVariable(UserVariable))
4161     Возвращает false
4164 Иначе
4164   Если (!FNiagaraUserRedirectionParameterStore::IsUserParameter(UserVariable))
4166     Возвращает false
4169 Если (IsTemplate())
4171   Объявляет — const FNiagaraVariant* ThisValue = TemplateParameterOverrides.Find(UserVariable);
4173   Объявляет — const FNiagaraVariant* ArchetypeValue = nullptr;
4174   Если (const UNiagaraComponent* Archetype = Cast<UNiagaraComponent>(GetArchetype()))
4176     Записывает в ArchetypeValue значение Archetype->TemplateParameterOverrides.Find(UserVariable)
4179   Если (ThisValue != nullptr && ArchetypeValue != nullptr)
4182     Возвращает *ThisValue != *ArchetypeValue
4184   Иначе
4184     Если (ThisValue != nullptr || ArchetypeValue != nullptr)
4187       Возвращает true
4190 Иначе
4192   Если (InstanceParameterOverrides.Contains(UserVariable))
4194     Возвращает true
4198 Возвращает false
```

<a id="sym-369884"></a>

## UNiagaraComponent::FindParameterOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4201 · function

```
FNiagaraVariant UNiagaraComponent::FindParameterOverride(const FNiagaraVariableBase & InKey) const
```

AST · строки 4201–4240

```
4203 Если (Asset == nullptr)
4205   Возвращает FNiagaraVariant()
4208 Объявляет — FNiagaraVariableBase UserVariable = InKey;
4210 Объявляет — const FNiagaraUserRedirectionParameterStore& ParameterStore = Asset->GetExposedParameters();
4212 Если (!ParameterStore.RedirectUserVariable(UserVariable))
4214   Возвращает FNiagaraVariant()
4217 Если (ParameterStore.FindParameterOffset(UserVariable) == nullptr)
4219   Возвращает FNiagaraVariant()
4222 Если (!IsTemplate())
4224   Объявляет — const FNiagaraVariant* Value = InstanceParameterOverrides.Find(UserVariable);
4225   Если (Value != nullptr)
4227     Возвращает *Value
4232 Объявляет — const FNiagaraVariant* Value = TemplateParameterOverrides.Find(UserVariable);
4233 Если (Value != nullptr)
4235   Возвращает *Value
4239 Возвращает FNiagaraVariant()
```

<a id="sym-369885"></a>

## UNiagaraComponent::GetCurrentParameterValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4242 · function

```
FNiagaraVariant UNiagaraComponent::GetCurrentParameterValue(const FNiagaraVariableBase & InKey) const
```

AST · строки 4242–4276

```
4244 Объявляет — FNiagaraVariableBase UserVariable = InKey;
4245 Если (OverrideParameters.RedirectUserVariable(UserVariable) == false)
4247   Возвращает FNiagaraVariant()
4250 Объявляет — int32 ParameterOffset = OverrideParameters.IndexOf(UserVariable);
4251 Если (ParameterOffset == INDEX_NONE)
4253   Возвращает FNiagaraVariant()
4256 Если (InKey.GetType().IsDataInterface())
4258   Возвращает FNiagaraVariant(OverrideParameters.GetDataInterface(ParameterOffset))
4260 Если (InKey.GetType().IsUObject())
4262   Возвращает FNiagaraVariant(OverrideParameters.GetUObject(ParameterOffset))
4264 Если (InKey.GetType() == FNiagaraTypeDefinition::GetPositionDef())
4266   Объявляет — FNiagaraVariable RedirectedVar = InKey;
4267   Вызывает OverrideParameters.RedirectUserVariable(RedirectedVar)
4268   Объявляет — const FVector* Value = OverrideParameters.GetPositionParameterValue(RedirectedVar.GetName());
4269   Возвращает Value == nullptr ? FNiagaraVariant() : FNiagaraVariant(Value, sizeof(FVector))
4272 Объявляет — TArray<uint8> DataValue;
4273 Вызывает DataValue.AddUninitialized(UserVariable.GetSizeInBytes())
4274 Вызывает OverrideParameters.CopyParameterData(UserVariable, DataValue.GetData())
4275 Возвращает FNiagaraVariant(DataValue)
```

<a id="sym-369886"></a>

## UNiagaraComponent::CacheAndClearEditorParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4278 · function

```
void UNiagaraComponent::CacheAndClearEditorParameterOverrides()
```

AST · строки 4278–4297

```
4280 Объявляет — auto CacheOverrides = [](const TMap<FNiagaraVariableBase, FNiagaraVariant>& SourceOverrides, TMap<FNiagaraVariableBase, FNiagaraVariant>& CacheOverrides) { for (const TPair<FNiagaraVariableBase, FNiagaraVariant>& SourcePair : SourceOverrides) { CacheOverrides.FindOrAdd(SourcePair.Key) = SourcePair.Value; } };
4287 Если (IsTemplate())
4289   Вызывает CacheOverrides(TemplateParameterOverrides, TemplateParameterOverridesCache)
4290   Вызывает TemplateParameterOverrides.Empty()
4292 Иначе
4294   Вызывает CacheOverrides(InstanceParameterOverrides, InstanceParameterOverridesCache)
4295   Вызывает InstanceParameterOverrides.Empty()
```

<a id="sym-369887"></a>

## UNiagaraComponent::CacheAndClearEditorParameterOverrides::__anon228e0f081102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4281 · function

```
UNiagaraComponent::CacheAndClearEditorParameterOverrides::__anon228e0f081102(const TMap<FNiagaraVariableBase, FNiagaraVariant>& SourceOverrides, TMap<FNiagaraVariableBase, FNiagaraVariant>& CacheOverrides)
```

Лямбда AST · строки 4281–4286

```
4280 Захват лямбды — []
4282 Перебор — for (const TPair<FNiagaraVariableBase, FNiagaraVariant>& SourcePair : SourceOverrides)
4284   Записывает в CacheOverrides.FindOrAdd(SourcePair.Key) значение SourcePair.Value
```

<a id="sym-369888"></a>

## UNiagaraComponent::CopyCachedEditorParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4299 · function

```
void UNiagaraComponent::CopyCachedEditorParameterOverrides()
```

AST · строки 4299–4324

```
4301 Объявляет — auto UpdateOverridesFromCache = [](const TArrayView<const FNiagaraVariableWithOffset>& OverrideParameterVariables, const TMap<FNiagaraVariableBase, FNiagaraVariant>& CacheOverrides, TMap<FNiagaraVariableBase, FNiagaraVariant>& TargetOverrides) { for (const FNiagaraVariableWithOffset& OverrideParameterVariable : OverrideParameterVariables) { const FNiagaraVariant* CachedOverrideValue = CacheOverrides.Find(OverrideParameterVariable); if (CachedOverrideValue != nullptr) { if (TargetOverrides.Contains(OverrideParameterVariable) == false) { TargetOverrides.Add(OverrideParameterVariable, *CachedOverrideValue); } } } };
4315 Объявляет — TArrayView<const FNiagaraVariableWithOffset> OverrideParameterVariables = OverrideParameters.ReadParameterVariables();
4316 Если (IsTemplate())
4318   Вызывает UpdateOverridesFromCache(OverrideParameterVariables, TemplateParameterOverridesCache, TemplateParameterOverrides)
4320 Иначе
4322   Вызывает UpdateOverridesFromCache(OverrideParameterVariables, InstanceParameterOverridesCache, InstanceParameterOverrides)
```

<a id="sym-369889"></a>

## UNiagaraComponent::CopyCachedEditorParameterOverrides::__anon228e0f081202

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4302 · function

```
UNiagaraComponent::CopyCachedEditorParameterOverrides::__anon228e0f081202(const TArrayView<const FNiagaraVariableWithOffset>& OverrideParameterVariables, const TMap<FNiagaraVariableBase, FNiagaraVariant>& CacheOverrides, TMap<FNiagaraVariableBase, FNiagaraVariant>& TargetOverrides)
```

Лямбда AST · строки 4302–4314

```
4301 Захват лямбды — []
4303 Перебор — for (const FNiagaraVariableWithOffset& OverrideParameterVariable : OverrideParameterVariables)
4305   Объявляет — const FNiagaraVariant* CachedOverrideValue = CacheOverrides.Find(OverrideParameterVariable);
4306   Если (CachedOverrideValue != nullptr)
4308     Если (TargetOverrides.Contains(OverrideParameterVariable) == false)
4310       Вызывает TargetOverrides.Add(OverrideParameterVariable, *CachedOverrideValue)
```

<a id="sym-369890"></a>

## UNiagaraComponent::SetOverrideParameterStoreValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4326 · function

```
void UNiagaraComponent::SetOverrideParameterStoreValue(const FNiagaraVariableBase & InKey,const FNiagaraVariant & InValue)
```

AST · строки 4326–4374

```
4328 Если (InKey.IsDataInterface())
4330   Объявляет — UNiagaraDataInterface* OriginalDI = InValue.GetDataInterface();
4331   Если (OriginalDI == nullptr)
4335     Объявляет — UClass* DataInterfaceClass = InKey.GetType().GetClass();
4336     Вызывает check(DataInterfaceClass)
4337     Вызывает UE_LOGF(LogNiagara, Log, "SetOverrideParameterStoreValue has null data interface '%ls' for variable '%ls' asset '%ls', making a default.", *DataInterfaceClass->GetName(), *InKey.GetName().ToString(), *GetNameSafe(Asset))
4339     Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(this, RF_Transactional);
4340     Записывает в OriginalDI значение NewObject<UNiagaraDataInterface>(this, DataInterfaceClass, NAME_None, DataInterfaceObjectFlags)
4342   Объявляет — UNiagaraDataInterface* DuplicatedDI = DuplicateObject(OriginalDI, this);
4343   Вызывает OverrideParameters.SetDataInterface(DuplicatedDI, InKey)
4344   Вызывает DuplicatedDI->SetUsedWithCPUScript(OriginalDI->IsUsedWithCPUScript())
4345   Вызывает DuplicatedDI->SetUsedWithGPUScript(OriginalDI->IsUsedWithGPUScript())
4347 Иначе
4347   Если (InKey.IsUObject())
4349     Вызывает OverrideParameters.SetUObject(InValue.GetUObject(), InKey)
4351   Иначе
4351     Если (InKey.GetType() == FNiagaraTypeDefinition::GetPositionDef())
4353       Если (InValue.GetNumBytes() == sizeof(FVector))
4355         Объявляет — FVector WorldPos;
4356         Вызывает FMemory::Memcpy(&WorldPos, InValue.GetBytes(), InValue.GetNumBytes())
4357         Вызывает OverrideParameters.SetPositionParameterValue(WorldPos, InKey.GetName(), true)
4359       Иначе
4359         Если (InValue.GetNumBytes() == sizeof(FVector3f))
4361           Объявляет — FVector3f WorldPos;
4362           Вызывает FMemory::Memcpy(&WorldPos, InValue.GetBytes(), InValue.GetNumBytes())
4363           Вызывает OverrideParameters.SetPositionParameterValue((FVector)WorldPos, InKey.GetName(), true)
4365         Иначе
4367           Вызывает checkf(false, TEXT("Invalid number of bytes for position data: %i"), InValue.GetNumBytes())
4370     Иначе
4372       Вызывает OverrideParameters.SetParameterData(InValue.GetBytes(), InKey, true)
```

<a id="sym-369891"></a>

## UNiagaraComponent::SetParameterOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4376 · function

```
void UNiagaraComponent::SetParameterOverride(const FNiagaraVariableBase & InKey,const FNiagaraVariant & InValue)
```

AST · строки 4376–4400

```
4378 Если (!ensure(InValue.IsValid()))
4380   Завершает вызов без значения
4384 Объявляет — FNiagaraVariableBase UserVariable = InKey;
4385 Если (!OverrideParameters.RedirectUserVariable(UserVariable))
4387   Завершает вызов без значения
4390 Если (IsTemplate())
4392   Вызывает TemplateParameterOverrides.Add(UserVariable, InValue)
4394 Иначе
4396   Вызывает InstanceParameterOverrides.Add(UserVariable, InValue)
4399 Вызывает SetOverrideParameterStoreValue(UserVariable, InValue)
```

<a id="sym-369892"></a>

## UNiagaraComponent::RemoveParameterOverride

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4402 · function

```
void UNiagaraComponent::RemoveParameterOverride(const FNiagaraVariableBase & InKey)
```

AST · строки 4402–4443

```
4405 Объявляет — FNiagaraVariableBase UserVariable = InKey;
4406 Если (!OverrideParameters.RedirectUserVariable(UserVariable))
4408   Завершает вызов без значения
4411 Если (!IsTemplate())
4413   Вызывает InstanceParameterOverrides.Remove(UserVariable)
4414   Вызывает InstanceParameterOverridesCache.Remove(UserVariable)
4416 Иначе
4418   Вызывает TemplateParameterOverrides.Remove(UserVariable)
4419   Вызывает TemplateParameterOverridesCache.Remove(UserVariable)
4422   Объявляет — const UNiagaraComponent* Archetype = Cast<UNiagaraComponent>(GetArchetype());
4423   Если (Archetype != nullptr)
4425     Объявляет — FNiagaraVariant ArchetypeValue = Archetype->FindParameterOverride(UserVariable);
4426     Если (ArchetypeValue.IsValid())
4429       Если (UserVariable.IsDataInterface())
4431         Объявляет — UNiagaraDataInterface* DataInterface = DuplicateObject(ArchetypeValue.GetDataInterface(), this);
4432         Вызывает TemplateParameterOverrides.Add(UserVariable, FNiagaraVariant(DataInterface))
4434       Иначе
4436         Вызывает TemplateParameterOverrides.Add(UserVariable, ArchetypeValue)
4442 Вызывает SynchronizeWithSourceSystem()
```

<a id="sym-369893"></a>

## UNiagaraComponent::GetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4447 · function

```
ENiagaraAgeUpdateMode UNiagaraComponent::GetAgeUpdateMode() const
```

AST · строки 4447–4450

```
4449 Возвращает AgeUpdateMode
```

<a id="sym-369894"></a>

## UNiagaraComponent::SetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4452 · function

```
void UNiagaraComponent::SetAgeUpdateMode(ENiagaraAgeUpdateMode InAgeUpdateMode)
```

Выполняет присваивание AgeUpdateMode из InAgeUpdateMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4452–4455

```
4454 Записывает в AgeUpdateMode значение InAgeUpdateMode
```

<a id="sym-369895"></a>

## UNiagaraComponent::GetDesiredAge

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4457 · function

```
float UNiagaraComponent::GetDesiredAge() const
```

AST · строки 4457–4460

```
4459 Возвращает DesiredAge
```

<a id="sym-369896"></a>

## UNiagaraComponent::SetDesiredAge

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4462 · function

```
void UNiagaraComponent::SetDesiredAge(float InDesiredAge)
```

AST · строки 4462–4466

```
4464 Записывает в DesiredAge значение InDesiredAge
4465 Записывает в bIsSeeking значение false
```

<a id="sym-369897"></a>

## UNiagaraComponent::SeekToDesiredAge

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4468 · function

```
void UNiagaraComponent::SeekToDesiredAge(float InDesiredAge)
```

AST · строки 4468–4472

```
4470 Записывает в DesiredAge значение InDesiredAge
4471 Записывает в bIsSeeking значение true
```

<a id="sym-369898"></a>

## UNiagaraComponent::SetCanRenderWhileSeeking

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4474 · function

```
void UNiagaraComponent::SetCanRenderWhileSeeking(bool bInCanRenderWhileSeeking)
```

Выполняет присваивание bCanRenderWhileSeeking из bInCanRenderWhileSeeking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4474–4477

```
4476 Записывает в bCanRenderWhileSeeking значение bInCanRenderWhileSeeking
```

<a id="sym-369899"></a>

## UNiagaraComponent::GetSeekDelta

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4479 · function

```
float UNiagaraComponent::GetSeekDelta() const
```

AST · строки 4479–4482

```
4481 Возвращает SeekDelta
```

<a id="sym-369900"></a>

## UNiagaraComponent::SetSeekDelta

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4484 · function

```
void UNiagaraComponent::SetSeekDelta(float InSeekDelta)
```

Выполняет присваивание SeekDelta из InSeekDelta. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4484–4487

```
4486 Записывает в SeekDelta значение InSeekDelta
```

<a id="sym-369901"></a>

## UNiagaraComponent::GetLockDesiredAgeDeltaTimeToSeekDelta

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4489 · function

```
bool UNiagaraComponent::GetLockDesiredAgeDeltaTimeToSeekDelta() const
```

AST · строки 4489–4492

```
4491 Возвращает bLockDesiredAgeDeltaTimeToSeekDelta
```

<a id="sym-369902"></a>

## UNiagaraComponent::SetLockDesiredAgeDeltaTimeToSeekDelta

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4494 · function

```
void UNiagaraComponent::SetLockDesiredAgeDeltaTimeToSeekDelta(bool bLock)
```

Выполняет присваивание bLockDesiredAgeDeltaTimeToSeekDelta из bLock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4494–4497

```
4496 Записывает в bLockDesiredAgeDeltaTimeToSeekDelta значение bLock
```

<a id="sym-369903"></a>

## UNiagaraComponent::GetMaxSimTime

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4499 · function

```
float UNiagaraComponent::GetMaxSimTime() const
```

AST · строки 4499–4502

```
4501 Возвращает MaxSimTime
```

<a id="sym-369904"></a>

## UNiagaraComponent::SetMaxSimTime

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4504 · function

```
void UNiagaraComponent::SetMaxSimTime(float InMaxTime)
```

Выполняет присваивание MaxSimTime из InMaxTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4504–4507

```
4506 Записывает в MaxSimTime значение InMaxTime
```

<a id="sym-369905"></a>

## UNiagaraComponent::SetAutoDestroy

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4509 · function

```
void UNiagaraComponent::SetAutoDestroy(bool bInAutoDestroy)
```

AST · строки 4509–4515

```
4511 Если (ensureMsgf(!bInAutoDestroy || (PoolingMethod == ENCPoolMethod::None), TEXT("Attempting to set AutoDestroy on a pooled component!  Component(%s) Asset(%s)"), *GetFullName(), GetAsset() != nullptr ? *GetAsset()->GetPathName() : TEXT("None")))
4513   Записывает в bAutoDestroy значение bInAutoDestroy
```

<a id="sym-369906"></a>

## UNiagaraComponent::GetSystemInstance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4517 · function

```
FNiagaraSystemInstance * UNiagaraComponent::GetSystemInstance() const
```

AST · строки 4517–4520

```
4519 Возвращает SystemInstanceController ? SystemInstanceController->GetSystemInstance_Unsafe() : nullptr
```

<a id="sym-369907"></a>

## UNiagaraComponent::SetPreviewLODDistance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4522 · function

```
void UNiagaraComponent::SetPreviewLODDistance(bool bInEnablePreviewLODDistance,float InPreviewLODDistance,float InPreviewMaxDistance)
```

AST · строки 4522–4538

```
4524 Записывает в bEnablePreviewLODDistance значение bInEnablePreviewLODDistance
4525 Записывает в PreviewLODDistance значение InPreviewLODDistance
4527 Если (SystemInstanceController)
4529   Если (bEnablePreviewLODDistance)
4531     Вызывает SystemInstanceController->SetLODDistance(PreviewLODDistance, InPreviewMaxDistance, true)
4533   Иначе
4535     Вызывает SystemInstanceController->ClearLODDistance()
```

<a id="sym-369908"></a>

## UNiagaraComponent::SetSimCache

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4540 · function

```
void UNiagaraComponent::SetSimCache(UNiagaraSimCache * InSimCache,bool bResetSystem)
```

AST · строки 4540–4551

```
4542 Объявляет — const bool bForceReset = IsActive() && SimCache ? SimCache->GetAttributeCaptureMode() != ENiagaraSimCacheAttributeCaptureMode::All : false;
4544 Записывает в SimCache значение InSimCache
4545 Вызывает UpdateInstanceSoloMode()
4547 Если (bResetSystem || bForceReset)
4549   Вызывает ReinitializeSystem()
```

<a id="sym-369909"></a>

## UNiagaraComponent::GetSimCache

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4553 · function

```
UNiagaraSimCache * UNiagaraComponent::GetSimCache() const
```

AST · строки 4553–4556

```
4555 Возвращает SimCache
```

<a id="sym-369910"></a>

## UNiagaraComponent::CreateSceneComponentUtils

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4558 · function

```
INiagaraSceneComponentUtils * UNiagaraComponent::CreateSceneComponentUtils()
```

AST · строки 4558–4565

```
4560 Если (CreateSceneComponentUtilsFunction != nullptr)
4562   Возвращает CreateSceneComponentUtilsFunction()
4564 Возвращает new FNiagaraActorSceneComponentUtils(this)
```

<a id="sym-369911"></a>

## UNiagaraComponent::SetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4567 · function

```
void UNiagaraComponent::SetAllowScalability(bool bAllow)
```

AST · строки 4567–4581

```
4569 Записывает в bAllowScalability значение bAllow
4570 Если (bAllow)
4572   Если ( IsActive() )
4574     Вызывает RegisterWithScalabilityManager()
4577 Иначе
4579   Вызывает UnregisterWithScalabilityManager()
```

<a id="sym-369912"></a>

## UNiagaraComponent::GetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4583 · function

```
bool UNiagaraComponent::GetAllowScalability() const
```

AST · строки 4583–4586

```
4585 Возвращает bAllowScalability
```

<a id="sym-369913"></a>

## UNiagaraComponent::SetForceLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4589 · function

```
void UNiagaraComponent::SetForceLocalPlayerEffect(bool bIsPlayerEffect)
```

AST · строки 4589–4593

```
4591 Записывает в bForceLocalPlayerEffect значение bIsPlayerEffect
4592 Вызывает ResolveOwnerAllowsScalability()
```

<a id="sym-369914"></a>

## UNiagaraComponent::GetForceLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4595 · function

```
bool UNiagaraComponent::GetForceLocalPlayerEffect() const
```

AST · строки 4595–4598

```
4597 Возвращает bForceLocalPlayerEffect
```

<a id="sym-369915"></a>

## UNiagaraComponent::PostLoadNormalizeOverrideNames

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4602 · function

```
void UNiagaraComponent::PostLoadNormalizeOverrideNames()
```

AST · строки 4602–4616

```
4604 Объявляет — TMap<FName, bool> ValueMap;
4605 Перебор — for (TPair<FName, bool> Pair : EditorOverridesValue_DEPRECATED)
4607   Объявляет — FString ValueNameString = Pair.Key.ToString();
4608   Если (ValueNameString.StartsWith(TEXT("User.")))
4610     Записывает в ValueNameString значение ValueNameString.RightChop(5)
4613   Вызывает ValueMap.Add(FName(*ValueNameString), Pair.Value)
4615 Записывает в EditorOverridesValue_DEPRECATED значение ValueMap
```

<a id="sym-369916"></a>

## UNiagaraComponent::SetAsset

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4620 · function

```
void UNiagaraComponent::SetAsset(UNiagaraSystem * InAsset,bool bResetExistingOverrideParameters)
```

AST · строки 4620–4697

```
4622 Если (Asset == InAsset)
4624   Завершает вызов без значения
4627 Если (FNiagaraUtilities::LogVerboseWarnings())
4629   Если ( PoolingMethod != ENCPoolMethod::None )
4631     Вызывает UE_LOGF(LogNiagara, Warning, "SetAsset called on pooled component '%ls' Before '%ls' New '%ls', pleased fix calling code to not do this.", *GetFullNameSafe(this), *GetFullNameSafe(Asset), * GetFullNameSafe(InAsset))
4635 Ветка препроцессора — #if WITH_EDITOR
4636   Если (Asset != nullptr && AssetExposedParametersChangedHandle.IsValid())
4638     Вызывает Asset->GetExposedParameters().RemoveOnChangedHandler(AssetExposedParametersChangedHandle)
4639     Вызывает AssetExposedParametersChangedHandle.Reset()
4643 Вызывает DestroyCullProxy()
4644 Вызывает UnregisterWithScalabilityManager()
4646 Объявляет — const bool bWasActive = SystemInstanceController && SystemInstanceController->GetRequestedExecutionState() == ENiagaraExecutionState::Active;
4648 Вызывает DestroyInstanceNotComponent()
4651 Записывает в Asset значение InAsset
4653 Ветка препроцессора — #if WITH_EDITOR
4654   Если (Asset != nullptr && bResetExistingOverrideParameters)
4657     Вызывает OverrideParameters.Empty()
4658     Вызывает InstanceParameterOverrides.Empty()
4661   Вызывает SynchronizeWithSourceSystem()
4662   Если (Asset != nullptr)
4664     Записывает в AssetExposedParametersChangedHandle значение Asset->GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraComponent::AssetExposedParametersChanged))
4667   Ветка препроцессора — #else
4668     Если (Asset != nullptr)
4670       Вызывает CopyParametersFromAsset(bResetExistingOverrideParameters)
4671       Вызывает OverrideParameters.Rebind()
4675 Если ( Asset )
4678   Записывает в CastShadow значение Asset->bOverrideCastShadow ? Asset->bCastShadow : CastShadow
4679   Записывает в bReceivesDecals значение Asset->bOverrideReceivesDecals ? Asset->bReceivesDecals : bReceivesDecals
4681   Записывает в bRenderCustomDepth значение Asset->bOverrideRenderCustomDepth ? Asset->bRenderCustomDepth : bRenderCustomDepth
4682   Записывает в CustomDepthStencilWriteMask значение Asset->bOverrideCustomDepthStencilValue ? Asset->CustomDepthStencilWriteMask : CustomDepthStencilWriteMask
4683   Записывает в CustomDepthStencilValue значение Asset->bOverrideCustomDepthStencilWriteMask ? Asset->CustomDepthStencilValue : CustomDepthStencilValue
4685   Записывает в TranslucencySortPriority значение Asset->bOverrideTranslucencySortPriority ? Asset->TranslucencySortPriority : TranslucencySortPriority
4686   Записывает в TranslucencySortDistanceOffset значение Asset->bOverrideTranslucencySortDistanceOffset ? Asset->TranslucencySortDistanceOffset : TranslucencySortDistanceOffset
4689   Если ( IsRegistered() )
4691     Если (bAutoActivate || bWasActive)
4693       Вызывает Activate()
```

<a id="sym-369917"></a>

## UNiagaraComponent::SetOcclusionQueryMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4699 · function

```
void UNiagaraComponent::SetOcclusionQueryMode(ENiagaraOcclusionQueryMode Mode)
```

AST · строки 4699–4706

```
4701 Если (Mode != OcclusionQueryMode)
4703   Записывает в OcclusionQueryMode значение Mode
4704   Вызывает MarkRenderStateDirty()
```

<a id="sym-369918"></a>

## UNiagaraComponent::SetForceSolo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4708 · function

```
void UNiagaraComponent::SetForceSolo(bool bInForceSolo)
```

AST · строки 4708–4715

```
4710 Если (bForceSolo != bInForceSolo)
4712   Записывает в bForceSolo значение bInForceSolo
4713   Вызывает UpdateInstanceSoloMode()
```

<a id="sym-369919"></a>

## UNiagaraComponent::RequiresSoloMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4717 · function

```
bool UNiagaraComponent::RequiresSoloMode() const
```

AST · строки 4717–4721

```
4720 Возвращает bForceSolo || SimCache != nullptr || !FMath::IsNearlyEqual(CustomTimeDilation, 1.0f) || (Asset && Asset->HasFixedTickDelta()) || (ParameterCollectionOverrides.Num() > 0) || bAwaitingActivationDueToNotReady
```

<a id="sym-369920"></a>

## UNiagaraComponent::UpdateInstanceSoloMode

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4723 · function

```
void UNiagaraComponent::UpdateInstanceSoloMode()
```

AST · строки 4723–4735

```
4725 Объявляет — const bool bRequireSoloMode = RequiresSoloMode();
4726 Если (SystemInstanceController)
4728   Вызывает SystemInstanceController->SetForceSolo(bRequireSoloMode)
4731 Если (IsActive())
4733   Вызывает SetComponentTickEnabled(bRequireSoloMode)
```

<a id="sym-369921"></a>

## UNiagaraComponent::GetReadinessSettings

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4737 · function

```
const FNiagaraReadinessSettings & UNiagaraComponent::GetReadinessSettings() const
```

Границы Ctags · строки 4737–4746

```
4739 Если (UNiagaraSystem* Sys = GetAsset())
4741   Возвращает Sys->GetReadinessSettings()
4744 Объявляет — static FNiagaraReadinessSettings Dummy;
4745 Возвращает Dummy
```

<a id="sym-369922"></a>

## UNiagaraComponent::GetHighestEmitterImportance

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4748 · function

```
ENiagaraEmitterImportance UNiagaraComponent::GetHighestEmitterImportance() const
```

AST · строки 4748–4755

```
4750 Если (UNiagaraSystem* Sys = GetAsset())
4752   Возвращает Sys->GetHighestEmitterImportance()
4754 Возвращает ENiagaraEmitterImportance::Low
```

<a id="sym-369923"></a>

## UNiagaraComponent::CheckEmitterPSOStillRunning

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4757 · function

```
bool UNiagaraComponent::CheckEmitterPSOStillRunning() const
```

AST · строки 4757–4787

```
4759 Если (UNiagaraSystem* Sys = GetAsset())
4761   Объявляет — FMaterialInterfacePSOPrecacheParamsList PSOPrecacheList;
4762   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : Sys->GetEmitterHandles())
4764     Если (EmitterHandle.GetIsEnabled())
4766       Если (FVersionedNiagaraEmitterData* Data = EmitterHandle.GetEmitterData())
4768         Если (Data->Importance == ENiagaraEmitterImportance::Critical)
4770           Вызывает EmitterHandle.ForEachEnabledRendererWithIndex([&PSOPrecacheList](const UNiagaraRendererProperties* Properties, int32) { Properties->CollectPSOPrecacheData(nullptr, PSOPrecacheList); })
4778   Перебор — for (FMaterialInterfacePSOPrecacheParams& PSOPrecacheParams : PSOPrecacheList)
4780     Если (Sys->IsLoadingPSOCache(PSOPrecacheParams.MaterialInterface))
4782       Возвращает true
4786 Возвращает false
```

<a id="sym-369924"></a>

## UNiagaraComponent::CheckEmitterPSOStillRunning::__anon228e0f081302

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4771 · function

```
UNiagaraComponent::CheckEmitterPSOStillRunning::__anon228e0f081302(const UNiagaraRendererProperties* Properties, int32)
```

Лямбда AST · строки 4771–4773

```
4770 Захват лямбды — [&PSOPrecacheList]
4772 Вызывает Properties->CollectPSOPrecacheData(nullptr, PSOPrecacheList)
```

<a id="sym-369925"></a>

## UNiagaraComponent::CheckPSOCacheIsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4789 · function

```
bool UNiagaraComponent::CheckPSOCacheIsReadyToRun()
```

AST · строки 4789–4823

```
4791 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
4792   Объявляет — const FNiagaraReadinessSettings& ReadinessSettings = GetReadinessSettings();
4793   Объявляет — ENiagaraEmitterImportance EmitterImportance = GetHighestEmitterImportance();
4794   Объявляет — bool bDelayIfPSONotReady = ReadinessSettings.PSOPrecacheSettings.DelayMode == ENiagaraSystemPSOPrecachingDelayMode::DelayActivation;
4795   Объявляет — bool bPrecachePSOs = bDelayIfPSONotReady || ReadinessSettings.PSOPrecacheSettings.PrecachingTime == ENiagaraPSOPrecachingTime::OnActivated || EmitterImportance == ENiagaraEmitterImportance::Critical;
4796   Если (bPrecachePSOs)
4798     Вызывает PrecachePSOs()
4801     Если (bDelayIfPSONotReady && IsPSOPrecaching())
4803       Объявляет — EPSOPrecachePriority PSOPrecachePriorityBoost = ReadinessSettings.PSOPrecacheSettings.GetPriorityBoost();
4804       Если (GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate && CheckPSOPrecachingAndBoostPriority(PSOPrecachePriorityBoost))
4806         Вызывает UE_LOGF(LogNiagara, Verbose, "Skipping Niagara Activation for UNiagaraComponent %ls (%ls) (UNiagaraSystem PSOs are still compiling)", *GetFullName(), *GetFullNameSafe(Asset))
4807         Возвращает false
4811     Иначе
4811       Если (EmitterImportance == ENiagaraEmitterImportance::Critical)
4813         Если (GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate && CheckEmitterPSOStillRunning())
4815           Вызывает UE_LOGF(LogNiagara, Verbose, "Skipping Niagara Activation for UNiagaraComponent %ls (%ls) (PSOs are still compiling for critical emitters)", *GetFullName(), *GetFullNameSafe(Asset))
4816           Возвращает false
4822 Возвращает true
```

<a id="sym-369926"></a>

## UNiagaraComponent::PrecachePSOs

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4825 · function

```
void UNiagaraComponent::PrecachePSOs()
```

AST · строки 4825–4830

```
4828 Вызывает PrecacheAssetPSOs(Asset)
4829 Вызывает Super::PrecachePSOs()
```

<a id="sym-369927"></a>

## UNiagaraComponent::SetGpuComputeDebug

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4832 · function

```
void UNiagaraComponent::SetGpuComputeDebug(bool bEnableDebug)
```

AST · строки 4832–4842

```
4834 Если (bEnableGpuComputeDebug != bEnableDebug)
4836   Записывает в bEnableGpuComputeDebug значение bEnableDebug
4837   Если (SystemInstanceController.IsValid())
4839     Вызывает SystemInstanceController->SetGpuComputeDebug(bEnableGpuComputeDebug != 0)
```

<a id="sym-369928"></a>

## UNiagaraComponent::SetCustomTimeDilation

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4844 · function

```
void UNiagaraComponent::SetCustomTimeDilation(float Dilation)
```

AST · строки 4844–4851

```
4846 Если ( !FMath::IsNearlyEqual(CustomTimeDilation, Dilation) )
4848   Записывает в CustomTimeDilation значение Dilation
4849   Вызывает UpdateInstanceSoloMode()
```

<a id="sym-369929"></a>

## UNiagaraComponent::SetAutoAttachmentParameters

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4853 · function

```
void UNiagaraComponent::SetAutoAttachmentParameters(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule)
```

AST · строки 4853–4860

```
4855 Записывает в AutoAttachParent значение Parent
4856 Записывает в AutoAttachSocketName значение SocketName
4857 Записывает в AutoAttachLocationRule значение LocationRule
4858 Записывает в AutoAttachRotationRule значение RotationRule
4859 Записывает в AutoAttachScaleRule значение ScaleRule
```

<a id="sym-369930"></a>

## UNiagaraComponent::CancelAutoAttachment

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponent.cpp, строка 4863 · function

```
void UNiagaraComponent::CancelAutoAttachment(bool bDetachFromParent)
```

AST · строки 4863–4885

```
4865 Если (bAutoManageAttachment)
4867   Если (bDidAutoAttach)
4870     Вызывает SetRelativeLocation_Direct(SavedAutoAttachRelativeLocation)
4871     Вызывает SetRelativeRotation_Direct(SavedAutoAttachRelativeRotation)
4872     Вызывает SetRelativeScale3D_Direct(SavedAutoAttachRelativeScale3D)
4873     Записывает в bDidAutoAttach значение false
4876   Если (bDetachFromParent)
4878     Объявляет — UWorld* World = GetWorld();
4879     Если (!World || World->IsGameWorld())
4881       Вызывает DetachFromComponent(FDetachmentTransformRules(EDetachmentRule::KeepRelative, /*bCallModify=*/ false))
```

<a id="sym-369931"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraLeakDetector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-369932"></a>

## NiagaraComponentLeakDetectorPrivate::AddLeakWarning

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.cpp, строка 80 · function

```
void NiagaraComponentLeakDetectorPrivate::AddLeakWarning(UWorld * World,FName MessageKey,const FString & Message)
```

AST · строки 80–92

```
82 Вызывает UE_LOGF(LogNiagaraLeakDetector, Warning, "%ls", *Message)
83 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
84   Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
86     Если (FNiagaraDebugHud* DebugHud = WorldManager->GetNiagaraDebugHud())
88       Вызывает DebugHud->AddMessage(MessageKey, FNiagaraDebugMessage(ENiagaraDebugMessageType::Warning, Message, GDebugMessageTime))
```

<a id="sym-369933"></a>

## NiagaraComponentLeakDetectorPrivate::ReportLeak

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.cpp, строка 94 · function

```
void NiagaraComponentLeakDetectorPrivate::ReportLeak(EReportLeakType ReportLeakType,UWorld * World,FName SystemName,FNiagaraComponentLeakDetector::FSystemData & SystemData)
```

AST · строки 94–140

```
96 Объявляет — using namespace NiagaraComponentLeakDetectorPrivate;
98 Если (int32(ReportLeakType) == GReportTotalLeaks)
100   Если (!SystemData.bTotalHasWarned)
102     Если (SystemData.TotalShrinkCounter == 0 && SystemData.TotalGrowthCounter >= GGrowthCountThreshold)
104       Записывает в SystemData.bTotalHasWarned значение true
105       Вызывает AddLeakWarning(World, SystemName, FString::Printf(TEXT("Potential componment leak System(%s) (Total:%d), please investigate."), *SystemName.ToString(), SystemData.TotalPrevCount))
108   Иначе
108     Если (!SystemData.bTotalFalseWarning && (SystemData.TotalShrinkCounter > 0))
110       Записывает в SystemData.bTotalFalseWarning значение true
111       Вызывает AddLeakWarning(World, SystemName, FString::Printf(TEXT("Potential invalid component leak reported for System(%s) (Total:%d)."), *SystemName.ToString(), SystemData.TotalPrevCount))
115 Если (int32(ReportLeakType) == GReportActiveLeaks)
117   Если (!SystemData.bActiveHasWarned)
119     Если (SystemData.ActiveShrinkCounter == 0 && SystemData.ActiveGrowthCounter >= GGrowthCountThreshold)
121       Записывает в SystemData.bActiveHasWarned значение true
122       Вызывает AddLeakWarning(World, SystemName, FString::Printf(TEXT("Potential Active Component leak System(%s) (Active:%d), please investigate."), *SystemName.ToString(), SystemData.ActivePrevCount))
125   Иначе
125     Если (!SystemData.bActiveFalseWarning && (SystemData.ActiveShrinkCounter > 0))
127       Записывает в SystemData.bActiveFalseWarning значение true
128       Вызывает AddLeakWarning(World, SystemName, FString::Printf(TEXT("Potential invalid active component leak reported for System(%s) (Active: %d)."), *SystemName.ToString(), SystemData.ActivePrevCount))
132 Если ( int32(ReportLeakType) == GReportScalabilityIssues )
134   Если (!SystemData.bScalabilityHasWarned && SystemData.ScalabilityAllowedActiveExecState > 0 && SystemData.ScalabilityMaxActiveExecState > SystemData.ScalabilityAllowedActiveExecState )
136     Записывает в SystemData.bScalabilityHasWarned значение true
137     Вызывает AddLeakWarning(World, SystemName, FString::Printf(TEXT("Scalability instance count limit blown for System(%s) (Active: %d) (Limit: %d)."), *SystemName.ToString(), SystemData.ScalabilityMaxActiveExecState, SystemData.ScalabilityAllowedActiveExecState))
```

<a id="sym-369934"></a>

## FNiagaraComponentLeakDetector::Tick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.cpp, строка 143 · function

```
void FNiagaraComponentLeakDetector::Tick(UWorld * World)
```

AST · строки 143–215

```
145 Объявляет — using namespace NiagaraComponentLeakDetectorPrivate;
147 Если (!GEnabled)
149   Завершает вызов без значения
152 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
153 Если (CurrentTime < NextUpdateTime)
155   Завершает вызов без значения
157 Записывает в NextUpdateTime значение CurrentTime + double(GTickDeltaSeconds)
159 Цикл — for (TObjectIterator<UNiagaraComponent> ComponentIt; ComponentIt; ++ComponentIt)
161   Объявляет — UNiagaraComponent* Component = *ComponentIt;
162   Объявляет — UNiagaraSystem* System = Component ? Component->GetAsset() : nullptr;
163   Если (!System)
165     Переходит к следующей итерации — continue;
168   Если ( Component->GetWorld() != World || Component->PoolingMethod == ENCPoolMethod::FreeInPool)
170     Переходит к следующей итерации — continue;
173   Объявляет — const FName SystemName = System->GetFName();
174   Объявляет — FSystemData* SystemData = PerSystemData.Find(SystemName);
175   Если (!SystemData)
177     Объявляет — UNiagaraEffectType* EffectType = System->GetEffectType();
179     Записывает в SystemData значение &PerSystemData.Add(SystemName)
180     Записывает в SystemData->ScalabilityAllowedActiveExecState значение EffectType ? EffectType->GetActiveSystemScalabilitySettings().MaxSystemInstances : 0
183   Объявляет — const bool bIsComponentActive = Component->IsActive();
184   Объявляет — const bool bIsExecutionActive = bIsComponentActive && (Component->GetExecutionState() == ENiagaraExecutionState::Active);
186   Обновляет SystemData->TotalCurrCount операцией += с 1
187   Обновляет SystemData->ActiveCurrCount операцией += с bIsComponentActive ? 1 : 0
188   Обновляет SystemData->ScalabilityCurrActiveExecState операцией += с bIsExecutionActive ? 1 : 0
191 Цикл — for (auto SystemDataIt=PerSystemData.CreateIterator(); SystemDataIt; ++SystemDataIt)
193   Объявляет — const FName SystemName = SystemDataIt.Key();
194   Объявляет — FSystemData& SystemData = SystemDataIt.Value();
197   Обновляет SystemData.TotalGrowthCounter операцией += с SystemData.TotalCurrCount > SystemData.TotalPrevCount ? 1 : 0
198   Обновляет SystemData.TotalShrinkCounter операцией += с SystemData.TotalCurrCount < SystemData.TotalPrevCount ? 1 : 0
199   Записывает в SystemData.TotalPrevCount значение SystemData.TotalCurrCount
200   Записывает в SystemData.TotalCurrCount значение 0
203   Обновляет SystemData.ActiveGrowthCounter операцией += с SystemData.ActiveCurrCount > SystemData.ActivePrevCount ? 1 : 0
204   Обновляет SystemData.ActiveShrinkCounter операцией += с SystemData.ActiveCurrCount < SystemData.ActivePrevCount ? 1 : 0
205   Записывает в SystemData.ActivePrevCount значение SystemData.ActiveCurrCount
206   Записывает в SystemData.ActiveCurrCount значение 0
209   Записывает в SystemData.ScalabilityMaxActiveExecState значение FMath::Max(SystemData.ScalabilityMaxActiveExecState, SystemData.ScalabilityCurrActiveExecState)
210   Записывает в SystemData.ScalabilityCurrActiveExecState значение 0
213   Вызывает ReportLeak(EReportLeakType::Immediate, World, SystemName, SystemData)
```

<a id="sym-369935"></a>

## FNiagaraComponentLeakDetector::ReportLeaks

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.cpp, строка 217 · function

```
void FNiagaraComponentLeakDetector::ReportLeaks(UWorld * World)
```

AST · строки 217–232

```
219 Объявляет — using namespace NiagaraComponentLeakDetectorPrivate;
221 Если (!GEnabled || GGCReport == 0)
223   Завершает вызов без значения
226 Цикл — for (auto SystemDataIt=PerSystemData.CreateIterator(); SystemDataIt; ++SystemDataIt)
228   Объявляет — const FName SystemName = SystemDataIt.Key();
229   Объявляет — FSystemData& SystemData = SystemDataIt.Value();
230   Вызывает ReportLeak(EReportLeakType::PostGC, World, SystemName, SystemData)
```

<a id="sym-369936"></a>

## FNiagaraComponentLeakDetector::Tick

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.h, строка 39 · prototype

```
void FNiagaraComponentLeakDetector::Tick(UWorld * World)
```

[Разбор связанной реализации](symbols-0370.md#sym-369934)

<a id="sym-369937"></a>

## FNiagaraComponentLeakDetector::ReportLeaks

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentLeakDetector.h, строка 40 · prototype

```
void FNiagaraComponentLeakDetector::ReportLeaks(UWorld * World)
```

[Разбор связанной реализации](symbols-0370.md#sym-369935)

<a id="sym-369938"></a>

## DumpPooledWorldNiagaraNiagaraSystemInfo

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 52 · function

```
void DumpPooledWorldNiagaraNiagaraSystemInfo(UWorld * World)
```

AST · строки 52–59

```
54 Вызывает check(World)
55 Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
57   Вызывает WorldManager->GetComponentPool()->Dump()
```

<a id="sym-369939"></a>

## FNCPool::Cleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 67 · function

```
void FNCPool::Cleanup()
```

AST · строки 67–82

```
69 Перебор — for (FNCPoolElement& Elem : FreeElements)
71   Если (Elem.Component)
73     Записывает в Elem.Component->PoolingMethod значение ENCPoolMethod::None
74     Вызывает Elem.Component->DestroyComponent()
76   Иначе
78     Вызывает UE_LOGF(LogNiagara, Error, "Free element in the NiagaraComponentPool was null. Someone must be keeping a reference to a NC that has been freed to the pool and then are manually destroying it.")
81 Вызывает FreeElements.Empty()
```

<a id="sym-369940"></a>

## FNCPool::Acquire

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 84 · function

```
UNiagaraComponent * FNCPool::Acquire(UWorld * World,UNiagaraSystem * Template,ENCPoolMethod PoolingMethod,bool bForceNew)
```

AST · строки 84–123

```
86 Вызывает check(GbEnableNiagaraSystemPooling)
87 Вызывает check(PoolingMethod != ENCPoolMethod::None)
89 Объявляет — FNCPoolElement RetElem;
90 Цикл с условием — while (FreeElements.Num() && !bForceNew)//Loop until we pop a valid free element or we're empty.
92   Записывает в RetElem значение FreeElements.Pop(EAllowShrinking::No)
93   Если (!RetElem.Component || !IsValidChecked(RetElem.Component.Get()))
96     Вызывает UE_LOGF(LogNiagara, Warning, "Pooled NC has been destroyed or is pending kill! Possibly via a DestroyComponent() call. You should not destroy pooled components manually. \nJust deactivate them and allow them to destroy themselves or be reclaimed by the pool. | NC: %p |\t System: %ls", RetElem.Component.Get(), *Template->GetFullName())
97     Записывает в RetElem значение FNCPoolElement()
99   Иначе
101     Вызывает check(RetElem.Component->GetAsset() == Template)
102     Вызывает RetElem.Component->OnPooledReuse(World)
103     Выходит из ближайшего цикла или switch — break;
107 Если (RetElem.Component == nullptr)
110   Объявляет — AActor* OuterActor = World->GetWorldSettings();
111   Объявляет — UObject* OuterObject = OuterActor ? static_cast<UObject*>(OuterActor) : static_cast<UObject*>(World);
113   Вызывает RetElem.Component.Reset(NewObject<UNiagaraComponent>(OuterObject))
114   Вызывает RetElem.Component->SetAutoDestroy(false)
115   Записывает в RetElem.Component->bAutoActivate значение false
116   Вызывает RetElem.Component->SetVisibleInRayTracing(false)
117   Вызывает RetElem.Component->SetAsset(Template)
120 Записывает в RetElem.Component->PoolingMethod значение PoolingMethod
122 Возвращает RetElem.Component.Get()
```

<a id="sym-369941"></a>

## FNCPool::Reclaim

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 125 · function

```
void FNCPool::Reclaim(UNiagaraComponent * Component,const double CurrentTimeSeconds)
```

AST · строки 125–170

```
127 Вызывает check(Component)
128 Вызывает check(Component->GetAsset())
131 Если (GbEnableNiagaraSystemPooling != 0 && FreeElements.Num() < (int32)Component->GetAsset()->MaxPoolSize && Component->GetWorld()->bIsTearingDown == false)
133   Вызывает Component->DeactivateImmediate()
135   Вызывает Component->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
136   Вызывает Component->SetRelativeScale3D(FVector(1.f))
137   Вызывает Component->SetAbsolute()
138   Вызывает Component->SetCastShadow(false)
140   Если (GNiagaraKeepPooledComponentsRegistered)
143     Вызывает Component->SetVisibility(false)
145   Иначе
147     Вызывает Component->UnregisterComponent()
153   Вызывает Component->SetCullDistance(FLT_MAX)
155   Если (!IsValidChecked(Component) || Component->IsUnreachable())
157     Вызывает UE_LOGF(LogNiagara, Warning, "Component is pending kill or unreachable when reclaimed Component(%p %ls)", Component, *Component->GetFullName())
158     Завершает вызов без значения
161   Записывает в Component->PoolingMethod значение ENCPoolMethod::FreeInPool
162   Вызывает FreeElements.Push(FNCPoolElement(Component, CurrentTimeSeconds))
164 Иначе
167   Записывает в Component->PoolingMethod значение ENCPoolMethod::None
168   Вызывает Component->DestroyComponent()
```

<a id="sym-369942"></a>

## FNCPool::RemoveComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 172 · function

```
bool FNCPool::RemoveComponent(UNiagaraComponent * Component)
```

AST · строки 172–186

```
174 Объявляет — int32 i = 0;
175 Цикл с условием — while (i < FreeElements.Num())
177   Если (FreeElements[i].Component.Get() == Component)
179     Вызывает FreeElements.RemoveAtSwap(i, EAllowShrinking::No)
180     Возвращает true
182   Операция — ++i
185 Возвращает false
```

<a id="sym-369943"></a>

## FNCPool::KillUnusedComponents

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 189 · function

```
void FNCPool::KillUnusedComponents(double KillTime,UNiagaraSystem * Template)
```

AST · строки 189–211

```
191 Объявляет — int32 i = 0;
192 Объявляет — int32 PrimedSize = GNigaraAllowPrimedPools != 0 && Template ? Template->PoolPrimeSize : 0;
193 Цикл с условием — while (i < FreeElements.Num() && FreeElements.Num() > PrimedSize)//Don't free below the primed size
195   Если (FreeElements[i].LastUsedTime < KillTime)
197     Если (UNiagaraComponent* Component = FreeElements[i].Component.Get())
199       Записывает в Component->PoolingMethod значение ENCPoolMethod::None
200       Вызывает Component->DestroyComponent()
203     Вызывает FreeElements.RemoveAtSwap(i, EAllowShrinking::No)
205   Иначе
207     Операция — ++i
210 Вызывает FreeElements.Shrink()
```

<a id="sym-369944"></a>

## UNiagaraComponentPool::Enabled

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 215 · function

```
bool UNiagaraComponentPool::Enabled()
```

Результат определяет оператор != для левого операнда GbEnableNiagaraSystemPooling и правого операнда 0.

AST · строки 215–218

```
217 Возвращает GbEnableNiagaraSystemPooling != 0
```

<a id="sym-369945"></a>

## UNiagaraComponentPool::UNiagaraComponentPool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 220 · function

```
UNiagaraComponentPool::UNiagaraComponentPool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 220–224

```
221 Инициализирует — : Super(ObjectInitializer)
223 Записывает в LastParticleSytemPoolCleanTime значение 0.0
```

<a id="sym-369946"></a>

## UNiagaraComponentPool::~UNiagaraComponentPool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 226 · function

```
UNiagaraComponentPool::~UNiagaraComponentPool()
```

Передаёт управление Cleanup с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает Cleanup(nullptr)
```

<a id="sym-369947"></a>

## UNiagaraComponentPool::Cleanup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 231 · function

```
void UNiagaraComponentPool::Cleanup(UWorld * World)
```

AST · строки 231–259

```
233 Перебор — for (auto& Pool : WorldParticleSystemPools)
235   Объявляет — FNiagaraCrashReporterScope CRScope(Pool.Key.ResolveObjectPtr());
236   Вызывает Pool.Value.Cleanup()
239 Вызывает WorldParticleSystemPools.Empty()
243 Если ( World != nullptr )
245   Если (AWorldSettings* WorldSettings = World->GetWorldSettings(false, false))
247     Объявляет — TArray<UNiagaraComponent*> ActiveComponents;
248     Вызывает WorldSettings->GetComponents(ActiveComponents)
249     Перебор — for (UNiagaraComponent* Comp : ActiveComponents)
251       Если ( (Comp->PoolingMethod == ENCPoolMethod::AutoRelease) || (Comp->PoolingMethod == ENCPoolMethod::ManualRelease) )
253         Записывает в Comp->PoolingMethod значение ENCPoolMethod::None
254         Вызывает Comp->DestroyComponent()
```

<a id="sym-369948"></a>

## UNiagaraComponentPool::ClearPool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 261 · function

```
void UNiagaraComponentPool::ClearPool(UNiagaraSystem * System)
```

AST · строки 261–267

```
263 Если (FNCPool* NCPool = WorldParticleSystemPools.Find(System))
265   Вызывает NCPool->Cleanup()
```

<a id="sym-369949"></a>

## UNiagaraComponentPool::PrimePool

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 269 · function

```
void UNiagaraComponentPool::PrimePool(UNiagaraSystem * Template,UWorld * World)
```

AST · строки 269–367

```
271 Вызывает check(IsInGameThread())
272 Вызывает check(World)
274 Если (!Template)
276   Вызывает UE_LOGF(LogNiagara, Warning, "Attempted UNiagaraComponentPool::PrimePool() with a NULL Template!")
277   Завершает вызов без значения
280 Если (!Template->bFullyLoaded)
282   Завершает вызов без значения
285 Объявляет — const uint32 PrimeCount = FMath::Min(Template->PoolPrimeSize, Template->MaxPoolSize);
286 Если (PrimeCount == 0)
288   Завершает вызов без значения
291 Если (World->bIsTearingDown)
293   Вызывает UE_LOGF(LogNiagara, Warning, "Failed to prime particle pool as we are tearing the world down.")
294   Завершает вызов без значения
297 Если (World->Scene == nullptr)
299   Вызывает UE_LOGF(LogNiagara, Verbose, "Failed to prime particle pool as the world does not have a scene.")
300   Завершает вызов без значения
303 Ветка препроцессора — #if WITH_EDITORONLY_DATA
304   Если (Template->NeedsRequestCompile())
306     Вызывает UE_LOGF(LogNiagara, Verbose, "Failed to prime particle pool as the Niagara System needs to compile.")
307     Завершает вызов без значения
311 Если (Template->IsReadyToRun() == false)
313   Вызывает UE_LOGF(LogNiagara, Verbose, "Failed to prime particle pool as the Niagara System is not ready to run.")
314   Завершает вызов без значения
317 Объявляет — FFXSystemInterface* FXSystemInterface = World->Scene->GetFXSystem();
318 Если (FXSystemInterface)
320   Если (FNiagaraGpuComputeDispatchInterface::Get(FXSystemInterface) == nullptr)
322     Вызывает UE_LOGF(LogNiagara, Verbose, "Failed to prime particle pool as the world does not have a FNiagaraGpuComputeDispatchInterface.")
323     Завершает вызов без значения
326 Иначе
328   Вызывает UE_LOGF(LogNiagara, Verbose, "Failed to prime particle pool as the world does not have an FFXSystem.")
329   Завершает вызов без значения
332 Если (!World->IsGameWorld())
334   Завершает вызов без значения
337 Объявляет — FNiagaraCrashReporterScope CRScope(Template);
339 Если (PrimeCount > 0)
341   Объявляет — FNCPool& Pool = WorldParticleSystemPools.FindOrAdd(Template);
343   Объявляет — uint32 ExistingComponents = Pool.NumComponents();
344   Если (ExistingComponents < PrimeCount)
346     Объявляет — TArray<UNiagaraComponent*> NewComps;
347     Вызывает NewComps.SetNum(PrimeCount - ExistingComponents)
348     Перебор — for (auto& Comp : NewComps)
350       Записывает в Comp значение Pool.Acquire(World, Template, ENCPoolMethod::ManualRelease, true)
351       Ветка препроцессора — #if ENABLE_NC_POOL_DEBUGGING
352         Вызывает InUseComponents_Manual.Add(Comp)
354       Вызывает Comp->InitializeSystem()
356       Если (GNiagaraKeepPooledComponentsRegistered)
358         Вызывает Comp->RegisterComponentWithWorld(World)
361     Перебор — for (auto& Comp : NewComps)
363       Вызывает Comp->ReleaseToPool()
```

<a id="sym-369950"></a>

## UNiagaraComponentPool::CreateWorldParticleSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 369 · function

```
UNiagaraComponent * UNiagaraComponentPool::CreateWorldParticleSystem(UNiagaraSystem * Template,UWorld * World,ENCPoolMethod PoolingMethod)
```

AST · строки 369–430

```
371 Вызывает check(IsInGameThread())
372 Вызывает check(World)
373 Если (!Template)
375   Вызывает UE_LOGF(LogNiagara, Warning, "Attempted CreateWorldParticleSystem() with a NULL Template!")
376   Возвращает nullptr
379 Если (World->bIsTearingDown)
381   Вызывает UE_LOGF(LogNiagara, Warning, "Failed to create pooled particle system as we are tearing the world down.")
382   Возвращает nullptr
385 Объявляет — FNiagaraCrashReporterScope CRScope(Template);
387 Объявляет — UNiagaraComponent* Component = nullptr;
388 Если (GbEnableNiagaraSystemPooling != 0)
390   Если (Template->MaxPoolSize > 0)
392     Объявляет — FNCPool& Pool = WorldParticleSystemPools.FindOrAdd(Template);
393     Записывает в Component значение Pool.Acquire(World, Template, PoolingMethod)
394     Ветка препроцессора — #if ENABLE_NC_POOL_DEBUGGING
395       Если (Component != nullptr)
397         Если (PoolingMethod == ENCPoolMethod::AutoRelease)
399           Вызывает InUseComponents_Auto.Add(Component)
401         Иначе
401           Если (ensure(PoolingMethod == ENCPoolMethod::ManualRelease))
403             Вызывает InUseComponents_Manual.Add(Component)
409 Иначе
411   Вызывает WorldParticleSystemPools.Empty()
414 Если (Component == nullptr)
417   Записывает в Component значение NewObject<UNiagaraComponent>(World)
418   Вызывает Component->SetAutoDestroy(true)
419   Записывает в Component->bAutoActivate значение false
420   Вызывает Component->SetAsset(Template)
425   Записывает в Component->PoolingMethod значение PoolingMethod
428 Вызывает check(Component)
429 Возвращает Component
```

<a id="sym-369951"></a>

## UNiagaraComponentPool::ReclaimWorldParticleSystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 433 · function

```
void UNiagaraComponentPool::ReclaimWorldParticleSystem(UNiagaraComponent * Component)
```

AST · строки 433–504

```
435 Вызывает check(IsInGameThread())
437 Объявляет — UNiagaraSystem* Asset = Component->GetAsset();
438 Объявляет — FNiagaraCrashReporterScope CRScope(Asset);
441 Если (!IsValid(Component))
443   Вызывает UE_LOGF(LogNiagara, Log, "Pooled NC has been destroyed! Possibly via a DestroyComponent() call. You should not destroy components set to auto destroy manually. \nJust deactivate them and allow them to destroy themselves or be reclaimed by the pool if pooling is enabled. | NC: %p |\t System: %ls", Component, Asset ? *Asset->GetFullName() : TEXT("(nullptr)"))
444   Завершает вызов без значения
448 Если (GbEnableNiagaraSystemPooling && Asset != nullptr && WorldParticleSystemPools.Num() > 0)
450   Объявляет — const double CurrentTime = Component->GetWorld()->GetTimeSeconds();
453   Если (CurrentTime - LastParticleSytemPoolCleanTime > GNiagaraSystemPoolingCleanTime)
455     Записывает в LastParticleSytemPoolCleanTime значение CurrentTime
456     Перебор — for (auto& Pair : WorldParticleSystemPools)
458       Объявляет — UNiagaraSystem* Template = Pair.Key.ResolveObjectPtr();
459       Вызывает Pair.Value.KillUnusedComponents(CurrentTime - GNiagaraSystemPoolKillUnusedTime, Template)
463   Ветка препроцессора — #if ENABLE_NC_POOL_DEBUGGING
464     Объявляет — bool bWasInList = false;
465     Если (Component->PoolingMethod == ENCPoolMethod::AutoRelease)
467       Записывает в bWasInList значение InUseComponents_Auto.RemoveSingleSwap(Component) > 0
469     Иначе
469       Если (ensure(Component->PoolingMethod == ENCPoolMethod::ManualRelease))
471         Записывает в bWasInList значение InUseComponents_Manual.RemoveSingleSwap(Component) > 0
474     Если (!bWasInList)
476       Вызывает UE_LOGF(LogNiagara, Error, "World Niagara System Pool is reclaiming a component that is not in it's InUse list!")
478     Ветка препроцессора — #else
479       Объявляет — constexpr bool bWasInList = false;
482   Объявляет — FNCPool* NCPool = WorldParticleSystemPools.Find(Asset);
483   Если (!NCPool)
487     Если (!bWasInList)
489       Вызывает UE_LOGF(LogNiagara, Warning, "WorldNC Pool trying to reclaim a system for which it doesn't have a pool! Likely because SetAsset() has been called on this NC. | World: %p | NC: %p | Sys: %ls", Component->GetWorld(), Component, *Component->GetAsset()->GetFullName())
493     Записывает в NCPool значение &WorldParticleSystemPools.Add(Asset)
496   Вызывает NCPool->Reclaim(Component, CurrentTime)
498 Иначе
501   Записывает в Component->PoolingMethod значение ENCPoolMethod::None
502   Вызывает Component->DestroyComponent()
```

<a id="sym-369952"></a>

## UNiagaraComponentPool::PooledComponentDestroyed

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 506 · function

```
void UNiagaraComponentPool::PooledComponentDestroyed(UNiagaraComponent * Component)
```

AST · строки 506–562

```
508 Вызывает check(IsInGameThread())
510 Если (GbEnableNiagaraSystemPooling == false)
512   Завершает вызов без значения
515 Выбор ветви — switch (Component->PoolingMethod)
518   Ветка ENCPoolMethod::FreeInPool
520     Если (UNiagaraSystem* NiagaraSystem = Component->GetAsset())
522       Если (FNCPool* NCPool = WorldParticleSystemPools.Find(NiagaraSystem))
524         Если (!NCPool->RemoveComponent(Component))
527           Ветка препроцессора — #if ENABLE_NC_POOL_DEBUGGING
528             Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponentPool::PooledComponentDestroyed: Component is marked as FreeInPool but does not exist")
533     Выходит из ближайшего цикла или switch — break;
537   Ветка ENCPoolMethod::None
538   Ветка ENCPoolMethod::AutoRelease
539   Ветка ENCPoolMethod::ManualRelease
540   Ветка ENCPoolMethod::ManualRelease_OnComplete
541     Выходит из ближайшего цикла или switch — break;
544   Ветка default
545     Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponentPool::PooledComponentDestroyed: Invalid pooling mode?")
546     Выходит из ближайшего цикла или switch — break;
550 Если (GbEnableNiagaraSystemPoolValidation)
552   Цикл — for (auto it=WorldParticleSystemPools.CreateIterator(); it; ++it)
554     Если (it.Value().RemoveComponent(Component))
556       Вызывает UE_LOGF(LogNiagara, Warning, "UNiagaraComponentPool::PooledComponentDestroyed: Component existed in a pool that it should not be in?")
561 Записывает в Component->PoolingMethod значение ENCPoolMethod::None
```

<a id="sym-369953"></a>

## UNiagaraComponentPool::RemoveComponentsBySystem

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 564 · function

```
void UNiagaraComponentPool::RemoveComponentsBySystem(UNiagaraSystem * System)
```

AST · строки 564–571

```
566 Если ( FNCPool* NCPool = WorldParticleSystemPools.Find(System) )
568   Вызывает NCPool->Cleanup()
569   Вызывает WorldParticleSystemPools.Remove(System)
```

<a id="sym-369954"></a>

## UNiagaraComponentPool::Dump

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentPool.cpp, строка 573 · function

```
void UNiagaraComponentPool::Dump()
```

AST · строки 573–626

```
575 Ветка препроцессора — #if ENABLE_NC_POOL_DEBUGGING
576   Объявляет — FString DumpStr;
578   Объявляет — uint32 TotalMemUsage = 0;
579   Перебор — for (auto& Pair : WorldParticleSystemPools)
581     Объявляет — UNiagaraSystem* System = Pair.Key.ResolveObjectPtr();
582     Объявляет — FNCPool& Pool = Pair.Value;
583     Объявляет — uint32 FreeMemUsage = 0;
584     Перебор — for (FNCPoolElement& Elem : Pool.FreeElements)
586       Если (ensureAlways(Elem.Component))
588         Обновляет FreeMemUsage операцией += с Elem.Component->GetApproxMemoryUsage()
591     Объявляет — uint32 InUseMemUsage = 0;
592     Объявляет — int32 NumInUseAutoComponents = 0;
593     Объявляет — int32 NumInUseManualComponents = 0;
594     Перебор — for (auto WeakComponent : InUseComponents_Auto)
596       Объявляет — UNiagaraComponent* Component = WeakComponent.Get();
597       Если (ensureAlways(Component) && (Component->GetAsset() == System))
599         Обновляет InUseMemUsage операцией += с Component->GetApproxMemoryUsage()
600         Операция — ++NumInUseAutoComponents
603     Перебор — for (auto WeakComponent : InUseComponents_Manual)
605       Объявляет — UNiagaraComponent* Component = WeakComponent.Get();
606       Если (ensureAlways(Component) && (Component->GetAsset() == System))
608         Обновляет InUseMemUsage операцией += с Component->GetApproxMemoryUsage()
609         Операция — ++NumInUseManualComponents
613     Обновляет TotalMemUsage операцией += с FreeMemUsage
614     Обновляет TotalMemUsage операцией += с InUseMemUsage
616     Обновляет DumpStr операцией += с FString::Printf(TEXT("Free: %d (%uB) \t|\t Used(Auto - Manual): %d - %d (%uB) \t|\t System: %s\n"), Pool.FreeElements.Num(), FreeMemUsage, NumInUseAutoComponents, NumInUseManualComponents, InUseMemUsage, *System->GetFullName())
619   Вызывает UE_LOGF(LogNiagara, Log, "***************************************")
620   Вызывает UE_LOGF(LogNiagara, Log, "*Particle System Pool Info - Total Mem = %.2fMB*", TotalMemUsage / 1024.0f / 1024.0f)
621   Вызывает UE_LOGF(LogNiagara, Log, "***************************************")
622   Вызывает UE_LOGF(LogNiagara, Log, "%ls", *DumpStr)
623   Вызывает UE_LOGF(LogNiagara, Log, "***************************************")
```

<a id="sym-369955"></a>

## UNiagaraComponentRendererProperties::IsConvertible

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 35 · function

```
bool UNiagaraComponentRendererProperties::IsConvertible(const FNiagaraTypeDefinition & SourceType,const FNiagaraTypeDefinition & TargetType)
```

AST · строки 35–58

```
37 Если (SourceType == TargetType)
39   Возвращает true
42 Если ((SourceType == FNiagaraTypeDefinition::GetColorDef() && TargetType.GetStruct() == GetFColorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec3Def() && TargetType.GetStruct() == GetFColorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec3Def() && TargetType.GetStruct() == GetFRotatorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec2Def() && TargetType.GetStruct() == GetFVector2DDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec3Def() && TargetType.GetStruct() == GetFVectorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec4Def() && TargetType.GetStruct() == GetFVector4Def().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetVec4Def() && TargetType.GetStruct() == GetFColorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetQuatDef() && TargetType.GetStruct() == GetFQuatDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetPositionDef() && TargetType.GetStruct() == GetFVectorDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetPositionDef() && TargetType.GetStruct() == GetFVector3fDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetFloatDef() && TargetType.GetStruct() == GetDoubleDef().GetStruct()) || (SourceType == FNiagaraTypeDefinition::GetQuatDef() && TargetType.GetStruct() == GetFRotatorDef().GetStruct()))
55   Возвращает true
57 Возвращает false
```

<a id="sym-369956"></a>

## UNiagaraComponentRendererProperties::ToNiagaraType

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 60 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::ToNiagaraType(FProperty * Property)
```

Границы Ctags · строки 60–130

```
62 Объявляет — const FFieldClass* FieldClass = Property->GetClass();
63 Если (FieldClass->IsChildOf(FBoolProperty::StaticClass()))
65   Возвращает FNiagaraTypeDefinition::GetBoolDef()
67 Если (FieldClass->IsChildOf(FIntProperty::StaticClass()))
69   Возвращает FNiagaraTypeDefinition::GetIntDef()
71 Если (FieldClass->IsChildOf(FFloatProperty::StaticClass()))
73   Возвращает FNiagaraTypeDefinition::GetFloatDef()
75 Если (FieldClass->IsChildOf(FDoubleProperty::StaticClass()))
77   Возвращает GetDoubleDef()
79 Если (FieldClass->IsChildOf(FStructProperty::StaticClass()))
81   Объявляет — FStructProperty* StructProperty = (FStructProperty*)Property;
82   Если (StructProperty->Struct)
84     Если (StructProperty->Struct->GetFName() == NAME_Vector2D || StructProperty->Struct->GetFName() == NAME_Vector2d)
86       Возвращает GetFVector2DDef()
89     Если (StructProperty->Struct->GetFName() == NAME_Vector || StructProperty->Struct->GetFName() == NAME_Vector3d)
91       Возвращает GetFVectorDef()
94     Если (StructProperty->Struct->GetFName() == NAME_Vector4 || StructProperty->Struct->GetFName() == NAME_Vector4d)
96       Возвращает GetFVector4Def()
99     Если (StructProperty->Struct->GetFName() == NAME_Quat || StructProperty->Struct->GetFName() == NAME_Quat4d)
101       Возвращает GetFQuatDef()
104     Если (StructProperty->Struct->GetFName() == FName("NiagaraPosition"))
106       Возвращает FNiagaraTypeDefinition::GetPositionStruct()
109     Возвращает FNiagaraTypeDefinition(StructProperty->Struct)
129 Возвращает FNiagaraTypeDefinition()
```

<a id="sym-369957"></a>

## UNiagaraComponentRendererProperties::GetFColorDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 133 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFColorDef()
```

AST · строки 133–138

```
135 Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
136 Объявляет — static UScriptStruct* ColorStruct = FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Color"));
137 Возвращает FNiagaraTypeDefinition(ColorStruct)
```

<a id="sym-369958"></a>

## UNiagaraComponentRendererProperties::GetFRotatorDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 140 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFRotatorDef()
```

AST · строки 140–145

```
142 Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
143 Объявляет — static UScriptStruct* RotatorStruct = FindObjectChecked<UScriptStruct>(CoreUObjectPkg, TEXT("Rotator"));
144 Возвращает FNiagaraTypeDefinition(RotatorStruct)
```

<a id="sym-369959"></a>

## UNiagaraComponentRendererProperties::GetFVector2DDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 147 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector2DDef()
```

Возвращает результат FNiagaraTypeHelper::GetVector2DDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FNiagaraTypeHelper::GetVector2DDef()
```

<a id="sym-369960"></a>

## UNiagaraComponentRendererProperties::GetFVectorDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 152 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVectorDef()
```

Возвращает результат FNiagaraTypeHelper::GetVectorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FNiagaraTypeHelper::GetVectorDef()
```

<a id="sym-369961"></a>

## UNiagaraComponentRendererProperties::GetFVector4Def

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 157 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector4Def()
```

Возвращает результат FNiagaraTypeHelper::GetVector4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FNiagaraTypeHelper::GetVector4Def()
```

<a id="sym-369962"></a>

## UNiagaraComponentRendererProperties::GetFVector3fDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 162 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector3fDef()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-369963"></a>

## UNiagaraComponentRendererProperties::GetFQuatDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 167 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFQuatDef()
```

Возвращает результат FNiagaraTypeHelper::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает FNiagaraTypeHelper::GetQuatDef()
```

<a id="sym-369964"></a>

## UNiagaraComponentRendererProperties::GetDoubleDef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 172 · function

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetDoubleDef()
```

Возвращает результат FNiagaraTypeHelper::GetDoubleDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает FNiagaraTypeHelper::GetDoubleDef()
```

<a id="sym-369965"></a>

## UNiagaraComponentRendererProperties::UNiagaraComponentRendererProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 179 · function

```
UNiagaraComponentRendererProperties::UNiagaraComponentRendererProperties()
```

AST · строки 179–202

```
180 Инициализирует — : ComponentCountLimit(15) , bAssignComponentsOnParticleID(true) , bOnlyActivateNewlyAquiredComponents(true) #if WITH_EDITORONLY_DATA , bVisualizeComponents(true) , bOnlyCreateComponentsOnParticleSpawn_DEPRECATED(true) #endif , RendererVisibility(0) , TemplateComponent(nullptr)
190 Записывает в AttributeBindings значение { &EnabledBinding, &RendererVisibilityTagBinding, }
195 Вызывает IsSetterMappingDirty.store(true)
196 Ветка препроцессора — #if WITH_EDITOR
197   Если (HasAnyFlags(RF_ClassDefaultObject))
199     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UNiagaraComponentRendererProperties::OnObjectsReplacedCallback)
```

<a id="sym-369966"></a>

## UNiagaraComponentRendererProperties::~UNiagaraComponentRendererProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 204 · function

```
UNiagaraComponentRendererProperties::~UNiagaraComponentRendererProperties()
```

AST · строки 204–212

```
206 Ветка препроцессора — #if WITH_EDITOR
207   Если (HasAnyFlags(RF_ClassDefaultObject))
209     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-369967"></a>

## UNiagaraComponentRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 214 · function

```
void UNiagaraComponentRendererProperties::PostLoad()
```

AST · строки 214–265

```
216 Вызывает Super::PostLoad()
217 Объявляет — ENiagaraRendererSourceDataMode InSourceMode = ENiagaraRendererSourceDataMode::Particles;
219 Ветка препроцессора — #if WITH_EDITORONLY_DATA
220   Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
221   Если (NiagaraVer < FNiagaraCustomVersion::ComponentRendererSpawnProperty)
223     Записывает в bCreateComponentFirstParticleFrame значение bOnlyCreateComponentsOnParticleSpawn_DEPRECATED
227 Объявляет — const TArray<FNiagaraVariable>& OldTypes = FNiagaraConstants::GetOldPositionTypeVariables();
228 Перебор — for (FNiagaraComponentPropertyBinding& Binding : PropertyBindings)
230   Вызывает Binding.AttributeBinding.PostLoad(InSourceMode)
233   Перебор — for (FNiagaraVariable OldVarType : OldTypes)
235     Если (Binding.AttributeBinding.GetParamMapBindableVariable() == (const FNiagaraVariableBase&)OldVarType)
237       Объявляет — FNiagaraVariable NewVarType(FNiagaraTypeDefinition::GetPositionDef(), OldVarType.GetName());
238       Вызывает Binding.AttributeBinding.Setup(NewVarType, NewVarType, InSourceMode)
239       Записывает в Binding.PropertyType значение GetFVectorDef()
240       Выходит из ближайшего цикла или switch — break;
244   Ветка препроцессора — #if WITH_EDITOR
246     Если (!TemplateComponent)
248       Переходит к следующей итерации — continue;
250     Цикл — for (TFieldIterator<FProperty> PropertyIt(TemplateComponent->GetClass()); PropertyIt; ++PropertyIt)
252       Объявляет — FProperty* Property = *PropertyIt;
253       Если (Property && Property->GetFName() == Binding.PropertyName)
255         Записывает в Binding.PropertyType значение ToNiagaraType(Property)
256         Выходит из ближайшего цикла или switch — break;
261 Вызывает EnabledBinding.PostLoad(InSourceMode)
262 Вызывает RendererVisibilityTagBinding.PostLoad(InSourceMode)
264 Вызывает PostLoadBindings(ENiagaraRendererSourceDataMode::Particles)
```

<a id="sym-369968"></a>

## UNiagaraComponentRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 268 · function

```
void UNiagaraComponentRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit)
```

AST · строки 268–282

```
270 Объявляет — FVersionedNiagaraEmitterBase SrcEmitter = GetOuterEmitterBase();
271 Если (SrcEmitter.Emitter)
273   Вызывает EnabledBinding.CacheValues(SrcEmitter, InSourceMode)
274   Вызывает RendererVisibilityTagBinding.CacheValues(SrcEmitter, InSourceMode)
275   Перебор — for (FNiagaraComponentPropertyBinding& Binding : PropertyBindings)
277     Вызывает Binding.AttributeBinding.CacheValues(SrcEmitter, InSourceMode)
281 Вызывает Super::UpdateSourceModeDerivates(InSourceMode)
```

<a id="sym-369969"></a>

## UNiagaraComponentRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 284 · function

```
void UNiagaraComponentRendererProperties::PostInitProperties()
```

AST · строки 284–308

```
286 Вызывает Super::PostInitProperties()
288 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
291   Если (FModuleManager::Get().IsModuleLoaded("Niagara") == false)
293     Вызывает ComponentRendererPropertiesToDeferredInit.Add(this)
294     Завершает вызов без значения
296   Иначе
298     Если (!EnabledBinding.IsValid())
300       Записывает в EnabledBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_COMPONENTS_ENABLED)
302     Если (!RendererVisibilityTagBinding.IsValid())
304       Записывает в RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
```

<a id="sym-369970"></a>

## FindFunctionParameterDefaultValue

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 312 · function

```
bool FindFunctionParameterDefaultValue(const UFunction * Function,const FProperty * Param,FString & OutString)
```

AST · строки 312–344

```
314 Объявляет — bool bHasAutomaticValue = false;
316 Объявляет — const FString& MetadataDefaultValue = Function->GetMetaData(*Param->GetName());
317 Если (!MetadataDefaultValue.IsEmpty())
320   Записывает в OutString значение MetadataDefaultValue
321   Записывает в bHasAutomaticValue значение true
324   Если (Param->IsA<FClassProperty>() && !FPackageName::IsValidObjectPath(OutString))
326     Если (UClass* DefaultClass = UClass::TryFindTypeSlow<UClass>(OutString, EFindFirstObjectOptions::ExactClass))
328       Записывает в OutString значение DefaultClass->GetPathName()
332 Иначе
334   Объявляет — const FName MetadataCppDefaultValueKey(*(FString(TEXT("CPP_Default_")) + Param->GetName()));
335   Объявляет — const FString& MetadataCppDefaultValue = Function->GetMetaData(MetadataCppDefaultValueKey);
336   Если (!MetadataCppDefaultValue.IsEmpty())
338     Записывает в OutString значение MetadataCppDefaultValue
339     Записывает в bHasAutomaticValue значение true
343 Возвращает bHasAutomaticValue
```

<a id="sym-369971"></a>

## UNiagaraComponentRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 347 · function

```
void UNiagaraComponentRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 347–351

```
349 Вызывает UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode::Particles)
350 Вызывает UpdateTemplateCoordinateSpace()
```

<a id="sym-369972"></a>

## UNiagaraComponentRendererProperties::IsSupportedVariableForBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 354 · function

```
bool UNiagaraComponentRendererProperties::IsSupportedVariableForBinding(const FNiagaraVariableBase & InSourceForBinding,const FName & InTargetBindingName) const
```

AST · строки 354–365

```
356 Если (InTargetBindingName == GET_MEMBER_NAME_CHECKED(UNiagaraRendererProperties, RendererEnabledBinding))
358   Возвращает InSourceForBinding.IsInNameSpace(FNiagaraConstants::UserNamespace) || InSourceForBinding.IsInNameSpace(FNiagaraConstants::SystemNamespace) || InSourceForBinding.IsInNameSpace(FNiagaraConstants::EmitterNamespace)
364 Возвращает false
```

<a id="sym-369973"></a>

## UNiagaraComponentRendererProperties::UpdateSetterFunctions

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 368 · function

```
void UNiagaraComponentRendererProperties::UpdateSetterFunctions()
```

AST с фрагментами · строки 368–463

```
370 Вызывает SetterFunctionMapping.Empty()
371 Перебор — for (FNiagaraComponentPropertyBinding& PropertyBinding : PropertyBindings)
373   Если (!TemplateComponent || SetterFunctionMapping.Contains(PropertyBinding.PropertyName))
375     Переходит к следующей итерации — continue;
377   Объявляет — UFunction* SetterFunction = nullptr;
380   Если (!PropertyBinding.MetadataSetterName.IsNone())
382     Записывает в SetterFunction значение TemplateComponent->FindFunction(PropertyBinding.MetadataSetterName)
385   Если (!SetterFunction)
388     Объявляет — FString PropertyName = PropertyBinding.PropertyName.ToString();
389     Если (PropertyBinding.PropertyType == FNiagaraTypeDefinition::GetBoolDef())
391       Вызывает PropertyName.RemoveFromStart("b", ESearchCase::CaseSensitive)
394     Объявляет — static const TArray<FString> SetterPrefixes = { FString("Set"), FString("K2_Set") };
399     Перебор — for (const FString& Prefix : SetterPrefixes)
401       Объявляет — FName SetterFunctionName = FName(Prefix + PropertyName, FNAME_Find);
402       Если (!SetterFunctionName.IsNone())
404         Записывает в SetterFunction значение TemplateComponent->FindFunction(SetterFunctionName)
405         Если (SetterFunction)
407           Выходит из ближайшего цикла или switch — break;
413   Объявляет — FNiagaraPropertySetter Setter;
414   Записывает в Setter.Function значение SetterFunction
419   Если (SetterFunction)
421     Объявляет — bool bFirstProperty = true;
422     Цикл — for (FProperty* Property = SetterFunction->PropertyLink; Property; Property = Property->PropertyLinkNext)
424       Если (Property->IsInContainer(SetterFunction->ParmsSize) && Property->HasAnyPropertyFlags(CPF_Parm) && !Property->HasAnyPropertyFlags(CPF_ReturnParm))
426         Если (bFirstProperty)
429           Объявляет — FNiagaraTypeDefinition FieldType = ToNiagaraType(Property);
430           Если (FieldType != PropertyBinding.PropertyType && FieldType == PropertyBinding.AttributeBinding.GetType())
433             Записывает в Setter.bIgnoreConversion значение true
435           Иначе
435             Если (FieldType != PropertyBinding.PropertyType)
438               Записывает в Setter.Function значение nullptr
440           Записывает в bFirstProperty значение false
442         Ветка препроцессора — #if WITH_EDITORONLY_DATA
443           Операция — else { // the other values are just function parameters, so we check if they have custom default values defined in the metadata FString DefaultValue; if (FindFunctionParameterDefaultValue(SetterFunction, Property, DefaultValue)) { // Store property setter parameter defaults, as this is kept in metadata which is not available at runtime PropertyBinding.PropertySetterParameterDefaults.Add(Property->GetName(), DefaultValue); } else { PropertyBinding.PropertySetterParameterDefaults.Remove(Property->GetName()); } }
461   Вызывает SetterFunctionMapping.Add(PropertyBinding.PropertyName, Setter)
```

<a id="sym-369974"></a>

## UNiagaraComponentRendererProperties::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 465 · function

```
void UNiagaraComponentRendererProperties::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 465–470

```
469 Записывает в TemplateComponent значение DuplicateObject(TemplateComponent, this)
```

<a id="sym-369975"></a>

## UNiagaraComponentRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 472 · function

```
void UNiagaraComponentRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

AST · строки 472–494

```
474 Объявляет — UNiagaraComponentRendererProperties* CDO = CastChecked<UNiagaraComponentRendererProperties>(UNiagaraComponentRendererProperties::StaticClass()->GetDefaultObject());
475 Вызывает CDO->InitRendererBaseBindings()
476 Записывает в CDO->EnabledBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_COMPONENTS_ENABLED)
477 Записывает в CDO->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
479 Перебор — for (TWeakObjectPtr<UNiagaraComponentRendererProperties>& WeakComponentRendererProperties : ComponentRendererPropertiesToDeferredInit)
481   Если (UNiagaraComponentRendererProperties* RendererProperties = WeakComponentRendererProperties.Get())
483     Вызывает RendererProperties->InitRendererBaseBindings()
484     Если (!RendererProperties->EnabledBinding.IsValid())
486       Записывает в RendererProperties->EnabledBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_COMPONENTS_ENABLED)
488     Если (!RendererProperties->RendererVisibilityTagBinding.IsValid())
490       Записывает в RendererProperties->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
```

<a id="sym-369976"></a>

## UNiagaraComponentRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 496 · function

```
FNiagaraRenderer * UNiagaraComponentRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 496–506

```
498 Если (IsSetterMappingDirty.exchange(false))
500   Вызывает UpdateSetterFunctions()
503 Объявляет — FNiagaraRenderer* NewRenderer = new FNiagaraRendererComponents(FeatureLevel, this, Emitter);
504 Вызывает NewRenderer->Initialize(this, Emitter, InController)
505 Возвращает NewRenderer
```

<a id="sym-369977"></a>

## UNiagaraComponentRendererProperties::CreateTemplateComponent

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 508 · function

```
void UNiagaraComponentRendererProperties::CreateTemplateComponent()
```

AST · строки 508–515

```
510 Записывает в TemplateComponent значение NewObject<USceneComponent>(this, ComponentType, NAME_None, RF_ArchetypeObject)
511 Вызывает TemplateComponent->SetVisibility(false)
512 Вызывает TemplateComponent->SetAutoActivate(false)
513 Вызывает TemplateComponent->SetComponentTickEnabled(false)
514 Вызывает UpdateTemplateCoordinateSpace()
```

<a id="sym-369978"></a>

## UNiagaraComponentRendererProperties::UpdateTemplateCoordinateSpace

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 517 · function

```
void UNiagaraComponentRendererProperties::UpdateTemplateCoordinateSpace()
```

AST · строки 517–525

```
519 Если (TemplateComponent)
521   Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetOuterEmitter().GetEmitterData();
522   Объявляет — const bool IsWorldSpace = EmitterData ? !EmitterData->bLocalSpace : true;
523   Вызывает TemplateComponent->SetAbsolute(IsWorldSpace, IsWorldSpace, IsWorldSpace)
```

<a id="sym-369979"></a>

## UNiagaraComponentRendererProperties::OnObjectsReplacedCallback

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 529 · function

```
void UNiagaraComponentRendererProperties::OnObjectsReplacedCallback(const TMap<UObject *,UObject * > & ReplacementsMap)
```

AST · строки 529–540

```
532 Цикл — for (TObjectIterator<UNiagaraComponentRendererProperties> Itt; Itt; ++Itt)
534   Объявляет — UNiagaraComponentRendererProperties* PropertiesObj = *Itt;
535   Если (PropertiesObj && PropertiesObj != this)
537     Вызывает PropertiesObj->OnObjectsReplacedInternal(ReplacementsMap)
```

<a id="sym-369980"></a>

## UNiagaraComponentRendererProperties::OnObjectsReplacedInternal

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 542 · function

```
void UNiagaraComponentRendererProperties::OnObjectsReplacedInternal(const TMap<UObject *,UObject * > & ReplacementsMap)
```

AST · строки 542–553

```
545 Если (TemplateComponent)
547   Если (UObject* const* Replacement = ReplacementsMap.Find(TemplateComponent))
549     Записывает в TemplateComponent значение Cast<USceneComponent>(*Replacement)
550     Вызывает UpdateSetterFunctions()
```

<a id="sym-369981"></a>

## UNiagaraComponentRendererProperties::HasPropertyBinding

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 557 · function

```
bool UNiagaraComponentRendererProperties::HasPropertyBinding(FName PropertyName) const
```

AST · строки 557–567

```
559 Перебор — for (const FNiagaraComponentPropertyBinding& Binding : PropertyBindings)
561   Если (Binding.PropertyName == PropertyName)
563     Возвращает true
566 Возвращает false
```

<a id="sym-369982"></a>

## UNiagaraComponentRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 571 · function

```
void UNiagaraComponentRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & e)
```

AST · строки 571–603

```
573 Объявляет — FName PropertyName = (e.Property != nullptr) ? e.Property->GetFName() : NAME_None;
574 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraComponentRendererProperties, ComponentType))
576   Вызывает PropertyBindings.Empty()
577   Если (TemplateComponent)
579     Вызывает TemplateComponent->DestroyComponent()
581   Если (ComponentType && UNiagaraComponent::StaticClass()->IsChildOf(ComponentType->ClassWithin))
583     Вызывает CreateTemplateComponent()
585     Объявляет — FNiagaraComponentPropertyBinding PositionBinding;
586     Вызывает PositionBinding.AttributeBinding.Setup(SYS_PARAM_PARTICLES_POSITION, SYS_PARAM_PARTICLES_POSITION)
587     Записывает в PositionBinding.PropertyName значение FName("RelativeLocation")
588     Записывает в PositionBinding.PropertyType значение GetFVectorDef()
589     Вызывает PropertyBindings.Add(PositionBinding)
591     Объявляет — FNiagaraComponentPropertyBinding ScaleBinding;
592     Вызывает ScaleBinding.AttributeBinding.Setup(SYS_PARAM_PARTICLES_SCALE, SYS_PARAM_PARTICLES_SCALE)
593     Записывает в ScaleBinding.PropertyName значение FName("RelativeScale3D")
594     Вызывает PropertyBindings.Add(ScaleBinding)
596   Иначе
598     Записывает в TemplateComponent значение nullptr
601 Записывает в IsSetterMappingDirty значение true
602 Вызывает Super::PostEditChangeProperty(e)
```

<a id="sym-369983"></a>

## UNiagaraComponentRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 605 · function

```
void UNiagaraComponentRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 605–612

```
607 Объявляет — TSharedRef<SWidget> Tooltip = SNew(STextBlock) .Text(FText::Format(LOCTEXT("ComponentRendererTooltip", "Component Renderer ({0})"), TemplateComponent ? TemplateComponent->GetClass()->GetDisplayNameText() : FText::FromString("No type selected")));
611 Вызывает OutWidgets.Add(Tooltip)
```

<a id="sym-369984"></a>

## UNiagaraComponentRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 614 · function

```
void UNiagaraComponentRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

AST · строки 614–669

```
616 Вызывает OutInfo.Add(FNiagaraRendererFeedback(FText::FromString(TEXT("The component renderer is still a very experimental feature that offers great flexibility, \nbut is *not* optimized for performance or safety. \nWith great power comes great responsibility."))))
618 Если (ComponentType && !UNiagaraComponent::StaticClass()->IsChildOf(ComponentType->ClassWithin))
620   Объявляет — FText ErrorDescription = FText::Format(LOCTEXT("NiagaraClassWithinComponentError", "The selected component type is not valid because it can only be attached to an object of type {0}."), FText::FromString(ComponentType->ClassWithin->GetName()));
621   Объявляет — FText ErrorSummary = LOCTEXT("NiagaraClassWithinComponentErrorSummary", "Invalid component type selected!");
622   Вызывает OutErrors.Add(FNiagaraRendererFeedback(ErrorDescription, ErrorSummary))
625 Объявляет — FVersionedNiagaraEmitterData* EmitterData = InEmitter.GetEmitterData();
626 Если (InEmitter.Emitter && TemplateComponent && EmitterData)
628   Если (const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>())
630     Перебор — for (const TPair<FString, FText>& Pair : Settings->ComponentRendererWarningsPerClass)
632       Объявляет — FString ClassName = TemplateComponent->GetClass()->GetName();
633       Если (ClassName == Pair.Key)
635         Вызывает OutWarnings.Add(Pair.Value)
640   Объявляет — bool IsWorldSpace = !EmitterData->bLocalSpace;
641   Объявляет — FNiagaraRendererFeedbackFix LocalspaceFix = FNiagaraRendererFeedbackFix::CreateLambda([EmitterData]() { EmitterData->bLocalSpace = !EmitterData->bLocalSpace; });
642   Если (TemplateComponent->IsUsingAbsoluteLocation() != IsWorldSpace && !HasPropertyBinding(FName("bAbsoluteLocation")))
644     Объявляет — FText ErrorDescription = LOCTEXT("NiagaraComponentLocalspaceLocationWarning", "The component location is configured to use a different localspace setting than the emitter.");
645     Объявляет — FText ErrorSummary = LOCTEXT("NiagaraComponentLocalspaceLocationWarningSummary", "Component location and emitter localspace different!");
646     Объявляет — FText FixText = LOCTEXT("NiagaraComponentLocalspaceLocationWarningFix", "Change emitter localspace setting");
647     Вызывает OutWarnings.Add(FNiagaraRendererFeedback(ErrorDescription, ErrorSummary, FixText, LocalspaceFix, true))
649   Если (TemplateComponent->IsUsingAbsoluteRotation() != IsWorldSpace && !HasPropertyBinding(FName("bAbsoluteRotation")))
651     Объявляет — FText ErrorDescription = LOCTEXT("NiagaraComponentLocalspaceRotationWarning", "The component rotation is configured to use a different localspace setting than the emitter.");
652     Объявляет — FText ErrorSummary = LOCTEXT("NiagaraComponentLocalspaceRotationWarningSummary", "Component rotation and emitter localspace different!");
653     Объявляет — FText FixText = LOCTEXT("NiagaraComponentLocalspaceRotationWarningFix", "Change emitter localspace setting");
654     Вызывает OutWarnings.Add(FNiagaraRendererFeedback(ErrorDescription, ErrorSummary, FixText, LocalspaceFix, true))
656   Если (TemplateComponent->IsUsingAbsoluteScale() != IsWorldSpace && !HasPropertyBinding(FName("bAbsoluteScale")))
658     Объявляет — FText ErrorDescription = LOCTEXT("NiagaraComponentLocalspaceScaleWarning", "The component scale is configured to use a different localspace setting than the emitter.");
659     Объявляет — FText ErrorSummary = LOCTEXT("NiagaraComponentLocalspaceScaleWarningSummary", "Component scale and emitter localspace different!");
660     Объявляет — FText FixText = LOCTEXT("NiagaraComponentLocalspaceScaleWarningFix", "Change emitter localspace setting");
661     Вызывает OutWarnings.Add(FNiagaraRendererFeedback(ErrorDescription, ErrorSummary, FixText, LocalspaceFix, true))
665 Если (ComponentCountLimit > GNiagaraComponentRenderComponentCountWarning)
667   Вызывает OutWarnings.Add(FText::FromString(TEXT("Creating and updating many components each tick will have a serious impact on performance.")))
```

<a id="sym-369985"></a>

## UNiagaraComponentRendererProperties::GetRendererFeedback::__anone18c2dcc0102

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 641 · function

```
UNiagaraComponentRendererProperties::GetRendererFeedback::__anone18c2dcc0102()
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [EmitterData]
641 Записывает в EmitterData->bLocalSpace значение !EmitterData->bLocalSpace
```

<a id="sym-369986"></a>

## UNiagaraComponentRendererProperties::GetStackIcon

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 671 · function

```
const FSlateBrush * UNiagaraComponentRendererProperties::GetStackIcon() const
```

AST · строки 671–674

```
673 Возвращает FSlateIconFinder::FindIconBrushForClass(TemplateComponent ? TemplateComponent->GetClass() : GetClass())
```

<a id="sym-369987"></a>

## UNiagaraComponentRendererProperties::GetWidgetDisplayName

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 676 · function

```
FText UNiagaraComponentRendererProperties::GetWidgetDisplayName() const
```

AST · строки 676–679

```
678 Возвращает TemplateComponent ? FText::Format(FText::FromString("{0} Renderer"), TemplateComponent->GetClass()->GetDisplayNameText()) : Super::GetWidgetDisplayName()
```

<a id="sym-369988"></a>

## UNiagaraComponentRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 681 · function

```
TArray<FNiagaraVariable> UNiagaraComponentRendererProperties::GetBoundAttributes() const
```

AST · строки 681–699

```
683 Объявляет — TArray<FNiagaraVariable> BoundAttributes = Super::GetBoundAttributes();
684 Вызывает BoundAttributes.Reserve(BoundAttributes.Num() + PropertyBindings.Num() + (bAssignComponentsOnParticleID ? 2 : 1))
686 Вызывает BoundAttributes.Add(SYS_PARAM_PARTICLES_COMPONENTS_ENABLED)
687 Если (bAssignComponentsOnParticleID)
689   Вызывает BoundAttributes.Add(SYS_PARAM_PARTICLES_UNIQUE_ID)
691 Перебор — for (const FNiagaraComponentPropertyBinding& PropertyBinding : PropertyBindings)
693   Если (PropertyBinding.AttributeBinding.IsValid())
695     Вызывает BoundAttributes.Add(PropertyBinding.AttributeBinding.GetParamMapBindableVariable())
698 Возвращает BoundAttributes
```

<a id="sym-369989"></a>

## UNiagaraComponentRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentRendererProperties.cpp, строка 701 · function

```
const TArray<FNiagaraVariable> & UNiagaraComponentRendererProperties::GetOptionalAttributes()
```

Границы Ctags · строки 701–709

```
703 Объявляет — static TArray<FNiagaraVariable> Attrs;
704 Если (Attrs.Num() == 0)
706   Вызывает Attrs.Add(SYS_PARAM_PARTICLES_COMPONENTS_ENABLED)
708 Возвращает Attrs
```

<a id="sym-369990"></a>

## FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::FNiagaraEmitterNameSettingsRef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 20 · prototype

```
FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::FNiagaraEmitterNameSettingsRef()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-369991"></a>

## FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::FNiagaraEmitterNameSettingsRef

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 21 · function

```
FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::FNiagaraEmitterNameSettingsRef(const FStringView & Pair)
```

AST · строки 21–30

```
23 Объявляет — int32 SepIndex;
24 Вызывает Pair.FindChar(':', SepIndex)
25 Если (SepIndex != INDEX_NONE && Pair.Len() > SepIndex + 1)
27   Записывает в SystemName значение FName(Pair.Mid(0, SepIndex))
28   Записывает в EmitterName значение FName(Pair.Mid(SepIndex + 1))
```

<a id="sym-369992"></a>

## FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::operator ==

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 32 · function

```
bool FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::operator ==(const FNiagaraEmitterNameSettingsRef & Other) const
```

AST · строки 32–32

```
32 Возвращает SystemName == Other.SystemName && EmitterName == Other.EmitterName
```

<a id="sym-369993"></a>

## FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::operator !=

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 33 · function

```
bool FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::operator !=(const FNiagaraEmitterNameSettingsRef & Other) const
```

AST · строки 33–33

```
33 Возвращает !(*this == Other)
```

<a id="sym-369994"></a>

## FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 34 · function

```
bool FNiagaraComponentSettings::FNiagaraEmitterNameSettingsRef::IsValid() const
```

AST · строки 34–34

```
34 Возвращает !SystemName.IsNone() && !EmitterName.IsNone()
```

<a id="sym-369995"></a>

## FNiagaraComponentSettings::GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 37 · function

```
uint32 FNiagaraComponentSettings::GetTypeHash(const FNiagaraEmitterNameSettingsRef & Var)
```

AST · строки 37–40

```
39 Возвращает HashCombine(GetTypeHash(Var.SystemName), GetTypeHash(Var.EmitterName))
```

<a id="sym-369996"></a>

## FNiagaraComponentSettings::ParseIntoSet

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 62 · function

```
bool FNiagaraComponentSettings::ParseIntoSet(const FString & StringList,TSet<FName> & OutSet)
```

AST · строки 62–74

```
64 Объявляет — TArray<FString> Names;
65 Вызывает StringList.ParseIntoArray(Names, TEXT(","))
67 Объявляет — TSet<FName> ExistingSet;
68 Вызывает Swap(ExistingSet, OutSet)
69 Перебор — for (const FString& Name : Names)
71   Вызывает OutSet.Emplace(Name)
73 Возвращает ExistingSet.Difference(OutSet).Num() > 0
```

<a id="sym-369997"></a>

## FNiagaraComponentSettings::ParseIntoSet

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 76 · function

```
bool FNiagaraComponentSettings::ParseIntoSet(const FString & StringList,TSet<FNiagaraEmitterNameSettingsRef> & OutSet)
```

AST · строки 76–92

```
78 Объявляет — TArray<FString> Pairs;
79 Вызывает StringList.ParseIntoArray(Pairs, TEXT(","))
81 Объявляет — TSet<FNiagaraEmitterNameSettingsRef> ExistingSet;
82 Вызывает Swap(ExistingSet, OutSet)
83 Перебор — for (const FString& Pair : Pairs)
85   Объявляет — FNiagaraEmitterNameSettingsRef EmitterRef(Pair);
86   Если (EmitterRef.IsValid())
88     Вызывает OutSet.Emplace(EmitterRef)
91 Возвращает ExistingSet.Difference(OutSet).Num() > 0
```

<a id="sym-369998"></a>

## FNiagaraComponentSettings::UpdateScalabilityForSystems

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 94 · function

```
void FNiagaraComponentSettings::UpdateScalabilityForSystems()
```

AST · строки 94–103

```
96 Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
98   Если (UNiagaraSystem* System = *It)
100     Вызывает System->UpdateScalability()
```

<a id="sym-369999"></a>

## FNiagaraComponentSettings::UpdateSystemDenyList

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 105 · function

```
void FNiagaraComponentSettings::UpdateSystemDenyList(IConsoleVariable *)
```

AST · строки 105–113

```
107 Объявляет — const bool bWasChanged = ParseIntoSet(SystemDenyListString, SystemDenyList);
108 Записывает в bUseSystemDenyList значение SystemDenyList.Num() > 0
109 Если (bWasChanged)
111   Вызывает UpdateScalabilityForSystems()
```

<a id="sym-370000"></a>

## FNiagaraComponentSettings::UpdateEmitterDenyList

Plugins/FX/Niagara/Source/Niagara/Private/NiagaraComponentSettings.cpp, строка 115 · function

```
void FNiagaraComponentSettings::UpdateEmitterDenyList(IConsoleVariable *)
```

AST · строки 115–125

```
117 Объявляет — bool bWasChanged = ParseIntoSet(EmitterDenyListString, EmitterDenyList);
118 Обновляет bWasChanged операцией |= с ParseIntoSet(GpuEmitterDenyListString, GpuEmitterDenyList)
119 Обновляет bWasChanged операцией |= с ParseIntoSet(GpuDataInterfaceDenyListString, GpuDataInterfaceDenyList)
120 Записывает в bUseEmitterDenyList значение EmitterDenyList.Num() > 0 || GpuEmitterDenyList.Num() > 0 || GpuDataInterfaceDenyList.Num() > 0
121 Если (bWasChanged)
123   Вызывает UpdateScalabilityForSystems()
```

