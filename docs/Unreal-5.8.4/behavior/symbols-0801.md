# Записи 800001–801000

[По модулям](README.md) · [Предыдущий том](symbols-0800.md) · [Следующий том](symbols-0802.md)

<a id="sym-800001"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFace

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 286 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFace(const FString & Line)
```

AST · строки 286–325

```
288 Объявляет — TArray<FString> Data;
289 Вызывает Line.ParseIntoArray(Data, MeshGeometryStrings::delims::Values)
291 Если (Data.Num() > 3)
293   Объявляет — TArray<int32> FaceIndices;
294   Цикл — for (int32 LineItem = 1; LineItem < Data.Num(); ++LineItem)
296     Объявляет — const int32 IdxC = ExtractFaceVertex(Data[LineItem]);
297     Если (IdxC >= 0)
299       Если (FaceIndices.Num() > 2)
301         Объявляет — const int32 IdxA = FaceIndices[0];
302         Объявляет — const int32 IdxB = FaceIndices.Last();
304         Вызывает FaceIndices.Add(IdxA)
305         Вызывает FaceIndices.Add(IdxB)
306         Вызывает FaceIndices.Add(IdxC)
308       Иначе
310         Вызывает FaceIndices.Add(IdxC)
313     Иначе
315       Возвращает false
319   Вызывает Triangles.Append(FaceIndices)
321   Возвращает true
324 Возвращает false
```

<a id="sym-800002"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFaceVertex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 327 · function

```
int32 FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFaceVertex(const FString & Line)
```

AST · строки 327–385

```
329 Объявляет — FFaceIdx OutFaceIdx;
331 Объявляет — TArray<FString> Data;
332 Если (Line.ParseIntoArray(Data, MeshGeometryStrings::delims::Face) > 1)
334   Объявляет — const int32 InVertexIndex = FCString::Atoi(*Data[0]) - 1;
335   Если (InVertexIndex < 0 || InVertexIndex >= InVertex.Num())
337     Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshGeometryLoaderOBJ: broken vertex index. Line: '%ls'", *Line)
338     Записывает в OutFaceIdx.VertexIdx значение -1
340   Иначе
342     Записывает в OutFaceIdx.VertexIdx значение InVertexIndex
345   Объявляет — const int32 InUVIndex = FCString::Atoi(*Data[1]) - 1;
346   Если (InUVIndex < 0 || InUVIndex >= InUV.Num())
348     Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshGeometryLoaderOBJ: broken uv index. Line: '%ls'", *Line)
349     Записывает в OutFaceIdx.UVIdx значение -1
351   Иначе
353     Записывает в OutFaceIdx.UVIdx значение InUVIndex
356   Если (bImportVertexNormal && Data.Num() > 2)
358     Объявляет — const int32 InNormalIndex = FCString::Atoi(*Data[2]) - 1;
359     Если (InNormalIndex < 0 || InNormalIndex >= InVertexNormal.Num())
361       Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshGeometryLoaderOBJ: broken vertex normal  index. Line: '%ls'", *Line)
362       Записывает в OutFaceIdx.VertexNormalIdx значение -1
364     Иначе
366       Записывает в OutFaceIdx.VertexNormalIdx значение InNormalIndex
370 Иначе
372   Возвращает -1
375 Объявляет — int32 OutIndex = Faces.Find(OutFaceIdx);
376 Если (OutIndex >= 0)
378   Возвращает OutIndex
382 Вызывает Faces.Add(OutFaceIdx)
384 Возвращает Faces.Num() - 1
```

<a id="sym-800003"></a>

## FDisplayClusterMeshVertexDeclaration::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshResources.cpp, строка 8 · function

```
void FDisplayClusterMeshVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 8–19

```
10 Объявляет — FVertexDeclarationElementList Elements;
12 Объявляет — uint32 Stride = sizeof(FDisplayClusterMeshVertexType);
14 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FDisplayClusterMeshVertexType, Position), VET_Float4, 0, Stride))
15 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FDisplayClusterMeshVertexType, UV), VET_Float2, 1, Stride))
16 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FDisplayClusterMeshVertexType, UV_Chromakey), VET_Float2, 2, Stride))
18 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-800004"></a>

## FDisplayClusterMeshVertexDeclaration::ReleaseRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshResources.cpp, строка 21 · function

```
void FDisplayClusterMeshVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-800005"></a>

## FDisplayClusterMeshVertexType::SetVertexData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshResources.h, строка 19 · function

```
void FDisplayClusterMeshVertexType::SetVertexData(const FDisplayClusterMeshVertex & In)
```

AST · строки 19–24

```
21 Записывает в Position значение FVector4f(In.Position)
22 Записывает в UV значение FVector2f(In.UV)
23 Записывает в UV_Chromakey значение FVector2f(In.UV_Chromakey)
```

<a id="sym-800006"></a>

## FDisplayClusterMeshVertexDeclaration::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshResources.h, строка 34 · prototype

```
void FDisplayClusterMeshVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0801.md#sym-800003)

Комментарий исходника

```
~ Begin FRenderResource interface
```

<a id="sym-800007"></a>

## FDisplayClusterMeshVertexDeclaration::ReleaseRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshResources.h, строка 35 · prototype

```
void FDisplayClusterMeshVertexDeclaration::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0801.md#sym-800004)

<a id="sym-800008"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::GetOrFindProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 10 · function

```
UProceduralMeshComponent * FDisplayClusterRender_ProceduralMeshComponentRef::GetOrFindProceduralMeshComponent() const
```

AST · строки 10–29

```
12 Объявляет — FScopeLock lock(&DataGuard);
15 Если (!IsSceneComponentValid())
17   Вызывает MarkProceduralMeshGeometryDirty()
20 Объявляет — USceneComponent* SceneComponent = GetOrFindSceneComponent();
21 Если (SceneComponent != nullptr)
23   Объявляет — UProceduralMeshComponent* ProceduralMeshComponent = Cast<UProceduralMeshComponent>(SceneComponent);
25   Возвращает ProceduralMeshComponent
28 Возвращает nullptr
```

<a id="sym-800009"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::SetProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 31 · function

```
bool FDisplayClusterRender_ProceduralMeshComponentRef::SetProceduralMeshComponentRef(UProceduralMeshComponent * InProceduralMeshComponent)
```

AST · строки 31–38

```
33 Объявляет — FScopeLock lock(&DataGuard);
35 Вызывает ResetProceduralMeshGeometryDirty()
37 Возвращает SetSceneComponent(InProceduralMeshComponent)
```

<a id="sym-800010"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 40 · function

```
void FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshComponentRef()
```

AST · строки 40–46

```
42 Объявляет — FScopeLock lock(&DataGuard);
44 Вызывает ResetProceduralMeshGeometryDirty()
45 Вызывает ResetSceneComponent()
```

<a id="sym-800011"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::IsProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 48 · function

```
bool FDisplayClusterRender_ProceduralMeshComponentRef::IsProceduralMeshGeometryDirty() const
```

AST · строки 48–53

```
50 Объявляет — FScopeLock lock(&DataGuard);
52 Возвращает bIsProceduralMeshGeometryDirty
```

<a id="sym-800012"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::MarkProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 55 · function

```
void FDisplayClusterRender_ProceduralMeshComponentRef::MarkProceduralMeshGeometryDirty() const
```

AST · строки 55–60

```
57 Объявляет — FScopeLock lock(&DataGuard);
59 Записывает в bIsProceduralMeshGeometryDirty значение true
```

<a id="sym-800013"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.cpp, строка 62 · function

```
void FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshGeometryDirty() const
```

AST · строки 62–67

```
64 Объявляет — FScopeLock lock(&DataGuard);
66 Записывает в bIsProceduralMeshGeometryDirty значение false
```

<a id="sym-800014"></a>

## ImplGetStaticMeshGeometryName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 8 · function

```
FName ImplGetStaticMeshGeometryName(const UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 8–26

```
10 Если (StaticMeshComponent != nullptr)
12   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
15   Если (StaticMesh == nullptr)
17     Возвращает FName(TEXT("nullptr"))
21   Возвращает StaticMesh->GetFName()
25 Возвращает NAME_None
```

<a id="sym-800015"></a>

## FDisplayClusterRender_StaticMeshComponentRef::GetOrFindStaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 31 · function

```
UStaticMeshComponent * FDisplayClusterRender_StaticMeshComponentRef::GetOrFindStaticMeshComponent() const
```

AST · строки 31–56

```
33 Объявляет — FScopeLock lock(&DataGuard);
35 Объявляет — USceneComponent* SceneComponent = GetOrFindSceneComponent();
36 Если (SceneComponent != nullptr)
38   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SceneComponent);
39   Если (StaticMeshComponent != nullptr)
42     Если (!IsStaticMeshGeometryDirty())
44       Объявляет — const FName NewMeshGeometryName = ImplGetStaticMeshGeometryName(StaticMeshComponent);
45       Если (NewMeshGeometryName != MeshGeometryName)
47         Вызывает MarkStaticMeshGeometryDirty()
51     Возвращает StaticMeshComponent
55 Возвращает nullptr
```

<a id="sym-800016"></a>

## FDisplayClusterRender_StaticMeshComponentRef::SetStaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 58 · function

```
bool FDisplayClusterRender_StaticMeshComponentRef::SetStaticMeshComponentRef(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 58–76

```
60 Объявляет — FScopeLock lock(&DataGuard);
62 Вызывает ResetStaticMeshGeometryDirty()
64 Если (SetSceneComponent(InStaticMeshComponent))
67   Записывает в MeshGeometryName значение ImplGetStaticMeshGeometryName(InStaticMeshComponent)
69   Возвращает true
73 Записывает в MeshGeometryName значение FName()
75 Возвращает false
```

<a id="sym-800017"></a>

## FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 78 · function

```
void FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshComponentRef()
```

AST · строки 78–87

```
80 Объявляет — FScopeLock lock(&DataGuard);
83 Записывает в MeshGeometryName значение NAME_None
85 Вызывает ResetStaticMeshGeometryDirty()
86 Вызывает ResetSceneComponent()
```

<a id="sym-800018"></a>

## FDisplayClusterRender_StaticMeshComponentRef::IsStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 89 · function

```
bool FDisplayClusterRender_StaticMeshComponentRef::IsStaticMeshGeometryDirty() const
```

AST · строки 89–94

```
91 Объявляет — FScopeLock lock(&DataGuard);
93 Возвращает bIsStaticMeshGeometryDirty
```

<a id="sym-800019"></a>

## FDisplayClusterRender_StaticMeshComponentRef::MarkStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 96 · function

```
void FDisplayClusterRender_StaticMeshComponentRef::MarkStaticMeshGeometryDirty() const
```

AST · строки 96–101

```
98 Объявляет — FScopeLock lock(&DataGuard);
100 Записывает в bIsStaticMeshGeometryDirty значение true
```

<a id="sym-800020"></a>

## FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.cpp, строка 103 · function

```
void FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshGeometryDirty() const
```

AST · строки 103–108

```
105 Объявляет — FScopeLock lock(&DataGuard);
107 Записывает в bIsStaticMeshGeometryDirty значение false
```

<a id="sym-800021"></a>

## FDisplayClusterRender_Texture::FDisplayClusterRender_Texture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 28 · function

```
FDisplayClusterRender_Texture::FDisplayClusterRender_Texture(const FString & InUniqueTextureName)
```

AST · строки 28–30

```
29 Инициализирует — : UniqueTextureName(InUniqueTextureName)
30 Пустое тело функции.
```

<a id="sym-800022"></a>

## FDisplayClusterRender_Texture::~FDisplayClusterRender_Texture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 32 · function

```
FDisplayClusterRender_Texture::~FDisplayClusterRender_Texture()
```

AST · строки 32–45

```
34 Если (TextureResourcePtr.IsValid())
36   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "FDisplayClusterRender_Texture::SetTextureResource(nullptr) function must be called before the destructor.")
39   Вызывает TextureResourcePtr->ReleaseRenderResource()
40   Вызывает TextureResourcePtr.Reset()
42   Вызывает TextureResourceProxyPtr->ReleaseRenderResource()
43   Вызывает TextureResourceProxyPtr.Reset()
```

<a id="sym-800023"></a>

## FDisplayClusterRender_Texture::GetTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 47 · function

```
const TSharedPtr<FDisplayClusterRender_TextureResource,ESPMode::ThreadSafe> & FDisplayClusterRender_Texture::GetTextureResource() const
```

Границы Ctags · строки 47–55

```
49 Если (IsInActualRenderingThread() || IsInRHIThread())
51   Возвращает TextureResourceProxyPtr
54 Возвращает TextureResourcePtr
```

<a id="sym-800024"></a>

## FDisplayClusterRender_Texture::SetTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 57 · function

```
void FDisplayClusterRender_Texture::SetTextureResource(const TSharedPtr<FDisplayClusterRender_TextureResource,ESPMode::ThreadSafe> & InTextureResourcePtr)
```

AST · строки 57–91

```
59 Вызывает check(!IsInActualRenderingThread() && !IsInRHIThread())
61 Если (InTextureResourcePtr == TextureResourcePtr)
64   Завершает вызов без значения
71 Если (TextureResourcePtr.IsValid())
74   Вызывает TextureResourcePtr->ReleaseRenderResource()
75   Вызывает TextureResourcePtr.Reset()
77 Записывает в TextureResourcePtr значение InTextureResourcePtr
80 Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterRender_Texture_UpdateResource)([This = SharedThis(this), InTextureResourcePtr](FRHICommandListImmediate& RHICmdList) { if (This->TextureResourceProxyPtr.IsValid()) { // Always call ReleaseRenderResource before destructor This->TextureResourceProxyPtr->ReleaseRenderResource(); This->TextureResourceProxyPtr.Reset(); } This->TextureResourceProxyPtr = InTextureResourcePtr; })
```

<a id="sym-800025"></a>

## FDisplayClusterRender_Texture::SetTextureResource::__anona3a4fb5a0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 81 · function

```
FDisplayClusterRender_Texture::SetTextureResource::__anona3a4fb5a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — [This = SharedThis(this), InTextureResourcePtr]
82 Если (This->TextureResourceProxyPtr.IsValid())
85   Вызывает This->TextureResourceProxyPtr->ReleaseRenderResource()
86   Вызывает This->TextureResourceProxyPtr.Reset()
89 Записывает в This->TextureResourceProxyPtr значение InTextureResourcePtr
```

<a id="sym-800026"></a>

## FDisplayClusterRender_Texture::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 93 · function

```
void FDisplayClusterRender_Texture::CreateTexture(const void * InTextureData,const uint32 InComponentDepth,const uint32 InBytesPerComponent,uint32_t InWidth,uint32_t InHeight,bool bInHasCPUAccess)
```

AST · строки 93–110

```
96 Если (FApp::CanEverRender())
99   Объявляет — TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe> NewResource = MakeShared<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>(InTextureData, InComponentDepth, InBytesPerComponent, InWidth, InHeight, bInHasCPUAccess);
100   Если (NewResource.IsValid())
102     Вызывает NewResource->InitializeRenderResource()
103     Вызывает SetTextureResource(NewResource)
105   Иначе
107     Вызывает SetTextureResource(nullptr)
```

<a id="sym-800027"></a>

## FDisplayClusterRender_Texture::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 112 · function

```
int32 FDisplayClusterRender_Texture::GetDataCacheTimeOutInFrames()
```

Возвращает результат FMath::Max с аргументами 0, GDisplayClusterRender_TextureCacheTimeOutInFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FMath::Max(0, GDisplayClusterRender_TextureCacheTimeOutInFrames)
```

<a id="sym-800028"></a>

## FDisplayClusterRender_Texture::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.cpp, строка 117 · function

```
bool FDisplayClusterRender_Texture::IsDataCacheEnabled()
```

Результат определяет оператор != для левого операнда GDisplayClusterRender_TextureCacheEnable и правого операнда 0.

AST · строки 117–120

```
119 Возвращает GDisplayClusterRender_TextureCacheEnable != 0
```

<a id="sym-800029"></a>

## FDisplayClusterRender_Texture::FDisplayClusterRender_Texture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 16 · prototype

```
FDisplayClusterRender_Texture::FDisplayClusterRender_Texture(const FString & InUniqueTextureName)
```

[Разбор связанной реализации](symbols-0801.md#sym-800021)

<a id="sym-800030"></a>

## FDisplayClusterRender_Texture::~FDisplayClusterRender_Texture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 17 · prototype

```
FDisplayClusterRender_Texture::~FDisplayClusterRender_Texture()
```

[Разбор связанной реализации](symbols-0801.md#sym-800022)

<a id="sym-800031"></a>

## FDisplayClusterRender_Texture::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 20 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterRender_Texture::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает AsShared()
```

<a id="sym-800032"></a>

## FDisplayClusterRender_Texture::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 25 · function

```
TSharedPtr<const IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterRender_Texture::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает AsShared()
```

<a id="sym-800033"></a>

## FDisplayClusterRender_Texture::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 30 · prototype

```
void FDisplayClusterRender_Texture::CreateTexture(const void * InTextureData,const uint32 InComponentDepth,const uint32 InBitDepth,uint32_t InWidth,uint32_t InHeight,bool bInHasCPUAccess=false)
```

[Разбор связанной реализации](symbols-0801.md#sym-800026)

<a id="sym-800034"></a>

## FDisplayClusterRender_Texture::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 32 · function

```
bool FDisplayClusterRender_Texture::IsEnabled() const
```

AST · строки 32–36

```
34 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
35 Возвращает TextureResource.IsValid() && TextureResource->IsRenderResourceInitialized()
```

<a id="sym-800035"></a>

## FDisplayClusterRender_Texture::GetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 38 · function

```
void * FDisplayClusterRender_Texture::GetData() const
```

AST · строки 38–42

```
40 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
41 Возвращает TextureResource ? TextureResource->GetTextureData() : nullptr
```

<a id="sym-800036"></a>

## FDisplayClusterRender_Texture::GetWidth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 44 · function

```
uint32_t FDisplayClusterRender_Texture::GetWidth() const
```

AST · строки 44–48

```
46 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
47 Возвращает TextureResource.IsValid() ? TextureResource->GetWidth() : 0
```

<a id="sym-800037"></a>

## FDisplayClusterRender_Texture::GetHeight

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 50 · function

```
uint32_t FDisplayClusterRender_Texture::GetHeight() const
```

AST · строки 50–54

```
52 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
53 Возвращает TextureResource.IsValid() ? TextureResource->GetHeight() : 0
```

<a id="sym-800038"></a>

## FDisplayClusterRender_Texture::GetPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 56 · function

```
EPixelFormat FDisplayClusterRender_Texture::GetPixelFormat() const
```

AST · строки 56–60

```
58 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
59 Возвращает TextureResource.IsValid() ? TextureResource->GetPixelFormat() : PF_Unknown
```

<a id="sym-800039"></a>

## FDisplayClusterRender_Texture::GetComponentDepth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 62 · function

```
uint32 FDisplayClusterRender_Texture::GetComponentDepth() const
```

AST · строки 62–66

```
64 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
65 Возвращает TextureResource.IsValid() ? TextureResource->GetComponentDepth() : 0
```

<a id="sym-800040"></a>

## FDisplayClusterRender_Texture::GetRHITexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 68 · function

```
FRHITexture * FDisplayClusterRender_Texture::GetRHITexture() const
```

AST · строки 68–72

```
70 Объявляет — const TSharedPtr<FDisplayClusterRender_TextureResource, ESPMode::ThreadSafe>& TextureResource = GetTextureResource();
71 Возвращает TextureResource.IsValid() ? TextureResource->TextureRHI : nullptr
```

<a id="sym-800041"></a>

## FDisplayClusterRender_Texture::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 76 · prototype

```
int32 FDisplayClusterRender_Texture::GetDataCacheTimeOutInFrames()
```

[Разбор связанной реализации](symbols-0801.md#sym-800027)

Комментарий исходника

```
Return DataCache timeout in frames.
```

<a id="sym-800042"></a>

## FDisplayClusterRender_Texture::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 79 · prototype

```
bool FDisplayClusterRender_Texture::IsDataCacheEnabled()
```

[Разбор связанной реализации](symbols-0801.md#sym-800028)

Комментарий исходника

```
Return true if DataCache is enabled.
```

<a id="sym-800043"></a>

## FDisplayClusterRender_Texture::GetDataCacheName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 82 · function

```
const FString & FDisplayClusterRender_Texture::GetDataCacheName() const
```

Границы Ctags · строки 82–85

```
84 Возвращает UniqueTextureName
```

<a id="sym-800044"></a>

## FDisplayClusterRender_Texture::ReleaseDataCacheItem

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 88 · function

```
void FDisplayClusterRender_Texture::ReleaseDataCacheItem()
```

Передаёт управление SetTextureResource с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает SetTextureResource(nullptr)
```

<a id="sym-800045"></a>

## FDisplayClusterRender_Texture::SetTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 97 · prototype

```
void FDisplayClusterRender_Texture::SetTextureResource(const TSharedPtr<FDisplayClusterRender_TextureResource,ESPMode::ThreadSafe> & InTextureResourcePtr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800024)

Комментарий исходника

```
Set new texture resource.
```

<a id="sym-800046"></a>

## FDisplayClusterRender_Texture::GetTextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_Texture.h, строка 100 · prototype

```
const TSharedPtr<FDisplayClusterRender_TextureResource,ESPMode::ThreadSafe> & FDisplayClusterRender_Texture::GetTextureResource() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800023)

Комментарий исходника

```
Get texture resource: supports both the game thread and the rendering thread.
```

<a id="sym-800047"></a>

## FDisplayClusterRender_TextureResource::FDisplayClusterRender_TextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 10 · function

```
FDisplayClusterRender_TextureResource::FDisplayClusterRender_TextureResource(const void * InTextureData,const uint32 InComponentDepth,const uint32 InBitDepth,uint32_t InWidth,uint32_t InHeight,bool bInHasCPUAccess)
```

AST · строки 10–70

```
12 Вызывает check(InTextureData)
13 Вызывает check(InWidth > 0)
14 Вызывает check(InHeight > 0)
16 Вызывает check(InComponentDepth > 0 && InComponentDepth <= 4)
17 Вызывает check(InBitDepth == 8 || InBitDepth == 16 || InBitDepth == 32)
19 Записывает в bHasCPUAccess значение bInHasCPUAccess
21 Объявляет — static const EPixelFormat DestPixelFormatMapping[4][4] = { { PF_G8, PF_G16, PF_Unknown, PF_Unknown }, { PF_R8G8, PF_G16R16, PF_Unknown, PF_Unknown }, { PF_R8G8B8A8, PF_Unknown, PF_Unknown, PF_Unknown }, { PF_R8G8B8A8, PF_Unknown, PF_Unknown, PF_A32B32G32R32F} };
29 Объявляет — const EPixelFormat DestPixelFormat = DestPixelFormatMapping[InComponentDepth - 1][(InBitDepth>>3) - 1];
30 Вызывает check(DestPixelFormat != PF_Unknown)
33 Объявляет — const int32 DestNumComponents = GPixelFormats[DestPixelFormat].NumComponents;
35 Объявляет — const uint32 DataSize = CalculateImageBytes(InWidth, InHeight, 1, DestPixelFormat);
36 Записывает в TextureData значение FMemory::Malloc(DataSize)
38 Объявляет — const size_t SrcPixelSize = InComponentDepth * (InBitDepth >> 3);
39 Объявляет — const size_t DestPixelSize = DestNumComponents * (InBitDepth >> 3);
41 Если (SrcPixelSize == DestPixelSize)
43   Вызывает FMemory::Memcpy(TextureData, InTextureData, DataSize)
45 Иначе
47   Вызывает check(SrcPixelSize < DestPixelSize)
49   Вызывает FMemory::Memset(TextureData, 0, DataSize)
51   Объявляет — const uint32 TotalPixels = InWidth * InHeight;
52   Объявляет — uint8* DestPixel = (uint8*)TextureData;
53   Объявляет — uint8* SrcPixel = (uint8*)InTextureData;
56   Цикл — for (uint32 PixelIndex = 0; PixelIndex < TotalPixels; PixelIndex++)
58     Вызывает FMemory::Memcpy(DestPixel, SrcPixel, SrcPixelSize)
60     Обновляет DestPixel операцией += с DestPixelSize
61     Обновляет SrcPixel операцией += с SrcPixelSize
66 Записывает в PixelFormat значение DestPixelFormat
67 Записывает в Width значение InWidth
68 Записывает в Height значение InHeight
69 Записывает в ComponentDepth значение InComponentDepth
```

<a id="sym-800048"></a>

## FDisplayClusterRender_TextureResource::~FDisplayClusterRender_TextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 72 · function

```
FDisplayClusterRender_TextureResource::~FDisplayClusterRender_TextureResource()
```

Передаёт управление ReleaseTextureData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает ReleaseTextureData()
```

<a id="sym-800049"></a>

## FDisplayClusterRender_TextureResource::InitializeRenderResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 78 · function

```
void FDisplayClusterRender_TextureResource::InitializeRenderResource()
```

AST · строки 78–87

```
80 Записывает в bRenderResourceInitialized значение true
83 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderTextureResource_Initialize)([This = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { This->InitResource(RHICmdList); })
```

<a id="sym-800050"></a>

## FDisplayClusterRender_TextureResource::InitializeRenderResource::__anonb2782b420102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 84 · function

```
FDisplayClusterRender_TextureResource::InitializeRenderResource::__anonb2782b420102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [This = SharedThis(this)]
85 Вызывает This->InitResource(RHICmdList)
```

<a id="sym-800051"></a>

## FDisplayClusterRender_TextureResource::ReleaseRenderResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 89 · function

```
void FDisplayClusterRender_TextureResource::ReleaseRenderResource()
```

AST · строки 89–98

```
91 Записывает в bRenderResourceInitialized значение false
94 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRenderTextureResource_Release)([This = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { This->ReleaseResource(); })
```

<a id="sym-800052"></a>

## FDisplayClusterRender_TextureResource::ReleaseRenderResource::__anonb2782b420202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 95 · function

```
FDisplayClusterRender_TextureResource::ReleaseRenderResource::__anonb2782b420202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [This = SharedThis(this)]
96 Вызывает This->ReleaseResource()
```

<a id="sym-800053"></a>

## FDisplayClusterRender_TextureResource::ReleaseTextureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 100 · function

```
void FDisplayClusterRender_TextureResource::ReleaseTextureData()
```

AST · строки 100–109

```
102 Если (TextureData != nullptr)
104   Вызывает FMemory::Free(TextureData)
105   Записывает в TextureData значение nullptr
107   Записывает в bHasCPUAccess значение false
```

<a id="sym-800054"></a>

## FDisplayClusterRender_TextureResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.cpp, строка 111 · function

```
void FDisplayClusterRender_TextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 111–137

```
113 Вызывает check(IsInRenderingThread())
115 Если (TextureData == nullptr)
118   Завершает вызов без значения
121 Объявляет — const uint32 DataSize = CalculateImageBytes(Width, Height, 1, PixelFormat);
122 Объявляет — FResourceBulkDataArrayView BulkDataInterface(TextureData, DataSize);
125 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DisplayClusterRender_TextureResource"), Width, Height, PixelFormat) .SetFlags(ETextureCreateFlags::ShaderResource) .SetInitActionBulkData(&BulkDataInterface);
130 Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
133 Если (bHasCPUAccess == false)
135   Вызывает ReleaseTextureData()
```

<a id="sym-800055"></a>

## FDisplayClusterRender_TextureResource::FDisplayClusterRender_TextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 17 · prototype

```
FDisplayClusterRender_TextureResource::FDisplayClusterRender_TextureResource(const void * InTextureData,const uint32 InComponentDepth,const uint32 InBitDepth,uint32_t InWidth,uint32_t InHeight,bool bInHasCPUAccess)
```

[Разбор связанной реализации](symbols-0801.md#sym-800047)

<a id="sym-800056"></a>

## FDisplayClusterRender_TextureResource::~FDisplayClusterRender_TextureResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 18 · prototype

```
FDisplayClusterRender_TextureResource::~FDisplayClusterRender_TextureResource()
```

[Разбор связанной реализации](symbols-0801.md#sym-800048)

<a id="sym-800057"></a>

## FDisplayClusterRender_TextureResource::InitRHI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 21 · prototype

```
void FDisplayClusterRender_TextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0801.md#sym-800054)

Комментарий исходника

```
~FTextureResource
```

<a id="sym-800058"></a>

## FDisplayClusterRender_TextureResource::ReleaseTextureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 25 · prototype

```
void FDisplayClusterRender_TextureResource::ReleaseTextureData()
```

[Разбор связанной реализации](symbols-0801.md#sym-800053)

Комментарий исходника

```
Release texture data from memory.
```

<a id="sym-800059"></a>

## FDisplayClusterRender_TextureResource::InitializeRenderResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 28 · prototype

```
void FDisplayClusterRender_TextureResource::InitializeRenderResource()
```

[Разбор связанной реализации](symbols-0801.md#sym-800049)

Комментарий исходника

```
Initializes the render resource.
```

<a id="sym-800060"></a>

## FDisplayClusterRender_TextureResource::ReleaseRenderResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 31 · prototype

```
void FDisplayClusterRender_TextureResource::ReleaseRenderResource()
```

[Разбор связанной реализации](symbols-0801.md#sym-800051)

Комментарий исходника

```
Prepares the resource for deletion.
```

<a id="sym-800061"></a>

## FDisplayClusterRender_TextureResource::HasCPUAccess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 34 · function

```
bool FDisplayClusterRender_TextureResource::HasCPUAccess() const
```

AST · строки 34–37

```
36 Возвращает bHasCPUAccess
```

<a id="sym-800062"></a>

## FDisplayClusterRender_TextureResource::IsRenderResourceInitialized

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 40 · function

```
bool FDisplayClusterRender_TextureResource::IsRenderResourceInitialized() const
```

AST · строки 40–43

```
42 Возвращает bRenderResourceInitialized
```

<a id="sym-800063"></a>

## FDisplayClusterRender_TextureResource::GetTextureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 46 · function

```
void * FDisplayClusterRender_TextureResource::GetTextureData() const
```

AST · строки 46–49

```
48 Возвращает TextureData
```

<a id="sym-800064"></a>

## FDisplayClusterRender_TextureResource::GetWidth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 52 · function

```
uint32_t FDisplayClusterRender_TextureResource::GetWidth() const
```

AST · строки 52–55

```
54 Возвращает Width
```

<a id="sym-800065"></a>

## FDisplayClusterRender_TextureResource::GetHeight

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 58 · function

```
uint32_t FDisplayClusterRender_TextureResource::GetHeight() const
```

AST · строки 58–61

```
60 Возвращает Height
```

<a id="sym-800066"></a>

## FDisplayClusterRender_TextureResource::GetPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 64 · function

```
EPixelFormat FDisplayClusterRender_TextureResource::GetPixelFormat() const
```

AST · строки 64–67

```
66 Возвращает PixelFormat
```

<a id="sym-800067"></a>

## FDisplayClusterRender_TextureResource::GetComponentDepth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_TextureResource.h, строка 70 · function

```
uint32 FDisplayClusterRender_TextureResource::GetComponentDepth() const
```

AST · строки 70–73

```
72 Возвращает ComponentDepth
```

<a id="sym-800068"></a>

## UE::DisplayCluster::DeviceBaseHelpers::GetDisplayClusterAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 55 · function

```
IDisplayCluster & UE::DisplayCluster::DeviceBaseHelpers::GetDisplayClusterAPI()
```

Границы Ctags · строки 55–60

```
57 Объявляет — static IDisplayCluster& DisplayClusterAPISingleton = IDisplayCluster::Get();
59 Возвращает DisplayClusterAPISingleton
```

<a id="sym-800069"></a>

## FDisplayClusterDeviceBase::FDisplayClusterDeviceBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 75 · function

```
FDisplayClusterDeviceBase::FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode InRenderFrameMode)
```

AST · строки 75–81

```
76 Инициализирует — : RenderFrameMode(InRenderFrameMode)
78 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Created DCRenderDevice")
80 Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FDisplayClusterDeviceBase::OnBackBufferReadyToPresent)
```

<a id="sym-800070"></a>

## FDisplayClusterDeviceBase::~FDisplayClusterDeviceBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 83 · function

```
FDisplayClusterDeviceBase::~FDisplayClusterDeviceBase()
```

AST · строки 83–88

```
87 Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().RemoveAll(this)
```

<a id="sym-800071"></a>

## FDisplayClusterDeviceBase::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 90 · function

```
FDisplayClusterViewportManager * FDisplayClusterDeviceBase::GetViewportManager() const
```

AST · строки 90–93

```
92 Возвращает ViewportManagerWeakPtr.IsValid() ? ViewportManagerWeakPtr.Pin().Get() : nullptr
```

<a id="sym-800072"></a>

## FDisplayClusterDeviceBase::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 95 · function

```
FDisplayClusterViewportManagerProxy * FDisplayClusterDeviceBase::GetViewportManagerProxy_RenderThread() const
```

AST · строки 95–98

```
97 Возвращает ViewportManagerProxyWeakPtr.IsValid() ? ViewportManagerProxyWeakPtr.Pin().Get() : nullptr
```

<a id="sym-800073"></a>

## FDisplayClusterDeviceBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 104 · function

```
bool FDisplayClusterDeviceBase::Initialize()
```

AST · строки 104–112

```
106 Если (GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Disabled)
108   Возвращает false
111 Возвращает true
```

<a id="sym-800074"></a>

## FDisplayClusterDeviceBase::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 114 · function

```
void FDisplayClusterDeviceBase::StartScene(UWorld * InWorld)
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-800075"></a>

## FDisplayClusterDeviceBase::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 118 · function

```
void FDisplayClusterDeviceBase::EndScene()
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-800076"></a>

## FDisplayClusterDeviceBase::OnBackBufferReadyToPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 122 · function

```
void FDisplayClusterDeviceBase::OnBackBufferReadyToPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

AST · строки 122–143

```
124 Если (CustomPresentHandler)
126   Завершает вызов без значения
129 Если (GEngine->GameViewport && GEngine->GameViewport->Viewport == Window.GetViewport().Get())
132   Объявляет — TSharedPtr<IDisplayClusterRenderSyncPolicy> SyncPolicy = GDisplayCluster->GetRenderMgr()->GetCurrentSynchronizationPolicy();
133   Вызывает check(SyncPolicy.IsValid())
136   Записывает в CustomPresentHandler значение CreatePresentationObject(GEngine->GameViewport->Viewport, SyncPolicy)
137   Вызывает check(CustomPresentHandler)
139   Вызывает ViewportProvider.SetCustomPresent(CustomPresentHandler)
141   Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterCustomPresentSet().Broadcast()
```

<a id="sym-800077"></a>

## FDisplayClusterDeviceBase::GetPresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 145 · function

```
IDisplayClusterPresentation * FDisplayClusterDeviceBase::GetPresentation() const
```

AST · строки 145–148

```
147 Возвращает CustomPresentHandler
```

<a id="sym-800078"></a>

## FDisplayClusterDeviceBase::IsStereoEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 153 · function

```
bool FDisplayClusterDeviceBase::IsStereoEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-800079"></a>

## FDisplayClusterDeviceBase::IsStereoEnabledOnNextFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 158 · function

```
bool FDisplayClusterDeviceBase::IsStereoEnabledOnNextFrame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-800080"></a>

## FDisplayClusterDeviceBase::EnableStereo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 163 · function

```
bool FDisplayClusterDeviceBase::EnableStereo(bool stereo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-800081"></a>

## FDisplayClusterDeviceBase::GetViewPassForIndex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 168 · function

```
EStereoscopicPass FDisplayClusterDeviceBase::GetViewPassForIndex(bool bStereoRequested,int32 ViewIndex) const
```

AST · строки 168–201

```
170 Если (bStereoRequested)
172   Если (IsInRenderingThread())
174     Если (IDisplayClusterViewportManagerProxy* ViewportManagerProxy = GetViewportManagerProxy_RenderThread())
176       Объявляет — uint32 ViewportContextNum = 0;
177       Объявляет — IDisplayClusterViewportProxy* ViewportProxy = ViewportManagerProxy->FindViewport_RenderThread(ViewIndex, &ViewportContextNum);
178       Если (ViewportProxy)
180         Объявляет — const FDisplayClusterViewport_Context& Context = ViewportProxy->GetContexts_RenderThread()[ViewportContextNum];
181         Возвращает Context.StereoscopicPass
185   Иначе
187     Если (IDisplayClusterViewportManager* ViewportManager = GetViewportManager())
189       Объявляет — uint32 ViewportContextNum = 0;
190       Объявляет — IDisplayClusterViewport* ViewportPtr = ViewportManager->FindViewport(ViewIndex, &ViewportContextNum);
191       Если (ViewportPtr)
193         Объявляет — const FDisplayClusterViewport_Context& Context = ViewportPtr->GetContexts()[ViewportContextNum];
194         Возвращает Context.StereoscopicPass
200 Возвращает EStereoscopicPass::eSSP_FULL
```

<a id="sym-800082"></a>

## FDisplayClusterDeviceBase::AdjustViewRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 203 · function

```
void FDisplayClusterDeviceBase::AdjustViewRect(int32 StereoViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

AST · строки 203–235

```
205 Вызывает check(IsInGameThread())
207 Если (!FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
209   Завершает вызов без значения
212 Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
213 Если (ViewportManager == nullptr || ViewportManager->GetConfiguration().IsSceneOpened() == false)
215   Завершает вызов без значения
218 Объявляет — uint32 ViewportContextNum = 0;
219 Объявляет — IDisplayClusterViewport* ViewportPtr = ViewportManager->FindViewport(StereoViewIndex, &ViewportContextNum);
220 Если (ViewportPtr == nullptr)
222   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Viewport StereoViewIndex='%i' not found", StereoViewIndex)
223   Завершает вызов без значения
226 Объявляет — const FIntRect& ViewRect = ViewportPtr->GetContexts()[ViewportContextNum].RenderTargetRect;
228 Записывает в X значение ViewRect.Min.X
229 Записывает в Y значение ViewRect.Min.Y
231 Записывает в SizeX значение ViewRect.Width()
232 Записывает в SizeY значение ViewRect.Height()
234 Вызывает UE_LOGF(LogDisplayClusterRender, Verbose, "Adjusted view rect: Viewport='%ls', ViewIndex=%d, [%d,%d - %d,%d]", *ViewportPtr->GetId(), ViewportContextNum, ViewRect.Min.X, ViewRect.Min.Y, ViewRect.Max.X, ViewRect.Max.Y)
```

<a id="sym-800083"></a>

## FDisplayClusterDeviceBase::CalculateStereoViewOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 237 · function

```
void FDisplayClusterDeviceBase::CalculateStereoViewOffset(const int32 StereoViewIndex,FRotator & ViewRotation,const float WorldToMeters,FVector & ViewLocation)
```

AST с фрагментами · строки 237–272

```
239 Вызывает check(IsInGameThread())
240 Вызывает check(WorldToMeters > 0.f)
242 Если (!FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
244   Завершает вызов без значения
247 Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
249 Объявляет — uint32 ViewportContextNum = 0;
250 Объявляет — IDisplayClusterViewport* ViewportPtr = ViewportManager ? ViewportManager->FindViewport(StereoViewIndex, &ViewportContextNum) : nullptr;
251 Если (ViewportPtr == nullptr)
253   Завершает вызов без значения
259 Если (ViewportPtr->CalculateView(ViewportContextNum, ViewLocation, ViewRotation, WorldToMeters) == false)
261   Ветка препроцессора — #if WITH_EDITOR
263     Объявляет — static const bool bIsEditorOperationMode = DeviceBaseHelpers::GetDisplayClusterAPI().GetOperationMode() == EDisplayClusterOperationMode::Editor;
264     Если (!bIsEditorOperationMode)
264       Операция — 
267   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Couldn't compute view parameters for Viewport %ls, ViewIdx: %d", *ViewportPtr->GetId(), ViewportContextNum)
271 Вызывает UE_LOGF(LogDisplayClusterRender, VeryVerbose, "ViewLoc: %ls, ViewRot: %ls", *ViewLocation.ToString(), *ViewRotation.ToString())
```

<a id="sym-800084"></a>

## FDisplayClusterDeviceBase::GetStereoProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 274 · function

```
FMatrix FDisplayClusterDeviceBase::GetStereoProjectionMatrix(const int32 StereoViewIndex) const
```

AST · строки 274–301

```
276 Вызывает check(IsInGameThread())
278 Объявляет — FMatrix PrjMatrix = FMatrix::Identity;
279 Если (!FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
281   Возвращает PrjMatrix
284 Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
285 Если (ViewportManager && ViewportManager->GetConfiguration().IsSceneOpened())
287   Объявляет — uint32 ViewportContextNum = 0;
288   Объявляет — IDisplayClusterViewport* ViewportPtr = ViewportManager->FindViewport(StereoViewIndex, &ViewportContextNum);
289   Если (ViewportPtr == nullptr)
291     Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Viewport StereoViewIndex='%i' not found", StereoViewIndex)
293   Иначе
294     Если (ViewportPtr->GetProjectionMatrix(ViewportContextNum, PrjMatrix) == false)
296       Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Got invalid projection matrix: Viewport %ls, ViewIdx: %d", *ViewportPtr->GetId(), ViewportContextNum)
300 Возвращает PrjMatrix
```

<a id="sym-800085"></a>

## FDisplayClusterDeviceBase::HasExternalViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 303 · function

```
bool FDisplayClusterDeviceBase::HasExternalViewState(const int32 StereoViewIndex) const
```

AST · строки 303–309

```
305 Вызывает check(IsInGameThread())
308 Возвращает FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex)
```

<a id="sym-800086"></a>

## FDisplayClusterDeviceBase::GetExternalViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 311 · function

```
FSceneViewStateInterface * FDisplayClusterDeviceBase::GetExternalViewState(const int32 StereoViewIndex)
```

AST · строки 311–330

```
313 Вызывает check(IsInGameThread())
314 Вызывает check(FDisplayClusterViewportStereoscopicPass::IsValidStereoViewIndex(StereoViewIndex))
316 Объявляет — FDisplayClusterViewportManager* ViewportManager = GetViewportManager();
317 Если (ViewportManager && ViewportManager->GetConfiguration().IsSceneOpened())
319   Объявляет — uint32 ViewportContextNum = 0;
320   Если (FDisplayClusterViewport* ViewportPtr = ViewportManager->ImplFindViewport(StereoViewIndex, &ViewportContextNum))
322     Объявляет — TSharedPtr<FSceneViewStateReference, ESPMode::ThreadSafe> ViewState = ViewportPtr->GetOrCreateViewState(ViewportContextNum);
323     Возвращает ViewState.IsValid() ? ViewState->GetReference() : nullptr
326   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Viewport StereoViewIndex='%i' not found", StereoViewIndex)
329 Возвращает nullptr
```

<a id="sym-800087"></a>

## FDisplayClusterDeviceBase::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 332 · function

```
bool FDisplayClusterDeviceBase::BeginNewFrame(FViewport * InViewport,UWorld * InWorld,FDisplayClusterRenderFrame & OutRenderFrame)
```

AST · строки 332–365

```
334 Вызывает check(IsInGameThread())
335 Вызывает check(InViewport)
337 Если (ADisplayClusterRootActor* RootActor = DeviceBaseHelpers::GetDisplayClusterAPI().GetGameMgr()->GetRootActor())
339   Если (IDisplayClusterViewportManager* ViewportManagerPtr = RootActor->GetOrCreateViewportManager())
341     Объявляет — const FString LocalNodeId = DeviceBaseHelpers::GetDisplayClusterAPI().GetConfigMgr()->GetLocalNodeId();
344     Объявляет — FDisplayClusterViewport_PreviewSettings NewPreviewSettings = RootActor->GetPreviewSettings(true);
345     Записывает в NewPreviewSettings.bPreviewEnable значение false
348     Вызывает ViewportManagerPtr->GetConfiguration().SetPreviewSettings(NewPreviewSettings)
351     Если (ViewportManagerPtr->GetConfiguration().UpdateConfigurationForClusterNode(RenderFrameMode, InWorld, LocalNodeId))
353       Если (ViewportManagerPtr->BeginNewFrame(InViewport, OutRenderFrame))
356         Записывает в DesiredNumberOfViews значение OutRenderFrame.DesiredNumberOfViews
358         Возвращает true
364 Возвращает false
```

<a id="sym-800088"></a>

## FDisplayClusterDeviceBase::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 367 · function

```
void FDisplayClusterDeviceBase::InitializeNewFrame()
```

AST · строки 367–391

```
369 Вызывает check(IsInGameThread())
371 Если (ADisplayClusterRootActor* RootActor = DeviceBaseHelpers::GetDisplayClusterAPI().GetGameMgr()->GetRootActor())
373   Если (IDisplayClusterViewportManager* ViewportManager = RootActor->GetOrCreateViewportManager())
376     Записывает в ViewportManagerWeakPtr значение ViewportManager->ToSharedRef()
379     Вызывает ViewportManager->InitializeNewFrame()
381     Объявляет — FDisplayClusterViewportManagerProxy* ViewportManagerProxyPtr = static_cast<FDisplayClusterViewportManagerProxy*>(ViewportManager->GetProxy());
384     Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterDevice_SetViewportManagerProxy)( [DCRenderDevice = SharedThis(this), NewViewportManagerProxy = ViewportManagerProxyPtr->AsShared()](FRHICommandListImmediate& RHICmdList) { DCRenderDevice->ViewportManagerProxyWeakPtr = NewViewportManagerProxy; })
```

<a id="sym-800089"></a>

## FDisplayClusterDeviceBase::InitializeNewFrame::__anon411e0baf0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 386 · function

```
FDisplayClusterDeviceBase::InitializeNewFrame::__anon411e0baf0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [DCRenderDevice = SharedThis(this), NewViewportManagerProxy = ViewportManagerProxyPtr->AsShared()]
387 Записывает в DCRenderDevice->ViewportManagerProxyWeakPtr значение NewViewportManagerProxy
```

<a id="sym-800090"></a>

## FDisplayClusterDeviceBase::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 393 · function

```
void FDisplayClusterDeviceBase::FinalizeNewFrame()
```

AST · строки 393–403

```
395 Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
396 Если (ViewportManager)
398   Вызывает ViewportManager->FinalizeNewFrame()
402 Вызывает ViewportManagerWeakPtr.Reset()
```

<a id="sym-800091"></a>

## FDisplayClusterDeviceBase::RenderTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 407 · function

```
void FDisplayClusterDeviceBase::RenderTexture_RenderThread(class FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FVector2f WindowSize) const
```

AST · строки 407–446

```
409 Объявляет — const FIntVector SrcSize = SrcTexture->Desc.GetSize();
410 Объявляет — const FIntVector DstSize = BackBuffer->Desc.GetSize();
412 Объявляет — FRHICopyTextureInfo CopyInfo;
413 Записывает в CopyInfo.Size.X значение FMath::Min(SrcSize.X, DstSize.X)
414 Записывает в CopyInfo.Size.Y значение FMath::Min(SrcSize.Y, DstSize.Y)
417 Записывает в SrcTexture значение FDisplayClusterGuiLayerController::Get().ProcessFinalTexture_RenderThread(GraphBuilder, SrcTexture)
419 Если (SrcTexture->Desc.Format != BackBuffer->Desc.Format)
422   Объявляет — FRDGDrawTextureInfo DrawInfo;
423   Записывает в DrawInfo.Size значение FIntPoint(CopyInfo.Size.X, CopyInfo.Size.Y)
424   Вызывает AddDrawTexturePass(GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), SrcTexture, BackBuffer, DrawInfo)
426 Иначе
428   Вызывает AddCopyTexturePass(GraphBuilder, SrcTexture, BackBuffer, CopyInfo)
431 Если (RenderFrameMode == EDisplayClusterRenderFrameMode::Stereo)
433   Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = GetViewportManagerProxy_RenderThread())
436     Вызывает ViewportManagerProxy->ImplResolveFrameTargetToBackBuffer_RenderThread(GraphBuilder, 1, 1, BackBuffer, WindowSize)
440 Объявляет — const bool bClearTextureEnabled = CVarClearTextureEnabled.GetValueOnRenderThread() != 0;
441 Если (bClearTextureEnabled)
444   Вызывает AddClearRenderTargetPass(GraphBuilder, SrcTexture)
```

<a id="sym-800092"></a>

## FDisplayClusterDeviceBase::CalculateRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 452 · function

```
void FDisplayClusterDeviceBase::CalculateRenderTargetSize(const class FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

AST · строки 452–456

```
454 Записывает в InOutSizeX значение FMath::Max(1, (int32)InOutSizeX)
455 Записывает в InOutSizeY значение FMath::Max(1, (int32)InOutSizeY)
```

<a id="sym-800093"></a>

## FDisplayClusterDeviceBase::NeedReAllocateViewportRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 458 · function

```
bool FDisplayClusterDeviceBase::NeedReAllocateViewportRenderTarget(const class FViewport & Viewport)
```

AST · строки 458–482

```
460 Вызывает check(IsInGameThread())
463 Объявляет — const FIntPoint rtSize = Viewport.GetRenderTargetTextureSizeXY();
466 Объявляет — uint32 newSizeX = rtSize.X;
467 Объявляет — uint32 newSizeY = rtSize.Y;
469 Вызывает CalculateRenderTargetSize(Viewport, newSizeX, newSizeY)
472 Объявляет — const bool Result = (newSizeX != rtSize.X || newSizeY != rtSize.Y);
474 Вызывает UE_LOGF(LogDisplayClusterRender, Verbose, "Is reallocate viewport render target needed: %d", Result ? 1 : 0)
476 Если (Result)
478   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Need to re-allocate render target: cur %d:%d, new %d:%d", rtSize.X, rtSize.Y, newSizeX, newSizeY)
481 Возвращает Result
```

<a id="sym-800094"></a>

## FDisplayClusterDeviceBase::StartFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 487 · function

```
void FDisplayClusterDeviceBase::StartFinalPostprocessSettings(FPostProcessSettings * StartPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

AST · строки 487–501

```
489 Вызывает check(IsInGameThread())
492 Если (StereoPassType != EStereoscopicPass::eSSP_FULL && StartPostProcessingSettings)
494   Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
495   Объявляет — uint32 ContextNum = 0;
496   Если (IDisplayClusterViewport* Viewport = ViewportManager ? ViewportManager->FindViewport(StereoViewIndex, &ContextNum) : nullptr)
498     Вызывает Viewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(Viewport, ContextNum, IDisplayClusterViewport_CustomPostProcessSettings ::ERenderPass::Start, *StartPostProcessingSettings)
```

<a id="sym-800095"></a>

## FDisplayClusterDeviceBase::OverrideFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 503 · function

```
bool FDisplayClusterDeviceBase::OverrideFinalPostprocessSettings(FPostProcessSettings * OverridePostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex,float & BlendWeight)
```

AST · строки 503–519

```
505 Вызывает check(IsInGameThread())
508 Если (StereoPassType != EStereoscopicPass::eSSP_FULL)
510   Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
511   Объявляет — uint32 ContextNum = 0;
512   Если (IDisplayClusterViewport* Viewport = ViewportManager ? ViewportManager->FindViewport(StereoViewIndex, &ContextNum) : nullptr)
514     Возвращает Viewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(Viewport, ContextNum, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override, *OverridePostProcessingSettings, &BlendWeight)
518 Возвращает false
```

<a id="sym-800096"></a>

## FDisplayClusterDeviceBase::EndFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.cpp, строка 521 · function

```
void FDisplayClusterDeviceBase::EndFinalPostprocessSettings(FPostProcessSettings * FinalPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

AST · строки 521–535

```
523 Вызывает check(IsInGameThread())
526 Если (StereoPassType != EStereoscopicPass::eSSP_FULL)
528   Объявляет — IDisplayClusterViewportManager* ViewportManager = GetViewportManager();
529   Объявляет — uint32 ContextNum = 0;
530   Если (IDisplayClusterViewport* Viewport = ViewportManager ? ViewportManager->FindViewport(StereoViewIndex, &ContextNum) : nullptr)
532     Вызывает Viewport->GetViewport_CustomPostProcessSettings().ApplyCustomPostProcess(Viewport, ContextNum, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Final, *FinalPostProcessingSettings)
```

<a id="sym-800097"></a>

## FDisplayClusterDeviceBase::FDisplayClusterDeviceBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 34 · prototype

```
FDisplayClusterDeviceBase::FDisplayClusterDeviceBase()
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-800098"></a>

## FDisplayClusterDeviceBase::FDisplayClusterDeviceBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 35 · prototype

```
FDisplayClusterDeviceBase::FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode InRenderFrameMode)
```

[Разбор связанной реализации](symbols-0801.md#sym-800069)

<a id="sym-800099"></a>

## FDisplayClusterDeviceBase::~FDisplayClusterDeviceBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 36 · prototype

```
FDisplayClusterDeviceBase::~FDisplayClusterDeviceBase()
```

[Разбор связанной реализации](symbols-0801.md#sym-800070)

<a id="sym-800100"></a>

## FDisplayClusterDeviceBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 42 · prototype

```
bool FDisplayClusterDeviceBase::Initialize()
```

[Разбор связанной реализации](symbols-0801.md#sym-800073)

Комментарий исходника

```

IDisplayClusterRenderDevice
```

<a id="sym-800101"></a>

## FDisplayClusterDeviceBase::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 43 · prototype

```
void FDisplayClusterDeviceBase::StartScene(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0801.md#sym-800074)

<a id="sym-800102"></a>

## FDisplayClusterDeviceBase::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 44 · prototype

```
void FDisplayClusterDeviceBase::EndScene()
```

[Разбор связанной реализации](symbols-0801.md#sym-800075)

<a id="sym-800103"></a>

## FDisplayClusterDeviceBase::GetPresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 46 · prototype

```
IDisplayClusterPresentation * FDisplayClusterDeviceBase::GetPresentation() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800077)

<a id="sym-800104"></a>

## FDisplayClusterDeviceBase::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 48 · prototype

```
bool FDisplayClusterDeviceBase::BeginNewFrame(FViewport * InViewport,UWorld * InWorld,FDisplayClusterRenderFrame & OutRenderFrame)
```

[Разбор связанной реализации](symbols-0801.md#sym-800087)

<a id="sym-800105"></a>

## FDisplayClusterDeviceBase::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 50 · prototype

```
void FDisplayClusterDeviceBase::InitializeNewFrame()
```

[Разбор связанной реализации](symbols-0801.md#sym-800088)

<a id="sym-800106"></a>

## FDisplayClusterDeviceBase::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 51 · prototype

```
void FDisplayClusterDeviceBase::FinalizeNewFrame()
```

[Разбор связанной реализации](symbols-0801.md#sym-800090)

<a id="sym-800107"></a>

## FDisplayClusterDeviceBase::IsStereoEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 57 · prototype

```
bool FDisplayClusterDeviceBase::IsStereoEnabled() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800078)

Комментарий исходника

```

IStereoRendering
```

<a id="sym-800108"></a>

## FDisplayClusterDeviceBase::IsStereoEnabledOnNextFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 58 · prototype

```
bool FDisplayClusterDeviceBase::IsStereoEnabledOnNextFrame() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800079)

<a id="sym-800109"></a>

## FDisplayClusterDeviceBase::EnableStereo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 59 · prototype

```
bool FDisplayClusterDeviceBase::EnableStereo(bool bStereoEnabled=true)
```

[Разбор связанной реализации](symbols-0801.md#sym-800080)

<a id="sym-800110"></a>

## FDisplayClusterDeviceBase::AdjustViewRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 60 · prototype

```
void FDisplayClusterDeviceBase::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800082)

<a id="sym-800111"></a>

## FDisplayClusterDeviceBase::CalculateStereoViewOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 61 · prototype

```
void FDisplayClusterDeviceBase::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float WorldToMeters,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0801.md#sym-800083)

<a id="sym-800112"></a>

## FDisplayClusterDeviceBase::GetStereoProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 62 · prototype

```
FMatrix FDisplayClusterDeviceBase::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800084)

<a id="sym-800113"></a>

## FDisplayClusterDeviceBase::HasExternalViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 64 · prototype

```
bool FDisplayClusterDeviceBase::HasExternalViewState(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800085)

<a id="sym-800114"></a>

## FDisplayClusterDeviceBase::GetExternalViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 65 · prototype

```
FSceneViewStateInterface * FDisplayClusterDeviceBase::GetExternalViewState(const int32 ViewIndex)
```

[Разбор связанной реализации](symbols-0801.md#sym-800086)

<a id="sym-800115"></a>

## FDisplayClusterDeviceBase::RenderTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 67 · prototype

```
void FDisplayClusterDeviceBase::RenderTexture_RenderThread(class FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FVector2f WindowSize) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800091)

<a id="sym-800116"></a>

## FDisplayClusterDeviceBase::GetTextSafeRegionBounds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 70 · function

```
FVector2D FDisplayClusterDeviceBase::GetTextSafeRegionBounds() const
```

Возвращает результат FVector2D с аргументами 1.f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FVector2D(1.f, 1.f)
```

<a id="sym-800117"></a>

## FDisplayClusterDeviceBase::GetDesiredNumberOfViews

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 75 · function

```
int32 FDisplayClusterDeviceBase::GetDesiredNumberOfViews(bool bStereoRequested) const
```

Возвращает результат FMath::Max с аргументами 1, DesiredNumberOfViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FMath::Max(1, DesiredNumberOfViews)
```

<a id="sym-800118"></a>

## FDisplayClusterDeviceBase::GetViewPassForIndex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 80 · prototype

```
EStereoscopicPass FDisplayClusterDeviceBase::GetViewPassForIndex(bool bStereoRequested,int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800081)

<a id="sym-800119"></a>

## FDisplayClusterDeviceBase::GetRenderTargetManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 82 · function

```
IStereoRenderTargetManager * FDisplayClusterDeviceBase::GetRenderTargetManager()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 82–83

```
83 Возвращает this
```

<a id="sym-800120"></a>

## FDisplayClusterDeviceBase::ShouldUseSeparateRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 89 · function

```
bool FDisplayClusterDeviceBase::ShouldUseSeparateRenderTarget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–90

```
90 Возвращает true
```

<a id="sym-800121"></a>

## FDisplayClusterDeviceBase::CalculateRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 92 · prototype

```
void FDisplayClusterDeviceBase::CalculateRenderTargetSize(const class FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

[Разбор связанной реализации](symbols-0801.md#sym-800092)

<a id="sym-800122"></a>

## FDisplayClusterDeviceBase::NeedReAllocateViewportRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 93 · prototype

```
bool FDisplayClusterDeviceBase::NeedReAllocateViewportRenderTarget(const class FViewport & Viewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800093)

<a id="sym-800123"></a>

## FDisplayClusterDeviceBase::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 97 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceBase::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-800124"></a>

## FDisplayClusterDeviceBase::StartFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 100 · prototype

```
void FDisplayClusterDeviceBase::StartFinalPostprocessSettings(struct FPostProcessSettings * StartPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

[Разбор связанной реализации](symbols-0801.md#sym-800094)

Комментарий исходника

```
Checks if custom post processing settings is assigned for specific viewport and assign them to be used
```

<a id="sym-800125"></a>

## FDisplayClusterDeviceBase::OverrideFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 101 · prototype

```
bool FDisplayClusterDeviceBase::OverrideFinalPostprocessSettings(struct FPostProcessSettings * OverridePostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex,float & BlendWeight)
```

[Разбор связанной реализации](symbols-0801.md#sym-800095)

<a id="sym-800126"></a>

## FDisplayClusterDeviceBase::EndFinalPostprocessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 102 · prototype

```
void FDisplayClusterDeviceBase::EndFinalPostprocessSettings(struct FPostProcessSettings * FinalPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

[Разбор связанной реализации](symbols-0801.md#sym-800096)

<a id="sym-800127"></a>

## FDisplayClusterDeviceBase::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 105 · prototype

```
FDisplayClusterViewportManager * FDisplayClusterDeviceBase::GetViewportManager() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800071)

Комментарий исходника

```
Get a pointer to the DC ViewportManager if it still exists.
```

<a id="sym-800128"></a>

## FDisplayClusterDeviceBase::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 108 · prototype

```
FDisplayClusterViewportManagerProxy * FDisplayClusterDeviceBase::GetViewportManagerProxy_RenderThread() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800072)

Комментарий исходника

```
Get a pointer to the DC ViewportManagerProxy if it still exists.
```

<a id="sym-800129"></a>

## FDisplayClusterDeviceBase::OnBackBufferReadyToPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterDeviceBase.h, строка 111 · prototype

```
void FDisplayClusterDeviceBase::OnBackBufferReadyToPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0801.md#sym-800076)

<a id="sym-800130"></a>

## FDisplayClusterRenderDeviceFactoryInternal::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterRenderDeviceFactoryInternal.cpp, строка 25 · function

```
TSharedPtr<IDisplayClusterRenderDevice,ESPMode::ThreadSafe> FDisplayClusterRenderDeviceFactoryInternal::Create(const FString & InDeviceType)
```

AST с фрагментами · строки 25–121

```
27 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
30 Если (InDeviceType.Equals(DisplayClusterStrings::args::dev::Mono, ESearchCase::IgnoreCase))
32   Ветка препроцессора — #if PLATFORM_WINDOWS
33     Если (RHIType == ERHIInterfaceType::D3D11)
35       Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating DX11 monoscopic device...")
36       Возвращает MakeShared<FDisplayClusterDeviceMonoscopicDX11, ESPMode::ThreadSafe>()
38     Иначе
38       Если (RHIType == ERHIInterfaceType::D3D12)
40         Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating DX12 monoscopic device...")
41         Возвращает MakeShared<FDisplayClusterDeviceMonoscopicDX12, ESPMode::ThreadSafe>()
43     Фрагмент с неоднозначным синтаксисом — else
45   Если (RHIType == ERHIInterfaceType::Vulkan)
47     Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating Vulkan monoscopic device...")
48     Возвращает MakeShared<FDisplayClusterDeviceMonoscopicVulkan, ESPMode::ThreadSafe>()
52 Иначе
52   Если (InDeviceType.Equals(DisplayClusterStrings::args::dev::QBS, ESearchCase::IgnoreCase))
54     Ветка препроцессора — #if PLATFORM_WINDOWS
55       Если (RHIType == ERHIInterfaceType::D3D11)
57         Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D11 quad buffer stereo device...")
58         Возвращает MakeShared<FDisplayClusterDeviceQuadBufferStereoDX11, ESPMode::ThreadSafe>()
60       Иначе
60         Если (RHIType == ERHIInterfaceType::D3D12)
62           Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D12 quad buffer stereo device...")
63           Возвращает MakeShared<FDisplayClusterDeviceQuadBufferStereoDX12, ESPMode::ThreadSafe>()
65       Фрагмент с неоднозначным синтаксисом — else
67     Если (RHIType == ERHIInterfaceType::Vulkan)
69       Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating Vulkan quad buffer stereo device...")
70       Возвращает MakeShared<FDisplayClusterDeviceQuadBufferStereoVulkan, ESPMode::ThreadSafe>()
74   Иначе
74     Если (InDeviceType.Equals(DisplayClusterStrings::args::dev::SbS, ESearchCase::IgnoreCase))
76       Ветка препроцессора — #if PLATFORM_WINDOWS
77         Если (RHIType == ERHIInterfaceType::D3D11)
79           Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D11 side-by-side stereo device...")
80           Возвращает MakeShared<FDisplayClusterDeviceSideBySideDX11, ESPMode::ThreadSafe>()
82         Иначе
82           Если (RHIType == ERHIInterfaceType::D3D12)
84             Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D12 side-by-side stereo device...")
85             Возвращает MakeShared<FDisplayClusterDeviceSideBySideDX12, ESPMode::ThreadSafe>()
87         Фрагмент с неоднозначным синтаксисом — else
89       Если (RHIType == ERHIInterfaceType::Vulkan)
91         Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating Vulkan side-by-side stereo device...")
92         Возвращает MakeShared<FDisplayClusterDeviceSideBySideVulkan, ESPMode::ThreadSafe>()
96     Иначе
96       Если (InDeviceType.Equals(DisplayClusterStrings::args::dev::TB, ESearchCase::IgnoreCase))
98         Ветка препроцессора — #if PLATFORM_WINDOWS
99           Если (RHIType == ERHIInterfaceType::D3D11)
101             Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D11 top-bottom stereo device...")
102             Возвращает MakeShared<FDisplayClusterDeviceTopBottomDX11, ESPMode::ThreadSafe>()
104           Иначе
104             Если (RHIType == ERHIInterfaceType::D3D12)
106               Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating D3D12 top-bottom stereo device...")
107               Возвращает MakeShared<FDisplayClusterDeviceTopBottomDX12, ESPMode::ThreadSafe>()
109           Фрагмент с неоднозначным синтаксисом — else
111         Если (RHIType == ERHIInterfaceType::Vulkan)
113           Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating Vulkan top-bottom stereo device...")
114           Возвращает MakeShared<FDisplayClusterDeviceTopBottomVulkan, ESPMode::ThreadSafe>()
118 Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "An internal rendering device factory couldn't create a device %ls:%ls", GDynamicRHI->GetName(), *InDeviceType)
120 Возвращает nullptr
```

<a id="sym-800131"></a>

## FDisplayClusterRenderDeviceFactoryInternal::FDisplayClusterRenderDeviceFactoryInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterRenderDeviceFactoryInternal.h, строка 15 · prototype

```
FDisplayClusterRenderDeviceFactoryInternal::FDisplayClusterRenderDeviceFactoryInternal()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800132"></a>

## FDisplayClusterRenderDeviceFactoryInternal::~FDisplayClusterRenderDeviceFactoryInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterRenderDeviceFactoryInternal.h, строка 16 · prototype

```
FDisplayClusterRenderDeviceFactoryInternal::~FDisplayClusterRenderDeviceFactoryInternal()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800133"></a>

## FDisplayClusterRenderDeviceFactoryInternal::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/DisplayClusterRenderDeviceFactoryInternal.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterRenderDevice,ESPMode::ThreadSafe> FDisplayClusterRenderDeviceFactoryInternal::Create(const FString & InDeviceType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800130)

<a id="sym-800134"></a>

## FDisplayClusterDeviceMonoscopicVulkan::FDisplayClusterDeviceMonoscopicVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/DisplayClusterDeviceMonoscopicVulkan.cpp, строка 7 · function

```
FDisplayClusterDeviceMonoscopicVulkan::FDisplayClusterDeviceMonoscopicVulkan()
```

AST · строки 7–10

```
8 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::Mono)
9 Пустое тело функции.
```

<a id="sym-800135"></a>

## FDisplayClusterDeviceMonoscopicVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/DisplayClusterDeviceMonoscopicVulkan.cpp, строка 12 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 12–15

```
14 Возвращает new FDisplayClusterPresentationVulkan(Viewport, SyncPolicy)
```

<a id="sym-800136"></a>

## FDisplayClusterDeviceMonoscopicVulkan::FDisplayClusterDeviceMonoscopicVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/DisplayClusterDeviceMonoscopicVulkan.h, строка 14 · prototype

```
FDisplayClusterDeviceMonoscopicVulkan::FDisplayClusterDeviceMonoscopicVulkan()
```

[Разбор связанной реализации](symbols-0801.md#sym-800134)

<a id="sym-800137"></a>

## FDisplayClusterDeviceMonoscopicVulkan::~FDisplayClusterDeviceMonoscopicVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/DisplayClusterDeviceMonoscopicVulkan.h, строка 15 · prototype

```
FDisplayClusterDeviceMonoscopicVulkan::~FDisplayClusterDeviceMonoscopicVulkan()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800138"></a>

## FDisplayClusterDeviceMonoscopicVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/DisplayClusterDeviceMonoscopicVulkan.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800135)

<a id="sym-800139"></a>

## FDisplayClusterDeviceMonoscopicDX11::FDisplayClusterDeviceMonoscopicDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX11.cpp, строка 9 · function

```
FDisplayClusterDeviceMonoscopicDX11::FDisplayClusterDeviceMonoscopicDX11()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::Mono)
11 Пустое тело функции.
```

<a id="sym-800140"></a>

## FDisplayClusterDeviceMonoscopicDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX11.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX11(Viewport, SyncPolicy)
```

<a id="sym-800141"></a>

## FDisplayClusterDeviceMonoscopicDX11::FDisplayClusterDeviceMonoscopicDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX11.h, строка 14 · prototype

```
FDisplayClusterDeviceMonoscopicDX11::FDisplayClusterDeviceMonoscopicDX11()
```

[Разбор связанной реализации](symbols-0801.md#sym-800139)

<a id="sym-800142"></a>

## FDisplayClusterDeviceMonoscopicDX11::~FDisplayClusterDeviceMonoscopicDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX11.h, строка 15 · prototype

```
FDisplayClusterDeviceMonoscopicDX11::~FDisplayClusterDeviceMonoscopicDX11()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800143"></a>

## FDisplayClusterDeviceMonoscopicDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX11.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800140)

<a id="sym-800144"></a>

## FDisplayClusterDeviceMonoscopicDX12::FDisplayClusterDeviceMonoscopicDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX12.cpp, строка 9 · function

```
FDisplayClusterDeviceMonoscopicDX12::FDisplayClusterDeviceMonoscopicDX12()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::Mono)
11 Пустое тело функции.
```

<a id="sym-800145"></a>

## FDisplayClusterDeviceMonoscopicDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX12.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX12(Viewport, SyncPolicy)
```

<a id="sym-800146"></a>

## FDisplayClusterDeviceMonoscopicDX12::FDisplayClusterDeviceMonoscopicDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX12.h, строка 14 · prototype

```
FDisplayClusterDeviceMonoscopicDX12::FDisplayClusterDeviceMonoscopicDX12()
```

[Разбор связанной реализации](symbols-0801.md#sym-800144)

<a id="sym-800147"></a>

## FDisplayClusterDeviceMonoscopicDX12::~FDisplayClusterDeviceMonoscopicDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX12.h, строка 15 · prototype

```
FDisplayClusterDeviceMonoscopicDX12::~FDisplayClusterDeviceMonoscopicDX12()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800148"></a>

## FDisplayClusterDeviceMonoscopicDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/Monoscopic/Windows/DisplayClusterDeviceMonoscopicDX12.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceMonoscopicDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800145)

<a id="sym-800149"></a>

## FDisplayClusterDeviceQuadBufferStereoBase::FDisplayClusterDeviceQuadBufferStereoBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoBase.cpp, строка 12 · function

```
FDisplayClusterDeviceQuadBufferStereoBase::FDisplayClusterDeviceQuadBufferStereoBase()
```

AST · строки 12–15

```
13 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::Stereo)
14 Пустое тело функции.
```

<a id="sym-800150"></a>

## FDisplayClusterDeviceQuadBufferStereoBase::FDisplayClusterDeviceQuadBufferStereoBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoBase.h, строка 14 · prototype

```
FDisplayClusterDeviceQuadBufferStereoBase::FDisplayClusterDeviceQuadBufferStereoBase()
```

[Разбор связанной реализации](symbols-0801.md#sym-800149)

<a id="sym-800151"></a>

## FDisplayClusterDeviceQuadBufferStereoBase::~FDisplayClusterDeviceQuadBufferStereoBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoBase.h, строка 15 · prototype

```
FDisplayClusterDeviceQuadBufferStereoBase::~FDisplayClusterDeviceQuadBufferStereoBase()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800152"></a>

## FDisplayClusterDeviceQuadBufferStereoVulkan::FDisplayClusterDeviceQuadBufferStereoVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoVulkan.cpp, строка 9 · function

```
FDisplayClusterDeviceQuadBufferStereoVulkan::FDisplayClusterDeviceQuadBufferStereoVulkan()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceQuadBufferStereoBase()
11 Пустое тело функции.
```

<a id="sym-800153"></a>

## FDisplayClusterDeviceQuadBufferStereoVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoVulkan.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationVulkan(Viewport, SyncPolicy)
```

<a id="sym-800154"></a>

## FDisplayClusterDeviceQuadBufferStereoVulkan::FDisplayClusterDeviceQuadBufferStereoVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoVulkan.h, строка 16 · prototype

```
FDisplayClusterDeviceQuadBufferStereoVulkan::FDisplayClusterDeviceQuadBufferStereoVulkan()
```

[Разбор связанной реализации](symbols-0801.md#sym-800152)

<a id="sym-800155"></a>

## FDisplayClusterDeviceQuadBufferStereoVulkan::~FDisplayClusterDeviceQuadBufferStereoVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoVulkan.h, строка 17 · prototype

```
FDisplayClusterDeviceQuadBufferStereoVulkan::~FDisplayClusterDeviceQuadBufferStereoVulkan()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800156"></a>

## FDisplayClusterDeviceQuadBufferStereoVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/DisplayClusterDeviceQuadBufferStereoVulkan.h, строка 20 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800153)

<a id="sym-800157"></a>

## FDisplayClusterDeviceQuadBufferStereoDX11::FDisplayClusterDeviceQuadBufferStereoDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX11.cpp, строка 9 · function

```
FDisplayClusterDeviceQuadBufferStereoDX11::FDisplayClusterDeviceQuadBufferStereoDX11()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceQuadBufferStereoBase()
11 Пустое тело функции.
```

<a id="sym-800158"></a>

## FDisplayClusterDeviceQuadBufferStereoDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX11.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX11(Viewport, SyncPolicy)
```

<a id="sym-800159"></a>

## FDisplayClusterDeviceQuadBufferStereoDX11::FDisplayClusterDeviceQuadBufferStereoDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX11.h, строка 16 · prototype

```
FDisplayClusterDeviceQuadBufferStereoDX11::FDisplayClusterDeviceQuadBufferStereoDX11()
```

[Разбор связанной реализации](symbols-0801.md#sym-800157)

<a id="sym-800160"></a>

## FDisplayClusterDeviceQuadBufferStereoDX11::~FDisplayClusterDeviceQuadBufferStereoDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX11.h, строка 17 · prototype

```
FDisplayClusterDeviceQuadBufferStereoDX11::~FDisplayClusterDeviceQuadBufferStereoDX11()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800161"></a>

## FDisplayClusterDeviceQuadBufferStereoDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX11.h, строка 20 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800158)

<a id="sym-800162"></a>

## FDisplayClusterDeviceQuadBufferStereoDX12::FDisplayClusterDeviceQuadBufferStereoDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX12.cpp, строка 9 · function

```
FDisplayClusterDeviceQuadBufferStereoDX12::FDisplayClusterDeviceQuadBufferStereoDX12()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceQuadBufferStereoBase()
11 Пустое тело функции.
```

<a id="sym-800163"></a>

## FDisplayClusterDeviceQuadBufferStereoDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX12.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX12(Viewport, SyncPolicy)
```

<a id="sym-800164"></a>

## FDisplayClusterDeviceQuadBufferStereoDX12::FDisplayClusterDeviceQuadBufferStereoDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX12.h, строка 16 · prototype

```
FDisplayClusterDeviceQuadBufferStereoDX12::FDisplayClusterDeviceQuadBufferStereoDX12()
```

[Разбор связанной реализации](symbols-0801.md#sym-800162)

<a id="sym-800165"></a>

## FDisplayClusterDeviceQuadBufferStereoDX12::~FDisplayClusterDeviceQuadBufferStereoDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX12.h, строка 17 · prototype

```
FDisplayClusterDeviceQuadBufferStereoDX12::~FDisplayClusterDeviceQuadBufferStereoDX12()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800166"></a>

## FDisplayClusterDeviceQuadBufferStereoDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/QuadBufferStereo/Windows/DisplayClusterDeviceQuadBufferStereoDX12.h, строка 20 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceQuadBufferStereoDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800163)

<a id="sym-800167"></a>

## FDisplayClusterDeviceSideBySideVulkan::FDisplayClusterDeviceSideBySideVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/DisplayClusterDeviceSideBySideVulkan.cpp, строка 7 · function

```
FDisplayClusterDeviceSideBySideVulkan::FDisplayClusterDeviceSideBySideVulkan()
```

AST · строки 7–10

```
8 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::SideBySide)
9 Пустое тело функции.
```

<a id="sym-800168"></a>

## FDisplayClusterDeviceSideBySideVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/DisplayClusterDeviceSideBySideVulkan.cpp, строка 12 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 12–15

```
14 Возвращает new FDisplayClusterPresentationVulkan(Viewport, SyncPolicy)
```

<a id="sym-800169"></a>

## FDisplayClusterDeviceSideBySideVulkan::FDisplayClusterDeviceSideBySideVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/DisplayClusterDeviceSideBySideVulkan.h, строка 14 · prototype

```
FDisplayClusterDeviceSideBySideVulkan::FDisplayClusterDeviceSideBySideVulkan()
```

[Разбор связанной реализации](symbols-0801.md#sym-800167)

<a id="sym-800170"></a>

## FDisplayClusterDeviceSideBySideVulkan::~FDisplayClusterDeviceSideBySideVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/DisplayClusterDeviceSideBySideVulkan.h, строка 15 · prototype

```
FDisplayClusterDeviceSideBySideVulkan::~FDisplayClusterDeviceSideBySideVulkan()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800171"></a>

## FDisplayClusterDeviceSideBySideVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/DisplayClusterDeviceSideBySideVulkan.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800168)

<a id="sym-800172"></a>

## FDisplayClusterDeviceSideBySideDX11::FDisplayClusterDeviceSideBySideDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX11.cpp, строка 9 · function

```
FDisplayClusterDeviceSideBySideDX11::FDisplayClusterDeviceSideBySideDX11()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::SideBySide)
11 Пустое тело функции.
```

<a id="sym-800173"></a>

## FDisplayClusterDeviceSideBySideDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX11.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX11(Viewport, SyncPolicy)
```

<a id="sym-800174"></a>

## FDisplayClusterDeviceSideBySideDX11::FDisplayClusterDeviceSideBySideDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX11.h, строка 14 · prototype

```
FDisplayClusterDeviceSideBySideDX11::FDisplayClusterDeviceSideBySideDX11()
```

[Разбор связанной реализации](symbols-0801.md#sym-800172)

<a id="sym-800175"></a>

## FDisplayClusterDeviceSideBySideDX11::~FDisplayClusterDeviceSideBySideDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX11.h, строка 15 · prototype

```
FDisplayClusterDeviceSideBySideDX11::~FDisplayClusterDeviceSideBySideDX11()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800176"></a>

## FDisplayClusterDeviceSideBySideDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX11.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800173)

<a id="sym-800177"></a>

## FDisplayClusterDeviceSideBySideDX12::FDisplayClusterDeviceSideBySideDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX12.cpp, строка 9 · function

```
FDisplayClusterDeviceSideBySideDX12::FDisplayClusterDeviceSideBySideDX12()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::SideBySide)
11 Пустое тело функции.
```

<a id="sym-800178"></a>

## FDisplayClusterDeviceSideBySideDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX12.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX12(Viewport, SyncPolicy)
```

<a id="sym-800179"></a>

## FDisplayClusterDeviceSideBySideDX12::FDisplayClusterDeviceSideBySideDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX12.h, строка 14 · prototype

```
FDisplayClusterDeviceSideBySideDX12::FDisplayClusterDeviceSideBySideDX12()
```

[Разбор связанной реализации](symbols-0801.md#sym-800177)

<a id="sym-800180"></a>

## FDisplayClusterDeviceSideBySideDX12::~FDisplayClusterDeviceSideBySideDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX12.h, строка 15 · prototype

```
FDisplayClusterDeviceSideBySideDX12::~FDisplayClusterDeviceSideBySideDX12()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800181"></a>

## FDisplayClusterDeviceSideBySideDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/SideBySide/Windows/DisplayClusterDeviceSideBySideDX12.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceSideBySideDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800178)

<a id="sym-800182"></a>

## FDisplayClusterDeviceTopBottomVulkan::FDisplayClusterDeviceTopBottomVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/DisplayClusterDeviceTopBottomVulkan.cpp, строка 7 · function

```
FDisplayClusterDeviceTopBottomVulkan::FDisplayClusterDeviceTopBottomVulkan()
```

AST · строки 7–10

```
8 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::TopBottom)
9 Пустое тело функции.
```

<a id="sym-800183"></a>

## FDisplayClusterDeviceTopBottomVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/DisplayClusterDeviceTopBottomVulkan.cpp, строка 12 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 12–15

```
14 Возвращает new FDisplayClusterPresentationVulkan(Viewport, SyncPolicy)
```

<a id="sym-800184"></a>

## FDisplayClusterDeviceTopBottomVulkan::FDisplayClusterDeviceTopBottomVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/DisplayClusterDeviceTopBottomVulkan.h, строка 14 · prototype

```
FDisplayClusterDeviceTopBottomVulkan::FDisplayClusterDeviceTopBottomVulkan()
```

[Разбор связанной реализации](symbols-0801.md#sym-800182)

<a id="sym-800185"></a>

## FDisplayClusterDeviceTopBottomVulkan::~FDisplayClusterDeviceTopBottomVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/DisplayClusterDeviceTopBottomVulkan.h, строка 15 · prototype

```
FDisplayClusterDeviceTopBottomVulkan::~FDisplayClusterDeviceTopBottomVulkan()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800186"></a>

## FDisplayClusterDeviceTopBottomVulkan::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/DisplayClusterDeviceTopBottomVulkan.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomVulkan::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800183)

<a id="sym-800187"></a>

## FDisplayClusterDeviceTopBottomDX11::FDisplayClusterDeviceTopBottomDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX11.cpp, строка 9 · function

```
FDisplayClusterDeviceTopBottomDX11::FDisplayClusterDeviceTopBottomDX11()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::TopBottom)
11 Пустое тело функции.
```

<a id="sym-800188"></a>

## FDisplayClusterDeviceTopBottomDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX11.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX11(Viewport, SyncPolicy)
```

<a id="sym-800189"></a>

## FDisplayClusterDeviceTopBottomDX11::FDisplayClusterDeviceTopBottomDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX11.h, строка 14 · prototype

```
FDisplayClusterDeviceTopBottomDX11::FDisplayClusterDeviceTopBottomDX11()
```

[Разбор связанной реализации](symbols-0801.md#sym-800187)

<a id="sym-800190"></a>

## FDisplayClusterDeviceTopBottomDX11::~FDisplayClusterDeviceTopBottomDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX11.h, строка 15 · prototype

```
FDisplayClusterDeviceTopBottomDX11::~FDisplayClusterDeviceTopBottomDX11()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800191"></a>

## FDisplayClusterDeviceTopBottomDX11::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX11.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomDX11::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800188)

<a id="sym-800192"></a>

## FDisplayClusterDeviceTopBottomDX12::FDisplayClusterDeviceTopBottomDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX12.cpp, строка 9 · function

```
FDisplayClusterDeviceTopBottomDX12::FDisplayClusterDeviceTopBottomDX12()
```

AST · строки 9–12

```
10 Инициализирует — : FDisplayClusterDeviceBase(EDisplayClusterRenderFrameMode::TopBottom)
11 Пустое тело функции.
```

<a id="sym-800193"></a>

## FDisplayClusterDeviceTopBottomDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX12.cpp, строка 14 · function

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–17

```
16 Возвращает new FDisplayClusterPresentationDX12(Viewport, SyncPolicy)
```

<a id="sym-800194"></a>

## FDisplayClusterDeviceTopBottomDX12::FDisplayClusterDeviceTopBottomDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX12.h, строка 14 · prototype

```
FDisplayClusterDeviceTopBottomDX12::FDisplayClusterDeviceTopBottomDX12()
```

[Разбор связанной реализации](symbols-0801.md#sym-800192)

<a id="sym-800195"></a>

## FDisplayClusterDeviceTopBottomDX12::~FDisplayClusterDeviceTopBottomDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX12.h, строка 15 · prototype

```
FDisplayClusterDeviceTopBottomDX12::~FDisplayClusterDeviceTopBottomDX12()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800196"></a>

## FDisplayClusterDeviceTopBottomDX12::CreatePresentationObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Device/TopBottom/Windows/DisplayClusterDeviceTopBottomDX12.h, строка 18 · prototype

```
FDisplayClusterPresentationBase * FDisplayClusterDeviceTopBottomDX12::CreatePresentationObject(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800193)

<a id="sym-800197"></a>

## FDisplayClusterRenderTextureCache::GetOrCreateRenderTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 73 · function

```
TSharedPtr<FDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterRenderTextureCache::GetOrCreateRenderTexture(const FString & InTextureName)
```

AST · строки 73–87

```
75 Объявляет — static FDisplayClusterRenderTextureCache TextureCacheSingleton;
77 Объявляет — const FString UniqueName = HashString(InTextureName);
79 Объявляет — TSharedPtr<FDisplayClusterRender_Texture, ESPMode::ThreadSafe> TextureRef = TextureCacheSingleton.Find(UniqueName);
80 Если (!TextureRef.IsValid())
82   Записывает в TextureRef значение MakeShared<FDisplayClusterRender_Texture, ESPMode::ThreadSafe>(UniqueName)
83   Вызывает TextureCacheSingleton.Add(TextureRef)
86 Возвращает TextureRef
```

<a id="sym-800198"></a>

## FDisplayClusterRenderManager::FDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 93 · function

```
FDisplayClusterRenderManager::FDisplayClusterRenderManager()
```

AST · строки 93–111

```
96 Объявляет — TSharedPtr<IDisplayClusterRenderDeviceFactory> NewRenderDeviceFactory(new FDisplayClusterRenderDeviceFactoryInternal);
97 Вызывает RegisterRenderDeviceFactory(DisplayClusterStrings::args::dev::Mono, NewRenderDeviceFactory)
98 Вызывает RegisterRenderDeviceFactory(DisplayClusterStrings::args::dev::QBS, NewRenderDeviceFactory)
99 Вызывает RegisterRenderDeviceFactory(DisplayClusterStrings::args::dev::SbS, NewRenderDeviceFactory)
100 Вызывает RegisterRenderDeviceFactory(DisplayClusterStrings::args::dev::TB, NewRenderDeviceFactory)
103 Объявляет — TSharedPtr<IDisplayClusterRenderSyncPolicyFactory> NewSyncPolicyFactory(new FDisplayClusterRenderSyncPolicyFactoryInternal);
104 Вызывает RegisterSynchronizationPolicyFactory(DisplayClusterConfigurationStrings::config::cluster::render_sync::None, NewSyncPolicyFactory)
105 Вызывает RegisterSynchronizationPolicyFactory(DisplayClusterConfigurationStrings::config::cluster::render_sync::Ethernet, NewSyncPolicyFactory)
106 Вызывает RegisterSynchronizationPolicyFactory(DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier, NewSyncPolicyFactory)
107 Вызывает RegisterSynchronizationPolicyFactory(DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia, NewSyncPolicyFactory)
110 Записывает в VBlankMonitor значение MakeShared<FDisplayClusterVBlankMonitor, ESPMode::ThreadSafe>()
```

<a id="sym-800199"></a>

## FDisplayClusterRenderManager::~FDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 113 · function

```
FDisplayClusterRenderManager::~FDisplayClusterRenderManager()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-800200"></a>

## FDisplayClusterRenderManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 121 · function

```
bool FDisplayClusterRenderManager::Init(EDisplayClusterOperationMode OperationMode)
```

AST · строки 121–126

```
123 Записывает в CurrentOperationMode значение OperationMode
125 Возвращает true
```

<a id="sym-800201"></a>

## FDisplayClusterRenderManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 128 · function

```
void FDisplayClusterRenderManager::Release()
```

AST · строки 128–131

```
129 Пустое тело функции.
```

<a id="sym-800202"></a>

## FDisplayClusterRenderManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 133 · function

```
bool FDisplayClusterRenderManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

AST · строки 133–173

```
135 Если (CurrentOperationMode == EDisplayClusterOperationMode::Disabled)
137   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Operation mode is 'Disabled' so no initialization will be performed")
138   Возвращает true
142 Вызывает UGameViewportClient::OnViewportCreated().AddRaw(this, &FDisplayClusterRenderManager::OnViewportCreatedHandler_CheckViewportClass)
145 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating synchronization policy object...")
146 Записывает в SyncPolicy значение CreateRenderSyncPolicy()
147 Если (SyncPolicy)
149   Вызывает SyncPolicy->Initialize()
153 Объявляет — TSharedPtr<IDisplayClusterRenderDevice, ESPMode::ThreadSafe> NewRenderDevice;
154 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating stereo device...")
155 Записывает в NewRenderDevice значение CreateRenderDevice()
158 Если (GEngine && NewRenderDevice.IsValid())
160   Записывает в GEngine->StereoRenderingDevice значение StaticCastSharedPtr<IStereoRendering>(NewRenderDevice)
161   Записывает в RenderDevicePtr значение NewRenderDevice.Get()
165 Если (!!CVarSyncDiagnosticsVBlankMonitoring.GetValueOnGameThread())
167   Вызывает VBlankMonitor->StartMonitoring()
172 Возвращает (RenderDevicePtr ? RenderDevicePtr->Initialize() : true)
```

<a id="sym-800203"></a>

## FDisplayClusterRenderManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 175 · function

```
void FDisplayClusterRenderManager::EndSession()
```

AST · строки 175–187

```
177 Ветка препроцессора — #if WITH_EDITOR
178   Если (GIsEditor && RenderDevicePtr)
181     Вызывает GEngine->StereoRenderingDevice.Reset()
182     Записывает в RenderDevicePtr значение nullptr
186 Вызывает SyncPolicy.Reset()
```

<a id="sym-800204"></a>

## FDisplayClusterRenderManager::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 189 · function

```
bool FDisplayClusterRenderManager::StartScene(UWorld * InWorld)
```

AST · строки 189–197

```
191 Если (RenderDevicePtr)
193   Вызывает RenderDevicePtr->StartScene(InWorld)
196 Возвращает true
```

<a id="sym-800205"></a>

## FDisplayClusterRenderManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 199 · function

```
void FDisplayClusterRenderManager::EndScene()
```

AST · строки 199–205

```
201 Если (RenderDevicePtr)
203   Вызывает RenderDevicePtr->EndScene()
```

<a id="sym-800206"></a>

## SimulateMouseClick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 208 · function

```
bool SimulateMouseClick(HWND WindowHandle)
```

AST · строки 208–244

```
210 Объявляет — RECT WindowRect;
212 Если (!GetWindowRect(WindowHandle, &WindowRect))
214   Возвращает false
217 Объявляет — const double ScreenWidth = double(::GetSystemMetrics(SM_CXSCREEN));
218 Объявляет — const double ScreenHeight = double(::GetSystemMetrics(SM_CYSCREEN));
220 Вызывает check(ScreenWidth > 0.5)
221 Вызывает check(ScreenHeight > 0.5)
223 Объявляет — INPUT Inputs[3] = {{ 0 }};
227 Объявляет — const double Left = double(WindowRect.left);
228 Объявляет — const double Right = double(WindowRect.right);
229 Объявляет — const double Top = double(WindowRect.top);
230 Объявляет — const double Bottom = double(WindowRect.bottom);
232 Записывает в Inputs[0].type значение INPUT_MOUSE
233 Записывает в Inputs[0].mi.dx значение LONG((Left + (Right - Left)/2.0) * (65535.0 / ScreenWidth))
234 Записывает в Inputs[0].mi.dy значение LONG((Top + (Bottom - Top)/2.0) * (65535.0 / ScreenHeight))
235 Записывает в Inputs[0].mi.dwFlags значение MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE
237 Записывает в Inputs[1].type значение INPUT_MOUSE
238 Записывает в Inputs[1].mi.dwFlags значение MOUSEEVENTF_LEFTDOWN
240 Записывает в Inputs[2].type значение INPUT_MOUSE
241 Записывает в Inputs[2].mi.dwFlags значение MOUSEEVENTF_LEFTUP
243 Возвращает !!::SendInput(3, Inputs, sizeof(INPUT))
```

<a id="sym-800207"></a>

## FDisplayClusterRenderManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 247 · function

```
void FDisplayClusterRenderManager::PreTick(float DeltaSeconds)
```

AST · строки 247–285

```
249 Объявляет — static const bool bIsRenderingOffscreen = FParse::Param(FCommandLine::Get(), TEXT("RenderOffscreen"));
251 Если (!bIsRenderingOffscreen && !bWasWindowFocused)
253   Если (UGameViewportClient* GameViewportClient = GEngine->GameViewport)
255     Если (TSharedPtr<SWindow> Window = GameViewportClient->GetWindow())
257       Если (TSharedPtr<const FGenericWindow> NativeWindow = Window->GetNativeWindow())
259         Если (const void* WindowHandle = NativeWindow->GetOSWindowHandle())
261           Ветка препроцессора — #if PLATFORM_WINDOWS
262             Объявляет — const HWND GameHWND = (HWND)WindowHandle;
264             Вызывает ::SetWindowPos(GameHWND, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
265             Вызывает ::SetForegroundWindow(GameHWND)
266             Вызывает ::SetCapture(GameHWND)
267             Вызывает ::SetFocus(GameHWND)
268             Вызывает ::SetActiveWindow(GameHWND)
270             Вызывает SimulateMouseClick(GameHWND)
272           Вызывает FSlateApplication::Get().SetAllUserFocusToGameViewport()
274           Записывает в bWasWindowFocused значение true
281 Если (RenderDevicePtr)
283   Вызывает RenderDevicePtr->PreTick(DeltaSeconds)
```

<a id="sym-800208"></a>

## FDisplayClusterRenderManager::GetRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 291 · function

```
IDisplayClusterRenderDevice * FDisplayClusterRenderManager::GetRenderDevice() const
```

AST · строки 291–294

```
293 Возвращает RenderDevicePtr
```

<a id="sym-800209"></a>

## FDisplayClusterRenderManager::RegisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 296 · function

```
bool FDisplayClusterRenderManager::RegisterRenderDeviceFactory(const FString & InDeviceType,TSharedPtr<IDisplayClusterRenderDeviceFactory> & InFactory)
```

AST · строки 296–320

```
298 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registering factory for rendering device type: %ls", *InDeviceType)
300 Если (!InFactory.IsValid())
302   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid factory object")
303   Возвращает false
307 Объявляет — FScopeLock Lock(&CritSecInternals);
309 Если (RenderDeviceFactories.Contains(InDeviceType))
311   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Setting a new factory for '%ls' rendering device type", *InDeviceType)
314 Вызывает RenderDeviceFactories.Emplace(InDeviceType, InFactory)
317 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registered factory for rendering device type: %ls", *InDeviceType)
319 Возвращает true
```

<a id="sym-800210"></a>

## FDisplayClusterRenderManager::UnregisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 322 · function

```
bool FDisplayClusterRenderManager::UnregisterRenderDeviceFactory(const FString & InDeviceType)
```

AST · строки 322–341

```
324 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistering factory for rendering device type: %ls", *InDeviceType)
327 Объявляет — FScopeLock Lock(&CritSecInternals);
329 Если (!RenderDeviceFactories.Contains(InDeviceType))
331   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A factory for '%ls' rendering device type not found", *InDeviceType)
332   Возвращает false
335 Вызывает RenderDeviceFactories.Remove(InDeviceType)
338 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistered factory for rendering device type: %ls", *InDeviceType)
340 Возвращает true
```

<a id="sym-800211"></a>

## FDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 343 · function

```
bool FDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory(const FString & InSyncPolicyType,TSharedPtr<IDisplayClusterRenderSyncPolicyFactory> & InFactory)
```

AST · строки 343–367

```
345 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registering factory for synchronization policy: %ls", *InSyncPolicyType)
347 Если (!InFactory.IsValid())
349   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid factory object")
350   Возвращает false
354 Объявляет — FScopeLock Lock(&CritSecInternals);
356 Если (SyncPolicyFactories.Contains(InSyncPolicyType))
358   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A new factory for '%ls' synchronization policy was set", *InSyncPolicyType)
361 Вызывает SyncPolicyFactories.Emplace(InSyncPolicyType, InFactory)
364 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registered factory for synchronization policy: %ls", *InSyncPolicyType)
366 Возвращает true
```

<a id="sym-800212"></a>

## FDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 369 · function

```
bool FDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory(const FString & InSyncPolicyType)
```

AST · строки 369–388

```
371 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistering factory for synchronization policy: %ls", *InSyncPolicyType)
374 Объявляет — FScopeLock Lock(&CritSecInternals);
376 Если (!SyncPolicyFactories.Contains(InSyncPolicyType))
378   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A factory for '%ls' synchronization policy not found", *InSyncPolicyType)
379   Возвращает false
382 Вызывает SyncPolicyFactories.Remove(InSyncPolicyType)
385 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistered factory for synchronization policy: %ls", *InSyncPolicyType)
387 Возвращает true
```

<a id="sym-800213"></a>

## FDisplayClusterRenderManager::GetCurrentSynchronizationPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 390 · function

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderManager::GetCurrentSynchronizationPolicy()
```

AST · строки 390–394

```
392 Объявляет — FScopeLock Lock(&CritSecInternals);
393 Возвращает SyncPolicy
```

<a id="sym-800214"></a>

## FDisplayClusterRenderManager::RegisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 399 · function

```
bool FDisplayClusterRenderManager::RegisterProjectionPolicyFactory(const FString & InProjectionType,TSharedPtr<IDisplayClusterProjectionPolicyFactory> & InFactory)
```

AST · строки 399–423

```
401 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registering factory for projection type: %ls", *InProjectionType)
403 Если (!InFactory.IsValid())
405   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid factory object")
406   Возвращает false
410 Объявляет — FScopeLock Lock(&CritSecInternals);
412 Если (ProjectionPolicyFactories.Contains(InProjectionType))
414   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A new factory for '%ls' projection policy was set", *InProjectionType)
417 Вызывает ProjectionPolicyFactories.Emplace(InProjectionType, InFactory)
420 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registered factory for projection type: %ls", *InProjectionType)
422 Возвращает true
```

<a id="sym-800215"></a>

## FDisplayClusterRenderManager::UnregisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 425 · function

```
bool FDisplayClusterRenderManager::UnregisterProjectionPolicyFactory(const FString & InProjectionType)
```

AST · строки 425–444

```
427 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistering factory for projection policy: %ls", *InProjectionType)
430 Объявляет — FScopeLock Lock(&CritSecInternals);
432 Если (!ProjectionPolicyFactories.Contains(InProjectionType))
434   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A handler for '%ls' projection type not found", *InProjectionType)
435   Возвращает false
438 Вызывает ProjectionPolicyFactories.Remove(InProjectionType)
441 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistered factory for projection policy: %ls", *InProjectionType)
443 Возвращает true
```

<a id="sym-800216"></a>

## FDisplayClusterRenderManager::GetProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 446 · function

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> FDisplayClusterRenderManager::GetProjectionPolicyFactory(const FString & InProjectionType)
```

AST · строки 446–457

```
448 Объявляет — FScopeLock Lock(&CritSecInternals);
450 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicyFactory> Factory;
451 Если (!DisplayClusterHelpers::map::template ExtractValue(ProjectionPolicyFactories, InProjectionType, Factory))
453   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "No factory found for projection policy: %ls", *InProjectionType)
456 Возвращает Factory
```

<a id="sym-800217"></a>

## FDisplayClusterRenderManager::GetRegisteredProjectionPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 459 · function

```
void FDisplayClusterRenderManager::GetRegisteredProjectionPolicies(TArray<FString> & OutPolicyIDs) const
```

AST · строки 459–463

```
461 Объявляет — FScopeLock Lock(&CritSecInternals);
462 Вызывает ProjectionPolicyFactories.GetKeys(OutPolicyIDs)
```

<a id="sym-800218"></a>

## FDisplayClusterRenderManager::RegisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 468 · function

```
bool FDisplayClusterRenderManager::RegisterPostProcessFactory(const FString & InPostProcessType,TSharedPtr<IDisplayClusterPostProcessFactory> & InFactory)
```

AST · строки 468–492

```
470 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registering factory for postprocess type: %ls", *InPostProcessType)
472 Если (!InFactory.IsValid())
474   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid factory object")
475   Возвращает false
479 Объявляет — FScopeLock Lock(&CritSecInternals);
481 Если (PostProcessFactories.Contains(InPostProcessType))
483   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A new factory for '%ls' postprocess was set", *InPostProcessType)
486 Вызывает PostProcessFactories.Emplace(InPostProcessType, InFactory)
489 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registered factory for postprocess type: %ls", *InPostProcessType)
491 Возвращает true
```

<a id="sym-800219"></a>

## FDisplayClusterRenderManager::UnregisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 494 · function

```
bool FDisplayClusterRenderManager::UnregisterPostProcessFactory(const FString & InPostProcessType)
```

AST · строки 494–513

```
496 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistering factory for postprocess: %ls", *InPostProcessType)
499 Объявляет — FScopeLock Lock(&CritSecInternals);
501 Если (!PostProcessFactories.Contains(InPostProcessType))
503   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A handler for '%ls' postprocess type not found", *InPostProcessType)
504   Возвращает false
507 Вызывает PostProcessFactories.Remove(InPostProcessType)
510 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistered factory for postprocess: %ls", *InPostProcessType)
512 Возвращает true
```

<a id="sym-800220"></a>

## FDisplayClusterRenderManager::GetPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 515 · function

```
TSharedPtr<IDisplayClusterPostProcessFactory> FDisplayClusterRenderManager::GetPostProcessFactory(const FString & InPostProcessType)
```

AST · строки 515–526

```
517 Объявляет — FScopeLock Lock(&CritSecInternals);
519 Объявляет — TSharedPtr<IDisplayClusterPostProcessFactory> Factory;
520 Если (!DisplayClusterHelpers::map::template ExtractValue(PostProcessFactories, InPostProcessType, Factory))
522   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "No factory found for postprocess: %ls", *InPostProcessType)
525 Возвращает Factory
```

<a id="sym-800221"></a>

## FDisplayClusterRenderManager::GetRegisteredPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 528 · function

```
void FDisplayClusterRenderManager::GetRegisteredPostProcess(TArray<FString> & OutPostProcessIDs) const
```

AST · строки 528–532

```
530 Объявляет — FScopeLock Lock(&CritSecInternals);
531 Вызывает PostProcessFactories.GetKeys(OutPostProcessIDs)
```

<a id="sym-800222"></a>

## FDisplayClusterRenderManager::RegisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 537 · function

```
bool FDisplayClusterRenderManager::RegisterWarpPolicyFactory(const FString & InWarpPolicyType,TSharedPtr<IDisplayClusterWarpPolicyFactory> & InFactory)
```

AST · строки 537–561

```
539 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registering factory for warp policy type: %ls", *InWarpPolicyType)
541 Если (!InFactory.IsValid())
543   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Invalid factory object")
544   Возвращает false
548 Объявляет — FScopeLock Lock(&CritSecInternals);
550 Если (WarpPolicyFactories.Contains(InWarpPolicyType))
552   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A new factory for '%ls' warp policy was set", *InWarpPolicyType)
555 Вызывает WarpPolicyFactories.Emplace(InWarpPolicyType, InFactory)
558 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Registered factory for warp policy type: %ls", *InWarpPolicyType)
560 Возвращает true
```

<a id="sym-800223"></a>

## FDisplayClusterRenderManager::UnregisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 563 · function

```
bool FDisplayClusterRenderManager::UnregisterWarpPolicyFactory(const FString & InWarpPolicyType)
```

AST · строки 563–582

```
565 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistering factory for warp policy: %ls", *InWarpPolicyType)
568 Объявляет — FScopeLock Lock(&CritSecInternals);
570 Если (!WarpPolicyFactories.Contains(InWarpPolicyType))
572   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "A handler for '%ls' warp policy type not found", *InWarpPolicyType)
573   Возвращает false
576 Вызывает WarpPolicyFactories.Remove(InWarpPolicyType)
579 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Unregistered factory for warp policy: %ls", *InWarpPolicyType)
581 Возвращает true
```

<a id="sym-800224"></a>

## FDisplayClusterRenderManager::GetWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 584 · function

```
TSharedPtr<IDisplayClusterWarpPolicyFactory> FDisplayClusterRenderManager::GetWarpPolicyFactory(const FString & InWarpPolicyType)
```

AST · строки 584–595

```
586 Объявляет — FScopeLock Lock(&CritSecInternals);
588 Объявляет — TSharedPtr<IDisplayClusterWarpPolicyFactory> Factory;
589 Если (!DisplayClusterHelpers::map::template ExtractValue(WarpPolicyFactories, InWarpPolicyType, Factory))
591   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "No factory found for warp policy: %ls", *InWarpPolicyType)
594 Возвращает Factory
```

<a id="sym-800225"></a>

## FDisplayClusterRenderManager::GetRegisteredWarpPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 597 · function

```
void FDisplayClusterRenderManager::GetRegisteredWarpPolicies(TArray<FString> & OutWarpPolicyIDs) const
```

AST · строки 597–601

```
599 Объявляет — FScopeLock Lock(&CritSecInternals);
600 Вызывает WarpPolicyFactories.GetKeys(OutWarpPolicyIDs)
```

<a id="sym-800226"></a>

## FDisplayClusterRenderManager::CreateMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 606 · function

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterRenderManager::CreateMeshComponent() const
```

AST · строки 606–609

```
608 Возвращает MakeShared<FDisplayClusterRender_MeshComponent, ESPMode::ThreadSafe>()
```

<a id="sym-800227"></a>

## FDisplayClusterRenderManager::GetOrCreateCachedTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 611 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterRenderManager::GetOrCreateCachedTexture(const FString & InUniqueTextureName) const
```

Возвращает результат FDisplayClusterRenderTextureCache::GetOrCreateRenderTexture с аргументами InUniqueTextureName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает FDisplayClusterRenderTextureCache::GetOrCreateRenderTexture(InUniqueTextureName)
```

<a id="sym-800228"></a>

## FDisplayClusterRenderManager::GetGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 616 · function

```
IDisplayClusterGUILayerController & FDisplayClusterRenderManager::GetGuiLayerController() const
```

Возвращает результат FDisplayClusterGuiLayerController::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 616–619

```
618 Возвращает FDisplayClusterGuiLayerController::Get()
```

<a id="sym-800229"></a>

## FDisplayClusterRenderManager::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 621 · function

```
IDisplayClusterViewportManager * FDisplayClusterRenderManager::GetViewportManager() const
```

AST · строки 621–630

```
623 Объявляет — ADisplayClusterRootActor* RootActor = GDisplayCluster->GetGameMgr()->GetRootActor();
624 Если (RootActor)
626   Возвращает RootActor->GetViewportManager()
629 Возвращает nullptr
```

<a id="sym-800230"></a>

## FDisplayClusterRenderManager::CreateRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 635 · function

```
TSharedPtr<IDisplayClusterRenderDevice,ESPMode::ThreadSafe> FDisplayClusterRenderManager::CreateRenderDevice() const
```

AST · строки 635–697

```
637 Объявляет — TSharedPtr<IDisplayClusterRenderDevice, ESPMode::ThreadSafe> NewRenderDevice;
639 Если (CurrentOperationMode == EDisplayClusterOperationMode::Cluster)
641   Если (GDynamicRHI == nullptr)
643     Вызывает UE_LOGF(LogDisplayClusterRender, Error, "GDynamicRHI is null. Cannot detect RHI name.")
644     Возвращает nullptr
648   Если (FParse::Param(FCommandLine::Get(), DisplayClusterStrings::args::dev::Mono))
650     Записывает в NewRenderDevice значение RenderDeviceFactories[DisplayClusterStrings::args::dev::Mono]->Create(DisplayClusterStrings::args::dev::Mono)
653   Иначе
653     Если (FParse::Param(FCommandLine::Get(), DisplayClusterStrings::args::dev::QBS))
655       Записывает в NewRenderDevice значение RenderDeviceFactories[DisplayClusterStrings::args::dev::QBS]->Create(DisplayClusterStrings::args::dev::QBS)
658     Иначе
658       Если (FParse::Param(FCommandLine::Get(), DisplayClusterStrings::args::dev::SbS))
660         Записывает в NewRenderDevice значение RenderDeviceFactories[DisplayClusterStrings::args::dev::SbS]->Create(DisplayClusterStrings::args::dev::SbS)
663       Иначе
663         Если (FParse::Param(FCommandLine::Get(), DisplayClusterStrings::args::dev::TB))
665           Записывает в NewRenderDevice значение RenderDeviceFactories[DisplayClusterStrings::args::dev::TB]->Create(DisplayClusterStrings::args::dev::TB)
668         Иначе
670           Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "No rendering device specified! A native present handler will be instantiated when viewport is presented")
671           Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FDisplayClusterRenderManager::OnBackBufferReadyToPresent_SetCustomPresent)
674 Иначе
674   Если (CurrentOperationMode == EDisplayClusterOperationMode::Editor)
676     Ветка препроцессора — #if 0
677       Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Instantiating DX11 mono device for PIE")
678       Записывает в NewRenderDevice значение MakeShared<FDisplayClusterDeviceMonoscopicDX11>()
681   Иначе
681     Если (CurrentOperationMode == EDisplayClusterOperationMode::Disabled)
684       Вызывает UE_LOGF(LogDisplayClusterRender, Log, "No need to instantiate stereo device")
686     Иначе
688       Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Unknown operation mode")
691 Если (!NewRenderDevice.IsValid())
693   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "No stereo device created")
696 Возвращает NewRenderDevice
```

<a id="sym-800231"></a>

## FDisplayClusterRenderManager::CreateRenderSyncPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 699 · function

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderManager::CreateRenderSyncPolicy() const
```

AST · строки 699–754

```
701 Если (CurrentOperationMode != EDisplayClusterOperationMode::Cluster)
703   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Synchronization policy is not available for current operation mode")
704   Возвращает nullptr
707 Если (GDynamicRHI == nullptr)
709   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "GDynamicRHI is null. Cannot detect RHI name.")
710   Возвращает nullptr
713 Объявляет — const UDisplayClusterConfigurationData* ConfigData = GDisplayCluster->GetPrivateConfigMgr()->GetConfig();
714 Если (!ConfigData)
716   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "Couldn't get configuration data")
717   Возвращает nullptr
720 Объявляет — FString SyncPolicyType;
721 Объявляет — TMap<FString, FString>* SyncPolicyParams = nullptr;
724 Если (FParse::Param(FCommandLine::Get(), TEXT("RenderOffscreen")))
726   Записывает в SyncPolicyType значение DisplayClusterConfigurationStrings::config::cluster::render_sync::HeadlessRenderingSyncPolicy
727   Записывает в SyncPolicyParams значение nullptr
728   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Headless rendering requested. Using '%ls' sync policy.", *SyncPolicyType)
731 Иначе
733   Записывает в SyncPolicyType значение ConfigData->Cluster->Sync.RenderSyncPolicy.Type
734   Записывает в SyncPolicyParams значение &ConfigData->Cluster->Sync.RenderSyncPolicy.Parameters
735   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Requested sync policy is '%ls'", *SyncPolicyType)
739 Объявляет — TSharedPtr<IDisplayClusterRenderSyncPolicy> NewSyncPolicy;
740 Если (SyncPolicyFactories.Contains(SyncPolicyType))
742   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "A factory for the requested synchronization policy <%ls> was found", *SyncPolicyType)
743   Записывает в NewSyncPolicy значение SyncPolicyFactories[SyncPolicyType]->Create(SyncPolicyType, SyncPolicyParams ? *SyncPolicyParams : TMap<FString, FString>())
746 Иначе
748   Объявляет — const FString DefaultPolicy = DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier;
749   Вызывает UE_LOGF(LogDisplayClusterRender, Log, "No factory found for the requested synchronization policy <%ls>. Default '%ls' policy will be used.", *SyncPolicyType, *DefaultPolicy)
750   Записывает в NewSyncPolicy значение SyncPolicyFactories[DefaultPolicy]->Create(DefaultPolicy, TMap<FString, FString>())
753 Возвращает NewSyncPolicy
```

<a id="sym-800232"></a>

## FDisplayClusterRenderManager::ResizeWindow

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 756 · function

```
void FDisplayClusterRenderManager::ResizeWindow(int32 WinX,int32 WinY,int32 ResX,int32 ResY)
```

AST · строки 756–766

```
758 Объявляет — UGameEngine* Engine = Cast<UGameEngine>(GEngine);
759 Объявляет — TSharedPtr<SWindow> Window = Engine->GameViewportWindow.Pin();
760 Вызывает check(Window.IsValid())
762 Вызывает UE_LOGF(LogDisplayClusterRender, Log, "Adjusting game window: pos [%d, %d],  size [%d x %d]", WinX, WinY, ResX, ResY)
765 Вызывает Window->ReshapeWindow(FVector2D(WinX, WinY), FVector2D(ResX, ResY))
```

<a id="sym-800233"></a>

## FDisplayClusterRenderManager::OnViewportCreatedHandler_CheckViewportClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 768 · function

```
void FDisplayClusterRenderManager::OnViewportCreatedHandler_CheckViewportClass() const
```

AST · строки 768–778

```
770 Если (GEngine && GEngine->GameViewport)
772   Объявляет — UDisplayClusterViewportClient* const GameViewport = Cast<UDisplayClusterViewportClient>(GEngine->GameViewport);
773   Если (!GameViewport)
775     Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "DisplayClusterViewportClient is not set as a default GameViewport class")
```

<a id="sym-800234"></a>

## FDisplayClusterRenderManager::OnBackBufferReadyToPresent_SetCustomPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.cpp, строка 780 · function

```
void FDisplayClusterRenderManager::OnBackBufferReadyToPresent_SetCustomPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider) const
```

AST · строки 780–792

```
782 Если (NativePresentHandler)
784   Завершает вызов без значения
787 Если (GEngine->GameViewport && GEngine->GameViewport->Viewport == Window.GetViewport().Get())
789   Записывает в NativePresentHandler значение new FDisplayClusterPresentationNative(GEngine->GameViewport->Viewport, SyncPolicy)
790   Вызывает ViewportProvider.SetCustomPresent(NativePresentHandler)
```

<a id="sym-800235"></a>

## FDisplayClusterRenderManager::FDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 28 · prototype

```
FDisplayClusterRenderManager::FDisplayClusterRenderManager()
```

[Разбор связанной реализации](symbols-0801.md#sym-800198)

<a id="sym-800236"></a>

## FDisplayClusterRenderManager::~FDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 29 · prototype

```
FDisplayClusterRenderManager::~FDisplayClusterRenderManager()
```

[Разбор связанной реализации](symbols-0801.md#sym-800199)

<a id="sym-800237"></a>

## FDisplayClusterRenderManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 35 · prototype

```
bool FDisplayClusterRenderManager::Init(EDisplayClusterOperationMode OperationMode)
```

[Разбор связанной реализации](symbols-0801.md#sym-800200)

Комментарий исходника

```

IPDisplayClusterManager
```

<a id="sym-800238"></a>

## FDisplayClusterRenderManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 36 · prototype

```
void FDisplayClusterRenderManager::Release()
```

[Разбор связанной реализации](symbols-0801.md#sym-800201)

<a id="sym-800239"></a>

## FDisplayClusterRenderManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 37 · prototype

```
bool FDisplayClusterRenderManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800202)

<a id="sym-800240"></a>

## FDisplayClusterRenderManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 38 · prototype

```
void FDisplayClusterRenderManager::EndSession()
```

[Разбор связанной реализации](symbols-0801.md#sym-800203)

<a id="sym-800241"></a>

## FDisplayClusterRenderManager::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 39 · prototype

```
bool FDisplayClusterRenderManager::StartScene(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0801.md#sym-800204)

<a id="sym-800242"></a>

## FDisplayClusterRenderManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 40 · prototype

```
void FDisplayClusterRenderManager::EndScene()
```

[Разбор связанной реализации](symbols-0801.md#sym-800205)

<a id="sym-800243"></a>

## FDisplayClusterRenderManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 41 · prototype

```
void FDisplayClusterRenderManager::PreTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0801.md#sym-800207)

<a id="sym-800244"></a>

## FDisplayClusterRenderManager::GetRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 48 · prototype

```
IDisplayClusterRenderDevice * FDisplayClusterRenderManager::GetRenderDevice() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800208)

Комментарий исходника

```

IDisplayClusterRenderManager

Device
```

<a id="sym-800245"></a>

## FDisplayClusterRenderManager::RegisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 49 · prototype

```
bool FDisplayClusterRenderManager::RegisterRenderDeviceFactory(const FString & InDeviceType,TSharedPtr<IDisplayClusterRenderDeviceFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0801.md#sym-800209)

<a id="sym-800246"></a>

## FDisplayClusterRenderManager::UnregisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 50 · prototype

```
bool FDisplayClusterRenderManager::UnregisterRenderDeviceFactory(const FString & InDeviceType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800210)

<a id="sym-800247"></a>

## FDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 52 · prototype

```
bool FDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory(const FString & InSyncPolicyType,TSharedPtr<IDisplayClusterRenderSyncPolicyFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0801.md#sym-800211)

Комментарий исходника

```
Synchronization
```

<a id="sym-800248"></a>

## FDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 53 · prototype

```
bool FDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory(const FString & InSyncPolicyType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800212)

<a id="sym-800249"></a>

## FDisplayClusterRenderManager::GetCurrentSynchronizationPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 54 · prototype

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderManager::GetCurrentSynchronizationPolicy()
```

[Разбор связанной реализации](symbols-0801.md#sym-800213)

<a id="sym-800250"></a>

## FDisplayClusterRenderManager::RegisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 56 · prototype

```
bool FDisplayClusterRenderManager::RegisterProjectionPolicyFactory(const FString & InProjectionType,TSharedPtr<IDisplayClusterProjectionPolicyFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0801.md#sym-800214)

Комментарий исходника

```
Projection
```

<a id="sym-800251"></a>

## FDisplayClusterRenderManager::UnregisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 57 · prototype

```
bool FDisplayClusterRenderManager::UnregisterProjectionPolicyFactory(const FString & InProjectionType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800215)

<a id="sym-800252"></a>

## FDisplayClusterRenderManager::GetProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 58 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> FDisplayClusterRenderManager::GetProjectionPolicyFactory(const FString & InProjectionType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800216)

<a id="sym-800253"></a>

## FDisplayClusterRenderManager::GetRegisteredProjectionPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 59 · prototype

```
void FDisplayClusterRenderManager::GetRegisteredProjectionPolicies(TArray<FString> & OutPolicyIDs) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800217)

<a id="sym-800254"></a>

## FDisplayClusterRenderManager::RegisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 61 · prototype

```
bool FDisplayClusterRenderManager::RegisterPostProcessFactory(const FString & InPostProcessType,TSharedPtr<IDisplayClusterPostProcessFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0801.md#sym-800218)

Комментарий исходника

```
Post-process
```

<a id="sym-800255"></a>

## FDisplayClusterRenderManager::UnregisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 62 · prototype

```
bool FDisplayClusterRenderManager::UnregisterPostProcessFactory(const FString & InPostProcessType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800219)

<a id="sym-800256"></a>

## FDisplayClusterRenderManager::GetPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 63 · prototype

```
TSharedPtr<IDisplayClusterPostProcessFactory> FDisplayClusterRenderManager::GetPostProcessFactory(const FString & InPostProcessType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800220)

<a id="sym-800257"></a>

## FDisplayClusterRenderManager::GetRegisteredPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 64 · prototype

```
void FDisplayClusterRenderManager::GetRegisteredPostProcess(TArray<FString> & OutPostProcessIDs) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800221)

<a id="sym-800258"></a>

## FDisplayClusterRenderManager::RegisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 66 · prototype

```
bool FDisplayClusterRenderManager::RegisterWarpPolicyFactory(const FString & InWarpPolicyType,TSharedPtr<IDisplayClusterWarpPolicyFactory> & Factory)
```

[Разбор связанной реализации](symbols-0801.md#sym-800222)

Комментарий исходника

```
Warp policy
```

<a id="sym-800259"></a>

## FDisplayClusterRenderManager::UnregisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 67 · prototype

```
bool FDisplayClusterRenderManager::UnregisterWarpPolicyFactory(const FString & InWarpPolicyType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800223)

<a id="sym-800260"></a>

## FDisplayClusterRenderManager::GetWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 68 · prototype

```
TSharedPtr<IDisplayClusterWarpPolicyFactory> FDisplayClusterRenderManager::GetWarpPolicyFactory(const FString & InWarpPolicyType)
```

[Разбор связанной реализации](symbols-0801.md#sym-800224)

<a id="sym-800261"></a>

## FDisplayClusterRenderManager::GetRegisteredWarpPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 69 · prototype

```
void FDisplayClusterRenderManager::GetRegisteredWarpPolicies(TArray<FString> & OutWarpPolicyIDs) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800225)

<a id="sym-800262"></a>

## FDisplayClusterRenderManager::CreateMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 71 · prototype

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterRenderManager::CreateMeshComponent() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800226)

Комментарий исходника

```
Resources
```

<a id="sym-800263"></a>

## FDisplayClusterRenderManager::GetOrCreateCachedTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 72 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterRenderManager::GetOrCreateCachedTexture(const FString & InUniqueTextureName) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800227)

<a id="sym-800264"></a>

## FDisplayClusterRenderManager::GetGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 73 · prototype

```
IDisplayClusterGUILayerController & FDisplayClusterRenderManager::GetGuiLayerController() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800228)

<a id="sym-800265"></a>

## FDisplayClusterRenderManager::GetVblankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 75 · function

```
TSharedPtr<IDisplayClusterVblankMonitor,ESPMode::ThreadSafe> FDisplayClusterRenderManager::GetVblankMonitor()
```

AST · строки 75–78

```
77 Возвращает VBlankMonitor
```

<a id="sym-800266"></a>

## FDisplayClusterRenderManager::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 80 · prototype

```
IDisplayClusterViewportManager * FDisplayClusterRenderManager::GetViewportManager() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800229)

<a id="sym-800267"></a>

## FDisplayClusterRenderManager::ResizeWindow

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 91 · prototype

```
void FDisplayClusterRenderManager::ResizeWindow(int32 WinX,int32 WinY,int32 ResX,int32 ResY)
```

[Разбор связанной реализации](symbols-0801.md#sym-800232)

Комментарий исходника

```

FDisplayClusterRenderManager
```

<a id="sym-800268"></a>

## FDisplayClusterRenderManager::OnBackBufferReadyToPresent_SetCustomPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 92 · prototype

```
void FDisplayClusterRenderManager::OnBackBufferReadyToPresent_SetCustomPresent(class SWindow & Window,class ISlateViewportProvider & ViewportProvider) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800234)

<a id="sym-800269"></a>

## FDisplayClusterRenderManager::OnViewportCreatedHandler_CheckViewportClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 93 · prototype

```
void FDisplayClusterRenderManager::OnViewportCreatedHandler_CheckViewportClass() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800233)

<a id="sym-800270"></a>

## FDisplayClusterRenderManager::CreateRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 107 · prototype

```
TSharedPtr<IDisplayClusterRenderDevice,ESPMode::ThreadSafe> FDisplayClusterRenderManager::CreateRenderDevice() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800230)

Комментарий исходника

```
Helper function to instantiate a rendering device
```

<a id="sym-800271"></a>

## FDisplayClusterRenderManager::CreateRenderSyncPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayClusterRenderManager.h, строка 112 · prototype

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderManager::CreateRenderSyncPolicy() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800231)

<a id="sym-800272"></a>

## UE::DisplayCluster::DisplayDeviceBaseComponent::ImplUpdatePreviewMeshTechvis

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 14 · function

```
void UE::DisplayCluster::DisplayDeviceBaseComponent::ImplUpdatePreviewMeshTechvis(IDisplayClusterViewportPreview & InViewportPreview,UMeshComponent & InMeshComponent)
```

AST · строки 14–40

```
16 Если (InViewportPreview.GetConfiguration().IsTechvisEnabled())
18   Записывает в InMeshComponent.bAffectDynamicIndirectLighting значение true
19   Записывает в InMeshComponent.bAffectIndirectLightingWhileHidden значение true
21 Иначе
25   Если (const UMeshComponent* MeshArchetype = Cast<UMeshComponent>(InMeshComponent.GetArchetype()))
27     Записывает в InMeshComponent.bAffectDynamicIndirectLighting значение MeshArchetype->bAffectDynamicIndirectLighting
28     Записывает в InMeshComponent.bAffectIndirectLightingWhileHidden значение MeshArchetype->bAffectIndirectLightingWhileHidden
33 Вызывает InMeshComponent.SetCastShadow(false)
34 Вызывает InMeshComponent.SetHiddenInGame(false)
35 Вызывает InMeshComponent.SetVisibility(true)
37 Записывает в InMeshComponent.bVisibleInReflectionCaptures значение false
38 Записывает в InMeshComponent.bVisibleInRayTracing значение false
39 Записывает в InMeshComponent.bVisibleInRealTimeSkyCaptures значение false
```

<a id="sym-800273"></a>

## UE::DisplayCluster::DisplayDeviceBaseComponent::ImplUpdatePreviewMeshMaterialInstanceParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 42 · function

```
void UE::DisplayCluster::DisplayDeviceBaseComponent::ImplUpdatePreviewMeshMaterialInstanceParameters(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMaterialInstanceDynamic & InMaterialInstance)
```

AST · строки 42–71

```
45 Выбор ветви — switch (InMaterialType)
47   Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial
48   Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshTechvisMaterial
49     Если (InViewportPreview.HasAnyFlags(EDisplayClusterViewportPreviewFlags::HasChangedPreviewMeshMaterialInstance | EDisplayClusterViewportPreviewFlags::HasChangedPreviewEditableMeshMaterialInstance | EDisplayClusterViewportPreviewFlags::HasChangedPreviewRTT))
52       Если (UTextureRenderTarget2D* PreviewTexture = InViewportPreview.GetPreviewTextureRenderTarget2D())
54         Вызывает InMaterialInstance.SetTextureParameterValue(UE::DisplayClusterDisplayDeviceStrings::material::attr::Preview, PreviewTexture)
56       Иначе
59         Объявляет — static TObjectPtr<UTexture2D> DefaultGridTexture = LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorMaterials/T_1x1_Grid.T_1x1_Grid"));
60         Если (DefaultGridTexture)
62           Вызывает InMaterialInstance.SetTextureParameterValue(UE::DisplayClusterDisplayDeviceStrings::material::attr::Preview, DefaultGridTexture)
66     Выходит из ближайшего цикла или switch — break;
68   Ветка default
69     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800274"></a>

## UDisplayClusterDisplayDeviceBaseComponent::ShouldUseDisplayDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 74 · function

```
bool UDisplayClusterDisplayDeviceBaseComponent::ShouldUseDisplayDevice(IDisplayClusterViewportConfiguration & InConfiguration) const
```

AST · строки 74–83

```
77 Если (InConfiguration.IsPreviewRendering())
79   Возвращает true
82 Возвращает false
```

<a id="sym-800275"></a>

## UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 85 · function

```
TSharedPtr<IDisplayClusterDisplayDeviceProxy,ESPMode::ThreadSafe> UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceProxy(IDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 85–95

```
87 Если (!ShouldUseDisplayDevice(InConfiguration))
89   Возвращает nullptr
92 Вызывает UpdateDisplayDeviceProxyImpl(InConfiguration)
94 Возвращает DisplayDeviceProxy
```

<a id="sym-800276"></a>

## UDisplayClusterDisplayDeviceBaseComponent::UDisplayClusterDisplayDeviceBaseComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 97 · function

```
UDisplayClusterDisplayDeviceBaseComponent::UDisplayClusterDisplayDeviceBaseComponent()
```

AST · строки 97–110

```
99 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MeshMaterialObj(UE::DisplayClusterDisplayDeviceStrings::material::asset::mesh);
100 Вызывает check(MeshMaterialObj.Object)
101 Записывает в MeshMaterial значение MeshMaterialObj.Object
103 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> PreviewMeshMaterialObj(UE::DisplayClusterDisplayDeviceStrings::material::asset::preview_mesh);
104 Вызывает check(PreviewMeshMaterialObj.Object)
105 Записывает в PreviewMeshMaterial значение PreviewMeshMaterialObj.Object
107 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> PreviewMeshTechvisMaterialObj(UE::DisplayClusterDisplayDeviceStrings::material::asset::preview_techvis_mesh);
108 Вызывает check(PreviewMeshTechvisMaterialObj.Object)
109 Записывает в PreviewMeshTechvisMaterial значение PreviewMeshTechvisMaterialObj.Object
```

<a id="sym-800277"></a>

## UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 112 · function

```
TObjectPtr<UMaterial> UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType) const
```

AST · строки 112–139

```
114 Выбор ветви — switch (InMeshType)
116   Ветка EDisplayClusterDisplayDeviceMeshType::DefaultMesh
117     Возвращает MeshMaterial
119   Ветка EDisplayClusterDisplayDeviceMeshType::PreviewMesh
120   Ветка EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh
121     Выбор ветви — switch (InMaterialType)
123       Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial
124         Возвращает PreviewMeshMaterial
126       Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshTechvisMaterial
127         Возвращает PreviewMeshTechvisMaterial
129       Ветка default
130         Выходит из ближайшего цикла или switch — break;
132     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Выходит из ближайшего цикла или switch — break;
138 Возвращает nullptr
```

<a id="sym-800278"></a>

## UDisplayClusterDisplayDeviceBaseComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 141 · function

```
void UDisplayClusterDisplayDeviceBaseComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 141–170

```
143 Объявляет — using namespace UE::DisplayCluster::DisplayDeviceBaseComponent;
145 Если (!ShouldUseDisplayDevice(InViewportPreview.GetConfiguration()))
147   Завершает вызов без значения
150 Выбор ветви — switch (InMeshType)
152   Ветка EDisplayClusterDisplayDeviceMeshType::PreviewMesh
153   Ветка EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh
155     Если (InMeshComponent)
157       Вызывает ImplUpdatePreviewMeshTechvis(InViewportPreview, *InMeshComponent)
161     Если (InMeshMaterialInstance)
163       Вызывает ImplUpdatePreviewMeshMaterialInstanceParameters(InViewportPreview, InMaterialType, *InMeshMaterialInstance)
165     Выходит из ближайшего цикла или switch — break;
167   Ветка default
168     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800279"></a>

## UDisplayClusterDisplayDeviceBaseComponent::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 172 · function

```
void UDisplayClusterDisplayDeviceBaseComponent::SetupSceneView(const IDisplayClusterViewportPreview & InViewportPreview,uint32 ContextNum,FSceneViewFamily & InOutViewFamily,FSceneView & InOutView) const
```

AST · строки 172–175

```
173 Пустое тело функции.
```

<a id="sym-800280"></a>

## UDisplayClusterDisplayDeviceBaseComponent::UpdateDisplayDeviceProxyImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 177 · function

```
void UDisplayClusterDisplayDeviceBaseComponent::UpdateDisplayDeviceProxyImpl(IDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 177–180

```
178 Пустое тело функции.
```

<a id="sym-800281"></a>

## UDisplayClusterDisplayDeviceBaseComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.cpp, строка 183 · function

```
void UDisplayClusterDisplayDeviceBaseComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-800282"></a>

## UDisplayClusterDisplayDeviceComponent::UDisplayClusterDisplayDeviceComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.cpp, строка 15 · function

```
UDisplayClusterDisplayDeviceComponent::UDisplayClusterDisplayDeviceComponent()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-800283"></a>

## UDisplayClusterDisplayDeviceComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.cpp, строка 18 · function

```
void UDisplayClusterDisplayDeviceComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 18–29

```
21 Вызывает Super::OnUpdateDisplayDeviceMeshAndMaterialInstance(InViewportPreview, InMeshType, InMaterialType, InMeshComponent, InMeshMaterialInstance)
24 Если (InMeshMaterialInstance && ShouldUseDisplayDevice(InViewportPreview.GetConfiguration()))
26   Вызывает InMeshMaterialInstance->SetScalarParameterValue(UE::DisplayClusterDisplayDeviceStrings::material::attr::Exposure, Exposure)
27   Вызывает InMeshMaterialInstance->SetScalarParameterValue(UE::DisplayClusterDisplayDeviceStrings::material::attr::Gamma, Gamma)
```

<a id="sym-800284"></a>

## UDisplayClusterDisplayDeviceComponent::UpdateDisplayDeviceProxyImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.cpp, строка 31 · function

```
void UDisplayClusterDisplayDeviceComponent::UpdateDisplayDeviceProxyImpl(IDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 31–71

```
33 Если (!ShouldUseDisplayDevice(InConfiguration))
36   Вызывает DisplayDeviceProxy.Reset()
38   Завершает вызов без значения
41 Если (!bEnableRenderPass || !ColorConversionSettings.IsValid())
44   Вызывает DisplayDeviceProxy.Reset()
46   Завершает вызов без значения
52 Если (FDisplayClusterDisplayDeviceProxy_OpenColorIO* Proxy = static_cast<FDisplayClusterDisplayDeviceProxy_OpenColorIO*>(DisplayDeviceProxy.Get()))
54   Объявляет — const bool bIsOCIOEquals = Proxy->OCIOPassId == ColorConversionSettings.ToString();
55   Если (!bIsOCIOEquals)
57     Вызывает DisplayDeviceProxy.Reset()
61 Если (!DisplayDeviceProxy.IsValid())
64   Объявляет — FOpenColorIORenderPassResources OCIOPassResources = FOpenColorIORendering::GetRenderPassResources(ColorConversionSettings, GMaxRHIFeatureLevel);
65   Если (OCIOPassResources.IsValid())
68     Записывает в DisplayDeviceProxy значение MakeShared<FDisplayClusterDisplayDeviceProxy_OpenColorIO, ESPMode::ThreadSafe>(ColorConversionSettings.ToString(), OCIOPassResources)
```

<a id="sym-800285"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::HasFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.cpp, строка 16 · function

```
bool FDisplayClusterDisplayDeviceProxy_OpenColorIO::HasFinalPass_RenderThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-800286"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.cpp, строка 21 · function

```
bool FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread(const FDisplayClusterShadersTextureUtilsSettings & InTextureUtilsSettings,const TSharedRef<IDisplayClusterShadersTextureUtils,ESPMode::ThreadSafe> & InTextureUtils) const
```

AST · строки 21–73

```
25 Если (!OCIOPassResources.IsValid())
28   Вызывает InTextureUtils->Resolve(InTextureUtilsSettings)
30   Возвращает true
34 Объявляет — FRDGBuilder& GraphBuilder = InTextureUtils->GetOrCreateRDGBuilder();
36 Объявляет — bool bFinalPassResult = false;
37 Вызывает InTextureUtils->ForEachContextByPredicate([&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { // returns true if OCIO is applied. bFinalPassResult = true; // The OCIO output is in sRGB FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, Input.ToScreenPassTexture(), FScreenPassRenderTarget(Output.ToScreenPassTexture(), ERenderTargetLoadAction::EClear), OCIOPassResources, FDisplayClusterViewport_OpenColorIO::GetGammaCorrection(Input.ColorEncoding), FDisplayClusterViewport_OpenColorIO::GetTransformAlpha(Input.ColorEncoding) ); // Convert to output color space if necessary. if (Output.ColorEncoding.GetEqualEncoding() != EDisplayClusterColorEncoding::sRGB) { // Convert OutputTexture color encoding from sRGB to Linear(Holdout): InTextureUtils->ResolveTextureContext( // Customize the settings by requesting a temporary input texture cloned from the output texture. { InTextureUtilsSettings , EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput }, // The input texture is empty, a temporary texture created from the output will be used instead. // Holdout uses the Liner->sRGB transform at the end, so use sRGB as the input encoding here even if it's different. { {}, {EDisplayClusterColorEncoding::sRGB, Input.ColorEncoding.Premultiply } }, // The output texture already contains the OCIO result and will be used as input in this pass. Output ); } })
72 Возвращает bFinalPassResult
```

<a id="sym-800287"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread::__anone46a797b0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.cpp, строка 40 · function

```
FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread::__anone46a797b0102( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 40–70

```
37 Захват лямбды — [&]
42 Записывает в bFinalPassResult значение true
45 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, Input.ToScreenPassTexture(), FScreenPassRenderTarget(Output.ToScreenPassTexture(), ERenderTargetLoadAction::EClear), OCIOPassResources, FDisplayClusterViewport_OpenColorIO::GetGammaCorrection(Input.ColorEncoding), FDisplayClusterViewport_OpenColorIO::GetTransformAlpha(Input.ColorEncoding) )
57 Если (Output.ColorEncoding.GetEqualEncoding() != EDisplayClusterColorEncoding::sRGB)
60   Вызывает InTextureUtils->ResolveTextureContext( // Customize the settings by requesting a temporary input texture cloned from the output texture. { InTextureUtilsSettings , EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput }, // The input texture is empty, a temporary texture created from the output will be used instead. // Holdout uses the Liner->sRGB transform at the end, so use sRGB as the input encoding here even if it's different. { {}, {EDisplayClusterColorEncoding::sRGB, Input.ColorEncoding.Premultiply } }, // The output texture already contains the OCIO result and will be used as input in this pass. Output )
```

<a id="sym-800288"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::FDisplayClusterDisplayDeviceProxy_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.h, строка 17 · function

```
FDisplayClusterDisplayDeviceProxy_OpenColorIO::FDisplayClusterDisplayDeviceProxy_OpenColorIO(const FString & InOCIOPassId,FOpenColorIORenderPassResources & InOCIOPassResources)
```

AST · строки 17–20

```
18 Инициализирует — : OCIOPassId(InOCIOPassId) , OCIOPassResources(InOCIOPassResources)
20 Пустое тело функции.
```

<a id="sym-800289"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::~FDisplayClusterDisplayDeviceProxy_OpenColorIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.h, строка 22 · prototype

```
FDisplayClusterDisplayDeviceProxy_OpenColorIO::~FDisplayClusterDisplayDeviceProxy_OpenColorIO()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800290"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::HasFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.h, строка 26 · prototype

```
bool FDisplayClusterDisplayDeviceProxy_OpenColorIO::HasFinalPass_RenderThread() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800285)

Комментарий исходника

```
~Begin IDisplayClusterDisplayDeviceProxy
```

<a id="sym-800291"></a>

## FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/DisplayDevice/Proxy/DisplayClusterDisplayDeviceProxy_OpenColorIO.h, строка 27 · prototype

```
bool FDisplayClusterDisplayDeviceProxy_OpenColorIO::AddFinalPass_RenderThread(const FDisplayClusterShadersTextureUtilsSettings & InTextureUtilsSettings,const TSharedRef<IDisplayClusterShadersTextureUtils,ESPMode::ThreadSafe> & InTextureUtils) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800286)

<a id="sym-800292"></a>

## UE::DisplayClusterRender::Features::AutoExposure::Math::ExponentialAdaption

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 39 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::Math::ExponentialAdaption(float Current,float Target,float FrameTime,float AdaptionSpeed,float M)
```

AST · строки 39–45

```
41 Объявляет — const float Factor = 1.0f - FMath::Exp2(-FrameTime * AdaptionSpeed);
42 Объявляет — const float Value = Current + (Target - Current) * Factor * M;
44 Возвращает Value
```

<a id="sym-800293"></a>

## UE::DisplayClusterRender::Features::AutoExposure::Math::LinearAdaption

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 48 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::Math::LinearAdaption(float Current,float Target,float FrameTime,float AdaptionSpeed)
```

AST · строки 48–57

```
50 Объявляет — const float Offset = FrameTime * AdaptionSpeed;
52 Объявляет — const float Value = (Current < Target) ? FMath::Min(Target, Current + Offset) : FMath::Max(Target, Current - Offset);
56 Возвращает Value
```

<a id="sym-800294"></a>

## UE::DisplayClusterRender::Features::AutoExposure::Math::ComputeEyeAdaptation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 60 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::Math::ComputeEyeAdaptation(const FEyeAdaptationParametersForCPU & EyeAdaptation,float OldExposure,float TargetExposure,float FrameTime)
```

AST · строки 60–106

```
63 Если (EyeAdaptation.ForceTarget)
65   Возвращает TargetExposure
69 Объявляет — const float SafeOld = FMath::Max(OldExposure, SMALL_NUMBER);
70 Объявляет — const float SafeTarget = FMath::Max(TargetExposure, SMALL_NUMBER);
72 Объявляет — const float LogTargetExposure = FMath::Log2(SafeTarget);
73 Объявляет — const float LogOldExposure = FMath::Log2(SafeOld);
75 Объявляет — const float LogDiff = LogTargetExposure - LogOldExposure;
77 Объявляет — const bool bGoingUp = (LogDiff > 0.0f);
78 Объявляет — const float AdaptionSpeed = bGoingUp ? EyeAdaptation.ExposureSpeedUp : EyeAdaptation.ExposureSpeedDown;
79 Объявляет — const float M = bGoingUp ? EyeAdaptation.ExponentialUpM : EyeAdaptation.ExponentialDownM;
81 Объявляет — const float AbsLogDiff = FMath::Abs(LogDiff);
84 Объявляет — float LogAdaptedExposure = LogTargetExposure;
85 Если (AbsLogDiff > EyeAdaptation.StartDistance)
88   Записывает в LogAdaptedExposure значение LinearAdaption(LogOldExposure, LogTargetExposure, FrameTime, AdaptionSpeed)
90 Иначе
93   Записывает в LogAdaptedExposure значение ExponentialAdaption(LogOldExposure, LogTargetExposure, FrameTime, AdaptionSpeed, M)
96 Ветка препроцессора — #if ENABLE_DISPLAYCLUSTER_AUTOEXPOSURE_LOG_MATH
98   Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "[%d] AutoExposure %.3f -> %.3f = %.3f (S=%.3f, M=%.3f, T=%.4f)", GFrameNumber, LogOldExposure, LogTargetExposure, LogAdaptedExposure, AdaptionSpeed, M, FrameTime)
103 Объявляет — const float AdaptedExposure = FMath::Exp2(LogAdaptedExposure);
105 Возвращает AdaptedExposure
```

<a id="sym-800295"></a>

## UE::DisplayClusterRender::Features::AutoExposure::Math::GetEstimatedLuminance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 113 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::Math::GetEstimatedLuminance(const FEyeAdaptationParametersForCPU & EyeAdaptation,float TargetLuminance,float PrevFrameLuminance)
```

AST · строки 113–123

```
115 Объявляет — const float TargetExposure = FMath::Clamp(TargetLuminance, EyeAdaptation.MinAverageLuminance, EyeAdaptation.MaxAverageLuminance);
116 Объявляет — const float OldExposure = FMath::Clamp(PrevFrameLuminance, EyeAdaptation.MinAverageLuminance, EyeAdaptation.MaxAverageLuminance);
119 Объявляет — const float EstimatedExposure = ComputeEyeAdaptation(EyeAdaptation, OldExposure, TargetExposure, EyeAdaptation.DeltaWorldTime);
120 Объявляет — const float FinalExposure = FMath::Clamp(EstimatedExposure, EyeAdaptation.MinAverageLuminance, EyeAdaptation.MaxAverageLuminance);
122 Возвращает FinalExposure
```

<a id="sym-800296"></a>

## UE::DisplayClusterRender::Features::AutoExposure::IsExtendLuminanceRangeEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 140 · function

```
bool UE::DisplayClusterRender::Features::AutoExposure::IsExtendLuminanceRangeEnabled()
```

AST · строки 140–158

```
149 Объявляет — static const TConsoleVariableData<int32>* const ExtendDefaultLuminanceRangeCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
151 Если (ExtendDefaultLuminanceRangeCVar)
153   Возвращает ExtendDefaultLuminanceRangeCVar->GetValueOnGameThread() != 0
157 Возвращает true
```

<a id="sym-800297"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ForEachViewportWeighted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 171 · function

```
void UE::DisplayClusterRender::Features::AutoExposure::ForEachViewportWeighted(const TArray<FDisplayClusterViewportAutoExposureData> & InViewports,FAutoExposureMetricFunc && MetricFunc)
```

AST · строки 171–205

```
175 Объявляет — uint32 TotalPixels = 0;
176 Перебор — for (const FDisplayClusterViewportAutoExposureData& ViewportIt : InViewports)
178   Объявляет — const uint32 VisiblePixels = FMath::Max(ViewportIt.NumVisiblePixels, 0);
181   Если (TotalPixels > UINT32_MAX - VisiblePixels)
184     Завершает вызов без значения
187   Обновляет TotalPixels операцией += с VisiblePixels
190 Если (TotalPixels == 0)
193   Завершает вызов без значения
196 Перебор — for (const FDisplayClusterViewportAutoExposureData& ViewportIt : InViewports)
199   Объявляет — const double NumVisiblePixels = static_cast<double>(FMath::Max(ViewportIt.NumVisiblePixels, 0));
200   Объявляет — const double NumTotalPixels = static_cast<double>(TotalPixels);
201   Объявляет — const double ViewportWeight = NumVisiblePixels / NumTotalPixels;
203   Вызывает MetricFunc(ViewportIt, ViewportWeight)
```

<a id="sym-800298"></a>

## UE::DisplayClusterRender::Features::AutoExposure::LuminanceMaxFromLensAttenuation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 210 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::LuminanceMaxFromLensAttenuation()
```

AST · строки 210–225

```
212 Объявляет — const bool bExtendedLuminanceRange = IsExtendLuminanceRangeEnabled();
214 Объявляет — static const auto VarEyeAdaptationLensAttenuation = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.EyeAdaptation.LensAttenuation"));
215 Вызывает check(VarEyeAdaptationLensAttenuation)
216 Объявляет — float LensAttenuation = VarEyeAdaptationLensAttenuation->GetValueOnGameThread();
219 Объявляет — const float kISOSaturationSpeedConstant = 0.78f;
221 Объявляет — const float LuminanceMax = kISOSaturationSpeedConstant / FMath::Max<float>(LensAttenuation, .01f);
224 Возвращает bExtendedLuminanceRange ? LuminanceMax : 1.0f
```

<a id="sym-800299"></a>

## UE::DisplayClusterRender::Features::AutoExposure::GetEyeAdaptationParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 230 · function

```
FEyeAdaptationParametersForCPU UE::DisplayClusterRender::Features::AutoExposure::GetEyeAdaptationParameters(const FSceneView & View)
```

AST · строки 230–304

```
232 Объявляет — const bool bExtendedLuminanceRange = IsExtendLuminanceRangeEnabled();
233 Объявляет — const float LuminanceMax = LuminanceMaxFromLensAttenuation();
234 Объявляет — const float kMiddleGrey = 0.18f;
236 Объявляет — const FPostProcessSettings& Settings = View.FinalPostProcessSettings;
240 Объявляет — float MinWhitePointLuminance = 1.0f;
241 Объявляет — float MaxWhitePointLuminance = 1.0f;
243 Если (bExtendedLuminanceRange)
245   Записывает в MinWhitePointLuminance значение EV100ToLuminance(LuminanceMax, Settings.AutoExposureMinBrightness)
246   Записывает в MaxWhitePointLuminance значение EV100ToLuminance(LuminanceMax, Settings.AutoExposureMaxBrightness)
248 Иначе
250   Записывает в MinWhitePointLuminance значение Settings.AutoExposureMinBrightness
251   Записывает в MaxWhitePointLuminance значение Settings.AutoExposureMaxBrightness
253 Записывает в MinWhitePointLuminance значение FMath::Min(MinWhitePointLuminance, MaxWhitePointLuminance)
256 Объявляет — static const auto CVarEyeAdaptationExponentialTransitionDistance = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.EyeAdaptation.ExponentialTransitionDistance"));
258 Вызывает check(CVarEyeAdaptationExponentialTransitionDistance)
264 Объявляет — const float StartDistance = FMath::Max(CVarEyeAdaptationExponentialTransitionDistance->GetValueOnGameThread(), 0.001f);
265 Объявляет — const float StartTimeUp = StartDistance / FMath::Max(Settings.AutoExposureSpeedUp, 0.001f);
266 Объявляет — const float StartTimeDown = StartDistance / FMath::Max(Settings.AutoExposureSpeedDown, 0.001f);
276 Объявляет — const float kFrameTimeEps = 1.0f / 60.0f;
277 Объявляет — const float ExponentialUpM = kFrameTimeEps / ((1.0f - exp2(-kFrameTimeEps * Settings.AutoExposureSpeedUp)) * StartTimeUp);
278 Объявляет — const float ExponentialDownM = kFrameTimeEps / ((1.0f - exp2(-kFrameTimeEps * Settings.AutoExposureSpeedDown)) * StartTimeDown);
281 Объявляет — const float MinAverageLuminance = MinWhitePointLuminance * kMiddleGrey;
282 Объявляет — const float MaxAverageLuminance = MaxWhitePointLuminance * kMiddleGrey;
284 Объявляет — const bool bValidRange = Settings.AutoExposureMinBrightness < Settings.AutoExposureMaxBrightness;
285 Объявляет — const bool bValidSpeeds = Settings.AutoExposureSpeedDown >= 0.f && Settings.AutoExposureSpeedUp >= 0.f;
290 Объявляет — const bool ForceTarget = (View.bCameraCut || !bValidRange || !bValidSpeeds);
292 Объявляет — FEyeAdaptationParametersForCPU Parameters;
293 Записывает в Parameters.MinAverageLuminance значение MinAverageLuminance
294 Записывает в Parameters.MaxAverageLuminance значение MaxAverageLuminance
295 Записывает в Parameters.DeltaWorldTime значение View.Family->Time.GetDeltaWorldTimeSeconds()
296 Записывает в Parameters.ExposureSpeedUp значение Settings.AutoExposureSpeedUp
297 Записывает в Parameters.ExposureSpeedDown значение Settings.AutoExposureSpeedDown
298 Записывает в Parameters.ExponentialDownM значение ExponentialDownM
299 Записывает в Parameters.ExponentialUpM значение ExponentialUpM
300 Записывает в Parameters.StartDistance значение StartDistance
301 Записывает в Parameters.ForceTarget значение ForceTarget
303 Возвращает Parameters
```

<a id="sym-800300"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ComputeDestBrightness

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 317 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::ComputeDestBrightness(const TArray<FDisplayClusterViewportAutoExposureData> & InMeteringViewports)
```

AST · строки 317–343

```
321 Объявляет — double DestLuminance = 0;
324 Вызывает ForEachViewportWeighted(InMeteringViewports, [&](const FDisplayClusterViewportAutoExposureData& ViewportData, const double ViewportWeight) { DestLuminance += ViewportData.LastAverageSceneLuminance * ViewportWeight; })
330 Объявляет — const float LuminanceMax = LuminanceMaxFromLensAttenuation();
332 Объявляет — const float DestLuminanceEV100 = LuminanceToEV100(LuminanceMax, DestLuminance);
333 Объявляет — const float MidGrayLuminanceEV100 = LuminanceToEV100(LuminanceMax, 0.18f);
335 Объявляет — const float FinalDestExposureEV100 = DestLuminanceEV100 - MidGrayLuminanceEV100;
338 Объявляет — const float DestBrightness = IsExtendLuminanceRangeEnabled() ? FinalDestExposureEV100 : EV100ToLuminance(LuminanceMax, FinalDestExposureEV100);
342 Возвращает DestBrightness
```

<a id="sym-800301"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ComputeDestBrightness::__anonc222140a0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 326 · function

```
UE::DisplayClusterRender::Features::AutoExposure::ComputeDestBrightness::__anonc222140a0102(const FDisplayClusterViewportAutoExposureData& ViewportData, const double ViewportWeight)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [&]
327 Обновляет DestLuminance операцией += с ViewportData.LastAverageSceneLuminance * ViewportWeight
```

<a id="sym-800302"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ComputeEyeAdaptationBrightness

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 356 · function

```
float UE::DisplayClusterRender::Features::AutoExposure::ComputeEyeAdaptationBrightness(const FSceneView & View,const float TargetBrightness,const float OldBrightness)
```

AST · строки 356–380

```
358 Объявляет — const bool bExtendLuminanceRangeEnabled = IsExtendLuminanceRangeEnabled();
359 Объявляет — const float LuminanceMax = LuminanceMaxFromLensAttenuation();
362 Объявляет — const FEyeAdaptationParametersForCPU EyeAdaptationParameters = GetEyeAdaptationParameters(View);
364 Объявляет — const float TargetLuminance = bExtendLuminanceRangeEnabled ? EV100ToLuminance(LuminanceMax, TargetBrightness) : TargetBrightness;
368 Объявляет — const float OldLuminance = bExtendLuminanceRangeEnabled ? EV100ToLuminance(LuminanceMax, OldBrightness) : OldBrightness;
373 Объявляет — const float NewLuminance = GetEstimatedLuminance(EyeAdaptationParameters, TargetLuminance, OldLuminance);
375 Объявляет — const float NewBrightness = bExtendLuminanceRangeEnabled ? LuminanceToEV100(LuminanceMax, NewLuminance) : NewLuminance;
379 Возвращает NewBrightness
```

<a id="sym-800303"></a>

## UE::DisplayClusterRender::Features::AutoExposure::IsViewportAllowedForMetering_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 389 · function

```
bool UE::DisplayClusterRender::Features::AutoExposure::IsViewportAllowedForMetering_RenderThread(const TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InViewportProxy)
```

AST · строки 389–416

```
392 Вызывает check(IsInRenderingThread())
394 Объявляет — const TArray<FDisplayClusterViewport_Context>& Contexts = InViewportProxy->GetContexts_RenderThread();
395 Если (Contexts.IsEmpty())
397   Возвращает false
400 Объявляет — const FDisplayClusterViewport_Context& InContext = InViewportProxy->GetContexts_RenderThread()[0];
401 Объявляет — const FDisplayClusterViewport_RenderSettings& InRenderSettings = InViewportProxy->GetRenderSettings_RenderThread();
403 Если (InContext.bDisableRender || InRenderSettings.bSkipRendering)
406   Возвращает false
409 Если (!InContext.RenderThreadData.EyeAdaptationData.CanBeUsed())
412   Возвращает false
415 Возвращает true
```

<a id="sym-800304"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 419 · function

```
FString UE::DisplayClusterRender::Features::AutoExposure::ToString(const FDisplayClusterNodeAutoExposureData & InNodeAutoExposureData)
```

AST · строки 419–428

```
421 Объявляет — FString OutText;
422 Перебор — for (const FDisplayClusterViewportAutoExposureData& ViewportIt : InNodeAutoExposureData.Viewports)
424   Обновляет OutText операцией += с FString::Printf(TEXT(" [%d, %.5f] "), ViewportIt.FrameNumber, ViewportIt.LastAverageSceneLuminance)
427 Возвращает OutText
```

<a id="sym-800305"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 431 · function

```
FString UE::DisplayClusterRender::Features::AutoExposure::ToString(const TMap<FName,FDisplayClusterNodeAutoExposureData> & InPerNodeAutoExposureData)
```

AST · строки 431–450

```
433 Объявляет — FString OutText;
436 Объявляет — TArray<FName> Keys;
437 Вызывает InPerNodeAutoExposureData.GetKeys(Keys)
439 Вызывает Keys.Sort([](const FName& A, const FName& B) { return A.LexicalLess(B); // alphabetical })
444 Перебор — for (const FName& Key : Keys)
446   Обновляет OutText операцией += с FString::Printf(TEXT("%s={%s} "), *Key.ToString(), *ToString(InPerNodeAutoExposureData[Key]))
449 Возвращает OutText
```

<a id="sym-800306"></a>

## UE::DisplayClusterRender::Features::AutoExposure::ToString::__anonc222140a0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 440 · function

```
UE::DisplayClusterRender::Features::AutoExposure::ToString::__anonc222140a0202(const FName& A, const FName& B)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — []
441 Возвращает A.LexicalLess(B)
```

<a id="sym-800307"></a>

## FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 456 · function

```
float FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness(const FDisplayClusterViewport & InViewport,const uint32 InContextNum,FSceneView & View)
```

AST · строки 456–519

```
462 Объявляет — TOptional<float>* PrevFrameBrightness = nullptr;
466 Вызывает PrevFrameBrightnessCache.RemoveAllSwap([](const FPrevFrameBrightnessCacheEntry& Entry) { return !Entry.ViewportWeakPtr.IsValid(); }, EAllowShrinking::No)
472 Перебор — for (FPrevFrameBrightnessCacheEntry& Entry : PrevFrameBrightnessCache)
474   Если (Entry.ContextIndex != InContextNum)
476     Переходит к следующей итерации — continue;
479   Объявляет — const TSharedPtr<const FDisplayClusterViewport, ESPMode::ThreadSafe> ViewportPinned = Entry.ViewportWeakPtr.Pin();
480   Если (!ViewportPinned.IsValid())
482     Переходит к следующей итерации — continue;
486   Если (ViewportPinned.Get() == &InViewport)
488     Записывает в PrevFrameBrightness значение &Entry.PrevFrameBrightness
489     Выходит из ближайшего цикла или switch — break;
493 Если (!PrevFrameBrightness)
496   Объявляет — FPrevFrameBrightnessCacheEntry& NewEntry = PrevFrameBrightnessCache.AddDefaulted_GetRef();
497   Записывает в NewEntry.ViewportWeakPtr значение InViewport.AsShared()
498   Записывает в NewEntry.ContextIndex значение InContextNum
500   Записывает в PrevFrameBrightness значение &NewEntry.PrevFrameBrightness
504 Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
508 Объявляет — const float NewBrightness = PrevFrameBrightness && PrevFrameBrightness->IsSet() ? ComputeEyeAdaptationBrightness(View, *TargetBrightness, PrevFrameBrightness->GetValue()) : *TargetBrightness;
513 Если (PrevFrameBrightness)
515   Записывает в *PrevFrameBrightness значение NewBrightness
518 Возвращает NewBrightness
```

<a id="sym-800308"></a>

## FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness::__anonc222140a0302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 467 · function

```
FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness::__anonc222140a0302(const FPrevFrameBrightnessCacheEntry& Entry)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — []
468 Возвращает !Entry.ViewportWeakPtr.IsValid()
```

<a id="sym-800309"></a>

## FDisplayClusterAutoExposure::ConfigureAutoExposureForSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 521 · function

```
void FDisplayClusterAutoExposure::ConfigureAutoExposureForSceneView(const FDisplayClusterViewport & InViewport,const uint32 InContextNum,FSceneView & View)
```

AST · строки 521–570

```
524 Если (!TargetBrightness.IsSet())
527   Завершает вызов без значения
530 Если (!View.Family || !View.Family->EngineShowFlags.EyeAdaptation)
533   Завершает вызов без значения
537 Если (Settings->IsNodeExcludedFromAutoExposure(InViewport.ClusterNodeId) || Settings->IsViewportExcludedFromAutoExposure(InViewport.GetBaseId(), InViewport.GetViewportFlags()))
540   Завершает вызов без значения
544 Объявляет — FPostProcessSettings& PPSettings = View.FinalPostProcessSettings;
547 Если (View.FinalPostProcessSettings.AutoExposureMethod == EAutoExposureMethod::AEM_Manual)
550   Записывает в PPSettings.bOverride_AutoExposureMethod значение true
551   Записывает в PPSettings.AutoExposureMethod значение EAutoExposureMethod::AEM_Basic
556 Объявляет — const float NewBrightness = ComputeViewportAutoExposureBrightness(InViewport, InContextNum, View);
559 Записывает в PPSettings.bOverride_AutoExposureMinBrightness значение true
560 Записывает в PPSettings.bOverride_AutoExposureMaxBrightness значение true
561 Записывает в PPSettings.AutoExposureMinBrightness значение NewBrightness
562 Записывает в PPSettings.AutoExposureMaxBrightness значение NewBrightness
565 Объявляет — const float CustomAutoExposureSpeed = -1;
566 Записывает в PPSettings.bOverride_AutoExposureSpeedUp значение true
567 Записывает в PPSettings.bOverride_AutoExposureSpeedDown значение true
568 Записывает в PPSettings.AutoExposureSpeedUp значение CustomAutoExposureSpeed
569 Записывает в PPSettings.AutoExposureSpeedDown значение CustomAutoExposureSpeed
```

<a id="sym-800310"></a>

## FDisplayClusterAutoExposure::ReleaseAutoExposureState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 572 · function

```
void FDisplayClusterAutoExposure::ReleaseAutoExposureState()
```

AST · строки 572–587

```
574 Если (AutoExposureState.IsValid())
576   Ветка препроцессора — #if ENABLE_DISPLAYCLUSTER_AUTOEXPOSURE_LOG
577     Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "Delete AutoExposureState.")
580   Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
583   Вызывает IDisplayCluster::Get().GetClusterMgr()->UnregisterCustomState(AutoExposureStateName)
585   Вызывает AutoExposureState.Reset()
```

<a id="sym-800311"></a>

## FDisplayClusterAutoExposure::EnsureAutoExposureStateUsable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 589 · function

```
bool FDisplayClusterAutoExposure::EnsureAutoExposureStateUsable()
```

AST · строки 589–623

```
591 Если (!Configuration->IsClusterRendering())
594   Возвращает false
598 Если (!AutoExposureState.IsValid())
600   Если (!bDisableAutoExposureState)
602     Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
605     Записывает в AutoExposureState значение FAutoExposureState::Create(AutoExposureStateName)
607     Ветка препроцессора — #if ENABLE_DISPLAYCLUSTER_AUTOEXPOSURE_LOG
608       Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "Create AutoExposureState.")
613   Если (!AutoExposureState.IsValid())
616     Записывает в bDisableAutoExposureState значение true
618     Возвращает false
622 Возвращает true
```

<a id="sym-800312"></a>

## FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 625 · function

```
bool FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForCluster(const FDisplayClusterNodeAutoExposureData & CurrentNodeAutoExposureData)
```

AST · строки 625–656

```
627 Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
630 Вызывает PerNodeAutoExposureData.Reset()
632 Если (!EnsureAutoExposureStateUsable())
634   Возвращает false
638 Объявляет — const TSet<FName> ClusterNodesIds = AutoExposureState->GetAvailableNodes();
639 Перебор — for (const FName& NodeId : ClusterNodesIds)
641   Вызывает PerNodeAutoExposureData.Emplace(NodeId, AutoExposureState->GetData(NodeId))
645 Если (Settings->IsNodeAllowedForMetering(Configuration->GetClusterNodeId()))
647   Вызывает AutoExposureState->SetData(CurrentNodeAutoExposureData)
649 Иначе
652   Вызывает AutoExposureState->SetData(FDisplayClusterNodeAutoExposureData())
655 Возвращает true
```

<a id="sym-800313"></a>

## FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 658 · function

```
void FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForPreview(const FDisplayClusterNodeAutoExposureData & CurrentNodeAutoExposureData)
```

AST · строки 658–672

```
661 Объявляет — const FName ClusterNodeId(Configuration->GetClusterNodeId());
663 Если (Settings->IsNodeAllowedForMetering(Configuration->GetClusterNodeId()))
666   Вызывает PerNodeAutoExposureData.Emplace(ClusterNodeId, CurrentNodeAutoExposureData)
668 Иначе
670   Вызывает PerNodeAutoExposureData.Remove(ClusterNodeId)
```

<a id="sym-800314"></a>

## FDisplayClusterAutoExposure::OnEntireClusterPreviewRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 674 · function

```
void FDisplayClusterAutoExposure::OnEntireClusterPreviewRendered()
```

AST · строки 674–680

```
676 Если (Configuration->IsPreviewRendering())
678   Вызывает ComputeAutoExposure()
```

<a id="sym-800315"></a>

## FDisplayClusterAutoExposure::SyncAndComputeAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 682 · function

```
void FDisplayClusterAutoExposure::SyncAndComputeAutoExposure()
```

AST · строки 682–737

```
684 Вызывает check(IsInGameThread())
687 Объявляет — FDisplayClusterNodeAutoExposureData CurrentNodeAutoExposureData;
689 Объявляет — FScopeLock Lock(&DataQueueCS);
690 Если (!DataQueue.IsEmpty())
692   Записывает в CurrentNodeAutoExposureData значение DataQueue[0]
693   Вызывает DataQueue.RemoveAt(0)
698 Если (!Settings->bEnable)
700   Вызывает Release()
702   Завершает вызов без значения
706 Если (Configuration->IsPreviewRendering())
709   Вызывает ReleaseAutoExposureState()
712   Вызывает UpdatePerNodeAutoExposureDataForPreview(CurrentNodeAutoExposureData)
717 Иначе
717   Если (Configuration->IsClusterRendering())
720     Если (!UpdatePerNodeAutoExposureDataForCluster(CurrentNodeAutoExposureData))
722       Вызывает Release()
724       Завершает вызов без значения
728     Вызывает ComputeAutoExposure()
730   Иначе
733     Вызывает Release()
735     Завершает вызов без значения
```

<a id="sym-800316"></a>

## FDisplayClusterAutoExposure::ComputeAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 739 · function

```
void FDisplayClusterAutoExposure::ComputeAutoExposure()
```

AST · строки 739–766

```
741 Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
744 Вызывает TargetBrightness.Reset()
748 Объявляет — TArray<FDisplayClusterViewportAutoExposureData> MeteringViewports;
749 Перебор — for (const TPair<FName, FDisplayClusterNodeAutoExposureData>& NodeIt : PerNodeAutoExposureData)
751   Вызывает MeteringViewports.Append(NodeIt.Value.Viewports)
754 Если (!MeteringViewports.IsEmpty())
757   Записывает в TargetBrightness значение ComputeDestBrightness(MeteringViewports)
759   Ветка препроцессора — #if ENABLE_DISPLAYCLUSTER_AUTOEXPOSURE_LOG
760     Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "[%d] AutoExposure %.5f, Data %ls.", GFrameNumber, TargetBrightness.IsSet() ? *TargetBrightness : 0.0f, *ToString(PerNodeAutoExposureData))
```

<a id="sym-800317"></a>

## FDisplayClusterAutoExposure::GatherMeterViewportsAutoExposureDataAndSync_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 768 · function

```
void FDisplayClusterAutoExposure::GatherMeterViewportsAutoExposureDataAndSync_RenderThread(const TArray<TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe>> & InViewportProxies)
```

AST · строки 768–819

```
770 Объявляет — TArray<FDisplayClusterViewportAutoExposureData> MeterViewports;
772 Если (SettingsProxy->bEnable && !SettingsProxy->IsNodeExcludedFromAutoExposure(Configuration->GetClusterNodeId()))
775   Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
778   Перебор — for (const TSharedPtr<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxy : InViewportProxies)
780     Если (!ViewportProxy.IsValid())
782       Переходит к следующей итерации — continue;
786     Если (!IsViewportAllowedForMetering_RenderThread(ViewportProxy))
788       Переходит к следующей итерации — continue;
792     Если (!SettingsProxy->IsViewportEligibleForMetering(ViewportProxy->GetBaseId(), ViewportProxy->GetViewportFlags()))
794       Переходит к следующей итерации — continue;
797     Объявляет — const FDisplayClusterViewport_Context& InContext = ViewportProxy->GetContexts_RenderThread()[0];
798     Объявляет — const FIntPoint VisibleSize = InContext.OverscanInnerRenderTargetRect.Size();
799     Объявляет — const int32 NumVisiblePixels = VisibleSize.X * VisibleSize.Y;
800     Если (NumVisiblePixels == 0)
802       Переходит к следующей итерации — continue;
806     Вызывает MeterViewports.Add( FDisplayClusterViewportAutoExposureData( InContext.RenderThreadData.EyeAdaptationData, NumVisiblePixels, InContext.RenderThreadData.FrameNumber))
816 Объявляет — FScopeLock Lock(&DataQueueCS);
817 Вызывает DataQueue.Add(MeterViewports)
```

<a id="sym-800318"></a>

## FDisplayClusterAutoExposure::ApplyAutoExposureSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 821 · function

```
void FDisplayClusterAutoExposure::ApplyAutoExposureSettings(const FDisplayClusterConfiguration_AutoExposureSettings & InAutoExposureSettings)
```

AST · строки 821–835

```
824 Объявляет — using namespace UE::DisplayClusterRender::Features::AutoExposure;
827 Записывает в Settings значение MakeShared<FDisplayClusterAutoExposureSettings>(InAutoExposureSettings)
830 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterUpdateAutoExposureSettingsProxy)([ This = AsShared(), NewSettings = Settings](FRHICommandListImmediate& RHICmdList) { This->SettingsProxy = NewSettings; })
```

<a id="sym-800319"></a>

## FDisplayClusterAutoExposure::ApplyAutoExposureSettings::__anonc222140a0402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 832 · function

```
FDisplayClusterAutoExposure::ApplyAutoExposureSettings::__anonc222140a0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 832–834

```
830 Захват лямбды — [ This = AsShared(), NewSettings = Settings]
833 Записывает в This->SettingsProxy значение NewSettings
```

<a id="sym-800320"></a>

## FDisplayClusterAutoExposure::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.cpp, строка 837 · function

```
void FDisplayClusterAutoExposure::Release()
```

AST · строки 837–850

```
839 Ветка препроцессора — #if ENABLE_DISPLAYCLUSTER_AUTOEXPOSURE_LOG
840   Вызывает UE_LOGF(LogDisplayClusterViewport, Log, "FDisplayClusterAutoExposure: Release internal data.")
843 Вызывает PrevFrameBrightnessCache.Reset()
844 Вызывает TargetBrightness.Reset()
846 Вызывает PerNodeAutoExposureData.Reset()
848 Вызывает ReleaseAutoExposureState()
849 Записывает в bDisableAutoExposureState значение false
```

<a id="sym-800321"></a>

## FDisplayClusterViewportAutoExposureData::FDisplayClusterViewportAutoExposureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 22 · prototype

```
FDisplayClusterViewportAutoExposureData::FDisplayClusterViewportAutoExposureData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800322"></a>

## FDisplayClusterViewportAutoExposureData::FDisplayClusterViewportAutoExposureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 23 · function

```
FDisplayClusterViewportAutoExposureData::FDisplayClusterViewportAutoExposureData(const FDisplayClusterViewport_EyeAdaptationData & In,const int32 InNumVisiblePixels,const uint32 InFrameNumber)
```

AST · строки 23–30

```
27 Инициализирует — : FDisplayClusterViewport_EyeAdaptationData(In) , NumVisiblePixels(InNumVisiblePixels) , FrameNumber(InFrameNumber)
30 Пустое тело функции.
```

<a id="sym-800323"></a>

## FDisplayClusterNodeAutoExposureData::FDisplayClusterNodeAutoExposureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 43 · prototype

```
FDisplayClusterNodeAutoExposureData::FDisplayClusterNodeAutoExposureData()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800324"></a>

## FDisplayClusterNodeAutoExposureData::FDisplayClusterNodeAutoExposureData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 45 · function

```
FDisplayClusterNodeAutoExposureData::FDisplayClusterNodeAutoExposureData(const TArray<FDisplayClusterViewportAutoExposureData> & InViewports)
```

AST · строки 45–47

```
46 Инициализирует — : Viewports(InViewports)
47 Пустое тело функции.
```

<a id="sym-800325"></a>

## operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 54 · function

```
FArchive & operator <<(FArchive & Ar,FDisplayClusterViewportAutoExposureData & In)
```

Границы Ctags · строки 54–61

```
56 Операция — Ar << In.LastAverageSceneLuminance
57 Операция — Ar << In.NumVisiblePixels
58 Операция — Ar << In.FrameNumber
60 Возвращает Ar
```

<a id="sym-800326"></a>

## operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 64 · function

```
FArchive & operator <<(FArchive & Ar,FDisplayClusterNodeAutoExposureData & In)
```

Границы Ctags · строки 64–69

```
66 Операция — Ar << In.Viewports
68 Возвращает Ar
```

<a id="sym-800327"></a>

## FDisplayClusterAutoExposure::FDisplayClusterAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 81 · function

```
FDisplayClusterAutoExposure::FDisplayClusterAutoExposure(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 81–85

```
82 Инициализирует — : Configuration(InConfiguration) , Settings(MakeShared<FDisplayClusterAutoExposureSettings, ESPMode::ThreadSafe>()) , SettingsProxy(MakeShared<FDisplayClusterAutoExposureSettings, ESPMode::ThreadSafe>())
85 Пустое тело функции.
```

<a id="sym-800328"></a>

## FDisplayClusterAutoExposure::~FDisplayClusterAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 87 · prototype

```
FDisplayClusterAutoExposure::~FDisplayClusterAutoExposure()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800329"></a>

## FDisplayClusterAutoExposure::ApplyAutoExposureSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 95 · prototype

```
void FDisplayClusterAutoExposure::ApplyAutoExposureSettings(const FDisplayClusterConfiguration_AutoExposureSettings & InAutoExposureSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800318)

Комментарий исходника

```
Apply new auto-exposure settings to the current viewport configuration.

@param InAutoExposureSettings  The auto-exposure settings to apply.
```

<a id="sym-800330"></a>

## FDisplayClusterAutoExposure::ConfigureAutoExposureForSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 104 · prototype

```
void FDisplayClusterAutoExposure::ConfigureAutoExposureForSceneView(const FDisplayClusterViewport & InViewport,uint32 InContextNum,FSceneView & InOutView)
```

[Разбор связанной реализации](symbols-0801.md#sym-800309)

Комментарий исходника

```
Configures AutoExposure settings for a given viewport scene view.

@param InViewport   The nDisplay viewport to configure.
@param InContextNum View context index within the viewport.
@param InOutView    Scene view to apply AutoExposure settings to.
```

<a id="sym-800331"></a>

## FDisplayClusterAutoExposure::GatherMeterViewportsAutoExposureDataAndSync_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 119 · prototype

```
void FDisplayClusterAutoExposure::GatherMeterViewportsAutoExposureDataAndSync_RenderThread(const TArray<TSharedPtr<FDisplayClusterViewportProxy,ESPMode::ThreadSafe>> & InViewportProxies)
```

[Разбор связанной реализации](symbols-0801.md#sym-800317)

Комментарий исходника

```
Collects Auto Exposure (AE) metering data from the given viewport proxies
on this node and forwards it to SyncAndComputeAutoExposure() for cluster-wide
synchronization and global exposure computation.

Executed on the render thread once per frame.

@param InViewportProxies  The viewport proxies on this node that provide
                          AE metering input.
```

<a id="sym-800332"></a>

## FDisplayClusterAutoExposure::SyncAndComputeAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 136 · prototype

```
void FDisplayClusterAutoExposure::SyncAndComputeAutoExposure()
```

[Разбор связанной реализации](symbols-0801.md#sym-800315)

Комментарий исходника

```
Synchronizes Auto Exposure (AE) data across the nDisplay cluster and computes
a unified global exposure value.

Process:
  - For cluster: call UpdatePerNodeAutoExposureDataForCluster()
  - For preview: call UpdatePerNodeAutoExposureDataForPreview()

  - Compute the global exposure by averaging contributions from the
     selected viewports (or all, depending on settings).

The resulting exposure value is consistent across the cluster, preventing
brightness mismatches between displays.
```

<a id="sym-800333"></a>

## FDisplayClusterAutoExposure::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 139 · prototype

```
void FDisplayClusterAutoExposure::Release()
```

[Разбор связанной реализации](symbols-0801.md#sym-800320)

Комментарий исходника

```
Release inner data.
```

<a id="sym-800334"></a>

## FDisplayClusterAutoExposure::OnEntireClusterPreviewRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 142 · prototype

```
void FDisplayClusterAutoExposure::OnEntireClusterPreviewRendered()
```

[Разбор связанной реализации](symbols-0801.md#sym-800314)

Комментарий исходника

```
Called every time previews for all cluster nodes are rendered.
```

<a id="sym-800335"></a>

## FDisplayClusterAutoExposure::ComputeAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 149 · prototype

```
void FDisplayClusterAutoExposure::ComputeAutoExposure()
```

[Разбор связанной реализации](symbols-0801.md#sym-800316)

Комментарий исходника

```
Compute the global exposure by averaging contributions from the
selected viewports (or all, depending on settings).
```

<a id="sym-800336"></a>

## FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 160 · prototype

```
bool FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForCluster(const FDisplayClusterNodeAutoExposureData & CurrentNodeAutoExposureData)
```

[Разбор связанной реализации](symbols-0801.md#sym-800312)

Комментарий исходника

```
Synchronizes Auto Exposure (AE) data across the nDisplay cluster and update ClusterData.

Process:
  1. Publish this node's AE data (NodeId + viewports) to the cluster.
  2. Receive AE data from other nodes.

@param CurrentNodeAutoExposureData  The viewports on this node that contribute AE metrics.
```

<a id="sym-800337"></a>

## FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 167 · prototype

```
void FDisplayClusterAutoExposure::UpdatePerNodeAutoExposureDataForPreview(const FDisplayClusterNodeAutoExposureData & CurrentNodeAutoExposureData)
```

[Разбор связанной реализации](symbols-0801.md#sym-800313)

Комментарий исходника

```
Update ClusterData for preview rendering.

@param CurrentNodeAutoExposureData  The viewports on this node that contribute AE metrics.
```

<a id="sym-800338"></a>

## FDisplayClusterAutoExposure::EnsureAutoExposureStateUsable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 175 · prototype

```
bool FDisplayClusterAutoExposure::EnsureAutoExposureStateUsable()
```

[Разбор связанной реализации](symbols-0801.md#sym-800311)

Комментарий исходника

```
Ensures the AutoExposureState exists and is usable.
Creates the AutoExposureState instance if it does not already exist.

@return true if AutoExposureState is available after this call, false otherwise.
```

<a id="sym-800339"></a>

## FDisplayClusterAutoExposure::ReleaseAutoExposureState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 178 · prototype

```
void FDisplayClusterAutoExposure::ReleaseAutoExposureState()
```

[Разбор связанной реализации](symbols-0801.md#sym-800310)

Комментарий исходника

```
Release AutoExposureState instance.
```

<a id="sym-800340"></a>

## FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposure.h, строка 208 · prototype

```
float FDisplayClusterAutoExposure::ComputeViewportAutoExposureBrightness(const FDisplayClusterViewport & InViewport,const uint32 InContextNum,FSceneView & View)
```

[Разбор связанной реализации](symbols-0801.md#sym-800307)

Комментарий исходника

```
Computes the viewport brightness.
Call only once per frame per viewport context.

@param InViewport    nDisplay viewport to evaluate.
@param InContextNum  Viewport context index (eye/view pass) within the nDisplay viewport.
@param View          Scene view associated with the specified viewport context.

@return Computed brightness value used by the auto-exposure update.
```

<a id="sym-800341"></a>

## FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.cpp, строка 7 · function

```
FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings(const FDisplayClusterConfiguration_AutoExposureSettings & InAutoExposureSettings)
```

AST · строки 7–19

```
10 Записывает в bEnable значение InAutoExposureSettings.bEnabled
12 Записывает в OuterViewportsForMetering значение InAutoExposureSettings.MeteringSettings.Viewports
13 Записывает в ICVFXCamerasForMetering значение InAutoExposureSettings.MeteringSettings.ICVFXCameras
14 Записывает в ClusterNodesForMetering значение InAutoExposureSettings.MeteringSettings.Nodes
16 Записывает в ExcludedOuterViewports значение InAutoExposureSettings.ExcludeSettings.Viewports
17 Записывает в ExcludedICVFXCameras значение InAutoExposureSettings.ExcludeSettings.ICVFXCameras
18 Записывает в ExcludedClusterNodes значение InAutoExposureSettings.ExcludeSettings.Nodes
```

<a id="sym-800342"></a>

## FDisplayClusterAutoExposureSettings::IsNodeExcludedFromAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.cpp, строка 21 · function

```
bool FDisplayClusterAutoExposureSettings::IsNodeExcludedFromAutoExposure(const FString & NodeId) const
```

AST · строки 21–29

```
23 Если (ExcludedClusterNodes.Contains(NodeId))
25   Возвращает true
28 Возвращает false
```

<a id="sym-800343"></a>

## FDisplayClusterAutoExposureSettings::IsNodeAllowedForMetering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.cpp, строка 31 · function

```
bool FDisplayClusterAutoExposureSettings::IsNodeAllowedForMetering(const FString & NodeId) const
```

AST · строки 31–44

```
33 Если (IsNodeExcludedFromAutoExposure(NodeId))
35   Возвращает false
38 Если (ClusterNodesForMetering.IsEmpty() || ClusterNodesForMetering.Contains(NodeId))
40   Возвращает true
43 Возвращает false
```

<a id="sym-800344"></a>

## FDisplayClusterAutoExposureSettings::IsViewportExcludedFromAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.cpp, строка 46 · function

```
bool FDisplayClusterAutoExposureSettings::IsViewportExcludedFromAutoExposure(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags) const
```

AST · строки 46–73

```
51 Если (!EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole))
53   Если (ExcludedOuterViewports.Contains(InViewportBaseId))
55     Возвращает true
59 Иначе
59   Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_InnerFrustum))
61     Если (ExcludedICVFXCameras.Contains(InViewportBaseId))
63       Возвращает true
67   Иначе
67     Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole))
69       Возвращает true
72 Возвращает false
```

<a id="sym-800345"></a>

## FDisplayClusterAutoExposureSettings::IsViewportEligibleForMetering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.cpp, строка 75 · function

```
bool FDisplayClusterAutoExposureSettings::IsViewportEligibleForMetering(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags) const
```

AST · строки 75–102

```
79 Если (IsViewportExcludedFromAutoExposure(InViewportBaseId, InViewportFlags))
81   Возвращает false
85 Если (!EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole))
87   Если (OuterViewportsForMetering.IsEmpty() || OuterViewportsForMetering.Contains(InViewportBaseId))
89     Возвращает true
93 Иначе
93   Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_InnerFrustum))
95     Если (ICVFXCamerasForMetering.IsEmpty() || ICVFXCamerasForMetering.Contains(InViewportBaseId))
97       Возвращает true
101 Возвращает false
```

<a id="sym-800346"></a>

## FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 17 · prototype

```
FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800347"></a>

## FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 18 · prototype

```
FDisplayClusterAutoExposureSettings::FDisplayClusterAutoExposureSettings(const FDisplayClusterConfiguration_AutoExposureSettings & InAutoExposureSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800341)

<a id="sym-800348"></a>

## FDisplayClusterAutoExposureSettings::IsNodeAllowedForMetering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 28 · prototype

```
bool FDisplayClusterAutoExposureSettings::IsNodeAllowedForMetering(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800343)

Комментарий исходника

```
Checks whether the specified cluster node is allowed to contribute its
viewports to auto-exposure metering, based on the given settings.

@param NodeId     The identifier of the cluster node being tested.
@return           True if viewports from this node can be used for metering.
```

<a id="sym-800349"></a>

## FDisplayClusterAutoExposureSettings::IsNodeExcludedFromAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 39 · prototype

```
bool FDisplayClusterAutoExposureSettings::IsNodeExcludedFromAutoExposure(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800342)

Комментарий исходника

```
Checks whether the specified cluster node is excluded from auto-exposure.

A node marked as excluded prevents all of its viewports from participating
in auto-exposure metering and from receiving auto-exposure customization.

@param NodeId  Identifier of the cluster node to check.
@return        True if the node is excluded from auto-exposure.
```

<a id="sym-800350"></a>

## FDisplayClusterAutoExposureSettings::IsViewportEligibleForMetering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 48 · prototype

```
bool FDisplayClusterAutoExposureSettings::IsViewportEligibleForMetering(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800345)

Комментарий исходника

```
Checks whether the specified viewport is eligible to contribute to auto-exposure metering.

@param InViewportBaseId  Base viewport identifier (shared across derived/tiled viewports).
@param InViewportFlags   Viewport usage flags (e.g. Regular, InCamera, Chromakey, LightCard).
@return                  True if this viewport is allowed to participate in AE metering.
```

<a id="sym-800351"></a>

## FDisplayClusterAutoExposureSettings::IsViewportExcludedFromAutoExposure

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/AutoExposure/DisplayClusterAutoExposureSettings.h, строка 60 · prototype

```
bool FDisplayClusterAutoExposureSettings::IsViewportExcludedFromAutoExposure(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800344)

Комментарий исходника

```
Checks whether the specified viewport is excluded from auto-exposure.

A viewport marked as excluded will not contribute to auto-exposure
metering and will not receive auto-exposure customization.

@param InViewportBaseId  Base viewport identifier (shared across derived/tiled viewports).
@param InViewportFlags   Viewport usage flags (e.g. Regular, InCamera, Chromakey, LightCard).
@return                  True if the viewport is excluded from auto-exposure.
```

<a id="sym-800352"></a>

## UE::DisplayClusterRender::Features::Upscaler::UseCustomUpscalers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 49 · function

```
bool UE::DisplayClusterRender::Features::Upscaler::UseCustomUpscalers()
```

AST · строки 49–52

```
51 Возвращает GDisplayClusterRenderUpscaling_EnableCustomUpscalers && GDisplayClusterRenderUpscaling_Enable
```

<a id="sym-800353"></a>

## UE::DisplayClusterRender::Features::Upscaler::ForeachUpscaler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 55 · function

```
void UE::DisplayClusterRender::Features::Upscaler::ForeachUpscaler(TFunction<void (IUpscalerModularFeature &)> IteratorFunc)
```

AST с фрагментами · строки 55–78

```
57 Объявляет — static IModularFeatures& ModularFeatures = IModularFeatures::Get();
58 Вызывает ModularFeatures.LockModularFeatureList()
59 Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
65 Объявляет — const TArray<IUpscalerModularFeature*> UpscalerModularFeatures = ModularFeatures.GetModularFeatureImplementations<IUpscalerModularFeature>(IUpscalerModularFeature::ModularFeatureName);
66 Перебор — for (IUpscalerModularFeature* UpscalerModularFeature : UpscalerModularFeatures)
68   Если (UpscalerModularFeature == nullptr)
70     Переходит к следующей итерации — continue;
73   Если (UpscalerModularFeature->IsFeatureEnabled())
75     Вызывает IteratorFunc(*UpscalerModularFeature)
```

<a id="sym-800354"></a>

## UE::DisplayClusterRender::Features::Upscaler::GetGlobalScreenPercentage

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 81 · function

```
float UE::DisplayClusterRender::Features::Upscaler::GetGlobalScreenPercentage()
```

AST · строки 81–94

```
83 Объявляет — static const TConsoleVariableData<float>* CVarScreenPercentage = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.ScreenPercentage"));
84 Если (CVarScreenPercentage)
86   Объявляет — const float GlobalScreenPercentage = CVarScreenPercentage->GetValueOnGameThread() / 100.0f;
87   Если (GlobalScreenPercentage > 0)
89     Возвращает GlobalScreenPercentage
93 Возвращает 1.0f
```

<a id="sym-800355"></a>

## UE::DisplayClusterRender::Features::Upscaler::GetSecondaryViewFraction

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 97 · function

```
float UE::DisplayClusterRender::Features::Upscaler::GetSecondaryViewFraction(const float InDPIScale)
```

AST · строки 97–127

```
99 Объявляет — static IConsoleVariable* CVarCustomSecondaryScreenPercentage = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SecondaryScreenPercentage.GameViewport"), false);
100 Если (CVarCustomSecondaryScreenPercentage)
102   Объявляет — const float CustomSecondaryScreenPercentage = CVarCustomSecondaryScreenPercentage->GetFloat();
103   Если (CustomSecondaryScreenPercentage > 0.0)
106     Возвращает FMath::Min(CustomSecondaryScreenPercentage / 100.0f, 1.0f)
110 Ветка препроцессора — #if WITH_EDITOR
113   Если (GIsEditor && !GIsHighResScreenshot && InDPIScale > 0.0)
115     Объявляет — static IConsoleVariable* CVarEditorViewportHighDPIPtr = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.HighDPI"));
116     Если (CVarEditorViewportHighDPIPtr && CVarEditorViewportHighDPIPtr->GetInt() == 0)
119       Объявляет — const float DPIDerivedResolutionFraction = FMath::Min(1.0f / InDPIScale, 1.0f);
121       Возвращает DPIDerivedResolutionFraction
126 Возвращает 1.0f
```

<a id="sym-800356"></a>

## UE::DisplayClusterRender::Features::Upscaler::CanUseTemporalUpscaler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 131 · function

```
bool UE::DisplayClusterRender::Features::Upscaler::CanUseTemporalUpscaler()
```

AST · строки 131–135

```
133 Объявляет — static const IConsoleVariable* CVarTemporalAAUpscaler = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TemporalAA.Upscaler"));
134 Возвращает CVarTemporalAAUpscaler && (CVarTemporalAAUpscaler->GetInt() != 0)
```

<a id="sym-800357"></a>

## UE::DisplayClusterRender::Features::Upscaler::CanUseMSAA

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 138 · function

```
bool UE::DisplayClusterRender::Features::Upscaler::CanUseMSAA(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 138–154

```
140 Объявляет — static auto* MSAACountCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MSAACount"));
141 Если (MSAACountCVar->GetValueOnAnyThread() <= 0)
143   Возвращает false
146 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
147 Если ((InFeatureLevel >= ERHIFeatureLevel::SM5 && !IsForwardShadingEnabled(ShaderPlatform)))
150   Возвращает false
153 Возвращает true
```

<a id="sym-800358"></a>

## UE::DisplayClusterRender::Features::Upscaler::SceneViewSupportsTemporalUpscaler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 157 · function

```
bool UE::DisplayClusterRender::Features::Upscaler::SceneViewSupportsTemporalUpscaler(const FSceneView & InSceneView)
```

AST · строки 157–171

```
160 Выбор ветви — switch (InSceneView.AntiAliasingMethod)
162   Ветка EAntiAliasingMethod::AAM_TSR
163   Ветка EAntiAliasingMethod::AAM_TemporalAA
164     Возвращает true
166   Ветка default
167     Выходит из ближайшего цикла или switch — break;
170 Возвращает false
```

<a id="sym-800359"></a>

## UE::DisplayClusterRender::Features::Upscaler::GetDefaultAntiAliasingMethod

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 174 · function

```
EDisplayClusterUpscalerAntiAliasingMethod UE::DisplayClusterRender::Features::Upscaler::GetDefaultAntiAliasingMethod(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 174–210

```
176 Объявляет — static auto* DefaultAntiAliasingCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AntiAliasingMethod"));
177 Объявляет — static EAntiAliasingMethod DefaultAntiAliasingMethod = EAntiAliasingMethod(FMath::Clamp<int32>(DefaultAntiAliasingCvar->GetValueOnAnyThread(), 0, AAM_MAX));
179 Выбор ветви — switch (DefaultAntiAliasingMethod)
181   Ветка EAntiAliasingMethod::AAM_FXAA
182     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
184   Ветка EAntiAliasingMethod::AAM_MSAA
185     Если (CanUseMSAA(InFeatureLevel))
187       Возвращает EDisplayClusterUpscalerAntiAliasingMethod::MSAA
189     Выходит из ближайшего цикла или switch — break;
191   Ветка EAntiAliasingMethod::AAM_TemporalAA
192     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::TAA
194   Ветка EAntiAliasingMethod::AAM_TSR
196     Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
197     Если (!SupportsTSR(ShaderPlatform))
200       Возвращает EDisplayClusterUpscalerAntiAliasingMethod::TAA
203     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::TSR
205   Ветка default
206     Выходит из ближайшего цикла или switch — break;
209 Возвращает EDisplayClusterUpscalerAntiAliasingMethod::None
```

<a id="sym-800360"></a>

## UE::DisplayClusterRender::Features::Upscaler::GetSuitableAntiAliasingMethod

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 223 · function

```
EDisplayClusterUpscalerAntiAliasingMethod UE::DisplayClusterRender::Features::Upscaler::GetSuitableAntiAliasingMethod(const FDisplayClusterViewport & InViewport,const FDisplayClusterUpscalerSettings & InUpscalerSettings,const FSceneViewFamily & InViewFamily,const FSceneView & InSceneView)
```

AST · строки 223–304

```
229 Объявляет — const bool bWillApplyTemporalAA = InViewFamily.EngineShowFlags.PostProcessing || InSceneView.bIsPlanarReflection;
231 Если (!bWillApplyTemporalAA || !InViewFamily.EngineShowFlags.AntiAliasing)
233   Возвращает EDisplayClusterUpscalerAntiAliasingMethod::None
237 Объявляет — EDisplayClusterUpscalerAntiAliasingMethod AntiAliasingMethod = InUpscalerSettings.AntiAliasingMethod;
240 Если (!GDisplayClusterRenderUpscaling_Enable)
242   Записывает в AntiAliasingMethod значение EDisplayClusterUpscalerAntiAliasingMethod::Default
246 Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TAA || AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TSR)
249   Если (!CanUseTemporalUpscaler())
251     Записывает в AntiAliasingMethod значение EDisplayClusterUpscalerAntiAliasingMethod::Default
256 Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::MSAA && !CanUseMSAA(InSceneView.GetFeatureLevel()))
258   Записывает в AntiAliasingMethod значение EDisplayClusterUpscalerAntiAliasingMethod::Default
262 Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::Default)
264   Записывает в AntiAliasingMethod значение GetDefaultAntiAliasingMethod(InSceneView.GetFeatureLevel())
267 Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TAA)
270   Если (!InViewFamily.EngineShowFlags.TemporalAA || !InViewFamily.bRealtimeUpdate || !SupportsGen4TAA(InSceneView.GetShaderPlatform()))
272     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
275 Иначе
275   Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TSR)
278     Если (!InViewFamily.EngineShowFlags.TemporalAA || !InViewFamily.bRealtimeUpdate || !SupportsTSR(InSceneView.GetShaderPlatform()))
280       Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
284 Если (AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TAA || AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::TSR)
288   Если (InSceneView.State == nullptr)
290     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
294   Если (!InViewport.Configuration->GetPreviewSettings().bPreviewEnableTSR)
296     Если (InViewport.Configuration->IsPreviewRendering())
298       Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
303 Возвращает AntiAliasingMethod
```

<a id="sym-800361"></a>

## FDisplayClusterUpscaler::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 307 · function

```
void FDisplayClusterUpscaler::SetupSceneView(const FDisplayClusterViewport & InViewport,const FDisplayClusterUpscalerSettings & InUpscalerSettings,const FSceneViewFamily & InViewFamily,FSceneView & InOutView)
```

AST · строки 307–360

```
313 Объявляет — using namespace UE::DisplayClusterRender::Features::Upscaler;
316 Объявляет — const EDisplayClusterUpscalerAntiAliasingMethod SuitableAntiAliasingMethod = GetSuitableAntiAliasingMethod(InViewport, InUpscalerSettings, InViewFamily, InOutView);
317 Выбор ветви — switch (SuitableAntiAliasingMethod)
319   Ветка EDisplayClusterUpscalerAntiAliasingMethod::None
320     Записывает в InOutView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
321     Записывает в InOutView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
322     Выходит из ближайшего цикла или switch — break;
324   Ветка EDisplayClusterUpscalerAntiAliasingMethod::FXAA
325     Записывает в InOutView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_FXAA
326     Записывает в InOutView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
327     Выходит из ближайшего цикла или switch — break;
329   Ветка EDisplayClusterUpscalerAntiAliasingMethod::MSAA
330     Записывает в InOutView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_MSAA
331     Записывает в InOutView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
332     Выходит из ближайшего цикла или switch — break;
334   Ветка EDisplayClusterUpscalerAntiAliasingMethod::TAA
335     Записывает в InOutView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_TemporalAA
336     Записывает в InOutView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
337     Выходит из ближайшего цикла или switch — break;
339   Ветка EDisplayClusterUpscalerAntiAliasingMethod::TSR
340     Записывает в InOutView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_TSR
341     Записывает в InOutView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
342     Выходит из ближайшего цикла или switch — break;
344   Ветка default
345     Выходит из ближайшего цикла или switch — break;
349 Если (!InUpscalerSettings.CustomUpscalerName.IsNone() && UseCustomUpscalers())
351   Вызывает ForeachUpscaler( [&](IUpscalerModularFeature& Upscaler) { if (Upscaler.GetName() == InUpscalerSettings.CustomUpscalerName) { Upscaler.SetupSceneView(InUpscalerSettings.CustomUpscalerSettings, InOutView); } })
```

<a id="sym-800362"></a>

## FDisplayClusterUpscaler::SetupSceneView::__anon4a0754320102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 353 · function

```
FDisplayClusterUpscaler::SetupSceneView::__anon4a0754320102(IUpscalerModularFeature& Upscaler)
```

Лямбда AST · строки 353–358

```
352 Захват лямбды — [&]
354 Если (Upscaler.GetName() == InUpscalerSettings.CustomUpscalerName)
356   Вызывает Upscaler.SetupSceneView(InUpscalerSettings.CustomUpscalerSettings, InOutView)
```

<a id="sym-800363"></a>

## FDisplayClusterUpscaler::PostConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 362 · function

```
FName FDisplayClusterUpscaler::PostConfigureViewFamily(const FDisplayClusterUpscalerSettings & InUpscalerSettings,const float InScreenPercentage,const float InDPIScale,FSceneViewFamilyContext & InOutViewFamily,const TArray<FSceneView * > & InOutViews)
```

AST с фрагментами · строки 362–512

```
369 Объявляет — using namespace UE::DisplayClusterRender::Features::Upscaler;
372 Вызывает check(InOutViewFamily.Views.Num() == 1)
373 Вызывает check(InOutViewFamily.Views[0])
375 Ветка препроцессора — #if WITH_EDITOR
376   Если (GIsEditor)
379     Записывает в InOutViewFamily.EngineShowFlags.ScreenPercentage значение true
384 Если (!InOutViewFamily.SupportsScreenPercentage())
386   Записывает в InOutViewFamily.EngineShowFlags.ScreenPercentage значение false
389 Если (!InOutViewFamily.EngineShowFlags.ScreenPercentage)
391   Возвращает NAME_None
395 Если (InOutViewFamily.GetScreenPercentageInterface() != nullptr)
397   Возвращает NAME_None
400 Объявляет — FUpscalerModularFeatureParameters UpscalerParam;
401 Записывает в UpscalerParam.UpscalerScreenPercentage значение InScreenPercentage
402 Записывает в UpscalerParam.SecondaryScreenPercentage значение GetSecondaryViewFraction(InDPIScale)
404 Вызывает check(UpscalerParam.UpscalerScreenPercentage > 0.0f)
405 Вызывает check(UpscalerParam.SecondaryScreenPercentage > 0.0f)
408 Если (!InUpscalerSettings.CustomUpscalerName.IsNone() && UseCustomUpscalers())
411   Объявляет — FName UpscalerName = NAME_None;
412   Вызывает ForeachUpscaler([&](IUpscalerModularFeature& Upscaler) { if (Upscaler.GetName() == InUpscalerSettings.CustomUpscalerName) { if (Upscaler.PostConfigureViewFamily( InUpscalerSettings.CustomUpscalerSettings, UpscalerParam, InOutViewFamily)) { // Return upscaler name on success UpscalerName = Upscaler.GetName(); } } })
426   Если (UpscalerName != NAME_None)
429     Вызывает check(InOutViewFamily.GetScreenPercentageInterface())
431     Возвращает UpscalerName
436 Если (InOutViews.IsEmpty() || InOutViews[0] == nullptr)
438   Возвращает NAME_None
442 Объявляет — const EPrimaryScreenPercentageMethod PrimaryScreenPercentageMethod = InOutViews[0]->PrimaryScreenPercentageMethod;
443 Объявляет — const EAntiAliasingMethod AntiAliasingMethod = InOutViews[0]->AntiAliasingMethod;
446 Объявляет — const float GlobalScreenPercentage = GetGlobalScreenPercentage();
449 Объявляет — FVector2f TemporalUpscaleResolutionFractionRange = FVector2f::ZeroVector;
450 Если (PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale)
452   Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_TemporalAA)
455     Записывает в TemporalUpscaleResolutionFractionRange значение FVector2f( ISceneViewFamilyScreenPercentage::kMinTAAUpsampleResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxTAAUpsampleResolutionFraction)
459   Иначе
459     Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_TSR)
462       Записывает в TemporalUpscaleResolutionFractionRange значение FVector2f( ISceneViewFamilyScreenPercentage::kMinTSRResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxTSRResolutionFraction)
470 Если (TemporalUpscaleResolutionFractionRange.GetMin() > 0)
473   Объявляет — const float FinalResolutionFraction = UpscalerParam.UpscalerScreenPercentage * GlobalScreenPercentage;
474   Если (FinalResolutionFraction < TemporalUpscaleResolutionFractionRange.X)
477     Объявляет — const float RemainingScreenPercentage = UpscalerParam.UpscalerScreenPercentage / TemporalUpscaleResolutionFractionRange.X;
478     Обновляет UpscalerParam.SecondaryScreenPercentage операцией *= с RemainingScreenPercentage
481     Записывает в UpscalerParam.UpscalerScreenPercentage значение TemporalUpscaleResolutionFractionRange.X / GlobalScreenPercentage
483   Иначе
483     Если (FinalResolutionFraction > TemporalUpscaleResolutionFractionRange.Y)
486       Объявляет — const float RemainingScreenPercentage = UpscalerParam.UpscalerScreenPercentage / TemporalUpscaleResolutionFractionRange.Y;
487       Обновляет UpscalerParam.SecondaryScreenPercentage операцией *= с RemainingScreenPercentage
490       Записывает в UpscalerParam.UpscalerScreenPercentage значение TemporalUpscaleResolutionFractionRange.Y / GlobalScreenPercentage
494 Объявляет — const float FinalResolutionFraction = UpscalerParam.UpscalerScreenPercentage * GlobalScreenPercentage;
498 Объявляет — float ClampedFinalResolutionFraction = FMath::Clamp( FinalResolutionFraction, ISceneViewFamilyScreenPercentage::kMinResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxResolutionFraction);
503 Записывает в UpscalerParam.UpscalerScreenPercentage значение ClampedFinalResolutionFraction / GlobalScreenPercentage
506 Вызывает InOutViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( InOutViewFamily, UpscalerParam.UpscalerScreenPercentage))
509 Записывает в InOutViewFamily.SecondaryViewFraction значение UpscalerParam.SecondaryScreenPercentage
511 Возвращает NAME_None
```

<a id="sym-800364"></a>

## FDisplayClusterUpscaler::PostConfigureViewFamily::__anon4a0754320202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 413 · function

```
FDisplayClusterUpscaler::PostConfigureViewFamily::__anon4a0754320202(IUpscalerModularFeature& Upscaler)
```

Лямбда AST · строки 413–424

```
412 Захват лямбды — [&]
414 Если (Upscaler.GetName() == InUpscalerSettings.CustomUpscalerName)
416   Если (Upscaler.PostConfigureViewFamily( InUpscalerSettings.CustomUpscalerSettings, UpscalerParam, InOutViewFamily))
421     Записывает в UpscalerName значение Upscaler.GetName()
```

<a id="sym-800365"></a>

## FDisplayClusterUpscaler::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 514 · function

```
void FDisplayClusterUpscaler::InitializeNewFrame()
```

AST · строки 514–580

```
516 Объявляет — using namespace UE::DisplayClusterRender::Features::Upscaler;
519 Объявляет — static TMap<FName, FGuid> SceneViewExtensionIsActiveFunctorsMap;
523 Объявляет — TMap<FName, FGuid> NewSceneViewExtensionIsActiveFunctorsMap;
525 Вызывает ForeachUpscaler( [&](IUpscalerModularFeature& Upscaler) { // Register IsActive Functors const FName& UpscalerName = Upscaler.GetName(); if (SceneViewExtensionIsActiveFunctorsMap.Contains(UpscalerName)) { // Use exist Guid NewSceneViewExtensionIsActiveFunctorsMap.Emplace(UpscalerName, SceneViewExtensionIsActiveFunctorsMap[UpscalerName]); } else { FSceneViewExtensionIsActiveFunctor IsActiveFunctor; IsActiveFunctor.IsActiveFunction = [UpscalerName](const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { // Note: SceneViewExtension this pointer is always passed to functors from FSceneViewExtensionBase::IsActiveThisFrame, we confirm this remains so. check(SceneViewExtension); // Is nDisplay context static const FDisplayClusterSceneViewExtensionContext DCViewExtensionContext; if (Context.IsA(MoveTempIfPossible(DCViewExtensionContext))) { // Is viewport exist const FDisplayClusterSceneViewExtensionContext& DisplayContext = static_cast<const FDisplayClusterSceneViewExtensionContext&>(Context); if (DisplayContext.DisplayClusterViewport.IsValid()) { const FDisplayClusterUpscalerSettings& UpscalerSettings = DisplayContext.DisplayClusterViewport->GetRenderSettings().UpscalerSettings; if (!UpscalerSettings.bIsActive) { // Custom upscalers are disabled for this viewport return TOptional<bool>(false); } if (UpscalerSettings.CustomUpscalerName != UpscalerName) { // This viewport uses a different upscaler. return TOptional<bool>(false); } return TOptional<bool>(true); } } return TOptional<bool>(); }; if (Upscaler.AddSceneViewExtensionIsActiveFunctor(IsActiveFunctor)) { NewSceneViewExtensionIsActiveFunctorsMap.Emplace(UpscalerName, IsActiveFunctor.GetGuid()); } } })
579 Записывает в SceneViewExtensionIsActiveFunctorsMap значение NewSceneViewExtensionIsActiveFunctorsMap
```

<a id="sym-800366"></a>

## FDisplayClusterUpscaler::InitializeNewFrame::__anon4a0754320302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 527 · function

```
FDisplayClusterUpscaler::InitializeNewFrame::__anon4a0754320302(IUpscalerModularFeature& Upscaler)
```

Лямбда AST · строки 527–576

```
526 Захват лямбды — [&]
529 Объявляет — const FName& UpscalerName = Upscaler.GetName();
530 Если (SceneViewExtensionIsActiveFunctorsMap.Contains(UpscalerName))
533   Вызывает NewSceneViewExtensionIsActiveFunctorsMap.Emplace(UpscalerName, SceneViewExtensionIsActiveFunctorsMap[UpscalerName])
535 Иначе
537   Объявляет — FSceneViewExtensionIsActiveFunctor IsActiveFunctor;
538   Записывает в IsActiveFunctor.IsActiveFunction значение [UpscalerName](const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { // Note: SceneViewExtension this pointer is always passed to functors from FSceneViewExtensionBase::IsActiveThisFrame, we confirm this remains so. check(SceneViewExtension); // Is nDisplay context static const FDisplayClusterSceneViewExtensionContext DCViewExtensionContext; if (Context.IsA(MoveTempIfPossible(DCViewExtensionContext))) { // Is viewport exist const FDisplayClusterSceneViewExtensionContext& DisplayContext = static_cast<const FDisplayClusterSceneViewExtensionContext&>(Context); if (DisplayContext.DisplayClusterViewport.IsValid()) { const FDisplayClusterUpscalerSettings& UpscalerSettings = DisplayContext.DisplayClusterViewport->GetRenderSettings().UpscalerSettings; if (!UpscalerSettings.bIsActive) { // Custom upscalers are disabled for this viewport return TOptional<bool>(false); } if (UpscalerSettings.CustomUpscalerName != UpscalerName) { // This viewport uses a different upscaler. return TOptional<bool>(false); } return TOptional<bool>(true); } } return TOptional<bool>(); }
571   Если (Upscaler.AddSceneViewExtensionIsActiveFunctor(IsActiveFunctor))
573     Вызывает NewSceneViewExtensionIsActiveFunctorsMap.Emplace(UpscalerName, IsActiveFunctor.GetGuid())
```

<a id="sym-800367"></a>

## FDisplayClusterUpscaler::InitializeNewFrame::__anon4a0754320302::__anon4a0754320402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.cpp, строка 539 · function

```
FDisplayClusterUpscaler::InitializeNewFrame::__anon4a0754320302::__anon4a0754320402(const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context)
```

Лямбда AST · строки 539–569

```
538 Захват лямбды — [UpscalerName]
541 Вызывает check(SceneViewExtension)
544 Объявляет — static const FDisplayClusterSceneViewExtensionContext DCViewExtensionContext;
545 Если (Context.IsA(MoveTempIfPossible(DCViewExtensionContext)))
548   Объявляет — const FDisplayClusterSceneViewExtensionContext& DisplayContext = static_cast<const FDisplayClusterSceneViewExtensionContext&>(Context);
549   Если (DisplayContext.DisplayClusterViewport.IsValid())
551     Объявляет — const FDisplayClusterUpscalerSettings& UpscalerSettings = DisplayContext.DisplayClusterViewport->GetRenderSettings().UpscalerSettings;
552     Если (!UpscalerSettings.bIsActive)
555       Возвращает TOptional<bool>(false)
558     Если (UpscalerSettings.CustomUpscalerName != UpscalerName)
561       Возвращает TOptional<bool>(false)
564     Возвращает TOptional<bool>(true)
568 Возвращает TOptional<bool>()
```

<a id="sym-800368"></a>

## FDisplayClusterUpscaler::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.h, строка 24 · prototype

```
void FDisplayClusterUpscaler::InitializeNewFrame()
```

[Разбор связанной реализации](symbols-0801.md#sym-800365)

Комментарий исходника

```
Prepares all registered upscaler modular features for the new frame.
Should be called at the start of each frame.
```

<a id="sym-800369"></a>

## FDisplayClusterUpscaler::PostConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.h, строка 34 · prototype

```
FName FDisplayClusterUpscaler::PostConfigureViewFamily(const FDisplayClusterUpscalerSettings & InUpscalerSettings,const float InScreenPercentage,const float InDPIScale,FSceneViewFamilyContext & InOutViewFamily,const TArray<FSceneView * > & InOutViews)
```

[Разбор связанной реализации](symbols-0801.md#sym-800363)

Комментарий исходника

```
Configure upscaler and viewfamily for ertain settings.

@param InUpscalerSettings - (in) the settings to apply for viewport
@param InScreenPercentage - (inj screen percentage of the viewport
@param InDPIScale         - (in) The DPI scale of the window
@param InOutViewFamily    - (in, out) The view family that will be configured.
@param InOutViews         - (in, out) The views in the family that will be configured.
```

<a id="sym-800370"></a>

## FDisplayClusterUpscaler::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Features/DisplayClusterUpscaler.h, строка 48 · prototype

```
void FDisplayClusterUpscaler::SetupSceneView(const FDisplayClusterViewport & InViewport,const FDisplayClusterUpscalerSettings & InUpscalerSettings,const FSceneViewFamily & InViewFamily,FSceneView & InOutView)
```

[Разбор связанной реализации](symbols-0801.md#sym-800361)

Комментарий исходника

```
Configure scene view for upscalers.
@param InViewport         - (in) the viewport who ask for this setup
@param InUpscalerSettings - (in) the settings to apply for view
@param InViewFamily       - (in) ViewFamily that own this view.
@param InOutView          - (in, out) The view that will be configured.
```

<a id="sym-800371"></a>

## UE::nDisplay::Core::GUILayer::Private::__anonbe6963dc0111::GetGuilLayerTextureSizeFromCvar

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 67 · function

```
FIntPoint UE::nDisplay::Core::GUILayer::Private::__anonbe6963dc0111::GetGuilLayerTextureSizeFromCvar(const FString & InResolution)
```

AST · строки 67–91

```
69 Объявляет — FString StrWidth;
70 Объявляет — FString StrHeight;
73 Объявляет — const bool bWasSplit = InResolution.Split(TEXT("x"), &StrWidth, &StrHeight, ESearchCase::IgnoreCase);
74 Если (!bWasSplit)
76   Возвращает FIntPoint::ZeroValue
80 Объявляет — FIntPoint Output = FIntPoint::ZeroValue;
81 Записывает в Output.X значение FCString::Atoi(*StrWidth)
82 Записывает в Output.Y значение FCString::Atoi(*StrHeight)
85 Если (!(Output.X >= 1 && Output.Y >= 1))
87   Возвращает FIntPoint::ZeroValue
90 Возвращает Output
```

<a id="sym-800372"></a>

## UE::nDisplay::Core::GUILayer::Private::__anonbe6963dc0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 113 · function

```
UE::nDisplay::Core::GUILayer::Private::__anonbe6963dc0202(IConsoleVariable* InCvar)
```

Лямбда AST · строки 113–134

```
112 Захват лямбды — []
114 Если (InCvar)
117   Объявляет — const FString NewResolutionTextValue = InCvar->GetString();
119   Объявляет — const FIntPoint NewResolution = GetGuilLayerTextureSizeFromCvar(NewResolutionTextValue);
122   Если (NewResolution != FIntPoint::ZeroValue)
124     Записывает в CurrentResolution значение NewResolution
125     Записывает в CurrentResolutionTextValue значение NewResolutionTextValue
126     Завершает вызов без значения
129   Иначе
131     Вызывает InCvar->Set(*CurrentResolutionTextValue, ECVF_SetByConsole)
```

<a id="sym-800373"></a>

## FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 140 · function

```
FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController()
```

AST · строки 140–154

```
141 Инициализирует — : bEnabled(GDisplayCluster ? GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster : false)
143 Если (bEnabled)
146   Записывает в OutputMode значение ExtractOutputModeFromCvar()
149   Вызывает AsyncTask(ENamedThreads::GameThread, [this]() { FSlateApplication::Get().OnPreTick().AddRaw(this, &FDisplayClusterGuiLayerController::HandleSlatePreTick); })
```

<a id="sym-800374"></a>

## FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController::__anonbe6963dc0302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 150 · function

```
FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController::__anonbe6963dc0302()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this]
151 Вызывает FSlateApplication::Get().OnPreTick().AddRaw(this, &FDisplayClusterGuiLayerController::HandleSlatePreTick)
```

<a id="sym-800375"></a>

## FDisplayClusterGuiLayerController::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 156 · function

```
FDisplayClusterGuiLayerController & FDisplayClusterGuiLayerController::Get()
```

Границы Ctags · строки 156–160

```
158 Объявляет — static FDisplayClusterGuiLayerController Instance;
159 Возвращает Instance
```

<a id="sym-800376"></a>

## FDisplayClusterGuiLayerController::GetOutputModeFromInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 162 · function

```
IDisplayClusterGUILayerController::EGuiOutputMode FDisplayClusterGuiLayerController::GetOutputModeFromInt(int32 InOutputMode)
```

AST · строки 162–173

```
164 Выбор ветви — switch (InOutputMode)
166   Ветка 0
166     Возвращает EGuiOutputMode::Disabled
167   Ветка 1
167     Возвращает EGuiOutputMode::Hidden
168   Ветка 2
168     Возвращает EGuiOutputMode::Whole
169   Ветка 3
169     Возвращает EGuiOutputMode::Propagated
171   Ветка default
171     Возвращает EGuiOutputMode::Disabled
```

<a id="sym-800377"></a>

## FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController::GetOutputMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 175 · function

```
IDisplayClusterGUILayerController::EGuiOutputMode FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController::GetOutputMode() const
```

Границы Ctags · строки 175–178

```
177 Возвращает IsInRenderingThread() ? OutputModeRT : OutputMode
```

<a id="sym-800378"></a>

## FDisplayClusterGuiLayerController::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 180 · function

```
bool FDisplayClusterGuiLayerController::IsEnabled() const
```

AST · строки 180–183

```
182 Возвращает bEnabled && GetOutputMode() != EGuiOutputMode::Disabled
```

<a id="sym-800379"></a>

## FDisplayClusterGuiLayerController::GetGuiLayerTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 185 · function

```
FIntPoint FDisplayClusterGuiLayerController::GetGuiLayerTextureSize() const
```

AST · строки 185–210

```
188 Если (!IsEnabled())
190   Возвращает FIntPoint::ZeroValue
194 Если (IsInGameThread())
196   Возвращает TextureResolution
199 Иначе
199   Если (IsInRenderingThread())
201     Возвращает TextureResolutionRT
204   Иначе
206     Вызывает checkf(false, TEXT("Not supposed to be called from AnyThread"))
209 Возвращает FIntPoint::ZeroValue
```

<a id="sym-800380"></a>

## FDisplayClusterGuiLayerController::ProcessFinalTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 212 · function

```
FRDGTextureRef FDisplayClusterGuiLayerController::ProcessFinalTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef FinalTexture)
```

AST · строки 212–258

```
214 Вызывает checkSlow(IsInRenderingThread())
215 Вызывает checkSlow(FinalTexture)
218 Если (!IsEnabled())
220   Возвращает FinalTexture
224 Если (!TextureViewport.IsValid())
226   Возвращает FinalTexture
230 Объявляет — FRDGTextureRef Output = RegisterExternalTexture(GraphBuilder, TextureViewport.GetReference(), TEXT("nD.TextureViewport"));
231 Если (!Output)
233   Возвращает FinalTexture
237 Если (OutputModeRT == EGuiOutputMode::Whole)
240   Объявляет — FRDGTextureRef GUITexture = FinalTexture;
241   Объявляет — FRDGTextureRef TempTexture = CreateTextureFrom_RenderThread(GraphBuilder, Output, TEXT("nD.TextureTemp"), Output->Desc.Extent);
244   Вызывает AddCopyTexturePass(GraphBuilder, Output, TempTexture, FRHICopyTextureInfo{})
247   Вызывает IDisplayClusterShaders::Get().AddDrawOverlayPass(GraphBuilder, FDisplayClusterShaderParameters_Overlay { .BaseTexture = TempTexture, // Scene color (temp copy) .OverlayTexture = GUITexture, // GUI layer .OutputTexture = Output, // Scene color (original viewport) })
257 Возвращает Output
```

<a id="sym-800381"></a>

## FDisplayClusterGuiLayerController::ProcessPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 260 · function

```
void FDisplayClusterGuiLayerController::ProcessPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamiliy,const IDisplayClusterViewportProxy * ViewportProxy)
```

AST · строки 260–355

```
262 Вызывает checkSlow(IsInRenderingThread())
263 Вызывает checkSlow(ViewportProxy)
266 Если (!IsEnabled())
268   Завершает вызов без значения
272 Если (OutputModeRT != EGuiOutputMode::Propagated)
274   Завершает вызов без значения
278 Если (!ViewportProxy || !TextureGUI.IsValid())
280   Завершает вызов без значения
283 Объявляет — TArray<FRHITexture*> Textures;
284 Объявляет — TArray<FIntRect> Regions;
287 Если (ViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, Textures, Regions))
289   Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
291     Объявляет — FRDGTextureRef TexOverlayRotated = nullptr;
294     Объявляет — bool bFrustumRotated = false;
295     Если (const TSharedPtr<IDisplayClusterProjectionPolicy> ProjectionPolicy = ViewportProxy->GetProjectionPolicy_RenderThread())
297       Записывает в bFrustumRotated значение ProjectionPolicy->IsFrustumRotatedToFitContextSize_RenderThread(ViewportProxy, 0)
303     Если (bFrustumRotated)
306       Если (!TextureRotatedGUI.IsValid())
309         Объявляет — FDisplayClusterShaderParameters_TransformTexture RequestParams;
310         Записывает в RequestParams.InputTexture значение RegisterExternalTexture(GraphBuilder, TextureGUI, TEXT("nD.TextureGUI"))
311         Записывает в RequestParams.TranformationType значение FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_90
314         Вызывает IDisplayClusterShaders::Get().AddTransformTexturePass(GraphBuilder, RequestParams)
317         Если (RequestParams.OutputTexture)
319           Записывает в TexOverlayRotated значение RequestParams.OutputTexture
322       Иначе
324         Записывает в TexOverlayRotated значение GraphBuilder.RegisterExternalTexture(TextureRotatedGUI)
328     Объявляет — const FIntPoint DCViewportSize = Regions[0].Size();
331     Объявляет — FRDGTextureRef TexBase = CreateTextureFrom_RenderThread(GraphBuilder, Textures[0], TEXT("nD.TexBase"));
332     Объявляет — FRDGTextureRef TexOutput = RegisterExternalTexture(GraphBuilder, Textures[0], *Textures[0]->GetName().ToString());
333     Объявляет — FRDGTextureRef TexOverlay = (TexOverlayRotated) ? TexOverlayRotated // rotated GUI texture : RegisterExternalTexture(GraphBuilder, TextureGUI, TEXT("nD.TextureGUI"));
338     Вызывает AddCopyTexturePass(GraphBuilder, TexOutput, TexBase, FRHICopyTextureInfo{})
340     Объявляет — FDisplayClusterShaderParameters_Overlay Parameters;
341     Записывает в Parameters.OverlayTexture значение TexOverlay
342     Записывает в Parameters.BaseTexture значение TexBase
343     Записывает в Parameters.OutputTexture значение TexOutput
346     Вызывает IDisplayClusterShaders::Get().AddDrawOverlayPass(GraphBuilder, Parameters)
349     Если (TexOverlayRotated)
351       Вызывает GraphBuilder.QueueTextureExtraction(TexOverlayRotated, &TextureRotatedGUI)
```

<a id="sym-800382"></a>

## FDisplayClusterGuiLayerController::ExtractOutputModeFromCvar

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 357 · function

```
IDisplayClusterGUILayerController::EGuiOutputMode FDisplayClusterGuiLayerController::ExtractOutputModeFromCvar() const
```

AST · строки 357–364

```
360 Объявляет — const int32 Value = UE::nDisplay::Core::GUILayer::Private::CVarPropagateGui.GetValueOnGameThread();
363 Возвращает GetOutputModeFromInt(Value)
```

<a id="sym-800383"></a>

## FDisplayClusterGuiLayerController::HandleSlatePreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 366 · function

```
void FDisplayClusterGuiLayerController::HandleSlatePreTick(float InDeltaTime)
```

AST · строки 366–424

```
368 Вызывает checkSlow(IsInGameThread())
373 Если (!bEnabled)
375   Завершает вызов без значения
379 Записывает в OutputMode значение ExtractOutputModeFromCvar()
380 Записывает в TextureResolution значение ComputeGuiTextureSize()
382 Вызывает ENQUEUE_RENDER_COMMAND(FlushCanvasRT)( [this, NewOutputMode = OutputMode, NewResolution = TextureResolution](FRHICommandListImmediate& RHICmdList) { // Update render thread data OutputModeRT = NewOutputMode; TextureResolutionRT = NewResolution; // Reset rotated GUI texture, a new one will be drawn on this frame TextureRotatedGUI.SafeRelease(); // If disabled in runtime, release resources and leave if (OutputModeRT == EGuiOutputMode::Disabled) { TextureGUI.SafeRelease(); return; } // Get current game viewport's render target
			FTextureRHIRef ViewportRTT = GetViewportRTT_RenderThread();
			if (!ViewportRTT.IsValid())
			{
				return;
			}

			// Create a buffer duplicate, but float16
			UpdateTempTexture_RenderThread(RHICmdList, TextureGUI, ViewportRTT, TEXT("nD.TextureGUI"), PF_FloatRGBA);
			if (!TextureGUI.IsValid())
			{
				return;
			}

			// Store the original viewport's buffer, and substitute is with our own buffer TextureViewport = ViewportRTT; SetViewportRTT_RenderThread(TextureGUI); // Clear out texture to transparent to let Slate renderer produce a clear GUI layer FRDGBuilder GraphBuilder(RHICmdList); FRDGTextureRef TexViewportGUILayerRDG = RegisterExternalTexture(GraphBuilder, TextureGUI.GetReference(), TEXT("nD.TextureGUI")); AddClearRenderTargetPass(GraphBuilder, TexViewportGUILayerRDG, FLinearColor::Transparent); GraphBuilder.Execute(); })
```

<a id="sym-800384"></a>

## FDisplayClusterGuiLayerController::HandleSlatePreTick::__anonbe6963dc0402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 384 · function

```
FDisplayClusterGuiLayerController::HandleSlatePreTick::__anonbe6963dc0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 384–423

```
383 Захват лямбды — [this, NewOutputMode = OutputMode, NewResolution = TextureResolution]
386 Записывает в OutputModeRT значение NewOutputMode
387 Записывает в TextureResolutionRT значение NewResolution
390 Вызывает TextureRotatedGUI.SafeRelease()
393 Если (OutputModeRT == EGuiOutputMode::Disabled)
395   Вызывает TextureGUI.SafeRelease()
396   Завершает вызов без значения
400 Объявляет — FTextureRHIRef ViewportRTT = GetViewportRTT_RenderThread();
401 Если (!ViewportRTT.IsValid())
403   Завершает вызов без значения
407 Вызывает UpdateTempTexture_RenderThread(RHICmdList, TextureGUI, ViewportRTT, TEXT("nD.TextureGUI"), PF_FloatRGBA)
408 Если (!TextureGUI.IsValid())
410   Завершает вызов без значения
414 Записывает в TextureViewport значение ViewportRTT
415 Вызывает SetViewportRTT_RenderThread(TextureGUI)
418 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
419 Объявляет — FRDGTextureRef TexViewportGUILayerRDG = RegisterExternalTexture(GraphBuilder, TextureGUI.GetReference(), TEXT("nD.TextureGUI"));
420 Вызывает AddClearRenderTargetPass(GraphBuilder, TexViewportGUILayerRDG, FLinearColor::Transparent)
422 Вызывает GraphBuilder.Execute()
```

<a id="sym-800385"></a>

## FDisplayClusterGuiLayerController::ComputeGuiTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 426 · function

```
FIntPoint FDisplayClusterGuiLayerController::ComputeGuiTextureSize() const
```

AST · строки 426–445

```
428 Вызывает checkSlow(IsInGameThread())
431 Объявляет — FIntPoint GameViewportSize = FIntPoint::ZeroValue;
432 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
434   Записывает в GameViewportSize значение GEngine->GameViewport->Viewport->GetSize()
438 Объявляет — const FIntPoint GuiTextureSize = { FMath::Max(GameViewportSize.X, UE::nDisplay::Core::GUILayer::Private::CurrentResolution.X), FMath::Max(GameViewportSize.Y, UE::nDisplay::Core::GUILayer::Private::CurrentResolution.Y) };
444 Возвращает GuiTextureSize
```

<a id="sym-800386"></a>

## FDisplayClusterGuiLayerController::GetViewportRTT_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 447 · function

```
FTextureRHIRef FDisplayClusterGuiLayerController::GetViewportRTT_RenderThread()
```

AST · строки 447–457

```
449 Вызывает checkSlow(IsInRenderingThread())
451 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
453   Возвращает GEngine->GameViewport->Viewport->GetRenderTargetTexture()
456 Возвращает nullptr
```

<a id="sym-800387"></a>

## FDisplayClusterGuiLayerController::SetViewportRTT_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 459 · function

```
void FDisplayClusterGuiLayerController::SetViewportRTT_RenderThread(FTextureRHIRef & NewRTT)
```

AST · строки 459–471

```
461 Вызывает checkSlow(IsInRenderingThread())
462 Вызывает checkSlow(NewRTT.IsValid())
464 Если (NewRTT.IsValid())
466   Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
468     Вызывает static_cast<FSceneViewport*>(GEngine->GameViewport->Viewport)->SetRenderTargetTextureRenderThread(NewRTT)
```

<a id="sym-800388"></a>

## FDisplayClusterGuiLayerController::UpdateTempTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 473 · function

```
void FDisplayClusterGuiLayerController::UpdateTempTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & StorageTexture,FTextureRHIRef & FromTexture,const TCHAR * Name,EPixelFormat PixelFormat)
```

AST · строки 473–504

```
482 Если (!FromTexture.IsValid())
484   Завершает вызов без значения
488 Если (TextureResolution.GetMin() < 1)
490   Завершает вызов без значения
494 Если (!StorageTexture.IsValid())
496   Записывает в StorageTexture значение CreateTextureFrom_RenderThread(RHICmdList, Name, PixelFormat, TextureResolution)
500 Если (StorageTexture->GetDesc().Extent != TextureResolution)
502   Записывает в StorageTexture значение CreateTextureFrom_RenderThread(RHICmdList, Name, PixelFormat, TextureResolution)
```

<a id="sym-800389"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 506 · function

```
FTextureRHIRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRHICommandListImmediate & RHICmdList,const TCHAR * Name,EPixelFormat PixelFormat,const FIntPoint & InSize)
```

AST · строки 506–517

```
509 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(Name, InSize.X, InSize.Y, PixelFormat) .SetClearValue(FClearValueBinding::Transparent) .SetNumMips(1) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable);
516 Возвращает RHICmdList.CreateTexture(Desc)
```

<a id="sym-800390"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 519 · function

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FIntPoint & Size,EPixelFormat PixelFormat,ETextureCreateFlags CreateFlags=TexCreate_ShaderResource|TexCreate_RenderTargetable,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent)
```

AST · строки 519–529

```
527 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(Size, PixelFormat, ClearValueBinding, CreateFlags);
528 Возвращает GraphBuilder.CreateTexture(Desc, Name)
```

<a id="sym-800391"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 531 · function

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef & FromTexture,const TCHAR * Name,const FIntPoint & Size)
```

AST · строки 531–540

```
533 Если (!FromTexture)
535   Возвращает nullptr
538 Объявляет — const FIntPoint NewSize = (Size == FIntPoint::ZeroValue ? FromTexture->Desc.Extent : Size);
539 Возвращает CreateTextureFrom_RenderThread(GraphBuilder, Name, NewSize, FromTexture->Desc.Format)
```

<a id="sym-800392"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.cpp, строка 542 · function

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * FromTexture,const TCHAR * Name,const FIntPoint & Size)
```

AST · строки 542–551

```
544 Если (!FromTexture)
546   Возвращает nullptr
549 Объявляет — const FIntPoint NewSize = (Size == FIntPoint::ZeroValue ? FromTexture->GetDesc().Extent : Size);
550 Возвращает CreateTextureFrom_RenderThread(GraphBuilder, Name, NewSize, FromTexture->GetFormat())
```

<a id="sym-800393"></a>

## FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 31 · prototype

```
FDisplayClusterGuiLayerController::FDisplayClusterGuiLayerController()
```

[Разбор связанной реализации](symbols-0801.md#sym-800373)

<a id="sym-800394"></a>

## FDisplayClusterGuiLayerController::~FDisplayClusterGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 32 · prototype

```
FDisplayClusterGuiLayerController::~FDisplayClusterGuiLayerController()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800395"></a>

## FDisplayClusterGuiLayerController::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 37 · prototype

```
FDisplayClusterGuiLayerController & FDisplayClusterGuiLayerController::Get()
```

[Разбор связанной реализации](symbols-0801.md#sym-800375)

Комментарий исходника

```
Singleton access
```

<a id="sym-800396"></a>

## FDisplayClusterGuiLayerController::GetOutputModeFromInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 40 · prototype

```
IDisplayClusterGUILayerController::EGuiOutputMode FDisplayClusterGuiLayerController::GetOutputModeFromInt(int32 InOutputMode)
```

[Разбор связанной реализации](symbols-0801.md#sym-800376)

Комментарий исходника

```
Converts output mode index to the enum value
```

<a id="sym-800397"></a>

## FDisplayClusterGuiLayerController::GetOutputMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 47 · prototype

```
EGuiOutputMode FDisplayClusterGuiLayerController::GetOutputMode() const
```

Комментарий исходника

```
Return current operation mode
```

<a id="sym-800398"></a>

## FDisplayClusterGuiLayerController::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 50 · prototype

```
bool FDisplayClusterGuiLayerController::IsEnabled() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800378)

Комментарий исходника

```
Returns true if GUI controller is currently enabled
```

<a id="sym-800399"></a>

## FDisplayClusterGuiLayerController::GetGuiLayerTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 53 · prototype

```
FIntPoint FDisplayClusterGuiLayerController::GetGuiLayerTextureSize() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800379)

Комментарий исходника

```
Returns current GUI layer texture size or {0, 0} if disabled
```

<a id="sym-800400"></a>

## FDisplayClusterGuiLayerController::GetGuiLayerTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 56 · function

```
FTextureRHIRef FDisplayClusterGuiLayerController::GetGuiLayerTexture_RenderThread()
```

AST · строки 56–59

```
58 Возвращает TextureGUI
```

<a id="sym-800401"></a>

## FDisplayClusterGuiLayerController::ProcessFinalTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 71 · prototype

```
FRDGTextureRef FDisplayClusterGuiLayerController::ProcessFinalTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef FinalTexture)
```

[Разбор связанной реализации](symbols-0801.md#sym-800380)

Комментарий исходника

```
Called before copying the final output to the backbuffer. It's used to substitute the current
viewport's buffer to its original one stored on SlatePreTick (refer corresponding method).

@param FinalTexture - The final Slate outcome that is passed for copying to the backbuffer
```

<a id="sym-800402"></a>

## FDisplayClusterGuiLayerController::ProcessPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 80 · prototype

```
void FDisplayClusterGuiLayerController::ProcessPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamiliy,const IDisplayClusterViewportProxy * ViewportProxy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800381)

Комментарий исходника

```
Called for each nDisplay view family once rendering is finished. Responsible for drawing
the GUI layer on top of every nDisplay viewport.

@param ViewFamily - View family that was just rendered
@param ViewProxy  - nDisplay viewport (render thread obj)
```

<a id="sym-800403"></a>

## FDisplayClusterGuiLayerController::ExtractOutputModeFromCvar

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 85 · prototype

```
EGuiOutputMode FDisplayClusterGuiLayerController::ExtractOutputModeFromCvar() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800382)

Комментарий исходника

```
Extracts operation mode from the cvar
```

<a id="sym-800404"></a>

## FDisplayClusterGuiLayerController::HandleSlatePreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 91 · prototype

```
void FDisplayClusterGuiLayerController::HandleSlatePreTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0801.md#sym-800383)

Комментарий исходника

```
Slate pre-Tick callback, used to substitute original game viewport buffer with our custom texture
to store whole Slate rendering output separately, and with high-precision alpha.
```

<a id="sym-800405"></a>

## FDisplayClusterGuiLayerController::ComputeGuiTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 94 · prototype

```
FIntPoint FDisplayClusterGuiLayerController::ComputeGuiTextureSize() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800385)

Комментарий исходника

```
Computes the size of the UI layer texture
```

<a id="sym-800406"></a>

## FDisplayClusterGuiLayerController::GetViewportRTT_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 99 · prototype

```
FTextureRHIRef FDisplayClusterGuiLayerController::GetViewportRTT_RenderThread()
```

[Разбор связанной реализации](symbols-0801.md#sym-800386)

Комментарий исходника

```
Returns current game viewport buffer
```

<a id="sym-800407"></a>

## FDisplayClusterGuiLayerController::SetViewportRTT_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 102 · prototype

```
void FDisplayClusterGuiLayerController::SetViewportRTT_RenderThread(FTextureRHIRef & NewRTT)
```

[Разбор связанной реализации](symbols-0801.md#sym-800387)

Комментарий исходника

```
Sets up new game viewport bufer (stays there until end of the frame)
```

<a id="sym-800408"></a>

## FDisplayClusterGuiLayerController::UpdateTempTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 113 · prototype

```
void FDisplayClusterGuiLayerController::UpdateTempTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & StorageTexture,FTextureRHIRef & FromTexture,const TCHAR * Name,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0801.md#sym-800388)

Комментарий исходника

```
Creates or re-creates a texture duplicate from a referenced texture. Allows to override some texture parameters.
If some parameters of the referenced texture are different, a new internal texture will be created.

@param StorageTexture - An internal "duplicate" of the referenced texture
@param FromTexture    - The referenced texture
@param Name           - Name of the new texture
@param PixelFormat    - Pixel format of the new texture
```

<a id="sym-800409"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 116 · prototype

```
FTextureRHIRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRHICommandListImmediate & RHICmdList,const TCHAR * Name,EPixelFormat PixelFormat,const FIntPoint & InSize)
```

[Разбор связанной реализации](symbols-0801.md#sym-800389)

Комментарий исходника

```
Auxiliary function to create an RHI texture.
```

<a id="sym-800410"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 119 · prototype

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,const TCHAR * Name,const FIntPoint & Size,EPixelFormat PixelFormat,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding)
```

[Разбор связанной реализации](symbols-0801.md#sym-800390)

Комментарий исходника

```
Auxiliary function to create an RDG texture.
```

<a id="sym-800411"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 122 · prototype

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef & FromTexture,const TCHAR * Name,const FIntPoint & Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0801.md#sym-800391)

Комментарий исходника

```
Auxiliary function to create an RDG texture from an RDG texture template, overriding some of the reference parameters.
```

<a id="sym-800412"></a>

## FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/GUILayer/DisplayClusterGuiLayerController.h, строка 125 · prototype

```
FRDGTextureRef FDisplayClusterGuiLayerController::CreateTextureFrom_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * FromTexture,const TCHAR * Name,const FIntPoint & Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0801.md#sym-800392)

Комментарий исходника

```
Auxiliary function to create an RDG texture from an RHI texture template, overriding some of the reference parameters.
```

<a id="sym-800413"></a>

## IPDisplayClusterRenderManager::~IPDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/IPDisplayClusterRenderManager.h, строка 17 · prototype

```
IPDisplayClusterRenderManager::~IPDisplayClusterRenderManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800414"></a>

## FDisplayClusterVBlankMonitor::FDisplayClusterVBlankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 12 · function

```
FDisplayClusterVBlankMonitor::FDisplayClusterVBlankMonitor()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-800415"></a>

## FDisplayClusterVBlankMonitor::~FDisplayClusterVBlankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 16 · function

```
FDisplayClusterVBlankMonitor::~FDisplayClusterVBlankMonitor()
```

Передаёт управление StopMonitoring без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает StopMonitoring()
```

<a id="sym-800416"></a>

## FDisplayClusterVBlankMonitor::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 22 · function

```
uint32 FDisplayClusterVBlankMonitor::Run()
```

AST · строки 22–87

```
24 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "V-blank monitoring thread has started")
26 Цикл с условием — while (!bThreadExitRequested)
29   Объявляет — IDisplayClusterRenderSyncHelper& SyncHelper = FDisplayClusterRenderSyncHelper::Get();
32   Если (SyncHelper.IsWaitForVBlankSupported())
35     Если (!SyncHelper.WaitForVBlank(nullptr))
38       Вызывает FPlatformProcess::SleepNoStats(1e-3f)
39       Переходит к следующей итерации — continue;
43     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
45     Вызывает TRACE_BOOKMARK(TEXT("VBLANK %llu"), VBlankCounter)
48     Объявляет — FScopeLock Lock(&DataCS);
50     Операция — ++VBlankCounter
52     Если (!bTimedataAvailable)
55       Если (FMath::IsNearlyZero(LastVblankTime))
57         Записывает в LastVblankTime значение CurrentTime
60       Иначе
62         Записывает в VblankPeriod значение CurrentTime - LastVblankTime
63         Записывает в LastVblankTime значение CurrentTime
64         Записывает в bTimedataAvailable значение true
67     Иначе
70       Записывает в VblankPeriod значение (VblankPeriod + (CurrentTime - LastVblankTime)) / 2
71       Записывает в LastVblankTime значение CurrentTime
73       Вызывает UE_LOGF(LogDisplayClusterRenderSync, VeryVerbose, "V-blank monitoring: vblank=%lf, period=%lf", LastVblankTime, VblankPeriod)
77   Иначе
80     Выходит из ближайшего цикла или switch — break;
84 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "V-blank monitoring thread has finished")
86 Возвращает 0
```

<a id="sym-800417"></a>

## FDisplayClusterVBlankMonitor::StartMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 89 · function

```
bool FDisplayClusterVBlankMonitor::StartMonitoring()
```

AST · строки 89–110

```
91 Объявляет — FScopeLock Lock(&ControlCS);
94 Если (bIsRunning)
96   Возвращает false
100 Вызывает ResetData()
103 Записывает в bIsRunning значение true
104 Записывает в bThreadExitRequested значение false
107 Вызывает WorkingThread.Reset(FRunnableThread::Create(this, TEXT("VBLANK_Monitoring_thread"), 32 * 1024, TPri_AboveNormal))
109 Возвращает true
```

<a id="sym-800418"></a>

## FDisplayClusterVBlankMonitor::StopMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 112 · function

```
bool FDisplayClusterVBlankMonitor::StopMonitoring()
```

AST · строки 112–137

```
114 Объявляет — FScopeLock Lock(&ControlCS);
117 Если (!bIsRunning)
119   Возвращает false
123 Записывает в bThreadExitRequested значение true
124 Записывает в bIsRunning значение false
127 Если (WorkingThread)
129   Вызывает WorkingThread->WaitForCompletion()
130   Вызывает WorkingThread.Reset()
134 Вызывает ResetData()
136 Возвращает true
```

<a id="sym-800419"></a>

## FDisplayClusterVBlankMonitor::IsMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 139 · function

```
bool FDisplayClusterVBlankMonitor::IsMonitoring()
```

AST · строки 139–143

```
141 Объявляет — FScopeLock Lock(&ControlCS);
142 Возвращает bIsRunning
```

<a id="sym-800420"></a>

## FDisplayClusterVBlankMonitor::IsVblankTimeDataAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 145 · function

```
bool FDisplayClusterVBlankMonitor::IsVblankTimeDataAvailable()
```

AST · строки 145–149

```
147 Объявляет — FScopeLock Lock(&DataCS);
148 Возвращает bTimedataAvailable
```

<a id="sym-800421"></a>

## FDisplayClusterVBlankMonitor::GetLastVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 151 · function

```
double FDisplayClusterVBlankMonitor::GetLastVblankTime()
```

AST · строки 151–155

```
153 Объявляет — FScopeLock Lock(&DataCS);
154 Возвращает LastVblankTime
```

<a id="sym-800422"></a>

## FDisplayClusterVBlankMonitor::GetNextVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 157 · function

```
double FDisplayClusterVBlankMonitor::GetNextVblankTime()
```

AST · строки 157–161

```
159 Объявляет — FScopeLock Lock(&DataCS);
160 Возвращает LastVblankTime + VblankPeriod
```

<a id="sym-800423"></a>

## FDisplayClusterVBlankMonitor::ResetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.cpp, строка 163 · function

```
void FDisplayClusterVBlankMonitor::ResetData()
```

AST · строки 163–171

```
165 Объявляет — FScopeLock Lock(&DataCS);
167 Записывает в VBlankCounter значение 0
168 Записывает в bTimedataAvailable значение false
169 Записывает в LastVblankTime значение 0
170 Записывает в VblankPeriod значение 0
```

<a id="sym-800424"></a>

## FDisplayClusterVBlankMonitor::FDisplayClusterVBlankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 19 · prototype

```
FDisplayClusterVBlankMonitor::FDisplayClusterVBlankMonitor()
```

[Разбор связанной реализации](symbols-0801.md#sym-800414)

<a id="sym-800425"></a>

## FDisplayClusterVBlankMonitor::~FDisplayClusterVBlankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 20 · prototype

```
FDisplayClusterVBlankMonitor::~FDisplayClusterVBlankMonitor()
```

[Разбор связанной реализации](symbols-0801.md#sym-800415)

<a id="sym-800426"></a>

## FDisplayClusterVBlankMonitor::StartMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 24 · prototype

```
bool FDisplayClusterVBlankMonitor::StartMonitoring()
```

[Разбор связанной реализации](symbols-0801.md#sym-800417)

Комментарий исходника

```
~ Begin IDisplayClusterVblankMonitor interface
```

<a id="sym-800427"></a>

## FDisplayClusterVBlankMonitor::StopMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 25 · prototype

```
bool FDisplayClusterVBlankMonitor::StopMonitoring()
```

[Разбор связанной реализации](symbols-0801.md#sym-800418)

<a id="sym-800428"></a>

## FDisplayClusterVBlankMonitor::IsMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 26 · prototype

```
bool FDisplayClusterVBlankMonitor::IsMonitoring()
```

[Разбор связанной реализации](symbols-0801.md#sym-800419)

<a id="sym-800429"></a>

## FDisplayClusterVBlankMonitor::IsVblankTimeDataAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 27 · prototype

```
bool FDisplayClusterVBlankMonitor::IsVblankTimeDataAvailable()
```

[Разбор связанной реализации](symbols-0801.md#sym-800420)

<a id="sym-800430"></a>

## FDisplayClusterVBlankMonitor::GetLastVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 28 · prototype

```
double FDisplayClusterVBlankMonitor::GetLastVblankTime()
```

[Разбор связанной реализации](symbols-0801.md#sym-800421)

<a id="sym-800431"></a>

## FDisplayClusterVBlankMonitor::GetNextVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 29 · prototype

```
double FDisplayClusterVBlankMonitor::GetNextVblankTime()
```

[Разбор связанной реализации](symbols-0801.md#sym-800422)

<a id="sym-800432"></a>

## FDisplayClusterVBlankMonitor::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 34 · prototype

```
uint32 FDisplayClusterVBlankMonitor::Run()
```

[Разбор связанной реализации](symbols-0801.md#sym-800416)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-800433"></a>

## FDisplayClusterVBlankMonitor::ResetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Monitoring/DisplayClusterVblankMonitor.h, строка 39 · prototype

```
void FDisplayClusterVBlankMonitor::ResetData()
```

[Разбор связанной реализации](symbols-0801.md#sym-800423)

Комментарий исходника

```
Resets internal data
```

<a id="sym-800434"></a>

## FDisplayClusterPresentationBase::FDisplayClusterPresentationBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 23 · function

```
FDisplayClusterPresentationBase::FDisplayClusterPresentationBase(FViewport * const InViewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & InSyncPolicy)
```

AST · строки 23–28

```
24 Инициализирует — : FRHICustomPresent() , Viewport(InViewport) , SyncPolicy(InSyncPolicy)
27 Пустое тело функции.
```

<a id="sym-800435"></a>

## FDisplayClusterPresentationBase::~FDisplayClusterPresentationBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 30 · function

```
FDisplayClusterPresentationBase::~FDisplayClusterPresentationBase()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-800436"></a>

## FDisplayClusterPresentationBase::GetSwapInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 34 · function

```
uint32 FDisplayClusterPresentationBase::GetSwapInt() const
```

AST · строки 34–38

```
36 Объявляет — const uint32 SyncInterval = static_cast<uint32>(CVarVSyncInterval.GetValueOnAnyThread());
37 Возвращает (SyncInterval)
```

<a id="sym-800437"></a>

## FDisplayClusterPresentationBase::OnBackBufferResize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 40 · function

```
void FDisplayClusterPresentationBase::OnBackBufferResize()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-800438"></a>

## FDisplayClusterPresentationBase::Present

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 44 · function

```
bool FDisplayClusterPresentationBase::Present(FRHIViewport * ViewportRHI,IRHICommandContext & RHICmdContext,int32 & InOutSyncInterval)
```

AST с фрагментами · строки 44–65

```
46 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PresentationBase)
46 Операция — ;
48 Объявляет — bool bNeedPresent = true;
51 Если (SyncPolicy.IsValid())
54   Записывает в InOutSyncInterval значение GetSwapInt()
56   Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterPresentationPreSynchronization_RHIThread().Broadcast(ViewportRHI)
59   Записывает в bNeedPresent значение SyncPolicy->SynchronizeClusterRendering(ViewportRHI, InOutSyncInterval)
61   Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterPresentationPostSynchronization_RHIThread().Broadcast(ViewportRHI)
64 Возвращает bNeedPresent
```

<a id="sym-800439"></a>

## FDisplayClusterPresentationBase::PresentOnSubmissionThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 67 · function

```
bool FDisplayClusterPresentationBase::PresentOnSubmissionThread(int32 & InOutSyncInterval)
```

AST · строки 67–71

```
69 Вызывает checkNoEntry()
70 Возвращает true
```

<a id="sym-800440"></a>

## FDisplayClusterPresentationBase::PostPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.cpp, строка 73 · function

```
void FDisplayClusterPresentationBase::PostPresent()
```

AST · строки 73–77

```
76 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFramePresented_RHIThread().Broadcast(true)
```

<a id="sym-800441"></a>

## FDisplayClusterPresentationBase::FDisplayClusterPresentationBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 19 · prototype

```
FDisplayClusterPresentationBase::FDisplayClusterPresentationBase(FViewport * const InViewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & InSyncPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800434)

<a id="sym-800442"></a>

## FDisplayClusterPresentationBase::~FDisplayClusterPresentationBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 20 · prototype

```
FDisplayClusterPresentationBase::~FDisplayClusterPresentationBase()
```

[Разбор связанной реализации](symbols-0801.md#sym-800435)

<a id="sym-800443"></a>

## FDisplayClusterPresentationBase::GetSwapInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 24 · prototype

```
uint32 FDisplayClusterPresentationBase::GetSwapInt() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800436)

Комментарий исходника

```
Returns internal swap interval
```

<a id="sym-800444"></a>

## FDisplayClusterPresentationBase::NeedsNativePresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 30 · function

```
bool FDisplayClusterPresentationBase::NeedsNativePresent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-800445"></a>

## FDisplayClusterPresentationBase::NeedsAdvanceBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 35 · function

```
bool FDisplayClusterPresentationBase::NeedsAdvanceBackbuffer()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-800446"></a>

## FDisplayClusterPresentationBase::Present

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 40 · prototype

```
bool FDisplayClusterPresentationBase::Present(FRHIViewport * RHIViewport,IRHICommandContext & RHICmdContext,int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0801.md#sym-800438)

<a id="sym-800447"></a>

## FDisplayClusterPresentationBase::PresentOnSubmissionThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 41 · prototype

```
bool FDisplayClusterPresentationBase::PresentOnSubmissionThread(int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0801.md#sym-800439)

<a id="sym-800448"></a>

## FDisplayClusterPresentationBase::PostPresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 42 · prototype

```
void FDisplayClusterPresentationBase::PostPresent()
```

[Разбор связанной реализации](symbols-0801.md#sym-800440)

<a id="sym-800449"></a>

## FDisplayClusterPresentationBase::OnBackBufferResize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 43 · prototype

```
void FDisplayClusterPresentationBase::OnBackBufferResize()
```

[Разбор связанной реализации](symbols-0801.md#sym-800437)

<a id="sym-800450"></a>

## FDisplayClusterPresentationBase::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 46 · function

```
FViewport * const FDisplayClusterPresentationBase::GetViewport() const
```

AST · строки 46–49

```
48 Возвращает Viewport
```

<a id="sym-800451"></a>

## FDisplayClusterPresentationBase::GetSyncPolicyObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationBase.h, строка 51 · function

```
const TSharedPtr<IDisplayClusterRenderSyncPolicy> & FDisplayClusterPresentationBase::GetSyncPolicyObject() const
```

Границы Ctags · строки 51–54

```
53 Возвращает SyncPolicy
```

<a id="sym-800452"></a>

## FDisplayClusterPresentationNative::FDisplayClusterPresentationNative

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationNative.h, строка 14 · function

```
FDisplayClusterPresentationNative::FDisplayClusterPresentationNative(FViewport * const Viewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & SyncPolicy)
```

AST · строки 14–16

```
15 Инициализирует — : FDisplayClusterPresentationBase(Viewport, SyncPolicy)
16 Пустое тело функции.
```

<a id="sym-800453"></a>

## FDisplayClusterPresentationNative::~FDisplayClusterPresentationNative

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationNative.h, строка 18 · prototype

```
FDisplayClusterPresentationNative::~FDisplayClusterPresentationNative()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800454"></a>

## FDisplayClusterPresentationVulkan::FDisplayClusterPresentationVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationVulkan.h, строка 14 · function

```
FDisplayClusterPresentationVulkan::FDisplayClusterPresentationVulkan(FViewport * const InViewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & InSyncPolicy)
```

AST · строки 14–16

```
15 Инициализирует — : FDisplayClusterPresentationBase(InViewport, InSyncPolicy)
16 Пустое тело функции.
```

<a id="sym-800455"></a>

## FDisplayClusterPresentationVulkan::~FDisplayClusterPresentationVulkan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/DisplayClusterPresentationVulkan.h, строка 18 · prototype

```
FDisplayClusterPresentationVulkan::~FDisplayClusterPresentationVulkan()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800456"></a>

## FDisplayClusterPresentationDX11::FDisplayClusterPresentationDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/Windows/DisplayClusterPresentationDX11.h, строка 14 · function

```
FDisplayClusterPresentationDX11::FDisplayClusterPresentationDX11(FViewport * const InViewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & InSyncPolicy)
```

AST · строки 14–16

```
15 Инициализирует — : FDisplayClusterPresentationBase(InViewport, InSyncPolicy)
16 Пустое тело функции.
```

<a id="sym-800457"></a>

## FDisplayClusterPresentationDX11::~FDisplayClusterPresentationDX11

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/Windows/DisplayClusterPresentationDX11.h, строка 18 · prototype

```
FDisplayClusterPresentationDX11::~FDisplayClusterPresentationDX11()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800458"></a>

## FDisplayClusterPresentationDX12::FDisplayClusterPresentationDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/Windows/DisplayClusterPresentationDX12.h, строка 14 · function

```
FDisplayClusterPresentationDX12::FDisplayClusterPresentationDX12(FViewport * const InViewport,TSharedPtr<IDisplayClusterRenderSyncPolicy> & InSyncPolicy)
```

AST · строки 14–16

```
15 Инициализирует — : FDisplayClusterPresentationBase(InViewport, InSyncPolicy)
16 Пустое тело функции.
```

<a id="sym-800459"></a>

## FDisplayClusterPresentationDX12::~FDisplayClusterPresentationDX12

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Presentation/Windows/DisplayClusterPresentationDX12.h, строка 18 · prototype

```
FDisplayClusterPresentationDX12::~FDisplayClusterPresentationDX12()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800460"></a>

## FDisplayClusterRenderSyncHelper::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.cpp, строка 15 · function

```
IDisplayClusterRenderSyncHelper & FDisplayClusterRenderSyncHelper::Get()
```

Границы Ctags · строки 15–27

```
17 Если (!Instance)
19   Объявляет — FScopeLock Lock(&FDisplayClusterRenderSyncHelper::CritSecInternals);
20   Если (!Instance)
22     Записывает в Instance значение CreateHelper()
26 Возвращает *Instance.Get()
```

<a id="sym-800461"></a>

## IDisplayClusterRenderSyncHelper::~IDisplayClusterRenderSyncHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 14 · prototype

```
IDisplayClusterRenderSyncHelper::~IDisplayClusterRenderSyncHelper()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800462"></a>

## IDisplayClusterRenderSyncHelper::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 17 · function

```
bool IDisplayClusterRenderSyncHelper::WaitForVBlank(FRHIViewport * ViewportRHI)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-800463"></a>

## IDisplayClusterRenderSyncHelper::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 22 · function

```
bool IDisplayClusterRenderSyncHelper::IsWaitForVBlankSupported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-800464"></a>

## IDisplayClusterRenderSyncHelper::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 27 · function

```
bool IDisplayClusterRenderSyncHelper::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-800465"></a>

## IDisplayClusterRenderSyncHelper::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 32 · function

```
bool IDisplayClusterRenderSyncHelper::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-800466"></a>

## FDisplayClusterRenderSyncHelper::FDisplayClusterRenderSyncHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 47 · prototype

```
FDisplayClusterRenderSyncHelper::FDisplayClusterRenderSyncHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-800467"></a>

## FDisplayClusterRenderSyncHelper::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 51 · prototype

```
IDisplayClusterRenderSyncHelper & FDisplayClusterRenderSyncHelper::Get()
```

[Разбор связанной реализации](symbols-0801.md#sym-800460)

Комментарий исходника

```
Singleton access
```

<a id="sym-800468"></a>

## FDisplayClusterRenderSyncHelper::CreateHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 55 · prototype

```
TUniquePtr<IDisplayClusterRenderSyncHelper> FDisplayClusterRenderSyncHelper::CreateHelper()
```

[Разбор связанной реализации](symbols-0801.md#sym-800543)

Комментарий исходника

```
Factory method to instantiate helper instance of proper type
```

<a id="sym-800469"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 62 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::WaitForVBlank(FRHIViewport * ViewportRHI)
```

[Разбор связанной реализации](symbols-0801.md#sym-800571)

<a id="sym-800470"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 63 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::IsWaitForVBlankSupported()
```

[Разбор связанной реализации](symbols-0801.md#sym-800570)

<a id="sym-800471"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 64 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

[Разбор связанной реализации](symbols-0801.md#sym-800572)

<a id="sym-800472"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 65 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

[Разбор связанной реализации](symbols-0801.md#sym-800573)

<a id="sym-800473"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 73 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800545) · [вариант 2](symbols-0801.md#sym-800575)

<a id="sym-800474"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 74 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800544) · [вариант 2](symbols-0801.md#sym-800574)

<a id="sym-800475"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 75 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800546) · [вариант 2](symbols-0801.md#sym-800576)

<a id="sym-800476"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncHelper.h, строка 76 · prototype

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

[Разбор связанной реализации](symbols-0801.md#sym-800577)

<a id="sym-800477"></a>

## FDisplayClusterRenderSyncPolicyBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 21 · function

```
bool FDisplayClusterRenderSyncPolicyBase::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-800478"></a>

## FDisplayClusterRenderSyncPolicyBase::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 26 · function

```
void FDisplayClusterRenderSyncPolicyBase::SyncOnBarrier()
```

AST с фрагментами · строки 26–32

```
29 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SyncOnBarrier)
29 Операция — ;
30 Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNetApi().GetRenderSyncAPI()->SynchronizeOnBarrier()
```

<a id="sym-800479"></a>

## FDisplayClusterRenderSyncPolicyBase::WaitForFrameCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 34 · function

```
void FDisplayClusterRenderSyncPolicyBase::WaitForFrameCompletion(FRHIViewport * ViewportRHI)
```

AST · строки 34–38

```
36 Вызывает ViewportRHI->IssueFrameEvent()
37 Вызывает ViewportRHI->WaitForFrameEventCompletion()
```

<a id="sym-800480"></a>

## FDisplayClusterRenderSyncPolicyBase::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 40 · function

```
bool FDisplayClusterRenderSyncPolicyBase::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

AST · строки 40–43

```
42 Возвращает FDisplayClusterRenderSyncHelper::Get().GetMaximumFrameLatency(ViewportRHI, OutMaximumFrameLatency)
```

<a id="sym-800481"></a>

## FDisplayClusterRenderSyncPolicyBase::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 45 · function

```
bool FDisplayClusterRenderSyncPolicyBase::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

AST · строки 45–48

```
47 Возвращает FDisplayClusterRenderSyncHelper::Get().SetMaximumFrameLatency(ViewportRHI, MaximumFrameLatency)
```

<a id="sym-800482"></a>

## FDisplayClusterRenderSyncPolicyBase::IsWaitForVBlankFeatureSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 50 · function

```
bool FDisplayClusterRenderSyncPolicyBase::IsWaitForVBlankFeatureSupported()
```

AST · строки 50–53

```
52 Возвращает FDisplayClusterRenderSyncHelper::Get().IsWaitForVBlankSupported()
```

<a id="sym-800483"></a>

## FDisplayClusterRenderSyncPolicyBase::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.cpp, строка 55 · function

```
bool FDisplayClusterRenderSyncPolicyBase::WaitForVBlank(FRHIViewport * ViewportRHI)
```

AST · строки 55–58

```
57 Возвращает FDisplayClusterRenderSyncHelper::Get().WaitForVBlank(ViewportRHI)
```

<a id="sym-800484"></a>

## FDisplayClusterRenderSyncPolicyBase::FDisplayClusterRenderSyncPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 15 · function

```
FDisplayClusterRenderSyncPolicyBase::FDisplayClusterRenderSyncPolicyBase(const TMap<FString,FString> & InParameters)
```

AST · строки 15–17

```
16 Инициализирует — : Parameters(InParameters)
17 Пустое тело функции.
```

<a id="sym-800485"></a>

## FDisplayClusterRenderSyncPolicyBase::~FDisplayClusterRenderSyncPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 19 · prototype

```
FDisplayClusterRenderSyncPolicyBase::~FDisplayClusterRenderSyncPolicyBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800486"></a>

## FDisplayClusterRenderSyncPolicyBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 25 · prototype

```
bool FDisplayClusterRenderSyncPolicyBase::Initialize()
```

[Разбор связанной реализации](symbols-0801.md#sym-800477)

Комментарий исходника

```
Non-constructor initialization
```

<a id="sym-800487"></a>

## FDisplayClusterRenderSyncPolicyBase::IsWaitForVBlankFeatureSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 28 · prototype

```
bool FDisplayClusterRenderSyncPolicyBase::IsWaitForVBlankFeatureSupported()
```

[Разбор связанной реализации](symbols-0801.md#sym-800482)

Комментарий исходника

```
VBlank related functions
```

<a id="sym-800488"></a>

## FDisplayClusterRenderSyncPolicyBase::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 29 · prototype

```
bool FDisplayClusterRenderSyncPolicyBase::WaitForVBlank(FRHIViewport * ViewportRHI)
```

[Разбор связанной реализации](symbols-0801.md#sym-800483)

<a id="sym-800489"></a>

## FDisplayClusterRenderSyncPolicyBase::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 35 · prototype

```
void FDisplayClusterRenderSyncPolicyBase::SyncOnBarrier()
```

[Разбор связанной реализации](symbols-0801.md#sym-800478)

Комментарий исходника

```
Performs Ethernet barrier synchronization with other nodes in the cluster
```

<a id="sym-800490"></a>

## FDisplayClusterRenderSyncPolicyBase::GetParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 38 · function

```
const TMap<FString,FString> & FDisplayClusterRenderSyncPolicyBase::GetParameters() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Parameters
```

<a id="sym-800491"></a>

## FDisplayClusterRenderSyncPolicyBase::WaitForFrameCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 45 · prototype

```
void FDisplayClusterRenderSyncPolicyBase::WaitForFrameCompletion(FRHIViewport * ViewportRHI)
```

[Разбор связанной реализации](symbols-0801.md#sym-800479)

Комментарий исходника

```
Wait for frame rendering completion using a GPU fence
```

<a id="sym-800492"></a>

## FDisplayClusterRenderSyncPolicyBase::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 48 · prototype

```
bool FDisplayClusterRenderSyncPolicyBase::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

[Разбор связанной реализации](symbols-0801.md#sym-800480)

Комментарий исходника

```
Get maximum frame latency
```

<a id="sym-800493"></a>

## FDisplayClusterRenderSyncPolicyBase::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyBase.h, строка 51 · prototype

```
bool FDisplayClusterRenderSyncPolicyBase::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

[Разбор связанной реализации](symbols-0801.md#sym-800481)

Комментарий исходника

```
Set maximum frame latency
```

<a id="sym-800494"></a>

## FDisplayClusterRenderSyncPolicyEthernet::FDisplayClusterRenderSyncPolicyEthernet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.cpp, строка 71 · function

```
FDisplayClusterRenderSyncPolicyEthernet::FDisplayClusterRenderSyncPolicyEthernet(const TMap<FString,FString> & Parameters)
```

AST · строки 71–87

```
72 Инициализирует — : FDisplayClusterRenderSyncPolicyBase(Parameters) , bSimpleSync(!!CVarBarrierSyncOnly.GetValueOnGameThread()) , bUseCustomRefreshRate(!!CVarUseCustomRefreshRate.GetValueOnGameThread()) , CustomRefreshRate(CVarCustomRefreshRate.GetValueOnGameThread()) , VBlankFrontEdgeThreshold(CVarVBlankFrontEdgeThreshold.GetValueOnGameThread()) , VBlankBackEdgeThreshold(CVarVBlankBackEdgeThreshold.GetValueOnGameThread()) , VBlankThresholdSleepMultiplier(CVarVBlankThresholdSleepMultiplier.GetValueOnGameThread()) , VBlankBasisUpdate(!!CVarVBlankBasisUpdate.GetValueOnGameThread()) , VBlankBasisUpdatePeriod(CVarVBlankBasisUpdatePeriod.GetValueOnGameThread()) , bRiseThreadPriority(!!CVarRisePresentationThreadPriority.GetValueOnGameThread())
86 Пустое тело функции.
```

<a id="sym-800495"></a>

## FDisplayClusterRenderSyncPolicyEthernet::FDisplayClusterRenderSyncPolicyEthernet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 16 · prototype

```
FDisplayClusterRenderSyncPolicyEthernet::FDisplayClusterRenderSyncPolicyEthernet(const TMap<FString,FString> & Parameters)
```

[Разбор связанной реализации](symbols-0801.md#sym-800494)

<a id="sym-800496"></a>

## FDisplayClusterRenderSyncPolicyEthernet::~FDisplayClusterRenderSyncPolicyEthernet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 18 · prototype

```
FDisplayClusterRenderSyncPolicyEthernet::~FDisplayClusterRenderSyncPolicyEthernet()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800497"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 24 · function

```
FName FDisplayClusterRenderSyncPolicyEthernet::GetName() const
```

AST · строки 24–28

```
26 Объявляет — static const FName Policy = DisplayClusterConfigurationStrings::config::cluster::render_sync::Ethernet;
27 Возвращает Policy
```

<a id="sym-800498"></a>

## FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 30 · prototype

```
bool FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800548) · [вариант 2](symbols-0801.md#sym-800579)

<a id="sym-800499"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 33 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800549) · [вариант 2](symbols-0801.md#sym-800580)

Употребления имени в той же области · [строка 54](symbols-0801.md#sym-800579)

<a id="sym-800500"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 34 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800550) · [вариант 2](symbols-0801.md#sym-800581)

Употребления имени в той же области · [строка 77](symbols-0801.md#sym-800580)

<a id="sym-800501"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 35 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800551) · [вариант 2](symbols-0801.md#sym-800582)

Употребления имени в той же области · [строка 86](symbols-0801.md#sym-800580)

<a id="sym-800502"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 36 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800552) · [вариант 2](symbols-0801.md#sym-800583)

Употребления имени в той же области · [строка 95](symbols-0801.md#sym-800580)

<a id="sym-800503"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 37 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800553) · [вариант 2](symbols-0801.md#sym-800584)

Употребления имени в той же области · [строка 136](symbols-0801.md#sym-800580)

<a id="sym-800504"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 38 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800554) · [вариант 2](symbols-0801.md#sym-800585)

Употребления имени в той же области · [строка 148](symbols-0801.md#sym-800580)

<a id="sym-800505"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_Present

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 39 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_Present(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800555) · [вариант 2](symbols-0801.md#sym-800586)

Употребления имени в той же области · [строка 154](symbols-0801.md#sym-800580)

<a id="sym-800506"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 40 · prototype

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800556) · [вариант 2](symbols-0801.md#sym-800587)

Употребления имени в той же области · [строка 160](symbols-0801.md#sym-800580)

<a id="sym-800507"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 42 · prototype

```
double FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800557) · [вариант 2](symbols-0801.md#sym-800588)

<a id="sym-800508"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernet.h, строка 43 · prototype

```
double FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800558) · [вариант 2](symbols-0801.md#sym-800589)

<a id="sym-800509"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.cpp, строка 7 · function

```
FName FDisplayClusterRenderSyncPolicyEthernetBarrier::GetName() const
```

AST · строки 7–11

```
9 Объявляет — static const FName Policy = DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier;
10 Возвращает Policy
```

<a id="sym-800510"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.cpp, строка 13 · function

```
bool FDisplayClusterRenderSyncPolicyEthernetBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST · строки 13–21

```
16 Вызывает WaitForFrameCompletion(ViewportRHI)
18 Вызывает SyncOnBarrier()
20 Возвращает true
```

<a id="sym-800511"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::FDisplayClusterRenderSyncPolicyEthernetBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.h, строка 15 · function

```
FDisplayClusterRenderSyncPolicyEthernetBarrier::FDisplayClusterRenderSyncPolicyEthernetBarrier(const TMap<FString,FString> & Parameters)
```

AST · строки 15–17

```
16 Инициализирует — : FDisplayClusterRenderSyncPolicyBase(Parameters)
17 Пустое тело функции.
```

<a id="sym-800512"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::~FDisplayClusterRenderSyncPolicyEthernetBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.h, строка 19 · prototype

```
FDisplayClusterRenderSyncPolicyEthernetBarrier::~FDisplayClusterRenderSyncPolicyEthernetBarrier()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800513"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.h, строка 25 · prototype

```
FName FDisplayClusterRenderSyncPolicyEthernetBarrier::GetName() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800509)

Комментарий исходника

```

IDisplayClusterRenderSyncPolicy
```

<a id="sym-800514"></a>

## FDisplayClusterRenderSyncPolicyEthernetBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyEthernetBarrier.h, строка 26 · prototype

```
bool FDisplayClusterRenderSyncPolicyEthernetBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0801.md#sym-800510)

<a id="sym-800515"></a>

## FDisplayClusterRenderSyncPolicyFactoryInternal::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyFactoryInternal.cpp, строка 28 · function

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderSyncPolicyFactoryInternal::Create(const FString & InPolicyType,const TMap<FString,FString> & Parameters)
```

AST · строки 28–96

```
30 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
33 Если (InPolicyType.Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::None, ESearchCase::IgnoreCase))
35   Возвращает MakeShared<FDisplayClusterRenderSyncPolicyNone>(Parameters)
38 Иначе
38   Если (InPolicyType.Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier, ESearchCase::IgnoreCase))
40     Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernetBarrier>(Parameters)
43   Иначе
43     Если (InPolicyType.Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::Ethernet, ESearchCase::IgnoreCase))
45       Ветка препроцессора — #if PLATFORM_WINDOWS
46         Если (RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12)
48           Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernet>(Parameters)
50         Иначе
50           Если (RHIType == ERHIInterfaceType::Vulkan)
52             Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernetBarrier>(Parameters)
54         Ветка препроцессора — #elif PLATFORM_LINUX
55           Если (RHIType == ERHIInterfaceType::Vulkan)
57             Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernet>(Parameters)
62     Иначе
62       Если (InPolicyType.Equals(DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia, ESearchCase::IgnoreCase))
64         Ветка препроцессора — #if PLATFORM_WINDOWS
65           Если (RHIType == ERHIInterfaceType::D3D12 && CVarUseNvidiaPresentBarrierPolicy.GetValueOnGameThread() && WITH_NVAPI)
67             Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVIDIA Present Barrier (new) synchronization approach will be used!")
68             Возвращает MakeShared<FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier>(Parameters)
70           Иначе
70             Если ((RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12) && WITH_NVAPI)
72               Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVIDIA Swap Barrier (old) synchronization approach will be used!")
73               Возвращает MakeShared<FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier>(Parameters)
75             Иначе
75               Если (RHIType == ERHIInterfaceType::Vulkan)
77                 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "Sync policy '%ls' has not been implemented for 'Vulkan' RHI. Default '%ls' will be used.", DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia, DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier)
81                 Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernetBarrier>(Parameters)
83           Ветка препроцессора — #elif PLATFORM_LINUX
84             Если (RHIType == ERHIInterfaceType::Vulkan)
86               Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "Sync policy '%ls' has not been implemented for 'Vulkan' RHI. Default '%ls' will be used.", DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia, DisplayClusterConfigurationStrings::config::cluster::render_sync::EthernetBarrier)
90               Возвращает MakeShared<FDisplayClusterRenderSyncPolicyEthernetBarrier>(Parameters)
95 Возвращает nullptr
```

<a id="sym-800516"></a>

## FDisplayClusterRenderSyncPolicyFactoryInternal::FDisplayClusterRenderSyncPolicyFactoryInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyFactoryInternal.h, строка 15 · prototype

```
FDisplayClusterRenderSyncPolicyFactoryInternal::FDisplayClusterRenderSyncPolicyFactoryInternal()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800517"></a>

## FDisplayClusterRenderSyncPolicyFactoryInternal::~FDisplayClusterRenderSyncPolicyFactoryInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyFactoryInternal.h, строка 16 · prototype

```
FDisplayClusterRenderSyncPolicyFactoryInternal::~FDisplayClusterRenderSyncPolicyFactoryInternal()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800518"></a>

## FDisplayClusterRenderSyncPolicyFactoryInternal::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyFactoryInternal.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> FDisplayClusterRenderSyncPolicyFactoryInternal::Create(const FString & InPolicyType,const TMap<FString,FString> & Parameters)
```

[Разбор связанной реализации](symbols-0801.md#sym-800515)

<a id="sym-800519"></a>

## FDisplayClusterRenderSyncPolicyNone::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.cpp, строка 9 · function

```
bool FDisplayClusterRenderSyncPolicyNone::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST · строки 9–15

```
12 Записывает в InOutSyncInterval значение 0
14 Возвращает true
```

<a id="sym-800520"></a>

## FDisplayClusterRenderSyncPolicyNone::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.cpp, строка 17 · function

```
FName FDisplayClusterRenderSyncPolicyNone::GetName() const
```

AST · строки 17–21

```
19 Объявляет — static const FName NonePolicy = FName(DisplayClusterConfigurationStrings::config::cluster::render_sync::None);
20 Возвращает NonePolicy
```

<a id="sym-800521"></a>

## FDisplayClusterRenderSyncPolicyNone::FDisplayClusterRenderSyncPolicyNone

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.h, строка 15 · function

```
FDisplayClusterRenderSyncPolicyNone::FDisplayClusterRenderSyncPolicyNone(const TMap<FString,FString> & Parameters)
```

AST · строки 15–17

```
16 Инициализирует — : FDisplayClusterRenderSyncPolicyBase(Parameters)
17 Пустое тело функции.
```

<a id="sym-800522"></a>

## FDisplayClusterRenderSyncPolicyNone::~FDisplayClusterRenderSyncPolicyNone

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.h, строка 19 · function

```
FDisplayClusterRenderSyncPolicyNone::~FDisplayClusterRenderSyncPolicyNone()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-800523"></a>

## FDisplayClusterRenderSyncPolicyNone::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.h, строка 26 · prototype

```
bool FDisplayClusterRenderSyncPolicyNone::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0801.md#sym-800519)

Комментарий исходника

```

IDisplayClusterRenderSyncPolicy
```

<a id="sym-800524"></a>

## FDisplayClusterRenderSyncPolicyNone::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNone.h, строка 27 · prototype

```
FName FDisplayClusterRenderSyncPolicyNone::GetName() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800520)

<a id="sym-800525"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::FDisplayClusterRenderSyncPolicyNvidiaBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.cpp, строка 103 · function

```
FDisplayClusterRenderSyncPolicyNvidiaBase::FDisplayClusterRenderSyncPolicyNvidiaBase(const TMap<FString,FString> & Parameters)
```

AST · строки 103–132

```
104 Инициализирует — : Super(Parameters) , bCfgPreInitAlignment(CVarNvidiaSyncPreInitAlignment.GetValueOnAnyThread()) , CfgPostBarrierJoinSleep(CVarNvidiaSyncPostBarrierJoinSleep.GetValueOnAnyThread()) , CfgPrePresentAlignmentLimit(CVarNvidiaSyncPrePresentAlignmentLimit.GetValueOnAnyThread()) , CfgFrameCompletionLimit(CVarNvidiaSyncFrameCompletionLimit.GetValueOnAnyThread()) , bCfgPostPresentAlignment(CVarNvidiaSyncPostPresentAlignment.GetValueOnAnyThread())
111 Ветка препроцессора — #if WITH_NVAPI
113   Объявляет — const NvAPI_Status NvApiResult = NvAPI_Initialize();
114   Если (NvApiResult == NVAPI_OK)
116     Записывает в bNvLibraryInitialized значение true
118   Иначе
120     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NvAPI_Initialize() failed, error 0x%x", NvApiResult)
124 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVIDIA sync configuration: PreInitAlignment=%d, PostBarrierJoinSleep=%f, PrePresentAlignmentLimit=%d, FrameCompletionLimit=%d, PostPresentAlignment=%d", bCfgPreInitAlignment ? 1 : 0, CfgPostBarrierJoinSleep, CfgPrePresentAlignmentLimit, CfgFrameCompletionLimit, bCfgPostPresentAlignment ? 1 : 0 )
```

<a id="sym-800526"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::~FDisplayClusterRenderSyncPolicyNvidiaBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.cpp, строка 134 · function

```
FDisplayClusterRenderSyncPolicyNvidiaBase::~FDisplayClusterRenderSyncPolicyNvidiaBase()
```

AST · строки 134–143

```
137 Если (bNvLibraryInitialized)
139   Ветка препроцессора — #if WITH_NVAPI
140     Вызывает NvAPI_Unload()
```

<a id="sym-800527"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.cpp, строка 145 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaBase::Initialize()
```

AST · строки 145–148

```
147 Возвращает bNvLibraryInitialized
```

<a id="sym-800528"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::FDisplayClusterRenderSyncPolicyNvidiaBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.h, строка 27 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaBase::FDisplayClusterRenderSyncPolicyNvidiaBase(const TMap<FString,FString> & Parameters)
```

[Разбор связанной реализации](symbols-0801.md#sym-800525)

<a id="sym-800529"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::~FDisplayClusterRenderSyncPolicyNvidiaBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.h, строка 28 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaBase::~FDisplayClusterRenderSyncPolicyNvidiaBase()
```

[Разбор связанной реализации](symbols-0801.md#sym-800526)

<a id="sym-800530"></a>

## FDisplayClusterRenderSyncPolicyNvidiaBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaBase.h, строка 34 · prototype

```
bool FDisplayClusterRenderSyncPolicyNvidiaBase::Initialize()
```

[Разбор связанной реализации](symbols-0801.md#sym-800527)

Комментарий исходника

```
Initialization
```

<a id="sym-800531"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 19 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier(const TMap<FString,FString> & Parameters)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800559) · [вариант 2](symbols-0801.md#sym-800591)

<a id="sym-800532"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 20 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800560) · [вариант 2](symbols-0801.md#sym-800592)

<a id="sym-800533"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 26 · function

```
FName FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::GetName() const
```

Возвращает результат FName с аргументами DisplayClusterConfigurationStrings::config::cluster::render_sync::NvidiaPresentBarrier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FName(DisplayClusterConfigurationStrings::config::cluster::render_sync::NvidiaPresentBarrier)
```

<a id="sym-800534"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 32 · prototype

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800562) · [вариант 2](symbols-0801.md#sym-800593)

Комментарий исходника

```
Performs rendering and frame output synchronization
```

<a id="sym-800535"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 38 · prototype

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented(bool bNativePresent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800563) · [вариант 2](symbols-0801.md#sym-800595)

Комментарий исходника

```
Handles frame presentation events
```

<a id="sym-800536"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 41 · prototype

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800564) · [вариант 2](symbols-0801.md#sym-800597)

Комментарий исходника

```
Prints present barrier stats to the log
```

<a id="sym-800537"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaPresentBarrier.h, строка 45 · prototype

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800561) · [вариант 2](symbols-0801.md#sym-800594)

Комментарий исходника

```
Initializes NVIDIA present barrier
```

<a id="sym-800538"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaSwapBarrier.h, строка 19 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier(const TMap<FString,FString> & Parameters)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800565) · [вариант 2](symbols-0801.md#sym-800598)

<a id="sym-800539"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaSwapBarrier.h, строка 20 · prototype

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800566) · [вариант 2](symbols-0801.md#sym-800599)

<a id="sym-800540"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaSwapBarrier.h, строка 26 · function

```
FName FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::GetName() const
```

Возвращает результат FName с аргументами DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FName(DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia)
```

<a id="sym-800541"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaSwapBarrier.h, строка 32 · prototype

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800568) · [вариант 2](symbols-0801.md#sym-800600)

Комментарий исходника

```
Performs rendering and frame output synchronization
```

<a id="sym-800542"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/DisplayClusterRenderSyncPolicyNvidiaSwapBarrier.h, строка 38 · prototype

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock(FRHIViewport * ViewportRHI)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0801.md#sym-800567) · [вариант 2](symbols-0801.md#sym-800601)

Комментарий исходника

```
Initializes NVIDIA internals
```

<a id="sym-800543"></a>

## FDisplayClusterRenderSyncHelper::CreateHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncHelperLinux.cpp, строка 14 · function

```
TUniquePtr<IDisplayClusterRenderSyncHelper> FDisplayClusterRenderSyncHelper::CreateHelper()
```

AST · строки 14–27

```
16 Если (GDynamicRHI)
19   Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
21     Возвращает MakeUnique<FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan>()
26 Возвращает MakeUnique<FDisplayClusterRenderSyncHelper::FDCRSHelperNull>()
```

<a id="sym-800544"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncHelperLinux.cpp, строка 30 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 30–33

```
32 Возвращает false
```

<a id="sym-800545"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncHelperLinux.cpp, строка 35 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank(FRHIViewport * ViewportRHI)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 35–38

```
37 Возвращает false
```

<a id="sym-800546"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncHelperLinux.cpp, строка 40 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 40–43

```
42 Возвращает false
```

<a id="sym-800547"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncHelperLinux.cpp, строка 45 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 FrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 45–48

```
47 Возвращает false
```

<a id="sym-800548"></a>

## FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 6 · function

```
bool FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST · строки 6–14

```
9 Вызывает WaitForFrameCompletion(ViewportRHI)
11 Вызывает SyncOnBarrier()
13 Возвращает true
```

<a id="sym-800549"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 16 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent(FRHIViewport * ViewportRHI)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-800550"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 20 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization(FRHIViewport * ViewportRHI)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-800551"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 24 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion(FRHIViewport * ViewportRHI)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-800552"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 28 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-800553"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 32 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-800554"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 36 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-800555"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_Present

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 40 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_Present(FRHIViewport * ViewportRHI)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-800556"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 44 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-800557"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 48 · function

```
double FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp(FRHIViewport * ViewportRHI)
```

AST · строки 48–51

```
50 Возвращает 0.l
```

<a id="sym-800558"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyEthernetLinux.cpp, строка 53 · function

```
double FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod()
```

AST · строки 53–56

```
55 Возвращает 0.l
```

<a id="sym-800559"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 6 · function

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier(const TMap<FString,FString> & Parameters)
```

AST · строки 6–9

```
7 Инициализирует — : Super(Parameters)
8 Пустое тело функции.
```

<a id="sym-800560"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 11 · function

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-800561"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 15 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier(FRHIViewport * ViewportRHI)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-800562"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 20 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST · строки 20–28

```
23 Вызывает WaitForFrameCompletion(ViewportRHI)
25 Вызывает SyncOnBarrier()
27 Возвращает true
```

<a id="sym-800563"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 30 · function

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented(bool bNativePresent)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-800564"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierLinux.cpp, строка 34 · function

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-800565"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierLinux.cpp, строка 6 · function

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier(const TMap<FString,FString> & Parameters)
```

AST · строки 6–9

```
7 Инициализирует — : Super(Parameters)
8 Пустое тело функции.
```

<a id="sym-800566"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierLinux.cpp, строка 11 · function

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-800567"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierLinux.cpp, строка 15 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock(FRHIViewport * ViewportRHI)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-800568"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Linux/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierLinux.cpp, строка 20 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST · строки 20–28

```
23 Вызывает WaitForFrameCompletion(ViewportRHI)
25 Вызывает SyncOnBarrier()
27 Возвращает true
```

<a id="sym-800569"></a>

## FDisplayClusterRenderSyncHelper::CreateHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 25 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END TUniquePtr<IDisplayClusterRenderSyncHelper> FDisplayClusterRenderSyncHelper::CreateHelper()
```

AST · строки 25–45

```
27 Если (GDynamicRHI)
29   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
32   Если (RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12)
34     Возвращает MakeUnique<FDisplayClusterRenderSyncHelper::FDCRSHelperDX>()
37   Иначе
37     Если (RHIType == ERHIInterfaceType::Vulkan)
39       Возвращает MakeUnique<FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan>()
44 Возвращает MakeUnique<FDisplayClusterRenderSyncHelper::FDCRSHelperNull>()
```

<a id="sym-800570"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 48 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::IsWaitForVBlankSupported()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 48–51

```
50 Возвращает true
```

<a id="sym-800571"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 53 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::WaitForVBlank(FRHIViewport * ViewportRHI)
```

Границы Ctags · строки 53–86

```
55 Если (ViewportRHI == nullptr)
58   Выбор ветви — switch (RHIGetInterfaceType())
60     Ветка ERHIInterfaceType::D3D11
60       Записывает в ViewportRHI значение GetID3D11DynamicRHI()->RHIGetSingletonViewport()
60       Выходит из ближайшего цикла или switch — break;
61     Ветка ERHIInterfaceType::D3D12
61       Записывает в ViewportRHI значение GetID3D12DynamicRHI()->RHIGetSingletonViewport()
61       Выходит из ближайшего цикла или switch — break;
65 Если (ViewportRHI)
67   Если (IDXGISwapChain* DXGISwapChain = static_cast<IDXGISwapChain*>(ViewportRHI->GetNativeSwapChain()))
69     Объявляет — IDXGIOutput* DXOutput = nullptr;
70     Вызывает DXGISwapChain->GetContainingOutput(&DXOutput)
72     Если (DXOutput)
74       Вызывает DXOutput->WaitForVBlank()
75       Вызывает DXOutput->Release()
78       Возвращает true
85 Возвращает false
```

<a id="sym-800572"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 88 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

Границы Ctags · строки 88–107

```
90 Если (IDXGISwapChain2* DXGISwapChain = static_cast<IDXGISwapChain2*>(ViewportRHI->GetNativeSwapChain()))
92   Объявляет — const HRESULT Result = DXGISwapChain->GetMaximumFrameLatency(&OutMaximumFrameLatency);
94   Если (Result == S_OK)
96     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Verbose, "Swapchain frame latency: %u", OutMaximumFrameLatency)
98   Иначе
100     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "Couldn't get maximum frame latency. Error: %x", Result)
103   Возвращает Result == S_OK
106 Возвращает false
```

<a id="sym-800573"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperDX::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 109 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperDX::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

Границы Ctags · строки 109–128

```
111 Если (IDXGISwapChain2* DXGISwapChain = static_cast<IDXGISwapChain2*>(ViewportRHI->GetNativeSwapChain()))
113   Объявляет — const HRESULT Result = DXGISwapChain->SetMaximumFrameLatency(MaximumFrameLatency);
115   Если (Result == S_OK)
117     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Verbose, "Swapchain frame latency was set to: %u", MaximumFrameLatency)
119   Иначе
121     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "Couldn't set maximum frame latency to %u. Error: %x", MaximumFrameLatency, Result)
124   Возвращает Result == S_OK
127 Возвращает false
```

<a id="sym-800574"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 130 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::IsWaitForVBlankSupported()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 130–133

```
132 Возвращает false
```

<a id="sym-800575"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 135 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::WaitForVBlank(FRHIViewport * ViewportRHI)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 135–138

```
137 Возвращает false
```

<a id="sym-800576"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 140 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::GetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 & OutMaximumFrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 140–143

```
142 Возвращает false
```

<a id="sym-800577"></a>

## FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncHelperWindows.cpp, строка 145 · function

```
bool FDisplayClusterRenderSyncHelper::FDCRSHelperVulkan::SetMaximumFrameLatency(FRHIViewport * ViewportRHI,uint32 MaximumFrameLatency)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 145–148

```
147 Возвращает false
```

<a id="sym-800578"></a>

## PrintDwmStats

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 33 · prototype

```
void PrintDwmStats(uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800590)

<a id="sym-800579"></a>

## FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 35 · function

```
bool FDisplayClusterRenderSyncPolicyEthernet::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST с фрагментами · строки 35–69

```
37 Объявляет — bool bNeedEnginePresent = false;
40 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC)
40 Операция — ;
42 Если (bSimpleSync)
45   Вызывает WaitForFrameCompletion(ViewportRHI)
47   Вызывает SyncOnBarrier()
49   Записывает в bNeedEnginePresent значение true
51 Иначе
54   Вызывает Procedure_SynchronizePresent(ViewportRHI)
56   Записывает в bNeedEnginePresent значение false
60 Если (!bNeedEnginePresent)
63   Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFramePresented_RHIThread().Broadcast(false)
66 Операция — ++FrameCounter
68 Возвращает bNeedEnginePresent
```

<a id="sym-800580"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 71 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Procedure_SynchronizePresent(FRHIViewport * ViewportRHI)
```

AST с фрагментами · строки 71–162

```
74 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: Init)
74 Операция — ;
77 Вызывает Step_InitializeFrameSynchronization(ViewportRHI)
81 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: frame completion)
81 Операция — ;
86 Вызывает Step_WaitForFrameCompletion(ViewportRHI)
90 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: ethernet barrier 1)
90 Операция — ;
95 Вызывает Step_WaitForEthernetBarrierSignal_1()
131 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: skip Vblank)
131 Операция — ;
136 Вызывает Step_SkipPresentationOnClosestVBlank()
140 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: ethernet barrier 2)
140 Операция — ;
148 Вызывает Step_WaitForEthernetBarrierSignal_2()
152 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: sync present)
152 Операция — ;
154 Вызывает Step_Present(ViewportRHI)
158 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay SYNC: sync finalization)
158 Операция — ;
160 Вызывает Step_FinalizeFrameSynchronization()
```

<a id="sym-800581"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 164 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_InitializeFrameSynchronization(FRHIViewport * ViewportRHI)
```

AST · строки 164–204

```
167 Записывает в SyncIntervalToUse значение 1
169 Если (!bInternalsInitialized)
171   Записывает в VBlankBasis значение GetVBlankTimestamp(ViewportRHI)
172   Записывает в RefreshPeriod значение GetRefreshPeriod()
174   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: Refresh period:      %lf (custom=%d)", RefreshPeriod, bUseCustomRefreshRate ? 1 : 0)
175   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank basis:        %lf", VBlankBasis)
176   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank FE threshold: %lf", VBlankFrontEdgeThreshold)
177   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank BE threshold: %lf", VBlankBackEdgeThreshold)
178   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank sleep mult:   %lf", VBlankThresholdSleepMultiplier)
179   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank sleep:        %lf", VBlankFrontEdgeThreshold * VBlankThresholdSleepMultiplier)
181   Объявляет — const int32 SamplesNum = 10;
182   Объявляет — double Samples[SamplesNum] = { 0.f };
184   Цикл — for (int32 SampleIdx = 0; SampleIdx < SamplesNum; ++SampleIdx)
186     Записывает в Samples[SampleIdx] значение GetVBlankTimestamp(ViewportRHI)
187     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: VBlank Sample #%2d: %lf", SampleIdx, Samples[SampleIdx])
190   Цикл — for (int32 SampleIdx = 1; SampleIdx < SamplesNum; ++SampleIdx)
192     Объявляет — double Diff = Samples[SampleIdx] - Samples[SampleIdx - 1];
193     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: Frame time #%2d: %lfsec == %lffps", SampleIdx, Diff, 1 / Diff)
197   Если (bRiseThreadPriority)
199     Вызывает ::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL)
202   Записывает в bInternalsInitialized значение true
```

<a id="sym-800582"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 206 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForFrameCompletion(FRHIViewport * ViewportRHI)
```

Передаёт управление WaitForFrameCompletion с аргументами ViewportRHI. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает WaitForFrameCompletion(ViewportRHI)
```

<a id="sym-800583"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 211 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_1()
```

AST · строки 211–217

```
214 Записывает в B1B значение FPlatformTime::Seconds()
215 Вызывает SyncOnBarrier()
216 Записывает в B1A значение FPlatformTime::Seconds()
```

<a id="sym-800584"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 219 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_SkipPresentationOnClosestVBlank()
```

AST · строки 219–239

```
222 Объявляет — const double CurTime = FPlatformTime::Seconds();
223 Объявляет — const double DiffTime = CurTime - VBlankBasis;
224 Объявляет — const double TimeRemainder = ::fmodl(DiffTime, RefreshPeriod);
225 Объявляет — const double TimeLeftToVBlank = RefreshPeriod - TimeRemainder;
226 Объявляет — const double TimePassedAfterVBlank = TimeRemainder;
228 Записывает в TToB значение TimeLeftToVBlank
231 Записывает в SB значение FPlatformTime::Seconds()
232 Если (TimeLeftToVBlank < VBlankFrontEdgeThreshold || TimePassedAfterVBlank < VBlankBackEdgeThreshold)
234   Объявляет — const double SleepTime = VBlankFrontEdgeThreshold * VBlankThresholdSleepMultiplier;
235   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Verbose, "nDisplay SYNC: Skipping VBlank, sleeping for %f seconds", SleepTime)
236   Вызывает FPlatformProcess::Sleep(SleepTime)
238 Записывает в SA значение FPlatformTime::Seconds()
```

<a id="sym-800585"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 241 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_WaitForEthernetBarrierSignal_2()
```

AST · строки 241–246

```
243 Записывает в B2B значение FPlatformTime::Seconds()
244 Вызывает SyncOnBarrier()
245 Записывает в B2A значение FPlatformTime::Seconds()
```

<a id="sym-800586"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_Present

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 248 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_Present(FRHIViewport * ViewportRHI)
```

AST · строки 248–265

```
252 Записывает в SyncIntervalToUse значение 1
253 Если (VBlankBasisUpdate && (B2A - VBlankBasis) > VBlankBasisUpdatePeriod)
255   Записывает в VBlankBasis значение GetVBlankTimestamp(ViewportRHI)
256   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: - VBlank basis update. New timestamp: %lf", VBlankBasis)
257   Записывает в SyncIntervalToUse значение 0
260 Объявляет — IDXGISwapChain* SwapChain = static_cast<IDXGISwapChain*>(ViewportRHI->GetNativeSwapChain());
262 Записывает в PB значение FPlatformTime::Seconds()
263 Вызывает SwapChain->Present(SyncIntervalToUse, 0)
264 Записывает в PA значение FPlatformTime::Seconds()
```

<a id="sym-800587"></a>

## FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 267 · function

```
void FDisplayClusterRenderSyncPolicyEthernet::Step_FinalizeFrameSynchronization()
```

AST · строки 267–276

```
269 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Verbose, "nDisplay SYNC: - %d:%lf:%lf:%lf:%lf:%lf:%lf:%lf:%lf:%lf", FrameCounter, B1B, B1A, TToB, SB, SA, B2B, B2A, PB, PA)
271 Объявляет — const bool LogDwmStats = (CVarLogDwmStats.GetValueOnRenderThread() != 0);
272 Если (LogDwmStats)
274   Вызывает PrintDwmStats(FrameCounter)
```

<a id="sym-800588"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 278 · function

```
double FDisplayClusterRenderSyncPolicyEthernet::GetVBlankTimestamp(FRHIViewport * ViewportRHI)
```

AST · строки 278–283

```
280 Вызывает WaitForVBlank(ViewportRHI)
282 Возвращает FPlatformTime::Seconds()
```

<a id="sym-800589"></a>

## FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 285 · function

```
double FDisplayClusterRenderSyncPolicyEthernet::GetRefreshPeriod()
```

AST · строки 285–303

```
289 Если (bUseCustomRefreshRate)
291   Возвращает 1.L / FMath::Abs(CustomRefreshRate)
293 Иначе
296   Объявляет — DWM_TIMING_INFO TimingInfo;
297   Вызывает FMemory::Memzero(TimingInfo)
298   Записывает в TimingInfo.cbSize значение sizeof(DWM_TIMING_INFO)
299   Вызывает ::DwmGetCompositionTimingInfo(nullptr, &TimingInfo)
301   Возвращает FPlatformTime::ToSeconds(TimingInfo.qpcRefreshPeriod)
```

<a id="sym-800590"></a>

## PrintDwmStats

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyEthernetWindows.cpp, строка 305 · function

```
void PrintDwmStats(uint32 FrameNum)
```

AST · строки 305–335

```
307 Объявляет — DWM_TIMING_INFO TimingInfo;
308 Вызывает FMemory::Memzero(TimingInfo)
309 Записывает в TimingInfo.cbSize значение sizeof(DWM_TIMING_INFO)
310 Вызывает ::DwmGetCompositionTimingInfo(nullptr, &TimingInfo)
312 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) ----------------------- DWM START", FrameNum)
313 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cRefresh:               %llu", FrameNum, TimingInfo.cRefresh)
314 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cDXRefresh:             %u", FrameNum, TimingInfo.cDXRefresh)
315 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) qpcRefreshPeriod:       %lf", FrameNum, FPlatformTime::ToSeconds(TimingInfo.qpcRefreshPeriod))
316 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) qpcVBlank:              %lf", FrameNum, FPlatformTime::ToSeconds(TimingInfo.qpcVBlank))
317 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFrame:                 %llu", FrameNum, TimingInfo.cFrame)
318 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cDXPresent:             %u", FrameNum, TimingInfo.cDXPresent)
319 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cRefreshFrame:          %llu", FrameNum, TimingInfo.cRefreshFrame)
320 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cDXRefreshConfirmed:    %u", FrameNum, TimingInfo.cDXRefreshConfirmed)
321 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesLate:            %llu", FrameNum, TimingInfo.cFramesLate)
322 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesOutstanding:     %u", FrameNum, TimingInfo.cFramesOutstanding)
323 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFrameDisplayed:        %llu", FrameNum, TimingInfo.cFrameDisplayed)
324 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cRefreshFrameDisplayed: %llu", FrameNum, TimingInfo.cRefreshFrameDisplayed)
325 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFrameComplete:         %llu", FrameNum, TimingInfo.cFrameComplete)
326 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) qpcFrameComplete:       %lf", FrameNum, FPlatformTime::ToSeconds(TimingInfo.qpcFrameComplete))
327 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramePending:          %llu", FrameNum, TimingInfo.cFramePending)
328 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) qpcFramePending:        %lf", FrameNum, FPlatformTime::ToSeconds(TimingInfo.qpcFramePending))
329 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesDisplayed:       %llu", FrameNum, TimingInfo.cFramesDisplayed)
330 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesComplete:        %llu", FrameNum, TimingInfo.cFramesComplete)
331 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesPending:         %llu", FrameNum, TimingInfo.cFramesPending)
332 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesDropped:         %llu", FrameNum, TimingInfo.cFramesDropped)
333 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) cFramesMissed:          %llu", FrameNum, TimingInfo.cFramesMissed)
334 Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "nDisplay SYNC: DWM(%d) ----------------------- DWM END", FrameNum)
```

<a id="sym-800591"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 47 · function

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier(const TMap<FString,FString> & Parameters)
```

AST · строки 47–52

```
48 Инициализирует — : Super(Parameters) , Data(MakePimpl<FData>())
51 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFramePresented_RHIThread().AddRaw(this, &FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented)
```

<a id="sym-800592"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 54 · function

```
FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::~FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier()
```

AST · строки 54–72

```
56 Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFramePresented_RHIThread().RemoveAll(this)
58 Ветка препроцессора — #if WITH_NVAPI
59   Если (bNvLibraryInitialized)
62     Если (Data->NvBarrierClientHandle)
64       Вызывает NvAPI_LeavePresentBarrier(Data->NvBarrierClientHandle)
65       Вызывает NvAPI_DestroyPresentBarrierClient(Data->NvBarrierClientHandle)
69     Вызывает Data->BackBuffers.Empty()
```

<a id="sym-800593"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 74 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST с фрагментами · строки 74–128

```
77 Если (!bNvSyncInitializationCalled)
80   Записывает в bNvSyncInitializedSuccessfully значение InitializePresentBarrier(ViewportRHI)
83   Если (bNvSyncInitializedSuccessfully)
85     Вызывает LogPresentBarrierStats()
90 Если (CVarNvidiaSyncForceLatencyUpdateEveryFrame.GetValueOnAnyThread())
92   Вызывает SetMaximumFrameLatency(ViewportRHI, 1)
96 Если (CfgFrameCompletionLimit != 0 && FrameCompletionCounter < CfgFrameCompletionLimit)
99   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay FrameCompletion)
99   Операция — ;
100   Вызывает WaitForFrameCompletion(ViewportRHI)
103   Если (++FrameCompletionCounter == CfgFrameCompletionLimit)
105     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Disabled completion after %d frames", FrameCompletionCounter)
111 Если (CfgPrePresentAlignmentLimit != 0 && PrePresentAlignmentCounter < CfgPrePresentAlignmentLimit)
114   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PrePresentAlignment)
114   Операция — ;
115   Вызывает SyncOnBarrier()
118   Если (++PrePresentAlignmentCounter == CfgPrePresentAlignmentLimit)
120     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Disabled PrePresent sync after %d frames", PrePresentAlignmentCounter)
127 Возвращает true
```

<a id="sym-800594"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 130 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::InitializePresentBarrier(FRHIViewport * ViewportRHI)
```

AST с фрагментами · строки 130–296

```
133 Записывает в bNvSyncInitializationCalled значение true
136 Если (!bNvLibraryInitialized)
138   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't initialize present barrier because NVIDIA library has not been initialized.")
139   Возвращает false
143 Записывает в Data->D3DDevice значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
144 Вызывает check(Data->D3DDevice)
147 Объявляет — IDXGISwapChain2* DXGISwapChain = static_cast<IDXGISwapChain2*>(ViewportRHI->GetNativeSwapChain());
148 Вызывает check(DXGISwapChain)
150 Если (!Data->D3DDevice || !DXGISwapChain)
152   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't get DX device or swap chain while initializing present barrier sync policy")
153   Возвращает false
157 Вызывает SetMaximumFrameLatency(ViewportRHI, 1)
159 Ветка препроцессора — #if WITH_NVAPI
160   Объявляет — NvAPI_Status NVResult = NVAPI_ERROR;
164   Объявляет — bool bSupported = false;
165   Записывает в NVResult значение NvAPI_D3D12_QueryPresentBarrierSupport(Data->D3DDevice, &bSupported)
166   Если (NVResult != NVAPI_OK || !bSupported)
168     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Present barrier is not supported on current device. Error=%d.", NVResult)
169     Возвращает false
171   Иначе
173     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Present barrier is supported")
179   Записывает в NVResult значение NvAPI_D3D12_CreatePresentBarrierClient(Data->D3DDevice, DXGISwapChain, &Data->NvBarrierClientHandle)
180   Если (NVResult != NVAPI_OK || !Data->NvBarrierClientHandle)
182     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't initialize present barrier client. Error=%d.", NVResult)
183     Возвращает false
185   Иначе
187     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Present barrier client has been initialized")
193   Объявляет — HRESULT HResult = Data->D3DDevice->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(Data->PresentBarrierFence.GetInitReference()));
194   Если (FAILED(HResult))
196     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't create ID3D12Fence instance. Error=%d.", HResult)
197     Возвращает false
199   Иначе
201     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Successfully obtained an instance of ID3D12Fence")
208   Объявляет — DXGI_SWAP_CHAIN_DESC SwapChainDesc;
209   Объявляет — HRESULT HResult = DXGISwapChain->GetDesc(&SwapChainDesc);
210   Если (FAILED(HResult))
212     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't create SwapChain info. Error=%d.", HResult)
213     Возвращает false
217   Объявляет — TArray<ID3D12Resource*> BackBuffersRaw;
218   Вызывает BackBuffersRaw.SetNumZeroed(SwapChainDesc.BufferCount)
219   Вызывает Data->BackBuffers.SetNumZeroed(SwapChainDesc.BufferCount)
220   Цикл — for (uint32 BufferIdx = 0; BufferIdx < SwapChainDesc.BufferCount; ++BufferIdx)
222     Вызывает DXGISwapChain->GetBuffer(BufferIdx, IID_PPV_ARGS(Data->BackBuffers[BufferIdx].GetInitReference()))
223     Записывает в BackBuffersRaw[BufferIdx] значение Data->BackBuffers[BufferIdx]
227   Записывает в NVResult значение NvAPI_D3D12_RegisterPresentBarrierResources(Data->NvBarrierClientHandle, Data->PresentBarrierFence, BackBuffersRaw.GetData(), SwapChainDesc.BufferCount)
228   Если (NVResult != NVAPI_OK)
230     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't register barrier resources. Error=%d.", NVResult)
231     Возвращает false
233   Иначе
235     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Barrier resources have been registered")
241   Если (bCfgPreInitAlignment)
243     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay NVIDIA Sync Init)
243     Операция — ;
249     Вызывает SyncOnBarrier()
252     Вызывает WaitForVBlank(ViewportRHI)
256     Вызывает SyncOnBarrier()
269   Объявляет — NV_JOIN_PRESENT_BARRIER_PARAMS Params = { };
270   Записывает в Params.dwVersion значение NV_JOIN_PRESENT_BARRIER_PARAMS_VER1
271   Записывает в NVResult значение NvAPI_JoinPresentBarrier(Data->NvBarrierClientHandle, &Params)
272   Если (NVResult != NVAPI_OK)
274     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_PB: Couldn't join the barrier. Error=%d.", NVResult)
275     Возвращает false
277   Иначе
279     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Joined the barrier successfully")
284   Если (CfgPostBarrierJoinSleep > 0.f)
286     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PostBarrierJoinSleep)
286     Операция — ;
287     Вызывает FPlatformProcess::SleepNoStats(CfgPostBarrierJoinSleep)
290   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Initialized successfully")
292   Возвращает true
293   Ветка препроцессора — #else
294     Возвращает false
```

<a id="sym-800595"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 298 · function

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::OnFramePresented(bool bNativePresent)
```

AST с фрагментами · строки 298–312

```
301 Если (bCfgPostPresentAlignment)
303   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PostPresentAlignment)
303   Операция — ;
304   Вызывает SyncOnBarrier()
308 Если (CVarNvidiaSyncPrintStatsEveryFrame.GetValueOnAnyThread())
310   Вызывает LogPresentBarrierStats()
```

<a id="sym-800596"></a>

## GetSyncModeName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 316 · function

```
const TCHAR * GetSyncModeName(NV_PRESENT_BARRIER_SYNC_MODE SyncMode)
```

AST · строки 316–343

```
318 Выбор ветви — switch (SyncMode)
320   Ветка PRESENT_BARRIER_NOT_JOINED
322     Возвращает TEXT("PRESENT_BARRIER_NOT_JOINED")
324   Ветка PRESENT_BARRIER_SYNC_CLIENT
328     Возвращает TEXT("PRESENT_BARRIER_SYNC_CLIENT")
330   Ветка PRESENT_BARRIER_SYNC_SYSTEM
333     Возвращает TEXT("PRESENT_BARRIER_SYNC_SYSTEM")
335   Ветка PRESENT_BARRIER_SYNC_CLUSTER
338     Возвращает TEXT("PRESENT_BARRIER_SYNC_CLUSTER")
340   Ветка default
341     Возвращает TEXT("UNKNOWN_STATE")
```

<a id="sym-800597"></a>

## FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaPresentBarrierWindows.cpp, строка 346 · function

```
void FDisplayClusterRenderSyncPolicyNvidiaPresentBarrier::LogPresentBarrierStats()
```

AST · строки 346–370

```
348 Ветка препроцессора — #if WITH_NVAPI
349   Если (bNvLibraryInitialized && bNvSyncInitializedSuccessfully)
351     Объявляет — NV_PRESENT_BARRIER_FRAME_STATISTICS PBStats = { };
352     Записывает в PBStats.dwVersion значение NV_PRESENT_BARRIER_FRAME_STATICS_VER1
354     Объявляет — const NvAPI_Status NVResult = NvAPI_QueryPresentBarrierFrameStatistics(Data->NvBarrierClientHandle, &PBStats);
355     Если (NVResult != NVAPI_OK)
357       Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "NVS_PB: Couldn't obtain present barrier stats")
358       Завершает вызов без значения
361     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_PB: Stats: SyncMode=%ls, PresentCount=%u, PresentInSyncCount=%u, FlipInSyncCount=%u, RefreshCount=%u" , GetSyncModeName(PBStats.SyncMode) , PBStats.PresentCount , PBStats.PresentInSyncCount , PBStats.FlipInSyncCount , PBStats.RefreshCount )
```

<a id="sym-800598"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierWindows.cpp, строка 35 · function

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier(const TMap<FString,FString> & Parameters)
```

AST · строки 35–39

```
36 Инициализирует — : Super(Parameters) , Data(MakePimpl<FData>())
38 Пустое тело функции.
```

<a id="sym-800599"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierWindows.cpp, строка 41 · function

```
FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::~FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier()
```

AST · строки 41–55

```
43 Ветка препроцессора — #if WITH_NVAPI
44   Если (bNvLibraryInitialized)
46     Если (bNvSyncInitializedSuccessfully)
49       Вызывает NvAPI_D3D1x_BindSwapBarrier(Data->D3DDevice, RequestedGroup, 0)
51       Вызывает NvAPI_D3D1x_JoinSwapGroup(Data->D3DDevice, Data->DXGISwapChain, 0, false)
```

<a id="sym-800600"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierWindows.cpp, строка 57 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

AST с фрагментами · строки 57–160

```
60 Если (!bNvSyncInitializationCalled)
63   Записывает в bNvSyncInitializedSuccessfully значение InitializeNvidiaSwapLock(ViewportRHI)
67 Если (!Data->D3DDevice || !Data->DXGISwapChain)
69   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "NVS_SB: Couldn't get DX resources, no swap synchronization will be performed")
71   Возвращает true
75 Если (CVarNvidiaSyncForceLatencyUpdateEveryFrame.GetValueOnAnyThread())
77   Вызывает SetMaximumFrameLatency(ViewportRHI, 1)
81 Если (CfgFrameCompletionLimit != 0 && FrameCompletionCounter < CfgFrameCompletionLimit)
84   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay FrameCompletion)
84   Операция — ;
85   Вызывает WaitForFrameCompletion(ViewportRHI)
88   Если (++FrameCompletionCounter == CfgFrameCompletionLimit)
90     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: Disabled completion after %d frames", FrameCompletionCounter)
96 Если (CfgPrePresentAlignmentLimit != 0 && PrePresentAlignmentCounter < CfgPrePresentAlignmentLimit)
99   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PrePresentAlignment)
99   Операция — ;
100   Вызывает SyncOnBarrier()
103   Если (++PrePresentAlignmentCounter == CfgPrePresentAlignmentLimit)
105     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: Disabled PrePresent sync after %d frames", PrePresentAlignmentCounter)
109 Ветка препроцессора — #if WITH_NVAPI
110   Если (bNvSyncInitializedSuccessfully && Data->D3DDevice && Data->DXGISwapChain)
112     Вызывает UE_LOGF(LogDisplayClusterRenderSync, VeryVerbose, "NVS_SB: presenting the frame with sync...")
115     Объявляет — NvAPI_Status NvApiResult = NVAPI_ERROR;
118     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay NvAPI_D3D1x_Present)
118     Операция — ;
121     Записывает в NvApiResult значение NvAPI_D3D1x_Present(Data->D3DDevice, Data->DXGISwapChain, (UINT)InOutSyncInterval, (UINT)0)
125     Если (NvApiResult == NVAPI_OK)
127       Вызывает GDisplayCluster->GetCallbacks().OnDisplayClusterFramePresented_RHIThread().Broadcast(false)
132     Если (bCfgPostPresentAlignment)
134       Вызывает SyncOnBarrier()
137     Если (NvApiResult != NVAPI_OK)
139       Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "NVS_SB: An error occurred during frame presentation, error code 0x%x", NvApiResult)
141       Возвращает true
145     Вызывает UE_LOGF(LogDisplayClusterRenderSync, VeryVerbose, "NVS_SB: the frame has been presented successfully")
147   Иначе
149     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Warning, "NVS_SB: Can't synchronize frame presentation")
151     Возвращает true
155   Возвращает false
156   Ветка препроцессора — #else
158     Возвращает true
```

<a id="sym-800601"></a>

## FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Synchronization/Windows/DisplayClusterRenderSyncPolicyNvidiaSwapBarrierWindows.cpp, строка 162 · function

```
bool FDisplayClusterRenderSyncPolicyNvidiaSwapBarrier::InitializeNvidiaSwapLock(FRHIViewport * ViewportRHI)
```

AST с фрагментами · строки 162–275

```
164 Записывает в bNvSyncInitializationCalled значение true
165 Ветка препроцессора — #if WITH_NVAPI
168   Записывает в Data->D3DDevice значение nullptr
169   Выбор ветви — switch (RHIGetInterfaceType())
171     Ветка ERHIInterfaceType::D3D12
171       Записывает в Data->D3DDevice значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
171       Выходит из ближайшего цикла или switch — break;
172     Ветка ERHIInterfaceType::D3D11
172       Записывает в Data->D3DDevice значение GetID3D11DynamicRHI()->RHIGetDevice()
172       Выходит из ближайшего цикла или switch — break;
174   Вызывает check(Data->D3DDevice)
177   Записывает в Data->DXGISwapChain значение static_cast<IDXGISwapChain2*>(ViewportRHI->GetNativeSwapChain())
178   Вызывает check(Data->DXGISwapChain)
180   Если (!Data->D3DDevice || !Data->DXGISwapChain)
182     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_SB: Couldn't get DX context data for NVIDIA swap barrier initialization")
183     Возвращает false
187   Вызывает SetMaximumFrameLatency(ViewportRHI, 1)
189   Объявляет — NvU32 MaxGroups = 0;
190   Объявляет — NvU32 MaxBarriers = 0;
193   Объявляет — NvAPI_Status NvApiResult = NvAPI_D3D1x_QueryMaxSwapGroup(Data->D3DDevice, &MaxGroups, &MaxBarriers);
194   Если (NvApiResult != NVAPI_OK)
196     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_SB: Couldn't query group/barrier limits, error code 0x%x", NvApiResult)
197     Возвращает false
201   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: max_groups=%d max_barriers=%d", (int)MaxGroups, (int)MaxBarriers)
202   Если (!(MaxGroups > 0 && MaxBarriers > 0))
204     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_SB: No available groups or barriers")
205     Возвращает false
209   Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString("SyncGroup"), RequestedGroup)
210   Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString("SyncBarrier"), RequestedBarrier)
213   Если (bCfgPreInitAlignment)
215     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay NVIDIA Sync Init)
215     Операция — ;
221     Вызывает SyncOnBarrier()
224     Вызывает WaitForVBlank(ViewportRHI)
228     Вызывает SyncOnBarrier()
239   Записывает в NvApiResult значение NvAPI_D3D1x_JoinSwapGroup(Data->D3DDevice, Data->DXGISwapChain, RequestedGroup, true)
240   Если (NvApiResult != NVAPI_OK)
242     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_SB: Couldn't join swap group %d, error code 0x%x", RequestedGroup, NvApiResult)
243     Возвращает false
245   Иначе
247     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: Successfully joined the swap group %d", RequestedGroup)
251   Записывает в NvApiResult значение NvAPI_D3D1x_BindSwapBarrier(Data->D3DDevice, RequestedGroup, RequestedBarrier)
252   Если (NvApiResult != NVAPI_OK)
254     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Error, "NVS_SB: Couldn't bind group %d to swap barrier %d, error code 0x%x", RequestedGroup, RequestedBarrier, NvApiResult)
255     Возвращает false
257   Иначе
259     Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: Successfully bound group %d to the swap barrier %d", RequestedGroup, RequestedBarrier)
263   Если (CfgPostBarrierJoinSleep > 0.f)
265     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay PostBarrierJoinSleep)
265     Операция — ;
266     Вызывает FPlatformProcess::SleepNoStats(CfgPostBarrierJoinSleep)
269   Вызывает UE_LOGF(LogDisplayClusterRenderSync, Log, "NVS_SB: Initialized successfully")
271   Возвращает true
272   Ветка препроцессора — #else
273     Возвращает false
```

<a id="sym-800602"></a>

## UE::DisplayCluster::Configuration::ImplGetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 50 · function

```
ADisplayClusterRootActor * UE::DisplayCluster::Configuration::ImplGetRootActor(const FDisplayClusterActorRef & InConfigurationRootActorRef)
```

AST · строки 50–54

```
52 Объявляет — AActor* const ActorPtr = InConfigurationRootActorRef.GetOrFindSceneActor();
53 Возвращает IsValid(ActorPtr) ? Cast<ADisplayClusterRootActor>(ActorPtr) : nullptr
```

<a id="sym-800603"></a>

## UE::DisplayCluster::Configuration::ImplIsChangedRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 56 · function

```
bool UE::DisplayCluster::Configuration::ImplIsChangedRootActor(const ADisplayClusterRootActor * InRootActor,FDisplayClusterActorRef & InOutConfigurationRootActorRef)
```

AST · строки 56–70

```
58 Объявляет — const bool bIsDefined = InOutConfigurationRootActorRef.IsDefinedSceneActor();
59 Если (InRootActor == nullptr)
61   Возвращает bIsDefined
64 Если (!bIsDefined || ImplGetRootActor(InOutConfigurationRootActorRef) != InRootActor)
66   Возвращает true
69 Возвращает false
```

<a id="sym-800604"></a>

## UE::DisplayCluster::Configuration::ImplSetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 72 · function

```
void UE::DisplayCluster::Configuration::ImplSetRootActor(const ADisplayClusterRootActor * InRootActor,FDisplayClusterActorRef & InOutConfigurationRootActorRef)
```

AST · строки 72–82

```
74 Если (InRootActor == nullptr)
76   Вызывает InOutConfigurationRootActorRef.ResetSceneActor()
78 Иначе
80   Вызывает InOutConfigurationRootActorRef.SetSceneActor(InRootActor)
```

<a id="sym-800605"></a>

## FDisplayClusterViewportConfiguration::FDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 88 · function

```
FDisplayClusterViewportConfiguration::FDisplayClusterViewportConfiguration()
```

AST · строки 88–90

```
89 Инициализирует — : Proxy(MakeShared<FDisplayClusterViewportConfigurationProxy, ESPMode::ThreadSafe>())
90 Пустое тело функции.
```

<a id="sym-800606"></a>

## FDisplayClusterViewportConfiguration::~FDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 92 · function

```
FDisplayClusterViewportConfiguration::~FDisplayClusterViewportConfiguration()
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-800607"></a>

## FDisplayClusterViewportConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 95 · function

```
void FDisplayClusterViewportConfiguration::Initialize(FDisplayClusterViewportManager & InViewportManager)
```

AST · строки 95–100

```
98 Записывает в ViewportManagerWeakPtr значение InViewportManager.AsShared()
99 Вызывает Proxy->Initialize_GameThread(InViewportManager.GetViewportManagerProxy())
```

<a id="sym-800608"></a>

## FDisplayClusterViewportConfiguration::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 102 · function

```
void FDisplayClusterViewportConfiguration::SetRootActor(const EDisplayClusterRootActorType InRootActorType,const ADisplayClusterRootActor * InRootActor)
```

AST · строки 102–155

```
104 Вызывает check(IsInGameThread())
106 Объявляет — using namespace UE::DisplayCluster::Configuration;
109 Объявляет — EDisplayClusterRootActorType RootActorChanges = (EDisplayClusterRootActorType)0;
110 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Preview) && ImplIsChangedRootActor(InRootActor, PreviewRootActorRef))
112   Вызывает EnumAddFlags(RootActorChanges, EDisplayClusterRootActorType::Preview)
114 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Scene) && ImplIsChangedRootActor(InRootActor, SceneRootActorRef))
116   Вызывает EnumAddFlags(RootActorChanges, EDisplayClusterRootActorType::Scene)
118 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Configuration) && ImplIsChangedRootActor(InRootActor, ConfigurationRootActorRef))
120   Вызывает EnumAddFlags(RootActorChanges, EDisplayClusterRootActorType::Configuration)
124 Если (RootActorChanges != (EDisplayClusterRootActorType)0)
127   Если (IsSceneOpened())
129     Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
131       Вызывает ViewportManager->HandleEndScene()
134       Вызывает ViewportManager->GetViewportManagerPreview().ResetEntireClusterPreviewRendering()
139   Если (EnumHasAnyFlags(RootActorChanges, EDisplayClusterRootActorType::Preview))
141     Вызывает ImplSetRootActor(InRootActor, PreviewRootActorRef)
143   Если (EnumHasAnyFlags(RootActorChanges, EDisplayClusterRootActorType::Scene))
145     Вызывает ImplSetRootActor(InRootActor, SceneRootActorRef)
147   Если (EnumHasAnyFlags(RootActorChanges, EDisplayClusterRootActorType::Configuration))
149     Вызывает ImplSetRootActor(InRootActor, ConfigurationRootActorRef)
154 Вызывает UpdateExclusiveLockOnRootActors()
```

<a id="sym-800609"></a>

## FDisplayClusterViewportConfiguration::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 157 · function

```
ADisplayClusterRootActor * FDisplayClusterViewportConfiguration::GetRootActor(const EDisplayClusterRootActorType InRootActorType) const
```

AST · строки 157–195

```
159 Объявляет — using namespace UE::DisplayCluster::Configuration;
161 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Preview))
163   Если (ADisplayClusterRootActor* OutRootActor = ImplGetRootActor(PreviewRootActorRef))
166     Вызывает UpdateExclusiveLockOnRootActors()
168     Возвращает OutRootActor
172 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Scene))
174   Если (ADisplayClusterRootActor* OutRootActor = ImplGetRootActor(SceneRootActorRef))
177     Вызывает UpdateExclusiveLockOnRootActors()
179     Возвращает OutRootActor
183 Если (EnumHasAnyFlags(InRootActorType, EDisplayClusterRootActorType::Configuration))
185   Если (ADisplayClusterRootActor* OutRootActor = ImplGetRootActor(ConfigurationRootActorRef))
188     Вызывает UpdateExclusiveLockOnRootActors()
190     Возвращает OutRootActor
194 Возвращает nullptr
```

<a id="sym-800610"></a>

## FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActorsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 197 · function

```
void FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActorsImpl(const bool bExclusivelyLocked) const
```

AST · строки 197–248

```
199 Объявляет — FDisplayClusterViewportManager* ViewportManagerPtr = GetViewportManagerImpl();
200 Если (!ViewportManagerPtr)
202   Завершает вызов без значения
205 Объявляет — const TSet<ADisplayClusterRootActor*> CurrentActors = GatherRootActorsImpl();
206 Объявляет — bool bNeedsUpdate = CurrentActors.Num() != LockedRootActorsCache.Num();
209 Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& CachedIt : LockedRootActorsCache)
211   Объявляет — ADisplayClusterRootActor* CachedRootActorIt = CachedIt.Get();
212   Если (CachedRootActorIt && CurrentActors.Contains(CachedRootActorIt))
214     Переходит к следующей итерации — continue;
217   Записывает в bNeedsUpdate значение true
219   Если (CachedRootActorIt)
222     Вызывает CachedIt->RemoveRootActorExclusiveLockOwner(ViewportManagerPtr->ToSharedRef())
226 Если (!bNeedsUpdate && bExclusivelyLocked)
229   Завершает вызов без значения
232 Вызывает LockedRootActorsCache.Reset()
234 Перебор — for (ADisplayClusterRootActor* RootActorIt : CurrentActors)
236   Если (bExclusivelyLocked)
239     Вызывает RootActorIt->AddRootActorExclusiveLockOwner(ViewportManagerPtr->ToSharedRef())
240     Вызывает LockedRootActorsCache.Add(RootActorIt)
242   Иначе
245     Вызывает RootActorIt->RemoveRootActorExclusiveLockOwner(ViewportManagerPtr->ToSharedRef())
```

<a id="sym-800611"></a>

## FDisplayClusterViewportConfiguration::GatherRootActorsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 250 · function

```
TSet<ADisplayClusterRootActor * > FDisplayClusterViewportConfiguration::GatherRootActorsImpl() const
```

AST · строки 250–271

```
252 Объявляет — using namespace UE::DisplayCluster::Configuration;
256 Объявляет — TSet<ADisplayClusterRootActor*> ReferencedRootActors;
257 Если (ADisplayClusterRootActor* RootActorPtr = ImplGetRootActor(PreviewRootActorRef))
259   Вызывает ReferencedRootActors.Add(RootActorPtr)
261 Если (ADisplayClusterRootActor* RootActorPtr = ImplGetRootActor(SceneRootActorRef))
263   Вызывает ReferencedRootActors.Add(RootActorPtr)
265 Если (ADisplayClusterRootActor* RootActorPtr = ImplGetRootActor(ConfigurationRootActorRef))
267   Вызывает ReferencedRootActors.Add(RootActorPtr)
270 Возвращает ReferencedRootActors
```

<a id="sym-800612"></a>

## FDisplayClusterViewportConfiguration::GetRootActorName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 273 · function

```
FString FDisplayClusterViewportConfiguration::GetRootActorName() const
```

AST · строки 273–281

```
275 Если (ADisplayClusterRootActor* RootActor = GetRootActor(EDisplayClusterRootActorType::Scene))
277   Возвращает RootActor->GetName()
280 Возвращает FString()
```

<a id="sym-800613"></a>

## FDisplayClusterViewportConfiguration::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 283 · function

```
void FDisplayClusterViewportConfiguration::OnHandleStartScene()
```

Выполняет присваивание bCurrentSceneActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–286

```
285 Записывает в bCurrentSceneActive значение true
```

<a id="sym-800614"></a>

## FDisplayClusterViewportConfiguration::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 288 · function

```
void FDisplayClusterViewportConfiguration::OnHandleEndScene()
```

AST · строки 288–295

```
290 Записывает в bCurrentSceneActive значение false
291 Вызывает MarkCurrentRenderFrameViewportsOutOfDate()
294 Вызывает CurrentWorldRef.Reset()
```

<a id="sym-800615"></a>

## FDisplayClusterViewportConfiguration::SetCurrentWorldImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 297 · function

```
void FDisplayClusterViewportConfiguration::SetCurrentWorldImpl(const UWorld * InWorld)
```

AST · строки 297–312

```
299 Если (GetCurrentWorld() != InWorld)
301   Если (IsSceneOpened())
303     Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
305       Вызывает ViewportManager->HandleEndScene()
310   Записывает в CurrentWorldRef значение (UWorld*)InWorld
```

<a id="sym-800616"></a>

## FDisplayClusterViewportConfiguration::GetCurrentWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 314 · function

```
UWorld * FDisplayClusterViewportConfiguration::GetCurrentWorld() const
```

AST · строки 314–324

```
316 Вызывает check(IsInGameThread())
318 Если (!CurrentWorldRef.IsValid() || CurrentWorldRef.IsStale())
320   Возвращает nullptr
323 Возвращает CurrentWorldRef.Get()
```

<a id="sym-800617"></a>

## FDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 326 · function

```
float FDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds(const EDisplayClusterRootActorType InRootActorType) const
```

AST · строки 326–334

```
328 Если (ADisplayClusterRootActor* RootActor = GetRootActor(InRootActorType))
330   Возвращает RootActor->GetWorldDeltaSeconds()
333 Возвращает 0.0f
```

<a id="sym-800618"></a>

## FDisplayClusterViewportConfiguration::GetConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 336 · function

```
const UDisplayClusterConfigurationData * FDisplayClusterViewportConfiguration::GetConfigurationData() const
```

AST · строки 336–341

```
338 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = GetRootActor(EDisplayClusterRootActorType::Configuration);
340 Возвращает ConfigurationRootActor ? ConfigurationRootActor->GetConfigData() : nullptr
```

<a id="sym-800619"></a>

## FDisplayClusterViewportConfiguration::GetStageSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 343 · function

```
const FDisplayClusterConfigurationICVFX_StageSettings * FDisplayClusterViewportConfiguration::GetStageSettings() const
```

AST · строки 343–351

```
345 Если (const UDisplayClusterConfigurationData* ConfigurationData = GetConfigurationData())
347   Возвращает &ConfigurationData->StageSettings
350 Возвращает nullptr
```

<a id="sym-800620"></a>

## FDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 353 · function

```
const FDisplayClusterConfigurationRenderFrame * FDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings() const
```

AST · строки 353–361

```
355 Если (const UDisplayClusterConfigurationData* ConfigurationData = GetConfigurationData())
357   Возвращает &ConfigurationData->RenderFrameSettings
360 Возвращает nullptr
```

<a id="sym-800621"></a>

## FDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 363 · function

```
bool FDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType(const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2,const EWorldType::Type InWorldType3) const
```

AST · строки 363–373

```
365 Если (UWorld* CurrentWorld = GetCurrentWorld())
367   Возвращает (CurrentWorld->WorldType == InWorldType1 && InWorldType1 != EWorldType::None) || (CurrentWorld->WorldType == InWorldType2 && InWorldType2 != EWorldType::None) || (CurrentWorld->WorldType == InWorldType3 && InWorldType3 != EWorldType::None)
372 Возвращает false
```

<a id="sym-800622"></a>

## FDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 375 · function

```
bool FDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType(const EDisplayClusterRootActorType InRootActorType,const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2,const EWorldType::Type InWorldType3) const
```

AST · строки 375–388

```
377 Если (ADisplayClusterRootActor* RootActor = GetRootActor(InRootActorType))
379   Если (UWorld* CurrentWorld = RootActor->GetWorld())
381     Возвращает (CurrentWorld->WorldType == InWorldType1 && InWorldType1 != EWorldType::None) || (CurrentWorld->WorldType == InWorldType2 && InWorldType2 != EWorldType::None) || (CurrentWorld->WorldType == InWorldType3 && InWorldType3 != EWorldType::None)
387 Возвращает false
```

<a id="sym-800623"></a>

## FDisplayClusterViewportConfiguration::GetWorldToMeters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 390 · function

```
const float FDisplayClusterViewportConfiguration::GetWorldToMeters() const
```

AST · строки 390–403

```
393 Объявляет — float OutWorldToMeters = 100.f;
394 Если (UWorld* World = GetCurrentWorld())
396   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
398     Записывает в OutWorldToMeters значение WorldSettings->WorldToMeters
402 Возвращает OutWorldToMeters
```

<a id="sym-800624"></a>

## FDisplayClusterViewportConfiguration::GetRenderModeForPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 405 · function

```
EDisplayClusterRenderFrameMode FDisplayClusterViewportConfiguration::GetRenderModeForPIE() const
```

AST · строки 405–425

```
407 Ветка препроцессора — #if WITH_EDITOR
408   Если (ADisplayClusterRootActor* PreviewRootActor = GetRootActor(EDisplayClusterRootActorType::Preview))
410     Выбор ветви — switch (PreviewRootActor->RenderMode)
412       Ветка EDisplayClusterConfigurationRenderMode::SideBySide
413         Возвращает EDisplayClusterRenderFrameMode::PIE_SideBySide
415       Ветка EDisplayClusterConfigurationRenderMode::TopBottom
416         Возвращает EDisplayClusterRenderFrameMode::PIE_TopBottom
418       Ветка default
419         Выходит из ближайшего цикла или switch — break;
424 Возвращает EDisplayClusterRenderFrameMode::PIE_Mono
```

<a id="sym-800625"></a>

## FDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 427 · function

```
bool FDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked() const
```

AST · строки 427–453

```
429 Ветка препроцессора — #if WITH_EDITOR
432   Если (ADisplayClusterRootActor* SceneRootActor = GetRootActor(EDisplayClusterRootActorType::Scene))
435     Если (SceneRootActor->IsRootActorExclusivelyLocked())
437       Возвращает true
443 Выбор ветви — switch (RenderFrameSettings.RenderMode)
445   Ветка EDisplayClusterRenderFrameMode::MRG_Mono
446   Ветка EDisplayClusterRenderFrameMode::MRG_Stereo
447   Ветка EDisplayClusterRenderFrameMode::MRQ_Mono
448   Ветка EDisplayClusterRenderFrameMode::MRQ_Stereo
449     Возвращает true
452 Возвращает false
```

<a id="sym-800626"></a>

## FDisplayClusterViewportConfiguration::IsMediaAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 455 · function

```
bool FDisplayClusterViewportConfiguration::IsMediaAvailable() const
```

AST · строки 455–467

```
458 Если (IsPreviewRendering())
460   Возвращает false
464 Объявляет — const bool bIsClusterMode = GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster;
466 Возвращает bIsClusterMode
```

<a id="sym-800627"></a>

## FDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 469 · function

```
bool FDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen() const
```

AST · строки 469–481

```
472 Если (IsPreviewRendering())
474   Возвращает RenderFrameSettings.CurrentNode.bRenderHeadless
478 Объявляет — static const bool bIsRenderingOffscreen = FParse::Param(FCommandLine::Get(), TEXT("RenderOffscreen"));
480 Возвращает bIsRenderingOffscreen
```

<a id="sym-800628"></a>

## FDisplayClusterViewportConfiguration::ShouldOptimizeOutOffscreenNodeResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 483 · function

```
bool FDisplayClusterViewportConfiguration::ShouldOptimizeOutOffscreenNodeResources() const
```

AST · строки 483–488

```
485 Возвращает GDisplayClusterOptimizeResourcesOnOffscreenNodes // Exception: DCRA preview should ignore off-screen node optimizations. && !IsPreviewRendering()
```

<a id="sym-800629"></a>

## FDisplayClusterViewportConfiguration::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 490 · function

```
IDisplayClusterViewportManager * FDisplayClusterViewportConfiguration::GetViewportManager() const
```

Возвращает результат GetViewportManagerImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает GetViewportManagerImpl()
```

<a id="sym-800630"></a>

## FDisplayClusterViewportConfiguration::ReleaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 495 · function

```
void FDisplayClusterViewportConfiguration::ReleaseConfiguration()
```

AST · строки 495–504

```
497 Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
499   Вызывает ViewportManager->HandleEndScene()
500   Вызывает ViewportManager->ReleaseAllResources()
503 Записывает в RenderFrameSettings значение FDisplayClusterRenderFrameSettings()
```

<a id="sym-800631"></a>

## FDisplayClusterViewportConfiguration::ImplUpdateConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 506 · function

```
bool FDisplayClusterViewportConfiguration::ImplUpdateConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const FString & InClusterNodeId,const TArray<FString> * InViewportNames,const uint32 * InFrameNumberOverride)
```

AST · строки 506–601

```
513 Вызывает check(IsInGameThread())
515 Если (InViewportNames == nullptr && InClusterNodeId.IsEmpty())
518   Возвращает false
521 Если (InRenderMode == EDisplayClusterRenderFrameMode::Unknown)
524   Возвращает false
527 Объявляет — FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl();
528 Если (!InWorld || !ViewportManager)
531   Возвращает false
535 Если (!FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::UpdateRenderFrameConfiguration(InRenderMode, InClusterNodeId, *this))
537   Возвращает false
541 Если (InFrameNumberOverride)
543   Записывает в RenderFrameSettings.FrameNumberOverride значение *InFrameNumberOverride
545 Иначе
548   Вызывает RenderFrameSettings.FrameNumberOverride.Reset()
552 Вызывает SetCurrentWorldImpl(InWorld)
554 Объявляет — FDisplayClusterViewportConfiguration_ViewportManager ConfigurationViewportManager(*this);
555 Объявляет — FDisplayClusterViewportConfiguration_Postprocess ConfigurationPostprocess(*this);
556 Объявляет — FDisplayClusterViewportConfiguration_ProjectionPolicy ConfigurationProjectionPolicy(*this);
557 Объявляет — FDisplayClusterViewportConfiguration_ICVFX ConfigurationICVFX(*this);
558 Объявляет — FDisplayClusterViewportConfiguration_Tile ConfigurationTile(*this);
560 Если (InViewportNames)
562   Вызывает ConfigurationViewportManager.UpdateCustomViewports(*InViewportNames)
564 Иначе
566   Вызывает ConfigurationViewportManager.UpdateClusterNodeViewports(InClusterNodeId)
569 Вызывает ConfigurationICVFX.Update()
570 Вызывает ConfigurationProjectionPolicy.Update()
571 Вызывает ConfigurationICVFX.PostUpdate()
573 Вызывает ImplUpdateConfigurationVisibility()
577 Вызывает ConfigurationTile.Update()
580 Если (!IsSceneOpened())
583   Вызывает ViewportManager->HandleStartScene()
586 Если (!InViewportNames)
589   Вызывает ConfigurationPostprocess.UpdateClusterNodePostProcess(InClusterNodeId)
592 Вызывает FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::PostUpdateRenderFrameConfiguration(*this)
595 Если (const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = GetStageSettings())
597   Вызывает ViewportManager->AutoExposure->ApplyAutoExposureSettings(StageSettings->AutoExposureSettings)
600 Возвращает true
```

<a id="sym-800632"></a>

## FDisplayClusterViewportConfiguration::ImplUpdateConfigurationVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 603 · function

```
void FDisplayClusterViewportConfiguration::ImplUpdateConfigurationVisibility()
```

AST · строки 603–612

```
605 Вызывает RootActorHidePrimitivesList.Reset()
608 Если (ADisplayClusterRootActor* SceneRootActor = GetRootActor(EDisplayClusterRootActorType::Scene))
610   Вызывает SceneRootActor->GetHiddenInGamePrimitives(RootActorHidePrimitivesList)
```

<a id="sym-800633"></a>

## FDisplayClusterViewportConfiguration::BuildViewportName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 614 · function

```
FString FDisplayClusterViewportConfiguration::BuildViewportName(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos)
```

AST · строки 614–692

```
620 Объявляет — FString UniqueName = InViewportBaseId;
623 Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole))
625   Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_InnerFrustum))
627     Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_incamera"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
629   Иначе
629     Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_ChromaKey))
631       Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_chromakey"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
633     Иначе
633       Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_LightCard))
635         Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_LightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum))
637           Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_lightcard_under"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
640         Иначе
640           Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_LightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum))
642             Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_lightcard_over"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
644           Иначе
646             Вызывает check(false)
648             Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_lightcard_invalid"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
651       Иначе
651         Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_UVLightCard))
653           Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_UVLightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum))
655             Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_uvlightcard_under"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
657           Иначе
657             Если (EnumHasAllFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_UVLightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum))
659               Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_uvlightcard_over"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
661             Иначе
663               Вызывает check(false)
665               Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_uvlightcard_invalid"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
668         Иначе
670           Вызывает check(false)
672           Записывает в UniqueName значение FString::Printf(TEXT("%s_icvfx_%s_invalid"), *RenderFrameSettings.CurrentNode.Id, *InViewportBaseId)
677 Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::TileViewport))
679   Если (!InOptTilePos)
681     Вызывает check(false)
683     Возвращает FString::Printf(TEXT("%s_tile_invalid"), *UniqueName)
685   Иначе
687     Возвращает FString::Printf(TEXT("%s_tile_%d_%d"), *UniqueName, InOptTilePos->X, InOptTilePos->Y)
691 Возвращает UniqueName
```

<a id="sym-800634"></a>

## FDisplayClusterViewportConfiguration::CreateProjectionPolicy_ICVFXViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 694 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfiguration::CreateProjectionPolicy_ICVFXViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags)
```

AST · строки 694–734

```
698 Если (!EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole) || EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::TileViewport))
702   Возвращает nullptr
705 Объявляет — const FString& ClusterNodeId = GetClusterNodeId();
706 Если (ClusterNodeId.IsEmpty())
709   Возвращает nullptr
712 Объявляет — FDisplayClusterConfigurationProjection ProjectionPolicyConfig;
716 Записывает в ProjectionPolicyConfig.Type значение EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_InnerFrustum) ? DisplayClusterProjectionStrings::projection::Camera : DisplayClusterProjectionStrings::projection::Link
720 Объявляет — const FString ProjectionPolicyId = BuildViewportName(InViewportBaseId, InViewportFlags);
723 Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& NewProjectionPolicy = FDisplayClusterViewportManager::CreateProjectionPolicy(ProjectionPolicyId, &ProjectionPolicyConfig);
726 Если (!NewProjectionPolicy.IsValid())
728   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Can't create ICVFX projection policy '%ls' for node '%ls'.", *ProjectionPolicyId, *ClusterNodeId)
730   Возвращает nullptr
733 Возвращает NewProjectionPolicy
```

<a id="sym-800635"></a>

## FDisplayClusterViewportConfiguration::CreateProjectionPolicy_TileViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 736 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfiguration::CreateProjectionPolicy_TileViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint & InTilePos)
```

AST · строки 736–773

```
741 Если (!EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::TileViewport))
744   Возвращает nullptr
747 Объявляет — const FString& ClusterNodeId = GetClusterNodeId();
748 Если (ClusterNodeId.IsEmpty())
751   Возвращает nullptr
754 Объявляет — FDisplayClusterConfigurationProjection ProjectionPolicyConfig;
757 Записывает в ProjectionPolicyConfig.Type значение DisplayClusterProjectionStrings::projection::Link
759 Объявляет — const FString ProjectionPolicyId = BuildViewportName(InViewportBaseId, InViewportFlags, &InTilePos);
762 Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& NewProjectionPolicy = FDisplayClusterViewportManager::CreateProjectionPolicy(ProjectionPolicyId, &ProjectionPolicyConfig);
765 Если (!NewProjectionPolicy.IsValid())
767   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Can't create Tile viewport projection policy '%ls' for node '%ls'.", *ProjectionPolicyId, *ClusterNodeId)
769   Возвращает nullptr
772 Возвращает NewProjectionPolicy
```

<a id="sym-800636"></a>

## FDisplayClusterViewportConfiguration::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 775 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfiguration::CreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos)
```

AST · строки 775–793

```
781 Если (!InProjectionPolicy.IsValid())
783   Возвращает nullptr
786 Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
789   Возвращает ViewportManager->ImplCreateViewport(InViewportBaseId, InProjectionPolicy, InViewportFlags, InOptTilePos).Get()
792 Возвращает nullptr
```

<a id="sym-800637"></a>

## FDisplayClusterViewportConfiguration::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.cpp, строка 795 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfiguration::FindViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos) const
```

AST · строки 795–812

```
800 Если (InViewportBaseId.IsEmpty())
803   Возвращает nullptr
806 Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
808   Возвращает ViewportManager->ImplFindViewport(InViewportBaseId, InViewportFlags, InOptTilePos).Get()
811 Возвращает nullptr
```

<a id="sym-800638"></a>

## FDisplayClusterViewportConfiguration::FDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 31 · prototype

```
FDisplayClusterViewportConfiguration::FDisplayClusterViewportConfiguration()
```

[Разбор связанной реализации](symbols-0801.md#sym-800605)

<a id="sym-800639"></a>

## FDisplayClusterViewportConfiguration::~FDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 32 · prototype

```
FDisplayClusterViewportConfiguration::~FDisplayClusterViewportConfiguration()
```

[Разбор связанной реализации](symbols-0801.md#sym-800606)

<a id="sym-800640"></a>

## FDisplayClusterViewportConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 34 · prototype

```
void FDisplayClusterViewportConfiguration::Initialize(FDisplayClusterViewportManager & InViewportManager)
```

[Разбор связанной реализации](symbols-0801.md#sym-800607)

<a id="sym-800641"></a>

## FDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActors

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 38 · function

```
void FDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActors(const bool bLocked)
```

Передаёт управление SetExclusiveLockOnRootActorsImpl с аргументами bLocked. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает SetExclusiveLockOnRootActorsImpl(bLocked)
```

<a id="sym-800642"></a>

## FDisplayClusterViewportConfiguration::IsRootActorLockedByThis

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 39 · function

```
bool FDisplayClusterViewportConfiguration::IsRootActorLockedByThis(const ADisplayClusterRootActor * InRootActor) const
```

Возвращает результат IsRootActorLockedByThisImpl с аргументами InRootActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает IsRootActorLockedByThisImpl(InRootActor)
```

<a id="sym-800643"></a>

## FDisplayClusterViewportConfiguration::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 41 · prototype

```
void FDisplayClusterViewportConfiguration::SetRootActor(const EDisplayClusterRootActorType InRootActorType,const ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0801.md#sym-800608)

<a id="sym-800644"></a>

## FDisplayClusterViewportConfiguration::SetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 43 · function

```
void FDisplayClusterViewportConfiguration::SetPreviewSettings(const FDisplayClusterViewport_PreviewSettings & InPreviewSettings)
```

Выполняет присваивание RenderFrameSettings.PreviewSettings из InPreviewSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в RenderFrameSettings.PreviewSettings значение InPreviewSettings
```

<a id="sym-800645"></a>

## FDisplayClusterViewportConfiguration::GetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 48 · function

```
const FDisplayClusterViewport_PreviewSettings & FDisplayClusterViewportConfiguration::GetPreviewSettings() const
```

Границы Ctags · строки 48–51

```
50 Возвращает RenderFrameSettings.PreviewSettings
```

<a id="sym-800646"></a>

## FDisplayClusterViewportConfiguration::SetExternalOverscan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 53 · function

```
void FDisplayClusterViewportConfiguration::SetExternalOverscan(bool bInEnable,const float * InOverscanOverride=nullptr)
```

AST · строки 53–57

```
55 Записывает в RenderFrameSettings.bUseExternalOverscan значение bInEnable
56 Записывает в RenderFrameSettings.ExternalOverscanOverride значение InOverscanOverride ? TOptional<float>(*InOverscanOverride) : TOptional<float>()
```

<a id="sym-800647"></a>

## FDisplayClusterViewportConfiguration::SetRenderResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 59 · function

```
void FDisplayClusterViewportConfiguration::SetRenderResolutionScale(const float InScale)
```

AST · строки 59–62

```
61 Записывает в RenderFrameSettings.RenderResolutionScale значение FMath::Clamp(InScale, 0.f, 1.f)
```

<a id="sym-800648"></a>

## FDisplayClusterViewportConfiguration::UpdateConfigurationForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 64 · function

```
bool FDisplayClusterViewportConfiguration::UpdateConfigurationForClusterNode(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const FString & InClusterNodeId,const uint32 * InFrameNumberOverride=nullptr)
```

Возвращает результат ImplUpdateConfiguration с аргументами InRenderMode, InWorld, InClusterNodeId, nullptr, InFrameNumberOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ImplUpdateConfiguration(InRenderMode, InWorld, InClusterNodeId, nullptr, InFrameNumberOverride)
```

<a id="sym-800649"></a>

## FDisplayClusterViewportConfiguration::UpdateConfigurationForViewportsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 69 · function

```
bool FDisplayClusterViewportConfiguration::UpdateConfigurationForViewportsList(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const TArray<FString> & InViewportNames,const uint32 * InFrameNumberOverride=nullptr)
```

AST · строки 69–72

```
71 Возвращает ImplUpdateConfiguration(InRenderMode, InWorld, TEXT(""), &InViewportNames, InFrameNumberOverride)
```

<a id="sym-800650"></a>

## FDisplayClusterViewportConfiguration::ReleaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 74 · prototype

```
void FDisplayClusterViewportConfiguration::ReleaseConfiguration()
```

[Разбор связанной реализации](symbols-0801.md#sym-800630)

<a id="sym-800651"></a>

## FDisplayClusterViewportConfiguration::GetCurrentWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 76 · prototype

```
UWorld * FDisplayClusterViewportConfiguration::GetCurrentWorld() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800616)

<a id="sym-800652"></a>

## FDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 77 · prototype

```
float FDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds(const EDisplayClusterRootActorType InRootActorType=EDisplayClusterRootActorType::Scene) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800617)

<a id="sym-800653"></a>

## FDisplayClusterViewportConfiguration::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 78 · prototype

```
ADisplayClusterRootActor * FDisplayClusterViewportConfiguration::GetRootActor(const EDisplayClusterRootActorType InRootActorType) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800609)

<a id="sym-800654"></a>

## FDisplayClusterViewportConfiguration::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 79 · prototype

```
IDisplayClusterViewportManager * FDisplayClusterViewportConfiguration::GetViewportManager() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800629)

<a id="sym-800655"></a>

## FDisplayClusterViewportConfiguration::GetConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 80 · prototype

```
const UDisplayClusterConfigurationData * FDisplayClusterViewportConfiguration::GetConfigurationData() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800618)

<a id="sym-800656"></a>

## FDisplayClusterViewportConfiguration::GetStageSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 81 · prototype

```
const FDisplayClusterConfigurationICVFX_StageSettings * FDisplayClusterViewportConfiguration::GetStageSettings() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800619)

<a id="sym-800657"></a>

## FDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 82 · prototype

```
const FDisplayClusterConfigurationRenderFrame * FDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800620)

<a id="sym-800658"></a>

## FDisplayClusterViewportConfiguration::GetRenderModeForPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 84 · prototype

```
EDisplayClusterRenderFrameMode FDisplayClusterViewportConfiguration::GetRenderModeForPIE() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800624)

<a id="sym-800659"></a>

## FDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 85 · prototype

```
bool FDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType(const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2=EWorldType::None,const EWorldType::Type InWorldType3=EWorldType::None) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800621)

<a id="sym-800660"></a>

## FDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 86 · prototype

```
bool FDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType(const EDisplayClusterRootActorType InRootActorType,const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2=EWorldType::None,const EWorldType::Type InWorldType3=EWorldType::None) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800622)

<a id="sym-800661"></a>

## FDisplayClusterViewportConfiguration::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 88 · function

```
const IDisplayClusterViewportConfigurationProxy & FDisplayClusterViewportConfiguration::GetProxy() const
```

Границы Ctags · строки 88–91

```
90 Возвращает *Proxy
```

<a id="sym-800662"></a>

## FDisplayClusterViewportConfiguration::IsSceneOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 93 · function

```
bool FDisplayClusterViewportConfiguration::IsSceneOpened() const
```

AST · строки 93–96

```
95 Возвращает bCurrentSceneActive && GetCurrentWorld()
```

<a id="sym-800663"></a>

## FDisplayClusterViewportConfiguration::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 98 · function

```
bool FDisplayClusterViewportConfiguration::IsICVFXEnabled() const
```

Возвращает результат RenderFrameSettings.IsICVFXEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает RenderFrameSettings.IsICVFXEnabled()
```

<a id="sym-800664"></a>

## FDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 103 · prototype

```
bool FDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800627)

<a id="sym-800665"></a>

## FDisplayClusterViewportConfiguration::IsMediaAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 104 · prototype

```
bool FDisplayClusterViewportConfiguration::IsMediaAvailable() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800626)

<a id="sym-800666"></a>

## FDisplayClusterViewportConfiguration::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 106 · function

```
const FString & FDisplayClusterViewportConfiguration::GetClusterNodeId() const
```

Границы Ctags · строки 106–109

```
108 Возвращает RenderFrameSettings.CurrentNode.Id
```

<a id="sym-800667"></a>

## FDisplayClusterViewportConfiguration::IsPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 111 · function

```
bool FDisplayClusterViewportConfiguration::IsPreviewRendering() const
```

Возвращает результат RenderFrameSettings.IsPreviewRendering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает RenderFrameSettings.IsPreviewRendering()
```

<a id="sym-800668"></a>

## FDisplayClusterViewportConfiguration::IsClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 116 · function

```
bool FDisplayClusterViewportConfiguration::IsClusterRendering() const
```

Возвращает результат RenderFrameSettings.IsClusterRendering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает RenderFrameSettings.IsClusterRendering()
```

<a id="sym-800669"></a>

## FDisplayClusterViewportConfiguration::IsMoviePipelineRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 121 · function

```
bool FDisplayClusterViewportConfiguration::IsMoviePipelineRendering() const
```

AST · строки 121–136

```
123 Выбор ветви — switch (RenderFrameSettings.RenderMode)
125   Ветка EDisplayClusterRenderFrameMode::MRQ_Mono
126   Ветка EDisplayClusterRenderFrameMode::MRG_Mono
127   Ветка EDisplayClusterRenderFrameMode::MRQ_Stereo
128   Ветка EDisplayClusterRenderFrameMode::MRG_Stereo
129     Возвращает true
131   Ветка default
132     Выходит из ближайшего цикла или switch — break;
135 Возвращает false
```

<a id="sym-800670"></a>

## FDisplayClusterViewportConfiguration::IsTechvisEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 138 · function

```
bool FDisplayClusterViewportConfiguration::IsTechvisEnabled() const
```

Возвращает результат RenderFrameSettings.IsTechvisEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает RenderFrameSettings.IsTechvisEnabled()
```

<a id="sym-800671"></a>

## FDisplayClusterViewportConfiguration::IsPreviewInGameEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 143 · function

```
bool FDisplayClusterViewportConfiguration::IsPreviewInGameEnabled() const
```

Возвращает результат RenderFrameSettings.IsPreviewInGameEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает RenderFrameSettings.IsPreviewInGameEnabled()
```

<a id="sym-800672"></a>

## FDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 148 · prototype

```
bool FDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800625)

<a id="sym-800673"></a>

## FDisplayClusterViewportConfiguration::GetWorldToMeters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 150 · prototype

```
const float FDisplayClusterViewportConfiguration::GetWorldToMeters() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800623)

<a id="sym-800674"></a>

## FDisplayClusterViewportConfiguration::GetViewPerViewportAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 152 · function

```
int32 FDisplayClusterViewportConfiguration::GetViewPerViewportAmount() const
```

Возвращает результат RenderFrameSettings.GetViewPerViewportAmount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает RenderFrameSettings.GetViewPerViewportAmount()
```

<a id="sym-800675"></a>

## FDisplayClusterViewportConfiguration::BuildViewportName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 173 · prototype

```
FString FDisplayClusterViewportConfiguration::BuildViewportName(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800633)

Комментарий исходника

```
Builds a viewport name that is unique within the cluster.

The name is composed from the current cluster node ID(from this configuration),
the base viewport ID, the viewport usage type, and optionally a tile position
to disambiguate tiled viewports.

@param InViewportBaseId Base viewport identifier.
@param InViewportFlags  Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InOptTilePos     Optional parameter for tile viewport position

@return A viewport name string unique within the cluster.
```

<a id="sym-800676"></a>

## FDisplayClusterViewportConfiguration::CreateProjectionPolicy_ICVFXViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 186 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfiguration::CreateProjectionPolicy_ICVFXViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags)
```

[Разбор связанной реализации](symbols-0801.md#sym-800634)

Комментарий исходника

```
Creates a projection policy instance with type "link" or "camera" for ICVFX viewport.

@param InViewportBaseId The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags  Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).

@return A thread-safe shared pointer to the created projection policy.
```

<a id="sym-800677"></a>

## FDisplayClusterViewportConfiguration::CreateProjectionPolicy_TileViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 199 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfiguration::CreateProjectionPolicy_TileViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint & InTilePos)
```

[Разбор связанной реализации](symbols-0801.md#sym-800635)

Комментарий исходника

```
Creates a projection policy instance with type "link" for Tile viewport.

@param InViewportBaseId The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags  Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InTilePos        Tile viewport position

@return A thread-safe shared pointer to the created projection policy.
```

<a id="sym-800678"></a>

## FDisplayClusterViewportConfiguration::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 214 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfiguration::CreateViewport(const FString & InViewportBaseId,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const EDisplayClusterViewportFlags InViewportFlags,const FIntPoint * InOptTilePos=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800636)

Комментарий исходника

```
Creates and initializes a new nDisplay viewport.

@param InViewportBaseId   The base viewport identifier (before ICVFX unique naming).
@param InProjectionPolicy Projection policy assigned to the viewport
@param InViewportFlags    Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InOptTilePos       Optional parameter for tile viewport position

@return A raw pointer to the created FDisplayClusterViewport or nullptr in case of failure.
```

<a id="sym-800679"></a>

## FDisplayClusterViewportConfiguration::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 230 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfiguration::FindViewport(const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags=EDisplayClusterViewportFlags::None,const FIntPoint * InOptTilePos=nullptr) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800637)

Комментарий исходника

```
Finds a viewport instance by identifier and usage type.

@param InViewportBaseId The base viewport identifier (before ICVFX unique naming).
@param InViewportFlags  Usage flags of the viewport (e.g. InCamera/LightCard/Tile, etc.).
@param InOptTilePos     Optional parameter for tile viewport position

@return A pointer to the matching FDisplayClusterViewport,
        or nullptr if no viewport matches the given criteria.
```

<a id="sym-800680"></a>

## FDisplayClusterViewportConfiguration::GetViewportManagerImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 237 · function

```
FDisplayClusterViewportManager * FDisplayClusterViewportConfiguration::GetViewportManagerImpl() const
```

AST · строки 237–240

```
239 Возвращает ViewportManagerWeakPtr.IsValid() ? ViewportManagerWeakPtr.Pin().Get() : nullptr
```

<a id="sym-800681"></a>

## FDisplayClusterViewportConfiguration::GetRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 243 · function

```
const FDisplayClusterRenderFrameSettings & FDisplayClusterViewportConfiguration::GetRenderFrameSettings() const
```

Границы Ctags · строки 243–248

```
245 Вызывает check(IsInGameThread())
247 Возвращает RenderFrameSettings
```

<a id="sym-800682"></a>

## FDisplayClusterViewportConfiguration::ShouldOptimizeOutOffscreenNodeResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 253 · prototype

```
bool FDisplayClusterViewportConfiguration::ShouldOptimizeOutOffscreenNodeResources() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800628)

Комментарий исходника

```
Returns true if unused resources on offscreen nodes should be optimized.
```

<a id="sym-800683"></a>

## FDisplayClusterViewportConfiguration::SetRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 257 · function

```
void FDisplayClusterViewportConfiguration::SetRenderFrameSettings(const FDisplayClusterRenderFrameSettings & InRenderFrameSettings)
```

AST · строки 257–265

```
259 Вызывает check(IsInGameThread())
262 Вызывает SetClusterNodeId(InRenderFrameSettings.CurrentNode.Id)
264 Записывает в RenderFrameSettings значение InRenderFrameSettings
```

<a id="sym-800684"></a>

## FDisplayClusterViewportConfiguration::IsCurrentRenderFrameViewportsOutOfDate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 268 · function

```
bool FDisplayClusterViewportConfiguration::IsCurrentRenderFrameViewportsOutOfDate() const
```

AST · строки 268–271

```
270 Возвращает bCurrentRenderFrameViewportsOutOfDate
```

<a id="sym-800685"></a>

## FDisplayClusterViewportConfiguration::ClearCurrentRenderFrameViewportsOutOfDate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 274 · function

```
void FDisplayClusterViewportConfiguration::ClearCurrentRenderFrameViewportsOutOfDate()
```

Выполняет присваивание bCurrentRenderFrameViewportsOutOfDate из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в bCurrentRenderFrameViewportsOutOfDate значение 0
```

<a id="sym-800686"></a>

## FDisplayClusterViewportConfiguration::MarkCurrentRenderFrameViewportsOutOfDate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 280 · function

```
void FDisplayClusterViewportConfiguration::MarkCurrentRenderFrameViewportsOutOfDate()
```

Выполняет присваивание bCurrentRenderFrameViewportsOutOfDate из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–283

```
282 Записывает в bCurrentRenderFrameViewportsOutOfDate значение 1
```

<a id="sym-800687"></a>

## FDisplayClusterViewportConfiguration::SetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 286 · function

```
void FDisplayClusterViewportConfiguration::SetClusterNodeId(const FString & InClusterNodeId)
```

AST · строки 286–297

```
291 Если (RenderFrameSettings.CurrentNode.Id != InClusterNodeId || InClusterNodeId.IsEmpty())
294   Записывает в RenderFrameSettings.CurrentNode.Id значение InClusterNodeId
295   Вызывает MarkCurrentRenderFrameViewportsOutOfDate()
```

<a id="sym-800688"></a>

## FDisplayClusterViewportConfiguration::OnHandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 299 · prototype

```
void FDisplayClusterViewportConfiguration::OnHandleStartScene()
```

[Разбор связанной реализации](symbols-0801.md#sym-800613)

<a id="sym-800689"></a>

## FDisplayClusterViewportConfiguration::OnHandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 300 · prototype

```
void FDisplayClusterViewportConfiguration::OnHandleEndScene()
```

[Разбор связанной реализации](symbols-0801.md#sym-800614)

<a id="sym-800690"></a>

## FDisplayClusterViewportConfiguration::GetRootActorName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 303 · prototype

```
FString FDisplayClusterViewportConfiguration::GetRootActorName() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800612)

Комментарий исходника

```
Returns the DCRA name or an empty string.
```

<a id="sym-800691"></a>

## FDisplayClusterViewportConfiguration::GetRootActorHidePrimitivesList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 306 · function

```
const TSet<FPrimitiveComponentId> & FDisplayClusterViewportConfiguration::GetRootActorHidePrimitivesList() const
```

Границы Ctags · строки 306–309

```
308 Возвращает RootActorHidePrimitivesList
```

<a id="sym-800692"></a>

## FDisplayClusterViewportConfiguration::ImplUpdateConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 320 · prototype

```
bool FDisplayClusterViewportConfiguration::ImplUpdateConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const FString & InClusterNodeId,const TArray<FString> * InViewportNames,const uint32 * InFrameNumberOverride)
```

[Разбор связанной реализации](symbols-0801.md#sym-800631)

Комментарий исходника

```
Update configuration implementation.

@param InRenderMode          - rendering mode.
@param InWorld               - ptr to the world to be rendered
@param InClusterNodeId       - (opt) Configuring rendering for a cluster node.
@param InViewportNames       - (opt) Configuring rendering for a list of viewports.
@param InFrameNumberOverride - (opt) If set, use this value instead of GFrameNumber.
```

<a id="sym-800693"></a>

## FDisplayClusterViewportConfiguration::ImplUpdateConfigurationVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 328 · prototype

```
void FDisplayClusterViewportConfiguration::ImplUpdateConfigurationVisibility()
```

[Разбор связанной реализации](symbols-0801.md#sym-800632)

Комментарий исходника

```
Hide DCRA components for nDisplay rendering.
```

<a id="sym-800694"></a>

## FDisplayClusterViewportConfiguration::SetCurrentWorldImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 331 · prototype

```
void FDisplayClusterViewportConfiguration::SetCurrentWorldImpl(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0801.md#sym-800615)

Комментарий исходника

```
Set current world.
```

<a id="sym-800695"></a>

## FDisplayClusterViewportConfiguration::GatherRootActorsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 335 · prototype

```
TSet<ADisplayClusterRootActor * > FDisplayClusterViewportConfiguration::GatherRootActorsImpl() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800611)

Комментарий исходника

```
Returns all DCRAs currently referenced by this configuration.
```

<a id="sym-800696"></a>

## FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActorsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 338 · prototype

```
void FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActorsImpl(const bool bExclusivelyLocked) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800610)

Комментарий исходника

```
Applies or releases the exclusive lock on all referenced DCRAs to match bExclusiveLockOnRootActors.
```

<a id="sym-800697"></a>

## FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActors

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 347 · function

```
void FDisplayClusterViewportConfiguration::UpdateExclusiveLockOnRootActors() const
```

AST · строки 347–361

```
349 Если (bExclusiveLockOnRootActors.IsSet())
351   Объявляет — const bool bExclusivelyLocked = bExclusiveLockOnRootActors.GetValue();
352   Вызывает UpdateExclusiveLockOnRootActorsImpl(bExclusivelyLocked)
354   Если (!bExclusivelyLocked)
358     Вызывает bExclusiveLockOnRootActors.Reset()
```

<a id="sym-800698"></a>

## FDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActorsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 369 · function

```
void FDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActorsImpl(const bool bExclusivelyLocked)
```

AST · строки 369–381

```
374 Если (bExclusiveLockOnRootActors.IsSet() && bExclusiveLockOnRootActors.GetValue() == bExclusivelyLocked)
376   Завершает вызов без значения
379 Записывает в bExclusiveLockOnRootActors значение bExclusivelyLocked
380 Вызывает UpdateExclusiveLockOnRootActors()
```

<a id="sym-800699"></a>

## FDisplayClusterViewportConfiguration::IsRootActorLockedByThisImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration.h, строка 389 · function

```
bool FDisplayClusterViewportConfiguration::IsRootActorLockedByThisImpl(const ADisplayClusterRootActor * InRootActor) const
```

AST · строки 389–394

```
391 Объявляет — const bool bExclusivelyLocked = bExclusiveLockOnRootActors.IsSet() && bExclusiveLockOnRootActors.GetValue();
393 Возвращает bExclusivelyLocked && GatherRootActorsImpl().Contains(InRootActor)
```

<a id="sym-800700"></a>

## FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.cpp, строка 42 · function

```
bool FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering(const EDisplayClusterConfigurationViewport_StereoMode StereoMode)
```

Результат определяет оператор == для левого операнда StereoMode и правого операнда EDisplayClusterConfigurationViewport_StereoMode::ForceMono.

AST · строки 42–45

```
44 Возвращает StereoMode == EDisplayClusterConfigurationViewport_StereoMode::ForceMono
```

<a id="sym-800701"></a>

## FDisplayClusterViewportConfigurationHelpers::GetViewportOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.cpp, строка 47 · function

```
FDisplayClusterViewport_OverscanSettings FDisplayClusterViewportConfigurationHelpers::GetViewportOverscanSettings(const FDisplayClusterConfigurationViewport_Overscan & InOverscan)
```

AST · строки 47–87

```
49 Объявляет — FDisplayClusterViewport_OverscanSettings OutOverscanSettings;
51 Записывает в OutOverscanSettings.bEnabled значение false
52 Записывает в OutOverscanSettings.bOversize значение InOverscan.bOversize
54 Если (InOverscan.bEnabled)
56   Объявляет — const FMarginSet OverscanMargins( InOverscan.Left, InOverscan.Right, InOverscan.Top, InOverscan.Bottom );
63   Выбор ветви — switch (InOverscan.Mode)
65     Ветка EDisplayClusterConfigurationViewportOverscanMode::Percent
66       Записывает в OutOverscanSettings.bEnabled значение InOverscan.bEnabled
67       Записывает в OutOverscanSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Percent
70       Вызывает OutOverscanSettings.AssignMargins(OverscanMargins * .01f)
72       Выходит из ближайшего цикла или switch — break;
74     Ветка EDisplayClusterConfigurationViewportOverscanMode::Pixels
75       Записывает в OutOverscanSettings.bEnabled значение InOverscan.bEnabled
76       Записывает в OutOverscanSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Pixels
78       Вызывает OutOverscanSettings.AssignMargins(OverscanMargins)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка default
82       Выходит из ближайшего цикла или switch — break;
86 Возвращает OutOverscanSettings
```

<a id="sym-800702"></a>

## FDisplayClusterViewportConfigurationHelpers::UpdateBaseViewportSetting

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.cpp, строка 89 · function

```
void FDisplayClusterViewportConfigurationHelpers::UpdateBaseViewportSetting(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & InConfigurationViewport)
```

AST · строки 89–157

```
92 Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = DstViewport.GetRenderSettingsImpl();
96 Если (InConfigurationViewport.bAllowRendering == false)
98   Записывает в InOutRenderSettings.bEnable значение false
101 Записывает в InOutRenderSettings.DisplayDeviceId значение InConfigurationViewport.DisplayDeviceName
103 Записывает в InOutRenderSettings.CameraId значение InConfigurationViewport.Camera
104 Записывает в InOutRenderSettings.Rect значение FDisplayClusterViewportHelpers::GetValidViewportRect(InConfigurationViewport.Region.ToRect(), DstViewport.GetId(), TEXT("Configuration Region"))
106 Записывает в InOutRenderSettings.bEnableCrossGPUTransfer значение InConfigurationViewport.RenderSettings.bEnableCrossGPUTransfer
108 Записывает в InOutRenderSettings.GPUIndex значение InConfigurationViewport.GPUIndex
109 Записывает в InOutRenderSettings.OverlapOrder значение InConfigurationViewport.OverlapOrder
111 Если (DstViewport.Configuration->GetRenderFrameSettings().bEnableAlphaOutput)
113   Записывает в InOutRenderSettings.bWarpBlendRenderAlphaChannel значение true
117 Вызывает DstViewport.UpdateConfiguration_ViewportRemap(InConfigurationViewport.ViewportRemap)
120 Объявляет — const FDisplayClusterConfigurationViewport_RenderSettings& InRenderSettings = InConfigurationViewport.RenderSettings;
123 Вызывает FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateBaseViewportOCIO(DstViewport, InConfigurationViewport)
126 Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateCustomPostProcessSettings(DstViewport, InRenderSettings.CustomPostprocess)
127 Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdatePerViewportPostProcessSettings(DstViewport)
130 Вызывает DstViewport.SetViewportBufferRatio(InRenderSettings.BufferRatio)
133 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
134 Объявляет — const FDisplayClusterConfigurationUpscalerSettings* DefaultUpscalerSettings = StageSettings ? &StageSettings->OuterViewportUpscalerSettings : nullptr;
137 Вызывает InRenderSettings.UpscalerSettings.GetUpscalerSettings(DefaultUpscalerSettings, InOutRenderSettings.UpscalerSettings)
141 Если (DefaultUpscalerSettings)
143   Вызывает InOutRenderSettings.UpscalerSettings.CustomUpscalerSettings.MigrateToNewBagInstanceWithOverrides(DefaultUpscalerSettings->EditingData, InRenderSettings.UpscalerSettings.ParameterOverrideGuids)
146 Вызывает DstViewport.UpdateConfiguration_Overscan(GetViewportOverscanSettings(InRenderSettings.Overscan))
148 Вызывает DstViewport.UpdateConfiguration_PostRenderOverride(InRenderSettings.Replace)
149 Вызывает DstViewport.UpdateConfiguration_PostRenderBlur(InRenderSettings.PostprocessBlur)
150 Вызывает DstViewport.UpdateConfiguration_PostRenderGenerateMips(InRenderSettings.GenerateMips)
152 Записывает в InOutRenderSettings.bForceMono значение FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering(InRenderSettings.StereoMode)
154 Записывает в InOutRenderSettings.StereoGPUIndex значение InRenderSettings.StereoGPUIndex
155 Записывает в InOutRenderSettings.RenderTargetRatio значение InRenderSettings.RenderTargetRatio
```

<a id="sym-800703"></a>

## FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.h, строка 21 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering(const EDisplayClusterConfigurationViewport_StereoMode StereoMode)
```

[Разбор связанной реализации](symbols-0801.md#sym-800700)

Комментарий исходника

```
Returns true if this viewport should be rendered in monoscopic mode.
```

<a id="sym-800704"></a>

## FDisplayClusterViewportConfigurationHelpers::UpdateBaseViewportSetting

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.h, строка 24 · prototype

```
void FDisplayClusterViewportConfigurationHelpers::UpdateBaseViewportSetting(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & InConfigurationViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800702)

Комментарий исходника

```
Update base settings of DC viewport.
```

<a id="sym-800705"></a>

## FDisplayClusterViewportConfigurationHelpers::GetViewportOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers.h, строка 27 · prototype

```
FDisplayClusterViewport_OverscanSettings FDisplayClusterViewportConfigurationHelpers::GetViewportOverscanSettings(const FDisplayClusterConfigurationViewport_Overscan & InOverscan)
```

[Разбор связанной реализации](symbols-0801.md#sym-800701)

Комментарий исходника

```
Get viewport overscan settings.
```

<a id="sym-800706"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLegacyRuntimeICVFXFlagsFromViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 50 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLegacyRuntimeICVFXFlagsFromViewportFlags(FDisplayClusterViewport & InOutViewport)
```

AST · строки 50–110

```
57 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& RenderSettingsICVFX = InOutViewport.GetRenderSettingsICVFXImpl();
58 Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_InnerFrustum))
61   Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera)
63 Иначе
63   Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_ChromaKey))
66     Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Chromakey)
68   Иначе
68     Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_LightCard))
71       Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard)
74       Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum))
76         Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum)
78       Иначе
78         Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum))
80           Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum)
82         Иначе
84           Вызывает check(false)
87     Иначе
87       Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_UVLightCard))
90         Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard)
93         Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum))
95           Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum)
97         Иначе
97           Если (EnumHasAnyFlags(InOutViewport.ViewportFlags, EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum))
99             Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum)
101           Иначе
103             Вызывает check(false)
106       Иначе
108         Вызывает check(false)
```

<a id="sym-800707"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 112 · function

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

AST · строки 112–133

```
114 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = InConfiguration.GetStageSettings();
115 Если (!StageSettings)
117   Возвращает false
121 Объявляет — FDisplayClusterProjectionCameraPolicySettings PolicyCameraSettings;
122 Записывает в PolicyCameraSettings.FOVMultiplier значение InCameraSettings.CustomFrustum.GetCameraFieldOfViewMultiplier(*StageSettings)
125 Записывает в PolicyCameraSettings.FrustumRotation значение InCameraSettings.FrustumRotation
126 Записывает в PolicyCameraSettings.FrustumOffset значение InCameraSettings.FrustumOffset
127 Записывает в PolicyCameraSettings.OffCenterProjectionOffset значение InCameraSettings.OffCenterProjectionOffset
129 Объявляет — static IDisplayClusterProjection& DisplayClusterProjectionAPI = IDisplayClusterProjection::Get();
132 Возвращает DisplayClusterProjectionAPI.CameraPolicySetCamera(InProjectionPolicy, &InCameraComponent, PolicyCameraSettings)
```

<a id="sym-800708"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::CreateProjectionPolicyCameraICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 135 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfigurationHelpers_ICVFX::CreateProjectionPolicyCameraICVFX(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 135–146

```
137 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> OutProjPolicy = InConfiguration.CreateProjectionPolicy_ICVFXViewport(InCameraComponent.GetCameraUniqueId(), EDisplayClusterViewportFlags::ICVFX_InnerFrustum);
140 Если (OutProjPolicy.IsValid() && UpdateCameraProjectionSettingsICVFX(InConfiguration, InCameraComponent, InCameraSettings, OutProjPolicy))
142   Возвращает OutProjPolicy
145 Возвращает nullptr
```

<a id="sym-800709"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateCameraViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 148 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateCameraViewport(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 148–175

```
150 Объявляет — FDisplayClusterViewport* CameraViewport = InConfiguration.FindViewport(InCameraComponent.GetCameraUniqueId(), EDisplayClusterViewportFlags::ICVFX_InnerFrustum);
151 Если (!CameraViewport)
154   Записывает в CameraViewport значение InConfiguration.CreateViewport( InCameraComponent.GetCameraUniqueId(), CreateProjectionPolicyCameraICVFX(InConfiguration, InCameraComponent, InCameraSettings), EDisplayClusterViewportFlags::ICVFX_InnerFrustum)
158   Если (!CameraViewport)
160     Возвращает nullptr
165 Вызывает CameraViewport->ResetRuntimeParameters()
168 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = CameraViewport->GetRenderSettingsICVFXImpl();
171 Вызывает EnumRemoveFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused)
174 Возвращает CameraViewport
```

<a id="sym-800710"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::ReuseUVLightCardViewportWithinClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 177 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::ReuseUVLightCardViewportWithinClusterNode(FDisplayClusterViewport & InUVLightCardViewport,const bool bOverInFrustum)
```

AST · строки 177–202

```
179 Если (FDisplayClusterViewportManager* ViewportManager = InUVLightCardViewport.Configuration->GetViewportManagerImpl())
182   Объявляет — EDisplayClusterViewportRuntimeICVFXFlags UVLightcardViewportFlags = EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard;
183   Обновляет UVLightcardViewportFlags операцией |= с bOverInFrustum ? EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum : EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum
185   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetEntireClusterViewports())
187     Если (ViewportIt.IsValid() && ViewportIt != InUVLightCardViewport.AsShared() && !ViewportIt->GetRenderSettings().IsViewportOverridden() && EnumHasAllFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, UVLightcardViewportFlags))
190       Если (ViewportIt->IsOpenColorIOEquals(InUVLightCardViewport))
193         Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = InUVLightCardViewport.GetRenderSettingsImpl();
196         Вызывает InOutRenderSettings.SetViewportOverride(ViewportIt->GetId(), EDisplayClusterViewportOverrideMode::All)
197         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800711"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetAllVisibleInnerCameraViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 204 · function

```
TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportConfigurationHelpers_ICVFX::GetAllVisibleInnerCameraViewports(FDisplayClusterViewportConfiguration & InConfiguration,bool bGetChromakey)
```

AST · строки 204–227

```
206 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> OutViewports;
208 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = InConfiguration.GetRootActor(EDisplayClusterRootActorType::Configuration);
209 Объявляет — const UDisplayClusterConfigurationData* ConfigurationData = InConfiguration.GetConfigurationData();
210 Если (ConfigurationRootActor && ConfigurationData)
212   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ExistsICVFXCameraComponents;
213   Вызывает ConfigurationRootActor->GetComponents<UDisplayClusterICVFXCameraComponent>(ExistsICVFXCameraComponents)
215   Перебор — for (UDisplayClusterICVFXCameraComponent* CfgCineCameraComponent : ExistsICVFXCameraComponents)
217     Если (CfgCineCameraComponent && CfgCineCameraComponent->GetCameraSettingsICVFX().IsICVFXEnabled(*ConfigurationData, InConfiguration.GetClusterNodeId()))
219       Объявляет — const FString& CameraName = CfgCineCameraComponent->GetCameraUniqueId();
221       Вызывает OutViewports.Append(FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewGetRenderedInCameraViewports(InConfiguration, CameraName, bGetChromakey))
226 Возвращает OutViewports
```

<a id="sym-800712"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewGetRenderedInCameraViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 229 · function

```
TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewGetRenderedInCameraViewports(FDisplayClusterViewportConfiguration & InConfiguration,const FString & InICVFXCameraId,bool bGetChromakey)
```

AST · строки 229–259

```
231 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> OutViewports;
234 Объявляет — const EDisplayClusterViewportFlags ExpectedViewportFlags = bGetChromakey ? EDisplayClusterViewportFlags::ICVFX_ChromaKey : EDisplayClusterViewportFlags::ICVFX_InnerFrustum;
238 Если (FDisplayClusterViewportManager* ViewportManager = InConfiguration.GetViewportManagerImpl())
240   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetEntireClusterViewports())
242     Если (ViewportIt.IsValid() && EnumHasAnyFlags(ViewportIt->ViewportFlags, ExpectedViewportFlags) && ( ViewportIt->GetViewportResources(EDisplayClusterViewportResource::InputShaderResources).Num() > 0 && ViewportIt->GetViewportResources(EDisplayClusterViewportResource::InputShaderResources)[0] != nullptr && ViewportIt->GetContexts().Num() > 0) && (!ViewportIt->GetRenderSettings().IsViewportOverridden()))
250       Если (ViewportIt->ViewportBaseId == InICVFXCameraId)
252         Вызывает OutViewports.Add(ViewportIt)
258 Возвращает OutViewports
```

<a id="sym-800713"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseInnerFrustumViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 261 · function

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseInnerFrustumViewportWithinClusterNodes(FDisplayClusterViewport & InCameraViewport,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 261–294

```
263 Если (!InCameraViewport.Configuration->GetRenderFrameSettings().CanReuseViewportWithinClusterNodes())
265   Возвращает false
270 Если (FDisplayClusterViewportManager* ViewportManager = InCameraViewport.Configuration->GetViewportManagerImpl())
272   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : PreviewGetRenderedInCameraViewports(*InCameraViewport.Configuration, InCameraComponent.GetCameraUniqueId(), false))
274     Если (ViewportIt.IsValid() && ViewportIt != InCameraViewport.AsShared() && ViewportIt->GetClusterNodeId() != InCameraViewport.GetClusterNodeId() && FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual(*ViewportIt, InCameraViewport, InCameraSettings))
277       Объявляет — const EDisplayClusterViewportOverrideMode ViewportOverrideMode = ViewportIt->IsOpenColorIOEquals(InCameraViewport) ? EDisplayClusterViewportOverrideMode::All : EDisplayClusterViewportOverrideMode::InternalRTT;
283       Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = InCameraViewport.GetRenderSettingsImpl();
286       Вызывает InOutRenderSettings.SetViewportOverride(ViewportIt->GetId(), ViewportOverrideMode)
288       Возвращает true
293 Возвращает false
```

<a id="sym-800714"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseChromakeyViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 296 · function

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseChromakeyViewportWithinClusterNodes(FDisplayClusterViewport & InChromakeyViewport,const FString & InICVFXCameraId)
```

AST · строки 296–329

```
298 Если (!InChromakeyViewport.Configuration->GetRenderFrameSettings().CanReuseViewportWithinClusterNodes())
300   Возвращает false
305 Если (FDisplayClusterViewportManager* ViewportManager = InChromakeyViewport.Configuration->GetViewportManagerImpl())
307   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : PreviewGetRenderedInCameraViewports(*InChromakeyViewport.Configuration, InICVFXCameraId, true))
309     Если (ViewportIt.IsValid() && ViewportIt != InChromakeyViewport.AsShared() && ViewportIt->GetClusterNodeId() != InChromakeyViewport.GetClusterNodeId())
312       Объявляет — const EDisplayClusterViewportOverrideMode ViewportOverrideMode = ViewportIt->IsOpenColorIOEquals(InChromakeyViewport) ? EDisplayClusterViewportOverrideMode::All : EDisplayClusterViewportOverrideMode::InternalRTT;
318       Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = InChromakeyViewport.GetRenderSettingsImpl();
321       Вызывает InOutRenderSettings.SetViewportOverride(ViewportIt->GetId(), ViewportOverrideMode)
323       Возвращает true
328 Возвращает false
```

<a id="sym-800715"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 331 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateChromakeyViewport(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 331–357

```
333 Объявляет — const FString InICVFXCameraId = InCameraComponent.GetCameraUniqueId();
334 Объявляет — FDisplayClusterViewport* ChromakeyViewport = InConfiguration.FindViewport(InICVFXCameraId, EDisplayClusterViewportFlags::ICVFX_ChromaKey);
335 Если (ChromakeyViewport == nullptr)
337   Записывает в ChromakeyViewport значение InConfiguration.CreateViewport( InICVFXCameraId, InConfiguration.CreateProjectionPolicy_ICVFXViewport(InICVFXCameraId, EDisplayClusterViewportFlags::ICVFX_ChromaKey), EDisplayClusterViewportFlags::ICVFX_ChromaKey)
341   Если (ChromakeyViewport == nullptr)
343     Возвращает nullptr
348 Вызывает ChromakeyViewport->ResetRuntimeParameters()
351 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = ChromakeyViewport->GetRenderSettingsICVFXImpl();
354 Вызывает EnumRemoveFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused)
356 Возвращает ChromakeyViewport
```

<a id="sym-800716"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 359 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

AST · строки 359–393

```
362 Объявляет — const EDisplayClusterViewportFlags ViewportFlags= bOverInFrustum ? EDisplayClusterViewportFlags::ICVFX_LightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum : EDisplayClusterViewportFlags::ICVFX_LightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum;
366 Объявляет — FDisplayClusterViewport* LightcardViewport = BaseViewport.Configuration->FindViewport(BaseViewport.GetId(), ViewportFlags);
367 Если (LightcardViewport == nullptr)
369   Записывает в LightcardViewport значение BaseViewport.Configuration->CreateViewport( BaseViewport.GetId(), BaseViewport.Configuration->CreateProjectionPolicy_ICVFXViewport(BaseViewport.GetId(), ViewportFlags), ViewportFlags)
374   Если (LightcardViewport == nullptr)
376     Возвращает nullptr
381 Вызывает LightcardViewport->ResetRuntimeParameters(BaseViewport.GetViewportConfigurationData())
384 Вызывает LightcardViewport->SetViewportConfigurationData(BaseViewport.GetViewportConfigurationData())
387 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = LightcardViewport->GetRenderSettingsICVFXImpl();
390 Вызывает EnumRemoveFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused)
392 Возвращает LightcardViewport
```

<a id="sym-800717"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateUVLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 395 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateUVLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

AST · строки 395–426

```
398 Объявляет — const EDisplayClusterViewportFlags ViewportFlags = bOverInFrustum ? EDisplayClusterViewportFlags::ICVFX_UVLightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderOverInnerFrustum : EDisplayClusterViewportFlags::ICVFX_UVLightCard | EDisplayClusterViewportFlags::ICVFX_Modifier_RenderUnderInnerFrustum;
402 Объявляет — FDisplayClusterViewport* UVLightcardViewport = BaseViewport.Configuration->FindViewport(BaseViewport.GetId(), ViewportFlags);
403 Если (UVLightcardViewport == nullptr)
405   Записывает в UVLightcardViewport значение BaseViewport.Configuration->CreateViewport( BaseViewport.GetId(), BaseViewport.Configuration->CreateProjectionPolicy_ICVFXViewport(BaseViewport.GetId(), ViewportFlags), ViewportFlags)
410   Если (UVLightcardViewport == nullptr)
412     Возвращает nullptr
417 Вызывает UVLightcardViewport->SetViewportConfigurationData(BaseViewport.GetViewportConfigurationData())
420 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = UVLightcardViewport->GetRenderSettingsICVFXImpl();
423 Вызывает EnumRemoveFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused)
425 Возвращает UVLightcardViewport
```

<a id="sym-800718"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::IsCameraUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 428 · function

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::IsCameraUsed(const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 428–444

```
431 Если (InCameraSettings.bEnable == false)
434   Возвращает false
437 Если (InCameraSettings.RenderSettings.Replace.bAllowReplace && InCameraSettings.RenderSettings.Replace.SourceTexture == nullptr)
440   Возвращает false
443 Возвращает true
```

<a id="sym-800719"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraViewportSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 446 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraViewportSettings(FDisplayClusterViewport & DstViewport,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 446–501

```
448 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
449 Если (!StageSettings)
451   Завершает вызов без значения
455 Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = DstViewport.GetRenderSettingsImpl();
458 Записывает в InOutRenderSettings.bVisible значение false
461 Вызывает FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateCameraViewportOCIO(DstViewport, InCameraSettings)
464 Вызывает InOutRenderSettings.CameraId.Empty()
467 Объявляет — const FIntPoint DesiredSize = InCameraComponent.GetICVFXCameraFrameSize(*StageSettings, InCameraSettings);
469 Записывает в InOutRenderSettings.Rect значение FDisplayClusterViewportHelpers::GetValidViewportRect(FIntRect(FIntPoint(0, 0), DesiredSize), DstViewport.GetId(), TEXT("Configuration Camera Frame Size"))
472 Вызывает InCameraComponent.ApplyICVFXCameraPostProcessesToViewport(&DstViewport, EDisplayClusterViewportCameraPostProcessFlags::All)
474 Вызывает DstViewport.UpdateConfiguration_PostRenderOverride(InCameraSettings.RenderSettings.Replace)
475 Вызывает DstViewport.UpdateConfiguration_PostRenderBlur(InCameraSettings.RenderSettings.PostprocessBlur)
476 Вызывает DstViewport.UpdateConfiguration_PostRenderGenerateMips(InCameraSettings.RenderSettings.GenerateMips)
479 Объявляет — const FDisplayClusterConfigurationICVFX_CameraAdvancedRenderSettings& InAdvancedRS = InCameraSettings.RenderSettings.AdvancedRenderSettings;
481 Записывает в InOutRenderSettings.RenderTargetRatio значение InAdvancedRS.RenderTargetRatio
482 Записывает в InOutRenderSettings.GPUIndex значение InAdvancedRS.GPUIndex
483 Записывает в InOutRenderSettings.StereoGPUIndex значение InAdvancedRS.StereoGPUIndex
484 Записывает в InOutRenderSettings.bForceMono значение FDisplayClusterViewportConfigurationHelpers::IsForceMonoscopicRendering(InAdvancedRS.StereoMode)
488 Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(InCameraSettings.CustomFrustum, InOutRenderSettings.CustomFrustumSettings)
491 Записывает в InOutRenderSettings.RenderTargetAdaptRatio значение InCameraSettings.CustomFrustum.GetCameraAdaptResolutionRatio(*StageSettings)
494 Вызывает DstViewport.SetViewportBufferRatio(InCameraSettings.GetCameraBufferRatio(*StageSettings))
497 Вызывает InCameraSettings.GetCameraUpscalerSettings(*StageSettings, InOutRenderSettings.UpscalerSettings)
500 Вызывает FDisplayClusterViewportConfigurationHelpers_Tile::UpdateICVFXCameraViewportTileSettings(DstViewport, InCameraSettings.RenderSettings.Media)
```

<a id="sym-800720"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateChromakeyViewportSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 503 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateChromakeyViewportSettings(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & InCameraViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 503–575

```
505 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
506 Если (!StageSettings)
508   Завершает вызов без значения
511 Объявляет — const FDisplayClusterConfigurationICVFX_ChromakeySettings& InChromakeySettings = InCameraSettings.Chromakey;
514 Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = DstViewport.GetRenderSettingsImpl();
515 Объявляет — FDisplayClusterViewport_RenderSettings& InOutCameraViewportRenderSettings = InCameraViewport.GetRenderSettingsImpl();
518 Записывает в InOutRenderSettings.bVisible значение false
521 Записывает в InOutRenderSettings.CaptureMode значение EDisplayClusterViewportCaptureMode::Chromakey
524 Если (const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* InChromakeyRenderSettings = InChromakeySettings.GetChromakeyRenderSettings(*StageSettings))
526   Вызывает DstViewport.UpdateConfiguration_PostRenderOverride(InChromakeyRenderSettings->Replace)
527   Вызывает DstViewport.UpdateConfiguration_PostRenderBlur(InChromakeyRenderSettings->PostprocessBlur)
528   Вызывает DstViewport.UpdateConfiguration_PostRenderGenerateMips(InChromakeyRenderSettings->GenerateMips)
531   Если (!DstViewport.GetPostRenderSettings().Replace.IsEnabled())
533     Вызывает check(InChromakeyRenderSettings->ShowOnlyList.IsVisibilityListValid())
535     Вызывает FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX(DstViewport, InChromakeyRenderSettings->ShowOnlyList, &InCameraSettings)
538   Вызывает DstViewport.UpdateConfiguration_OverlayRenderSettings(InChromakeyRenderSettings->AdvancedRenderSettings)
541   Объявляет — const FIntPoint ChromakeyTextureSize = InOutCameraViewportRenderSettings.Rect.Size() * InChromakeyRenderSettings->ChromakeySizeMult;
544   Если (ChromakeyTextureSize.GetMin() <= 0)
546     Если (DstViewport.CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::ChromakeyViewportHasZeroSize))
548       Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "ICVFX Chromakey Viewport '%ls': Has zero size. (ChromakeySizeMult=%.2f)", *DstViewport.GetId(), InChromakeyRenderSettings->ChromakeySizeMult)
550     Иначе
552       Вызывает DstViewport.ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::ChromakeyViewportHasZeroSize)
557   Записывает в InOutRenderSettings.Rect значение FDisplayClusterViewportHelpers::GetValidViewportRect(FIntRect(FIntPoint(0, 0), ChromakeyTextureSize), DstViewport.GetId(), TEXT("Configuration custom chromakey Frame Size"))
560   Если (InChromakeyRenderSettings->bReplaceCameraViewport)
562     Вызывает InOutCameraViewportRenderSettings.SetViewportOverride(DstViewport.GetId())
571 Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(InCameraSettings.CustomFrustum, InOutRenderSettings.CustomFrustumSettings)
574 Вызывает InOutRenderSettings.AssignParentViewport(InCameraViewport.GetId(), InOutCameraViewportRenderSettings)
```

<a id="sym-800721"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_Chromakey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 577 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_Chromakey(FDisplayClusterShaderParameters_ICVFX::FCameraSettings & InOutCameraSettings,const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,const bool bEnableChromakey,const bool bEnableChromakeyMarkers,const FString & InChromakeyViewportId)
```

AST · строки 577–638

```
585 Записывает в InOutCameraSettings.ChromakeyColor значение InCameraSettings.Chromakey.GetChromakeyColor(InStageSettings)
588 Выбор ветви — switch (InOutCameraSettings.ChromakeySource)
590   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers
591     Если (InChromakeyViewportId.IsEmpty())
594       Записывает в InOutCameraSettings.ChromakeySource значение EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
595       Завершает вызов без значения
598     Если (const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* ChromakeyRenderSettings = InCameraSettings.Chromakey.GetChromakeyRenderSettings(InStageSettings))
600       Если (ChromakeyRenderSettings->bReplaceCameraViewport)
603         Записывает в InOutCameraSettings.ChromakeySource значение EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
604         Завершает вызов без значения
609     Записывает в InOutCameraSettings.Chromakey.ViewportId значение InChromakeyViewportId
611     Выходит из ближайшего цикла или switch — break;
613   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
614     Завершает вызов без значения
616   Ветка default
617     Выходит из ближайшего цикла или switch — break;
621 Если (bEnableChromakeyMarkers)
624   Если (const FDisplayClusterConfigurationICVFX_ChromakeyMarkers* ChromakeyMarkers = InCameraSettings.Chromakey.GetChromakeyMarkers(InStageSettings))
626     Записывает в InOutCameraSettings.ChromakeyMarkersColor значение ChromakeyMarkers->MarkerColor
627     Записывает в InOutCameraSettings.ChromakeyMarkersScale значение ChromakeyMarkers->MarkerSizeScale
628     Записывает в InOutCameraSettings.ChromakeyMarkersDistance значение ChromakeyMarkers->MarkerTileDistance
629     Записывает в InOutCameraSettings.ChromakeyMarkersOffset значение ChromakeyMarkers->MarkerTileOffset
632     Если (FTextureResource* MarkersResource = ChromakeyMarkers->MarkerTileRGBA->GetResource())
634       Записывает в InOutCameraSettings.ChromakeMarkerTextureRHI значение MarkersResource->TextureRHI
```

<a id="sym-800722"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_OverlapChromakey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 640 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_OverlapChromakey(FDisplayClusterShaderParameters_ICVFX::FCameraSettings & InOutCameraSettings,const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,bool bEnableChromakeyMarkers)
```

AST · строки 640–662

```
643 Записывает в InOutCameraSettings.OverlapChromakeyColor значение InCameraSettings.Chromakey.GetOverlapChromakeyColor(InStageSettings)
646 Если (bEnableChromakeyMarkers)
648   Если (const FDisplayClusterConfigurationICVFX_ChromakeyMarkers* OverlapChromakeyMarkers = InCameraSettings.Chromakey.GetOverlapChromakeyMarkers(InStageSettings))
650     Записывает в InOutCameraSettings.OverlapChromakeyMarkersColor значение OverlapChromakeyMarkers->MarkerColor
651     Записывает в InOutCameraSettings.OverlapChromakeyMarkersScale значение OverlapChromakeyMarkers->MarkerSizeScale
652     Записывает в InOutCameraSettings.OverlapChromakeyMarkersDistance значение OverlapChromakeyMarkers->MarkerTileDistance
653     Записывает в InOutCameraSettings.OverlapChromakeyMarkersOffset значение OverlapChromakeyMarkers->MarkerTileOffset
656     Если (FTextureResource* OverlapMarkersResource = OverlapChromakeyMarkers->MarkerTileRGBA->GetResource())
658       Записывает в InOutCameraSettings.OverlapChromakeyMarkerTextureRHI значение OverlapMarkersResource->TextureRHI
```

<a id="sym-800723"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 664 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

AST · строки 664–770

```
666 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* InStageSettings = DstViewport.Configuration->GetStageSettings();
667 Если (!InStageSettings)
669   Завершает вызов без значения
672 Объявляет — const FDisplayClusterConfigurationICVFX_LightcardSettings& InLightcardSettings = InStageSettings->Lightcard;
675 Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = DstViewport.GetRenderSettingsImpl();
676 Объявляет — FDisplayClusterViewport_RenderSettings& InOutBaseViewportRenderSettings = BaseViewport.GetRenderSettingsImpl();
677 Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutBaseViewportRenderSettingsICVFX = BaseViewport.GetRenderSettingsICVFXImpl();
680 Записывает в InOutRenderSettings.bVisible значение false
682 Если (!InLightcardSettings.bEnable)
685   Записывает в InOutRenderSettings.bEnable значение false
686   Завершает вызов без значения
689 Вызывает FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateLightcardPostProcessSettings(DstViewport, BaseViewport)
692 Вызывает FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateLightcardViewportOCIO(DstViewport, BaseViewport)
694 Записывает в InOutRenderSettings.CaptureMode значение EDisplayClusterViewportCaptureMode::Lightcard
696 Объявляет — const FDisplayClusterConfigurationICVFX_LightcardRenderSettings& InRenderSettings = InLightcardSettings.RenderSettings;
698 Вызывает DstViewport.UpdateConfiguration_PostRenderOverride(InRenderSettings.Replace)
699 Вызывает DstViewport.UpdateConfiguration_PostRenderBlur(InRenderSettings.PostprocessBlur)
700 Вызывает DstViewport.UpdateConfiguration_PostRenderGenerateMips(InRenderSettings.GenerateMips)
703 Если (!DstViewport.GetPostRenderSettings().Replace.IsEnabled())
705   Вызывает check(InLightcardSettings.ShowOnlyList.IsVisibilityListValid())
707   Вызывает FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX(DstViewport, InLightcardSettings.ShowOnlyList)
710 Вызывает DstViewport.UpdateConfiguration_OverlayRenderSettings(InRenderSettings.AdvancedRenderSettings)
713 Объявляет — FString ParentViewportId = BaseViewport.GetId();
714 Если (!BaseViewport.GetRenderSettings().GetViewportOverrideId().IsEmpty())
718   Записывает в ParentViewportId значение BaseViewport.GetRenderSettings().GetViewportOverrideId()
722 Вызывает InOutRenderSettings.AssignParentViewport(ParentViewportId, BaseViewport.GetRenderSettings())
724 Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard))
727   Если (InRenderSettings.bReplaceViewport)
729     Вызывает InOutBaseViewportRenderSettings.SetViewportOverride(DstViewport.GetId())
731   Иначе
733     Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum))
735       Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.LightCardUnder.ViewportId значение DstViewport.GetId()
738     Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum))
740       Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.LightCardOver.ViewportId значение DstViewport.GetId()
746 Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
748   Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum))
750     Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.UVLightCardUnder.ViewportId значение DstViewport.GetId()
753   Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum))
755     Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.UVLightCardOver.ViewportId значение DstViewport.GetId()
759 Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
761   Если (EnumHasAnyFlags(InOutBaseViewportRenderSettingsICVFX.Flags, EDisplayClusterViewportICVFXFlags::LightcardAlwaysUnder))
763     Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.OverrideUVLightCardRenderMode значение EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
765   Иначе
765     Если (EnumHasAnyFlags(InOutBaseViewportRenderSettingsICVFX.Flags, EDisplayClusterViewportICVFXFlags::LightcardAlwaysOver))
767       Записывает в InOutBaseViewportRenderSettingsICVFX.ICVFX.OverrideUVLightCardRenderMode значение EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
```

<a id="sym-800724"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.cpp, строка 772 · function

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(const FDisplayClusterConfigurationICVFX_CameraCustomFrustum & InCameraCustomFrustumConfiguration,FDisplayClusterViewport_CustomFrustumSettings & OutCustomFrustumSettings)
```

AST · строки 772–812

```
776 Записывает в OutCustomFrustumSettings.bEnabled значение false
778 Если (InCameraCustomFrustumConfiguration.bEnable)
780   Объявляет — const FMarginSet CustomFrustumMargins( InCameraCustomFrustumConfiguration.Left, InCameraCustomFrustumConfiguration.Right, InCameraCustomFrustumConfiguration.Top, InCameraCustomFrustumConfiguration.Bottom );
787   Записывает в OutCustomFrustumSettings.bAdaptResolution значение InCameraCustomFrustumConfiguration.bAdaptResolution
789   Выбор ветви — switch (InCameraCustomFrustumConfiguration.Mode)
791     Ветка EDisplayClusterConfigurationViewportCustomFrustumMode::Percent
792       Записывает в OutCustomFrustumSettings.bEnabled значение true
793       Записывает в OutCustomFrustumSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Percent
796       Вызывает OutCustomFrustumSettings.AssignMargins(CustomFrustumMargins * .01f)
798       Выходит из ближайшего цикла или switch — break;
800     Ветка EDisplayClusterConfigurationViewportCustomFrustumMode::Pixels
801       Записывает в OutCustomFrustumSettings.bEnabled значение true
802       Записывает в OutCustomFrustumSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Pixels
804       Вызывает OutCustomFrustumSettings.AssignMargins(CustomFrustumMargins)
806       Выходит из ближайшего цикла или switch — break;
808     Ветка default
809       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800725"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateCameraViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 27 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateCameraViewport(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800709)

Комментарий исходника

```
Return the new or existing InnerFrustum viewport.
```

<a id="sym-800726"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 30 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateChromakeyViewport(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800715)

Комментарий исходника

```
Return the new or existing Chromakey viewport.
```

<a id="sym-800727"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 33 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800716)

Комментарий исходника

```
Return the new or existing LightCard viewport.
```

<a id="sym-800728"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateUVLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 36 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateUVLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800717)

Комментарий исходника

```
Return the new or existing UVLightCard viewport.
```

<a id="sym-800729"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::ReuseUVLightCardViewportWithinClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 42 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::ReuseUVLightCardViewportWithinClusterNode(FDisplayClusterViewport & InUVLightCardViewport,const bool bOverInFrustum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800710)

Комментарий исходника

```
Because UVLightCard viewports share the same outer texture (from LightCardManager), they can clone each other.
Except when the OCIO settings are not equal.
This function sets the InUVLightCardViewport rendering settings to minimize rendering costs.
```

<a id="sym-800730"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::GetAllVisibleInnerCameraViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 45 · prototype

```
TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportConfigurationHelpers_ICVFX::GetAllVisibleInnerCameraViewports(FDisplayClusterViewportConfiguration & InConfiguration,bool bGetChromakey=false)
```

[Разбор связанной реализации](symbols-0801.md#sym-800711)

Комментарий исходника

```
Returns all visible InnerCamera viewports.
```

<a id="sym-800731"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewGetRenderedInCameraViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 47 · prototype

```
TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewGetRenderedInCameraViewports(FDisplayClusterViewportConfiguration & InConfiguration,const FString & InICVFXCameraId,bool bGetChromakey=false)
```

[Разбор связанной реализации](symbols-0801.md#sym-800712)

<a id="sym-800732"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseInnerFrustumViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 48 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseInnerFrustumViewportWithinClusterNodes(FDisplayClusterViewport & InCameraViewport,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800713)

<a id="sym-800733"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseChromakeyViewportWithinClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 49 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseChromakeyViewportWithinClusterNodes(FDisplayClusterViewport & InChromakeyViewport,const FString & InICVFXCameraId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800714)

<a id="sym-800734"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraViewportSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 51 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraViewportSettings(FDisplayClusterViewport & DstViewport,UDisplayClusterICVFXCameraComponent & InCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800719)

<a id="sym-800735"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateChromakeyViewportSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 52 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateChromakeyViewportSettings(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & InCameraViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800720)

<a id="sym-800736"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 53 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800723)

<a id="sym-800737"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::IsCameraUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 55 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::IsCameraUsed(const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800718)

<a id="sym-800738"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::CreateProjectionPolicyCameraICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 57 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterViewportConfigurationHelpers_ICVFX::CreateProjectionPolicyCameraICVFX(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & CameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800708)

<a id="sym-800739"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 58 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & CameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800707)

<a id="sym-800740"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_Chromakey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 61 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_Chromakey(FDisplayClusterShaderParameters_ICVFX::FCameraSettings & InOutCameraSettings,const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,const bool bEnableChromakey,const bool bEnableChromakeyMarkers,const FString & InChromakeyViewportId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800721)

Комментарий исходника

```
Configures the camera's chromakey render settings to match the specified configuration settings
```

<a id="sym-800741"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_OverlapChromakey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 68 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_OverlapChromakey(FDisplayClusterShaderParameters_ICVFX::FCameraSettings & InOutCameraSettings,const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,bool bEnableChromakeyMarkers)
```

[Разбор связанной реализации](symbols-0801.md#sym-800722)

<a id="sym-800742"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 70 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraCustomFrustum(const FDisplayClusterConfigurationICVFX_CameraCustomFrustum & InCameraCustomFrustumConfiguration,FDisplayClusterViewport_CustomFrustumSettings & OutCustomFrustumSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800724)

<a id="sym-800743"></a>

## FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLegacyRuntimeICVFXFlagsFromViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_ICVFX.h, строка 76 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLegacyRuntimeICVFXFlagsFromViewportFlags(FDisplayClusterViewport & InOutViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800706)

Комментарий исходника

```
Backward-compatibility bridge: derive legacy EDisplayClusterViewportRuntimeICVFXFlags
from the new EDisplayClusterViewportFlags until the legacy runtime enum is removed.
```

<a id="sym-800744"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateBaseViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 18 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateBaseViewportOCIO(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & InViewportConfiguration)
```

AST · строки 18–34

```
20 Если (!EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera | EDisplayClusterViewportRuntimeICVFXFlags::Chromakey | EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
22   Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings =DstViewport.Configuration->GetStageSettings();
23   Если (const FOpenColorIOColorConversionSettings* OCIOConfiguration = StageSettings ? StageSettings->FindViewportOCIOConfiguration(DstViewport.GetId()) : nullptr)
25     Вызывает ApplyOCIOConfiguration(DstViewport, *OCIOConfiguration)
27     Возвращает true
30   Вызывает DisableOCIOConfiguration(DstViewport)
33 Возвращает false
```

<a id="sym-800745"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateLightcardViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 36 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateLightcardViewportOCIO(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

AST · строки 36–53

```
38 Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
40   Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
41   Если (const FOpenColorIOColorConversionSettings* OCIOConfiguration = StageSettings ? StageSettings->FindLightcardOCIOConfiguration(BaseViewport.GetId()): nullptr)
43     Вызывает ApplyOCIOConfiguration(DstViewport, *OCIOConfiguration)
45     Возвращает true
49   Вызывает DisableOCIOConfiguration(DstViewport)
52 Возвращает false
```

<a id="sym-800746"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateCameraViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 55 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateCameraViewportOCIO(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 55–70

```
57 Если (EnumHasAllFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
59   Если (const FOpenColorIOColorConversionSettings* OCIOConfiguration = InCameraSettings.FindInnerFrustumOCIOConfiguration(DstViewport.GetClusterNodeId()))
61     Вызывает ApplyOCIOConfiguration(DstViewport, *OCIOConfiguration)
63     Возвращает true
66   Вызывает DisableOCIOConfiguration(DstViewport)
69 Возвращает false
```

<a id="sym-800747"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateChromakeyViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 72 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateChromakeyViewportOCIO(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 72–87

```
74 Если (EnumHasAllFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Chromakey))
76   Если (const FOpenColorIOColorConversionSettings* OCIOConfiguration = InCameraSettings.FindChromakeyOCIOConfiguration(DstViewport.GetClusterNodeId()))
78     Вызывает ApplyOCIOConfiguration(DstViewport, *OCIOConfiguration)
80     Возвращает true
83   Вызывает DisableOCIOConfiguration(DstViewport)
86 Возвращает false
```

<a id="sym-800748"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::ApplyOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 89 · function

```
void FDisplayClusterViewportConfigurationHelpers_OpenColorIO::ApplyOCIOConfiguration(FDisplayClusterViewport & DstViewport,const FOpenColorIOColorConversionSettings & InConversionSettings)
```

AST · строки 89–106

```
91 Если (!DstViewport.Configuration->GetRenderFrameSettings().IsEnabledOpenColorIO())
94   Вызывает DisableOCIOConfiguration(DstViewport)
96   Завершает вызов без значения
99 Если (DstViewport.GetOpenColorIO().IsValid() && DstViewport.GetOpenColorIO()->IsConversionSettingsEqual(InConversionSettings))
102   Завершает вызов без значения
105 Вызывает DstViewport.SetOpenColorIO(MakeShared<FDisplayClusterViewport_OpenColorIO>(InConversionSettings))
```

<a id="sym-800749"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::DisableOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 108 · function

```
void FDisplayClusterViewportConfigurationHelpers_OpenColorIO::DisableOCIOConfiguration(FDisplayClusterViewport & DstViewport)
```

Передаёт управление DstViewport.SetOpenColorIO с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 108–112

```
111 Вызывает DstViewport.SetOpenColorIO(nullptr)
```

<a id="sym-800750"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsInnerFrustumViewportOCIOSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 114 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsInnerFrustumViewportOCIOSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 114–117

```
116 Возвращает InCameraSettings.IsInnerFrustumViewportSettingsEqual(InViewport1.GetClusterNodeId(), InViewport2.GetClusterNodeId())
```

<a id="sym-800751"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsChromakeyViewportOCIOSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.cpp, строка 119 · function

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsChromakeyViewportOCIOSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 119–122

```
121 Возвращает InCameraSettings.IsChromakeyViewportSettingsEqual(InViewport1.GetClusterNodeId(), InViewport2.GetClusterNodeId())
```

<a id="sym-800752"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateBaseViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 27 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateBaseViewportOCIO(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & InViewportConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800744)

Комментарий исходника

```
Update OCIO for base viewport (Outer).

@param DstViewport             - Dest viewport object.
@param RootActor               - DCRA object.
@param InViewportConfiguration - Actual viewport configuration.

@return - true if success.
```

<a id="sym-800753"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateLightcardViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 37 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateLightcardViewportOCIO(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800745)

Комментарий исходника

```
Update OCIO for LightCard viewport.

@param DstViewport  - Dest LightCard viewport object.
@param BaseViewport - Base (Outer) viewport object.
@param RootActor    - DCRA object.

@return - true if success.
```

<a id="sym-800754"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateCameraViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 47 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateCameraViewportOCIO(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800746)

Комментарий исходника

```
Update OCIO for InnerFrustum(InCamera) viewport.

@param DstViewport       - Dest InCamera viewport object
@param RootActor         - DCRA object
@param InCameraComponent - InCamera component with configuration

@return - true if success
```

<a id="sym-800755"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateChromakeyViewportOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 57 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::UpdateChromakeyViewportOCIO(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800747)

Комментарий исходника

```
Update OCIO for Chromakey viewport.

@param DstViewport       - Dest InCamera viewport object
@param RootActor         - DCRA object
@param InCameraComponent - InCamera component with configuration

@return - true if success
```

<a id="sym-800756"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsInnerFrustumViewportOCIOSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 67 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsInnerFrustumViewportOCIOSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800750)

Комментарий исходника

```
Compare InnerFrustum OCIO configuration for input viewports

@param InViewport1       - Viewport #1
@param InViewport2       - Viewport #2
@param InCameraComponent - InCamera component with configuration

@return - true if OCIO is equals
```

<a id="sym-800757"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsChromakeyViewportOCIOSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 77 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_OpenColorIO::IsChromakeyViewportOCIOSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800751)

Комментарий исходника

```
Compare Chromakey OCIO configuration for input viewports

@param InViewport1       - Viewport #1
@param InViewport2       - Viewport #2
@param InCameraComponent - InCamera component with configuration

@return - true if OCIO is equals
```

<a id="sym-800758"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::ApplyOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 87 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_OpenColorIO::ApplyOCIOConfiguration(FDisplayClusterViewport & DstViewport,const FOpenColorIOColorConversionSettings & InConversionSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800748)

Комментарий исходника

```
Apply OCIO to viewport.

@param DstViewport       - Dest viewport object
@param InConversionSettings   - OCIO conversion settings

@return - none
```

<a id="sym-800759"></a>

## FDisplayClusterViewportConfigurationHelpers_OpenColorIO::DisableOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_OpenColorIO.h, строка 95 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_OpenColorIO::DisableOCIOConfiguration(FDisplayClusterViewport & DstViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800749)

Комментарий исходника

```
Reset OCIO for viewport.

@param DstViewport       - Dest viewport object

@return - none
```

<a id="sym-800760"></a>

## UE::DisplayCluster::Configuration::PostprocessHelpers::ImplUpdateCustomPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 15 · function

```
void UE::DisplayCluster::Configuration::PostprocessHelpers::ImplUpdateCustomPostprocess(FDisplayClusterViewport & DstViewport,bool bEnabled,const FDisplayClusterConfigurationViewport_CustomPostprocessSettings & InCustomPostprocess,IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass RenderPass)
```

AST · строки 15–25

```
17 Если (bEnabled)
19   Вызывает DstViewport.GetViewport_CustomPostProcessSettings().AddCustomPostProcess(RenderPass, InCustomPostprocess.PostProcessSettings, InCustomPostprocess.BlendWeight, InCustomPostprocess.bIsOneFrame)
21 Иначе
23   Вызывает DstViewport.GetViewport_CustomPostProcessSettings().RemoveCustomPostProcess(RenderPass)
```

<a id="sym-800761"></a>

## UE::DisplayCluster::Configuration::PostprocessHelpers::ImplRemoveCustomPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 27 · function

```
void UE::DisplayCluster::Configuration::PostprocessHelpers::ImplRemoveCustomPostprocess(FDisplayClusterViewport & DstViewport,IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass RenderPass)
```

AST · строки 27–30

```
29 Вызывает DstViewport.GetViewport_CustomPostProcessSettings().RemoveCustomPostProcess(RenderPass)
```

<a id="sym-800762"></a>

## UE::DisplayCluster::Configuration::PostprocessHelpers::ImplBlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 117 · function

```
void UE::DisplayCluster::Configuration::PostprocessHelpers::ImplBlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & PPSettings0,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * PPSettings1,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * PPSettings2,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * PPSettings3)
```

AST с фрагментами · строки 117–160

```
124 Вызывает PP_CONDITIONAL_BLEND(+, , , , AutoExposureBias, , )
125 Вызывает PP_CONDITIONAL_BLEND(+, , , , ColorCorrectionHighlightsMin, , )
126 Вызывает PP_CONDITIONAL_BLEND(+, , , , ColorCorrectionHighlightsMax, , )
127 Вызывает PP_CONDITIONAL_BLEND(+, , , , ColorCorrectionShadowsMax, , )
129 Операция — PP_CONDITIONAL_OVERRIDE(, , WhiteBalance., TemperatureType
130 Вызывает PP_CONDITIONAL_BLEND(+, , , WhiteBalance., WhiteTemp, +, -6500.0f)
131 Вызывает PP_CONDITIONAL_BLEND(+, , , WhiteBalance., WhiteTint, , )
133 Вызывает PP_CONDITIONAL_BLEND(*, Color, , Global., Saturation, , )
134 Вызывает PP_CONDITIONAL_BLEND(*, Color, , Global., Contrast, , )
135 Вызывает PP_CONDITIONAL_BLEND(*, Color, , Global., Gamma, , )
136 Вызывает PP_CONDITIONAL_BLEND(*, Color, , Global., Gain, , )
137 Вызывает PP_CONDITIONAL_BLEND(+, Color, , Global., Offset, , )
139 Вызывает PP_CONDITIONAL_BLEND(*, Color, Shadows, Shadows., Saturation, , )
140 Вызывает PP_CONDITIONAL_BLEND(*, Color, Shadows, Shadows., Contrast, , )
141 Вызывает PP_CONDITIONAL_BLEND(*, Color, Shadows, Shadows., Gamma, , )
142 Вызывает PP_CONDITIONAL_BLEND(*, Color, Shadows, Shadows., Gain, , )
143 Вызывает PP_CONDITIONAL_BLEND(+, Color, Shadows, Shadows., Offset, , )
145 Вызывает PP_CONDITIONAL_BLEND(*, Color, Midtones, Midtones., Saturation, , )
146 Вызывает PP_CONDITIONAL_BLEND(*, Color, Midtones, Midtones., Contrast, , )
147 Вызывает PP_CONDITIONAL_BLEND(*, Color, Midtones, Midtones., Gamma, , )
148 Вызывает PP_CONDITIONAL_BLEND(*, Color, Midtones, Midtones., Gain, , )
149 Вызывает PP_CONDITIONAL_BLEND(+, Color, Midtones, Midtones., Offset, , )
151 Вызывает PP_CONDITIONAL_BLEND(*, Color, Highlights, Highlights., Saturation, , )
152 Вызывает PP_CONDITIONAL_BLEND(*, Color, Highlights, Highlights., Contrast, , )
153 Вызывает PP_CONDITIONAL_BLEND(*, Color, Highlights, Highlights., Gamma, , )
154 Вызывает PP_CONDITIONAL_BLEND(*, Color, Highlights, Highlights., Gain, , )
155 Вызывает PP_CONDITIONAL_BLEND(+, Color, Highlights, Highlights., Offset, , )
157 Вызывает PP_CONDITIONAL_BLEND(+, , , Misc., BlueCorrection, , )
158 Вызывает PP_CONDITIONAL_BLEND(+, , , Misc., ExpandGamut, , )
159 Вызывает PP_CONDITIONAL_BLEND(+, , , Misc., SceneColorTint, , )
```

<a id="sym-800763"></a>

## UE::DisplayCluster::Configuration::PostprocessHelpers::ImplCopyPPSStruct

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 169 · function

```
void UE::DisplayCluster::Configuration::PostprocessHelpers::ImplCopyPPSStruct(bool bIsConditionalCopy,FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * OutViewportPPSettings,FPostProcessSettings * InPPS)
```

AST с фрагментами · строки 169–210

```
171 Если ((OutViewportPPSettings != nullptr) && (InPPS != nullptr))
173   Операция — PP_CONDITIONAL_COPY(, , , AutoExposureBias
174   Операция — PP_CONDITIONAL_COPY(, , , ColorCorrectionHighlightsMin
175   Операция — PP_CONDITIONAL_COPY(, , , ColorCorrectionHighlightsMax
176   Операция — PP_CONDITIONAL_COPY(, , , ColorCorrectionShadowsMax
178   Операция — PP_CONDITIONAL_COPY(, WhiteBalance., , TemperatureType
179   Операция — PP_CONDITIONAL_COPY(, WhiteBalance., , WhiteTemp
180   Операция — PP_CONDITIONAL_COPY(, WhiteBalance., , WhiteTint
182   Вызывает PP_CONDITIONAL_COPY(Color, Global., , Saturation)
183   Вызывает PP_CONDITIONAL_COPY(Color, Global., , Contrast)
184   Вызывает PP_CONDITIONAL_COPY(Color, Global., , Gamma)
185   Вызывает PP_CONDITIONAL_COPY(Color, Global., , Gain)
186   Вызывает PP_CONDITIONAL_COPY(Color, Global., , Offset)
188   Вызывает PP_CONDITIONAL_COPY(Color, Shadows., Shadows, Saturation)
189   Вызывает PP_CONDITIONAL_COPY(Color, Shadows., Shadows, Contrast)
190   Вызывает PP_CONDITIONAL_COPY(Color, Shadows., Shadows, Gamma)
191   Вызывает PP_CONDITIONAL_COPY(Color, Shadows., Shadows, Gain)
192   Вызывает PP_CONDITIONAL_COPY(Color, Shadows., Shadows, Offset)
194   Вызывает PP_CONDITIONAL_COPY(Color, Midtones., Midtones, Saturation)
195   Вызывает PP_CONDITIONAL_COPY(Color, Midtones., Midtones, Contrast)
196   Вызывает PP_CONDITIONAL_COPY(Color, Midtones., Midtones, Gamma)
197   Вызывает PP_CONDITIONAL_COPY(Color, Midtones., Midtones, Gain)
198   Вызывает PP_CONDITIONAL_COPY(Color, Midtones., Midtones, Offset)
200   Вызывает PP_CONDITIONAL_COPY(Color, Highlights., Highlights, Saturation)
201   Вызывает PP_CONDITIONAL_COPY(Color, Highlights., Highlights, Contrast)
202   Вызывает PP_CONDITIONAL_COPY(Color, Highlights., Highlights, Gamma)
203   Вызывает PP_CONDITIONAL_COPY(Color, Highlights., Highlights, Gain)
204   Вызывает PP_CONDITIONAL_COPY(Color, Highlights., Highlights, Offset)
206   Операция — PP_CONDITIONAL_COPY(, Misc., , BlueCorrection
207   Операция — PP_CONDITIONAL_COPY(, Misc., , ExpandGamut
208   Операция — PP_CONDITIONAL_COPY(, Misc., , SceneColorTint
```

<a id="sym-800764"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 215 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 215–246

```
217 Перебор — for (const FDisplayClusterConfigurationViewport_PerNodeColorGrading& ColorGradingProfileIt : InCameraSettings.PerNodeColorGrading)
219   Если (ColorGradingProfileIt.bIsEnabled)
221     Объявляет — const FString* CustomNode1 = ColorGradingProfileIt.ApplyPostProcessToObjects.FindByPredicate([ClusterNodeId = InViewport1.GetClusterNodeId()](const FString& InClusterNodeId) { return ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase); });
226     Объявляет — const FString* CustomNode2 = ColorGradingProfileIt.ApplyPostProcessToObjects.FindByPredicate([ClusterNodeId = InViewport2.GetClusterNodeId()](const FString& InClusterNodeId) { return ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase); });
231     Если (CustomNode1 && CustomNode2)
234       Возвращает true
237     Если (CustomNode1 || CustomNode2)
240       Возвращает false
245 Возвращает true
```

<a id="sym-800765"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual::__anon5e0bf54a0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 222 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual::__anon5e0bf54a0102(const FString& InClusterNodeId)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [ClusterNodeId = InViewport1.GetClusterNodeId()]
223 Возвращает ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase)
```

<a id="sym-800766"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual::__anon5e0bf54a0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 227 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual::__anon5e0bf54a0202(const FString& InClusterNodeId)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [ClusterNodeId = InViewport2.GetClusterNodeId()]
228 Возвращает ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase)
```

<a id="sym-800767"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 248 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 248–307

```
251 Объявляет — const FString& ClusterNodeId = DstViewport.GetClusterNodeId();
252 Вызывает check(!ClusterNodeId.IsEmpty())
254 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
255 Если (!StageSettings)
257   Возвращает false
261 Объявляет — TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings*> PostProcessList;
263 Объявляет — const FDisplayClusterConfigurationViewport_PerNodeColorGrading* ExistPerNodeColorGrading = InCameraSettings.PerNodeColorGrading.FindByPredicate([ClusterNodeId](const FDisplayClusterConfigurationViewport_PerNodeColorGrading& ColorGradingProfileIt) { // Only allowed profiles return ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterNodeId](const FString& ClusterNodeIt) { return ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0; }); });
272 Если (ExistPerNodeColorGrading)
274   Объявляет — const bool bIncludeUseEntireClusterPostProcess = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && ExistPerNodeColorGrading->bEntireClusterColorGrading;
275   Объявляет — const bool bIncludeAllNodesColorGrading = InCameraSettings.AllNodesColorGrading.bEnableInnerFrustumAllNodesColorGrading && ExistPerNodeColorGrading->bAllNodesColorGrading;
278   Если (bIncludeUseEntireClusterPostProcess)
280     Вызывает PostProcessList.Add(&StageSettings->EntireClusterColorGrading.ColorGradingSettings)
284   Если (bIncludeAllNodesColorGrading)
286     Вызывает PostProcessList.Add(&InCameraSettings.AllNodesColorGrading.ColorGradingSettings)
290   Вызывает PostProcessList.Add(&ExistPerNodeColorGrading->ColorGradingSettings)
292 Иначе
292   Если (InCameraSettings.AllNodesColorGrading.bEnableInnerFrustumAllNodesColorGrading)
294     Объявляет — const bool bEnableEntireClusterColorGrading = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && InCameraSettings.AllNodesColorGrading.bEnableEntireClusterColorGrading;
297     Если (bEnableEntireClusterColorGrading)
299       Вызывает PostProcessList.Add(&StageSettings->EntireClusterColorGrading.ColorGradingSettings)
303     Вызывает PostProcessList.Add(&InCameraSettings.AllNodesColorGrading.ColorGradingSettings)
306 Возвращает ImplUpdateFinalPerViewportPostProcessList(DstViewport, PostProcessList)
```

<a id="sym-800768"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading::__anon5e0bf54a0302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 264 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading::__anon5e0bf54a0302(const FDisplayClusterConfigurationViewport_PerNodeColorGrading& ColorGradingProfileIt)
```

Лямбда AST · строки 264–270

```
263 Захват лямбды — [ClusterNodeId]
266 Возвращает ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterNodeId](const FString& ClusterNodeIt) { return ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0; })
```

<a id="sym-800769"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading::__anon5e0bf54a0302::__anon5e0bf54a0402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 267 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading::__anon5e0bf54a0302::__anon5e0bf54a0402(const FString& ClusterNodeIt)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [ClusterNodeId]
268 Возвращает ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0
```

<a id="sym-800770"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateLightcardPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 309 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateLightcardPostProcessSettings(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

AST · строки 309–332

```
311 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
312 Если (!StageSettings)
314   Возвращает false
317 Объявляет — const FDisplayClusterConfigurationICVFX_LightcardSettings& LightcardSettings = StageSettings->Lightcard;
320 Если (LightcardSettings.bEnableOuterViewportColorGrading)
322   Если (ImplUpdateViewportColorGrading(DstViewport, BaseViewport.GetId()))
324     Возвращает true
329 Вызывает PostprocessHelpers::ImplRemoveCustomPostprocess(DstViewport, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::FinalPerViewport)
331 Возвращает false
```

<a id="sym-800771"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 334 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading(FDisplayClusterViewport & DstViewport,const FString & InClusterViewportId)
```

AST · строки 334–369

```
336 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
337 Если (!StageSettings || StageSettings->EnableColorGrading == false)
339   Возвращает false
343 Объявляет — TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings*> PostProcessList;
345 Объявляет — const FDisplayClusterConfigurationViewport_PerViewportColorGrading* ExistPerViewportColorGrading = StageSettings->PerViewportColorGrading.FindByPredicate([InClusterViewportId](const FDisplayClusterConfigurationViewport_PerViewportColorGrading& ColorGradingProfileIt) { return ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([InClusterViewportId](const FString& ViewportNameIt) { return InClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0; }); });
354 Объявляет — const bool bUseEntireClusterPostProcess = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && (!ExistPerViewportColorGrading || ExistPerViewportColorGrading->bIsEntireClusterEnabled);
357 Если (bUseEntireClusterPostProcess)
359   Вызывает PostProcessList.Add(&StageSettings->EntireClusterColorGrading.ColorGradingSettings)
363 Если (ExistPerViewportColorGrading)
365   Вызывает PostProcessList.Add(&ExistPerViewportColorGrading->ColorGradingSettings)
368 Возвращает ImplUpdateFinalPerViewportPostProcessList(DstViewport, PostProcessList)
```

<a id="sym-800772"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading::__anon5e0bf54a0502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 346 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading::__anon5e0bf54a0502(const FDisplayClusterConfigurationViewport_PerViewportColorGrading& ColorGradingProfileIt)
```

Лямбда AST · строки 346–351

```
345 Захват лямбды — [InClusterViewportId]
347 Возвращает ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([InClusterViewportId](const FString& ViewportNameIt) { return InClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0; })
```

<a id="sym-800773"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading::__anon5e0bf54a0502::__anon5e0bf54a0602

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 348 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading::__anon5e0bf54a0502::__anon5e0bf54a0602(const FString& ViewportNameIt)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [InClusterViewportId]
349 Возвращает InClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0
```

<a id="sym-800774"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 371 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

AST · строки 371–466

```
374 Объявляет — const FString& ClusterNodeId = DstViewport.GetClusterNodeId();
375 Объявляет — const FString& ClusterViewportId = DstViewport.GetId();
377 Вызывает check(!ClusterNodeId.IsEmpty())
379 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
380 Если (!StageSettings)
382   Возвращает false
386 Объявляет — TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings*> PostProcessList;
388 Объявляет — const FDisplayClusterConfigurationViewport_PerNodeColorGrading* ExistPerNodeColorGrading = InCameraSettings.PerNodeColorGrading.FindByPredicate([ClusterNodeId](const FDisplayClusterConfigurationViewport_PerNodeColorGrading& ColorGradingProfileIt) { // Only allowed profiles return ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterNodeId](const FString& ClusterNodeIt) { return ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0; }); });
397 Объявляет — const FDisplayClusterConfigurationViewport_PerViewportColorGrading* ExistPerViewportColorGrading = StageSettings->PerViewportColorGrading.FindByPredicate([ClusterViewportId](const FDisplayClusterConfigurationViewport_PerViewportColorGrading& ColorGradingProfileIt) { return ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterViewportId](const FString& ViewportNameIt) { return ClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0; }); });
405 Если (ExistPerNodeColorGrading)
407   Объявляет — const bool bIncludeUseEntireClusterPostProcess = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && ExistPerNodeColorGrading->bEntireClusterColorGrading;
408   Объявляет — const bool bIncludeAllNodesColorGrading = InCameraSettings.AllNodesColorGrading.bEnableInnerFrustumAllNodesColorGrading && ExistPerNodeColorGrading->bAllNodesColorGrading;
411   Если (bIncludeUseEntireClusterPostProcess)
414     Объявляет — const bool bUseEntireClusterPostProcess = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && (!ExistPerViewportColorGrading || ExistPerViewportColorGrading->bIsEntireClusterEnabled);
417     Если (bUseEntireClusterPostProcess)
419       Вызывает PostProcessList.Add(&StageSettings->EntireClusterColorGrading.ColorGradingSettings)
423     Если (ExistPerViewportColorGrading)
425       Вызывает PostProcessList.Add(&ExistPerViewportColorGrading->ColorGradingSettings)
430   Если (bIncludeAllNodesColorGrading)
432     Вызывает PostProcessList.Add(&InCameraSettings.AllNodesColorGrading.ColorGradingSettings)
436   Вызывает PostProcessList.Add(&ExistPerNodeColorGrading->ColorGradingSettings)
438 Иначе
438   Если (InCameraSettings.AllNodesColorGrading.bEnableInnerFrustumAllNodesColorGrading)
440     Объявляет — const bool bEnableEntireClusterColorGrading = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && InCameraSettings.AllNodesColorGrading.bEnableEntireClusterColorGrading;
443     Если (bEnableEntireClusterColorGrading)
446       Объявляет — const bool bUseEntireClusterPostProcess = StageSettings->EntireClusterColorGrading.bEnableEntireClusterColorGrading && (!ExistPerViewportColorGrading || ExistPerViewportColorGrading->bIsEntireClusterEnabled);
449       Если (bUseEntireClusterPostProcess)
451         Вызывает PostProcessList.Add(&StageSettings->EntireClusterColorGrading.ColorGradingSettings)
455       Если (ExistPerViewportColorGrading)
457         Вызывает PostProcessList.Add(&ExistPerViewportColorGrading->ColorGradingSettings)
462     Вызывает PostProcessList.Add(&InCameraSettings.AllNodesColorGrading.ColorGradingSettings)
465 Возвращает ImplUpdateFinalPerViewportPostProcessList(DstViewport, PostProcessList)
```

<a id="sym-800775"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0702

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 389 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0702(const FDisplayClusterConfigurationViewport_PerNodeColorGrading& ColorGradingProfileIt)
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [ClusterNodeId]
391 Возвращает ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterNodeId](const FString& ClusterNodeIt) { return ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0; })
```

<a id="sym-800776"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0702::__anon5e0bf54a0802

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 392 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0702::__anon5e0bf54a0802(const FString& ClusterNodeIt)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [ClusterNodeId]
393 Возвращает ClusterNodeId.Compare(ClusterNodeIt, ESearchCase::IgnoreCase) == 0
```

<a id="sym-800777"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0902

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 398 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0902(const FDisplayClusterConfigurationViewport_PerViewportColorGrading& ColorGradingProfileIt)
```

Лямбда AST · строки 398–403

```
397 Захват лямбды — [ClusterViewportId]
399 Возвращает ColorGradingProfileIt.bIsEnabled && ColorGradingProfileIt.ApplyPostProcessToObjects.ContainsByPredicate([ClusterViewportId](const FString& ViewportNameIt) { return ClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0; })
```

<a id="sym-800778"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0902::__anon5e0bf54a0a02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 400 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport::__anon5e0bf54a0902::__anon5e0bf54a0a02(const FString& ViewportNameIt)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [ClusterViewportId]
401 Возвращает ClusterViewportId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0
```

<a id="sym-800779"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplApplyICVFXCameraPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 468 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplApplyICVFXCameraPostProcessesToViewport(FDisplayClusterViewport & DstViewport,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

AST · строки 468–543

```
470 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
471 Если (!(StageSettings))
473   Завершает вызов без значения
476 Объявляет — const bool bIsLightcardViewport = EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard);
477 Если (bIsLightcardViewport)
481   Завершает вызов без значения
485 Объявляет — const bool bIsInCameraViewport = EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera);
486 Объявляет — const bool bIsOuterViewport = !EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource);
487 Если (!bIsInCameraViewport && !bIsOuterViewport)
489   Завершает вызов без значения
495 Если (EnumHasAnyFlags(InPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXMotionBlur))
497   Вызывает DstViewport.UpdateConfiguration_CameraMotionBlur(GetICVFXCameraMotionBlurParameters(*StageSettings, InSceneCameraComponent, InCfgCameraSettings))
501 Если (EnumHasAnyFlags(InPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXDepthOfFieldCompensation))
503   Вызывает DstViewport.UpdateConfiguration_CameraDepthOfField(GetICVFXCameraDepthOfFieldParameters(*StageSettings, InSceneCameraComponent, InCfgCameraSettings))
507 Если (EnumHasAnyFlags(InPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnablePostProcess))
509   Объявляет — const bool bUseCameraPostprocess = true;
512   Объявляет — FMinimalViewInfo DesiredView;
515   Объявляет — UCineCameraComponent* ActualCineCameraComponent = InSceneCameraComponent.GetActualCineCameraComponent();
516   Если (IDisplayClusterViewport::GetCameraComponentView(ActualCineCameraComponent, DstViewport.GetConfiguration().GetRootActorWorldDeltaSeconds(), bUseCameraPostprocess, DesiredView) && DesiredView.PostProcessBlendWeight > 0)
519     Вызывает FilterPostProcessSettings(DesiredView.PostProcessSettings, InPostProcessingFlags)
522     Вызывает DstViewport.GetViewport_CustomPostProcessSettings().AddCustomPostProcess(IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override, DesiredView.PostProcessSettings, DesiredView.PostProcessBlendWeight, true)
527 Если (EnumHasAnyFlags(InPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableICVFXColorGrading))
529   Если (StageSettings->EnableColorGrading && InCfgCameraSettings.EnableInnerFrustumColorGrading)
531     Если (bIsInCameraViewport)
534       Вызывает ImplUpdateInnerFrustumColorGrading(DstViewport, InCfgCameraSettings)
536     Иначе
536       Если (bIsOuterViewport)
539         Вызывает ImplUpdateInnerFrustumColorGradingForOuterViewport(DstViewport, InCfgCameraSettings)
```

<a id="sym-800780"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::FilterPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 545 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::FilterPostProcessSettings(FPostProcessSettings & InOutPostProcessSettings,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

AST · строки 545–557

```
547 Если (!EnumHasAnyFlags(InPostProcessingFlags, EDisplayClusterViewportCameraPostProcessFlags::EnableDepthOfField))
550   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldFstop значение false
551   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldMinFstop значение false
552   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldBladeCount значение false
553   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldFocalDistance значение false
554   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldSensorWidth значение false
555   Записывает в InOutPostProcessSettings.bOverride_DepthOfFieldSqueezeFactor значение false
```

<a id="sym-800781"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraMotionBlurParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 559 · function

```
FDisplayClusterViewport_CameraMotionBlur FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraMotionBlurParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings)
```

AST · строки 559–593

```
561 Объявляет — FDisplayClusterViewport_CameraMotionBlur OutParameters;
562 Записывает в OutParameters.Mode значение EDisplayClusterViewport_CameraMotionBlur::Undefined
564 Выбор ветви — switch (InCfgCameraSettings.CameraMotionBlur.MotionBlurMode)
566   Ветка EDisplayClusterConfigurationCameraMotionBlurMode::Override
567     Если (ADisplayClusterRootActor* SceneRootActor = Cast<ADisplayClusterRootActor>(InSceneCameraComponent.GetOwner()))
569       Объявляет — UDisplayClusterCameraComponent* OuterCamera = SceneRootActor->GetDefaultCamera();
570       Если (OuterCamera)
572         Записывает в OutParameters.Mode значение EDisplayClusterViewport_CameraMotionBlur::Override
574         Записывает в OutParameters.CameraLocation значение OuterCamera->GetComponentLocation()
575         Записывает в OutParameters.CameraRotation значение OuterCamera->GetComponentRotation()
577         Записывает в OutParameters.TranslationScale значение InCfgCameraSettings.CameraMotionBlur.TranslationScale
580     Выходит из ближайшего цикла или switch — break;
582   Ветка EDisplayClusterConfigurationCameraMotionBlurMode::On
583     Записывает в OutParameters.Mode значение EDisplayClusterViewport_CameraMotionBlur::On
584     Выходит из ближайшего цикла или switch — break;
586   Ветка EDisplayClusterConfigurationCameraMotionBlurMode::Off
587   Ветка default
588     Записывает в OutParameters.Mode значение EDisplayClusterViewport_CameraMotionBlur::Off
589     Выходит из ближайшего цикла или switch — break;
592 Возвращает OutParameters
```

<a id="sym-800782"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraDepthOfFieldParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 595 · function

```
FDisplayClusterViewport_CameraDepthOfField FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraDepthOfFieldParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings)
```

AST · строки 595–605

```
597 Объявляет — FDisplayClusterViewport_CameraDepthOfField OutParameters;
599 Записывает в OutParameters.bEnableDepthOfFieldCompensation значение InCfgCameraSettings.CameraDepthOfField.bEnableDepthOfFieldCompensation
600 Записывает в OutParameters.DistanceToWall значение InCfgCameraSettings.CameraDepthOfField.DistanceToWall
601 Записывает в OutParameters.DistanceToWallOffset значение InCfgCameraSettings.CameraDepthOfField.DistanceToWallOffset
602 Записывает в OutParameters.CompensationLUT значение InCfgCameraSettings.CameraDepthOfField.GetCompensationLUT(InStageSettings)
604 Возвращает OutParameters
```

<a id="sym-800783"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateCustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 607 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateCustomPostProcessSettings(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationViewport_CustomPostprocess & InCustomPostprocessConfiguration)
```

AST · строки 607–613

```
610 Вызывает PostprocessHelpers::ImplUpdateCustomPostprocess(DstViewport, InCustomPostprocessConfiguration.Start.bIsEnabled, InCustomPostprocessConfiguration.Start, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Start)
611 Вызывает PostprocessHelpers::ImplUpdateCustomPostprocess(DstViewport, InCustomPostprocessConfiguration.Override.bIsEnabled, InCustomPostprocessConfiguration.Override, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override)
612 Вызывает PostprocessHelpers::ImplUpdateCustomPostprocess(DstViewport, InCustomPostprocessConfiguration.Final.bIsEnabled, InCustomPostprocessConfiguration.Final, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Final)
```

<a id="sym-800784"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdatePerViewportPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 615 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdatePerViewportPostProcessSettings(FDisplayClusterViewport & DstViewport)
```

AST · строки 615–622

```
617 Если (!ImplUpdateViewportColorGrading(DstViewport, DstViewport.GetId()))
620   Вызывает PostprocessHelpers::ImplRemoveCustomPostprocess(DstViewport, IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::FinalPerViewport)
```

<a id="sym-800785"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyBlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 624 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyBlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & InPPSettings)
```

Передаёт управление PostprocessHelpers::ImplBlendPostProcessSettings с аргументами OutputPP, InPPSettings, nullptr, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(OutputPP, InPPSettings, nullptr, nullptr, nullptr)
```

<a id="sym-800786"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::PerNodeBlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 629 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::PerNodeBlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ClusterPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ViewportPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & PerNodePPSettings)
```

Передаёт управление PostprocessHelpers::ImplBlendPostProcessSettings с аргументами OutputPP, ClusterPPSettings, &ViewportPPSettings, &PerNodePPSettings, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(OutputPP, ClusterPPSettings, &ViewportPPSettings, &PerNodePPSettings, nullptr)
```

<a id="sym-800787"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::BlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 634 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::BlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ClusterPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ViewportPPSettings)
```

Передаёт управление PostprocessHelpers::ImplBlendPostProcessSettings с аргументами OutputPP, ClusterPPSettings, &ViewportPPSettings, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(OutputPP, ClusterPPSettings, &ViewportPPSettings, nullptr, nullptr)
```

<a id="sym-800788"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStructConditional

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 639 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStructConditional(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * OutViewportPPSettings,FPostProcessSettings * InPPS)
```

Передаёт управление PostprocessHelpers::ImplCopyPPSStruct с аргументами true, OutViewportPPSettings, InPPS. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает PostprocessHelpers::ImplCopyPPSStruct(true, OutViewportPPSettings, InPPS)
```

<a id="sym-800789"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStruct

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 644 · function

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStruct(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * OutViewportPPSettings,FPostProcessSettings * InPPS)
```

Передаёт управление PostprocessHelpers::ImplCopyPPSStruct с аргументами false, OutViewportPPSettings, InPPS. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает PostprocessHelpers::ImplCopyPPSStruct(false, OutViewportPPSettings, InPPS)
```

<a id="sym-800790"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 649 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList(FDisplayClusterViewport & DstViewport,const TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * > & InPostProcessList)
```

AST · строки 649–698

```
651 Объявляет — FPostProcessSettings FinalPostProcessSettings;
652 Объявляет — float BlendWeight = 0;
654 Объявляет — const TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings*> PPList = InPostProcessList.FilterByPredicate([](const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings* ColorGradingPtr) { // Skip PostProcess with zero weight return ColorGradingPtr && ColorGradingPtr->BlendWeight > 0; });
661 Вызывает check(PPList.Num() < 4)
663 Выбор ветви — switch (PPList.Num())
665   Ветка 1
666     Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(FinalPostProcessSettings, *PPList[0], nullptr, nullptr, nullptr)
667     Записывает в BlendWeight значение PPList[0]->BlendWeight
668     Выходит из ближайшего цикла или switch — break;
670   Ветка 2
671     Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(FinalPostProcessSettings, *PPList[0], PPList[1], nullptr, nullptr)
672     Записывает в BlendWeight значение PPList[0]->BlendWeight * PPList[1]->BlendWeight
673     Выходит из ближайшего цикла или switch — break;
675   Ветка 3
676     Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(FinalPostProcessSettings, *PPList[0], PPList[1], PPList[2], nullptr)
677     Записывает в BlendWeight значение PPList[0]->BlendWeight * PPList[1]->BlendWeight * PPList[2]->BlendWeight
678     Выходит из ближайшего цикла или switch — break;
680   Ветка 4
681     Вызывает PostprocessHelpers::ImplBlendPostProcessSettings(FinalPostProcessSettings, *PPList[0], PPList[1], PPList[2], PPList[3])
682     Записывает в BlendWeight значение PPList[0]->BlendWeight * PPList[1]->BlendWeight * PPList[2]->BlendWeight * PPList[3]->BlendWeight
683     Выходит из ближайшего цикла или switch — break;
685   Ветка default
686   Ветка 0
687     Возвращает false
690 Если (BlendWeight > 0)
692   Вызывает DstViewport.GetViewport_CustomPostProcessSettings().AddCustomPostProcess(IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::FinalPerViewport, FinalPostProcessSettings, BlendWeight, true)
694   Возвращает true
697 Возвращает false
```

<a id="sym-800791"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList::__anon5e0bf54a0b02

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.cpp, строка 655 · function

```
FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList::__anon5e0bf54a0b02(const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings* ColorGradingPtr)
```

Лямбда AST · строки 655–658

```
654 Захват лямбды — []
657 Возвращает ColorGradingPtr && ColorGradingPtr->BlendWeight > 0
```

<a id="sym-800792"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateCustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 28 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateCustomPostProcessSettings(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationViewport_CustomPostprocess & InCustomPostprocessConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800783)

<a id="sym-800793"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdatePerViewportPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 29 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdatePerViewportPostProcessSettings(FDisplayClusterViewport & DstViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800784)

<a id="sym-800794"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateLightcardPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 31 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::UpdateLightcardPostProcessSettings(FDisplayClusterViewport & DstViewport,FDisplayClusterViewport & BaseViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800770)

<a id="sym-800795"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 34 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::IsInnerFrustumViewportSettingsEqual(const FDisplayClusterViewport & InViewport1,const FDisplayClusterViewport & InViewport2,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800764)

Комментарий исходника

```
return true when same settings used for both viewports
```

<a id="sym-800796"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::BlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 37 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::BlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ClusterPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ViewportPPSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800787)

<a id="sym-800797"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStructConditional

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 38 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStructConditional(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * OutViewportPPSettings,FPostProcessSettings * InPPS)
```

[Разбор связанной реализации](symbols-0801.md#sym-800788)

<a id="sym-800798"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStruct

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 39 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyPPSStruct(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * OutViewportPPSettings,FPostProcessSettings * InPPS)
```

[Разбор связанной реализации](symbols-0801.md#sym-800789)

<a id="sym-800799"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyBlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 41 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::CopyBlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & InPPSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800785)

<a id="sym-800800"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::PerNodeBlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 42 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::PerNodeBlendPostProcessSettings(FPostProcessSettings & OutputPP,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ClusterPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & ViewportPPSettings,const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings & PerNodePPSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800786)

<a id="sym-800801"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplApplyICVFXCameraPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 46 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplApplyICVFXCameraPostProcessesToViewport(FDisplayClusterViewport & DstViewport,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

[Разбор связанной реализации](symbols-0801.md#sym-800779)

Комментарий исходника

```
Initialize PP settings for the viewport from the ICVFX camera component.
```

<a id="sym-800802"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::FilterPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 51 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Postprocess::FilterPostProcessSettings(FPostProcessSettings & InOutPostProcessSettings,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

[Разбор связанной реализации](symbols-0801.md#sym-800780)

Комментарий исходника

```
Applies a filter to the post-processing settings.
Note: If DoF is disabled in InPostProcessingFlags, this causes it to be removed from the PP settings as well.
```

<a id="sym-800803"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 54 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGrading(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800767)

<a id="sym-800804"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 55 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateInnerFrustumColorGradingForOuterViewport(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800774)

<a id="sym-800805"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 56 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateViewportColorGrading(FDisplayClusterViewport & DstViewport,const FString & InClusterViewportId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800771)

<a id="sym-800806"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraMotionBlurParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 59 · prototype

```
FDisplayClusterViewport_CameraMotionBlur FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraMotionBlurParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800781)

Комментарий исходника

```
Gets the MotionBlur parameters of camera
```

<a id="sym-800807"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraDepthOfFieldParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 62 · prototype

```
FDisplayClusterViewport_CameraDepthOfField FDisplayClusterViewportConfigurationHelpers_Postprocess::GetICVFXCameraDepthOfFieldParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,UDisplayClusterICVFXCameraComponent & InSceneCameraComponent,const FDisplayClusterConfigurationICVFX_CameraSettings & InCfgCameraSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800782)

Комментарий исходника

```
Gets the depth of field parameters to store on the display cluster viewport
```

<a id="sym-800808"></a>

## FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Postprocess.h, строка 65 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Postprocess::ImplUpdateFinalPerViewportPostProcessList(FDisplayClusterViewport & DstViewport,const TArray<const FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * > & InPostProcessList)
```

[Разбор связанной реализации](symbols-0801.md#sym-800790)

Комментарий исходника

```
Blend input list of postprocess and set as a FinalPerViewport.
```

<a id="sym-800809"></a>

## UE::DisplayClusterViewport::Configuration::RenderFrameSettings::IsProjectSettingAlphaOutputEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.cpp, строка 98 · function

```
bool UE::DisplayClusterViewport::Configuration::RenderFrameSettings::IsProjectSettingAlphaOutputEnabled()
```

AST · строки 98–109

```
100 Объявляет — static const auto CVarPropagateAlpha = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
101 Если (CVarPropagateAlpha)
103   Объявляет — const bool bPropagateAlpha = CVarPropagateAlpha->GetBool();
105   Возвращает bPropagateAlpha
108 Возвращает false
```

<a id="sym-800810"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::GetAlphaChannelCaptureMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.cpp, строка 115 · function

```
EDisplayClusterRenderFrameAlphaChannelCaptureMode FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::GetAlphaChannelCaptureMode()
```

AST · строки 115–144

```
117 Объявляет — using namespace UE::DisplayClusterViewport::Configuration::RenderFrameSettings;
119 Объявляет — const ECVarDisplayClusterAlphaChannelCaptureMode AlphaChannelCaptureMode = (ECVarDisplayClusterAlphaChannelCaptureMode)FMath::Clamp(GDisplayClusterAlphaChannelCaptureMode, 0, (int32)ECVarDisplayClusterAlphaChannelCaptureMode::COUNT - 1);
120 Выбор ветви — switch (AlphaChannelCaptureMode)
122   Ветка ECVarDisplayClusterAlphaChannelCaptureMode::ThroughTonemapper
123     Возвращает IsProjectSettingAlphaOutputEnabled() // Capture alpha as processed through the tonemapper. ? EDisplayClusterRenderFrameAlphaChannelCaptureMode::ThroughTonemapper // Disable alpha capture when r.PostProcessing.PropagateAlpha is not enabled. : EDisplayClusterRenderFrameAlphaChannelCaptureMode::None
129   Ветка ECVarDisplayClusterAlphaChannelCaptureMode::FXAA
130     Возвращает EDisplayClusterRenderFrameAlphaChannelCaptureMode::FXAA
132   Ветка ECVarDisplayClusterAlphaChannelCaptureMode::Copy
133     Возвращает EDisplayClusterRenderFrameAlphaChannelCaptureMode::Copy
135   Ветка ECVarDisplayClusterAlphaChannelCaptureMode::CopyAA
136     Возвращает EDisplayClusterRenderFrameAlphaChannelCaptureMode::CopyAA
138   Ветка ECVarDisplayClusterAlphaChannelCaptureMode::Disabled
139   Ветка default
140     Выходит из ближайшего цикла или switch — break;
143 Возвращает EDisplayClusterRenderFrameAlphaChannelCaptureMode::None
```

<a id="sym-800811"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::UpdateRenderFrameConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.cpp, строка 146 · function

```
bool FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::UpdateRenderFrameConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const FString & InClusterNodeId,FDisplayClusterViewportConfiguration & InOutConfiguration)
```

AST · строки 146–251

```
151 Объявляет — using namespace UE::DisplayClusterViewport::Configuration::RenderFrameSettings;
153 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = InOutConfiguration.GetRootActor(EDisplayClusterRootActorType::Configuration);
154 Если (!(ConfigurationRootActor))
157   Возвращает false
162 Объявляет — FDisplayClusterRenderFrameSettings NewRenderFrameSettings = InOutConfiguration.GetRenderFrameSettings();
165 Записывает в NewRenderFrameSettings.RenderMode значение InRenderMode
168 Вызывает NewRenderFrameSettings.PreviewMultiGPURendering.Reset()
169 Если (GDisplayClusterPreviewAllowMultiGPURendering)
171   Объявляет — const int32 MinGPUIndex = FMath::Max(0, GDisplayClusterPreviewMultiGPURenderingMinIndex);
172   Объявляет — const int32 MaxGPUIndex = FMath::Max(MinGPUIndex, GDisplayClusterPreviewMultiGPURenderingMaxIndex);
174   Записывает в NewRenderFrameSettings.PreviewMultiGPURendering значение FIntPoint(MinGPUIndex, MaxGPUIndex)
178 Записывает в NewRenderFrameSettings.AlphaChannelCaptureMode значение GetAlphaChannelCaptureMode()
182 Записывает в NewRenderFrameSettings.bEnableAlphaOutput значение GDisplayClusterEnableAlphaChannelRendering && IsProjectSettingAlphaOutputEnabled()
187 Объявляет — const FDisplayClusterConfigurationRenderFrame& InRenderFrameConfiguration = ConfigurationRootActor->GetRenderFrameSettings();
190 Записывает в NewRenderFrameSettings.ClusterRenderTargetRatioMult значение InRenderFrameConfiguration.ClusterRenderTargetRatioMult
191 Записывает в NewRenderFrameSettings.ClusterICVFXInnerViewportRenderTargetRatioMult значение InRenderFrameConfiguration.ClusterICVFXInnerViewportRenderTargetRatioMult
192 Записывает в NewRenderFrameSettings.ClusterICVFXOuterViewportRenderTargetRatioMult значение InRenderFrameConfiguration.ClusterICVFXOuterViewportRenderTargetRatioMult
195 Записывает в NewRenderFrameSettings.ClusterBufferRatioMult значение InRenderFrameConfiguration.ClusterBufferRatioMult
196 Записывает в NewRenderFrameSettings.ClusterICVFXInnerFrustumBufferRatioMult значение InRenderFrameConfiguration.ClusterICVFXInnerFrustumBufferRatioMult
197 Записывает в NewRenderFrameSettings.ClusterICVFXOuterViewportBufferRatioMult значение InRenderFrameConfiguration.ClusterICVFXOuterViewportBufferRatioMult
200 Записывает в NewRenderFrameSettings.bAllowWarpBlend значение InRenderFrameConfiguration.bAllowWarpBlend
203 Записывает в NewRenderFrameSettings.CrossGPUTransfer.bEnable значение GDisplayClusterCrossGPUTransferEnable != 0
204 Записывает в NewRenderFrameSettings.CrossGPUTransfer.bLockSteps значение GDisplayClusterCrossGPUTransferLockSteps != 0
205 Записывает в NewRenderFrameSettings.CrossGPUTransfer.bPullData значение GDisplayClusterCrossGPUTransferPullData != 0
208 Если (NewRenderFrameSettings.IsPreviewRendering())
211   Записывает в NewRenderFrameSettings.bUseDisplayClusterRenderDevice значение false
213 Иначе
216   Объявляет — static IDisplayCluster& DisplayClusterAPI = IDisplayCluster::Get();
217   Записывает в NewRenderFrameSettings.bUseDisplayClusterRenderDevice значение (GEngine->StereoRenderingDevice.IsValid() && DisplayClusterAPI.GetOperationMode() == EDisplayClusterOperationMode::Cluster)
223 Записывает в NewRenderFrameSettings.CurrentNode значение FDisplayClusterRenderFrameSettings::FCurrentClusterNodeSettings()
227 Записывает в NewRenderFrameSettings.CurrentNode.Id значение InClusterNodeId
230 Если (!InClusterNodeId.IsEmpty())
232   Объявляет — const UDisplayClusterConfigurationData* CfgData = ConfigurationRootActor->GetConfigData();
233   Если (const UDisplayClusterConfigurationClusterNode* CfgNodeData = CfgData ? CfgData->GetNode(InClusterNodeId) : nullptr)
236     Записывает в NewRenderFrameSettings.CurrentNode.bRenderHeadless значение CfgNodeData->bRenderHeadless
239     Записывает в NewRenderFrameSettings.CurrentNode.bHasBackbufferMediaOutput значение InOutConfiguration.IsMediaAvailable() && CfgNodeData->MediaSettings.bEnable && CfgNodeData->MediaSettings.IsMediaOutputAssigned()
248 Вызывает InOutConfiguration.SetRenderFrameSettings(NewRenderFrameSettings)
250 Возвращает true
```

<a id="sym-800812"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::PostUpdateRenderFrameConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.cpp, строка 253 · function

```
void FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::PostUpdateRenderFrameConfiguration(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

AST · строки 253–274

```
255 Если (const FDisplayClusterViewportManager* ViewportManager = InOutConfiguration.GetViewportManagerImpl())
257   Объявляет — FDisplayClusterRenderFrameSettings NewRenderFrameSettings = InOutConfiguration.GetRenderFrameSettings();
260   Записывает в NewRenderFrameSettings.bUseAdditionalFrameTargetableForPostprocess значение ViewportManager->PostProcessManager->ShouldUseAdditionalFrameTargetableResource()
261   Записывает в NewRenderFrameSettings.bUseFullSizeFrameTargetableForPostprocess значение ViewportManager->PostProcessManager->ShouldUseFullSizeFrameTargetableResource()
264   Вызывает InOutConfiguration.SetRenderFrameSettings(NewRenderFrameSettings)
267   Записывает в NewRenderFrameSettings.bShouldUseOutputFrameTargetableResources значение ViewportManager->ShouldUseOutputFrameTargetableResources()
268   Записывает в NewRenderFrameSettings.bShouldUseAdditionalFrameTargetableResource значение ViewportManager->ShouldUseAdditionalFrameTargetableResource()
269   Записывает в NewRenderFrameSettings.bShouldUseFullSizeFrameTargetableResource значение ViewportManager->ShouldUseFullSizeFrameTargetableResource()
272   Вызывает InOutConfiguration.SetRenderFrameSettings(NewRenderFrameSettings)
```

<a id="sym-800813"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::UpdateRenderFrameConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.h, строка 59 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::UpdateRenderFrameConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const FString & InClusterNodeId,FDisplayClusterViewportConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800811)

Комментарий исходника

```
Update RenderFrameSettings
```

<a id="sym-800814"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::PostUpdateRenderFrameConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.h, строка 60 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::PostUpdateRenderFrameConfiguration(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800812)

<a id="sym-800815"></a>

## FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::GetAlphaChannelCaptureMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_RenderFrameSettings.h, строка 64 · prototype

```
EDisplayClusterRenderFrameAlphaChannelCaptureMode FDisplayClusterViewportConfigurationHelpers_RenderFrameSettings::GetAlphaChannelCaptureMode()
```

[Разбор связанной реализации](symbols-0801.md#sym-800810)

Комментарий исходника

```
Get alpha channel capture mode (for LightCard, ChromaKey).
```

<a id="sym-800816"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::UpdateICVFXCameraViewportTileSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.cpp, строка 20 · function

```
void FDisplayClusterViewportConfigurationHelpers_Tile::UpdateICVFXCameraViewportTileSettings(FDisplayClusterViewport & InSourceViewport,const FDisplayClusterConfigurationMediaICVFX & InCameraMediaSettings)
```

AST · строки 20–43

```
22 Если (!InSourceViewport.CanSplitIntoTiles() || !InCameraMediaSettings.ShouldMediaICVFXSplitIntoTiles())
25   Записывает в InSourceViewport.GetRenderSettingsImpl().TileSettings значение { }
26   Завершает вызов без значения
30 Объявляет — const FDisplayClusterViewport_OverscanSettings OverscanSettings = FDisplayClusterViewportConfigurationHelpers_Tile::GetTileOverscanSettings(InCameraMediaSettings.TileOverscan);
33 Объявляет — EDisplayClusterViewportTileFlags TileFlags = InCameraMediaSettings.GetMediaICVFXTileFlags(InSourceViewport.GetClusterNodeId());
35 Если (InCameraMediaSettings.TileOverscan.bOptimizeTileOverscan)
37   Обновляет TileFlags операцией |= с EDisplayClusterViewportTileFlags::OptimizeTileOverscan
41 Объявляет — FDisplayClusterViewport_TileSettings& OutTileSettings = InSourceViewport.GetRenderSettingsImpl().TileSettings;
42 Записывает в OutTileSettings значение FDisplayClusterViewport_TileSettings(InCameraMediaSettings.TiledSplitLayout, OverscanSettings, TileFlags)
```

<a id="sym-800817"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetDestRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.cpp, строка 45 · function

```
FIntRect FDisplayClusterViewportConfigurationHelpers_Tile::GetDestRect(const FDisplayClusterViewport_TileSettings & InTileSettings,const FIntRect & InSourceRect)
```

AST · строки 45–70

```
47 Вызывает check(InTileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
49 Объявляет — const FIntPoint SourceSize(InSourceRect.Width(), InSourceRect.Height());
50 Объявляет — const FIntPoint TileSize(FMath::RoundToZero(float(SourceSize.X) / InTileSettings.GetSize().X), FMath::RoundToZero(float(SourceSize.Y) / InTileSettings.GetSize().Y));
51 Объявляет — const FIntPoint TilePos(InTileSettings.GetPos().X * TileSize.X, InTileSettings.GetPos().Y * TileSize.Y);
54 Объявляет — const FIntPoint DestPos = InSourceRect.Min + TilePos;
57 Объявляет — FIntPoint DestSize(TileSize);
60 Если ((InTileSettings.GetPos().X + 1) == InTileSettings.GetSize().X)
62   Записывает в DestSize.X значение SourceSize.X - TilePos.X
64 Если ((InTileSettings.GetPos().Y + 1) == InTileSettings.GetSize().Y)
66   Записывает в DestSize.Y значение SourceSize.Y - TilePos.Y
69 Возвращает FIntRect(DestPos, DestPos + DestSize)
```

<a id="sym-800818"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.cpp, строка 72 · function

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport(FDisplayClusterViewport & InSourceViewport,const FIntPoint & InTilePos)
```

AST · строки 72–201

```
76 Объявляет — const FDisplayClusterViewport_RenderSettings& SourceRenderSettings = InSourceViewport.GetRenderSettings();
77 Если (SourceRenderSettings.TileSettings.GetType() != EDisplayClusterViewportTileType::Source)
79   Возвращает nullptr
82 Объявляет — const FIntPoint& InTileSize = SourceRenderSettings.TileSettings.GetSize();
83 Объявляет — const EDisplayClusterViewportFlags TileViewportUsage = InSourceViewport.ViewportFlags | EDisplayClusterViewportFlags::TileViewport;
84 Объявляет — const FString& TileViewportBaseId = InSourceViewport.ViewportBaseId;
86 Объявляет — FDisplayClusterViewport* TileViewport = InSourceViewport.Configuration->FindViewport( TileViewportBaseId, TileViewportUsage, &InTilePos);
88 Если (!TileViewport)
90   Записывает в TileViewport значение InSourceViewport.Configuration->CreateViewport( TileViewportBaseId, InSourceViewport.Configuration->CreateProjectionPolicy_TileViewport(TileViewportBaseId, TileViewportUsage, InTilePos), TileViewportUsage, &InTilePos)
99 Если (TileViewport)
104   Вызывает TileViewport->ResetRuntimeParameters(InSourceViewport.GetViewportConfigurationData())
105   Объявляет — const EDisplayClusterViewportMediaState SavedTileViewportMediaStates = TileViewport->GetRenderSettings().GetMediaStates();
108   Объявляет — FDisplayClusterViewport_RenderSettings& InOutRenderSettings = TileViewport->GetRenderSettingsImpl();
111   Записывает в InOutRenderSettings значение SourceRenderSettings
114   Вызывает InOutRenderSettings.AssignMediaStates(SavedTileViewportMediaStates)
117   Записывает в InOutRenderSettings.bVisible значение false
124   Записывает в InOutRenderSettings.CustomFrustumSettings значение FDisplayClusterViewport_CustomFrustumSettings()
127   Записывает в InOutRenderSettings.OverscanSettings значение SourceRenderSettings.TileSettings.GetOverscanSettings()
141   Операция — using EMarginSide = UE::Math::EMarginSetSideIndex;
142   Объявляет — auto OptimizeSize = [&](const EMarginSide InSideIndex) { if (SourceRenderSettings.TileSettings.HasAnyTileFlags(EDisplayClusterViewportTileFlags::OptimizeTileOverscan)) { InOutRenderSettings.OverscanSettings[InSideIndex] = 0; } };
150   Если (InTilePos.X == 0)
152     Вызывает OptimizeSize(EMarginSide::Left)
154   Если (InTilePos.Y == 0)
156     Вызывает OptimizeSize(EMarginSide::Top)
158   Если (InTilePos.X == (InTileSize.X - 1))
160     Вызывает OptimizeSize(EMarginSide::Right)
162   Если (InTilePos.Y == (InTileSize.Y - 1))
164     Вызывает OptimizeSize(EMarginSide::Bottom)
169   Объявляет — const EDisplayClusterViewportTileFlags TileFlags = InSourceViewport.GetRenderSettings().TileSettings.GetTileFlags();
172   Записывает в InOutRenderSettings.TileSettings значение FDisplayClusterViewport_TileSettings(InSourceViewport.GetId(), InTilePos, InTileSize, TileFlags)
178   Вызывает TileViewport->SetOpenColorIO(InSourceViewport.GetOpenColorIO())
181   Записывает в TileViewport->GetCustomPostProcessSettings() значение InSourceViewport.GetCustomPostProcessSettings()
184   Записывает в TileViewport->GetVisibilitySettingsImpl() значение InSourceViewport.GetVisibilitySettingsImpl()
187   Записывает в TileViewport->GetCameraMotionBlurImpl() значение InSourceViewport.GetCameraMotionBlurImpl()
188   Записывает в TileViewport->GetCameraDepthOfFieldImpl() значение InSourceViewport.GetCameraDepthOfFieldImpl()
200 Возвращает TileViewport
```

<a id="sym-800819"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport::__anone3d717930102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.cpp, строка 143 · function

```
FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport::__anone3d717930102(const EMarginSide InSideIndex)
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [&]
144 Если (SourceRenderSettings.TileSettings.HasAnyTileFlags(EDisplayClusterViewportTileFlags::OptimizeTileOverscan))
146   Записывает в InOutRenderSettings.OverscanSettings[InSideIndex] значение 0
```

<a id="sym-800820"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetTileOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.cpp, строка 203 · function

```
FDisplayClusterViewport_OverscanSettings FDisplayClusterViewportConfigurationHelpers_Tile::GetTileOverscanSettings(const FDisplayClusterConfigurationTile_Overscan & InTileOverscan)
```

AST · строки 203–271

```
205 Объявляет — FDisplayClusterViewport_OverscanSettings OutOverscanSettings;
207 Если (InTileOverscan.bOversize)
209   Записывает в OutOverscanSettings.bOversize значение true
212 Если (InTileOverscan.bEnabled)
214   Выбор ветви — switch (InTileOverscan.Mode)
216     Ветка EDisplayClusterConfigurationViewportOverscanMode::Percent
217       Записывает в OutOverscanSettings.bEnabled значение true
218       Записывает в OutOverscanSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Percent
221       Вызывает OutOverscanSettings.AssignMargins(FMarginSet(.01f * InTileOverscan.AllSides))
223       Выходит из ближайшего цикла или switch — break;
225     Ветка EDisplayClusterConfigurationViewportOverscanMode::Pixels
226       Записывает в OutOverscanSettings.bEnabled значение true
227       Записывает в OutOverscanSettings.Unit значение EDisplayClusterViewport_FrustumUnit::Pixels
229       Вызывает OutOverscanSettings.AssignMargins(FMarginSet(InTileOverscan.AllSides))
231       Выходит из ближайшего цикла или switch — break;
233     Ветка default
234       Выходит из ближайшего цикла или switch — break;
240 Если (!OutOverscanSettings.bEnabled)
242   Возвращает OutOverscanSettings
245 Выбор ветви — switch (InTileOverscan.OverscanBlendMode)
247   Ветка EDisplayClusterConfigurationViewportOverscanBlendMode::Percent25
248     Записывает в OutOverscanSettings.bApplyTileEdgeBlend значение true
249     Записывает в OutOverscanSettings.TileEdgeBlendPercentage значение 0.25f
250     Выходит из ближайшего цикла или switch — break;
252   Ветка EDisplayClusterConfigurationViewportOverscanBlendMode::Percent50
253     Записывает в OutOverscanSettings.bApplyTileEdgeBlend значение true
254     Записывает в OutOverscanSettings.TileEdgeBlendPercentage значение 0.50f
255     Выходит из ближайшего цикла или switch — break;
257   Ветка EDisplayClusterConfigurationViewportOverscanBlendMode::Percent75
258     Записывает в OutOverscanSettings.bApplyTileEdgeBlend значение true
259     Записывает в OutOverscanSettings.TileEdgeBlendPercentage значение 0.75f
260     Выходит из ближайшего цикла или switch — break;
262   Ветка EDisplayClusterConfigurationViewportOverscanBlendMode::Disable
263   Ветка default
264     Записывает в OutOverscanSettings.bApplyTileEdgeBlend значение false
265     Записывает в OutOverscanSettings.TileEdgeBlendPercentage значение 0.0f
266     Выходит из ближайшего цикла или switch — break;
270 Возвращает OutOverscanSettings
```

<a id="sym-800821"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.h, строка 21 · prototype

```
FDisplayClusterViewport * FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport(FDisplayClusterViewport & InSourceViewport,const FIntPoint & TilePos)
```

[Разбор связанной реализации](symbols-0801.md#sym-800818)

Комментарий исходника

```
Get or create a new tile viewport from source.
```

<a id="sym-800822"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::UpdateICVFXCameraViewportTileSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.h, строка 25 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Tile::UpdateICVFXCameraViewportTileSettings(FDisplayClusterViewport & InSourceViewport,const FDisplayClusterConfigurationMediaICVFX & InCameraMediaSettings)
```

[Разбор связанной реализации](symbols-0801.md#sym-800816)

Комментарий исходника

```
Get tile settings for the camera viewport.
```

<a id="sym-800823"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetDestRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.h, строка 28 · prototype

```
FIntRect FDisplayClusterViewportConfigurationHelpers_Tile::GetDestRect(const FDisplayClusterViewport_TileSettings & InTileSettings,const FIntRect & InSourceRect)
```

[Разбор связанной реализации](symbols-0801.md#sym-800817)

Комментарий исходника

```
Get a tile viewport rect inside the rect of the source viewport.
```

<a id="sym-800824"></a>

## FDisplayClusterViewportConfigurationHelpers_Tile::GetTileOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Tile.h, строка 31 · prototype

```
FDisplayClusterViewport_OverscanSettings FDisplayClusterViewportConfigurationHelpers_Tile::GetTileOverscanSettings(const FDisplayClusterConfigurationTile_Overscan & InTileOverscan)
```

[Разбор связанной реализации](symbols-0801.md#sym-800820)

Комментарий исходника

```
Get tile overscan settings.
```

<a id="sym-800825"></a>

## UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectActorComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 21 · function

```
void UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectActorComponents(AActor & InActor,TSet<FPrimitiveComponentId> & OutComponentsList,const FDisplayClusterViewport * InShowOnlyViewport)
```

AST · строки 21–39

```
23 Если (InShowOnlyViewport)
25   Если (!FDisplayClusterViewportConfigurationHelpers_Visibility::IsActorVisibleForViewport(*InShowOnlyViewport, InActor))
28     Завершает вызов без значения
32 Перебор — for (const UActorComponent* Component : InActor.GetComponents())
34   Если (const UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
36     Вызывает OutComponentsList.Add(PrimComp->GetPrimitiveSceneId())
```

<a id="sym-800826"></a>

## UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectActorsFromLayers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 42 · function

```
void UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectActorsFromLayers(UWorld * InCurrentWorld,const TArray<FActorLayer> & InActorLayers,TArray<TSoftObjectPtr<AActor>> & OutActorsList)
```

AST · строки 42–78

```
44 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DisplayClusterViewport_ImplCollectActorsFromLayers)
46 Объявляет — TSet<FName> ActorLayerNames;
47 Вызывает ActorLayerNames.Reserve(InActorLayers.Num())
50 Перебор — for (const FActorLayer& ActorLayerIt : InActorLayers)
52   Если (!ActorLayerIt.Name.IsNone())
54     Вызывает ActorLayerNames.Add(ActorLayerIt.Name)
58 Если (!ActorLayerNames.IsEmpty())
61   Перебор — for (const TWeakObjectPtr<AActor> ActorWeakPtr : FActorRange(InCurrentWorld))
63     Если (ActorWeakPtr.IsValid())
66       Объявляет — bool bActorFoundOnSourceLayers = false;
67       Перебор — for (const FName& ActorLayerNameIt : ActorLayerNames)
69         Если (!ActorLayerNameIt.IsNone() && ActorWeakPtr->Layers.Contains(ActorLayerNameIt))
71           Вызывает OutActorsList.Add(ActorWeakPtr.Get())
72           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800827"></a>

## UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 80 · function

```
void UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(FDisplayClusterViewportConfiguration & InConfiguration,const FDisplayClusterConfigurationICVFX_VisibilityList & InVisibilityList,TSet<FPrimitiveComponentId> & OutAdditionalComponentsList,const FDisplayClusterViewport * InShowOnlyViewport=nullptr)
```

AST · строки 80–138

```
82 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DisplayCluster_ImplCollectComponentsFromVisibilityList)
85 Если (!InVisibilityList.RootActorComponentNames.IsEmpty())
87   Объявляет — bool bCanRenderPrimitives = true;
88   Если (InShowOnlyViewport)
91     Если (!FDisplayClusterViewportConfigurationHelpers_Visibility::IsLightcardViewportRenderable(*InShowOnlyViewport))
94       Записывает в bCanRenderPrimitives значение false
98   Если (bCanRenderPrimitives)
100     Если (ADisplayClusterRootActor* SceneRootActor = InConfiguration.GetRootActor(EDisplayClusterRootActorType::Scene))
103       Вызывает SceneRootActor->FindPrimitivesByName(InVisibilityList.RootActorComponentNames, OutAdditionalComponentsList, true)
108 Объявляет — auto CollectActorRefs = [&](UWorld* CurrentWorld, const TArray<TSoftObjectPtr<AActor>>& InActorRefs) { for (const TSoftObjectPtr<AActor>& ActorSOPtrIt : InActorRefs) { if (ActorSOPtrIt.IsValid()) { if (ActorSOPtrIt->GetWorld() == CurrentWorld) { ImplCollectActorComponents(*ActorSOPtrIt.Get(), OutAdditionalComponentsList, InShowOnlyViewport); } else if(CurrentWorld) { // re-reference to the current world // Not implemented. //! } } } };
128 Объявляет — UWorld* CurrentWorld = InConfiguration.GetCurrentWorld();
131 Объявляет — TArray<TSoftObjectPtr<AActor>> ActorsFromLayers;
132 Вызывает ImplCollectActorsFromLayers(CurrentWorld, InVisibilityList.ActorLayers, ActorsFromLayers)
135 Вызывает CollectActorRefs(CurrentWorld, InVisibilityList.Actors)
136 Вызывает CollectActorRefs(CurrentWorld, InVisibilityList.AutoAddedActors)
137 Вызывает CollectActorRefs(CurrentWorld, ActorsFromLayers)
```

<a id="sym-800828"></a>

## UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList::__anon93481f0d0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 109 · function

```
UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList::__anon93481f0d0102(UWorld* CurrentWorld, const TArray<TSoftObjectPtr<AActor>>& InActorRefs)
```

Лямбда AST · строки 109–126

```
108 Захват лямбды — [&]
110 Перебор — for (const TSoftObjectPtr<AActor>& ActorSOPtrIt : InActorRefs)
112   Если (ActorSOPtrIt.IsValid())
114     Если (ActorSOPtrIt->GetWorld() == CurrentWorld)
116       Вызывает ImplCollectActorComponents(*ActorSOPtrIt.Get(), OutAdditionalComponentsList, InShowOnlyViewport)
118     Иначе
118       Если (CurrentWorld)
```

<a id="sym-800829"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 141 · function

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_VisibilityList & InVisibilityList,const FDisplayClusterConfigurationICVFX_CameraSettings * InCameraSettings)
```

AST · строки 141–199

```
146 Объявляет — TSet<FPrimitiveComponentId> ComponentsList;
147 Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(*DstViewport.Configuration, InVisibilityList, ComponentsList, &DstViewport)
150 Вызывает DstViewport.GetVisibilitySettingsImpl().SetVisibilityModeAndComponentsList(EDisplayClusterViewport_VisibilityMode::ShowOnly, ComponentsList)
152 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = DstViewport.Configuration->GetStageSettings();
153 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = DstViewport.Configuration->GetRootActor(EDisplayClusterRootActorType::Configuration);
154 Если (!StageSettings || !ConfigurationRootActor)
156   Завершает вызов без значения
160 Объявляет — TSet<FPrimitiveComponentId> EntireClusterHiddenComponentsList;
161 Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList( DstViewport.Configuration.Get(), StageSettings->HideList, EntireClusterHiddenComponentsList)
163 Вызывает DstViewport.GetVisibilitySettingsImpl().AddExcludedComponents(EntireClusterHiddenComponentsList)
166 Объявляет — const FString& ParentViewportId = DstViewport.GetRenderSettings().GetParentViewportId();
167 Объявляет — const bool bLightcardViewport = EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard);
168 Если (bLightcardViewport && !ParentViewportId.IsEmpty())
171   Объявляет — TSet<FPrimitiveComponentId> OuterViewportHiddenComponentsList;
172   Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList( DstViewport.Configuration.Get(), StageSettings->OuterViewportHideList, OuterViewportHiddenComponentsList)
174   Вызывает DstViewport.GetVisibilitySettingsImpl().AddExcludedComponents(OuterViewportHiddenComponentsList)
177   Объявляет — const UDisplayClusterConfigurationData* ConfigData = ConfigurationRootActor->GetConfigData();
178   Если (const UDisplayClusterConfigurationViewport* ViewportCfg = ConfigData ? ConfigData->GetViewport(DstViewport.ClusterNodeId, ParentViewportId) : nullptr)
181     Объявляет — TSet<FPrimitiveComponentId> PerViewportHiddenComponentsList;
182     Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList( DstViewport.Configuration.Get(), ViewportCfg->RenderSettings.HiddenContent, PerViewportHiddenComponentsList)
185     Вызывает DstViewport.GetVisibilitySettingsImpl().AddExcludedComponents(PerViewportHiddenComponentsList)
190 Объявляет — const bool bChromakeyViewport = EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Chromakey);
191 Если (bChromakeyViewport && InCameraSettings)
194   Объявляет — TSet<FPrimitiveComponentId> CameraHiddenComponentsList;
195   Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList( DstViewport.Configuration.Get(), InCameraSettings->CameraHideList, CameraHiddenComponentsList)
197   Вызывает DstViewport.GetVisibilitySettingsImpl().AddExcludedComponents(CameraHiddenComponentsList)
```

<a id="sym-800830"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::AppendHideList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 201 · function

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::AppendHideList_ICVFX(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_VisibilityList & InHideList)
```

AST · строки 201–207

```
203 Объявляет — TSet<FPrimitiveComponentId> ComponentsList;
204 Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(*DstViewport.Configuration, InHideList, ComponentsList)
206 Вызывает DstViewport.GetVisibilitySettingsImpl().AppendVisibilityComponentsList(EDisplayClusterViewport_VisibilityMode::Hide, ComponentsList)
```

<a id="sym-800831"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateHideList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 209 · function

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateHideList_ICVFX(FDisplayClusterViewportConfiguration & InConfiguration,TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & DstViewports)
```

AST · строки 209–265

```
211 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = InConfiguration.GetRootActor(EDisplayClusterRootActorType::Configuration);
212 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = InConfiguration.GetStageSettings();
214 Если (!DstViewports.IsEmpty() && ConfigurationRootActor && StageSettings)
216   Объявляет — TSet<FPrimitiveComponentId> ComponentsList;
219   Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(InConfiguration, StageSettings->HideList, ComponentsList)
222   Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(InConfiguration, StageSettings->Lightcard.ShowOnlyList, ComponentsList)
225   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ConfigurationRootActorCameras;
226   Вызывает ConfigurationRootActor->GetComponents(ConfigurationRootActorCameras)
227   Перебор — for (const UDisplayClusterICVFXCameraComponent* ConfigurationCameraIt : ConfigurationRootActorCameras)
229     Если (const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* ChromakeyRenderSettings = ConfigurationCameraIt ? ConfigurationCameraIt->GetCameraSettingsICVFX().Chromakey.GetChromakeyRenderSettings(*StageSettings) : nullptr)
232       Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(InConfiguration, ChromakeyRenderSettings->ShowOnlyList, ComponentsList)
236   Объявляет — TSet<FPrimitiveComponentId> OuterComponentsList;
237   Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(InConfiguration, StageSettings->OuterViewportHideList, OuterComponentsList)
240   Перебор — for (TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : DstViewports)
242     Если (ViewportIt.IsValid())
244       Вызывает ViewportIt->GetVisibilitySettingsImpl().SetVisibilityModeAndComponentsList(EDisplayClusterViewport_VisibilityMode::Hide, ComponentsList)
247       Если (EnumHasAllFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target))
249         Вызывает ViewportIt->GetVisibilitySettingsImpl().AppendVisibilityComponentsList(EDisplayClusterViewport_VisibilityMode::Hide, OuterComponentsList)
252       Если (const UDisplayClusterConfigurationData* ConfigData = ConfigurationRootActor->GetConfigData())
255         Если (const UDisplayClusterConfigurationViewport* SourceViewport = ConfigData->GetViewport(ViewportIt->ClusterNodeId, ViewportIt->ViewportId))
257           Объявляет — TSet<FPrimitiveComponentId> ViewportSpecificComponentList;
258           Вызывает UE::DisplayCluster::Configuration::VisibilityHelpers::ImplCollectComponentsFromVisibilityList(InConfiguration, SourceViewport->RenderSettings.HiddenContent, ViewportSpecificComponentList)
259           Вызывает ViewportIt->GetVisibilitySettingsImpl().AppendVisibilityComponentsList(EDisplayClusterViewport_VisibilityMode::Hide, ViewportSpecificComponentList)
```

<a id="sym-800832"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::IsLightcardViewportRenderable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 267 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Visibility::IsLightcardViewportRenderable(const FDisplayClusterViewport & InViewport,const EDisplayClusterConfigurationICVFX_PerLightcardRenderMode PerLightcardRenderMode)
```

AST · строки 267–303

```
269 Объявляет — const EDisplayClusterViewportRuntimeICVFXFlags RuntimeFlags = InViewport.GetRenderSettingsICVFX().RuntimeFlags;
270 Если (EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard | EDisplayClusterViewportRuntimeICVFXFlags::UVLightcard))
272   Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = InViewport.Configuration->GetStageSettings();
274   Объявляет — const UDisplayClusterConfigurationViewport* ViewportConfiguration = nullptr;
275   Если (EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Lightcard))
279     Записывает в ViewportConfiguration значение InViewport.GetViewportConfigurationData()
282   Если (StageSettings)
285     Объявляет — const EDisplayClusterShaderParametersICVFX_LightCardRenderMode LightCardRenderMode = StageSettings->Lightcard.GetLightCardRenderMode(PerLightcardRenderMode, ViewportConfiguration);
286     Выбор ветви — switch (LightCardRenderMode)
288       Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
289         Возвращает EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::UnderInFrustum)
291       Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
292         Возвращает EnumHasAnyFlags(RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::OverInFrustum)
294       Ветка default
295         Выходит из ближайшего цикла или switch — break;
298     Возвращает false
302 Возвращает true
```

<a id="sym-800833"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::IsActorVisibleForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.cpp, строка 305 · function

```
bool FDisplayClusterViewportConfigurationHelpers_Visibility::IsActorVisibleForViewport(const FDisplayClusterViewport & InViewport,AActor & InActor)
```

AST · строки 305–320

```
307 Объявляет — using namespace UE::DisplayCluster::Configuration::VisibilityHelpers;
310 Объявляет — EDisplayClusterConfigurationICVFX_PerLightcardRenderMode PerLightcardRenderMode = EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Default;
311 Если (InActor.IsA<ADisplayClusterLightCardActor>())
313   Если (const ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(&InActor))
315     Записывает в PerLightcardRenderMode значение LightCardActor->PerLightcardRenderMode
319 Возвращает IsLightcardViewportRenderable(InViewport, PerLightcardRenderMode)
```

<a id="sym-800834"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.h, строка 21 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateShowOnlyList_ICVFX(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_VisibilityList & InVisibilityList,const FDisplayClusterConfigurationICVFX_CameraSettings * InCameraSettings=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800829)

Комментарий исходника

```
Update ShowOnly list for 3D-LC and CK viewports
```

<a id="sym-800835"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateHideList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.h, строка 24 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateHideList_ICVFX(FDisplayClusterViewportConfiguration & InConfiguration,TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & DstViewports)
```

[Разбор связанной реализации](symbols-0801.md#sym-800831)

Комментарий исходника

```
Update hide lists for DstViewports (lightcards, chromakey, stage settings hide list, outer viewports hide list, etc)
```

<a id="sym-800836"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::AppendHideList_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.h, строка 27 · prototype

```
void FDisplayClusterViewportConfigurationHelpers_Visibility::AppendHideList_ICVFX(FDisplayClusterViewport & DstViewport,const FDisplayClusterConfigurationICVFX_VisibilityList & InHideList)
```

[Разбор связанной реализации](symbols-0801.md#sym-800830)

Комментарий исходника

```
Append to exist hide list (must be call after UpdateHideList_ICVFX)
```

<a id="sym-800837"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::IsActorVisibleForViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.h, строка 33 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Visibility::IsActorVisibleForViewport(const FDisplayClusterViewport & InViewport,AActor & InActor)
```

[Разбор связанной реализации](symbols-0801.md#sym-800833)

Комментарий исходника

```
Returns true if this actor can be rendered for the viewport.
For Example:
  The LightCard actor has a property that determines which of the two LightCard viewports it should be rendered in.
```

<a id="sym-800838"></a>

## FDisplayClusterViewportConfigurationHelpers_Visibility::IsLightcardViewportRenderable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationHelpers_Visibility.h, строка 36 · prototype

```
bool FDisplayClusterViewportConfigurationHelpers_Visibility::IsLightcardViewportRenderable(const FDisplayClusterViewport & InViewport,const EDisplayClusterConfigurationICVFX_PerLightcardRenderMode PerLightcardRenderMode=EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Default)
```

[Разбор связанной реализации](symbols-0801.md#sym-800832)

Комментарий исходника

```
Returns true if the viewport is of type lightcard and can be rendered.
```

<a id="sym-800839"></a>

## FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.cpp, строка 15 · function

```
IDisplayClusterViewportManagerProxy * FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread() const
```

Возвращает результат GetViewportManagerProxyImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает GetViewportManagerProxyImpl()
```

<a id="sym-800840"></a>

## FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.cpp, строка 22 · function

```
void FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread(const FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 22–38

```
25 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterUpdateConfigurationProxy)( [ConfigurationProxy = SharedThis(this) , RenderFrameSettingsCopy = new FDisplayClusterRenderFrameSettings(InConfiguration.GetRenderFrameSettings()) ](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportConfiguration_UpdateConfigurationProxy, "nDisplay_ViewportConfiguration_UpdateConfigurationProxy"); if (RenderFrameSettingsCopy) { ConfigurationProxy->RenderFrameSettings = *RenderFrameSettingsCopy; delete RenderFrameSettingsCopy; } })
```

<a id="sym-800841"></a>

## FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread::__anon9c3f7e750102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.cpp, строка 29 · function

```
FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread::__anon9c3f7e750102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 29–37

```
26 Захват лямбды — [ConfigurationProxy = SharedThis(this) , RenderFrameSettingsCopy = new FDisplayClusterRenderFrameSettings(InConfiguration.GetRenderFrameSettings()) ]
30 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_ViewportConfiguration_UpdateConfigurationProxy, "nDisplay_ViewportConfiguration_UpdateConfigurationProxy")
32 Если (RenderFrameSettingsCopy)
34   Записывает в ConfigurationProxy->RenderFrameSettings значение *RenderFrameSettingsCopy
35   Операция — delete RenderFrameSettingsCopy
```

<a id="sym-800842"></a>

## FDisplayClusterViewportConfigurationProxy::FDisplayClusterViewportConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 18 · prototype

```
FDisplayClusterViewportConfigurationProxy::FDisplayClusterViewportConfigurationProxy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800843"></a>

## FDisplayClusterViewportConfigurationProxy::~FDisplayClusterViewportConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 19 · prototype

```
FDisplayClusterViewportConfigurationProxy::~FDisplayClusterViewportConfigurationProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800844"></a>

## FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 23 · prototype

```
IDisplayClusterViewportManagerProxy * FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800839)

Комментарий исходника

```
~ BEGIN IDisplayClusterViewportConfigurationProxy
```

<a id="sym-800845"></a>

## FDisplayClusterViewportConfigurationProxy::IsPreviewRendering_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 25 · function

```
bool FDisplayClusterViewportConfigurationProxy::IsPreviewRendering_RenderThread() const
```

AST · строки 25–30

```
27 Вызывает check(IsInRenderingThread())
29 Возвращает RenderFrameSettings.IsPreviewRendering()
```

<a id="sym-800846"></a>

## FDisplayClusterViewportConfigurationProxy::IsICVFXEnabled_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 32 · function

```
bool FDisplayClusterViewportConfigurationProxy::IsICVFXEnabled_RenderThread() const
```

AST · строки 32–37

```
34 Вызывает check(IsInRenderingThread())
36 Возвращает RenderFrameSettings.IsICVFXEnabled()
```

<a id="sym-800847"></a>

## FDisplayClusterViewportConfigurationProxy::GetRenderMode_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 39 · function

```
EDisplayClusterRenderFrameMode FDisplayClusterViewportConfigurationProxy::GetRenderMode_RenderThread() const
```

AST · строки 39–44

```
41 Вызывает check(IsInRenderingThread())
43 Возвращает RenderFrameSettings.RenderMode
```

<a id="sym-800848"></a>

## FDisplayClusterViewportConfigurationProxy::GetClusterNodeId_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 46 · function

```
const FString & FDisplayClusterViewportConfigurationProxy::GetClusterNodeId_RenderThread() const
```

Границы Ctags · строки 46–51

```
48 Вызывает check(IsInRenderingThread())
50 Возвращает RenderFrameSettings.CurrentNode.Id
```

<a id="sym-800849"></a>

## FDisplayClusterViewportConfigurationProxy::Initialize_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 56 · function

```
void FDisplayClusterViewportConfigurationProxy::Initialize_GameThread(const TSharedPtr<FDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> & InViewportManagerProxy)
```

Выполняет присваивание ViewportManagerProxyWeakPtr из InViewportManagerProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в ViewportManagerProxyWeakPtr значение InViewportManagerProxy
```

<a id="sym-800850"></a>

## FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 62 · prototype

```
void FDisplayClusterViewportConfigurationProxy::UpdateConfigurationProxy_GameThread(const class FDisplayClusterViewportConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800840)

Комментарий исходника

```
Send data to proxy object on rendering thread.
```

<a id="sym-800851"></a>

## FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxyImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 65 · function

```
FDisplayClusterViewportManagerProxy * FDisplayClusterViewportConfigurationProxy::GetViewportManagerProxyImpl() const
```

AST · строки 65–68

```
67 Возвращает ViewportManagerProxyWeakPtr.IsValid() ? ViewportManagerProxyWeakPtr.Pin().Get() : nullptr
```

<a id="sym-800852"></a>

## FDisplayClusterViewportConfigurationProxy::GetRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfigurationProxy.h, строка 71 · function

```
const FDisplayClusterRenderFrameSettings & FDisplayClusterViewportConfigurationProxy::GetRenderFrameSettings() const
```

Границы Ctags · строки 71–74

```
73 Возвращает RenderFrameSettings
```

<a id="sym-800853"></a>

## FDisplayClusterViewportConfiguration_ICVFX::CreateLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 33 · function

```
bool FDisplayClusterViewportConfiguration_ICVFX::CreateLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

AST · строки 33–47

```
35 Если (FDisplayClusterViewport* LightcardViewport = FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateLightcardViewport(BaseViewport, bOverInFrustum))
38   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting(*LightcardViewport, BaseViewport)
41   Вызывает LightcardViewport->UpdateConfiguration_ProjectionPolicy()
43   Возвращает true
46 Возвращает false
```

<a id="sym-800854"></a>

## FDisplayClusterViewportConfiguration_ICVFX::CreateUVLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 49 · function

```
bool FDisplayClusterViewportConfiguration_ICVFX::CreateUVLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

AST · строки 49–66

```
51 Если (FDisplayClusterViewport* UVLightCardViewport = FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateUVLightcardViewport(BaseViewport, bOverInFrustum))
54   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLightcardViewportSetting(*UVLightCardViewport, BaseViewport)
57   Вызывает UVLightCardViewport->UpdateConfiguration_ProjectionPolicy()
60   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::ReuseUVLightCardViewportWithinClusterNode(*UVLightCardViewport, bOverInFrustum)
62   Возвращает true
65 Возвращает false
```

<a id="sym-800855"></a>

## FDisplayClusterViewportConfiguration_ICVFX::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 68 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::Update()
```

AST · строки 68–193

```
70 Вызывает ImplBeginReallocateViewports()
72 Объявляет — const FDisplayClusterRenderFrameSettings& RenderFrameSettings = Configuration.GetRenderFrameSettings();
73 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration.GetStageSettings();
74 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl();
77 Если (Configuration.GetClusterNodeId().IsEmpty() || !ViewportManager || !StageSettings)
81   Вызывает ImplFinishReallocateViewports()
83   Завершает вызов без значения
87 Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> TargetViewports;
88 Объявляет — EDisplayClusterViewportICVFXFlags TargetViewportsFlags;
89 Если (!ImplGetTargetViewports(TargetViewports, TargetViewportsFlags))
94   Если (Configuration.IsClusterNodeRenderingOffscreen())
96     Вызывает GetAndUpdateStageCameras()
99   Вызывает ImplFinishReallocateViewports()
101   Завершает вызов без значения
106 Если (!EnumHasAnyFlags(TargetViewportsFlags, EDisplayClusterViewportICVFXFlags::DisableCamera))
108   Вызывает GetAndUpdateStageCameras(&TargetViewports)
112 Если (!EnumHasAnyFlags(TargetViewportsFlags, EDisplayClusterViewportICVFXFlags::DisableLightcard))
115   Объявляет — const bool bUVLightCardOverEnabled = ViewportManager->LightCardManager->IsUVLightCardEnabled(EDisplayClusterUVLightCardType::Over);
116   Объявляет — const bool bUVLightCardUnderEnabled = ViewportManager->LightCardManager->IsUVLightCardEnabled(EDisplayClusterUVLightCardType::Under);
119   Объявляет — const EDisplayClusterViewportICVFXFlags LightcardRenderModeFlags = TargetViewportsFlags & EDisplayClusterViewportICVFXFlags::LightcardRenderModeMask;
120   Объявляет — const bool bLightCardOverEnabled = LightcardRenderModeFlags != EDisplayClusterViewportICVFXFlags::LightcardAlwaysUnder;
121   Объявляет — const bool bLightCardUnderEnabled = LightcardRenderModeFlags != EDisplayClusterViewportICVFXFlags::LightcardAlwaysOver;
124   Объявляет — const bool bUseLightCard = StageSettings->Lightcard.ShouldUseLightCard(*StageSettings);
125   Объявляет — const bool bUseUVLightCard = StageSettings->Lightcard.ShouldUseUVLightCard(*StageSettings);
127   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& TargetIt : TargetViewports)
130     Если (TargetIt.IsValid() && !EnumHasAnyFlags(TargetIt->GetRenderSettingsICVFX().Flags, EDisplayClusterViewportICVFXFlags::DisableLightcard))
132       Если (bLightCardOverEnabled && bUseLightCard)
134         Вызывает CreateLightcardViewport(*TargetIt, true)
137       Если (bLightCardUnderEnabled && bUseLightCard)
139         Вызывает CreateLightcardViewport(*TargetIt, false)
142       Если (bUVLightCardOverEnabled && bUseUVLightCard)
144         Вызывает CreateUVLightcardViewport(*TargetIt, true)
147       Если (bUVLightCardUnderEnabled && bUseUVLightCard)
149         Вызывает CreateUVLightcardViewport(*TargetIt, false)
156 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& TargetIt : TargetViewports)
158   Если (TargetIt.IsValid())
161     Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = TargetIt->GetRenderSettingsICVFXImpl();
164     Вызывает InOutRenderSettingsICVFX.ICVFX.EnforcedCameraOrder.Empty()
167     Если (const UDisplayClusterConfigurationViewport* ViewportCfg = TargetIt->GetViewportConfigurationData())
170       Если (!ViewportCfg->ICVFX.EnforcedCameraOrder.IsEmpty())
173         Перебор — for (const FString& CameraName : ViewportCfg->ICVFX.EnforcedCameraOrder)
175           Если (!CameraName.IsEmpty())
177             Объявляет — const FString InCameraViewportId = Configuration.BuildViewportName(CameraName, EDisplayClusterViewportFlags::ICVFX_InnerFrustum);
178             Вызывает InOutRenderSettingsICVFX.ICVFX.EnforcedCameraOrder.Add(InCameraViewportId)
185     Вызывает InOutRenderSettingsICVFX.ICVFX.SortCamerasRenderOrder(EnumHasAnyFlags(InOutRenderSettingsICVFX.Flags, EDisplayClusterViewportICVFXFlags::ReverseCameraPriority))
188     Записывает в InOutRenderSettingsICVFX.ICVFX.CameraOverlappingRenderMode значение StageSettings->GetCameraOverlappingRenderMode()
192 Вызывает ImplFinishReallocateViewports()
```

<a id="sym-800856"></a>

## FDisplayClusterViewportConfiguration_ICVFX::PostUpdate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 195 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::PostUpdate()
```

Передаёт управление ImplUpdateVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–203

```
198 Вызывает ImplUpdateVisibility()
```

<a id="sym-800857"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplUpdateVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 205 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplUpdateVisibility()
```

AST · строки 205–239

```
208 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
210   Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> ICVFXViewports;
212   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
214     Если (ViewportIt.IsValid())
216       Объявляет — const bool bInternalResource = EnumHasAnyFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource);
217       Объявляет — const bool bIsInCamera = EnumHasAnyFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera);
218       Объявляет — const bool bICVFX_Enable = EnumHasAnyFlags(ViewportIt->GetRenderSettingsICVFX().Flags, EDisplayClusterViewportICVFXFlags::Enable);
220       Если ((bICVFX_Enable && !bInternalResource) || (bInternalResource && bIsInCamera))
222         Вызывает ICVFXViewports.Add(ViewportIt)
228   Вызывает FDisplayClusterViewportConfigurationHelpers_Visibility::UpdateHideList_ICVFX(Configuration, ICVFXViewports)
232 Перебор — for (const FDisplayClusterViewportConfiguration_ICVFXCamera& CameraIt : StageCameras)
234   Если (CameraIt.CameraViewport.IsValid())
236     Вызывает FDisplayClusterViewportConfigurationHelpers_Visibility::AppendHideList_ICVFX(*CameraIt.CameraViewport, CameraIt.GetCameraSettings().CameraHideList)
```

<a id="sym-800858"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplBeginReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 241 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplBeginReallocateViewports()
```

AST · строки 241–263

```
243 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
245   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
248     Если (ViewportIt.IsValid() // Exclude tile viewports: they handled in FDisplayClusterViewportConfiguration_Tile::Update() && !EnumHasAnyFlags(ViewportIt->GetViewportFlags(), EDisplayClusterViewportFlags::TileViewport) // Process only ICVFX viewports && EnumHasAnyFlags(ViewportIt->GetViewportFlags(), EDisplayClusterViewportFlags::ICVFX_AnyRole))
255       Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = ViewportIt->GetRenderSettingsICVFXImpl();
259       Вызывает EnumAddFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused)
```

<a id="sym-800859"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplFinishReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 265 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplFinishReallocateViewports()
```

AST · строки 265–291

```
267 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
269   Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> UnusedViewports;
272   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
274     Если (ViewportIt.IsValid() && EnumHasAllFlags(ViewportIt->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Unused))
276       Вызывает UnusedViewports.Add(ViewportIt)
281   Перебор — for (TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& RemoveViewportIt : UnusedViewports)
283     Если (RemoveViewportIt.IsValid())
285       Вызывает ViewportManager->DeleteViewport(RemoveViewportIt->GetId())
289   Вызывает UnusedViewports.Empty()
```

<a id="sym-800860"></a>

## FDisplayClusterViewportConfiguration_ICVFX::GetAndUpdateStageCameras

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 293 · function

```
void FDisplayClusterViewportConfiguration_ICVFX::GetAndUpdateStageCameras(const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> * InTargetViewports)
```

AST · строки 293–347

```
296 Если (ImplGetStageCameras())
298   Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration.GetStageSettings();
301   Если (InTargetViewports && StageSettings)
303     Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& TargetIt : *InTargetViewports)
306       Если (TargetIt.IsValid() && !EnumHasAnyFlags(TargetIt->GetRenderSettingsICVFX().Flags, EDisplayClusterViewportICVFXFlags::DisableCamera))
309         Перебор — for (FDisplayClusterViewportConfiguration_ICVFXCamera& StageCameraIt : StageCameras)
311           Объявляет — const bool bCameraProjectionVisible = StageCameraIt.IsCameraProjectionVisibleOnViewport(TargetIt.Get());
312           Объявляет — const bool bIsCameraHiddenOnViewport = StageCameraIt.GetCameraSettings().HiddenICVFXViewports.ItemNames.Contains(TargetIt->GetId());
314           Если (bCameraProjectionVisible && !bIsCameraHiddenOnViewport)
317             Объявляет — FDisplayClusterViewportConfiguration_ICVFXCamera::FTargetViewport TargetViewport(TargetIt.ToSharedRef());
320             Если (const UDisplayClusterConfigurationViewport* ViewportCfg = TargetIt->GetViewportConfigurationData())
322               Записывает в TargetViewport.ChromakeySource значение ViewportCfg->GetViewportChromakeyType(*StageSettings, StageCameraIt.GetCameraUniqueId(), StageCameraIt.GetCameraSettings())
326             Вызывает StageCameraIt.TargetViewports.Add(TargetViewport)
334   Перебор — for (FDisplayClusterViewportConfiguration_ICVFXCamera& CameraIt : StageCameras)
338     Если (CameraIt.TargetViewports.IsEmpty() && !CameraIt.HasAnyMediaBindings())
340       Переходит к следующей итерации — continue;
344     Вызывает CameraIt.Update()
```

<a id="sym-800861"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 349 · function

```
bool FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras()
```

AST · строки 349–400

```
352 Вызывает StageCameras.Empty()
354 Объявляет — ADisplayClusterRootActor* SceneRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Scene);
355 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Configuration);
356 Объявляет — const UDisplayClusterConfigurationData* ConfigurationData = Configuration.GetConfigurationData();
358 Если (!(SceneRootActor && ConfigurationRootActor && ConfigurationData))
360   Возвращает false
364 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> SceneCameraComponents;
365 Вызывает SceneRootActor->GetComponents(SceneCameraComponents)
367 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ConfigurationCameraComponents;
368 Вызывает ConfigurationRootActor->GetComponents(ConfigurationCameraComponents)
371 Перебор — for (UDisplayClusterICVFXCameraComponent* SceneCameraComponentIt : SceneCameraComponents)
373   Если (SceneCameraComponentIt)
375     Объявляет — UDisplayClusterICVFXCameraComponent** ConfigurationCameraPtr = ConfigurationCameraComponents.FindByPredicate([CameraId = SceneCameraComponentIt->GetCameraUniqueId()](const UDisplayClusterICVFXCameraComponent* CameraComponent) { return CameraComponent && (CameraComponent->GetCameraUniqueId() == CameraId); });
380     Если (ConfigurationCameraPtr && *ConfigurationCameraPtr)
382       Объявляет — const FDisplayClusterConfigurationICVFX_CameraSettings& CameraSettings = (*ConfigurationCameraPtr)->GetCameraSettingsICVFX();
383       Если (CameraSettings.IsICVFXEnabled(*ConfigurationData, Configuration.GetClusterNodeId()))
385         Объявляет — const FString InnerFrustumID = (*ConfigurationCameraPtr)->GetCameraUniqueId();
386         Если (ConfigurationRootActor->IsInnerFrustumEnabled(InnerFrustumID))
388           Объявляет — FDisplayClusterViewportConfiguration_ICVFXCamera NewCamera(Configuration, *SceneCameraComponentIt , *(*ConfigurationCameraPtr));
389           Если (NewCamera.Initialize())
391             Вызывает StageCameras.Add(NewCamera)
399 Возвращает StageCameras.Num() > 0
```

<a id="sym-800862"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras::__anon7036b2b20102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 376 · function

```
FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras::__anon7036b2b20102(const UDisplayClusterICVFXCameraComponent* CameraComponent)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [CameraId = SceneCameraComponentIt->GetCameraUniqueId()]
377 Возвращает CameraComponent && (CameraComponent->GetCameraUniqueId() == CameraId)
```

<a id="sym-800863"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplGetTargetViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.cpp, строка 402 · function

```
bool FDisplayClusterViewportConfiguration_ICVFX::ImplGetTargetViewports(TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & OutTargets,EDisplayClusterViewportICVFXFlags & OutMergedICVFXFlags)
```

AST · строки 402–440

```
404 Объявляет — EDisplayClusterViewportICVFXFlags InvFlags = EDisplayClusterViewportICVFXFlags::None;
406 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
409   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
412     Если (ViewportIt.IsValid() && !ViewportIt->IsInternalViewport())
415       Если (ViewportIt->GetRenderSettings().bEnable && EnumHasAnyFlags(ViewportIt->GetRenderSettingsICVFX().Flags, EDisplayClusterViewportICVFXFlags::Enable))
417         Если (ViewportIt->GetProjectionPolicy().IsValid() && ViewportIt->GetProjectionPolicy()->ShouldSupportICVFX(ViewportIt.Get()))
420           Вызывает OutTargets.Add(ViewportIt)
423           Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutRenderSettingsICVFX = ViewportIt->GetRenderSettingsICVFXImpl();
426           Вызывает EnumAddFlags(InOutRenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target)
429           Обновляет InvFlags операцией |= с ~(InOutRenderSettingsICVFX.Flags)
437 Записывает в OutMergedICVFXFlags значение ~(InvFlags)
439 Возвращает OutTargets.Num() > 0
```

<a id="sym-800864"></a>

## FDisplayClusterViewportConfiguration_ICVFX::FDisplayClusterViewportConfiguration_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 15 · function

```
FDisplayClusterViewportConfiguration_ICVFX::FDisplayClusterViewportConfiguration_ICVFX(FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 15–17

```
16 Инициализирует — : Configuration(InConfiguration)
17 Пустое тело функции.
```

<a id="sym-800865"></a>

## FDisplayClusterViewportConfiguration_ICVFX::~FDisplayClusterViewportConfiguration_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 19 · prototype

```
FDisplayClusterViewportConfiguration_ICVFX::~FDisplayClusterViewportConfiguration_ICVFX()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800866"></a>

## FDisplayClusterViewportConfiguration_ICVFX::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 23 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::Update()
```

[Разбор связанной реализации](symbols-0801.md#sym-800855)

Комментарий исходника

```
Update ICVFX viewports for a new frame.
```

<a id="sym-800867"></a>

## FDisplayClusterViewportConfiguration_ICVFX::PostUpdate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 26 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::PostUpdate()
```

[Разбор связанной реализации](symbols-0801.md#sym-800856)

Комментарий исходника

```
Post-Update ICVFX viewports for a new frame.
```

<a id="sym-800868"></a>

## FDisplayClusterViewportConfiguration_ICVFX::GetAndUpdateStageCameras

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 30 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::GetAndUpdateStageCameras(const TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> * InTargetViewports=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800860)

Комментарий исходника

```
Get and Update stage cameras.
```

<a id="sym-800869"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplBeginReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 33 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplBeginReallocateViewports()
```

[Разбор связанной реализации](symbols-0801.md#sym-800858)

Комментарий исходника

```
Mark all ICVFX viewports as unused before upgrading.
```

<a id="sym-800870"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplFinishReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 36 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplFinishReallocateViewports()
```

[Разбор связанной реализации](symbols-0801.md#sym-800859)

Комментарий исходника

```
Delete unused ICVFX viewports.
```

<a id="sym-800871"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 39 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFX::ImplGetStageCameras()
```

[Разбор связанной реализации](symbols-0801.md#sym-800861)

Комментарий исходника

```
Search for ICVFX cameras inside DCRA and populate the StageCameras variable.
```

<a id="sym-800872"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplGetTargetViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 43 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFX::ImplGetTargetViewports(TArray<TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe>> & OutTargets,EDisplayClusterViewportICVFXFlags & OutMergedICVFXFlags)
```

[Разбор связанной реализации](symbols-0801.md#sym-800863)

Комментарий исходника

```
Searches for OuterViewports within DCRA and returns them to the OutTargets variable.
```

<a id="sym-800873"></a>

## FDisplayClusterViewportConfiguration_ICVFX::CreateLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 46 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFX::CreateLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800853)

Комментарий исходника

```
Create a LightCard viewport for the  BaseViewport.
```

<a id="sym-800874"></a>

## FDisplayClusterViewportConfiguration_ICVFX::CreateUVLightcardViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 49 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFX::CreateUVLightcardViewport(FDisplayClusterViewport & BaseViewport,const bool bOverInFrustum)
```

[Разбор связанной реализации](symbols-0801.md#sym-800854)

Комментарий исходника

```
Create an UVLightCard viewport for the BaseViewport.
```

<a id="sym-800875"></a>

## FDisplayClusterViewportConfiguration_ICVFX::ImplUpdateVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFX.h, строка 52 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFX::ImplUpdateVisibility()
```

[Разбор связанной реализации](symbols-0801.md#sym-800857)

Комментарий исходника

```
Update a visibility for the ICVFX viewports and cameras.
```

<a id="sym-800876"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::HasAnyMediaBindings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 33 · function

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::HasAnyMediaBindings() const
```

AST · строки 33–45

```
35 Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = GetCameraSettings().RenderSettings.Media;
36 Если (Configuration.IsMediaAvailable() && MediaSettings.bEnable)
38   Объявляет — const bool bMediaInputAssigned = MediaSettings.HasAnyMediaInputAssigned(Configuration.GetClusterNodeId(), MediaSettings.SplitType);
39   Объявляет — const bool MediaOutputAssigned = MediaSettings.HasAnyMediaOutputAssigned(Configuration.GetClusterNodeId(), MediaSettings.SplitType);
41   Возвращает bMediaInputAssigned || MediaOutputAssigned
44 Возвращает false
```

<a id="sym-800877"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 47 · function

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport()
```

AST · строки 47–117

```
49 Если (FDisplayClusterViewport* NewOrExistCameraViewport = FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateCameraViewport(Configuration, CameraComponent, GetCameraSettings()))
51   Записывает в CameraViewport значение NewOrExistCameraViewport->AsShared()
54   Если (TargetViewports.IsEmpty())
58     Вызывает EnumAddFlags(NewOrExistCameraViewport->GetRenderSettingsICVFXImpl().Flags, EDisplayClusterViewportICVFXFlags::CameraHasNoTargetViewports)
61   Объявляет — auto DoesAnyTargetViewportSupportInCameraRendering = [&]() { if (HasAnyMediaBindings()) { // Can render the camera if it has any media bindings. // Note: Input media bindings disable rendering in FDisplayClusterViewport::IsRenderEnabledByMedia(). return true; } if (TargetViewports.IsEmpty()) { // Do not render ICVFX cameras that are invisible. return false; } for (const FTargetViewport& TargetViewportIt : TargetViewports) { if (TargetViewportIt.ChromakeySource != EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor) { // At least one target viewport is configured with chromakey that does not override the In-Camera viewport. return true; } } // Performance: If all chromakey sources have a ‘FrameColor’ value for all viewports on the current cluster node, // we can skip rendering the InnerFrustum viewport return false; };
93   Объявляет — const bool bUseCameraForProjectionOnly = !DoesAnyTargetViewportSupportInCameraRendering();
96   Записывает в CameraViewport->GetRenderSettingsImpl().bSkipRendering значение bUseCameraForProjectionOnly
99   Вызывает check(GetCameraSettings().bEnable)
102   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraViewportSettings(*CameraViewport, CameraComponent, GetCameraSettings())
105   Вызывает CameraViewport->UpdateConfiguration_ProjectionPolicy()
108   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX(*CameraViewport->Configuration, CameraComponent, GetCameraSettings(), CameraViewport->GetProjectionPolicy())
111   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseInnerFrustumViewportWithinClusterNodes(*CameraViewport, CameraComponent, GetCameraSettings())
113   Возвращает true
116 Возвращает false
```

<a id="sym-800878"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport::__anon2e33a8fb0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 62 · function

```
FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport::__anon2e33a8fb0102()
```

Лямбда AST · строки 62–88

```
61 Захват лямбды — [&]
63 Если (HasAnyMediaBindings())
67   Возвращает true
70 Если (TargetViewports.IsEmpty())
73   Возвращает false
76 Перебор — for (const FTargetViewport& TargetViewportIt : TargetViewports)
78   Если (TargetViewportIt.ChromakeySource != EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor)
81     Возвращает true
87 Возвращает false
```

<a id="sym-800879"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::IsCameraProjectionVisibleOnViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 119 · function

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::IsCameraProjectionVisibleOnViewport(FDisplayClusterViewport * TargetViewport)
```

AST · строки 119–132

```
121 Если (TargetViewport && TargetViewport->GetProjectionPolicy().IsValid())
124   Если (TargetViewport->GetProjectionPolicy()->IsCameraProjectionVisible(CameraContext.ViewRotation, CameraContext.ViewLocation, CameraContext.PrjMatrix))
126     Возвращает true
131 Возвращает false
```

<a id="sym-800880"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 134 · function

```
void FDisplayClusterViewportConfiguration_ICVFXCamera::Update()
```

AST · строки 134–167

```
137 Вызывает CameraViewport.Reset()
138 Вызывает ChromakeyViewport.Reset()
140 Если (GetOrCreateAndSetupInnerCameraViewport())
142   Объявляет — bool bShouldUseChromakeyViewport = // CK only applies as composition over the rendered InnerFrustum image. !CameraViewport->GetRenderSettings().bSkipRendering // CK composition requires target viewports. && !TargetViewports.IsEmpty();
149   Если (Configuration.IsClusterNodeRenderingOffscreen() && Configuration.ShouldOptimizeOutOffscreenNodeResources() // Optimize if backbuffer not used by media && !Configuration.GetRenderFrameSettings().CurrentNode.bHasBackbufferMediaOutput)
154     Записывает в bShouldUseChromakeyViewport значение false
157   Если (bShouldUseChromakeyViewport)
161     Вызывает UpdateChromakeyViewport()
165   Вызывает UpdateICVFXSettingsForTargetViewports()
```

<a id="sym-800881"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 169 · function

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::Initialize()
```

AST · строки 169–203

```
172 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> CameraProjectionPolicy = FDisplayClusterViewportConfigurationHelpers_ICVFX::CreateProjectionPolicyCameraICVFX(Configuration, CameraComponent, GetCameraSettings());
174 Если (!CameraProjectionPolicy.IsValid())
176   Возвращает false
181 Объявляет — FMinimalViewInfo CameraViewInfo;
182 Объявляет — float CustomNearClippingPlane = -1;
183 Вызывает CameraProjectionPolicy->SetupProjectionViewPoint(nullptr, Configuration.GetRootActorWorldDeltaSeconds(), CameraViewInfo, &CustomNearClippingPlane)
185 Записывает в CameraContext.ViewLocation значение CameraViewInfo.Location
186 Записывает в CameraContext.ViewRotation значение CameraViewInfo.Rotation
189 Объявляет — const FVector ViewOffset = FVector::ZeroVector;
192 Объявляет — const float WorldToMeters = Configuration.GetWorldToMeters();
194 Объявляет — const float NCP = (CustomNearClippingPlane >= 0) ? CustomNearClippingPlane : GNearClippingPlane;
196 Если (CameraProjectionPolicy->CalculateView(nullptr, 0, CameraContext.ViewLocation, CameraContext.ViewRotation, ViewOffset, WorldToMeters, NCP, NCP) && CameraProjectionPolicy->GetProjectionMatrix(nullptr, 0, CameraContext.PrjMatrix))
199   Возвращает true
202 Возвращает false
```

<a id="sym-800882"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 205 · function

```
const FDisplayClusterConfigurationICVFX_CameraSettings & FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraSettings() const
```

Возвращает результат ConfigurationCameraComponent.GetCameraSettingsICVFX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–208

```
207 Возвращает ConfigurationCameraComponent.GetCameraSettingsICVFX()
```

<a id="sym-800883"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraUniqueId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 210 · function

```
FString FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraUniqueId() const
```

Возвращает результат CameraComponent.GetCameraUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает CameraComponent.GetCameraUniqueId()
```

<a id="sym-800884"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 215 · function

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport()
```

AST · строки 215–267

```
217 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration.GetStageSettings();
218 Если (!StageSettings)
220   Возвращает false
224 Объявляет — const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* ChromakeyRenderSettings = GetCameraSettings().Chromakey.GetChromakeyRenderSettings(*StageSettings);
225 Объявляет — const bool bShouldUseChromakeyViewport = ChromakeyRenderSettings && ChromakeyRenderSettings->ShouldUseChromakeyViewport(*StageSettings);
228 Объявляет — auto IsChromakeyUsedByAnyTargetViewport = [&]() { // Performance: Render CK only when it is in use. for (const FTargetViewport& TargetViewportIt : TargetViewports) { if (TargetViewportIt.ChromakeySource == EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers) { return true; } } return false; };
243 Если (CameraViewport.IsValid() // CK requires the InCamera && bShouldUseChromakeyViewport && IsChromakeyUsedByAnyTargetViewport())
248   Если (FDisplayClusterViewport* NewOrExistChromakeyViewport = FDisplayClusterViewportConfigurationHelpers_ICVFX::GetOrCreateChromakeyViewport(Configuration, CameraComponent, GetCameraSettings()))
250     Записывает в ChromakeyViewport значение NewOrExistChromakeyViewport->AsShared()
253     Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateChromakeyViewportSettings(*ChromakeyViewport, *CameraViewport, GetCameraSettings())
256     Вызывает ChromakeyViewport->UpdateConfiguration_ProjectionPolicy()
259     Объявляет — const FString ICVFXCameraId = CameraComponent.GetCameraUniqueId();
260     Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::PreviewReuseChromakeyViewportWithinClusterNodes(*ChromakeyViewport, ICVFXCameraId)
262     Возвращает true
266 Возвращает false
```

<a id="sym-800885"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport::__anon2e33a8fb0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 229 · function

```
FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport::__anon2e33a8fb0202()
```

Лямбда AST · строки 229–240

```
228 Захват лямбды — [&]
231 Перебор — for (const FTargetViewport& TargetViewportIt : TargetViewports)
233   Если (TargetViewportIt.ChromakeySource == EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers)
235     Возвращает true
239 Возвращает false
```

<a id="sym-800886"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateICVFXSettingsForTargetViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.cpp, строка 269 · function

```
void FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateICVFXSettingsForTargetViewports()
```

AST · строки 269–321

```
271 Вызывает check(CameraViewport.IsValid())
273 Объявляет — const FDisplayClusterConfigurationICVFX_StageSettings* StageSettings = Configuration.GetStageSettings();
274 Объявляет — ADisplayClusterRootActor* SceneRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Scene);
275 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Configuration);
276 Если (StageSettings == nullptr || SceneRootActor == nullptr || ConfigurationRootActor == nullptr)
278   Завершает вызов без значения
282 Объявляет — const FString ChromakeyViewportId(ChromakeyViewport.IsValid() ? ChromakeyViewport->GetId() : TEXT(""));
284 Объявляет — const FDisplayClusterConfigurationICVFX_CameraSettings& CameraSettings = GetCameraSettings();
286 Объявляет — FDisplayClusterShaderParameters_ICVFX::FCameraSettings ShaderParametersCameraSettings = CameraComponent.GetICVFXCameraShaderParameters(*StageSettings, CameraSettings);
290 Записывает в ShaderParametersCameraSettings.Resource.ViewportId значение CameraViewport->GetId()
293 Объявляет — const FString InnerFrustumID = CameraComponent.GetCameraUniqueId();
294 Объявляет — const int32 CameraRenderOrder = ConfigurationRootActor->GetInnerFrustumPriority(InnerFrustumID);
295 Записывает в ShaderParametersCameraSettings.RenderOrder значение (CameraRenderOrder < 0) ? CameraSettings.RenderSettings.RenderOrder : CameraRenderOrder
299 Перебор — for (const FTargetViewport& TargetViewportIt : TargetViewports)
302   Записывает в ShaderParametersCameraSettings.ChromakeySource значение TargetViewportIt.ChromakeySource
305   Вызывает TargetViewportIt.Viewport->GetRenderSettingsICVFXImpl().ICVFX.Cameras.Add(ShaderParametersCameraSettings)
308   Объявляет — const bool bEnableChromakey = TargetViewportIt.ChromakeySource != EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled;
309   Объявляет — const bool bEnableChromakeyMarkers = bEnableChromakey && !EnumHasAnyFlags(TargetViewportIt.Viewport->GetRenderSettingsICVFX().Flags, EDisplayClusterViewportICVFXFlags::DisableChromakeyMarkers);
312   Объявляет — FDisplayClusterViewport_RenderSettingsICVFX& InOutOuterViewportRenderSettingsICVFX = TargetViewportIt.Viewport->GetRenderSettingsICVFXImpl();
313   Объявляет — FDisplayClusterShaderParameters_ICVFX::FCameraSettings& DstCameraData = InOutOuterViewportRenderSettingsICVFX.ICVFX.Cameras.Last();
316   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_Chromakey(DstCameraData, *StageSettings, GetCameraSettings(), bEnableChromakey, bEnableChromakeyMarkers, ChromakeyViewportId)
319   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraSettings_OverlapChromakey(DstCameraData, *StageSettings, GetCameraSettings(), bEnableChromakeyMarkers)
```

<a id="sym-800887"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::FDisplayClusterViewportConfiguration_ICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 18 · function

```
FDisplayClusterViewportConfiguration_ICVFXCamera::FDisplayClusterViewportConfiguration_ICVFXCamera(FDisplayClusterViewportConfiguration & InConfiguration,UDisplayClusterICVFXCameraComponent & InCameraComponent,UDisplayClusterICVFXCameraComponent & InConfigurationCameraComponent)
```

AST · строки 18–20

```
19 Инициализирует — : Configuration(InConfiguration), CameraComponent(InCameraComponent), ConfigurationCameraComponent(InConfigurationCameraComponent)
20 Пустое тело функции.
```

<a id="sym-800888"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 23 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::Initialize()
```

[Разбор связанной реализации](symbols-0801.md#sym-800881)

Комментарий исходника

```
Initialize CameraContext.
```

<a id="sym-800889"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 26 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFXCamera::Update()
```

[Разбор связанной реализации](symbols-0801.md#sym-800880)

Комментарий исходника

```
Creates camera and chromakey viewports and initializes their target OuterViewports.
```

<a id="sym-800890"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::IsCameraProjectionVisibleOnViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 29 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::IsCameraProjectionVisibleOnViewport(FDisplayClusterViewport * TargetViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800879)

Комментарий исходника

```
Returns true if the camera frustum is visible on the TargetViewport geometry.
```

<a id="sym-800891"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 32 · prototype

```
const FDisplayClusterConfigurationICVFX_CameraSettings & FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraSettings() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800882)

Комментарий исходника

```
Gets a ICVFX camera settings.
```

<a id="sym-800892"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraUniqueId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 35 · prototype

```
FString FDisplayClusterViewportConfiguration_ICVFXCamera::GetCameraUniqueId() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800883)

Комментарий исходника

```
Gets the name of the ICVFX camera.
```

<a id="sym-800893"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::HasAnyMediaBindings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 43 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::HasAnyMediaBindings() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800876)

Комментарий исходника

```
Returns true if this camera has media bindings
(assigned to a media input or output).

Note: Media is available only in cluster mode.
```

<a id="sym-800894"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 47 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::GetOrCreateAndSetupInnerCameraViewport()
```

[Разбор связанной реализации](symbols-0801.md#sym-800877)

Комментарий исходника

```
Gets or creates an In-Camera viewport and configures it for use in the ICVFX rendering stack.
```

<a id="sym-800895"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 50 · prototype

```
bool FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateChromakeyViewport()
```

[Разбор связанной реализации](symbols-0801.md#sym-800884)

Комментарий исходника

```
Updates the Chromakey viewport and configures it for use in the ICVFX rendering stack.
```

<a id="sym-800896"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateICVFXSettingsForTargetViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 58 · prototype

```
void FDisplayClusterViewportConfiguration_ICVFXCamera::UpdateICVFXSettingsForTargetViewports()
```

[Разбор связанной реализации](symbols-0801.md#sym-800886)

Комментарий исходника

```
Updates ICVFX settings for all target viewports.

Applies the necessary ICVFX configuration (e.g., In-Camera, Chromakey, and related
parameters) so that target viewports are correctly prepared for the ICVFX rendering stack.
```

<a id="sym-800897"></a>

## FDisplayClusterViewportConfiguration_ICVFXCamera::FTargetViewport::FTargetViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ICVFXCamera.h, строка 80 · function

```
FDisplayClusterViewportConfiguration_ICVFXCamera::FTargetViewport::FTargetViewport(const TSharedRef<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport)
```

AST · строки 80–82

```
81 Инициализирует — : Viewport(InViewport)
82 Пустое тело функции.
```

<a id="sym-800898"></a>

## FDisplayClusterViewportConfiguration_Postprocess::AddInternalPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Postprocess.cpp, строка 35 · function

```
void FDisplayClusterViewportConfiguration_Postprocess::AddInternalPostprocess(const FString & InPostprocessName)
```

Передаёт управление InternalPostprocessNames.AddUnique с аргументами InPostprocessName. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает InternalPostprocessNames.AddUnique(InPostprocessName)
```

<a id="sym-800899"></a>

## FDisplayClusterViewportConfiguration_Postprocess::UpdateClusterNodePostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Postprocess.cpp, строка 40 · function

```
void FDisplayClusterViewportConfiguration_Postprocess::UpdateClusterNodePostProcess(const FString & InClusterNodeId)
```

AST · строки 40–199

```
42 Если (InClusterNodeId.IsEmpty())
45   Завершает вызов без значения
48 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl();
49 Если (!ViewportManager)
51   Завершает вызов без значения
54 Объявляет — const UDisplayClusterConfigurationData* ConfigurationData = Configuration.GetConfigurationData();
54 Операция — ;
55 Если (const UDisplayClusterConfigurationClusterNode* ClusterNode = (ConfigurationData && ConfigurationData->Cluster) ? ConfigurationData->Cluster->GetNode(InClusterNodeId) : nullptr)
57   Объявляет — TSharedPtr<FDisplayClusterViewportPostProcessManager, ESPMode::ThreadSafe> PPManager = ViewportManager->PostProcessManager;
58   Если (PPManager.IsValid())
61     Если (ClusterNode->bEnableTextureShare && !Configuration.GetRenderFrameSettings().IsPreviewRendering())
63       Вызывает AddInternalPostprocess(TextureShareDisplayClusterStrings::Postprocess::TextureShare)
68     Объявляет — TArray<FString> UnusedPP;
69     Перебор — for (const FString& It : PPManager->GetPostprocess())
72       Объявляет — bool IsDefinedPostProcess = ClusterNode->Postprocess.Contains(It);
75       Если (InternalPostprocessNames.Find(It) != INDEX_NONE)
77         Записывает в IsDefinedPostProcess значение true
80       Если (!IsDefinedPostProcess)
82         Вызывает UnusedPP.Add(It)
87     Перебор — for (const FString& It : UnusedPP)
89       Вызывает PPManager->RemovePostprocess(It)
94     Перебор — for (const FString& InternalPostprocessId : InternalPostprocessNames)
96       Если (DisabledPostprocessNames.Find(InternalPostprocessId) != INDEX_NONE)
99         Переходит к следующей итерации — continue;
102       Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> ExistPostProcess = PPManager->FindPostProcess(InternalPostprocessId);
103       Если (!ExistPostProcess.IsValid())
106         Объявляет — FDisplayClusterConfigurationPostprocess ConfigurationPostprocess;
107         Записывает в ConfigurationPostprocess.Type значение InternalPostprocessId
109         Если (PPManager->CanBeCreated(&ConfigurationPostprocess) && !PPManager->CreatePostprocess(InternalPostprocessId, &ConfigurationPostprocess))
112           Вызывает DisabledPostprocessNames.AddUnique(InternalPostprocessId)
114           Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Can't create postprocess '%ls' required by cluster node '%ls': Disabled", *InternalPostprocessId, *InClusterNodeId)
120     Перебор — for (const TPair<FString, FDisplayClusterConfigurationPostprocess>& It : ClusterNode->Postprocess)
122       Если (DisabledPostprocessNames.Find(It.Value.Type) != INDEX_NONE)
125         Переходит к следующей итерации — continue;
128       Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> ExistPostProcess = PPManager->FindPostProcess(It.Key);
129       Если (ExistPostProcess.IsValid())
131         Если (ExistPostProcess->IsConfigurationChanged(&It.Value))
133           Вызывает PPManager->UpdatePostprocess(It.Key, &It.Value)
136       Иначе
138         Если (PPManager->CanBeCreated(&It.Value) && !PPManager->CreatePostprocess(It.Key, &It.Value))
141           Вызывает DisabledPostprocessNames.AddUnique(It.Value.Type)
143           Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Can't create postprocess '%ls' on cluster node '%ls': Disabled", *It.Value.Type, *InClusterNodeId)
150     Объявляет — const struct FDisplayClusterConfigurationFramePostProcess_OutputRemap& OutputRemapCfg = ClusterNode->OutputRemap;
151     Если (OutputRemapCfg.bEnable)
153       Выбор ветви — switch (OutputRemapCfg.DataSource)
155         Ветка EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::StaticMesh
156           Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_StaticMesh(OutputRemapCfg.StaticMesh)
157           Выходит из ближайшего цикла или switch — break;
159         Ветка EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::MeshComponent
160           Если (!OutputRemapCfg.MeshComponentName.IsEmpty())
162             Если (ADisplayClusterRootActor* SceneRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Scene))
165               Объявляет — UStaticMeshComponent* StaticMeshComponent = SceneRootActor->GetComponentByName<UStaticMeshComponent>(OutputRemapCfg.MeshComponentName);
166               Если (StaticMeshComponent != nullptr)
168                 Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_StaticMeshComponent(StaticMeshComponent)
170               Иначе
173                 Объявляет — UProceduralMeshComponent* ProceduralMeshComponent = SceneRootActor->GetComponentByName<UProceduralMeshComponent>(OutputRemapCfg.MeshComponentName);
174                 Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_ProceduralMeshComponent(ProceduralMeshComponent)
178           Иначе
180             Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_Disabled()
182           Выходит из ближайшего цикла или switch — break;
184         Ветка EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::ExternalFile
185           Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_ExternalFile(OutputRemapCfg.ExternalFile)
186           Выходит из ближайшего цикла или switch — break;
188         Ветка default
189           Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_Disabled()
192     Иначе
194       Вызывает PPManager->GetOutputRemap()->UpdateConfiguration_Disabled()
```

<a id="sym-800900"></a>

## FDisplayClusterViewportConfiguration_Postprocess::FDisplayClusterViewportConfiguration_Postprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Postprocess.h, строка 14 · function

```
FDisplayClusterViewportConfiguration_Postprocess::FDisplayClusterViewportConfiguration_Postprocess(FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 14–16

```
15 Инициализирует — : Configuration(InConfiguration)
16 Пустое тело функции.
```

<a id="sym-800901"></a>

## FDisplayClusterViewportConfiguration_Postprocess::UpdateClusterNodePostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Postprocess.h, строка 23 · prototype

```
void FDisplayClusterViewportConfiguration_Postprocess::UpdateClusterNodePostProcess(const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800899)

Комментарий исходника

```
Update postprocess for cluster node.

@param ClusterNodeId - cluster node name (special names are supported)
```

<a id="sym-800902"></a>

## FDisplayClusterViewportConfiguration_Postprocess::AddInternalPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Postprocess.h, строка 34 · prototype

```
void FDisplayClusterViewportConfiguration_Postprocess::AddInternalPostprocess(const FString & InPostprocessName)
```

[Разбор связанной реализации](symbols-0801.md#sym-800898)

Комментарий исходника

```
By default, all postprocess parameters are defined in the FDisplayClusterConfigurationPostprocess structure.
But some post-processes may use their own logic to enable or disable.

For example, TextureSharePP will only be enabled with a special condition:
1. The EnableTextureShare checkbox is checked in the cluster node settings
2. The TextureShare plugin is enabled for this project.
```

<a id="sym-800903"></a>

## UE::DisplayCluster::Configuration::ProjectionPolicyHelpers::FindComponentByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.cpp, строка 28 · function

```
T * UE::DisplayCluster::Configuration::ProjectionPolicyHelpers::FindComponentByName(ADisplayClusterRootActor & InRootActor,const FString & InComponentName)
```

AST · строки 28–41

```
30 Объявляет — TArray<T*> ActorComps;
31 Вызывает InRootActor.GetComponents(ActorComps)
32 Перебор — for (T* CompIt : ActorComps)
34   Если (CompIt->GetName() == InComponentName)
36     Возвращает CompIt
40 Возвращает nullptr
```

<a id="sym-800904"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.cpp, строка 48 · function

```
void FDisplayClusterViewportConfiguration_ProjectionPolicy::Update()
```

AST · строки 48–84

```
50 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
52   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
55     Если (ViewportIt.IsValid() && !ViewportIt->IsInternalViewport())
57       Если (ViewportIt->GetProjectionPolicy().IsValid())
60         Если (ViewportIt->GetProjectionPolicy()->GetType().Compare(DisplayClusterProjectionStrings::projection::Camera) == 0)
62           Вызывает UpdateCameraPolicy(*ViewportIt)
66         Если (ViewportIt->GetProjectionPolicy()->ShouldUseViewPointComponentPostProcesses(ViewportIt.Get()))
69           Если (UDisplayClusterCameraComponent* SceneViewPointCameraComponent = ViewportIt->GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene))
72             Вызывает SceneViewPointCameraComponent->ApplyViewPointComponentPostProcessesToViewport(ViewportIt.Get())
79         Вызывает ViewportIt->GetProjectionPolicy()->UpdatePostProcessSettings(ViewportIt.Get())
```

<a id="sym-800905"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.cpp, строка 86 · function

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicy(FDisplayClusterViewport & DstViewport)
```

AST · строки 86–142

```
88 Объявляет — const TMap<FString, FString>& CameraPolicyParameters = DstViewport.GetProjectionPolicy()->GetParameters();
90 Объявляет — FString CameraComponentId;
92 Если (!DisplayClusterHelpers::map::template ExtractValue(CameraPolicyParameters, DisplayClusterProjectionStrings::cfg::camera::Component, CameraComponentId))
95   Вызывает DstViewport.ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy)
97   Возвращает true
100 Если (CameraComponentId.IsEmpty())
102   Если (DstViewport.CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy_ReferencedCameraNameIsEmpty))
104     Вызывает UE_LOGF(LogDisplayClusterViewport, Verbose, "Viewport '%ls': referenced camera '' (empty name).", *DstViewport.GetId())
107   Возвращает false
112 Если (EnumHasAnyFlags(DstViewport.GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
114   Вызывает DstViewport.ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy)
116   Возвращает true
120 Если (UpdateCameraPolicyForICVFXCameraComponent(DstViewport, CameraComponentId))
122   Вызывает DstViewport.ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy)
124   Возвращает true
128 Если (UpdateCameraPolicyForCameraComponent(DstViewport, CameraComponentId))
130   Вызывает DstViewport.ResetShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy)
132   Возвращает true
136 Если (DstViewport.CanShowLogMsgOnce(EDisplayClusterViewportShowLogMsgOnce::UpdateCameraPolicy_ReferencedCameraNotFound))
138   Вызывает UE_LOGF(LogDisplayClusterViewport, Error, "Viewport '%ls': referenced camera '%ls' not found.", *DstViewport.GetId(), *CameraComponentId)
141 Возвращает false
```

<a id="sym-800906"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.cpp, строка 144 · function

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForCameraComponent(FDisplayClusterViewport & DstViewport,const FString & CameraComponentId)
```

AST · строки 144–165

```
146 Если (ADisplayClusterRootActor* SceneRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Scene))
148   Если (UCameraComponent* SceneCameraComp = ProjectionPolicyHelpers::FindComponentByName<UCameraComponent>(*SceneRootActor, CameraComponentId))
151     Объявляет — const float FOVMultiplier = 1.f;
156     Объявляет — FDisplayClusterProjectionCameraPolicySettings PolicyCameraSettings;
157     Записывает в PolicyCameraSettings.FOVMultiplier значение FOVMultiplier
160     Возвращает IDisplayClusterProjection::Get().CameraPolicySetCamera(DstViewport.GetProjectionPolicy(), SceneCameraComp, PolicyCameraSettings)
164 Возвращает false
```

<a id="sym-800907"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForICVFXCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.cpp, строка 167 · function

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForICVFXCameraComponent(FDisplayClusterViewport & DstViewport,const FString & CameraComponentId)
```

AST · строки 167–214

```
170 Объявляет — ADisplayClusterRootActor* SceneRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Scene);
171 Объявляет — UDisplayClusterICVFXCameraComponent* SceneCameraComp = SceneRootActor ? ProjectionPolicyHelpers::FindComponentByName<UDisplayClusterICVFXCameraComponent>(*SceneRootActor, CameraComponentId) : nullptr;
173 Если (!SceneCameraComp)
176   Возвращает false
179 Объявляет — ADisplayClusterRootActor* ConfigurationRootActor = Configuration.GetRootActor(EDisplayClusterRootActorType::Configuration);
180 Объявляет — UDisplayClusterICVFXCameraComponent* ConfigurationCameraComp = ConfigurationRootActor ? ProjectionPolicyHelpers::FindComponentByName<UDisplayClusterICVFXCameraComponent>(*ConfigurationRootActor, CameraComponentId) : nullptr;
184 Если (!ConfigurationCameraComp)
186   Записывает в ConfigurationCameraComp значение SceneCameraComp
195 Вызывает SceneCameraComp->ApplyICVFXCameraPostProcessesToViewport(&DstViewport, EDisplayClusterViewportCameraPostProcessFlags::All)
209 Возвращает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateCameraProjectionSettingsICVFX( *DstViewport.Configuration, *SceneCameraComp, ConfigurationCameraComp->GetCameraSettingsICVFX(), DstViewport.GetProjectionPolicy())
```

<a id="sym-800908"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::FDisplayClusterViewportConfiguration_ProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.h, строка 16 · function

```
FDisplayClusterViewportConfiguration_ProjectionPolicy::FDisplayClusterViewportConfiguration_ProjectionPolicy(FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 16–18

```
17 Инициализирует — : Configuration(InConfiguration)
18 Пустое тело функции.
```

<a id="sym-800909"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.h, строка 24 · prototype

```
void FDisplayClusterViewportConfiguration_ProjectionPolicy::Update()
```

[Разбор связанной реализации](symbols-0801.md#sym-800904)

Комментарий исходника

```
Special logic to additionally perform some updates within projection policies.
Currently, only the advanced logic for the "camera" projection policy is implemented.
```

<a id="sym-800910"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.h, строка 28 · prototype

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicy(FDisplayClusterViewport & DstViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800905)

Комментарий исходника

```
Basic implementation of extended logic for projection policy "camera
```

<a id="sym-800911"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.h, строка 39 · prototype

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForCameraComponent(FDisplayClusterViewport & DstViewport,const FString & CameraComponentId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800906)

Комментарий исходника

```
Updates the projection policy of a regular (outer) viewport using settings
from the specified CameraComponent.

@param DstViewport       The outer (regular) viewport to update.
@param CameraComponentId The identifier of the CameraComponent whose settings will be applied.

@return true if the camera policy was successfully updated, false otherwise.
```

<a id="sym-800912"></a>

## FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForICVFXCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ProjectionPolicy.h, строка 53 · prototype

```
bool FDisplayClusterViewportConfiguration_ProjectionPolicy::UpdateCameraPolicyForICVFXCameraComponent(FDisplayClusterViewport & DstViewport,const FString & ICVFXCameraComponentId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800907)

Комментарий исходника

```
Updates the projection policy of a regular (outer) viewport using settings
from the specified ICVFX CameraComponent.

This is used when the input viewport has the 'camera' projection policy
and must be configured to match the ICVFX camera component.

@param DstViewport              The outer (regular) viewport to update.
@param ICVFXCameraComponentId   The identifier of the ICVFX CameraComponent whose settings will be applied.

@return true if the projection policy was successfully updated, false otherwise.
```

<a id="sym-800913"></a>

## ForEachReadyToSplitTileSourceViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.cpp, строка 26 · function

```
void ForEachReadyToSplitTileSourceViewport(const FDisplayClusterViewportConfiguration & Configuration,Predicate Pred)
```

AST · строки 26–57

```
28 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
30   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
32     Если (ViewportIt.IsValid() && ViewportIt->GetRenderSettings().TileSettings.GetType() == EDisplayClusterViewportTileType::Source)
35       Если (!ViewportIt->CanSplitIntoTiles())
37         Переходит к следующей итерации — continue;
40       Объявляет — const FIntPoint& TileSize = ViewportIt->GetRenderSettings().TileSettings.GetSize();
43       Цикл — for (int32 PosX = 0; PosX < TileSize.X; PosX++)
45         Цикл — for (int32 PosY = 0; PosY < TileSize.Y; PosY++)
47           Вызывает ::Invoke(Pred, *ViewportIt, FIntPoint(PosX, PosY))
53 Иначе
55   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "ForEachReadyToSplitTileSourceViewport() - ViewportManager not found. ")
```

<a id="sym-800914"></a>

## FDisplayClusterViewportConfiguration_Tile::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.cpp, строка 59 · function

```
void FDisplayClusterViewportConfiguration_Tile::Update()
```

AST · строки 59–70

```
61 Вызывает ImplBeginReallocateViewports()
63 Вызывает ForEachReadyToSplitTileSourceViewport(Configuration, [](FDisplayClusterViewport& InSourceViewport, const FIntPoint& InTilePos) { // Split the source viewports into multiple tiles. FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport(InSourceViewport, InTilePos); })
69 Вызывает ImplFinishReallocateViewports()
```

<a id="sym-800915"></a>

## FDisplayClusterViewportConfiguration_Tile::Update::__anond48ded000102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.cpp, строка 64 · function

```
FDisplayClusterViewportConfiguration_Tile::Update::__anond48ded000102(FDisplayClusterViewport& InSourceViewport, const FIntPoint& InTilePos)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — []
66 Вызывает FDisplayClusterViewportConfigurationHelpers_Tile::GetOrCreateTileViewport(InSourceViewport, InTilePos)
```

<a id="sym-800916"></a>

## FDisplayClusterViewportConfiguration_Tile::ImplBeginReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.cpp, строка 72 · function

```
void FDisplayClusterViewportConfiguration_Tile::ImplBeginReallocateViewports() const
```

AST · строки 72–88

```
74 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
76   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
78     Если (ViewportIt.IsValid())
80       Вызывает ViewportIt->GetRenderSettingsImpl().TileSettings.SetTileStateToBeUsed(false)
84 Иначе
86   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Tile:BeginReallocate - ViewportManager not found. ")
```

<a id="sym-800917"></a>

## FDisplayClusterViewportConfiguration_Tile::ImplFinishReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.cpp, строка 90 · function

```
void FDisplayClusterViewportConfiguration_Tile::ImplFinishReallocateViewports() const
```

AST · строки 90–120

```
92 Если (FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl())
94   Объявляет — TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> UnusedViewports;
97   Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->ImplGetCurrentRenderFrameViewports())
99     Если (ViewportIt.IsValid() && ViewportIt->GetRenderSettings().TileSettings.GetType() == EDisplayClusterViewportTileType::UnusedTile)
101       Вызывает UnusedViewports.Add(ViewportIt)
106   Перебор — for (TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& RemoveViewportIt : UnusedViewports)
108     Если (RemoveViewportIt.IsValid())
110       Вызывает ViewportManager->DeleteViewport(RemoveViewportIt->GetId())
114   Вызывает UnusedViewports.Empty()
116 Иначе
118   Вызывает UE_LOGF(LogDisplayClusterViewport, Warning, "Tile:FinishReallocate - ViewportManager not found. ")
```

<a id="sym-800918"></a>

## FDisplayClusterViewportConfiguration_Tile::FDisplayClusterViewportConfiguration_Tile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.h, строка 16 · function

```
FDisplayClusterViewportConfiguration_Tile::FDisplayClusterViewportConfiguration_Tile(const FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 16–18

```
17 Инициализирует — : Configuration(InConfiguration)
18 Пустое тело функции.
```

<a id="sym-800919"></a>

## FDisplayClusterViewportConfiguration_Tile::~FDisplayClusterViewportConfiguration_Tile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.h, строка 20 · prototype

```
FDisplayClusterViewportConfiguration_Tile::~FDisplayClusterViewportConfiguration_Tile()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800920"></a>

## FDisplayClusterViewportConfiguration_Tile::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.h, строка 24 · prototype

```
void FDisplayClusterViewportConfiguration_Tile::Update()
```

[Разбор связанной реализации](symbols-0801.md#sym-800914)

Комментарий исходника

```
Update Tile viewports for a new frame.
```

<a id="sym-800921"></a>

## FDisplayClusterViewportConfiguration_Tile::ImplBeginReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.h, строка 28 · prototype

```
void FDisplayClusterViewportConfiguration_Tile::ImplBeginReallocateViewports() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800916)

Комментарий исходника

```
Mark all Tile viewports as unused before updating.
```

<a id="sym-800922"></a>

## FDisplayClusterViewportConfiguration_Tile::ImplFinishReallocateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Tile.h, строка 31 · prototype

```
void FDisplayClusterViewportConfiguration_Tile::ImplFinishReallocateViewports() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800917)

Комментарий исходника

```
Delete unused Tile viewports.
```

<a id="sym-800923"></a>

## FDisplayClusterViewportConfiguration_Viewport::CreateOrUpdateViewportInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.cpp, строка 17 · function

```
void FDisplayClusterViewportConfiguration_Viewport::CreateOrUpdateViewportInstance(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

AST · строки 17–54

```
19 Объявляет — FDisplayClusterViewportManager* ViewportManager = InOutConfiguration.GetViewportManagerImpl();
20 Если (!ViewportManager)
22   Завершает вызов без значения
25 Объявляет — const FString CurrentClusterNodeId = InOutConfiguration.GetClusterNodeId();
27 Вызывает InOutConfiguration.SetClusterNodeId(ClusterNodeId)
29 Объявляет — const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe> ExistViewport = ViewportManager->ImplFindViewport(ViewportId);
30 Если (ExistViewport.IsValid())
32   Вызывает UpdateViewportConfiguration(*ExistViewport, ConfigurationViewport)
35   Записывает в ViewPointCameraComponent значение ExistViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Any)
38   Записывает в Viewport значение ExistViewport
40 Иначе
42   Если (FDisplayClusterViewport* NewViewport = ViewportManager->CreateViewport(ViewportId, ConfigurationViewport))
45     Записывает в ViewPointCameraComponent значение NewViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Any)
48     Записывает в Viewport значение NewViewport->AsShared()
53 Вызывает InOutConfiguration.SetClusterNodeId(CurrentClusterNodeId)
```

<a id="sym-800924"></a>

## FDisplayClusterViewportConfiguration_Viewport::PostUpdateViewportInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.cpp, строка 56 · function

```
void FDisplayClusterViewportConfiguration_Viewport::PostUpdateViewportInstance(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

AST · строки 56–63

```
59 Если (Viewport.IsValid() && Viewport->GetProjectionPolicy().IsValid())
61   Вызывает Viewport->GetProjectionPolicy()->PostUpdateBaseConfiguration(Viewport.Get())
```

<a id="sym-800925"></a>

## FDisplayClusterViewportConfiguration_Viewport::UpdateViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.cpp, строка 65 · function

```
bool FDisplayClusterViewportConfiguration_Viewport::UpdateViewportConfiguration(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & ConfigurationViewport)
```

AST · строки 65–79

```
67 Вызывает check(IsInGameThread())
70 Вызывает DstViewport.ResetRuntimeParameters(&ConfigurationViewport)
73 Вызывает DstViewport.SetViewportConfigurationData(&ConfigurationViewport)
75 Вызывает FDisplayClusterViewportConfigurationHelpers::UpdateBaseViewportSetting(DstViewport, ConfigurationViewport)
76 Вызывает DstViewport.UpdateConfiguration_ProjectionPolicy(&ConfigurationViewport.ProjectionPolicy)
78 Возвращает true
```

<a id="sym-800926"></a>

## FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.cpp, строка 81 · function

```
void FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,IDisplayClusterWarpPolicy * InWarpPolicy)
```

AST · строки 81–91

```
84 Если (InViewport.IsValid() && !InViewport->IsInternalViewport())
86   Если (InViewport->GetProjectionPolicy().IsValid())
88     Вызывает InViewport->GetProjectionPolicy()->SetWarpPolicy(InWarpPolicy)
```

<a id="sym-800927"></a>

## FDisplayClusterViewportConfiguration_Viewport::FDisplayClusterViewportConfiguration_Viewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.h, строка 21 · function

```
FDisplayClusterViewportConfiguration_Viewport::FDisplayClusterViewportConfiguration_Viewport(const FString & InClusterNodeId,const FString & InViewportId,const UDisplayClusterConfigurationViewport & InConfigurationViewport)
```

AST · строки 21–25

```
22 Инициализирует — : ClusterNodeId(InClusterNodeId) , ViewportId(InViewportId) , ConfigurationViewport(InConfigurationViewport)
25 Пустое тело функции.
```

<a id="sym-800928"></a>

## FDisplayClusterViewportConfiguration_Viewport::CreateOrUpdateViewportInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.h, строка 30 · prototype

```
void FDisplayClusterViewportConfiguration_Viewport::CreateOrUpdateViewportInstance(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800923)

Комментарий исходника

```
Create or update DC viewport instance from configuration
```

<a id="sym-800929"></a>

## FDisplayClusterViewportConfiguration_Viewport::PostUpdateViewportInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.h, строка 33 · prototype

```
void FDisplayClusterViewportConfiguration_Viewport::PostUpdateViewportInstance(FDisplayClusterViewportConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800924)

Комментарий исходника

```
Post update viewport.
```

<a id="sym-800930"></a>

## FDisplayClusterViewportConfiguration_Viewport::UpdateViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.h, строка 38 · prototype

```
bool FDisplayClusterViewportConfiguration_Viewport::UpdateViewportConfiguration(FDisplayClusterViewport & DstViewport,const UDisplayClusterConfigurationViewport & InConfigurationViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800925)

Комментарий исходника

```
Update exists viewport runtime settings from configuration
```

<a id="sym-800931"></a>

## FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_Viewport.h, строка 43 · prototype

```
void FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy(const TSharedPtr<FDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,IDisplayClusterWarpPolicy * InWarpPolicy)
```

[Разбор связанной реализации](symbols-0801.md#sym-800926)

Комментарий исходника

```
Assign warp policy instance to given viewport
```

<a id="sym-800932"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::UpdateClusterNodeViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 23 · function

```
void FDisplayClusterViewportConfiguration_ViewportManager::UpdateClusterNodeViewports(const FString & InClusterNodeId)
```

AST · строки 23–55

```
26 Вызывает ImplInitializeEntireClusterViewportsList()
28 Если (InClusterNodeId.IsEmpty())
31   Записывает в CurrentFrameViewports значение EntireClusterViewports
33 Иначе
36   Вызывает CurrentFrameViewports.Reset()
37   Перебор — for (const FDisplayClusterViewportConfiguration_Viewport& ViewportData : EntireClusterViewports)
39     Если (ViewportData.ClusterNodeId == InClusterNodeId)
41       Вызывает CurrentFrameViewports.Add(ViewportData)
47 Вызывает ImplUpdateViewports()
50 Если (!InClusterNodeId.IsEmpty())
53   Вызывает ImplUpdateViewportsWarpPolicy()
```

<a id="sym-800933"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::UpdateCustomViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 57 · function

```
void FDisplayClusterViewportConfiguration_ViewportManager::UpdateCustomViewports(const TArray<FString> & InViewportNames)
```

AST · строки 57–73

```
60 Вызывает ImplInitializeEntireClusterViewportsList()
63 Перебор — for (const FDisplayClusterViewportConfiguration_Viewport& ViewportData : EntireClusterViewports)
65   Если (InViewportNames.Contains(ViewportData.ViewportId))
67     Вызывает CurrentFrameViewports.Add(ViewportData)
72 Вызывает ImplUpdateViewports()
```

<a id="sym-800934"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 75 · function

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewports()
```

AST · строки 75–116

```
77 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl();
78 Если (!ViewportManager)
80   Завершает вызов без значения
84 Объявляет — const TArray<TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>> EntireClusterDCViewports = ViewportManager->ImplGetEntireClusterViewports();
85 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : EntireClusterDCViewports)
88   Если (Viewport.IsValid() && !Viewport->IsInternalViewport())
91     Если (!ImplFindViewportInEntireCluster(Viewport->GetId()))
94       Вызывает ViewportManager->ImplDeleteViewport(Viewport)
100 Перебор — for (FDisplayClusterViewportConfiguration_Viewport& ViewportData : CurrentFrameViewports)
102   Вызывает ViewportData.CreateOrUpdateViewportInstance(Configuration)
106 Перебор — for (FDisplayClusterViewportConfiguration_Viewport& ViewportData : CurrentFrameViewports)
108   Вызывает ViewportData.PostUpdateViewportInstance(Configuration)
112 Перебор — for (const TSharedPtr<FDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : ViewportManager->ImplGetEntireClusterViewports())
114   Вызывает FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy(Viewport, nullptr)
```

<a id="sym-800935"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewportsWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 118 · function

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewportsWarpPolicy()
```

AST · строки 118–178

```
120 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration.GetViewportManagerImpl();
121 Если (!ViewportManager)
123   Завершает вызов без значения
127 Объявляет — TArray<UDisplayClusterCameraComponent*> CurrentFrameViewPointCameraComponent;
128 Перебор — for (const FDisplayClusterViewportConfiguration_Viewport& ViewportData : CurrentFrameViewports)
130   Если (ViewportData.ViewPointCameraComponent)
132     Вызывает CurrentFrameViewPointCameraComponent.AddUnique(ViewportData.ViewPointCameraComponent)
137 Перебор — for (UDisplayClusterCameraComponent* ViewPointComponent : CurrentFrameViewPointCameraComponent)
141   Если (ViewPointComponent->ShouldUseEntireClusterViewports(ViewportManager))
143     Если (IDisplayClusterWarpPolicy* WarpPolicy = ViewPointComponent->GetWarpPolicy(ViewportManager))
146       Объявляет — TArray<FDisplayClusterViewportConfiguration_Viewport> ViewPointViewports;
147       Объявляет — const FString ViewPointComponentId = ViewPointComponent->GetName();
148       Перебор — for (const FDisplayClusterViewportConfiguration_Viewport& ViewportData : EntireClusterViewports)
150         Если (ViewportData.ConfigurationViewport.Camera == ViewPointComponentId)
152           Вызывает ViewPointViewports.Add(ViewportData)
157       Перебор — for (FDisplayClusterViewportConfiguration_Viewport& ViewportData : ViewPointViewports)
160         Если (FDisplayClusterViewportConfiguration_Viewport const* CurrentFrameViewportData = ImplFindCurrentFrameViewports(ViewportData.ViewportId))
163           Вызывает FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy(CurrentFrameViewportData->Viewport, WarpPolicy)
165         Иначе
169           Вызывает ViewportData.CreateOrUpdateViewportInstance(Configuration)
172           Вызывает FDisplayClusterViewportConfiguration_Viewport::SetViewportWarpPolicy(ViewportData.Viewport, WarpPolicy)
```

<a id="sym-800936"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplInitializeEntireClusterViewportsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 180 · function

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplInitializeEntireClusterViewportsList()
```

AST · строки 180–205

```
182 Объявляет — const UDisplayClusterConfigurationData* ConfigurationData = Configuration.GetConfigurationData();
182 Операция — ;
183 Если (ConfigurationData && ConfigurationData->Cluster)
186   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNodeConfigurationIt : ConfigurationData->Cluster->Nodes)
188     Если (const UDisplayClusterConfigurationClusterNode* ClusterNodeConfiguration = ClusterNodeConfigurationIt.Value)
190       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportIt : ClusterNodeConfiguration->Viewports)
192         Если (const UDisplayClusterConfigurationViewport* ConfigurationViewport = ViewportIt.Value)
194           Объявляет — const FString& ClusterNodeId = ClusterNodeConfigurationIt.Key;
195           Объявляет — const FString& ViewportId = ViewportIt.Key;
196           Если (!ClusterNodeId.IsEmpty() && !ViewportId.IsEmpty() && ConfigurationViewport->IsViewportEnabled())
198             Вызывает EntireClusterViewports.Add(FDisplayClusterViewportConfiguration_Viewport(ClusterNodeId, ViewportId, *ConfigurationViewport))
```

<a id="sym-800937"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 207 · function

```
FDisplayClusterViewportConfiguration_Viewport const * FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster(const FString & InViewportId) const
```

AST · строки 207–213

```
209 Возвращает EntireClusterViewports.FindByPredicate([InViewportId](const FDisplayClusterViewportConfiguration_Viewport& ViewportItem) { return ViewportItem.ViewportId == InViewportId; })
```

<a id="sym-800938"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster::__anonaf13a6ed0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 210 · function

```
FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster::__anonaf13a6ed0102(const FDisplayClusterViewportConfiguration_Viewport& ViewportItem)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [InViewportId]
211 Возвращает ViewportItem.ViewportId == InViewportId
```

<a id="sym-800939"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 215 · function

```
FDisplayClusterViewportConfiguration_Viewport const * FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports(const FString & InViewportId) const
```

AST · строки 215–221

```
217 Возвращает CurrentFrameViewports.FindByPredicate([InViewportId](const FDisplayClusterViewportConfiguration_Viewport& ViewportItem) { return ViewportItem.ViewportId == InViewportId; })
```

<a id="sym-800940"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports::__anonaf13a6ed0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.cpp, строка 218 · function

```
FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports::__anonaf13a6ed0202(const FDisplayClusterViewportConfiguration_Viewport& ViewportItem)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [InViewportId]
219 Возвращает ViewportItem.ViewportId == InViewportId
```

<a id="sym-800941"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::FDisplayClusterViewportConfiguration_ViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 15 · function

```
FDisplayClusterViewportConfiguration_ViewportManager::FDisplayClusterViewportConfiguration_ViewportManager(FDisplayClusterViewportConfiguration & InConfiguration)
```

AST · строки 15–17

```
16 Инициализирует — : Configuration(InConfiguration)
17 Пустое тело функции.
```

<a id="sym-800942"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::UpdateClusterNodeViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 24 · prototype

```
void FDisplayClusterViewportConfiguration_ViewportManager::UpdateClusterNodeViewports(const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0801.md#sym-800932)

Комментарий исходника

```
Updates the list of viewports for the specified cluster node name, using ConfigurationData.

@param ClusterNodeId - cluster node name (special names are supported)
```

<a id="sym-800943"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::UpdateCustomViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 30 · prototype

```
void FDisplayClusterViewportConfiguration_ViewportManager::UpdateCustomViewports(const TArray<FString> & InViewportNames)
```

[Разбор связанной реализации](symbols-0801.md#sym-800933)

Комментарий исходника

```
Updates only the viewports for the specified list with the names of the viewports using ConfigurationData.

@param InViewportNames - a list of viewport names to create or update.
```

<a id="sym-800944"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 34 · prototype

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewports()
```

[Разбор связанной реализации](symbols-0801.md#sym-800934)

Комментарий исходника

```
Update viewports instances in ViewportManager.
```

<a id="sym-800945"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewportsWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 37 · prototype

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplUpdateViewportsWarpPolicy()
```

[Разбор связанной реализации](symbols-0801.md#sym-800935)

Комментарий исходника

```
Update all viewports warp policies.
```

<a id="sym-800946"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplInitializeEntireClusterViewportsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 40 · prototype

```
void FDisplayClusterViewportConfiguration_ViewportManager::ImplInitializeEntireClusterViewportsList()
```

[Разбор связанной реализации](symbols-0801.md#sym-800936)

Комментарий исходника

```
Initialize variable EntireClusterViewports from configuration.
```

<a id="sym-800947"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 43 · prototype

```
FDisplayClusterViewportConfiguration_Viewport const * FDisplayClusterViewportConfiguration_ViewportManager::ImplFindViewportInEntireCluster(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800937)

Комментарий исходника

```
Find the data of the viewport instance by name in the entire cluster.
```

<a id="sym-800948"></a>

## FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Configuration/DisplayClusterViewportConfiguration_ViewportManager.h, строка 46 · prototype

```
FDisplayClusterViewportConfiguration_Viewport const * FDisplayClusterViewportConfiguration_ViewportManager::ImplFindCurrentFrameViewports(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800939)

Комментарий исходника

```
Find the viewport instance data by name in the current rendering frame.
```

<a id="sym-800949"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportPreview_InternalEnums.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportPreviewShowLogMsgOnce)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-800950"></a>

## FDisplayClusterViewportProxyData::FDisplayClusterViewportProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportProxyData.h, строка 29 · function

```
FDisplayClusterViewportProxyData::FDisplayClusterViewportProxyData(const TSharedRef<FDisplayClusterViewportProxy,ESPMode::ThreadSafe> & InDestViewportProxy)
```

AST · строки 29–31

```
30 Инициализирует — : DestViewportProxy(InDestViewportProxy)
31 Пустое тело функции.
```

<a id="sym-800951"></a>

## FDisplayClusterViewportProxyData::~FDisplayClusterViewportProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportProxyData.h, строка 32 · prototype

```
FDisplayClusterViewportProxyData::~FDisplayClusterViewportProxyData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-800952"></a>

## FDisplayClusterViewportRemap::UpdateViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 14 · function

```
bool FDisplayClusterViewportRemap::UpdateViewportRemap(const FDisplayClusterViewport & InViewport,const FDisplayClusterConfigurationViewport_Remap & InRemapConfiguration)
```

AST · строки 14–63

```
16 Если (InRemapConfiguration.bEnable)
18   Объявляет — TArray<FDisplayClusterViewportRemapData> NewRemapRegions;
20   Если (InRemapConfiguration.BaseRemap.IsValid())
22     Вызывает NewRemapRegions.Add(CreateRemapData(InRemapConfiguration.BaseRemap))
25   Перебор — for (const auto& RemapRegion : InRemapConfiguration.RemapRegions)
27     Если (RemapRegion.IsValid())
29       Вызывает NewRemapRegions.Add(CreateRemapData(RemapRegion))
33   Если (RemapRegions.Num() != NewRemapRegions.Num())
35     Записывает в bIsNeedUpdateRemapMesh значение true
37   Иначе
39     Цикл — for (int32 RegionIt = 0; RegionIt < RemapRegions.Num(); RegionIt++)
41       Если (NewRemapRegions[RegionIt] != RemapRegions[RegionIt])
43         Записывает в bIsNeedUpdateRemapMesh значение true
44         Выходит из ближайшего цикла или switch — break;
49   Если (bIsNeedUpdateRemapMesh)
51     Вызывает RemapRegions.Empty()
52     Вызывает RemapRegions.Append(NewRemapRegions)
54     Возвращает true
57   Возвращает false
60 Вызывает Empty()
62 Возвращает true
```

<a id="sym-800953"></a>

## FDisplayClusterViewportRemap::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 65 · function

```
void FDisplayClusterViewportRemap::Update(const FDisplayClusterViewport & InViewport,const FIntPoint & InRenderFrameSize)
```

AST · строки 65–88

```
68 Если (InViewport.Configuration->IsPreviewRendering())
70   Завершает вызов без значения
73 Объявляет — const FDisplayClusterViewport_RenderSettings& RenderSettings = InViewport.GetRenderSettings();
75 Если (ViewportRegion != RenderSettings.Rect || RenderFrameSize != InRenderFrameSize)
77   Записывает в bIsNeedUpdateRemapMesh значение true
80 Если (bIsNeedUpdateRemapMesh)
83   Записывает в ViewportRegion значение RenderSettings.Rect
84   Записывает в RenderFrameSize значение InRenderFrameSize
86   Вызывает ImplUpdateRemapMesh(InViewport)
```

<a id="sym-800954"></a>

## FDisplayClusterViewportRemap::Empty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 90 · function

```
void FDisplayClusterViewportRemap::Empty()
```

AST · строки 90–94

```
92 Вызывает RemapRegions.Empty()
93 Вызывает RemapMesh.Reset()
```

<a id="sym-800955"></a>

## FDisplayClusterViewportRemap::GetRemapMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 96 · function

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterViewportRemap::GetRemapMesh() const
```

AST · строки 96–101

```
98 Вызывает check(IsInGameThread())
100 Возвращает RemapMesh
```

<a id="sym-800956"></a>

## FDisplayClusterViewportRemap::ImplUpdateRemapMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 103 · function

```
void FDisplayClusterViewportRemap::ImplUpdateRemapMesh(const FDisplayClusterViewport & InViewport)
```

AST · строки 103–132

```
105 Вызывает check(IsInGameThread())
107 Записывает в bIsNeedUpdateRemapMesh значение false
110 Если (!IsUsed())
112   Вызывает RemapMesh.Reset()
113   Завершает вызов без значения
117 Объявляет — FDisplayClusterRender_MeshGeometry RemapGeometry;
118 Если (ImplBuildGeometry(RemapGeometry))
120   Если (!RemapMesh.IsValid())
123     Записывает в RemapMesh значение IDisplayCluster::Get().GetRenderMgr()->CreateMeshComponent()
126   Вызывает RemapMesh->AssignMeshGeometry(&RemapGeometry)
128 Иначе
130   Вызывает RemapMesh.Reset()
```

<a id="sym-800957"></a>

## FDisplayClusterViewportRemap::ImplBuildGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 134 · function

```
bool FDisplayClusterViewportRemap::ImplBuildGeometry(FDisplayClusterRender_MeshGeometry & OutGeometry) const
```

AST · строки 134–212

```
136 Объявляет — const FIntPoint ViewportSize = ViewportRegion.Size();
138 Перебор — for (const FDisplayClusterViewportRemapData& RegionIt : RemapRegions)
140   Объявляет — TArray<FVector> OutVertices;
141   Объявляет — TArray<FVector2D> OutUV;
149   Вызывает OutVertices.Add(FVector(RegionIt.DstRect.Min.X, RegionIt.DstRect.Min.Y, 0))
150   Вызывает OutVertices.Add(FVector(RegionIt.DstRect.Min.X, RegionIt.DstRect.Max.Y, 0))
151   Вызывает OutVertices.Add(FVector(RegionIt.DstRect.Max.X, RegionIt.DstRect.Max.Y, 0))
152   Вызывает OutVertices.Add(FVector(RegionIt.DstRect.Max.X, RegionIt.DstRect.Min.Y, 0))
154   Объявляет — const FIntPoint DstRectSize = RegionIt.DstRect.Size();
155   Объявляет — const FVector RectCenter = FVector(RegionIt.DstRect.Min) + 0.5f * FVector(DstRectSize);
157   Объявляет — float SinAngle, CosAngle;
158   Вызывает FMath::SinCos(&SinAngle, &CosAngle, FMath::DegreesToRadians(RegionIt.DstAngle))
160   Объявляет — FVector RotatedSize = FVector::ZeroVector;
161   Записывает в RotatedSize.X значение DstRectSize.X * FMath::Abs(CosAngle) + DstRectSize.Y * FMath::Abs(SinAngle)
162   Записывает в RotatedSize.Y значение DstRectSize.X * FMath::Abs(SinAngle) + DstRectSize.Y * FMath::Abs(CosAngle)
163   Объявляет — FVector Offset = 0.5f * RotatedSize - 0.5f * FVector(DstRectSize);
165   Перебор — for (FVector& PtsIt : OutVertices)
168     Объявляет — FVector LocalPts = PtsIt - RectCenter;
169     Записывает в PtsIt значение LocalPts.RotateAngleAxis(RegionIt.DstAngle, FVector(0,0,1)) + RectCenter + Offset
172     Обновляет PtsIt.X операцией /= с RenderFrameSize.X
173     Обновляет PtsIt.Y операцией /= с RenderFrameSize.Y
174     Записывает в PtsIt.Y значение 1 - PtsIt.Y
178   Объявляет — FIntRect SrcRect = RegionIt.SrcRect;
179   Записывает в SrcRect.Min.X значение FMath::Max(SrcRect.Min.X, 0)
180   Записывает в SrcRect.Min.Y значение FMath::Max(SrcRect.Min.Y, 0)
181   Записывает в SrcRect.Max.X значение FMath::Min(SrcRect.Max.X, ViewportSize.X)
182   Записывает в SrcRect.Max.Y значение FMath::Min(SrcRect.Max.Y, ViewportSize.Y)
185   Объявляет — float U0 = float(((!RegionIt.bSrcFlipH) ? SrcRect.Min.X : SrcRect.Max.X) + ViewportRegion.Min.X) / float(RenderFrameSize.X);
186   Объявляет — float U1 = float(((!RegionIt.bSrcFlipH) ? SrcRect.Max.X : SrcRect.Min.X) + ViewportRegion.Min.X) / float(RenderFrameSize.X);
188   Объявляет — float V0 = float(((RegionIt.bSrcFlipV) ? SrcRect.Min.Y : SrcRect.Max.Y) + ViewportRegion.Min.Y) / float(RenderFrameSize.Y);
189   Объявляет — float V1 = float(((RegionIt.bSrcFlipV) ? SrcRect.Max.Y : SrcRect.Min.Y) + ViewportRegion.Min.Y) / float(RenderFrameSize.Y);
191   Вызывает OutUV.Add(FVector2D(U0, V1))
192   Вызывает OutUV.Add(FVector2D(U0, V0))
193   Вызывает OutUV.Add(FVector2D(U1, V0))
194   Вызывает OutUV.Add(FVector2D(U1, V1))
197   Объявляет — int32 Index = OutGeometry.Vertices.Num();
199   Вызывает OutGeometry.Vertices.Append(OutVertices)
200   Вызывает OutGeometry.UV.Append(OutUV)
202   Вызывает OutGeometry.Triangles.Add(Index + 0)
203   Вызывает OutGeometry.Triangles.Add(Index + 1)
204   Вызывает OutGeometry.Triangles.Add(Index + 2)
206   Вызывает OutGeometry.Triangles.Add(Index + 3)
207   Вызывает OutGeometry.Triangles.Add(Index + 0)
208   Вызывает OutGeometry.Triangles.Add(Index + 2)
211 Возвращает OutGeometry.Triangles.Num() > 0
```

<a id="sym-800958"></a>

## FDisplayClusterViewportRemap::CreateRemapData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.cpp, строка 214 · function

```
FDisplayClusterViewportRemapData FDisplayClusterViewportRemap::CreateRemapData(const FDisplayClusterConfigurationViewport_RemapData & CfgRemapData) const
```

AST · строки 214–238

```
216 Объявляет — FDisplayClusterViewportRemapData NewRegion;
219 Записывает в NewRegion.SrcRect значение CfgRemapData.ViewportRegion.ToRect()
220 Если (NewRegion.SrcRect.IsEmpty())
222   Записывает в NewRegion.SrcRect значение FIntRect(0, 0, ViewportRegion.Width(), ViewportRegion.Height())
225 Записывает в NewRegion.bSrcFlipH значение CfgRemapData.bFlipH
226 Записывает в NewRegion.bSrcFlipV значение CfgRemapData.bFlipV
229 Записывает в NewRegion.DstRect значение CfgRemapData.OutputRegion.ToRect()
230 Если (NewRegion.DstRect.IsEmpty())
232   Записывает в NewRegion.DstRect значение NewRegion.SrcRect + ViewportRegion.Min
235 Записывает в NewRegion.DstAngle значение CfgRemapData.Angle
237 Возвращает NewRegion
```

<a id="sym-800959"></a>

## FDisplayClusterViewportRemap::UpdateViewportRemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 24 · prototype

```
bool FDisplayClusterViewportRemap::UpdateViewportRemap(const FDisplayClusterViewport & InViewport,const FDisplayClusterConfigurationViewport_Remap & InRemapConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800952)

Комментарий исходника

```
Updates the configuration to match the specified viewport's output remapping configuration
@param InViewport - The viewport whose remapping configuration is being updated
@param InRemapConfiguration - The remapping configuration to update to
@returns true if the render geometry needs updating after the configuration has been updated; otherwise, false
```

<a id="sym-800960"></a>

## FDisplayClusterViewportRemap::GetRemapMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 27 · prototype

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterViewportRemap::GetRemapMesh() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800955)

Комментарий исходника

```
Gets a pointer to the mesh geometry to use for rendering the remapped regions
```

<a id="sym-800961"></a>

## FDisplayClusterViewportRemap::IsUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 30 · function

```
bool FDisplayClusterViewportRemap::IsUsed() const
```

AST · строки 30–30

```
30 Возвращает RemapRegions.Num() > 0
```

<a id="sym-800962"></a>

## FDisplayClusterViewportRemap::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 37 · prototype

```
void FDisplayClusterViewportRemap::Update(const FDisplayClusterViewport & InViewport,const FIntPoint & InRenderFrameSize)
```

[Разбор связанной реализации](symbols-0801.md#sym-800953)

Комментарий исходника

```
Updates the render geometry used to render the remapped regions for the specified viewport
@param InViewport - The viewport whose remapping configuration is being updated
@param InRenderFrameSize - The size of the render frame the viewports are being rendered to
```

<a id="sym-800963"></a>

## FDisplayClusterViewportRemap::Empty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 41 · prototype

```
void FDisplayClusterViewportRemap::Empty()
```

[Разбор связанной реализации](symbols-0801.md#sym-800954)

Комментарий исходника

```
Empies all configured remapping regions and resets the mesh geometry
```

<a id="sym-800964"></a>

## FDisplayClusterViewportRemap::ImplUpdateRemapMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 45 · prototype

```
void FDisplayClusterViewportRemap::ImplUpdateRemapMesh(const FDisplayClusterViewport & InViewport)
```

[Разбор связанной реализации](symbols-0801.md#sym-800956)

Комментарий исходника

```
Updates the mesh used to render the remapped regions of the specified viewport
```

<a id="sym-800965"></a>

## FDisplayClusterViewportRemap::ImplBuildGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 48 · prototype

```
bool FDisplayClusterViewportRemap::ImplBuildGeometry(FDisplayClusterRender_MeshGeometry & OutGeometry) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800957)

Комментарий исходника

```
Builds the mesh geometry needed to display the remapped regions
```

<a id="sym-800966"></a>

## FDisplayClusterViewportRemap::CreateRemapData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemap.h, строка 51 · prototype

```
FDisplayClusterViewportRemapData FDisplayClusterViewportRemap::CreateRemapData(const FDisplayClusterConfigurationViewport_RemapData & CfgRemapData) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800958)

Комментарий исходника

```
Creates a data structure to store a remapped region from the configuration data structure
```

<a id="sym-800967"></a>

## FDisplayClusterViewportRemapData::operator ==

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemapData.h, строка 24 · function

```
bool FDisplayClusterViewportRemapData::operator ==(const FDisplayClusterViewportRemapData & In) const
```

AST · строки 24–31

```
26 Возвращает SrcRect == In.SrcRect && DstRect == In.DstRect && DstAngle == In.DstAngle && bSrcFlipH == In.bSrcFlipH && bSrcFlipV == In.bSrcFlipV
```

<a id="sym-800968"></a>

## FDisplayClusterViewportRemapData::operator !=

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewportRemapData.h, строка 33 · function

```
bool FDisplayClusterViewportRemapData::operator !=(const FDisplayClusterViewportRemapData & In) const
```

AST · строки 33–36

```
35 Возвращает (operator==(In)) == false
```

<a id="sym-800969"></a>

## FDisplayClusterViewport_CameraDepthOfField::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CameraDepthOfField.cpp, строка 9 · function

```
void FDisplayClusterViewport_CameraDepthOfField::SetupSceneView(FSceneView & InOutView) const
```

AST · строки 9–18

```
11 Записывает в InOutView.bEnableDynamicCocOffset значение bEnableDepthOfFieldCompensation
12 Записывает в InOutView.InFocusDistance значение DistanceToWall + DistanceToWallOffset
14 Если (CompensationLUT.IsValid())
16   Записывает в InOutView.DynamicCocOffsetLUT значение CompensationLUT->GetResource() ? CompensationLUT->GetResource()->GetTextureRHI() : nullptr
```

<a id="sym-800970"></a>

## UE::DisplayCluster::Viewport::CustomFrustumHelpers::ClampPercent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.cpp, строка 37 · function

```
double UE::DisplayCluster::Viewport::CustomFrustumHelpers::ClampPercent(double InValue)
```

AST · строки 37–42

```
39 Объявляет — const double MaxCustomFrustumValue = double(GDisplayClusterRenderCustomFrustumMaxValue) / 100;
41 Возвращает FMath::Clamp(InValue, -MaxCustomFrustumValue, MaxCustomFrustumValue)
```

<a id="sym-800971"></a>

## UE::DisplayCluster::Viewport::CustomFrustumHelpers::AdjustOverscanValuesToEnforceMinimumSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.cpp, строка 49 · function

```
void UE::DisplayCluster::Viewport::CustomFrustumHelpers::AdjustOverscanValuesToEnforceMinimumSize(double & InOutFromValue,double & InOutToValue)
```

AST · строки 49–76

```
51 Объявляет — const double MinSize = FMath::Max(GDisplayClusterRenderCustomFrustumMinSizeValue * 0.01, 0);
55 Объявляет — const double ExpectedSize = InOutFromValue + InOutToValue + 1;
59 Если (ExpectedSize < MinSize)
62   Объявляет — const double NegativeFromValue = -FMath::Min(InOutFromValue, 0);
63   Объявляет — const double NegativeToValue = -FMath::Min(InOutToValue, 0);
66   Объявляет — const double NegativeRange = NegativeFromValue + NegativeToValue;
67   Если (NegativeRange > 0)
70     Объявляет — const double AdjustMult = (MinSize - ExpectedSize) / NegativeRange;
72     Обновляет InOutFromValue операцией += с NegativeFromValue * AdjustMult
73     Обновляет InOutToValue операцией += с NegativeToValue * AdjustMult
```

<a id="sym-800972"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.cpp, строка 82 · function

```
bool FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateProjectionAngles(const FDisplayClusterViewport_CustomFrustumRuntimeSettings & InRuntimeSettings,double & InOutLeft,double & InOutRight,double & InOutTop,double & InOutBottom)
```

AST · строки 82–103

```
89 Если (InRuntimeSettings.bIsEnabled)
91   Объявляет — const FVector2D SizeFOV(InOutRight - InOutLeft, InOutTop - InOutBottom);
92   Объявляет — const FMarginSet FovMargins = InRuntimeSettings.CustomFrustumPercent * SizeFOV;
94   Обновляет InOutLeft операцией -= с FovMargins.Left
95   Обновляет InOutRight операцией += с FovMargins.Right
96   Обновляет InOutBottom операцией -= с FovMargins.Bottom
97   Обновляет InOutTop операцией += с FovMargins.Top
99   Возвращает true
102 Возвращает false
```

<a id="sym-800973"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.cpp, строка 105 · function

```
void FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings(const FString & InViewportId,const FDisplayClusterViewport_CustomFrustumSettings & InCustomFrustumSettings,FDisplayClusterViewport_CustomFrustumRuntimeSettings & InOutRuntimeSettings,FIntRect & InOutRenderTargetRect,const TCHAR * InCustomResourceName)
```

AST · строки 105–167

```
112 Объявляет — using namespace UE::DisplayCluster::Viewport;
114 Объявляет — const FIntPoint Size = InOutRenderTargetRect.Size();
117 Если (!GDisplayClusterRenderCustomFrustumEnable || !InCustomFrustumSettings.bEnabled)
119   Завершает вызов без значения
122 Объявляет — const double MaxCustomFrustumValue = double(GDisplayClusterRenderCustomFrustumMaxValue) / 100;
123 Выбор ветви — switch (InCustomFrustumSettings.Unit)
125   Ветка EDisplayClusterViewport_FrustumUnit::Percent
127     Записывает в InOutRuntimeSettings.bIsEnabled значение true
128     Вызывает InOutRuntimeSettings.CustomFrustumPercent.AssignMargins(InCustomFrustumSettings.GetClamped(-MaxCustomFrustumValue, MaxCustomFrustumValue))
129     Выходит из ближайшего цикла или switch — break;
132   Ветка EDisplayClusterViewport_FrustumUnit::Pixels
134     Записывает в InOutRuntimeSettings.bIsEnabled значение true
135     Вызывает InOutRuntimeSettings.CustomFrustumPercent.AssignMargins((InCustomFrustumSettings / Size).GetClamped(-MaxCustomFrustumValue, MaxCustomFrustumValue))
136     Выходит из ближайшего цикла или switch — break;
139   Ветка default
140     Завершает вызов без значения
144 Вызывает CustomFrustumHelpers::AdjustOverscanValuesToEnforceMinimumSize(InOutRuntimeSettings.CustomFrustumPercent.Left, InOutRuntimeSettings.CustomFrustumPercent.Right)
145 Вызывает CustomFrustumHelpers::AdjustOverscanValuesToEnforceMinimumSize(InOutRuntimeSettings.CustomFrustumPercent.Bottom, InOutRuntimeSettings.CustomFrustumPercent.Top)
148 Вызывает InOutRuntimeSettings.CustomFrustumPixels.AssignMargins((InOutRuntimeSettings.CustomFrustumPercent * Size).GetRoundToInt())
151 Вызывает InOutRuntimeSettings.CustomFrustumPercent.AssignMargins(FMarginSet(InOutRuntimeSettings.CustomFrustumPixels) / Size)
154 Если (InCustomFrustumSettings.bAdaptResolution)
156   Объявляет — const FIntRect NewCustomFrustumRect( FIntPoint(0, 0), Size + InOutRuntimeSettings.CustomFrustumPixels.Size() );
162   Записывает в InOutRenderTargetRect значение FDisplayClusterViewportHelpers::GetValidViewportRect( NewCustomFrustumRect, InViewportId, InCustomResourceName ? InCustomResourceName : TEXT("CustomFrustum"))
```

<a id="sym-800974"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.h, строка 22 · prototype

```
void FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateCustomFrustumSettings(const FString & InViewportId,const FDisplayClusterViewport_CustomFrustumSettings & InCustomFrustumSettings,FDisplayClusterViewport_CustomFrustumRuntimeSettings & InOutRuntimeSettings,FIntRect & InOutRenderTargetRect,const TCHAR * InCustomResourceName=nullptr)
```

[Разбор связанной реализации](symbols-0801.md#sym-800973)

Комментарий исходника

```
Update custom frustum settings

@param InViewportId            - owner viewport name
@param InCustomFrustumSettings - CustomFrustum settings
@param InOutRuntimeSettings    - CustomFrustum runtime settings.
@param InOutRenderTargetRect   - Viewport rect, changeable during CustomFrustum
@param InCustomResourceName    - (opt) The unique resource name used for log messages.
                                       Use a new custom resource name for each new location from which this function is called.
```

<a id="sym-800975"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.h, строка 37 · prototype

```
bool FDisplayClusterViewport_CustomFrustumRuntimeSettings::UpdateProjectionAngles(const FDisplayClusterViewport_CustomFrustumRuntimeSettings & InCustomFrustumSettings,double & InOutLeft,double & InOutRight,double & InOutTop,double & InOutBottom)
```

[Разбор связанной реализации](symbols-0801.md#sym-800972)

Комментарий исходника

```
Update projection angles by custom frustum

@param InCustomFrustumSettings   - the CustomFrustum runtime settings.
@param InOutLeft                 - the value of the left projection plane that you want to change
@param InOutRight                - the value of the right projection plane that you want to change
@param InOutTop                  - the value of the top projection plane that you want to change
@param InOutBottom               - the value of the bottom projection plane that you want to change
```

<a id="sym-800976"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPercent::GetAspectRatioMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.h, строка 57 · function

```
double FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPercent::GetAspectRatioMult() const
```

AST · строки 57–70

```
60 Объявляет — const double WidthMult = 1 + Left + Right;
61 Объявляет — const double HeightMult = 1 + Top + Bottom;
63 Если (WidthMult <= 0.f || HeightMult <= 0.f)
66   Возвращает 1
69 Возвращает WidthMult / HeightMult
```

<a id="sym-800977"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPixels::GetInnerRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.h, строка 79 · function

```
FIntRect FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPixels::GetInnerRect(const FIntRect & InRect) const
```

AST · строки 79–85

```
81 Объявляет — const FIntPoint InnerSize = InRect.Size() - Size();
82 Объявляет — const FIntPoint InnerPos = FIntPoint(Left, Top);
84 Возвращает FIntRect(InnerPos, InnerPos + InnerSize)
```

<a id="sym-800978"></a>

## FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPixels::Size

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_CustomFrustumRuntimeSettings.h, строка 87 · function

```
FIntPoint FDisplayClusterViewport_CustomFrustumRuntimeSettings::FCustomFrustumPixels::Size() const
```

Возвращает результат FIntPoint с аргументами Left + Right, Top + Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FIntPoint(Left + Right, Top + Bottom)
```

<a id="sym-800979"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_InternalEnums.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportShowLogMsgOnce)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-800980"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::UpdateProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.cpp, строка 28 · function

```
bool FDisplayClusterViewport_OverscanRuntimeSettings::UpdateProjectionAngles(const FDisplayClusterViewport_OverscanRuntimeSettings & InOverscanRuntimeSettings,double & InOutLeft,double & InOutRight,double & InOutTop,double & InOutBottom)
```

AST · строки 28–49

```
35 Если (InOverscanRuntimeSettings.bIsEnabled)
37   Объявляет — const FVector2D SizeFOV(InOutRight - InOutLeft, InOutTop - InOutBottom);
38   Объявляет — const FMarginSet FovMargins = InOverscanRuntimeSettings.OverscanPercent * SizeFOV;
40   Обновляет InOutLeft операцией -= с FovMargins.Left
41   Обновляет InOutRight операцией += с FovMargins.Right
42   Обновляет InOutBottom операцией -= с FovMargins.Bottom
43   Обновляет InOutTop операцией += с FovMargins.Top
45   Возвращает true
48 Возвращает false
```

<a id="sym-800981"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::UpdateOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.cpp, строка 51 · function

```
void FDisplayClusterViewport_OverscanRuntimeSettings::UpdateOverscanSettings(const FString & InViewportId,const FDisplayClusterViewport_OverscanSettings & InOverscanSettings,FDisplayClusterViewport_OverscanRuntimeSettings & InOutOverscanRuntimeSettings,FIntRect & InOutRenderTargetRect)
```

AST · строки 51–186

```
58 Если (!GDisplayClusterRenderOverscanEnable || !InOverscanSettings.bEnabled)
60   Завершает вызов без значения
63 Объявляет — const FIntPoint Size = InOutRenderTargetRect.Size();
64 Если (Size.GetMin() <= 0)
67   Записывает в InOutOverscanRuntimeSettings значение FDisplayClusterViewport_OverscanRuntimeSettings()
69   Завершает вызов без значения
80 Объявляет — const double OverscanMaxValue = FMath::Max(0, double(GDisplayClusterRenderOverscanMaxValue) / 100);
82 Выбор ветви — switch (InOverscanSettings.Unit)
84   Ветка EDisplayClusterViewport_FrustumUnit::Percent
86     Записывает в InOutOverscanRuntimeSettings.bIsEnabled значение true
87     Записывает в InOutOverscanRuntimeSettings.OverscanPercent значение InOverscanSettings.GetClamped(0, OverscanMaxValue)
88     Выходит из ближайшего цикла или switch — break;
91   Ветка EDisplayClusterViewport_FrustumUnit::Pixels
93     Записывает в InOutOverscanRuntimeSettings.bIsEnabled значение true
94     Записывает в InOutOverscanRuntimeSettings.OverscanPercent значение (InOverscanSettings / Size).GetClamped(0, OverscanMaxValue)
95     Выходит из ближайшего цикла или switch — break;
98   Ветка default
99     Выходит из ближайшего цикла или switch — break;
103 Если (InOutOverscanRuntimeSettings.bIsEnabled)
106   Объявляет — const FIntMarginSet OverscanPixels = (InOutOverscanRuntimeSettings.OverscanPercent * Size).GetRoundToInt();
109   Вызывает InOutOverscanRuntimeSettings.OverscanPixels.AssignMargins(OverscanPixels)
110   Вызывает InOutOverscanRuntimeSettings.BaseOverscanPixels.AssignMargins(OverscanPixels)
114   Записывает в InOutOverscanRuntimeSettings.OverscanPercent значение FMarginSet(InOutOverscanRuntimeSettings.OverscanPixels) / Size
116   Объявляет — const FIntPoint OverscanSize = Size + InOutOverscanRuntimeSettings.OverscanPixels.Size();
117   Записывает в InOutOverscanRuntimeSettings.bOversize значение InOverscanSettings.bOversize
120   Если (InOutOverscanRuntimeSettings.bOversize)
122     Объявляет — const FIntPoint ValidOverscanSize = FDisplayClusterViewportHelpers::GetValidViewportRect(FIntRect(FIntPoint(0, 0), OverscanSize), InViewportId, TEXT("Overscan")).Size();
123     Если (OverscanSize != ValidOverscanSize)
126       Записывает в InOutOverscanRuntimeSettings.bOversize значение false
131   Если (InOutOverscanRuntimeSettings.bOversize)
133     Записывает в InOutRenderTargetRect.Max значение OverscanSize
135     Завершает вызов без значения
163   Объявляет — const FMarginSet AdjustedOverscanPercent = FMarginSet(InOutOverscanRuntimeSettings.OverscanPixels) / OverscanSize;
164   Объявляет — const FOverscanPixels AdjustedOverscanPixels((AdjustedOverscanPercent * Size).GetRoundToInt());
167   Объявляет — const FIntPoint InnerRegionSize = Size - AdjustedOverscanPixels.Size();
171   Если (InnerRegionSize.GetMin() <= 0)
174     Записывает в InOutOverscanRuntimeSettings значение FDisplayClusterViewport_OverscanRuntimeSettings()
176     Завершает вызов без значения
180   Записывает в InOutOverscanRuntimeSettings.OverscanPercent значение FMarginSet(AdjustedOverscanPixels) / InnerRegionSize
183   Записывает в InOutOverscanRuntimeSettings.OverscanPixels значение AdjustedOverscanPixels
```

<a id="sym-800982"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::UpdateOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.h, строка 22 · prototype

```
void FDisplayClusterViewport_OverscanRuntimeSettings::UpdateOverscanSettings(const FString & InViewportId,const FDisplayClusterViewport_OverscanSettings & InOverscanSettings,FDisplayClusterViewport_OverscanRuntimeSettings & InOutOverscanRuntimeSettings,FIntRect & InOutRenderTargetRect)
```

[Разбор связанной реализации](symbols-0801.md#sym-800981)

Комментарий исходника

```
Update overscan settings

@param InViewport            - owner viewport
@param InOutRuntimeSettings  - the overscan runtime settings.
@param InOutRenderTargetRect - Viewport rect, changeable during overscanning
```

<a id="sym-800983"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::UpdateProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.h, строка 32 · prototype

```
bool FDisplayClusterViewport_OverscanRuntimeSettings::UpdateProjectionAngles(const FDisplayClusterViewport_OverscanRuntimeSettings & InOverscanRuntimeSettings,double & InOutLeft,double & InOutRight,double & InOutTop,double & InOutBottom)
```

[Разбор связанной реализации](symbols-0801.md#sym-800980)

Комментарий исходника

```
Update projection angles by overscan

@param InOverscanRuntimeSettings - the overscan runtime settings.
@param InOutLeft                 - the value of the left projection plane that you want to change
@param InOutRight                - the value of the right projection plane that you want to change
@param InOutTop                  - the value of the top projection plane that you want to change
@param InOutBottom               - the value of the bottom projection plane that you want to change
```

<a id="sym-800984"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::FOverscanPixels::GetInnerRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.h, строка 47 · function

```
FIntRect FDisplayClusterViewport_OverscanRuntimeSettings::FOverscanPixels::GetInnerRect(const FIntRect & InRect) const
```

AST · строки 47–53

```
49 Объявляет — const FIntPoint InnerSize = InRect.Size() - Size();
50 Объявляет — const FIntPoint InnerPos = FIntPoint(Left, Top);
52 Возвращает FIntRect(InnerPos, InnerPos + InnerSize)
```

<a id="sym-800985"></a>

## FDisplayClusterViewport_OverscanRuntimeSettings::FOverscanPixels::Size

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/DisplayClusterViewport_OverscanRuntimeSettings.h, строка 55 · function

```
FIntPoint FDisplayClusterViewport_OverscanRuntimeSettings::FOverscanPixels::Size() const
```

Возвращает результат FIntPoint с аргументами Left + Right, Top + Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FIntPoint(Left + Right, Top + Bottom)
```

<a id="sym-800986"></a>

## FImplDisplayClusterViewport_CameraMotionBlur::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/ImplDisplayClusterViewport_CameraMotionBlur.h, строка 14 · function

```
void FImplDisplayClusterViewport_CameraMotionBlur::SetupSceneView(const FDisplayClusterViewport_Context & ViewportContext,FSceneView & InOutView) const
```

AST · строки 14–74

```
16 Выбор ветви — switch (BlurSetup.Mode)
18   Ветка EDisplayClusterViewport_CameraMotionBlur::Off
20     Записывает в InOutView.bCameraMotionBlur значение false
21     Выходит из ближайшего цикла или switch — break;
23   Ветка EDisplayClusterViewport_CameraMotionBlur::On
25     Записывает в InOutView.bCameraMotionBlur значение true
26     Выходит из ближайшего цикла или switch — break;
28   Ветка EDisplayClusterViewport_CameraMotionBlur::Override
30     Записывает в InOutView.bCameraMotionBlur значение true
32     Объявляет — FViewMatrices::FMinimalInitializer Initializer;
33     Записывает в Initializer.ViewRotationMatrix значение FInverseRotationMatrix(BlurSetup.CameraRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
38     Записывает в Initializer.ViewOrigin значение BlurSetup.CameraLocation
39     Записывает в Initializer.ProjectionMatrix значение ViewportContext.ProjectionMatrix
40     Объявляет — FViewMatrices ViewMatrices(Initializer);
43     Если (ViewportContext.ContextNum >= (uint32)CameraMatrices.Num())
45       Вызывает CameraMatrices.AddZeroed(ViewportContext.ContextNum + 1)
46       Перебор — for (FViewMatrices& It : CameraMatrices)
48         Записывает в It значение ViewMatrices
52     Объявляет — FViewMatrices& PrevViewMatrices = CameraMatrices[ViewportContext.ContextNum];
54     Объявляет — FVector DeltaTranslation = (PrevViewMatrices.GetPreViewTranslation() - ViewMatrices.GetPreViewTranslation());
56     Обновляет DeltaTranslation.X операцией *= с BlurSetup.TranslationScale
57     Обновляет DeltaTranslation.Y операцией *= с BlurSetup.TranslationScale
58     Обновляет DeltaTranslation.Z операцией *= с BlurSetup.TranslationScale
60     Объявляет — FMatrix InvViewProj = ViewMatrices.ComputeInvProjectionNoAAMatrix() * ViewMatrices.GetTranslatedViewMatrix().GetTransposed();
61     Объявляет — FMatrix PrevViewProj = FTranslationMatrix(DeltaTranslation) * PrevViewMatrices.GetTranslatedViewMatrix() * PrevViewMatrices.ComputeProjectionNoAAMatrix();
63     Записывает в InOutView.ClipToPrevClipOverride значение InvViewProj * PrevViewProj
66     Записывает в PrevViewMatrices значение ViewMatrices
68     Выходит из ближайшего цикла или switch — break;
70   Ветка EDisplayClusterViewport_CameraMotionBlur::Undefined
71   Ветка default
72     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-800987"></a>

## FImplDisplayClusterViewport_CameraMotionBlur::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Containers/ImplDisplayClusterViewport_CameraMotionBlur.h, строка 76 · function

```
void FImplDisplayClusterViewport_CameraMotionBlur::BeginUpdateSettings()
```

AST · строки 76–79

```
78 Записывает в BlurSetup значение FDisplayClusterViewport_CameraMotionBlur()
```

<a id="sym-800988"></a>

## FDisplayClusterViewport::FDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 62 · function

```
FDisplayClusterViewport::FDisplayClusterViewport(const TSharedRef<FDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> & InConfiguration,const FString & InViewportBaseId,const EDisplayClusterViewportFlags InViewportFlags,const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InProjectionPolicy,const FIntPoint * InOptTilePos)
```

AST · строки 62–111

```
68 Инициализирует — : Configuration(InConfiguration) , ViewportBaseId(InViewportBaseId) , ViewportFlags(InViewportFlags) , ViewportId(InConfiguration->BuildViewportName(InViewportBaseId, InViewportFlags, InOptTilePos)) , ClusterNodeId(InConfiguration->GetClusterNodeId()) , ViewportProxy(MakeShared<FDisplayClusterViewportProxy, ESPMode::ThreadSafe>( InConfiguration, ViewportBaseId, InViewportFlags, ViewportId, InProjectionPolicy)) , ViewportPreview(MakeShared< FDisplayClusterViewportPreview, ESPMode::ThreadSafe>(InConfiguration, ViewportId)) , UninitializedProjectionPolicy(InProjectionPolicy) , Contexts(CurrentFrameData.Contexts)
79 Вызывает check(!ClusterNodeId.IsEmpty())
80 Вызывает check(!ViewportBaseId.IsEmpty())
81 Вызывает check(UninitializedProjectionPolicy.IsValid())
84 Если (EnumHasAnyFlags(InViewportFlags, EDisplayClusterViewportFlags::ICVFX_AnyRole))
88   Записывает в RenderSettings.bVisible значение false
92   Вызывает EnumAddFlags(RenderSettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InternalResource)
96   Вызывает FDisplayClusterViewportConfigurationHelpers_ICVFX::UpdateLegacyRuntimeICVFXFlagsFromViewportFlags(*this)
99 Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
102   Вызывает ENQUEUE_RENDER_COMMAND(CreateDisplayClusterViewportProxy)( [ ViewportManagerProxy = ViewportManagerProxy->AsShared() , ViewportProxy = ViewportProxy ](FRHICommandListImmediate& RHICmdList) { ViewportManagerProxy->CreateViewport_RenderThread(ViewportProxy); } )
```

<a id="sym-800989"></a>

## FDisplayClusterViewport::FDisplayClusterViewport::__anon6283e1340102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 106 · function

```
FDisplayClusterViewport::FDisplayClusterViewport::__anon6283e1340102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 106–108

```
103 Захват лямбды — [ ViewportManagerProxy = ViewportManagerProxy->AsShared() , ViewportProxy = ViewportProxy ]
107 Вызывает ViewportManagerProxy->CreateViewport_RenderThread(ViewportProxy)
```

<a id="sym-800990"></a>

## FDisplayClusterViewport::~FDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 113 · function

```
FDisplayClusterViewport::~FDisplayClusterViewport()
```

AST · строки 113–142

```
115 Если (FDisplayClusterViewportManagerProxy* ViewportManagerProxy = Configuration->Proxy->GetViewportManagerProxyImpl())
118   Вызывает ENQUEUE_RENDER_COMMAND(DeleteDisplayClusterViewportProxy)( [ ViewportManagerProxy = ViewportManagerProxy->AsShared() , ViewportProxy = ViewportProxy ](FRHICommandListImmediate& RHICmdList) { ViewportManagerProxy->DeleteViewport_RenderThread(ViewportProxy); } )
128 Вызывает OpenColorIO.Reset()
131 Вызывает OnHandleEndScene()
134 Вызывает ProjectionPolicy.Reset()
135 Вызывает UninitializedProjectionPolicy.Reset()
137 Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
140   Вызывает ViewportManager->ResetSceneRenderTargetSize()
```

<a id="sym-800991"></a>

## FDisplayClusterViewport::~FDisplayClusterViewport::__anon6283e1340202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 122 · function

```
FDisplayClusterViewport::~FDisplayClusterViewport::__anon6283e1340202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 122–124

```
119 Захват лямбды — [ ViewportManagerProxy = ViewportManagerProxy->AsShared() , ViewportProxy = ViewportProxy ]
123 Вызывает ViewportManagerProxy->DeleteViewport_RenderThread(ViewportProxy)
```

<a id="sym-800992"></a>

## FDisplayClusterViewport::GetViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 144 · function

```
IDisplayClusterViewportPreview & FDisplayClusterViewport::GetViewportPreview() const
```

Возвращает результат ViewportPreview.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
146 Возвращает ViewportPreview.Get()
```

<a id="sym-800993"></a>

## FDisplayClusterViewport::GetViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 149 · function

```
TSharedRef<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> FDisplayClusterViewport::GetViewportProxy() const
```

AST · строки 149–152

```
151 Возвращает ViewportProxy
```

<a id="sym-800994"></a>

## FDisplayClusterViewport::CreateViewportProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 154 · function

```
FDisplayClusterViewportProxyData * FDisplayClusterViewport::CreateViewportProxyData()
```

AST · строки 154–183

```
156 Объявляет — FDisplayClusterViewportProxyData* OutViewportProxyData = new FDisplayClusterViewportProxyData(ViewportProxy);
158 Записывает в OutViewportProxyData->OpenColorIO значение OpenColorIO
161 Если (UDisplayClusterDisplayDeviceBaseComponent* DisplayDevice = GetDisplayDeviceComponent(Configuration->GetPreviewSettings().DisplayDeviceRootActorType))
163   Записывает в OutViewportProxyData->DisplayDeviceProxy значение DisplayDevice->GetDisplayDeviceProxy(GetConfiguration())
166 Записывает в OutViewportProxyData->RenderSettings значение RenderSettings
167 Вызывает OutViewportProxyData->RenderSettingsICVFX.SetParameters(RenderSettingsICVFX)
168 Вызывает OutViewportProxyData->PostRenderSettings.SetParameters(PostRenderSettings)
171 Записывает в OutViewportProxyData->OverscanRuntimeSettings значение OverscanRuntimeSettings
173 Записывает в OutViewportProxyData->RemapMesh значение ViewportRemap.GetRemapMesh()
175 Записывает в OutViewportProxyData->ProjectionPolicy значение ProjectionPolicy
177 Записывает в OutViewportProxyData->CurrentFrameData значение CurrentFrameData
179 Записывает в OutViewportProxyData->Resources значение Resources
180 Записывает в OutViewportProxyData->ViewStates значение ViewStates
182 Возвращает OutViewportProxyData
```

<a id="sym-800995"></a>

## FDisplayClusterViewport::UseSameOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 185 · function

```
bool FDisplayClusterViewport::UseSameOCIO(const IDisplayClusterViewport * InViewportPtr) const
```

AST · строки 185–193

```
187 Если (const FDisplayClusterViewport* InViewport = static_cast<const FDisplayClusterViewport*>(InViewportPtr))
189   Возвращает IsOpenColorIOEquals(*InViewport)
192 Возвращает false
```

<a id="sym-800996"></a>

## FDisplayClusterViewport::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 195 · function

```
void FDisplayClusterViewport::BeginNewFrame(const FIntPoint & InRenderFrameSize)
```

AST · строки 195–201

```
197 Вызывает check(IsInGameThread())
200 Вызывает ViewportRemap.Update(*this, InRenderFrameSize)
```

<a id="sym-800997"></a>

## FDisplayClusterViewport::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 203 · function

```
void FDisplayClusterViewport::FinalizeNewFrame()
```

AST · строки 203–217

```
205 Вызывает check(IsInGameThread())
208 Вызывает CustomPostProcessSettings.FinalizeFrame()
211 Если (ProjectionPolicy.IsValid())
213   Вызывает ProjectionPolicy->UpdateProxyData(this)
216 Вызывает RenderSettings.FinishUpdateSettings()
```

<a id="sym-800998"></a>

## FDisplayClusterViewport::GatherActiveExtensions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 219 · function

```
const TArray<FSceneViewExtensionRef> FDisplayClusterViewport::GatherActiveExtensions(const int32 ViewIndex,FViewport * InViewport) const
```

AST · строки 219–240

```
221 Объявляет — FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl();
222 Если (ViewportManager && Contexts.IsValidIndex(ViewIndex))
225   Вызывает ViewportManager->SetCurrentStereoViewIndexForViewPointExtension(Contexts[ViewIndex].StereoViewIndex)
228 Объявляет — TArray<FSceneViewExtensionRef> OutExtensions;
229 Вызывает ImplGatherActiveExtensions(ViewIndex, InViewport, OutExtensions)
231 Если (ViewportManager)
233   Вызывает ViewportManager->SetCurrentStereoViewIndexForViewPointExtension(INDEX_NONE)
237 Вызывает Algo::SortBy(OutExtensions, &ISceneViewExtension::GetPriority, TGreater<>())
239 Возвращает OutExtensions
```

<a id="sym-800999"></a>

## FDisplayClusterViewport::ImplGatherActiveExtensions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 242 · function

```
void FDisplayClusterViewport::ImplGatherActiveExtensions(const int32 ViewIndex,FViewport * InViewport,TArray<FSceneViewExtensionRef> & OutExtensions) const
```

AST · строки 242–290

```
245 Выбор ветви — switch (RenderSettings.CaptureMode)
247   Ветка EDisplayClusterViewportCaptureMode::Default
248   Ветка EDisplayClusterViewportCaptureMode::MoviePipeline
249     Если (InViewport)
251       Объявляет — FDisplayClusterSceneViewExtensionContext ViewExtensionContext(InViewport, AsShared());
252       Записывает в OutExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(ViewExtensionContext)
253       Завершает вызов без значения
255     Иначе
257       Если (UWorld* CurrentWorld = Configuration->GetCurrentWorld())
259         Объявляет — FDisplayClusterSceneViewExtensionContext ViewExtensionContext(CurrentWorld->Scene, AsShared());
260         Записывает в OutExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(ViewExtensionContext)
261         Завершает вызов без значения
266     Завершает вызов без значения
268   Ветка EDisplayClusterViewportCaptureMode::Chromakey
269   Ветка EDisplayClusterViewportCaptureMode::Lightcard
272     Если (FDisplayClusterViewportManager* ViewportManager = Configuration->GetViewportManagerImpl())
274       Если (ViewportManager->GetViewportManagerViewPointExtension().IsValid())
277         Вызывает OutExtensions.Add(ViewportManager->GetViewportManagerViewPointExtension()->AsShared())
279       Если (ViewportManager->GetViewportManagerViewExtension().IsValid())
282         Вызывает OutExtensions.Add(ViewportManager->GetViewportManagerViewExtension()->AsShared())
285     Выходит из ближайшего цикла или switch — break;
287   Ветка default
288     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-801000"></a>

## FDisplayClusterViewport::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/DisplayClusterViewport.cpp, строка 292 · function

```
void FDisplayClusterViewport::Initialize()
```

Передаёт управление ViewportPreview->Initialize с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 292–296

```
295 Вызывает ViewportPreview->Initialize(*this)
```

