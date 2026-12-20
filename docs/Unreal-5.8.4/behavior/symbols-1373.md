# Записи 1372001–1373000

[По модулям](README.md) · [Предыдущий том](symbols-1372.md) · [Следующий том](symbols-1374.md)

<a id="sym-1372001"></a>

## FLevelUtils::IsApplyingLevelTransform

Source/Runtime/Engine/Public/LevelUtils.h, строка 205 · prototype

```
bool FLevelUtils::IsApplyingLevelTransform()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332171)

<a id="sym-1372002"></a>

## FLightComponentId::FLightComponentId

Source/Runtime/Engine/Public/LightComponentId.h, строка 14 · function

```
FLightComponentId::FLightComponentId()
```

AST · строки 14–17

```
15 Инициализирует — : IDValue(0)
16 Пустое тело функции.
```

<a id="sym-1372003"></a>

## FLightComponentId::IsValid

Source/Runtime/Engine/Public/LightComponentId.h, строка 19 · function

```
bool FLightComponentId::IsValid() const
```

Результат определяет оператор > для левого операнда IDValue и правого операнда 0.

AST · строки 19–22

```
21 Возвращает IDValue > 0
```

<a id="sym-1372004"></a>

## FLightComponentId::operator ==

Source/Runtime/Engine/Public/LightComponentId.h, строка 24 · function

```
bool FLightComponentId::operator ==(FLightComponentId OtherId) const
```

Результат определяет оператор == для левого операнда IDValue и правого операнда OtherId.IDValue.

AST · строки 24–27

```
26 Возвращает IDValue == OtherId.IDValue
```

<a id="sym-1372005"></a>

## FLightComponentId::operator <

Source/Runtime/Engine/Public/LightComponentId.h, строка 29 · function

```
bool FLightComponentId::operator <(FLightComponentId OtherId) const
```

Результат определяет оператор < для левого операнда IDValue и правого операнда OtherId.IDValue.

AST · строки 29–32

```
31 Возвращает IDValue < OtherId.IDValue
```

<a id="sym-1372006"></a>

## GetTypeHash

Source/Runtime/Engine/Public/LightComponentId.h, строка 34 · function

```
uint32 GetTypeHash(FLightComponentId Id)
```

Возвращает результат GetTypeHash с аргументами Id.IDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GetTypeHash(Id.IDValue)
```

<a id="sym-1372007"></a>

## FLightComponentId::GetNextId

Source/Runtime/Engine/Public/LightComponentId.h, строка 39 · prototype

```
FLightComponentId FLightComponentId::GetNextId()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332206)

<a id="sym-1372008"></a>

## FLightComponentId::FLightComponentId

Source/Runtime/Engine/Public/LightComponentId.h, строка 46 · function

```
FLightComponentId::FLightComponentId(uint32 InIDValue)
```

AST · строки 46–49

```
47 Инициализирует — : IDValue(InIDValue)
48 Пустое тело функции.
```

<a id="sym-1372009"></a>

## IsTexelDebuggingEnabled

Source/Runtime/Engine/Public/LightMap.h, строка 44 · prototype

```
bool IsTexelDebuggingEnabled()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332209)

<a id="sym-1372010"></a>

## FLightMap::FLightMap

Source/Runtime/Engine/Public/LightMap.h, строка 63 · prototype

```
FLightMap::FLightMap()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332210)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1372011"></a>

## FLightMap::~FLightMap

Source/Runtime/Engine/Public/LightMap.h, строка 66 · function

```
FLightMap::~FLightMap()
```

Передаёт управление check с аргументами NumRefs == 0. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает check(NumRefs == 0)
```

<a id="sym-1372012"></a>

## FLightMap::ContainsLight

Source/Runtime/Engine/Public/LightMap.h, строка 73 · function

```
bool FLightMap::ContainsLight(const FGuid & LightGuid) const
```

AST · строки 73–76

```
75 Возвращает LightGuids.Find(LightGuid) != INDEX_NONE
```

<a id="sym-1372013"></a>

## FLightMap::AddReferencedObjects

Source/Runtime/Engine/Public/LightMap.h, строка 79 · function

```
void FLightMap::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1372014"></a>

## FLightMap::Serialize

Source/Runtime/Engine/Public/LightMap.h, строка 80 · prototype

```
void FLightMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332211)

<a id="sym-1372015"></a>

## FLightMap::GetInteraction

Source/Runtime/Engine/Public/LightMap.h, строка 81 · prototype

```
FLightMapInteraction FLightMap::GetInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372016"></a>

## FLightMap::GetShadowInteraction

Source/Runtime/Engine/Public/LightMap.h, строка 82 · function

```
FShadowMapInteraction FLightMap::GetShadowInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат FShadowMapInteraction::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает FShadowMapInteraction::None()
```

<a id="sym-1372017"></a>

## FLightMap::GetLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 85 · function

```
FLightMap2D * FLightMap::GetLightMap2D()
```

AST · строки 85–85

```
85 Возвращает NULL
```

<a id="sym-1372018"></a>

## FLightMap::GetLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 86 · function

```
const FLightMap2D * FLightMap::GetLightMap2D() const
```

AST · строки 86–86

```
86 Возвращает NULL
```

<a id="sym-1372019"></a>

## FLightMap::AddRef

Source/Runtime/Engine/Public/LightMap.h, строка 89 · function

```
void FLightMap::AddRef()
```

AST · строки 89–93

```
91 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
92 Операция — NumRefs++
```

<a id="sym-1372020"></a>

## FLightMap::Release

Source/Runtime/Engine/Public/LightMap.h, строка 94 · function

```
void FLightMap::Release()
```

AST · строки 94–102

```
96 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
97 Вызывает checkSlow(NumRefs > 0)
98 Если (--NumRefs == 0)
100   Вызывает Cleanup()
```

<a id="sym-1372021"></a>

## FLightMap::AllowsHighQualityLightmaps

Source/Runtime/Engine/Public/LightMap.h, строка 107 · function

```
bool FLightMap::AllowsHighQualityLightmaps() const
```

AST · строки 107–110

```
109 Возвращает bAllowHighQualityLightMaps
```

<a id="sym-1372022"></a>

## FLightMap::Cleanup

Source/Runtime/Engine/Public/LightMap.h, строка 120 · prototype

```
void FLightMap::Cleanup()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332212)

Комментарий исходника

```
Called when the light-map is no longer referenced.  Should release the lightmap's resources.
```

<a id="sym-1372023"></a>

## operator <<

Source/Runtime/Engine/Public/LightMap.h, строка 132 · prototype

```
FArchive & operator <<(FArchive & Ar,FLightMap * & R)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332297)

Комментарий исходника

```
Lightmap reference serializer
Intended to be used by TRefCountPtr's serializer, not called directly
```

<a id="sym-1372024"></a>

## FLightSample::FLightSample

Source/Runtime/Engine/Public/LightMap.h, строка 151 · function

```
FLightSample::FLightSample()
```

AST · строки 151–155

```
151 Инициализирует — : bIsMapped(false)
154 Вызывает FMemory::Memzero(Coefficients,sizeof(Coefficients))
```

<a id="sym-1372025"></a>

## FLightMapData2D::FLightMapData2D

Source/Runtime/Engine/Public/LightMap.h, строка 171 · function

```
FLightMapData2D::FLightMapData2D(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 171–175

```
171 Инициализирует — : Data(InSizeX * InSizeY), SizeX(InSizeX), SizeY(InSizeY)
175 Пустое тело функции.
```

<a id="sym-1372026"></a>

## FLightMapData2D::operator ()

Source/Runtime/Engine/Public/LightMap.h, строка 178 · function

```
const FLightSample & FLightMapData2D::operator ()(uint32 X,uint32 Y) const
```

Возвращает результат Data с аргументами SizeX * Y + X. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–178

```
178 Возвращает Data(SizeX * Y + X)
```

<a id="sym-1372027"></a>

## FLightMapData2D::operator ()

Source/Runtime/Engine/Public/LightMap.h, строка 179 · function

```
FLightSample & FLightMapData2D::operator ()(uint32 X,uint32 Y)
```

Возвращает результат Data с аргументами SizeX * Y + X. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–179

```
179 Возвращает Data(SizeX * Y + X)
```

<a id="sym-1372028"></a>

## FLightMapData2D::GetSizeX

Source/Runtime/Engine/Public/LightMap.h, строка 180 · function

```
uint32 FLightMapData2D::GetSizeX() const
```

AST · строки 180–180

```
180 Возвращает SizeX
```

<a id="sym-1372029"></a>

## FLightMapData2D::GetSizeY

Source/Runtime/Engine/Public/LightMap.h, строка 181 · function

```
uint32 FLightMapData2D::GetSizeY() const
```

AST · строки 181–181

```
181 Возвращает SizeY
```

<a id="sym-1372030"></a>

## FLightMap2D::FLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 202 · prototype

```
FLightMap2D::FLightMap2D()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332283)

<a id="sym-1372031"></a>

## FLightMap2D::FLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 203 · prototype

```
FLightMap2D::FLightMap2D(bool InAllowHighQualityLightMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1372032"></a>

## FLightMap2D::GetTexture

Source/Runtime/Engine/Public/LightMap.h, строка 212 · prototype

```
const UTexture2D * FLightMap2D::GetTexture(uint32 BasisIndex) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332285)

Комментарий исходника

```
Returns the texture containing the RGB coefficients for a specific basis.
@param	BasisIndex - The basis index.
@return	The RGB coefficient texture.
```

<a id="sym-1372033"></a>

## FLightMap2D::GetTexture

Source/Runtime/Engine/Public/LightMap.h, строка 213 · prototype

```
UTexture2D * FLightMap2D::GetTexture(uint32 BasisIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332286)

<a id="sym-1372034"></a>

## FLightMap2D::GetReferencedTextures

Source/Runtime/Engine/Public/LightMap.h, строка 215 · function

```
void FLightMap2D::GetReferencedTextures(TArray<UTexture2D * > & OutTextures) const
```

AST · строки 215–234

```
217 Цикл — for (int32 BasisIndex = 0; BasisIndex < UE_ARRAY_COUNT(Textures); BasisIndex++)
219   Если (Textures[BasisIndex])
221     Вызывает OutTextures.Add(Textures[BasisIndex])
225 Если (GetSkyOcclusionTexture())
227   Вызывает OutTextures.Add(GetSkyOcclusionTexture())
230 Если (GetAOMaterialMaskTexture())
232   Вызывает OutTextures.Add(GetAOMaterialMaskTexture())
```

<a id="sym-1372035"></a>

## FLightMap2D::GetSkyOcclusionTexture

Source/Runtime/Engine/Public/LightMap.h, строка 240 · prototype

```
UTexture2D * FLightMap2D::GetSkyOcclusionTexture() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332287)

Комментарий исходника

```
Returns SkyOcclusionTexture.
@return	The SkyOcclusionTexture.
```

<a id="sym-1372036"></a>

## FLightMap2D::GetAOMaterialMaskTexture

Source/Runtime/Engine/Public/LightMap.h, строка 242 · prototype

```
UTexture2D * FLightMap2D::GetAOMaterialMaskTexture() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332288)

<a id="sym-1372037"></a>

## FLightMap2D::GetVirtualTexture

Source/Runtime/Engine/Public/LightMap.h, строка 244 · function

```
ULightMapVirtualTexture2D * FLightMap2D::GetVirtualTexture(uint32 BasisIndex) const
```

Возвращает результат индексирования VirtualTextures значением BasisIndex. Проверка допустимости индекса внутри оператора [] зависит от типа VirtualTextures.

AST · строки 244–244

```
244 Возвращает VirtualTextures[BasisIndex]
```

<a id="sym-1372038"></a>

## FLightMap2D::IsVirtualTextureValid

Source/Runtime/Engine/Public/LightMap.h, строка 246 · prototype

```
bool FLightMap2D::IsVirtualTextureValid() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332289)

<a id="sym-1372039"></a>

## FLightMap2D::IsValid

Source/Runtime/Engine/Public/LightMap.h, строка 253 · prototype

```
bool FLightMap2D::IsValid(uint32 BasisIndex) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332290)

Комментарий исходника

```
Returns whether the specified basis has a valid lightmap texture or not.
@param	BasisIndex - The basis index.
@return	true if the specified basis has a valid lightmap texture, otherwise false
```

<a id="sym-1372040"></a>

## FLightMap2D::GetCoordinateScale

Source/Runtime/Engine/Public/LightMap.h, строка 255 · function

```
const FVector2D & FLightMap2D::GetCoordinateScale() const
```

Границы Ctags · строки 255–255

```
255 Возвращает CoordinateScale
```

<a id="sym-1372041"></a>

## FLightMap2D::GetCoordinateBias

Source/Runtime/Engine/Public/LightMap.h, строка 256 · function

```
const FVector2D & FLightMap2D::GetCoordinateBias() const
```

Границы Ctags · строки 256–256

```
256 Возвращает CoordinateBias
```

<a id="sym-1372042"></a>

## FLightMap2D::AddReferencedObjects

Source/Runtime/Engine/Public/LightMap.h, строка 259 · prototype

```
void FLightMap2D::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332292)

Комментарий исходника

```
FLightMap interface.
```

<a id="sym-1372043"></a>

## FLightMap2D::Serialize

Source/Runtime/Engine/Public/LightMap.h, строка 261 · prototype

```
void FLightMap2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332293)

<a id="sym-1372044"></a>

## FLightMap2D::GetInteraction

Source/Runtime/Engine/Public/LightMap.h, строка 262 · prototype

```
FLightMapInteraction FLightMap2D::GetInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332294)

<a id="sym-1372045"></a>

## FLightMap2D::GetShadowInteraction

Source/Runtime/Engine/Public/LightMap.h, строка 263 · prototype

```
FShadowMapInteraction FLightMap2D::GetShadowInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332295)

<a id="sym-1372046"></a>

## FLightMap2D::GetLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 266 · function

```
const FLightMap2D * FLightMap2D::GetLightMap2D() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 266–266

```
266 Возвращает this
```

<a id="sym-1372047"></a>

## FLightMap2D::GetLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 267 · function

```
FLightMap2D * FLightMap2D::GetLightMap2D()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 267–267

```
267 Возвращает this
```

<a id="sym-1372048"></a>

## FLightMap2D::AllocateLightMap

Source/Runtime/Engine/Public/LightMap.h, строка 280 · prototype

```
TRefCountPtr<FLightMap2D> FLightMap2D::AllocateLightMap(UObject * LightMapOuter,FQuantizedLightmapData * & SourceQuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & SourceShadowMapData,const FBoxSphereBounds & Bounds,ELightMapPaddingType InPaddingType,ELightMapFlags InLightmapFlags)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332279)

Комментарий исходника

```
Allocates texture space for the light-map and stores the light-map's raw data for deferred encoding.
If the light-map has no lights in it, it will return NULL.
SourceQuantizedData will be deleted by this function.
@param	LightMapOuter - The package to create the light-map and textures in.
@param	SourceQuantizedData - If the data is already quantized, the values will be in here, and not in RawData. 
@param	SourceShadowMapData - Shadow map data to be combined into the lightmap atlas, used when creating VT lightmaps
@param	Bounds - The bounds of the primitive the light-map will be rendered on.  Used as a hint to pack light-maps on nearby primitives in the same texture.
@param	InPaddingType - the method for padding the lightmap.
@param	LightmapFlags - flags that determine how the lightmap is stored (e.g. streamed or not)
```

<a id="sym-1372049"></a>

## FLightMap2D::AllocateInstancedLightMap

Source/Runtime/Engine/Public/LightMap.h, строка 295 · prototype

```
TRefCountPtr<FLightMap2D> FLightMap2D::AllocateInstancedLightMap(UObject * LightMapOuter,UInstancedStaticMeshComponent * Component,TArray<TUniquePtr<FQuantizedLightmapData>> SourceQuantizedData,TArray<TMap<ULightComponent *,TUniquePtr<FShadowMapData2D>>> && InstancedShadowMapData,UMapBuildDataRegistry * Registry,FGuid MapBuildDataId,const FBoxSphereBounds & Bounds,ELightMapPaddingType InPaddingType,ELightMapFlags LightmapFlags)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332280)

Комментарий исходника

```
Allocates texture space for the light-map and stores the light-map's raw data for deferred encoding.
If the light-map has no lights in it, it will return NULL.
SourceQuantizedData will be deleted by this function.
@param	Component - The component that owns this lightmap
@param	SourceQuantizedData - If the data is already quantized, the values will be in here, and not in RawData.
@param	Bounds - The bounds of the primitive the light-map will be rendered on.  Used as a hint to pack light-maps on nearby primitives in the same texture.
@param	InPaddingType - the method for padding the lightmap.
@param	LightmapFlags - flags that determine how the lightmap is stored (e.g. streamed or not)
```

<a id="sym-1372050"></a>

## FLightMap2D::EncodeTextures

Source/Runtime/Engine/Public/LightMap.h, строка 305 · prototype

```
void FLightMap2D::EncodeTextures(const FStaticLightingBuildContext * LightingContext,bool bLightingSuccessful,bool bMultithreadedEncode=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332281)

Комментарий исходника

```
Executes all pending light-map encoding requests.
@param	bLightingSuccessful	Whether the lighting build was successful or not.
@param	bForceCompletion	Force all encoding to be fully completed (they may be asynchronous).
```

<a id="sym-1372051"></a>

## FLightMap2D::EncodeShadowTexture

Source/Runtime/Engine/Public/LightMap.h, строка 311 · prototype

```
int32 FLightMap2D::EncodeShadowTexture(const FStaticLightingBuildContext * LightingContext,struct FLightMapPendingTexture & PendingTexture,TArray<TArray<FFourDistanceFieldSamples>> & MipData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332282)

Комментарий исходника

```
Constructs mip maps for a single shadowmap texture.
```

<a id="sym-1372052"></a>

## FLightMap2D::SetStatusUpdate

Source/Runtime/Engine/Public/LightMap.h, строка 315 · function

```
void FLightMap2D::SetStatusUpdate(bool bInEnable)
```

Выполняет присваивание bUpdateStatus из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в bUpdateStatus значение bInEnable
```

<a id="sym-1372053"></a>

## FLightMap2D::GetStatusUpdate

Source/Runtime/Engine/Public/LightMap.h, строка 320 · function

```
bool FLightMap2D::GetStatusUpdate()
```

AST · строки 320–323

```
322 Возвращает bUpdateStatus
```

<a id="sym-1372054"></a>

## FLightMap2D::FLightMap2D

Source/Runtime/Engine/Public/LightMap.h, строка 356 · prototype

```
FLightMap2D::FLightMap2D(const TArray<FGuid> & InLightGuids)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332284)

<a id="sym-1372055"></a>

## FLegacyLightMap1D::FLegacyLightMap1D

Source/Runtime/Engine/Public/LightMap.h, строка 416 · function

```
FLegacyLightMap1D::FLegacyLightMap1D()
```

Выполняет присваивание bAllowHighQualityLightMaps из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в bAllowHighQualityLightMaps значение false
```

<a id="sym-1372056"></a>

## FLegacyLightMap1D::Serialize

Source/Runtime/Engine/Public/LightMap.h, строка 422 · prototype

```
void FLegacyLightMap1D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332296)

Комментарий исходника

```
FLightMap interface.
```

<a id="sym-1372057"></a>

## FLegacyLightMap1D::GetInteraction

Source/Runtime/Engine/Public/LightMap.h, строка 424 · function

```
FLightMapInteraction FLegacyLightMap1D::GetInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат FLightMapInteraction::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает FLightMapInteraction::None()
```

<a id="sym-1372058"></a>

## FSelectedLightmapSample::FSelectedLightmapSample

Source/Runtime/Engine/Public/LightMap.h, строка 441 · function

```
FSelectedLightmapSample::FSelectedLightmapSample()
```

AST · строки 441–450

```
441 Инициализирует — : Component(NULL), NodeIndex(INDEX_NONE), Lightmap(NULL), Position(FVector::ZeroVector), LocalX(-1), LocalY(-1), MappingSizeX(-1), MappingSizeY(-1)
450 Пустое тело функции.
```

<a id="sym-1372059"></a>

## FSelectedLightmapSample::FSelectedLightmapSample

Source/Runtime/Engine/Public/LightMap.h, строка 453 · function

```
FSelectedLightmapSample::FSelectedLightmapSample(UPrimitiveComponent * InComponent,int32 InNodeIndex,FLightMapRef & InLightmap,FVector InPosition,int32 InLocalX,int32 InLocalY,int32 InMappingSizeX,int32 InMappingSizeY)
```

AST · строки 453–471

```
462 Инициализирует — : Component(InComponent), NodeIndex(InNodeIndex), Lightmap(InLightmap), Position(InPosition), LocalX(InLocalX), LocalY(InLocalY), MappingSizeX(InMappingSizeX), MappingSizeY(InMappingSizeY)
471 Пустое тело функции.
```

<a id="sym-1372060"></a>

## FDebugShadowRay::FDebugShadowRay

Source/Runtime/Engine/Public/LightMap.h, строка 481 · function

```
FDebugShadowRay::FDebugShadowRay(const FVector & InStart,const FVector & InEnd,bool bInHit)
```

AST · строки 481–485

```
481 Инициализирует — : Start(InStart), End(InEnd), bHit(bInHit)
485 Пустое тело функции.
```

<a id="sym-1372061"></a>

## FQuantizedLightmapData::FQuantizedLightmapData

Source/Runtime/Engine/Public/LightMap.h, строка 521 · function

```
FQuantizedLightmapData::FQuantizedLightmapData()
```

AST · строки 521–523

```
521 Инициализирует — : bHasSkyShadowing(false)
523 Пустое тело функции.
```

<a id="sym-1372062"></a>

## FQuantizedLightmapData::HasNonZeroData

Source/Runtime/Engine/Public/LightMap.h, строка 525 · prototype

```
bool FQuantizedLightmapData::HasNonZeroData() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332300)

<a id="sym-1372063"></a>

## FQuantizedLightmapData::Serialize

Source/Runtime/Engine/Public/LightMap.h, строка 527 · prototype

```
void FQuantizedLightmapData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332299)

<a id="sym-1372064"></a>

## IsTexelMapped

Source/Runtime/Engine/Public/LightMap.h, строка 539 · function

```
bool IsTexelMapped(const TArray<FLightMapCoefficients> & MappingData,int32 X,int32 Y,int32 Pitch)
```

AST · строки 539–544

```
541 Объявляет — const FLightMapCoefficients& Sample = MappingData[Y * Pitch + X];
542 Объявляет — bool bIsMapped = (Sample.Coverage > 0);
543 Возвращает bIsMapped
```

<a id="sym-1372065"></a>

## CropUnmappedTexels

Source/Runtime/Engine/Public/LightMap.h, строка 555 · function

```
void CropUnmappedTexels(const TMappingData & MappingData,int32 SizeX,int32 SizeY,FIntRect & CroppedRect)
```

AST · строки 555–603

```
557 Объявляет — int32 StartX = 0;
558 Объявляет — int32 StartY = 0;
559 Объявляет — int32 EndX = SizeX;
560 Объявляет — int32 EndY = SizeY;
562 Записывает в CroppedRect.Min.X значение EndX
563 Записывает в CroppedRect.Min.Y значение EndY
564 Записывает в CroppedRect.Max.X значение StartX - 1
565 Записывает в CroppedRect.Max.Y значение StartY - 1
567 Цикл — for ( int32 Y = StartY; Y < EndY; ++Y )
569   Объявляет — bool bIsMappedRow = false;
572   Цикл — for ( int32 X = StartX; X < EndX; ++X )
574     Если ( IsTexelMapped( MappingData, X, Y, SizeX ) )
576       Записывает в CroppedRect.Min.X значение FMath::Min<int32>(CroppedRect.Min.X, X)
577       Записывает в bIsMappedRow значение true
578       Выходит из ближайшего цикла или switch — break;
583   Цикл — for ( int32 X = EndX-1; X > CroppedRect.Max.X; --X )
585     Если ( IsTexelMapped( MappingData, X, Y, SizeX ) )
587       Записывает в CroppedRect.Max.X значение X
588       Выходит из ближайшего цикла или switch — break;
592   Если ( bIsMappedRow )
594     Записывает в CroppedRect.Min.Y значение FMath::Min<int32>(CroppedRect.Min.Y, Y)
595     Записывает в CroppedRect.Max.Y значение FMath::Max<int32>(CroppedRect.Max.Y, Y)
599 Записывает в CroppedRect.Max.X значение CroppedRect.Max.X + 1
600 Записывает в CroppedRect.Max.Y значение CroppedRect.Max.Y + 1
601 Записывает в CroppedRect.Min.X значение FMath::Min<int32>(CroppedRect.Min.X, CroppedRect.Max.X)
602 Записывает в CroppedRect.Min.Y значение FMath::Min<int32>(CroppedRect.Min.Y, CroppedRect.Max.Y)
```

<a id="sym-1372066"></a>

## FLightmapResourceCluster::FLightmapResourceCluster

Source/Runtime/Engine/Public/LightMap.h, строка 611 · function

```
FLightmapResourceCluster::FLightmapResourceCluster()
```

AST · строки 611–611

```
611 Инициализирует — : AllocatedVT(nullptr)
611 Пустое тело функции.
```

<a id="sym-1372067"></a>

## FLightmapResourceCluster::~FLightmapResourceCluster

Source/Runtime/Engine/Public/LightMap.h, строка 612 · prototype

```
FLightmapResourceCluster::~FLightmapResourceCluster()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332301)

<a id="sym-1372068"></a>

## FLightmapResourceCluster::InitRHI

Source/Runtime/Engine/Public/LightMap.h, строка 614 · prototype

```
void FLightmapResourceCluster::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332310)

<a id="sym-1372069"></a>

## FLightmapResourceCluster::ReleaseRHI

Source/Runtime/Engine/Public/LightMap.h, строка 615 · prototype

```
void FLightmapResourceCluster::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332311)

<a id="sym-1372070"></a>

## FLightmapResourceCluster::SetFeatureLevelAndInitialize

Source/Runtime/Engine/Public/LightMap.h, строка 617 · prototype

```
void FLightmapResourceCluster::SetFeatureLevelAndInitialize(const FStaticFeatureLevel InFeatureLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332304)

<a id="sym-1372071"></a>

## FLightmapResourceCluster::TryInitializeUniformBuffer

Source/Runtime/Engine/Public/LightMap.h, строка 618 · prototype

```
void FLightmapResourceCluster::TryInitializeUniformBuffer()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332303)

<a id="sym-1372072"></a>

## FLightmapResourceCluster::UpdateUniformBuffer

Source/Runtime/Engine/Public/LightMap.h, строка 619 · prototype

```
void FLightmapResourceCluster::UpdateUniformBuffer()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332305)

<a id="sym-1372073"></a>

## FLightmapResourceCluster::GetAllocatedVT

Source/Runtime/Engine/Public/LightMap.h, строка 626 · prototype

```
const IAllocatedVirtualTexture * FLightmapResourceCluster::GetAllocatedVT() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332307)

Комментарий исходника

```
Allocates virtual texture on demand and returns it, may return nullptr if not using virtual texture
'const' method setting 'mutable' member is not amazing, but this is required to work around ordering of render commands submitted from main thread,
it's possible for commands that want to access AllocatedVT from here execute before this has a chance to run InitRHI()
```

<a id="sym-1372074"></a>

## FLightmapResourceCluster::ConditionalCreateAllocatedVT

Source/Runtime/Engine/Public/LightMap.h, строка 627 · prototype

```
void FLightmapResourceCluster::ConditionalCreateAllocatedVT()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332308)

<a id="sym-1372075"></a>

## FLightmapResourceCluster::ReleaseAllocatedVT

Source/Runtime/Engine/Public/LightMap.h, строка 628 · prototype

```
void FLightmapResourceCluster::ReleaseAllocatedVT()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332309)

<a id="sym-1372076"></a>

## FLightmapResourceCluster::GetUseVirtualTexturing

Source/Runtime/Engine/Public/LightMap.h, строка 629 · prototype

```
bool FLightmapResourceCluster::GetUseVirtualTexturing() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332302)

<a id="sym-1372077"></a>

## FLightSceneDesc::GetTransform

Source/Runtime/Engine/Public/LightSceneDesc.h, строка 9 · function

```
const FTransform & FLightSceneDesc::GetTransform() const
```

Границы Ctags · строки 9–12

```
11 Возвращает Transform
```

<a id="sym-1372078"></a>

## FLightSceneDesc::GetPosition

Source/Runtime/Engine/Public/LightSceneDesc.h, строка 14 · function

```
FVector4 FLightSceneDesc::GetPosition() const
```

AST · строки 14–17

```
16 Возвращает FVector4(GetTransform().GetLocation(), 1)
```

<a id="sym-1372079"></a>

## FLightSceneDesc::GetSceneProxy

Source/Runtime/Engine/Public/LightSceneDesc.h, строка 19 · function

```
FLightSceneProxy * FLightSceneDesc::GetSceneProxy() const
```

AST · строки 19–22

```
21 Возвращает SceneProxy
```

<a id="sym-1372080"></a>

## FLightSceneProxyFixLayout::~FLightSceneProxyFixLayout

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 36 · prototype

```
FLightSceneProxyFixLayout::~FLightSceneProxyFixLayout()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372081"></a>

## FLightSceneProxy::FLightSceneProxy

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 49 · prototype

```
FLightSceneProxy::FLightSceneProxy(const ULightComponent * InLightComponent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332312)

Комментарий исходника

```
Initialization constructors.
```

<a id="sym-1372082"></a>

## FLightSceneProxy::FLightSceneProxy

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 50 · prototype

```
FLightSceneProxy::FLightSceneProxy(const FLightSceneProxyDesc & Desc)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332313)

<a id="sym-1372083"></a>

## FLightSceneProxy::~FLightSceneProxy

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 51 · prototype

```
FLightSceneProxy::~FLightSceneProxy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332314)

<a id="sym-1372084"></a>

## FLightSceneProxy::AffectsBounds

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 58 · function

```
bool FLightSceneProxy::AffectsBounds(const FBoxSphereBounds & Bounds) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1372085"></a>

## FLightSceneProxy::SetLightFunctionMaterial_GameThread

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 63 · prototype

```
void FLightSceneProxy::SetLightFunctionMaterial_GameThread(const ULightComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332325)

<a id="sym-1372086"></a>

## FLightSceneProxy::SetTransmission_GameThread

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 64 · prototype

```
void FLightSceneProxy::SetTransmission_GameThread(const ULightComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332323)

<a id="sym-1372087"></a>

## FLightSceneProxy::GetBoundingSphere

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 66 · prototype

```
FSphere FLightSceneProxy::GetBoundingSphere() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332321)

<a id="sym-1372088"></a>

## FLightSceneProxy::GetRadius

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 69 · function

```
float FLightSceneProxy::GetRadius() const
```

AST · строки 69–69

```
69 Возвращает FLT_MAX
```

<a id="sym-1372089"></a>

## FLightSceneProxy::GetOuterConeAngle

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 70 · function

```
float FLightSceneProxy::GetOuterConeAngle() const
```

AST · строки 70–70

```
70 Возвращает 0.0f
```

<a id="sym-1372090"></a>

## FLightSceneProxy::GetSourceRadius

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 71 · function

```
float FLightSceneProxy::GetSourceRadius() const
```

AST · строки 71–71

```
71 Возвращает 0.0f
```

<a id="sym-1372091"></a>

## FLightSceneProxy::IsInverseSquared

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 72 · function

```
bool FLightSceneProxy::IsInverseSquared() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1372092"></a>

## FLightSceneProxy::IsRectLight

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 73 · function

```
bool FLightSceneProxy::IsRectLight() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-1372093"></a>

## FLightSceneProxy::IsLocalLight

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 74 · function

```
bool FLightSceneProxy::IsLocalLight() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1372094"></a>

## FLightSceneProxy::HasSourceTexture

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 75 · function

```
bool FLightSceneProxy::HasSourceTexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1372095"></a>

## FLightSceneProxy::GetLightSourceAngle

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 76 · function

```
float FLightSceneProxy::GetLightSourceAngle() const
```

AST · строки 76–76

```
76 Возвращает 0.0f
```

<a id="sym-1372096"></a>

## FLightSceneProxy::GetShadowSourceAngleFactor

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 77 · function

```
float FLightSceneProxy::GetShadowSourceAngleFactor() const
```

AST · строки 77–77

```
77 Возвращает 1.0f
```

<a id="sym-1372097"></a>

## FLightSceneProxy::GetTraceDistance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 78 · function

```
float FLightSceneProxy::GetTraceDistance() const
```

AST · строки 78–78

```
78 Возвращает 0.0f
```

<a id="sym-1372098"></a>

## FLightSceneProxy::GetEffectiveScreenRadius

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 81 · function

```
float FLightSceneProxy::GetEffectiveScreenRadius(const FViewMatrices & ShadowViewMatrices,const FIntPoint & CameraViewRectSize) const
```

AST · строки 81–81

```
81 Возвращает 0.0f
```

<a id="sym-1372099"></a>

## FLightSceneProxy::GetEffectiveScreenRadius

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 84 · function

```
float FLightSceneProxy::GetEffectiveScreenRadius(const FViewMatrices & ShadowViewMatrices) const
```

AST · строки 84–84

```
84 Возвращает 0.0f
```

<a id="sym-1372100"></a>

## FLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 87 · function

```
void FLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & OutLightParameters,uint32 Flags=0) const
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1372101"></a>

## FLightSceneProxy::GetDirectionalLightDistanceFadeParameters

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 89 · function

```
FVector2D FLightSceneProxy::GetDirectionalLightDistanceFadeParameters(ERHIFeatureLevel::Type InFeatureLevel,bool bPrecomputedLightingIsValid,int32 MaxNearCascades) const
```

Возвращает результат FVector2D с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FVector2D(0, 0)
```

<a id="sym-1372102"></a>

## FLightSceneProxy::GetDirectionalLightForwardShadingPriority

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 94 · function

```
int32 FLightSceneProxy::GetDirectionalLightForwardShadingPriority() const
```

AST · строки 94–97

```
96 Возвращает 0
```

<a id="sym-1372103"></a>

## FLightSceneProxy::GetLightShaftOcclusionParameters

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 99 · function

```
bool FLightSceneProxy::GetLightShaftOcclusionParameters(float & OutOcclusionMaskDarkness,float & OutOcclusionDepthRange) const
```

AST · строки 99–104

```
101 Записывает в OutOcclusionMaskDarkness значение 0
102 Записывает в OutOcclusionDepthRange значение 1
103 Возвращает false
```

<a id="sym-1372104"></a>

## FLightSceneProxy::GetLightPositionForLightShafts

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 106 · function

```
FVector FLightSceneProxy::GetLightPositionForLightShafts(FVector ViewOrigin) const
```

Возвращает результат GetPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GetPosition()
```

<a id="sym-1372105"></a>

## FLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 115 · function

```
bool FLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1372106"></a>

## FLightSceneProxy::ShouldCreatePerObjectShadowsForDynamicObjects

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 121 · prototype

```
bool FLightSceneProxy::ShouldCreatePerObjectShadowsForDynamicObjects() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332315)

Комментарий исходника

```
Whether this light should create per object shadows for dynamic objects.
```

<a id="sym-1372107"></a>

## FLightSceneProxy::UseCSMForDynamicObjects

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 124 · prototype

```
bool FLightSceneProxy::UseCSMForDynamicObjects() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332316)

Комментарий исходника

```
Whether this light should create CSM for dynamic objects only (forward renderer)
```

<a id="sym-1372108"></a>

## FLightSceneProxy::GetVSMTexelDitherScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 126 · function

```
float FLightSceneProxy::GetVSMTexelDitherScale() const
```

AST · строки 126–129

```
128 Возвращает VSMTexelDitherScale
```

<a id="sym-1372109"></a>

## FLightSceneProxy::GetVSMResolutionLodBias

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 131 · function

```
float FLightSceneProxy::GetVSMResolutionLodBias() const
```

AST · строки 131–134

```
133 Возвращает VSMResolutionLodBias
```

<a id="sym-1372110"></a>

## FLightSceneProxy::GetNumViewDependentWholeSceneShadows

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 137 · function

```
uint32 FLightSceneProxy::GetNumViewDependentWholeSceneShadows(const FSceneView & View,bool bPrecomputedLightingIsValid) const
```

AST · строки 137–137

```
137 Возвращает 0
```

<a id="sym-1372111"></a>

## FLightSceneProxy::GetViewDependentWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 144 · function

```
bool FLightSceneProxy::GetViewDependentWholeSceneProjectedShadowInitializer(const FSceneView & View,int32 InCascadeIndex,bool bPrecomputedLightingIsValid,FWholeSceneProjectedShadowInitializer & OutInitializer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–151

```
150 Возвращает false
```

<a id="sym-1372112"></a>

## FLightSceneProxy::GetPerObjectProjectedShadowInitializer

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 159 · function

```
bool FLightSceneProxy::GetPerObjectProjectedShadowInitializer(const FBoxSphereBounds & SubjectBounds,FPerObjectProjectedShadowInitializer & OutInitializer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-1372113"></a>

## FLightSceneProxy::GetShadowSplitBounds

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 166 · function

```
FSphere FLightSceneProxy::GetShadowSplitBounds(const FSceneView & View,int32 InCascadeIndex,bool bPrecomputedLightingIsValid,FShadowCascadeSettings * OutCascadeSettings) const
```

Возвращает результат FSphere с аргументами FVector::ZeroVector, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает FSphere(FVector::ZeroVector, 0)
```

<a id="sym-1372114"></a>

## FLightSceneProxy::GetShadowSplitBoundsDepthRange

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 167 · function

```
FSphere FLightSceneProxy::GetShadowSplitBoundsDepthRange(const FSceneView & View,FVector ViewOrigin,float SplitNear,float SplitFar,FShadowCascadeSettings * OutCascadeSettings) const
```

Возвращает результат FSphere с аргументами FVector::ZeroVector, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает FSphere(FVector::ZeroVector, 0)
```

<a id="sym-1372115"></a>

## FLightSceneProxy::GetMaxShadowReceiverDistance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 170 · function

```
float FLightSceneProxy::GetMaxShadowReceiverDistance(const FSceneView & View,bool bPrecomputedLightingIsValid) const
```

AST · строки 170–170

```
170 Возвращает 0.0f
```

<a id="sym-1372116"></a>

## FLightSceneProxy::GetScissorRect

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 172 · prototype

```
bool FLightSceneProxy::GetScissorRect(FIntRect & ScissorRect,const FSceneView & View,const FIntRect & ViewRect) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332317)

<a id="sym-1372117"></a>

## FLightSceneProxy::SetScissorRect

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 176 · function

```
bool FLightSceneProxy::SetScissorRect(FRHICommandList & RHICmdList,const FSceneView & View,const FIntRect & ViewRect,FIntRect * OutScissorRect=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–179

```
178 Возвращает false
```

<a id="sym-1372118"></a>

## FLightSceneProxy::ShouldCreateRayTracedCascade

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 181 · function

```
bool FLightSceneProxy::ShouldCreateRayTracedCascade(ERHIFeatureLevel::Type Type,bool bPrecomputedLightingIsValid,int32 MaxNearCascades) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-1372119"></a>

## FLightSceneProxy::GetUserShadowBias

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 184 · function

```
float FLightSceneProxy::GetUserShadowBias() const
```

AST · строки 184–184

```
184 Возвращает ShadowBias
```

<a id="sym-1372120"></a>

## FLightSceneProxy::GetUserShadowSlopeBias

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 185 · function

```
float FLightSceneProxy::GetUserShadowSlopeBias() const
```

AST · строки 185–185

```
185 Возвращает ShadowSlopeBias
```

<a id="sym-1372121"></a>

## FLightSceneProxy::GetLightComponent

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 193 · function

```
const ULightComponent * FLightSceneProxy::GetLightComponent() const
```

AST · строки 193–193

```
193 Возвращает LightComponent
```

<a id="sym-1372122"></a>

## FLightSceneProxy::GetLightComponentId

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 194 · function

```
const FLightComponentId & FLightSceneProxy::GetLightComponentId() const
```

Границы Ctags · строки 194–194

```
194 Возвращает LightComponentId
```

<a id="sym-1372123"></a>

## FLightSceneProxy::GetSceneInterface

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 195 · function

```
FSceneInterface * FLightSceneProxy::GetSceneInterface() const
```

AST · строки 195–195

```
195 Возвращает SceneInterface
```

<a id="sym-1372124"></a>

## FLightSceneProxy::GetLightSceneInfo

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 196 · function

```
FLightSceneInfo * FLightSceneProxy::GetLightSceneInfo() const
```

AST · строки 196–196

```
196 Возвращает LightSceneInfo
```

<a id="sym-1372125"></a>

## FLightSceneProxy::GetWorldToLight

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 197 · function

```
const FMatrix & FLightSceneProxy::GetWorldToLight() const
```

Границы Ctags · строки 197–197

```
197 Возвращает WorldToLight
```

<a id="sym-1372126"></a>

## FLightSceneProxy::GetLightToWorld

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 198 · function

```
const FMatrix & FLightSceneProxy::GetLightToWorld() const
```

Границы Ctags · строки 198–198

```
198 Возвращает LightToWorld
```

<a id="sym-1372127"></a>

## FLightSceneProxy::GetDirection

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 199 · function

```
FVector FLightSceneProxy::GetDirection() const
```

Возвращает результат FVector с аргументами WorldToLight.M[0][0], WorldToLight.M[1][0], WorldToLight.M[2][0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FVector(WorldToLight.M[0][0], WorldToLight.M[1][0], WorldToLight.M[2][0])
```

<a id="sym-1372128"></a>

## FLightSceneProxy::GetOrigin

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 200 · function

```
FVector FLightSceneProxy::GetOrigin() const
```

Возвращает результат LightToWorld.GetOrigin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает LightToWorld.GetOrigin()
```

<a id="sym-1372129"></a>

## FLightSceneProxy::GetPosition

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 201 · function

```
FVector4 FLightSceneProxy::GetPosition() const
```

AST · строки 201–201

```
201 Возвращает Position
```

<a id="sym-1372130"></a>

## FLightSceneProxy::GetColor

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 202 · function

```
const FLinearColor & FLightSceneProxy::GetColor() const
```

Границы Ctags · строки 202–202

```
202 Возвращает Color
```

<a id="sym-1372131"></a>

## FLightSceneProxy::GetIndirectLightingScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 203 · function

```
float FLightSceneProxy::GetIndirectLightingScale() const
```

AST · строки 203–203

```
203 Возвращает IndirectLightingScale
```

<a id="sym-1372132"></a>

## FLightSceneProxy::GetVolumetricScatteringIntensity

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 204 · function

```
float FLightSceneProxy::GetVolumetricScatteringIntensity() const
```

AST · строки 204–204

```
204 Возвращает VolumetricScatteringIntensity
```

<a id="sym-1372133"></a>

## FLightSceneProxy::GetRayEndBias

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 205 · function

```
float FLightSceneProxy::GetRayEndBias() const
```

AST · строки 205–205

```
205 Возвращает RayEndBias
```

<a id="sym-1372134"></a>

## FLightSceneProxy::GetShadowResolutionScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 206 · function

```
float FLightSceneProxy::GetShadowResolutionScale() const
```

AST · строки 206–206

```
206 Возвращает ShadowResolutionScale
```

<a id="sym-1372135"></a>

## FLightSceneProxy::GetLightGuid

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 207 · function

```
FGuid FLightSceneProxy::GetLightGuid() const
```

AST · строки 207–207

```
207 Возвращает LightGuid
```

<a id="sym-1372136"></a>

## FLightSceneProxy::GetShadowSharpen

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 208 · function

```
float FLightSceneProxy::GetShadowSharpen() const
```

AST · строки 208–208

```
208 Возвращает ShadowSharpen
```

<a id="sym-1372137"></a>

## FLightSceneProxy::GetContactShadowLength

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 209 · function

```
float FLightSceneProxy::GetContactShadowLength() const
```

AST · строки 209–209

```
209 Возвращает ContactShadowLength
```

<a id="sym-1372138"></a>

## FLightSceneProxy::IsContactShadowLengthInWS

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 210 · function

```
bool FLightSceneProxy::IsContactShadowLengthInWS() const
```

AST · строки 210–210

```
210 Возвращает bContactShadowLengthInWS
```

<a id="sym-1372139"></a>

## FLightSceneProxy::GetContactShadowCastingIntensity

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 211 · function

```
float FLightSceneProxy::GetContactShadowCastingIntensity() const
```

AST · строки 211–211

```
211 Возвращает ContactShadowCastingIntensity
```

<a id="sym-1372140"></a>

## FLightSceneProxy::GetContactShadowNonCastingIntensity

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 212 · function

```
float FLightSceneProxy::GetContactShadowNonCastingIntensity() const
```

AST · строки 212–212

```
212 Возвращает ContactShadowNonCastingIntensity
```

<a id="sym-1372141"></a>

## FLightSceneProxy::GetSpecularScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 213 · function

```
float FLightSceneProxy::GetSpecularScale() const
```

AST · строки 213–213

```
213 Возвращает SpecularScale
```

<a id="sym-1372142"></a>

## FLightSceneProxy::GetDiffuseScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 214 · function

```
float FLightSceneProxy::GetDiffuseScale() const
```

AST · строки 214–214

```
214 Возвращает DiffuseScale
```

<a id="sym-1372143"></a>

## FLightSceneProxy::GetLightFunctionScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 215 · function

```
FVector FLightSceneProxy::GetLightFunctionScale() const
```

AST · строки 215–215

```
215 Возвращает LightFunctionScale
```

<a id="sym-1372144"></a>

## FLightSceneProxy::GetLightFunctionFadeDistance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 216 · function

```
float FLightSceneProxy::GetLightFunctionFadeDistance() const
```

AST · строки 216–216

```
216 Возвращает LightFunctionFadeDistance
```

<a id="sym-1372145"></a>

## FLightSceneProxy::GetLightFunctionDisabledBrightness

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 217 · function

```
float FLightSceneProxy::GetLightFunctionDisabledBrightness() const
```

AST · строки 217–217

```
217 Возвращает LightFunctionDisabledBrightness
```

<a id="sym-1372146"></a>

## FLightSceneProxy::GetIESTexture

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 218 · function

```
UTextureLightProfile * FLightSceneProxy::GetIESTexture() const
```

AST · строки 218–218

```
218 Возвращает IESTexture
```

<a id="sym-1372147"></a>

## FLightSceneProxy::GetIESTextureResource

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 219 · prototype

```
FTexture * FLightSceneProxy::GetIESTextureResource() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332322)

<a id="sym-1372148"></a>

## FLightSceneProxy::GetLightFunctionMaterial

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 220 · function

```
const FMaterialRenderProxy * FLightSceneProxy::GetLightFunctionMaterial() const
```

AST · строки 220–220

```
220 Возвращает LightFunctionMaterial
```

<a id="sym-1372149"></a>

## FLightSceneProxy::IsMovable

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 221 · function

```
bool FLightSceneProxy::IsMovable() const
```

AST · строки 221–221

```
221 Возвращает bMovable
```

<a id="sym-1372150"></a>

## FLightSceneProxy::HasStaticLighting

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 222 · function

```
bool FLightSceneProxy::HasStaticLighting() const
```

AST · строки 222–222

```
222 Возвращает bStaticLighting
```

<a id="sym-1372151"></a>

## FLightSceneProxy::HasStaticShadowing

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 223 · function

```
bool FLightSceneProxy::HasStaticShadowing() const
```

AST · строки 223–223

```
223 Возвращает bStaticShadowing
```

<a id="sym-1372152"></a>

## FLightSceneProxy::CastsDynamicShadow

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 224 · function

```
bool FLightSceneProxy::CastsDynamicShadow() const
```

AST · строки 224–224

```
224 Возвращает bCastDynamicShadow
```

<a id="sym-1372153"></a>

## FLightSceneProxy::CastsStaticShadow

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 225 · function

```
bool FLightSceneProxy::CastsStaticShadow() const
```

AST · строки 225–225

```
225 Возвращает bCastStaticShadow
```

<a id="sym-1372154"></a>

## FLightSceneProxy::AllowMegaLights

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 226 · function

```
bool FLightSceneProxy::AllowMegaLights() const
```

AST · строки 226–226

```
226 Возвращает bAllowMegaLights
```

<a id="sym-1372155"></a>

## FLightSceneProxy::GetMegaLightsShadowMethod

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 227 · function

```
TEnumAsByte<EMegaLightsShadowMethod::Type> FLightSceneProxy::GetMegaLightsShadowMethod() const
```

AST · строки 227–227

```
227 Возвращает MegaLightsShadowMethod
```

<a id="sym-1372156"></a>

## FLightSceneProxy::CastsTranslucentShadows

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 228 · function

```
bool FLightSceneProxy::CastsTranslucentShadows() const
```

AST · строки 228–228

```
228 Возвращает bCastTranslucentShadows
```

<a id="sym-1372157"></a>

## FLightSceneProxy::CastsVolumetricShadow

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 229 · function

```
bool FLightSceneProxy::CastsVolumetricShadow() const
```

AST · строки 229–229

```
229 Возвращает bCastVolumetricShadow
```

<a id="sym-1372158"></a>

## FLightSceneProxy::CastsHairStrandsDeepShadow

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 230 · function

```
bool FLightSceneProxy::CastsHairStrandsDeepShadow() const
```

AST · строки 230–230

```
230 Возвращает bCastHairStrandsDeepShadow
```

<a id="sym-1372159"></a>

## FLightSceneProxy::CastsRaytracedShadow

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 231 · function

```
TEnumAsByte<ECastRayTracedShadow::Type> FLightSceneProxy::CastsRaytracedShadow() const
```

AST · строки 231–231

```
231 Возвращает CastRaytracedShadow
```

<a id="sym-1372160"></a>

## FLightSceneProxy::AffectReflection

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 232 · function

```
bool FLightSceneProxy::AffectReflection() const
```

AST · строки 232–232

```
232 Возвращает bAffectReflection
```

<a id="sym-1372161"></a>

## FLightSceneProxy::AffectGlobalIllumination

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 233 · function

```
bool FLightSceneProxy::AffectGlobalIllumination() const
```

AST · строки 233–233

```
233 Возвращает bAffectGlobalIllumination
```

<a id="sym-1372162"></a>

## FLightSceneProxy::CastsShadowsFromCinematicObjectsOnly

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 234 · function

```
bool FLightSceneProxy::CastsShadowsFromCinematicObjectsOnly() const
```

AST · строки 234–234

```
234 Возвращает bCastShadowsFromCinematicObjectsOnly
```

<a id="sym-1372163"></a>

## FLightSceneProxy::CastsModulatedShadows

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 235 · function

```
bool FLightSceneProxy::CastsModulatedShadows() const
```

AST · строки 235–235

```
235 Возвращает bCastModulatedShadows
```

<a id="sym-1372164"></a>

## FLightSceneProxy::GetModulatedShadowColor

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 236 · function

```
const FLinearColor & FLightSceneProxy::GetModulatedShadowColor() const
```

Границы Ctags · строки 236–236

```
236 Возвращает ModulatedShadowColor
```

<a id="sym-1372165"></a>

## FLightSceneProxy::GetShadowAmount

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 237 · function

```
const float FLightSceneProxy::GetShadowAmount() const
```

AST · строки 237–237

```
237 Возвращает ShadowAmount
```

<a id="sym-1372166"></a>

## FLightSceneProxy::AffectsTranslucentLighting

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 238 · function

```
bool FLightSceneProxy::AffectsTranslucentLighting() const
```

AST · строки 238–238

```
238 Возвращает bAffectTranslucentLighting
```

<a id="sym-1372167"></a>

## FLightSceneProxy::Transmission

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 239 · function

```
bool FLightSceneProxy::Transmission() const
```

AST · строки 239–239

```
239 Возвращает bTransmission
```

<a id="sym-1372168"></a>

## FLightSceneProxy::UseRayTracedDistanceFieldShadows

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 240 · function

```
bool FLightSceneProxy::UseRayTracedDistanceFieldShadows() const
```

AST · строки 240–240

```
240 Возвращает bUseRayTracedDistanceFieldShadows
```

<a id="sym-1372169"></a>

## FLightSceneProxy::UseVirtualShadowMaps

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 241 · function

```
bool FLightSceneProxy::UseVirtualShadowMaps() const
```

AST · строки 241–241

```
241 Возвращает bUseVirtualShadowMaps
```

<a id="sym-1372170"></a>

## FLightSceneProxy::GetRayStartOffsetDepthScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 242 · function

```
float FLightSceneProxy::GetRayStartOffsetDepthScale() const
```

AST · строки 242–242

```
242 Возвращает RayStartOffsetDepthScale
```

<a id="sym-1372171"></a>

## FLightSceneProxy::GetLightType

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 243 · function

```
uint8 FLightSceneProxy::GetLightType() const
```

AST · строки 243–243

```
243 Возвращает LightType
```

<a id="sym-1372172"></a>

## FLightSceneProxy::GetLightingChannelMask

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 244 · function

```
uint8 FLightSceneProxy::GetLightingChannelMask() const
```

AST · строки 244–244

```
244 Возвращает LightingChannelMask
```

<a id="sym-1372173"></a>

## FLightSceneProxy::GetViewLightingChannelMask

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 245 · function

```
uint8 FLightSceneProxy::GetViewLightingChannelMask() const
```

AST · строки 245–245

```
245 Возвращает ViewLightingChannelMask
```

<a id="sym-1372174"></a>

## FLightSceneProxy::GetComponentFName

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 246 · function

```
FName FLightSceneProxy::GetComponentFName() const
```

AST · строки 246–246

```
246 Возвращает ComponentName
```

<a id="sym-1372175"></a>

## FLightSceneProxy::IsSelected

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 248 · function

```
bool FLightSceneProxy::IsSelected() const
```

AST · строки 248–248

```
248 Возвращает bSelected
```

<a id="sym-1372176"></a>

## FLightSceneProxy::SetSelected

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 249 · function

```
void FLightSceneProxy::SetSelected(bool bNewSelected)
```

Выполняет присваивание bSelected из bNewSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в bSelected значение bNewSelected
```

<a id="sym-1372177"></a>

## FLightSceneProxy::IsPrecomputedLightingValid

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 252 · function

```
bool FLightSceneProxy::IsPrecomputedLightingValid() const
```

AST · строки 252–252

```
252 Возвращает bIsPrecomputedLightingValid
```

<a id="sym-1372178"></a>

## FLightSceneProxy::IsLightShaftBloomEnabled

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 253 · function

```
bool FLightSceneProxy::IsLightShaftBloomEnabled() const
```

AST · строки 253–253

```
253 Возвращает bEnableLightShaftBloom
```

<a id="sym-1372179"></a>

## FLightSceneProxy::GetBloomScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 254 · function

```
float FLightSceneProxy::GetBloomScale() const
```

AST · строки 254–254

```
254 Возвращает BloomScale
```

<a id="sym-1372180"></a>

## FLightSceneProxy::GetBloomThreshold

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 255 · function

```
float FLightSceneProxy::GetBloomThreshold() const
```

AST · строки 255–255

```
255 Возвращает BloomThreshold
```

<a id="sym-1372181"></a>

## FLightSceneProxy::GetBloomMaxBrightness

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 256 · function

```
float FLightSceneProxy::GetBloomMaxBrightness() const
```

AST · строки 256–256

```
256 Возвращает BloomMaxBrightness
```

<a id="sym-1372182"></a>

## FLightSceneProxy::GetBloomTint

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 257 · function

```
const FColor & FLightSceneProxy::GetBloomTint() const
```

Границы Ctags · строки 257–257

```
257 Возвращает BloomTint
```

<a id="sym-1372183"></a>

## FLightSceneProxy::GetOwnerNameOrLabel

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 264 · function

```
const FString & FLightSceneProxy::GetOwnerNameOrLabel() const
```

Границы Ctags · строки 264–264

```
264 Возвращает OwnerNameOrLabel
```

<a id="sym-1372184"></a>

## FLightSceneProxy::GetOwnerNameOrLabel

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 266 · function

```
FString FLightSceneProxy::GetOwnerNameOrLabel() const
```

Возвращает результат ComponentName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает ComponentName.ToString()
```

<a id="sym-1372185"></a>

## FLightSceneProxy::GetLevelName

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 269 · function

```
FName FLightSceneProxy::GetLevelName() const
```

AST · строки 269–269

```
269 Возвращает LevelName
```

<a id="sym-1372186"></a>

## FLightSceneProxy::GetStatId

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 270 · function

```
TStatId FLightSceneProxy::GetStatId() const
```

AST · строки 270–273

```
272 Возвращает StatId
```

<a id="sym-1372187"></a>

## FLightSceneProxy::GetShadowMapChannel

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 274 · function

```
int32 FLightSceneProxy::GetShadowMapChannel() const
```

AST · строки 274–274

```
274 Возвращает ShadowMapChannel
```

<a id="sym-1372188"></a>

## FLightSceneProxy::GetPreviewShadowMapChannel

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 275 · function

```
int32 FLightSceneProxy::GetPreviewShadowMapChannel() const
```

AST · строки 275–275

```
275 Возвращает PreviewShadowMapChannel
```

<a id="sym-1372189"></a>

## FLightSceneProxy::GetStaticShadowDepthMap

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 277 · function

```
const class FStaticShadowDepthMap * FLightSceneProxy::GetStaticShadowDepthMap() const
```

AST · строки 277–277

```
277 Возвращает StaticShadowDepthMap
```

<a id="sym-1372190"></a>

## FLightSceneProxy::GetForceCachedShadowsForMovablePrimitives

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 279 · function

```
bool FLightSceneProxy::GetForceCachedShadowsForMovablePrimitives() const
```

AST · строки 279–279

```
279 Возвращает bForceCachedShadowsForMovablePrimitives
```

<a id="sym-1372191"></a>

## FLightSceneProxy::GetSamplesPerPixel

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 281 · function

```
uint32 FLightSceneProxy::GetSamplesPerPixel() const
```

AST · строки 281–281

```
281 Возвращает SamplesPerPixel
```

<a id="sym-1372192"></a>

## FLightSceneProxy::GetDeepShadowLayerDistribution

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 282 · function

```
float FLightSceneProxy::GetDeepShadowLayerDistribution() const
```

AST · строки 282–282

```
282 Возвращает DeepShadowLayerDistribution
```

<a id="sym-1372193"></a>

## FLightSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 288 · prototype

```
void FLightSceneProxy::ApplyWorldOffset(FVector InOffset)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332320)

Комментарий исходника

```
Shifts light position and all relevant data by an arbitrary delta.
Called on world origin changes
@param InOffset - The delta to shift by
```

<a id="sym-1372194"></a>

## FLightSceneProxy::GetMaxDrawDistance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 290 · function

```
float FLightSceneProxy::GetMaxDrawDistance() const
```

AST · строки 290–290

```
290 Возвращает 0.0f
```

<a id="sym-1372195"></a>

## FLightSceneProxy::GetFadeRange

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 291 · function

```
float FLightSceneProxy::GetFadeRange() const
```

AST · строки 291–291

```
291 Возвращает 0.0f
```

<a id="sym-1372196"></a>

## FLightSceneProxy::IsUsedAsAtmosphereSunLight

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 295 · function

```
bool FLightSceneProxy::IsUsedAsAtmosphereSunLight() const
```

AST · строки 295–295

```
295 Возвращает bUsedAsAtmosphereSunLight
```

<a id="sym-1372197"></a>

## FLightSceneProxy::GetAtmosphereSunLightIndex

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 296 · function

```
uint8 FLightSceneProxy::GetAtmosphereSunLightIndex() const
```

AST · строки 296–296

```
296 Возвращает AtmosphereSunLightIndex
```

<a id="sym-1372198"></a>

## FLightSceneProxy::GetAtmosphereSunDiskColorScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 297 · function

```
FLinearColor FLightSceneProxy::GetAtmosphereSunDiskColorScale() const
```

AST · строки 297–297

```
297 Возвращает AtmosphereSunDiskColorScale
```

<a id="sym-1372199"></a>

## FLightSceneProxy::SetAtmosphereRelatedProperties

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 298 · function

```
void FLightSceneProxy::SetAtmosphereRelatedProperties(FLinearColor TransmittanceTowardSunIn,FLinearColor SunDiscOuterSpaceLuminanceIn)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1372200"></a>

## FLightSceneProxy::GetOuterSpaceLuminance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 299 · function

```
FLinearColor FLightSceneProxy::GetOuterSpaceLuminance() const
```

AST · строки 299–299

```
299 Возвращает FLinearColor::White
```

<a id="sym-1372201"></a>

## FLightSceneProxy::GetOuterSpaceIlluminance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 300 · function

```
FLinearColor FLightSceneProxy::GetOuterSpaceIlluminance() const
```

Возвращает результат GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает GetColor()
```

<a id="sym-1372202"></a>

## FLightSceneProxy::GetAtmosphereTransmittanceTowardSun

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 301 · function

```
FLinearColor FLightSceneProxy::GetAtmosphereTransmittanceTowardSun() const
```

AST · строки 301–301

```
301 Возвращает FLinearColor::White
```

<a id="sym-1372203"></a>

## FLightSceneProxy::GetSunIlluminanceOnGroundPostTransmittance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 302 · function

```
FLinearColor FLightSceneProxy::GetSunIlluminanceOnGroundPostTransmittance() const
```

Возвращает результат GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает GetColor()
```

<a id="sym-1372204"></a>

## FLightSceneProxy::GetSunIlluminanceAccountingForSkyAtmospherePerPixelTransmittance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 303 · function

```
FLinearColor FLightSceneProxy::GetSunIlluminanceAccountingForSkyAtmospherePerPixelTransmittance() const
```

Возвращает результат GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает GetColor()
```

<a id="sym-1372205"></a>

## FLightSceneProxy::GetPerPixelTransmittanceEnabled

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 304 · function

```
bool FLightSceneProxy::GetPerPixelTransmittanceEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 304–304

```
304 Возвращает false
```

<a id="sym-1372206"></a>

## FLightSceneProxy::GetSunOnEarthHalfApexAngleRadian

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 305 · function

```
float FLightSceneProxy::GetSunOnEarthHalfApexAngleRadian()
```

AST · строки 305–309

```
307 Объявляет — const float SunOnEarthApexAngleDegree = 0.545f;
308 Возвращает 0.5f * SunOnEarthApexAngleDegree * UE_PI / 180.0f
```

<a id="sym-1372207"></a>

## FLightSceneProxy::GetSunLightHalfApexAngleRadian

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 313 · function

```
float FLightSceneProxy::GetSunLightHalfApexAngleRadian() const
```

Возвращает результат GetSunOnEarthHalfApexAngleRadian без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает GetSunOnEarthHalfApexAngleRadian()
```

<a id="sym-1372208"></a>

## FLightSceneProxy::GetCastShadowsOnClouds

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 315 · function

```
bool FLightSceneProxy::GetCastShadowsOnClouds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–315

```
315 Возвращает false
```

<a id="sym-1372209"></a>

## FLightSceneProxy::GetCastShadowsOnAtmosphere

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 316 · function

```
bool FLightSceneProxy::GetCastShadowsOnAtmosphere() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 316–316

```
316 Возвращает false
```

<a id="sym-1372210"></a>

## FLightSceneProxy::GetCastCloudShadows

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 317 · function

```
bool FLightSceneProxy::GetCastCloudShadows() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–317

```
317 Возвращает false
```

<a id="sym-1372211"></a>

## FLightSceneProxy::GetCloudShadowExtent

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 318 · function

```
float FLightSceneProxy::GetCloudShadowExtent() const
```

AST · строки 318–318

```
318 Возвращает 1.0f
```

<a id="sym-1372212"></a>

## FLightSceneProxy::GetCloudShadowMapResolutionScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 319 · function

```
float FLightSceneProxy::GetCloudShadowMapResolutionScale() const
```

AST · строки 319–319

```
319 Возвращает 1.0f
```

<a id="sym-1372213"></a>

## FLightSceneProxy::GetCloudShadowRaySampleCountScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 320 · function

```
float FLightSceneProxy::GetCloudShadowRaySampleCountScale() const
```

AST · строки 320–320

```
320 Возвращает 1.0f
```

<a id="sym-1372214"></a>

## FLightSceneProxy::GetCloudShadowStrength

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 321 · function

```
float FLightSceneProxy::GetCloudShadowStrength() const
```

AST · строки 321–321

```
321 Возвращает 1.0f
```

<a id="sym-1372215"></a>

## FLightSceneProxy::GetCloudShadowOnAtmosphereStrength

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 322 · function

```
float FLightSceneProxy::GetCloudShadowOnAtmosphereStrength() const
```

AST · строки 322–322

```
322 Возвращает 1.0f
```

<a id="sym-1372216"></a>

## FLightSceneProxy::GetCloudShadowOnSurfaceStrength

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 323 · function

```
float FLightSceneProxy::GetCloudShadowOnSurfaceStrength() const
```

AST · строки 323–323

```
323 Возвращает 1.0f
```

<a id="sym-1372217"></a>

## FLightSceneProxy::GetCloudShadowDepthBias

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 324 · function

```
float FLightSceneProxy::GetCloudShadowDepthBias() const
```

AST · строки 324–324

```
324 Возвращает 0.0f
```

<a id="sym-1372218"></a>

## FLightSceneProxy::GetCloudScatteredLuminanceScale

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 325 · function

```
FLinearColor FLightSceneProxy::GetCloudScatteredLuminanceScale() const
```

AST · строки 325–325

```
325 Возвращает FLinearColor::White
```

<a id="sym-1372219"></a>

## FLightSceneProxy::GetUsePerPixelAtmosphereTransmittance

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 326 · function

```
bool FLightSceneProxy::GetUsePerPixelAtmosphereTransmittance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 326–326

```
326 Возвращает false
```

<a id="sym-1372220"></a>

## FLightSceneProxy::SetLightFunctionAtlasIndices

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 328 · function

```
void FLightSceneProxy::SetLightFunctionAtlasIndices(uint8 LightIndex)
```

Выполняет присваивание LightFunctionAtlasLightIndex из LightIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–328

```
328 Записывает в LightFunctionAtlasLightIndex значение LightIndex
```

<a id="sym-1372221"></a>

## FLightSceneProxy::HasValidLightFunctionAtlasSlot

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 329 · function

```
bool FLightSceneProxy::HasValidLightFunctionAtlasSlot() const
```

Результат определяет оператор != для левого операнда LightFunctionAtlasLightIndex и правого операнда 0.

AST · строки 329–329

```
329 Возвращает LightFunctionAtlasLightIndex != 0
```

<a id="sym-1372222"></a>

## FLightSceneProxy::GetLightFunctionAtlasLightIndex

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 330 · function

```
uint8 FLightSceneProxy::GetLightFunctionAtlasLightIndex() const
```

AST · строки 330–330

```
330 Возвращает LightFunctionAtlasLightIndex
```

<a id="sym-1372223"></a>

## FLightSceneProxy::SetTransform

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 577 · prototype

```
void FLightSceneProxy::SetTransform(const FMatrix & InLightToWorld,const FVector4 & InPosition)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332318)

Комментарий исходника

```
Updates the light proxy's cached transforms.
@param InLightToWorld - The new light-to-world transform.
@param InPosition - The new position of the light.
```

<a id="sym-1372224"></a>

## FLightSceneProxy::SetColor

Source/Runtime/Engine/Public/LightSceneProxy.h, строка 580 · prototype

```
void FLightSceneProxy::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332319)

Комментарий исходника

```
Updates the light's color.
```

<a id="sym-1372225"></a>

## FLightSceneProxyDesc::FLightSceneProxyDesc

Source/Runtime/Engine/Public/LightSceneProxyDesc.h, строка 18 · prototype

```
FLightSceneProxyDesc::FLightSceneProxyDesc()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372226"></a>

## FLightSceneProxyDesc::~FLightSceneProxyDesc

Source/Runtime/Engine/Public/LightSceneProxyDesc.h, строка 19 · prototype

```
FLightSceneProxyDesc::~FLightSceneProxyDesc()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372227"></a>

## FLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Public/LightSceneProxyDesc.h, строка 20 · prototype

```
void FLightSceneProxyDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332327)

<a id="sym-1372228"></a>

## FLightSceneProxyDesc::GetStaticShadowDepthMap

Source/Runtime/Engine/Public/LightSceneProxyDesc.h, строка 21 · prototype

```
const FStaticShadowDepthMap * FLightSceneProxyDesc::GetStaticShadowDepthMap() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332328)

<a id="sym-1372229"></a>

## FLightSceneProxyDesc::GetStatID

Source/Runtime/Engine/Public/LightSceneProxyDesc.h, строка 22 · prototype

```
TStatId FLightSceneProxyDesc::GetStatID() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332329)

<a id="sym-1372230"></a>

## FLightingBuildOptions::FLightingBuildOptions

Source/Runtime/Engine/Public/LightingBuildOptions.h, строка 16 · function

```
FLightingBuildOptions::FLightingBuildOptions()
```

AST · строки 16–28

```
17 Инициализирует — : bUseErrorColoring(false) , bDumpBinaryResults(false) , bOnlyBuildSelected(false) , bOnlyBuildCurrentLevel(false) , bOnlyBuildSelectedLevels(false) , bOnlyBuildVisibility(false) , bShowLightingBuildInfo(false) , bVolumetricLightmapFinalizerPass(false) , bApplyDeferedActorMappingPass(false) , QualityLevel(Quality_Preview) , NumUnusedLocalCores(1)
28 Пустое тело функции.
```

<a id="sym-1372231"></a>

## FLightingBuildOptions::ShouldBuildLightingForLevel

Source/Runtime/Engine/Public/LightingBuildOptions.h, строка 33 · prototype

```
bool FLightingBuildOptions::ShouldBuildLightingForLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332176)

Комментарий исходника

```
@return true if the lighting should be built for the level, given the current set of lighting build options.
```

<a id="sym-1372232"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 17 · prototype

```
FPrecomputedLightingUniformParameters, SHADER_PARAMETER(FVector4f,StaticShadowMapMasks)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1372233"></a>

## GetPrecomputedLightingParameters

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 29 · prototype

```
void GetPrecomputedLightingParameters(ERHIFeatureLevel::Type FeatureLevel,FPrecomputedLightingUniformParameters & Parameters,const FLightCacheInterface * LCI)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332430)

<a id="sym-1372234"></a>

## FLightmapSceneShaderData::FLightmapSceneShaderData

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 41 · function

```
FLightmapSceneShaderData::FLightmapSceneShaderData()
```

AST · строки 41–47

```
42 Инициализирует — : Data(InPlace, NoInit)
44 Объявляет — FPrecomputedLightingUniformParameters ShaderParameters;
45 Вызывает GetDefaultPrecomputedLightingParameters(ShaderParameters)
46 Вызывает Setup(ShaderParameters)
```

<a id="sym-1372235"></a>

## FLightmapSceneShaderData::FLightmapSceneShaderData

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 49 · function

```
FLightmapSceneShaderData::FLightmapSceneShaderData(const FPrecomputedLightingUniformParameters & ShaderParameters)
```

AST · строки 49–53

```
50 Инициализирует — : Data(InPlace, NoInit)
52 Вызывает Setup(ShaderParameters)
```

<a id="sym-1372236"></a>

## FLightmapSceneShaderData::FLightmapSceneShaderData

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 55 · prototype

```
FLightmapSceneShaderData::FLightmapSceneShaderData(const class FLightCacheInterface * LCI,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332427)

<a id="sym-1372237"></a>

## FLightmapSceneShaderData::Setup

Source/Runtime/Engine/Public/LightmapUniformShaderParameters.h, строка 57 · prototype

```
void FLightmapSceneShaderData::Setup(const FPrecomputedLightingUniformParameters & ShaderParameters)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332428)

<a id="sym-1372238"></a>

## FLocalFogVolumeSceneProxy::FLocalFogVolumeSceneProxy

Source/Runtime/Engine/Public/LocalFogVolumeSceneProxy.h, строка 16 · prototype

```
FLocalFogVolumeSceneProxy::FLocalFogVolumeSceneProxy(const ULocalFogVolumeComponent * InComponent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332437)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1372239"></a>

## FLocalFogVolumeSceneProxy::~FLocalFogVolumeSceneProxy

Source/Runtime/Engine/Public/LocalFogVolumeSceneProxy.h, строка 17 · prototype

```
FLocalFogVolumeSceneProxy::~FLocalFogVolumeSceneProxy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332438)

<a id="sym-1372240"></a>

## FLocalFogVolumeSceneProxy::UpdateComponentTransform

Source/Runtime/Engine/Public/LocalFogVolumeSceneProxy.h, строка 19 · prototype

```
void FLocalFogVolumeSceneProxy::UpdateComponentTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332439)

<a id="sym-1372241"></a>

## FLocalLightSceneProxy::FLocalLightSceneProxy

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 26 · prototype

```
FLocalLightSceneProxy::FLocalLightSceneProxy(const ULocalLightComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332440)

Комментарий исходника

```
Initialization constructors.
```

<a id="sym-1372242"></a>

## FLocalLightSceneProxy::FLocalLightSceneProxy

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 27 · prototype

```
FLocalLightSceneProxy::FLocalLightSceneProxy(const FLocalLightSceneProxyDesc & LightDesc)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332441)

<a id="sym-1372243"></a>

## FLocalLightSceneProxy::GetMaxDrawDistance

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 30 · prototype

```
float FLocalLightSceneProxy::GetMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332444)

Комментарий исходника

```
~Begin FLightSceneProxy Interface
```

<a id="sym-1372244"></a>

## FLocalLightSceneProxy::GetFadeRange

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 31 · prototype

```
float FLocalLightSceneProxy::GetFadeRange() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332445)

<a id="sym-1372245"></a>

## FLocalLightSceneProxy::GetRadius

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 32 · prototype

```
float FLocalLightSceneProxy::GetRadius() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332446)

<a id="sym-1372246"></a>

## FLocalLightSceneProxy::AffectsBounds

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 33 · prototype

```
bool FLocalLightSceneProxy::AffectsBounds(const FBoxSphereBounds & Bounds) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332447)

<a id="sym-1372247"></a>

## FLocalLightSceneProxy::GetScissorRect

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 34 · prototype

```
bool FLocalLightSceneProxy::GetScissorRect(FIntRect & ScissorRect,const FSceneView & View,const FIntRect & ViewRect) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332448)

<a id="sym-1372248"></a>

## FLocalLightSceneProxy::SetScissorRect

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 35 · prototype

```
bool FLocalLightSceneProxy::SetScissorRect(FRHICommandList & RHICmdList,const FSceneView & View,const FIntRect & ViewRect,FIntRect * OutScissorRect=nullptr) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332449)

<a id="sym-1372249"></a>

## FLocalLightSceneProxy::GetBoundingSphere

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 36 · prototype

```
FSphere FLocalLightSceneProxy::GetBoundingSphere() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332450)

<a id="sym-1372250"></a>

## FLocalLightSceneProxy::GetEffectiveScreenRadius

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 37 · prototype

```
float FLocalLightSceneProxy::GetEffectiveScreenRadius(const FViewMatrices & ShadowViewMatrices,const FIntPoint & CameraViewRectSize) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332451)

<a id="sym-1372251"></a>

## FLocalLightSceneProxy::GetPerObjectProjectedShadowInitializer

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 38 · prototype

```
bool FLocalLightSceneProxy::GetPerObjectProjectedShadowInitializer(const FBoxSphereBounds & SubjectBounds,class FPerObjectProjectedShadowInitializer & OutInitializer) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332453)

<a id="sym-1372252"></a>

## FLocalLightSceneProxy::IsLocalLight

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 39 · prototype

```
bool FLocalLightSceneProxy::IsLocalLight() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332455)

<a id="sym-1372253"></a>

## FLocalLightSceneProxy::UpdateRadius_GameThread

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 46 · prototype

```
void FLocalLightSceneProxy::UpdateRadius_GameThread(float Radius)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332442)

Комментарий исходника

```
Called on the light scene info after it has been passed to the rendering thread to update the rendering thread's cached info when
the light's radius changes.
```

<a id="sym-1372254"></a>

## FLocalLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 48 · prototype

```
FVector FLocalLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint(const FBoxSphereBounds & SubjectBounds) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332452)

<a id="sym-1372255"></a>

## FLocalLightSceneProxy::UpdateRadius

Source/Runtime/Engine/Public/LocalLightSceneProxy.h, строка 53 · prototype

```
void FLocalLightSceneProxy::UpdateRadius(float ComponentRadius)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332454)

Комментарий исходника

```
Updates the light scene info's radius from the component.
```

<a id="sym-1372256"></a>

## FLocalLightSceneProxyDesc::FLocalLightSceneProxyDesc

Source/Runtime/Engine/Public/LocalLightSceneProxyDesc.h, строка 11 · prototype

```
FLocalLightSceneProxyDesc::FLocalLightSceneProxyDesc()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372257"></a>

## FLocalLightSceneProxyDesc::~FLocalLightSceneProxyDesc

Source/Runtime/Engine/Public/LocalLightSceneProxyDesc.h, строка 12 · prototype

```
FLocalLightSceneProxyDesc::~FLocalLightSceneProxyDesc()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372258"></a>

## FLocalLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Public/LocalLightSceneProxyDesc.h, строка 13 · prototype

```
void FLocalLightSceneProxyDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332456)

<a id="sym-1372259"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/LocalNotification.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLocalNotification,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1372260"></a>

## ILocalNotificationService::ClearAllLocalNotifications

Source/Runtime/Engine/Public/LocalNotification.h, строка 19 · prototype

```
void ILocalNotificationService::ClearAllLocalNotifications()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372261"></a>

## ILocalNotificationService::ScheduleLocalNotificationAtTime

Source/Runtime/Engine/Public/LocalNotification.h, строка 30 · prototype

```
int32 ILocalNotificationService::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372262"></a>

## ILocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId

Source/Runtime/Engine/Public/LocalNotification.h, строка 43 · prototype

```
int32 ILocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372263"></a>

## ILocalNotificationService::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/Engine/Public/LocalNotification.h, строка 51 · prototype

```
int32 ILocalNotificationService::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372264"></a>

## ILocalNotificationService::GetLaunchNotification

Source/Runtime/Engine/Public/LocalNotification.h, строка 58 · prototype

```
void ILocalNotificationService::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372265"></a>

## ILocalNotificationService::CancelLocalNotification

Source/Runtime/Engine/Public/LocalNotification.h, строка 63 · prototype

```
void ILocalNotificationService::CancelLocalNotification(const FString & ActivationEvent)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372266"></a>

## ILocalNotificationService::CancelLocalNotification

Source/Runtime/Engine/Public/LocalNotification.h, строка 68 · prototype

```
void ILocalNotificationService::CancelLocalNotification(int32 NotificationId)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372267"></a>

## ILocalNotificationService::SetLaunchNotification

Source/Runtime/Engine/Public/LocalNotification.h, строка 75 · prototype

```
void ILocalNotificationService::SetLaunchNotification(FString const & ActivationEvent,int32 FireDate)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372268"></a>

## ILocalNotificationModule::GetLocalNotificationService

Source/Runtime/Engine/Public/LocalNotification.h, строка 85 · prototype

```
ILocalNotificationService * ILocalNotificationModule::GetLocalNotificationService()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372269"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 21 · prototype

```
FLocalVertexFactoryInstanceDitherParameters, SHADER_PARAMETER(FVector4f,InstancingViewZCompareZero)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1372270"></a>

## GetLocalVFUniformShaderParameters

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 43 · prototype

```
void GetLocalVFUniformShaderParameters(FLocalVertexFactoryUniformShaderParameters & UniformParameters,const class FLocalVertexFactory * VertexFactory,uint32 LODLightmapDataIndex,class FColorVertexBuffer * OverrideColorVertexBuffer,int32 BaseVertexIndex,int32 PreSkinBaseVertexIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332549)

<a id="sym-1372271"></a>

## CreateLocalVFUniformBuffer

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 52 · prototype

```
TUniformBufferRef<FLocalVertexFactoryUniformShaderParameters> CreateLocalVFUniformBuffer(const class FLocalVertexFactory * VertexFactory,uint32 LODLightmapDataIndex,class FColorVertexBuffer * OverrideColorVertexBuffer,int32 BaseVertexIndex,int32 PreSkinBaseVertexIndex,const FLocalVertexFactoryInstanceDitherParameters * OptionalInstanceDitherParameters=nullptr,EUniformBufferUsage UniformBufferUsage=UniformBuffer_MultiFrame)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332550)

<a id="sym-1372272"></a>

## AddStaticMeshTextureCoordinateElements

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 62 · prototype

```
void AddStaticMeshTextureCoordinateElements(int32 BaseTexCoordAttribute,const TArrayView<FVertexStreamComponent> & TextureCoordinates,FVertexDeclarationElementList & Elements,FVertexFactory::FVertexStreamList & InOutStreams)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332568)

<a id="sym-1372273"></a>

## DoesPlatformUseInstancedStaticMeshVertexFactory

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 70 · prototype

```
bool DoesPlatformUseInstancedStaticMeshVertexFactory(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332556)

<a id="sym-1372274"></a>

## FLocalVertexFactory::FLocalVertexFactory

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 80 · prototype

```
FLocalVertexFactory::FLocalVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,const char * InDebugName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332554)

<a id="sym-1372275"></a>

## FLocalVertexFactory::~FLocalVertexFactory

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 82 · prototype

```
FLocalVertexFactory::~FLocalVertexFactory()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332555)

<a id="sym-1372276"></a>

## FLocalVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 97 · prototype

```
bool FLocalVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332557)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1372277"></a>

## FLocalVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 98 · prototype

```
void FLocalVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332558)

<a id="sym-1372278"></a>

## FLocalVertexFactory::ValidateCompiledResult

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 99 · prototype

```
void FLocalVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332559)

<a id="sym-1372279"></a>

## FLocalVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 101 · prototype

```
void FLocalVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332560)

<a id="sym-1372280"></a>

## FLocalVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 102 · prototype

```
void FLocalVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332561)

<a id="sym-1372281"></a>

## FLocalVertexFactory::SetData

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 107 · prototype

```
void FLocalVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332563)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-1372282"></a>

## FLocalVertexFactory::SetData

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 110 · prototype

```
void FLocalVertexFactory::SetData(const FDataType & InData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332562)

<a id="sym-1372283"></a>

## FLocalVertexFactory::Copy

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 116 · prototype

```
void FLocalVertexFactory::Copy(const FLocalVertexFactory & Other)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332564)

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-1372284"></a>

## FLocalVertexFactory::InitRHI

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 119 · prototype

```
void FLocalVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332566)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1372285"></a>

## FLocalVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 120 · function

```
void FLocalVertexFactory::ReleaseRHI()
```

AST · строки 120–124

```
122 Вызывает UniformBuffer.SafeRelease()
123 Вызывает FVertexFactory::ReleaseRHI()
```

<a id="sym-1372286"></a>

## FLocalVertexFactory::SetColorOverrideStream

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 127 · function

```
void FLocalVertexFactory::SetColorOverrideStream(FRHICommandList & RHICmdList,const FVertexBuffer * ColorVertexBuffer) const
```

AST · строки 127–132

```
129 Вызывает checkf(ColorVertexBuffer->IsInitialized(), TEXT("Color Vertex buffer was not initialized! Name %s"), *ColorVertexBuffer->GetFriendlyName())
130 Вызывает checkf(IsInitialized() && EnumHasAnyFlags(EVertexStreamUsage::Overridden, Data.ColorComponent.VertexStreamUsage) && ColorStreamIndex > 0, TEXT("Per-mesh colors with bad stream setup! Name %s"), *ColorVertexBuffer->GetFriendlyName())
131 Вызывает RHICmdList.SetStreamSource(ColorStreamIndex, ColorVertexBuffer->VertexBufferRHI, 0)
```

<a id="sym-1372287"></a>

## FLocalVertexFactory::GetColorOverrideStream

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 134 · function

```
void FLocalVertexFactory::GetColorOverrideStream(const FVertexBuffer * ColorVertexBuffer,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 134–140

```
136 Вызывает checkf(ColorVertexBuffer->IsInitialized(), TEXT("Color Vertex buffer was not initialized! Name %s"), *ColorVertexBuffer->GetFriendlyName())
137 Вызывает checkf(IsInitialized() && EnumHasAnyFlags(EVertexStreamUsage::Overridden, Data.ColorComponent.VertexStreamUsage) && ColorStreamIndex > 0, TEXT("Per-mesh colors with bad stream setup! Name %s"), *ColorVertexBuffer->GetFriendlyName())
139 Вызывает VertexStreams.Add(FVertexInputStream(ColorStreamIndex, 0, ColorVertexBuffer->VertexBufferRHI))
```

<a id="sym-1372288"></a>

## FLocalVertexFactory::GetTriangleSortingPositionSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 142 · function

```
FShaderResourceViewRHIRef FLocalVertexFactory::GetTriangleSortingPositionSRV() const
```

Возвращает результат GetPositionsSRV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает GetPositionsSRV()
```

<a id="sym-1372289"></a>

## FLocalVertexFactory::GetPositionsSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 147 · function

```
FRHIShaderResourceView * FLocalVertexFactory::GetPositionsSRV() const
```

AST · строки 147–150

```
149 Возвращает Data.PositionComponentSRV
```

<a id="sym-1372290"></a>

## FLocalVertexFactory::GetPreSkinPositionSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 152 · function

```
FRHIShaderResourceView * FLocalVertexFactory::GetPreSkinPositionSRV() const
```

AST · строки 152–155

```
154 Возвращает Data.PreSkinPositionComponentSRV ? Data.PreSkinPositionComponentSRV : GNullColorVertexBuffer.VertexBufferSRV.GetReference()
```

<a id="sym-1372291"></a>

## FLocalVertexFactory::GetTangentsSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 157 · function

```
FRHIShaderResourceView * FLocalVertexFactory::GetTangentsSRV() const
```

AST · строки 157–160

```
159 Возвращает Data.TangentsSRV
```

<a id="sym-1372292"></a>

## FLocalVertexFactory::GetTextureCoordinatesSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 162 · function

```
FRHIShaderResourceView * FLocalVertexFactory::GetTextureCoordinatesSRV() const
```

AST · строки 162–165

```
164 Возвращает Data.TextureCoordinatesSRV
```

<a id="sym-1372293"></a>

## FLocalVertexFactory::GetColorComponentsSRV

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 167 · function

```
FRHIShaderResourceView * FLocalVertexFactory::GetColorComponentsSRV() const
```

AST · строки 167–170

```
169 Возвращает Data.ColorComponentsSRV
```

<a id="sym-1372294"></a>

## FLocalVertexFactory::GetColorIndexMask

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 172 · function

```
const uint32 FLocalVertexFactory::GetColorIndexMask() const
```

AST · строки 172–175

```
174 Возвращает Data.ColorIndexMask
```

<a id="sym-1372295"></a>

## FLocalVertexFactory::GetLightMapCoordinateIndex

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 177 · function

```
const int FLocalVertexFactory::GetLightMapCoordinateIndex() const
```

AST · строки 177–180

```
179 Возвращает Data.LightMapCoordinateIndex
```

<a id="sym-1372296"></a>

## FLocalVertexFactory::GetNumTexcoords

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 182 · function

```
const int FLocalVertexFactory::GetNumTexcoords() const
```

AST · строки 182–185

```
184 Возвращает Data.NumTexCoords
```

<a id="sym-1372297"></a>

## FLocalVertexFactory::GetUniformBuffer

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 187 · function

```
FRHIUniformBuffer * FLocalVertexFactory::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает UniformBuffer.GetReference()
```

<a id="sym-1372298"></a>

## FLocalVertexFactory::IsGPUSkinPassThrough

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 192 · function

```
const bool FLocalVertexFactory::IsGPUSkinPassThrough() const
```

AST · строки 192–195

```
194 Возвращает bGPUSkinPassThrough
```

<a id="sym-1372299"></a>

## FLocalVertexFactory::IsCoarseProxyMesh

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 198 · function

```
bool FLocalVertexFactory::IsCoarseProxyMesh() const
```

AST · строки 198–198

```
198 Возвращает Data.bIsCoarseProxy
```

<a id="sym-1372300"></a>

## FLocalVertexFactory::GetStaticMesh

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 200 · function

```
const class UStaticMesh * FLocalVertexFactory::GetStaticMesh() const
```

AST · строки 200–200

```
200 Возвращает Data.StaticMesh
```

<a id="sym-1372301"></a>

## FLocalVertexFactory::GetData

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 207 · function

```
const FDataType & FLocalVertexFactory::GetData() const
```

Границы Ctags · строки 207–207

```
207 Возвращает Data
```

<a id="sym-1372302"></a>

## FLocalVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 209 · prototype

```
void FLocalVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams,int32 & OutColorStreamIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332569)

<a id="sym-1372303"></a>

## FLocalVertexFactory::FDebugName::FDebugName

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 227 · function

```
FLocalVertexFactory::FDebugName::FDebugName(const char * InDebugName)
```

Границы Ctags · строки 227–231

```
231 Пустое тело функции.
```

<a id="sym-1372304"></a>

## FLocalVertexFactoryShaderParametersBase::Bind

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 246 · prototype

```
void FLocalVertexFactoryShaderParametersBase::Bind(const FShaderParameterMap & ParameterMap)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332547)

<a id="sym-1372305"></a>

## FLocalVertexFactoryShaderParametersBase::GetElementShaderBindingsBase

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 248 · prototype

```
void FLocalVertexFactoryShaderParametersBase::GetElementShaderBindingsBase(const class FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,FRHIUniformBuffer * VertexFactoryUniformBuffer,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332551)

<a id="sym-1372306"></a>

## FLocalVertexFactoryShaderParametersBase::FLocalVertexFactoryShaderParametersBase

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 261 · function

```
FLocalVertexFactoryShaderParametersBase::FLocalVertexFactoryShaderParametersBase()
```

AST · строки 261–264

```
262 Инициализирует — : bAnySpeedTreeParamIsBound(false)
263 Пустое тело функции.
```

<a id="sym-1372307"></a>

## FLocalVertexFactoryShaderParametersBase::LAYOUT_FIELD

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 267 · prototype

```
FLocalVertexFactoryShaderParametersBase::LAYOUT_FIELD(FShaderParameter,LODParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
SpeedTree LOD parameter
```

<a id="sym-1372308"></a>

## FLocalVertexFactoryShaderParametersBase::LAYOUT_FIELD

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 270 · prototype

```
FLocalVertexFactoryShaderParametersBase::LAYOUT_FIELD(bool,bAnySpeedTreeParamIsBound)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
True if LODParameter is bound, which puts us on the slow path in GetElementShaderBindings
```

<a id="sym-1372309"></a>

## FLocalVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Public/LocalVertexFactory.h, строка 278 · prototype

```
void FLocalVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332552)

<a id="sym-1372310"></a>

## ALocationVolume::BeginDestroy

Source/Runtime/Engine/Public/LocationVolume.h, строка 24 · prototype

```
void ALocationVolume::BeginDestroy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332578)

<a id="sym-1372311"></a>

## ALocationVolume::IsEditorOnly

Source/Runtime/Engine/Public/LocationVolume.h, строка 29 · function

```
bool ALocationVolume::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1372312"></a>

## ALocationVolume::PostRegisterAllComponents

Source/Runtime/Engine/Public/LocationVolume.h, строка 31 · prototype

```
void ALocationVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332576)

<a id="sym-1372313"></a>

## ALocationVolume::UnregisterAllComponents

Source/Runtime/Engine/Public/LocationVolume.h, строка 32 · prototype

```
void ALocationVolume::UnregisterAllComponents(bool bForReregister)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332577)

<a id="sym-1372314"></a>

## ALocationVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Public/LocationVolume.h, строка 33 · function

```
bool ALocationVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1372315"></a>

## ALocationVolume::GetLoaderAdapter

Source/Runtime/Engine/Public/LocationVolume.h, строка 37 · prototype

```
ILoaderAdapter * ALocationVolume::GetLoaderAdapter()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332579)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface interface
```

<a id="sym-1372316"></a>

## ALocationVolume::Load

Source/Runtime/Engine/Public/LocationVolume.h, строка 43 · prototype

```
void ALocationVolume::Load()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332580)

Комментарий исходника

```
Load this location volume
```

<a id="sym-1372317"></a>

## ALocationVolume::Unload

Source/Runtime/Engine/Public/LocationVolume.h, строка 47 · prototype

```
void ALocationVolume::Unload()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332581)

Комментарий исходника

```
Unload this location volume
```

<a id="sym-1372318"></a>

## ALocationVolume::IsLoaded

Source/Runtime/Engine/Public/LocationVolume.h, строка 51 · prototype

```
bool ALocationVolume::IsLoaded() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332582)

Комментарий исходника

```
Return if this location volume is loaded
```

<a id="sym-1372319"></a>

## ALocationVolume::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/LocationVolume.h, строка 63 · function

```
bool ALocationVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1372320"></a>

## FLumenVisualizationData::FLumenVisualizationData

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 35 · function

```
FLumenVisualizationData::FLumenVisualizationData()
```

AST · строки 35–38

```
36 Инициализирует — : bIsInitialized(false)
37 Пустое тело функции.
```

<a id="sym-1372321"></a>

## FLumenVisualizationData::Initialize

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 41 · prototype

```
void FLumenVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332583)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1372322"></a>

## FLumenVisualizationData::IsInitialized

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 44 · function

```
bool FLumenVisualizationData::IsInitialized() const
```

AST · строки 44–44

```
44 Возвращает bIsInitialized
```

<a id="sym-1372323"></a>

## FLumenVisualizationData::IsActive

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 47 · prototype

```
bool FLumenVisualizationData::IsActive() const
```

Комментарий исходника

```
Check if visualization is active.
```

<a id="sym-1372324"></a>

## FLumenVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 50 · prototype

```
FText FLumenVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332586)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1372325"></a>

## FLumenVisualizationData::GetModeID

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 52 · prototype

```
int32 FLumenVisualizationData::GetModeID(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332587)

<a id="sym-1372326"></a>

## FLumenVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 54 · prototype

```
bool FLumenVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332588)

<a id="sym-1372327"></a>

## FLumenVisualizationData::GetModeMap

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 56 · function

```
const TModeMap & FLumenVisualizationData::GetModeMap() const
```

Границы Ctags · строки 56–59

```
58 Возвращает ModeMap
```

<a id="sym-1372328"></a>

## FLumenVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 62 · function

```
const TCHAR * FLumenVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.Lumen.Visualize.ViewMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("r.Lumen.Visualize.ViewMode")
```

<a id="sym-1372329"></a>

## FLumenVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 69 · prototype

```
void FLumenVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332584)

Комментарий исходника

```
Internal helper function for creating the Lumen visualization system console commands.
```

<a id="sym-1372330"></a>

## FLumenVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 71 · prototype

```
void FLumenVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FModeType ModeType,int32 ModeID,bool DefaultComposited)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332585)

<a id="sym-1372331"></a>

## FLumenVisualizationData::SetActiveMode

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 80 · prototype

```
void FLumenVisualizationData::SetActiveMode(int32 ModeID,const FName & ModeName,bool bDefaultComposited)
```

Реализация для этой записи пока не установлена.

<a id="sym-1372332"></a>

## GetLumenVisualizationData

Source/Runtime/Engine/Public/LumenVisualizationData.h, строка 93 · prototype

```
FLumenVisualizationData & GetLumenVisualizationData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332589)

<a id="sym-1372333"></a>

## FMarkActorRenderStateDirtyTask::FMarkActorRenderStateDirtyTask

Source/Runtime/Engine/Public/MarkActorRenderStateDirtyTask.h, строка 12 · function

```
FMarkActorRenderStateDirtyTask::FMarkActorRenderStateDirtyTask(UActorComponent * InActorComponent)
```

AST · строки 12–15

```
13 Инициализирует — : ActorComponent(InActorComponent)
14 Пустое тело функции.
```

<a id="sym-1372334"></a>

## FMarkActorRenderStateDirtyTask::DoTask

Source/Runtime/Engine/Public/MarkActorRenderStateDirtyTask.h, строка 17 · function

```
void FMarkActorRenderStateDirtyTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 17–23

```
19 Если (UActorComponent* AC = ActorComponent.Get())
21   Вызывает AC->MarkRenderStateDirty()
```

<a id="sym-1372335"></a>

## FMarkActorRenderStateDirtyTask::GetSubsequentsMode

Source/Runtime/Engine/Public/MarkActorRenderStateDirtyTask.h, строка 29 · function

```
ESubsequentsMode::Type FMarkActorRenderStateDirtyTask::GetSubsequentsMode()
```

AST · строки 29–29

```
29 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1372336"></a>

## FMarkActorRenderStateDirtyTask::GetDesiredThread

Source/Runtime/Engine/Public/MarkActorRenderStateDirtyTask.h, строка 30 · function

```
ENamedThreads::Type FMarkActorRenderStateDirtyTask::GetDesiredThread()
```

AST · строки 30–30

```
30 Возвращает ENamedThreads::GameThread
```

<a id="sym-1372337"></a>

## FMarkActorRenderStateDirtyTask::GetStatId

Source/Runtime/Engine/Public/MarkActorRenderStateDirtyTask.h, строка 31 · function

```
TStatId FMarkActorRenderStateDirtyTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TStatId()
```

<a id="sym-1372338"></a>

## FMaterialFunctionInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 36 · prototype

```
FMaterialFunctionInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372339"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 46 · function

```
bool operator ==(const FMaterialFunctionInfo & Lhs,const FMaterialFunctionInfo & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Function и правого операнда Rhs.Function.

AST · строки 46–49

```
48 Возвращает Lhs.Function == Rhs.Function
```

<a id="sym-1372340"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 50 · function

```
bool operator !=(const FMaterialFunctionInfo & Lhs,const FMaterialFunctionInfo & Rhs)
```

AST · строки 50–53

```
52 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1372341"></a>

## FMaterialParameterCollectionInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 59 · prototype

```
FMaterialParameterCollectionInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372342"></a>

## FMaterialParameterCollectionInfo::operator ==

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 69 · function

```
bool FMaterialParameterCollectionInfo::operator ==(const FMaterialParameterCollectionInfo & Other) const
```

AST · строки 69–72

```
71 Возвращает StateId == Other.StateId && ParameterCollection == Other.ParameterCollection
```

<a id="sym-1372343"></a>

## FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 80 · prototype

```
GENERATED_USTRUCT_BODY () FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372344"></a>

## FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 81 · function

```
FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo(const FGuid & InGuid)
```

AST · строки 81–81

```
81 Инициализирует — : ExpressionGuid(InGuid)
81 Пустое тело функции.
```

<a id="sym-1372345"></a>

## FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 82 · function

```
FMaterialCachedParameterEditorInfo::FMaterialCachedParameterEditorInfo(const FGuid & InGuid,const FString & InDescription,const FName & InGroup,int32 InSortPriority)
```

AST · строки 82–87

```
83 Инициализирует — : Description(InDescription) , Group(InGroup) , SortPriority(InSortPriority) , ExpressionGuid(InGuid)
87 Пустое тело функции.
```

<a id="sym-1372346"></a>

## FMaterialCachedParameterEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 105 · prototype

```
FMaterialCachedParameterEntry::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372347"></a>

## FMaterialCachedParameterEditorEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 118 · prototype

```
FMaterialCachedParameterEditorEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372348"></a>

## FParameterAssetPathsEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 134 · prototype

```
FParameterAssetPathsEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372349"></a>

## FParameterAssetPathsEntry::ToString

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 139 · prototype

```
FString FParameterAssetPathsEntry::ToString() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334160)

<a id="sym-1372350"></a>

## FMaterialCachedExpressionEditorOnlyData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 145 · prototype

```
FMaterialCachedExpressionEditorOnlyData::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372351"></a>

## FMaterialCachedExpressionData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 211 · prototype

```
FMaterialCachedExpressionData::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1372352"></a>

## FMaterialCachedExpressionData::FMaterialCachedExpressionData

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 215 · prototype

```
FMaterialCachedExpressionData::FMaterialCachedExpressionData()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334161)

<a id="sym-1372353"></a>

## FMaterialCachedExpressionData::UpdateForExpressions

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 218 · prototype

```
void FMaterialCachedExpressionData::UpdateForExpressions(const FMaterialCachedExpressionContext & Context,TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,EMaterialParameterAssociation Association,int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334174)

<a id="sym-1372354"></a>

## FMaterialCachedExpressionData::UpdatePropertyConnections

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 219 · prototype

```
void FMaterialCachedExpressionData::UpdatePropertyConnections(UMaterial & Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334176)

<a id="sym-1372355"></a>

## FMaterialCachedExpressionData::UpdateForFunction

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 220 · prototype

```
void FMaterialCachedExpressionData::UpdateForFunction(const FMaterialCachedExpressionContext & Context,UMaterialFunctionInterface * Function,EMaterialParameterAssociation Association,int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334171)

<a id="sym-1372356"></a>

## FMaterialCachedExpressionData::UpdateForLayerFunctions

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 221 · prototype

```
void FMaterialCachedExpressionData::UpdateForLayerFunctions(const FMaterialCachedExpressionContext & Context,const FMaterialLayersFunctions & LayerFunctions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334173)

<a id="sym-1372357"></a>

## FMaterialCachedExpressionData::AnalyzeMaterial

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 222 · prototype

```
void FMaterialCachedExpressionData::AnalyzeMaterial(UMaterial & Material,const FMaterialLayersFunctions * LayersOverrides=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334179)

<a id="sym-1372358"></a>

## FMaterialCachedExpressionData::Validate

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 224 · prototype

```
void FMaterialCachedExpressionData::Validate(const UMaterialInterface & Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334180)

<a id="sym-1372359"></a>

## FMaterialCachedExpressionData::AddParameter

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 227 · prototype

```
void FMaterialCachedExpressionData::AddParameter(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & ParameterMeta,const FString & InAssetPath,UObject * & OutReferencedTexture,UTextureCollection * & OutReferencedTextureCollection,UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334170)

Комментарий исходника

```
Adds a parameter. If this returns false, a parameter with identical name has already been added but it was set to a different value.
```

<a id="sym-1372360"></a>

## FMaterialCachedExpressionData::AddParameter

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 229 · function

```
void FMaterialCachedExpressionData::AddParameter(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & ParameterMeta,const FString & InAssetPath,UObject * & OutReferencedTexture,UMaterialExpression * InExpression)
```

AST · строки 229–233

```
231 Объявляет — UTextureCollection* UnusedReferencedTextureCollection = nullptr;
232 Возвращает AddParameter(ParameterInfo, ParameterMeta, InAssetPath, OutReferencedTexture, UnusedReferencedTextureCollection, InExpression)
```

<a id="sym-1372361"></a>

## FMaterialCachedExpressionData::GetParameterTypeEntry

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 237 · function

```
FMaterialCachedParameterEntry & FMaterialCachedExpressionData::GetParameterTypeEntry(EMaterialParameterType Type)
```

Границы Ctags · строки 237–246

```
239 Объявляет — const int32 TypeIndex = (int32)Type;
240 Если (TypeIndex < NumMaterialRuntimeParameterTypes)
242   Возвращает RuntimeEntries[TypeIndex]
244 Вызывает check(EditorOnlyData)
245 Возвращает EditorOnlyData->EditorOnlyEntries[TypeIndex - NumMaterialRuntimeParameterTypes]
```

<a id="sym-1372362"></a>

## FMaterialCachedExpressionData::GetParameterEditorTypeEntry

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 247 · function

```
FMaterialCachedParameterEditorEntry & FMaterialCachedExpressionData::GetParameterEditorTypeEntry(EMaterialParameterType Type)
```

Границы Ctags · строки 247–251

```
249 Вызывает check(EditorOnlyData)
250 Возвращает EditorOnlyData->EditorEntries[(int32)Type]
```

<a id="sym-1372363"></a>

## FMaterialCachedExpressionData::GetParameterTypeEntry

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 253 · function

```
const FMaterialCachedParameterEntry & FMaterialCachedExpressionData::GetParameterTypeEntry(EMaterialParameterType Type) const
```

Границы Ctags · строки 253–256

```
255 Возвращает const_cast<FMaterialCachedExpressionData*>(this)->GetParameterTypeEntry(Type)
```

<a id="sym-1372364"></a>

## FMaterialCachedExpressionData::GetParameterEditorTypeEntry

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 257 · function

```
const FMaterialCachedParameterEditorEntry & FMaterialCachedExpressionData::GetParameterEditorTypeEntry(EMaterialParameterType Type) const
```

Границы Ctags · строки 257–261

```
259 Вызывает check(EditorOnlyData)
260 Возвращает EditorOnlyData->EditorEntries[(int32)Type]
```

<a id="sym-1372365"></a>

## FMaterialCachedExpressionData::GetParameterTypeEntry

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 263 · function

```
const FMaterialCachedParameterEntry & FMaterialCachedExpressionData::GetParameterTypeEntry(EMaterialParameterType Type) const
```

Границы Ctags · строки 263–263

```
263 Возвращает Type >= EMaterialParameterType::NumRuntime ? FMaterialCachedParameterEntry::EmptyData : RuntimeEntries[static_cast<int32>(Type)]
```

<a id="sym-1372366"></a>

## FMaterialCachedExpressionData::GetNumParameters

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 266 · function

```
int32 FMaterialCachedExpressionData::GetNumParameters(EMaterialParameterType Type) const
```

AST · строки 266–266

```
266 Возвращает GetParameterTypeEntry(Type).ParameterInfoSet.Num()
```

<a id="sym-1372367"></a>

## FMaterialCachedExpressionData::FindParameterIndex

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 267 · prototype

```
int32 FMaterialCachedExpressionData::FindParameterIndex(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & HashedParameterInfo) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334181)

<a id="sym-1372368"></a>

## FMaterialCachedExpressionData::GetParameterValue

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 270 · prototype

```
bool FMaterialCachedExpressionData::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutResult) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334187)

Комментарий исходника

```
Finds parameter by ParameterInfo and fills parameter value and properties in the given FMaterialParameterMetadata.
```

<a id="sym-1372369"></a>

## FMaterialCachedExpressionData::FillParameterMetadataByIndex

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 273 · prototype

```
void FMaterialCachedExpressionData::FillParameterMetadataByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334182)

Комментарий исходника

```
Finds parameter by ParameterIndex and fills parameter value and properties in the given FMaterialParameterMetadata.
```

<a id="sym-1372370"></a>

## FMaterialCachedExpressionData::FillParameterPropertiesByIndex

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 276 · prototype

```
void FMaterialCachedExpressionData::FillParameterPropertiesByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334183)

Комментарий исходника

```
Finds parameter by ParameterIndex and fills parameters properties fields in the given FMaterialParameterMetadata.
```

<a id="sym-1372371"></a>

## FMaterialCachedExpressionData::FillParameterValueByIndex

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 279 · prototype

```
void FMaterialCachedExpressionData::FillParameterValueByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334184)

Комментарий исходника

```
Finds parameter by ParameterIndex and fills parameter value field in the given FMaterialParameterMetadata.
```

<a id="sym-1372372"></a>

## FMaterialCachedExpressionData::GetExpressionGuid

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 281 · prototype

```
const FGuid & FMaterialCachedExpressionData::GetExpressionGuid(EMaterialParameterType Type,int32 Index) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334188)

<a id="sym-1372373"></a>

## FMaterialCachedExpressionData::GetAllParametersOfType

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 282 · prototype

```
void FMaterialCachedExpressionData::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334189)

<a id="sym-1372374"></a>

## FMaterialCachedExpressionData::GetAllParameterInfoOfType

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 283 · prototype

```
void FMaterialCachedExpressionData::GetAllParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334190)

<a id="sym-1372375"></a>

## FMaterialCachedExpressionData::GetAllGlobalParametersOfType

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 284 · prototype

```
void FMaterialCachedExpressionData::GetAllGlobalParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334191)

<a id="sym-1372376"></a>

## FMaterialCachedExpressionData::GetAllGlobalParameterInfoOfType

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 285 · prototype

```
void FMaterialCachedExpressionData::GetAllGlobalParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334192)

<a id="sym-1372377"></a>

## FMaterialCachedExpressionData::GetDefaultTextureIdx

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 289 · prototype

```
int32 FMaterialCachedExpressionData::GetDefaultTextureIdx(UObject * InTexture) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334193)

Комментарий исходника

```
@return The index at which the given texture sits in the default textures array or INDEX_NONE if not present.
```

<a id="sym-1372378"></a>

## FMaterialCachedExpressionData::AddReferencedObjects

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 292 · prototype

```
void FMaterialCachedExpressionData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334162)

<a id="sym-1372379"></a>

## FMaterialCachedExpressionData::AppendReferencedFunctionIdsTo

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 295 · prototype

```
void FMaterialCachedExpressionData::AppendReferencedFunctionIdsTo(TArray<FGuid> & OutIds) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334163)

Комментарий исходника

```
Returns an array of the guids of functions used, with the call hierarchy flattened.
```

<a id="sym-1372380"></a>

## FMaterialCachedExpressionData::AppendReferencedParameterCollectionIdsTo

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 298 · prototype

```
void FMaterialCachedExpressionData::AppendReferencedParameterCollectionIdsTo(TArray<FGuid> & OutIds) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334164)

Комментарий исходника

```
Returns an array of the guids of parameter collections used.
```

<a id="sym-1372381"></a>

## FMaterialCachedExpressionData::GetExternalCodeReferencesHash

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 301 · prototype

```
uint64 FMaterialCachedExpressionData::GetExternalCodeReferencesHash() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334165)

Комментарий исходника

```
Returns a hash over all external code references from this cache.
```

<a id="sym-1372382"></a>

## FMaterialCachedExpressionData::IsPropertyConnected

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 303 · function

```
bool FMaterialCachedExpressionData::IsPropertyConnected(EMaterialProperty Property) const
```

AST · строки 303–306

```
305 Возвращает ((PropertyConnectedMask >> (uint64)Property) & 0x1) != 0
```

<a id="sym-1372383"></a>

## FMaterialCachedExpressionData::SetPropertyConnected

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 308 · function

```
void FMaterialCachedExpressionData::SetPropertyConnected(EMaterialProperty Property)
```

AST · строки 308–311

```
310 Обновляет PropertyConnectedMask операцией |= с (1ull << (uint64)Property)
```

<a id="sym-1372384"></a>

## FMaterialCachedExpressionData::Serialize

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 313 · prototype

```
bool FMaterialCachedExpressionData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334185)

<a id="sym-1372385"></a>

## FMaterialCachedExpressionData::PostSerialize

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 314 · prototype

```
void FMaterialCachedExpressionData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334186)

<a id="sym-1372386"></a>

## FMaterialCachedExpressionData::DoPostAnalyzeChecks

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 318 · prototype

```
void FMaterialCachedExpressionData::DoPostAnalyzeChecks(const UMaterial & BaseMat)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334177)

<a id="sym-1372387"></a>

## FMaterialCachedExpressionData::CheckDuplicateParameterValuesEqual

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 320 · prototype

```
bool FMaterialCachedExpressionData::CheckDuplicateParameterValuesEqual(const int32 InExistingParamIdx,const FMaterialParameterMetadata & DuplicateParameterMeta)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334168)

<a id="sym-1372388"></a>

## FMaterialCachedExpressionData::GetParameterValueAsText

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 321 · prototype

```
FString FMaterialCachedExpressionData::GetParameterValueAsText(const FMaterialParameterMetadata & ParameterMeta)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334167)

<a id="sym-1372389"></a>

## FMaterialCachedExpressionData::InsertParameterValue

Source/Runtime/Engine/Public/MaterialCachedData.h, строка 322 · prototype

```
void FMaterialCachedExpressionData::InsertParameterValue(const FMaterialParameterMetadata & ParameterMeta,const int32 Index,UObject * & OutReferencedTexture,UTextureCollection * & OutReferencedTextureCollection)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334169)

<a id="sym-1372390"></a>

## FSubstrateTranslatorDataInterface::Errorf

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 24 · prototype

```
void FSubstrateTranslatorDataInterface::Errorf(const FString & Format)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372391"></a>

## FSubstrateTranslatorDataInterface::GetMaterialShadingModels

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 26 · prototype

```
FMaterialShadingModelField FSubstrateTranslatorDataInterface::GetMaterialShadingModels()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372392"></a>

## FSubstrateTranslatorDataInterface::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 29 · prototype

```
FGuid FSubstrateTranslatorDataInterface::SubstrateTreeStackGetPathUniqueId()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372393"></a>

## FSubstrateTranslatorDataInterface::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 30 · prototype

```
FGuid FSubstrateTranslatorDataInterface::SubstrateTreeStackGetParentPathUniqueId()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372394"></a>

## FSubstrateTranslatorDataInterface::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 31 · prototype

```
bool FSubstrateTranslatorDataInterface::GetSubstrateTreeOutOfStackDepthOccurred()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372395"></a>

## FSubstrateTranslatorDataInterface::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 33 · prototype

```
int32 FSubstrateTranslatorDataInterface::SubstrateThicknessStackGetThicknessIndex()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372396"></a>

## FSubstrateTranslatorDataInterface::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 34 · prototype

```
int32 FSubstrateTranslatorDataInterface::SubstrateThicknessStackPush(class UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372397"></a>

## FSubstrateTranslatorDataInterface::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 35 · prototype

```
int32 FSubstrateTranslatorDataInterface::SubstrateThicknessStackPush(class UMaterialExpression * Expression,FExpressionInput * Input)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372398"></a>

## FSubstrateTranslatorDataInterface::SubstrateThicknessStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 36 · prototype

```
void FSubstrateTranslatorDataInterface::SubstrateThicknessStackPop()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372399"></a>

## FSubstrateTranslatorDataInterface::SubstrateThicknessStackGetExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 42 · prototype

```
FSubstrateThicknessExpression * FSubstrateTranslatorDataInterface::SubstrateThicknessStackGetExpression(int32 Index)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372400"></a>

## FSubstrateTranslatorDataInterface::SubstrateTreeStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 44 · prototype

```
FGuid FSubstrateTranslatorDataInterface::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372401"></a>

## FSubstrateTranslatorDataInterface::SubstrateTreeStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 45 · prototype

```
void FSubstrateTranslatorDataInterface::SubstrateTreeStackPop()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372402"></a>

## FSubstrateTranslatorDataInterface::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 47 · prototype

```
FSubstrateOperator & FSubstrateTranslatorDataInterface::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,class UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending=false)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372403"></a>

## FSubstrateTranslatorDataInterface::SubstrateGetDefaultBSDFOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 48 · prototype

```
FSubstrateOperator & FSubstrateTranslatorDataInterface::SubstrateGetDefaultBSDFOperator(FGuid MaterialExpressionGuid,class UMaterialExpression * Parent)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372404"></a>

## FSubstrateTranslatorDataInterface::SubstrateCompilationGetOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 49 · prototype

```
FSubstrateOperator & FSubstrateTranslatorDataInterface::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372405"></a>

## FSubstrateTranslatorDataInterface::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 50 · prototype

```
FSubstrateOperator * FSubstrateTranslatorDataInterface::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372406"></a>

## FSubstrateTranslatorDataInterface::GetCompilerLegacy

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 52 · prototype

```
class:FMaterialCompiler * FSubstrateTranslatorDataInterface::GetCompilerLegacy()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372407"></a>

## FSubstrateTranslatorDataInterface::GetCompilerNew

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 53 · prototype

```
class:MIR::FEmitter * FSubstrateTranslatorDataInterface::GetCompilerNew()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372408"></a>

## FSubstrateTranslatorDataInterface::PushFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 55 · prototype

```
void FSubstrateTranslatorDataInterface::PushFunction(class FMaterialFunctionCompileState * FunctionState)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372409"></a>

## FSubstrateTranslatorDataInterface::PopFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 56 · prototype

```
void FSubstrateTranslatorDataInterface::PopFunction()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372410"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 129 · prototype

```
ENUM_CLASS_FLAGS(EMaterialCustomOutputFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1372411"></a>

## FMaterialCompiler::~FMaterialCompiler

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 148 · prototype

```
FMaterialCompiler::~FMaterialCompiler()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1372412"></a>

## FMaterialCompiler::ShouldStopTranslating

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 151 · prototype

```
bool FMaterialCompiler::ShouldStopTranslating() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372413"></a>

## FMaterialCompiler::SetMaterialProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 155 · prototype

```
void FMaterialCompiler::SetMaterialProperty(EMaterialProperty InProperty,EShaderFrequency OverrideShaderFrequency=SF_NumFrequencies,bool bUsePreviousFrameTime=false)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372414"></a>

## FMaterialCompiler::PushMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 158 · prototype

```
void FMaterialCompiler::PushMaterialAttribute(const FGuid & InAttributeID)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372415"></a>

## FMaterialCompiler::PopMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 160 · prototype

```
FGuid FMaterialCompiler::PopMaterialAttribute()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372416"></a>

## FMaterialCompiler::GetMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 162 · prototype

```
const FGuid FMaterialCompiler::GetMaterialAttribute()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372417"></a>

## FMaterialCompiler::SetBaseMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 164 · prototype

```
void FMaterialCompiler::SetBaseMaterialAttribute(const FGuid & InAttributeID)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372418"></a>

## FMaterialCompiler::GetTopCustomOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 166 · prototype

```
class:UMaterialExpressionCustomOutput * FMaterialCompiler::GetTopCustomOutput()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372419"></a>

## FMaterialCompiler::PushParameterOwner

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 169 · prototype

```
void FMaterialCompiler::PushParameterOwner(const FMaterialParameterInfo & InOwnerInfo)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372420"></a>

## FMaterialCompiler::PopParameterOwner

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 171 · prototype

```
FMaterialParameterInfo FMaterialCompiler::PopParameterOwner()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372421"></a>

## FMaterialCompiler::GetCurrentShaderFrequency

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 174 · prototype

```
EShaderFrequency FMaterialCompiler::GetCurrentShaderFrequency() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372422"></a>

## FMaterialCompiler::Error

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 176 · prototype

```
int32 FMaterialCompiler::Error(const TCHAR * Text)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372423"></a>

## FMaterialCompiler::Errorf

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 177 · prototype

```
int32 FMaterialCompiler::Errorf(const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337826)

<a id="sym-1372424"></a>

## FMaterialCompiler::AppendExpressionError

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 178 · prototype

```
void FMaterialCompiler::AppendExpressionError(UMaterialExpression * Expression,const TCHAR * Text)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372425"></a>

## FMaterialCompiler::CallExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 180 · prototype

```
int32 FMaterialCompiler::CallExpression(FMaterialExpressionKey ExpressionKey,FMaterialCompiler * InCompiler)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372426"></a>

## FMaterialCompiler::CallExpressionExec

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 182 · prototype

```
int32 FMaterialCompiler::CallExpressionExec(UMaterialExpression * Expression)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372427"></a>

## FMaterialCompiler::GetCompilerType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 184 · function

```
EMaterialCompilerType FMaterialCompiler::GetCompilerType() const
```

AST · строки 184–184

```
184 Возвращает EMaterialCompilerType::Standard
```

<a id="sym-1372428"></a>

## FMaterialCompiler::IsMaterialProxyCompiler

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 185 · function

```
bool FMaterialCompiler::IsMaterialProxyCompiler() const
```

AST · строки 185–185

```
185 Возвращает GetCompilerType() == EMaterialCompilerType::MaterialProxy
```

<a id="sym-1372429"></a>

## FMaterialCompiler::IsLightmassCompiler

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 186 · function

```
bool FMaterialCompiler::IsLightmassCompiler() const
```

AST · строки 186–186

```
186 Возвращает GetCompilerType() == EMaterialCompilerType::Lightmass
```

<a id="sym-1372430"></a>

## FMaterialCompiler::SetSubstrateMaterialExportType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 188 · function

```
void FMaterialCompiler::SetSubstrateMaterialExportType(ESubstrateMaterialExport InSubstrateMaterialExport,ESubstrateMaterialExportContext InSubstrateMaterialExportContext,uint8 InSubstrateMaterialExportLegacyBlendMode)
```

AST · строки 188–193

```
190 Записывает в SubstrateMaterialExport значение InSubstrateMaterialExport
191 Записывает в SubstrateMaterialExportContext значение InSubstrateMaterialExportContext
192 Записывает в SubstrateMaterialExportLegacyBlendMode значение InSubstrateMaterialExportLegacyBlendMode
```

<a id="sym-1372431"></a>

## FMaterialCompiler::GetSubstrateMaterialExportType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 194 · function

```
ESubstrateMaterialExport FMaterialCompiler::GetSubstrateMaterialExportType() const
```

AST · строки 194–194

```
194 Возвращает SubstrateMaterialExport
```

<a id="sym-1372432"></a>

## FMaterialCompiler::GetSubstrateMaterialExportContext

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 195 · function

```
ESubstrateMaterialExportContext FMaterialCompiler::GetSubstrateMaterialExportContext() const
```

AST · строки 195–195

```
195 Возвращает SubstrateMaterialExportContext
```

<a id="sym-1372433"></a>

## FMaterialCompiler::GetSubstrateMaterialExportLegacyBlendMode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 196 · function

```
uint8 FMaterialCompiler::GetSubstrateMaterialExportLegacyBlendMode() const
```

AST · строки 196–196

```
196 Возвращает SubstrateMaterialExportLegacyBlendMode
```

<a id="sym-1372434"></a>

## FMaterialCompiler::IsVertexInterpolatorBypass

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 198 · function

```
bool FMaterialCompiler::IsVertexInterpolatorBypass() const
```

AST · строки 198–202

```
200 Объявляет — const EMaterialCompilerType Type = GetCompilerType();
201 Возвращает Type == EMaterialCompilerType::Lightmass
```

<a id="sym-1372435"></a>

## FMaterialCompiler::GetType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 204 · prototype

```
EMaterialValueType FMaterialCompiler::GetType(int32 Code)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372436"></a>

## FMaterialCompiler::GetQualityLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 206 · prototype

```
EMaterialQualityLevel::Type FMaterialCompiler::GetQualityLevel()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372437"></a>

## FMaterialCompiler::GetFeatureLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 208 · prototype

```
ERHIFeatureLevel::Type FMaterialCompiler::GetFeatureLevel()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372438"></a>

## FMaterialCompiler::GetShaderPlatform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 210 · prototype

```
EShaderPlatform FMaterialCompiler::GetShaderPlatform()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372439"></a>

## FMaterialCompiler::GetTargetPlatform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 212 · prototype

```
const ITargetPlatform * FMaterialCompiler::GetTargetPlatform() const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372440"></a>

## FMaterialCompiler::IsTangentSpaceNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 214 · prototype

```
bool FMaterialCompiler::IsTangentSpaceNormal() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372441"></a>

## FMaterialCompiler::GetMaterialShadingModels

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 216 · prototype

```
FMaterialShadingModelField FMaterialCompiler::GetMaterialShadingModels() const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372442"></a>

## FMaterialCompiler::GetCompiledShadingModels

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 222 · prototype

```
FMaterialShadingModelField FMaterialCompiler::GetCompiledShadingModels() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372443"></a>

## FMaterialCompiler::GetParameterType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 224 · prototype

```
EMaterialValueType FMaterialCompiler::GetParameterType(int32 Index) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372444"></a>

## FMaterialCompiler::GetParameterUniformExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 226 · prototype

```
FMaterialUniformExpression * FMaterialCompiler::GetParameterUniformExpression(int32 Index) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372445"></a>

## FMaterialCompiler::GetTextureForExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 228 · prototype

```
bool FMaterialCompiler::GetTextureForExpression(int32 Index,int32 & OutTextureIndex,EMaterialSamplerType & OutSamplerType,TOptional<FName> & OutParameterName) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372446"></a>

## FMaterialCompiler::GetTextureCollectionForExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 229 · prototype

```
bool FMaterialCompiler::GetTextureCollectionForExpression(int32 Index,int32 & OutTextureCollectionIndex,TOptional<FName> & OutParameterName) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372447"></a>

## FMaterialCompiler::IsMaterialPropertyUsed

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 231 · prototype

```
bool FMaterialCompiler::IsMaterialPropertyUsed(EMaterialProperty Property,int32 CodeChunkIdx) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372448"></a>

## FMaterialCompiler::ValidCast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 237 · prototype

```
int32 FMaterialCompiler::ValidCast(int32 Code,EMaterialValueType DestType)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372449"></a>

## FMaterialCompiler::ForceCast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 238 · prototype

```
int32 FMaterialCompiler::ForceCast(int32 Code,EMaterialValueType DestType,uint32 ForceCastFlags=0)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372450"></a>

## FMaterialCompiler::CastShadingModelToFloat

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 241 · prototype

```
int32 FMaterialCompiler::CastShadingModelToFloat(int32 Code)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372451"></a>

## FMaterialCompiler::TruncateLWC

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 243 · prototype

```
int32 FMaterialCompiler::TruncateLWC(int32 Code)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372452"></a>

## FMaterialCompiler::PushFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 246 · prototype

```
void FMaterialCompiler::PushFunction(FMaterialFunctionCompileState * FunctionState)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372453"></a>

## FMaterialCompiler::PopFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 249 · prototype

```
FMaterialFunctionCompileState * FMaterialCompiler::PopFunction()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372454"></a>

## FMaterialCompiler::GetCurrentFunctionStackDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 251 · prototype

```
int32 FMaterialCompiler::GetCurrentFunctionStackDepth()
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372455"></a>

## FMaterialCompiler::AccessCollectionParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 253 · prototype

```
int32 FMaterialCompiler::AccessCollectionParameter(UMaterialParameterCollection * ParameterCollection,int32 ParameterIndex,int32 ComponentIndex)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372456"></a>

## FMaterialCompiler::CollectionTransform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 254 · prototype

```
int32 FMaterialCompiler::CollectionTransform(int32 InputIndex,const TStaticArray<int32,5> & CollectionParameters,EParameterCollectionTransformType TransformType)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372457"></a>

## FMaterialCompiler::NumericParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 256 · prototype

```
int32 FMaterialCompiler::NumericParameter(EMaterialParameterType ParameterType,FName ParameterName,const UE::Shader::FValue & DefaultValue)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372458"></a>

## FMaterialCompiler::ScalarParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 258 · prototype

```
int32 FMaterialCompiler::ScalarParameter(FName ParameterName,float DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337827)

<a id="sym-1372459"></a>

## FMaterialCompiler::VectorParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 259 · prototype

```
int32 FMaterialCompiler::VectorParameter(FName ParameterName,const FLinearColor & DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337828)

<a id="sym-1372460"></a>

## FMaterialCompiler::Constant

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 261 · prototype

```
int32 FMaterialCompiler::Constant(float X)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372461"></a>

## FMaterialCompiler::Constant2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 262 · prototype

```
int32 FMaterialCompiler::Constant2(float X,float Y)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372462"></a>

## FMaterialCompiler::Constant3

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 263 · prototype

```
int32 FMaterialCompiler::Constant3(float X,float Y,float Z)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372463"></a>

## FMaterialCompiler::Constant4

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 264 · prototype

```
int32 FMaterialCompiler::Constant4(float X,float Y,float Z,float W)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372464"></a>

## FMaterialCompiler::GenericConstant

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 265 · prototype

```
int32 FMaterialCompiler::GenericConstant(const UE::Shader::FValue & Value)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372465"></a>

## FMaterialCompiler::ViewProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 267 · prototype

```
int32 FMaterialCompiler::ViewProperty(EMaterialExposedViewProperty Property,bool InvProperty=false)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372466"></a>

## FMaterialCompiler::IsOrthographic

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 268 · prototype

```
int32 FMaterialCompiler::IsOrthographic()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372467"></a>

## FMaterialCompiler::GameTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 270 · prototype

```
int32 FMaterialCompiler::GameTime(bool bPeriodic,float Period)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372468"></a>

## FMaterialCompiler::RealTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 271 · prototype

```
int32 FMaterialCompiler::RealTime(bool bPeriodic,float Period)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372469"></a>

## FMaterialCompiler::DeltaTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 272 · prototype

```
int32 FMaterialCompiler::DeltaTime()
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372470"></a>

## FMaterialCompiler::PeriodicHint

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 273 · function

```
int32 FMaterialCompiler::PeriodicHint(int32 PeriodicCode)
```

AST · строки 273–273

```
273 Возвращает PeriodicCode
```

<a id="sym-1372471"></a>

## FMaterialCompiler::Sine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 275 · prototype

```
int32 FMaterialCompiler::Sine(int32 X)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372472"></a>

## FMaterialCompiler::Cosine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 276 · prototype

```
int32 FMaterialCompiler::Cosine(int32 X)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372473"></a>

## FMaterialCompiler::Tangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 277 · prototype

```
int32 FMaterialCompiler::Tangent(int32 X)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372474"></a>

## FMaterialCompiler::Arcsine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 278 · prototype

```
int32 FMaterialCompiler::Arcsine(int32 X)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372475"></a>

## FMaterialCompiler::ArcsineFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 279 · prototype

```
int32 FMaterialCompiler::ArcsineFast(int32 X)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372476"></a>

## FMaterialCompiler::Arccosine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 280 · prototype

```
int32 FMaterialCompiler::Arccosine(int32 X)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372477"></a>

## FMaterialCompiler::ArccosineFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 281 · prototype

```
int32 FMaterialCompiler::ArccosineFast(int32 X)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372478"></a>

## FMaterialCompiler::Arctangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 282 · prototype

```
int32 FMaterialCompiler::Arctangent(int32 X)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372479"></a>

## FMaterialCompiler::ArctangentFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 283 · prototype

```
int32 FMaterialCompiler::ArctangentFast(int32 X)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372480"></a>

## FMaterialCompiler::Arctangent2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 284 · prototype

```
int32 FMaterialCompiler::Arctangent2(int32 Y,int32 X)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372481"></a>

## FMaterialCompiler::Arctangent2Fast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 285 · prototype

```
int32 FMaterialCompiler::Arctangent2Fast(int32 Y,int32 X)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372482"></a>

## FMaterialCompiler::Floor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 287 · prototype

```
int32 FMaterialCompiler::Floor(int32 X)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372483"></a>

## FMaterialCompiler::Ceil

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 288 · prototype

```
int32 FMaterialCompiler::Ceil(int32 X)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372484"></a>

## FMaterialCompiler::Round

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 289 · prototype

```
int32 FMaterialCompiler::Round(int32 X)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372485"></a>

## FMaterialCompiler::Truncate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 290 · prototype

```
int32 FMaterialCompiler::Truncate(int32 X)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372486"></a>

## FMaterialCompiler::Sign

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 291 · prototype

```
int32 FMaterialCompiler::Sign(int32 X)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372487"></a>

## FMaterialCompiler::Frac

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 292 · prototype

```
int32 FMaterialCompiler::Frac(int32 X)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372488"></a>

## FMaterialCompiler::Fmod

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 293 · prototype

```
int32 FMaterialCompiler::Fmod(int32 A,int32 B)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372489"></a>

## FMaterialCompiler::Modulo

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 294 · prototype

```
int32 FMaterialCompiler::Modulo(int32 A,int32 B)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372490"></a>

## FMaterialCompiler::Abs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 295 · prototype

```
int32 FMaterialCompiler::Abs(int32 X)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372491"></a>

## FMaterialCompiler::ReflectionVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 297 · prototype

```
int32 FMaterialCompiler::ReflectionVector()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372492"></a>

## FMaterialCompiler::ReflectionAboutCustomWorldNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 298 · prototype

```
int32 FMaterialCompiler::ReflectionAboutCustomWorldNormal(int32 CustomWorldNormal,int32 bNormalizeCustomWorldNormal)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372493"></a>

## FMaterialCompiler::CameraVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 299 · prototype

```
int32 FMaterialCompiler::CameraVector()
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372494"></a>

## FMaterialCompiler::LightVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 300 · prototype

```
int32 FMaterialCompiler::LightVector()
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372495"></a>

## FMaterialCompiler::GetViewportUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 302 · prototype

```
int32 FMaterialCompiler::GetViewportUV()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372496"></a>

## FMaterialCompiler::GetPixelPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 303 · prototype

```
int32 FMaterialCompiler::GetPixelPosition()
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372497"></a>

## FMaterialCompiler::LocalPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 304 · prototype

```
int32 FMaterialCompiler::LocalPosition(EPositionIncludedOffsets IncludedOffsets,ELocalPositionOrigin OriginType)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372498"></a>

## FMaterialCompiler::WorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 305 · prototype

```
int32 FMaterialCompiler::WorldPosition(EWorldPositionIncludedOffsets WorldPositionIncludedOffsets)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372499"></a>

## FMaterialCompiler::ObjectWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 306 · prototype

```
int32 FMaterialCompiler::ObjectWorldPosition(EPositionOrigin OriginType)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372500"></a>

## FMaterialCompiler::ObjectRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 307 · prototype

```
int32 FMaterialCompiler::ObjectRadius()
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372501"></a>

## FMaterialCompiler::ObjectBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 308 · prototype

```
int32 FMaterialCompiler::ObjectBounds()
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372502"></a>

## FMaterialCompiler::ObjectLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 309 · prototype

```
int32 FMaterialCompiler::ObjectLocalBounds(int32 OutputIndex)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372503"></a>

## FMaterialCompiler::InstanceLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 310 · prototype

```
int32 FMaterialCompiler::InstanceLocalBounds(int32 OutputIndex)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372504"></a>

## FMaterialCompiler::PreSkinnedLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 311 · prototype

```
int32 FMaterialCompiler::PreSkinnedLocalBounds(int32 OutputIndex)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372505"></a>

## FMaterialCompiler::DistanceCullFade

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 312 · prototype

```
int32 FMaterialCompiler::DistanceCullFade()
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372506"></a>

## FMaterialCompiler::ActorWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 313 · prototype

```
int32 FMaterialCompiler::ActorWorldPosition(EPositionOrigin OriginType)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372507"></a>

## FMaterialCompiler::ParticleMacroUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 314 · prototype

```
int32 FMaterialCompiler::ParticleMacroUV()
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372508"></a>

## FMaterialCompiler::ParticleSubUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 315 · prototype

```
int32 FMaterialCompiler::ParticleSubUV(int32 TextureIndex,EMaterialSamplerType SamplerType,int32 MipValue0Index,int32 MipValue1Index,ETextureMipValueMode MipValueMode,bool bBlend)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372509"></a>

## FMaterialCompiler::ParticleSubUVProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 316 · prototype

```
int32 FMaterialCompiler::ParticleSubUVProperty(int32 PropertyIndex)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372510"></a>

## FMaterialCompiler::ParticleColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 317 · prototype

```
int32 FMaterialCompiler::ParticleColor()
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372511"></a>

## FMaterialCompiler::ParticlePosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 318 · prototype

```
int32 FMaterialCompiler::ParticlePosition(EPositionOrigin OriginType)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372512"></a>

## FMaterialCompiler::ParticleRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 319 · prototype

```
int32 FMaterialCompiler::ParticleRadius()
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372513"></a>

## FMaterialCompiler::SphericalParticleOpacity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 320 · prototype

```
int32 FMaterialCompiler::SphericalParticleOpacity(int32 Density)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372514"></a>

## FMaterialCompiler::ParticleRelativeTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 321 · prototype

```
int32 FMaterialCompiler::ParticleRelativeTime()
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372515"></a>

## FMaterialCompiler::ParticleMotionBlurFade

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 322 · prototype

```
int32 FMaterialCompiler::ParticleMotionBlurFade()
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372516"></a>

## FMaterialCompiler::ParticleRandom

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 323 · prototype

```
int32 FMaterialCompiler::ParticleRandom()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372517"></a>

## FMaterialCompiler::ParticleDirection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 324 · prototype

```
int32 FMaterialCompiler::ParticleDirection()
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372518"></a>

## FMaterialCompiler::ParticleSpeed

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 325 · prototype

```
int32 FMaterialCompiler::ParticleSpeed()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372519"></a>

## FMaterialCompiler::ParticleSize

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 326 · prototype

```
int32 FMaterialCompiler::ParticleSize()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372520"></a>

## FMaterialCompiler::ParticleSpriteRotation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 327 · prototype

```
int32 FMaterialCompiler::ParticleSpriteRotation()
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372521"></a>

## FMaterialCompiler::DynamicBranch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 329 · prototype

```
int32 FMaterialCompiler::DynamicBranch(int32 Condition,int32 A,int32 B)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372522"></a>

## FMaterialCompiler::If

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 330 · prototype

```
int32 FMaterialCompiler::If(int32 A,int32 B,int32 AGreaterThanB,int32 AEqualsB,int32 ALessThanB,int32 Threshold)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372523"></a>

## FMaterialCompiler::Switch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 331 · prototype

```
int32 FMaterialCompiler::Switch(int32 SwitchValueInput,int32 DefaultInput,TArray<int32> & CompiledInputs)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372524"></a>

## FMaterialCompiler::TextureCoordinate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 333 · prototype

```
int32 FMaterialCompiler::TextureCoordinate(uint32 CoordinateIndex,bool UnMirrorU,bool UnMirrorV)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372525"></a>

## FMaterialCompiler::SetPotentiallyManipulateTexCoords

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 334 · prototype

```
void FMaterialCompiler::SetPotentiallyManipulateTexCoords()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372526"></a>

## FMaterialCompiler::TextureSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 335 · prototype

```
int32 FMaterialCompiler::TextureSample(int32 Texture,int32 Coordinate,enum EMaterialSamplerType SamplerType,int32 MipValue0Index=INDEX_NONE,int32 MipValue1Index=INDEX_NONE,ETextureMipValueMode MipValueMode=TMVM_None,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,ETextureGatherMode GatherMode=TGM_None,int32 TextureReferenceIndex=INDEX_NONE,bool AutomaticViewMipBias=false,bool AdaptiveVirtualTexture=false,bool EnableFeedback=true)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372527"></a>

## FMaterialCompiler::TextureProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 336 · prototype

```
int32 FMaterialCompiler::TextureProperty(int32 InTexture,EMaterialExposedTextureProperty Property)
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372528"></a>

## FMaterialCompiler::TextureDecalMipmapLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 338 · prototype

```
int32 FMaterialCompiler::TextureDecalMipmapLevel(int32 TextureSizeInput)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372529"></a>

## FMaterialCompiler::TextureDecalDerivative

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 339 · prototype

```
int32 FMaterialCompiler::TextureDecalDerivative(bool bDDY)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372530"></a>

## FMaterialCompiler::DecalColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 340 · prototype

```
int32 FMaterialCompiler::DecalColor()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372531"></a>

## FMaterialCompiler::DecalLifetimeOpacity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 341 · prototype

```
int32 FMaterialCompiler::DecalLifetimeOpacity()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372532"></a>

## FMaterialCompiler::Texture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 343 · prototype

```
int32 FMaterialCompiler::Texture(UTexture * Texture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,ETextureMipValueMode MipValueMode=TMVM_None)
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372533"></a>

## FMaterialCompiler::TextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 344 · prototype

```
int32 FMaterialCompiler::TextureParameter(FName ParameterName,UTexture * DefaultTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372534"></a>

## FMaterialCompiler::TextureCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 346 · prototype

```
int32 FMaterialCompiler::TextureCollection(UTextureCollection * TextureCollection,int32 & TextureCollectionReferenceIndex)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372535"></a>

## FMaterialCompiler::TextureCollectionParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 347 · prototype

```
int32 FMaterialCompiler::TextureCollectionParameter(FName ParameterName,UTextureCollection * DefaultValue,int32 & TextureCollectionReferenceIndex)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372536"></a>

## FMaterialCompiler::TextureCollectionCount

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 348 · prototype

```
int32 FMaterialCompiler::TextureCollectionCount(int32 InTextureCollectionCodeIndex)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372537"></a>

## FMaterialCompiler::TextureFromCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 349 · prototype

```
int32 FMaterialCompiler::TextureFromCollection(int32 TextureCollectionCodeIndex,int32 IndexIntoCollectionCodeIndex,EMaterialValueType ResultTextureType)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372538"></a>

## FMaterialCompiler::TextureStreamingInfo

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 351 · prototype

```
int32 FMaterialCompiler::TextureStreamingInfo(int32 TextureReferenceIndex,int32 TextureIndex,int32 CoordinateIndex)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372539"></a>

## FMaterialCompiler::MaterialCacheTextureDescriptor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 353 · prototype

```
int32 FMaterialCompiler::MaterialCacheTextureDescriptor(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,uint32 LayerIndex)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372540"></a>

## FMaterialCompiler::SampleMaterialCache

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 354 · prototype

```
int32 FMaterialCompiler::SampleMaterialCache(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,int32 TexCoordIndex)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372541"></a>

## FMaterialCompiler::DefaultMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 355 · prototype

```
int32 FMaterialCompiler::DefaultMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372542"></a>

## FMaterialCompiler::SetMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 356 · prototype

```
int32 FMaterialCompiler::SetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex,int32 Value)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372543"></a>

## FMaterialCompiler::GetMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 357 · prototype

```
int32 FMaterialCompiler::GetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372544"></a>

## FMaterialCompiler::MaterialCacheOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 358 · prototype

```
int32 FMaterialCompiler::MaterialCacheOutput(UMaterialExpressionCustomOutput * CustomOutput,const FMaterialCacheTagLayout & Layout,int32 AttributeSet)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372545"></a>

## FMaterialCompiler::VirtualTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 360 · prototype

```
int32 FMaterialCompiler::VirtualTexture(URuntimeVirtualTexture * InTexture,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372546"></a>

## FMaterialCompiler::VirtualTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 361 · prototype

```
int32 FMaterialCompiler::VirtualTextureParameter(FName ParameterName,URuntimeVirtualTexture * DefaultValue,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372547"></a>

## FMaterialCompiler::VirtualTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 362 · prototype

```
int32 FMaterialCompiler::VirtualTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372548"></a>

## FMaterialCompiler::VirtualTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 363 · prototype

```
int32 FMaterialCompiler::VirtualTextureUniform(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372549"></a>

## FMaterialCompiler::VirtualTextureWorldToUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 364 · prototype

```
int32 FMaterialCompiler::VirtualTextureWorldToUV(int32 WorldPositionIndex,int32 P0,int32 P1,int32 P2,EPositionOrigin PositionOrigin)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372550"></a>

## FMaterialCompiler::VirtualTextureUnpack

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 365 · prototype

```
int32 FMaterialCompiler::VirtualTextureUnpack(int32 CodeIndex0,int32 CodeIndex1,int32 CodeIndex2,int32 P0,EVirtualTextureUnpackType UnpackType)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372551"></a>

## FMaterialCompiler::VirtualTextureCustomData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 366 · prototype

```
int32 FMaterialCompiler::VirtualTextureCustomData()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372552"></a>

## FMaterialCompiler::ExternalTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 368 · prototype

```
int32 FMaterialCompiler::ExternalTexture(const FGuid & ExternalTextureGuid)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372553"></a>

## FMaterialCompiler::ExternalTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 369 · prototype

```
int32 FMaterialCompiler::ExternalTexture(UTexture * InTexture,int32 & TextureReferenceIndex)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372554"></a>

## FMaterialCompiler::ExternalTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 370 · prototype

```
int32 FMaterialCompiler::ExternalTextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372555"></a>

## FMaterialCompiler::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 371 · prototype

```
int32 FMaterialCompiler::ExternalTextureCoordinateScaleRotation(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372556"></a>

## FMaterialCompiler::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 372 · prototype

```
int32 FMaterialCompiler::ExternalTextureCoordinateScaleRotation(const FGuid & ExternalTextureGuid)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372557"></a>

## FMaterialCompiler::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 373 · prototype

```
int32 FMaterialCompiler::ExternalTextureCoordinateOffset(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372558"></a>

## FMaterialCompiler::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 374 · prototype

```
int32 FMaterialCompiler::ExternalTextureCoordinateOffset(const FGuid & ExternalTextureGuid)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372559"></a>

## FMaterialCompiler::SparseVolumeTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 386 · prototype

```
int32 FMaterialCompiler::SparseVolumeTexture(USparseVolumeTexture * Texture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372560"></a>

## FMaterialCompiler::SparseVolumeTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 395 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureParameter(FName ParameterName,USparseVolumeTexture * InDefaultTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372561"></a>

## FMaterialCompiler::SparseVolumeTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 403 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372562"></a>

## FMaterialCompiler::SparseVolumeTextureUniformParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 412 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureUniformParameter(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372563"></a>

## FMaterialCompiler::SparseVolumeTextureSamplePageTable

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 422 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureSamplePageTable(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipLevelIndex,ESamplerSourceMode SamplerSource,bool bIsManualLinearMipMapSecondSample)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372564"></a>

## FMaterialCompiler::SparseVolumeTextureSamplePhysicalTileData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 431 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureSamplePhysicalTileData(int32 SparseVolumeTextureIndex,int32 VoxelCoordIndex,int32 PhysicalTileDataIdxIndex,bool bIsManualLinearMipMapSecondSample)
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372565"></a>

## FMaterialCompiler::SparseVolumeTextureSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 433 · prototype

```
int32 FMaterialCompiler::SparseVolumeTextureSample(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipValue0Index,int32 MipValue1Index,int32 PhysicalTileDataIdxIndex,ETextureMipValueMode MipValueMode,ESamplerSourceMode SamplerSource)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372566"></a>

## FMaterialCompiler::GetReferencedTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 435 · function

```
UObject * FMaterialCompiler::GetReferencedTexture(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 435–438

```
437 Возвращает nullptr
```

<a id="sym-1372567"></a>

## FMaterialCompiler::GetReferencedTextureCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 440 · function

```
UTextureCollection * FMaterialCompiler::GetReferencedTextureCollection(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 440–443

```
442 Возвращает nullptr
```

<a id="sym-1372568"></a>

## FMaterialCompiler::Texture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 445 · function

```
int32 FMaterialCompiler::Texture(UTexture * InTexture,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset)
```

AST · строки 445–449

```
447 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
448 Возвращает Texture(InTexture, TextureReferenceIndex, SamplerType, SamplerSource)
```

<a id="sym-1372569"></a>

## FMaterialCompiler::SparseVolumeTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 451 · function

```
int32 FMaterialCompiler::SparseVolumeTexture(USparseVolumeTexture * Texture,EMaterialSamplerType SamplerType)
```

AST · строки 451–455

```
453 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
454 Возвращает SparseVolumeTexture(Texture, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372570"></a>

## FMaterialCompiler::VirtualTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 457 · function

```
int32 FMaterialCompiler::VirtualTexture(URuntimeVirtualTexture * InTexture,int32 TextureLayerIndex,int32 PageTableLayerIndex,EMaterialSamplerType SamplerType)
```

AST · строки 457–461

```
459 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
460 Возвращает VirtualTexture(InTexture, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372571"></a>

## FMaterialCompiler::VirtualTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 463 · function

```
int32 FMaterialCompiler::VirtualTextureParameter(FName ParameterName,URuntimeVirtualTexture * DefaultValue,int32 TextureLayerIndex,int32 PageTableLayerIndex,EMaterialSamplerType SamplerType)
```

AST · строки 463–467

```
465 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
466 Возвращает VirtualTextureParameter(ParameterName, DefaultValue, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372572"></a>

## FMaterialCompiler::ExternalTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 469 · function

```
int32 FMaterialCompiler::ExternalTexture(UTexture * DefaultTexture)
```

AST · строки 469–473

```
471 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
472 Возвращает ExternalTexture(DefaultTexture, TextureReferenceIndex)
```

<a id="sym-1372573"></a>

## FMaterialCompiler::TextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 475 · function

```
int32 FMaterialCompiler::TextureParameter(FName ParameterName,UTexture * DefaultTexture,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset)
```

AST · строки 475–479

```
477 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
478 Возвращает TextureParameter(ParameterName, DefaultTexture, TextureReferenceIndex, SamplerType, SamplerSource)
```

<a id="sym-1372574"></a>

## FMaterialCompiler::ExternalTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 481 · function

```
int32 FMaterialCompiler::ExternalTextureParameter(FName ParameterName,UTexture * DefaultTexture)
```

AST · строки 481–485

```
483 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
484 Возвращает ExternalTextureParameter(ParameterName, DefaultTexture, TextureReferenceIndex)
```

<a id="sym-1372575"></a>

## FMaterialCompiler::TextureCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 487 · function

```
int32 FMaterialCompiler::TextureCollection(UTextureCollection * InTextureCollection)
```

AST · строки 487–491

```
489 Объявляет — int32 TextureCollectionReferenceIndex = INDEX_NONE;
490 Возвращает TextureCollection(InTextureCollection, TextureCollectionReferenceIndex)
```

<a id="sym-1372576"></a>

## FMaterialCompiler::TextureCollectionParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 493 · function

```
int32 FMaterialCompiler::TextureCollectionParameter(FName ParameterName,UTextureCollection * DefaultValue)
```

AST · строки 493–497

```
495 Объявляет — int32 TextureCollectionReferenceIndex = INDEX_NONE;
496 Возвращает TextureCollectionParameter(ParameterName, DefaultValue, TextureCollectionReferenceIndex)
```

<a id="sym-1372577"></a>

## FMaterialCompiler::PixelDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 499 · prototype

```
int32 FMaterialCompiler::PixelDepth()
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372578"></a>

## FMaterialCompiler::SceneDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 500 · prototype

```
int32 FMaterialCompiler::SceneDepth(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372579"></a>

## FMaterialCompiler::SceneColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 501 · prototype

```
int32 FMaterialCompiler::SceneColor(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372580"></a>

## FMaterialCompiler::SceneTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 503 · prototype

```
int32 FMaterialCompiler::SceneTextureLookup(int32 ViewportUV,uint32 SceneTextureId,bool bFiltered,bool bClamped,bool bUnused)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372581"></a>

## FMaterialCompiler::GetSceneTextureViewSize

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 504 · prototype

```
int32 FMaterialCompiler::GetSceneTextureViewSize(int32 SceneTextureId,bool InvProperty)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372582"></a>

## FMaterialCompiler::FindOrAddUserSceneTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 505 · prototype

```
int32 FMaterialCompiler::FindOrAddUserSceneTexture(FName UserSceneTextureName)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372583"></a>

## FMaterialCompiler::DBufferTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 506 · prototype

```
int32 FMaterialCompiler::DBufferTextureLookup(int32 ViewportUV,uint32 DBufferTextureIndex)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372584"></a>

## FMaterialCompiler::PathTracingBufferTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 507 · prototype

```
int32 FMaterialCompiler::PathTracingBufferTextureLookup(int32 ViewportUV,uint32 PathTracingBufferTextureIndex)
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372585"></a>

## FMaterialCompiler::StaticBool

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 509 · prototype

```
int32 FMaterialCompiler::StaticBool(bool Value)
```

Явное объявление · строки 509–509

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372586"></a>

## FMaterialCompiler::StaticBoolParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 510 · prototype

```
int32 FMaterialCompiler::StaticBoolParameter(FName ParameterName,bool bDefaultValue)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372587"></a>

## FMaterialCompiler::DynamicBoolParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 511 · prototype

```
int32 FMaterialCompiler::DynamicBoolParameter(FName ParameterName,bool bDefaultValue)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372588"></a>

## FMaterialCompiler::StaticComponentMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 512 · prototype

```
int32 FMaterialCompiler::StaticComponentMask(int32 Vector,FName ParameterName,bool bDefaultR,bool bDefaultG,bool bDefaultB,bool bDefaultA)
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372589"></a>

## FMaterialCompiler::GetMaterialLayers

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 513 · prototype

```
const FMaterialLayersFunctions * FMaterialCompiler::GetMaterialLayers()
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372590"></a>

## FMaterialCompiler::GetStaticBoolValue

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 515 · prototype

```
bool FMaterialCompiler::GetStaticBoolValue(int32 BoolIndex,bool & bSucceeded)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372591"></a>

## FMaterialCompiler::StaticTerrainLayerWeight

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 516 · prototype

```
int32 FMaterialCompiler::StaticTerrainLayerWeight(FName ParameterName,int32 Default,bool bTextureArray=false)
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372592"></a>

## FMaterialCompiler::FontSignedDistanceData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 518 · prototype

```
int32 FMaterialCompiler::FontSignedDistanceData()
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372593"></a>

## FMaterialCompiler::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 520 · function

```
void FMaterialCompiler::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

AST · строки 520–520

```
520 Пустое тело функции.
```

<a id="sym-1372594"></a>

## FMaterialCompiler::ExternalCode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 523 · prototype

```
int32 FMaterialCompiler::ExternalCode(const FMaterialExternalCodeDeclaration & InExternalCode)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372595"></a>

## FMaterialCompiler::VertexColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 525 · prototype

```
int32 FMaterialCompiler::VertexColor()
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372596"></a>

## FMaterialCompiler::MeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 526 · prototype

```
int32 FMaterialCompiler::MeshPaintTextureCoordinateIndex()
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372597"></a>

## FMaterialCompiler::MeshPaintTextureDescriptor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 527 · prototype

```
int32 FMaterialCompiler::MeshPaintTextureDescriptor()
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372598"></a>

## FMaterialCompiler::MeshPaintTextureReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 528 · prototype

```
int32 FMaterialCompiler::MeshPaintTextureReplace(int32 Invalid,int32 Valid)
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372599"></a>

## FMaterialCompiler::PreSkinnedPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 530 · prototype

```
int32 FMaterialCompiler::PreSkinnedPosition()
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372600"></a>

## FMaterialCompiler::PreSkinnedNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 531 · prototype

```
int32 FMaterialCompiler::PreSkinnedNormal()
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372601"></a>

## FMaterialCompiler::VertexInterpolator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 533 · prototype

```
int32 FMaterialCompiler::VertexInterpolator(uint32 InterpolatorIndex)
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372602"></a>

## FMaterialCompiler::MaterialBakingWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 536 · prototype

```
int32 FMaterialCompiler::MaterialBakingWorldPosition()
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372603"></a>

## FMaterialCompiler::Add

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 539 · prototype

```
int32 FMaterialCompiler::Add(int32 A,int32 B)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372604"></a>

## FMaterialCompiler::Sub

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 540 · prototype

```
int32 FMaterialCompiler::Sub(int32 A,int32 B)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372605"></a>

## FMaterialCompiler::Mul

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 541 · prototype

```
int32 FMaterialCompiler::Mul(int32 A,int32 B)
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372606"></a>

## FMaterialCompiler::Div

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 542 · prototype

```
int32 FMaterialCompiler::Div(int32 A,int32 B)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372607"></a>

## FMaterialCompiler::Dot

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 543 · prototype

```
int32 FMaterialCompiler::Dot(int32 A,int32 B)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372608"></a>

## FMaterialCompiler::Cross

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 544 · prototype

```
int32 FMaterialCompiler::Cross(int32 A,int32 B)
```

Явное объявление · строки 544–544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372609"></a>

## FMaterialCompiler::Power

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 546 · prototype

```
int32 FMaterialCompiler::Power(int32 Base,int32 Exponent)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372610"></a>

## FMaterialCompiler::Exponential

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 547 · prototype

```
int32 FMaterialCompiler::Exponential(int32 X)
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372611"></a>

## FMaterialCompiler::Exponential2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 548 · prototype

```
int32 FMaterialCompiler::Exponential2(int32 X)
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372612"></a>

## FMaterialCompiler::Logarithm

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 549 · prototype

```
int32 FMaterialCompiler::Logarithm(int32 X)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372613"></a>

## FMaterialCompiler::Logarithm2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 550 · prototype

```
int32 FMaterialCompiler::Logarithm2(int32 X)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372614"></a>

## FMaterialCompiler::Logarithm10

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 551 · prototype

```
int32 FMaterialCompiler::Logarithm10(int32 X)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372615"></a>

## FMaterialCompiler::SquareRoot

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 552 · prototype

```
int32 FMaterialCompiler::SquareRoot(int32 X)
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372616"></a>

## FMaterialCompiler::Length

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 553 · prototype

```
int32 FMaterialCompiler::Length(int32 X)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372617"></a>

## FMaterialCompiler::Normalize

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 554 · prototype

```
int32 FMaterialCompiler::Normalize(int32 X)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372618"></a>

## FMaterialCompiler::HsvToRgb

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 555 · prototype

```
int32 FMaterialCompiler::HsvToRgb(int32 X)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372619"></a>

## FMaterialCompiler::RgbToHsv

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 556 · prototype

```
int32 FMaterialCompiler::RgbToHsv(int32 X)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372620"></a>

## FMaterialCompiler::Lerp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 558 · prototype

```
int32 FMaterialCompiler::Lerp(int32 X,int32 Y,int32 A)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372621"></a>

## FMaterialCompiler::Min

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 559 · prototype

```
int32 FMaterialCompiler::Min(int32 A,int32 B)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372622"></a>

## FMaterialCompiler::Max

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 560 · prototype

```
int32 FMaterialCompiler::Max(int32 A,int32 B)
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372623"></a>

## FMaterialCompiler::Clamp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 561 · prototype

```
int32 FMaterialCompiler::Clamp(int32 X,int32 A,int32 B)
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372624"></a>

## FMaterialCompiler::Saturate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 562 · prototype

```
int32 FMaterialCompiler::Saturate(int32 X)
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372625"></a>

## FMaterialCompiler::SmoothStep

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 564 · prototype

```
int32 FMaterialCompiler::SmoothStep(int32 X,int32 Y,int32 A)
```

Явное объявление · строки 564–564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372626"></a>

## FMaterialCompiler::Step

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 565 · prototype

```
int32 FMaterialCompiler::Step(int32 Y,int32 X)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372627"></a>

## FMaterialCompiler::InvLerp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 566 · prototype

```
int32 FMaterialCompiler::InvLerp(int32 X,int32 Y,int32 A)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372628"></a>

## FMaterialCompiler::ComponentMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 568 · prototype

```
int32 FMaterialCompiler::ComponentMask(int32 Vector,bool R,bool G,bool B,bool A)
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372629"></a>

## FMaterialCompiler::VectorComponent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 569 · prototype

```
int32 FMaterialCompiler::VectorComponent(int32 Vector,int32 Component)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372630"></a>

## FMaterialCompiler::BitfieldExtract

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 570 · prototype

```
int32 FMaterialCompiler::BitfieldExtract(int32 Value,int32 BitOffset,int32 BitCount)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372631"></a>

## FMaterialCompiler::AppendVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 571 · prototype

```
int32 FMaterialCompiler::AppendVector(int32 A,int32 B)
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372632"></a>

## FMaterialCompiler::TransformVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 572 · prototype

```
int32 FMaterialCompiler::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372633"></a>

## FMaterialCompiler::TransformPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 573 · prototype

```
int32 FMaterialCompiler::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372634"></a>

## FMaterialCompiler::TransformVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 574 · function

```
int32 FMaterialCompiler::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,int32 A)
```

AST · строки 574–578

```
576 Объявляет — FTransformParameters Parameters {};
577 Возвращает TransformVector(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1372635"></a>

## FMaterialCompiler::TransformPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 579 · function

```
int32 FMaterialCompiler::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,int32 A)
```

AST · строки 579–583

```
581 Объявляет — FTransformParameters Parameters {};
582 Возвращает TransformPosition(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1372636"></a>

## FMaterialCompiler::TransformNormalFromRequestedBasisToWorld

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 584 · prototype

```
int32 FMaterialCompiler::TransformNormalFromRequestedBasisToWorld(int32 NormalCodeChunk)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372637"></a>

## FMaterialCompiler::DynamicParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 586 · prototype

```
int32 FMaterialCompiler::DynamicParameter(FLinearColor & DefaultValue,uint32 ParameterIndex=0)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372638"></a>

## FMaterialCompiler::LightmapUVs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 587 · prototype

```
int32 FMaterialCompiler::LightmapUVs()
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372639"></a>

## FMaterialCompiler::PrecomputedAOMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 588 · prototype

```
int32 FMaterialCompiler::PrecomputedAOMask()
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372640"></a>

## FMaterialCompiler::GIReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 590 · prototype

```
int32 FMaterialCompiler::GIReplace(int32 Direct,int32 StaticIndirect,int32 DynamicIndirect)
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372641"></a>

## FMaterialCompiler::ShadowReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 591 · prototype

```
int32 FMaterialCompiler::ShadowReplace(int32 Default,int32 Shadow)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372642"></a>

## FMaterialCompiler::NaniteReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 592 · prototype

```
int32 FMaterialCompiler::NaniteReplace(int32 Default,int32 Nanite)
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372643"></a>

## FMaterialCompiler::MaterialCache

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 593 · prototype

```
int32 FMaterialCompiler::MaterialCache(int32 Default,int32 MaterialCache)
```

Явное объявление · строки 593–593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372644"></a>

## FMaterialCompiler::RayTracingQualitySwitchReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 594 · prototype

```
int32 FMaterialCompiler::RayTracingQualitySwitchReplace(int32 Normal,int32 RayTraced)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372645"></a>

## FMaterialCompiler::PathTracingQualitySwitchReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 595 · prototype

```
int32 FMaterialCompiler::PathTracingQualitySwitchReplace(int32 Normal,int32 PathTraced)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372646"></a>

## FMaterialCompiler::PathTracingRayTypeSwitch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 596 · prototype

```
int32 FMaterialCompiler::PathTracingRayTypeSwitch(int32 Main,int32 Shadow,int32 IndirectDiffuse,int32 IndirectSpecular,int32 IndirectVolume)
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372647"></a>

## FMaterialCompiler::LightmassReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 597 · prototype

```
int32 FMaterialCompiler::LightmassReplace(int32 Realtime,int32 Lightmass)
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372648"></a>

## FMaterialCompiler::ReflectionCapturePassSwitch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 598 · prototype

```
int32 FMaterialCompiler::ReflectionCapturePassSwitch(int32 Default,int32 Reflection)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372649"></a>

## FMaterialCompiler::ObjectOrientation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 600 · prototype

```
int32 FMaterialCompiler::ObjectOrientation()
```

Явное объявление · строки 600–600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372650"></a>

## FMaterialCompiler::RotateAboutAxis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 601 · prototype

```
int32 FMaterialCompiler::RotateAboutAxis(int32 NormalizedRotationAxisAndAngleIndex,int32 PositionOnAxisIndex,int32 PositionIndex)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372651"></a>

## FMaterialCompiler::TwoSidedSign

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 602 · prototype

```
int32 FMaterialCompiler::TwoSidedSign()
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372652"></a>

## FMaterialCompiler::VertexNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 603 · prototype

```
int32 FMaterialCompiler::VertexNormal()
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372653"></a>

## FMaterialCompiler::VertexTangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 604 · prototype

```
int32 FMaterialCompiler::VertexTangent()
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372654"></a>

## FMaterialCompiler::PixelNormalWS

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 605 · prototype

```
int32 FMaterialCompiler::PixelNormalWS()
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372655"></a>

## FMaterialCompiler::IsFirstPerson

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 606 · prototype

```
int32 FMaterialCompiler::IsFirstPerson()
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372656"></a>

## FMaterialCompiler::CustomExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 608 · prototype

```
int32 FMaterialCompiler::CustomExpression(class UMaterialExpressionCustom * Custom,int32 OutputIndex,TArray<int32> & CompiledInputs)
```

Явное объявление · строки 608–608

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372657"></a>

## FMaterialCompiler::CustomOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 609 · prototype

```
int32 FMaterialCompiler::CustomOutput(class UMaterialExpressionCustomOutput * Custom,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags=EMaterialCustomOutputFlags::None)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372658"></a>

## FMaterialCompiler::PushRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 611 · prototype

```
int32 FMaterialCompiler::PushRuntimeVirtualTextureOutput()
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372659"></a>

## FMaterialCompiler::PopRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 612 · prototype

```
int32 FMaterialCompiler::PopRuntimeVirtualTextureOutput(uint8 AttributeMask)
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372660"></a>

## FMaterialCompiler::IsInRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 613 · prototype

```
bool FMaterialCompiler::IsInRuntimeVirtualTextureOutput() const
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372661"></a>

## FMaterialCompiler::DDX

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 615 · prototype

```
int32 FMaterialCompiler::DDX(int32 X)
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372662"></a>

## FMaterialCompiler::DDY

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 616 · prototype

```
int32 FMaterialCompiler::DDY(int32 X)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372663"></a>

## FMaterialCompiler::PerInstanceRandom

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 618 · prototype

```
int32 FMaterialCompiler::PerInstanceRandom()
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372664"></a>

## FMaterialCompiler::PerInstanceFadeAmount

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 619 · prototype

```
int32 FMaterialCompiler::PerInstanceFadeAmount()
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372665"></a>

## FMaterialCompiler::PerInstanceCustomData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 620 · prototype

```
int32 FMaterialCompiler::PerInstanceCustomData(int32 DataIndex,int32 DefaultValueIndex)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372666"></a>

## FMaterialCompiler::PerInstanceCustomData3Vector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 621 · prototype

```
int32 FMaterialCompiler::PerInstanceCustomData3Vector(int32 DataIndex,int32 DefaultValueIndex)
```

Явное объявление · строки 621–621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372667"></a>

## FMaterialCompiler::AntialiasedTextureMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 622 · prototype

```
int32 FMaterialCompiler::AntialiasedTextureMask(int32 Tex,int32 UV,float Threshold,uint8 Channel)
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372668"></a>

## FMaterialCompiler::Sobol

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 624 · prototype

```
int32 FMaterialCompiler::Sobol(int32 Cell,int32 Index,int32 Seed)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372669"></a>

## FMaterialCompiler::TemporalSobol

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 625 · prototype

```
int32 FMaterialCompiler::TemporalSobol(int32 Index,int32 Seed)
```

Явное объявление · строки 625–625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372670"></a>

## FMaterialCompiler::Noise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 626 · prototype

```
int32 FMaterialCompiler::Noise(int32 Position,EPositionOrigin PositionOrigin,float Scale,int32 Quality,uint8 NoiseFunction,bool bTurbulence,int32 Levels,float OutputMin,float OutputMax,float LevelScale,int32 FilterWidth,bool bTiling,uint32 RepeatSize)
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372671"></a>

## FMaterialCompiler::VectorNoise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 627 · prototype

```
int32 FMaterialCompiler::VectorNoise(int32 Position,EPositionOrigin PositionOrigin,int32 Quality,uint8 NoiseFunction,bool bTiling,uint32 RepeatSize)
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372672"></a>

## FMaterialCompiler::ScalarBlueNoise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 628 · prototype

```
int32 FMaterialCompiler::ScalarBlueNoise()
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372673"></a>

## FMaterialCompiler::BlackBody

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 630 · prototype

```
int32 FMaterialCompiler::BlackBody(int32 Temp)
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372674"></a>

## FMaterialCompiler::DistanceToNearestSurface

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 631 · prototype

```
int32 FMaterialCompiler::DistanceToNearestSurface(int32 PositionArg,EPositionOrigin PositionOrigin)
```

Явное объявление · строки 631–631

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372675"></a>

## FMaterialCompiler::DistanceFieldGradient

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 632 · prototype

```
int32 FMaterialCompiler::DistanceFieldGradient(int32 PositionArg,EPositionOrigin PositionOrigin)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372676"></a>

## FMaterialCompiler::DistanceFieldApproxAO

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 633 · prototype

```
int32 FMaterialCompiler::DistanceFieldApproxAO(int32 PositionArg,EPositionOrigin PositionOrigin,int32 NormalArg,int32 BaseDistanceArg,int32 RadiusArg,uint32 NumSteps,float StepScale)
```

Явное объявление · строки 633–633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372677"></a>

## FMaterialCompiler::ProcessPhysicsField

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 634 · prototype

```
int32 FMaterialCompiler::ProcessPhysicsField(int32 PositionArg,EPositionOrigin PositionOrigin,const int32 OutputType,const int32 TargetIndex,const bool bSampleField)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372678"></a>

## FMaterialCompiler::DepthOfFieldFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 635 · prototype

```
int32 FMaterialCompiler::DepthOfFieldFunction(int32 Depth,int32 FunctionValueIndex)
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372679"></a>

## FMaterialCompiler::PostVolumeUserFlagTestFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 636 · prototype

```
int32 FMaterialCompiler::PostVolumeUserFlagTestFunction(int32 Input)
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372680"></a>

## FMaterialCompiler::AtmosphericFogColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 637 · prototype

```
int32 FMaterialCompiler::AtmosphericFogColor(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

Явное объявление · строки 637–637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372681"></a>

## FMaterialCompiler::RotateScaleOffsetTexCoords

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 638 · prototype

```
int32 FMaterialCompiler::RotateScaleOffsetTexCoords(int32 TexCoordCodeIndex,int32 RotationScale,int32 Offset)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372682"></a>

## FMaterialCompiler::SpeedTree

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 639 · prototype

```
int32 FMaterialCompiler::SpeedTree(int32 GeometryArg,int32 WindArg,int32 LODArg,float BillboardThreshold,bool bAccurateWindVelocities,bool bExtraBend,int32 ExtraBendArg)
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372683"></a>

## FMaterialCompiler::EyeAdaptation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 640 · prototype

```
int32 FMaterialCompiler::EyeAdaptation()
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372684"></a>

## FMaterialCompiler::EyeAdaptationInverse

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 641 · prototype

```
int32 FMaterialCompiler::EyeAdaptationInverse(int32 LightValueArg,int32 AlphaArg)
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372685"></a>

## FMaterialCompiler::AtmosphericLightVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 642 · prototype

```
int32 FMaterialCompiler::AtmosphericLightVector()
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372686"></a>

## FMaterialCompiler::AtmosphericLightColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 643 · prototype

```
int32 FMaterialCompiler::AtmosphericLightColor()
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372687"></a>

## FMaterialCompiler::SkyAtmosphereLightIlluminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 645 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereLightIlluminance(int32 WorldPosition,EPositionOrigin PositionOrigin,int32 LightIndex)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372688"></a>

## FMaterialCompiler::SkyAtmosphereLightIlluminanceOnGround

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 646 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereLightIlluminanceOnGround(int32 LightIndex)
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372689"></a>

## FMaterialCompiler::SkyAtmosphereLightDirection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 647 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereLightDirection(int32 LightIndex)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372690"></a>

## FMaterialCompiler::SkyAtmosphereLightDiskLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 648 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereLightDiskLuminance(int32 LightIndex,int32 OverrideAtmosphereLightDiscCosHalfApexAngle)
```

Явное объявление · строки 648–648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372691"></a>

## FMaterialCompiler::SkyAtmosphereViewLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 649 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereViewLuminance(int32 WorldDirectionOverrideCodeChunk)
```

Явное объявление · строки 649–649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372692"></a>

## FMaterialCompiler::SkyAtmosphereAerialPerspective

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 650 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereAerialPerspective(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372693"></a>

## FMaterialCompiler::SkyAtmosphereDistantLightScatteredLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 651 · prototype

```
int32 FMaterialCompiler::SkyAtmosphereDistantLightScatteredLuminance()
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372694"></a>

## FMaterialCompiler::SkyLightEnvMapSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 652 · prototype

```
int32 FMaterialCompiler::SkyLightEnvMapSample(int32 DirectionCodeChunk,int32 RoughnessCodeChunk)
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372695"></a>

## FMaterialCompiler::MainDirectionalLightIlluminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 653 · prototype

```
int32 FMaterialCompiler::MainDirectionalLightIlluminance()
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372696"></a>

## FMaterialCompiler::MainDirectionalLightDirection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 654 · prototype

```
int32 FMaterialCompiler::MainDirectionalLightDirection()
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372697"></a>

## FMaterialCompiler::GetCloudSampleAltitude

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 656 · prototype

```
int32 FMaterialCompiler::GetCloudSampleAltitude()
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372698"></a>

## FMaterialCompiler::GetCloudSampleAltitudeInLayer

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 657 · prototype

```
int32 FMaterialCompiler::GetCloudSampleAltitudeInLayer()
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372699"></a>

## FMaterialCompiler::GetCloudSampleNormAltitudeInLayer

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 658 · prototype

```
int32 FMaterialCompiler::GetCloudSampleNormAltitudeInLayer()
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372700"></a>

## FMaterialCompiler::GetCloudSampleShadowSampleDistance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 659 · prototype

```
int32 FMaterialCompiler::GetCloudSampleShadowSampleDistance()
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372701"></a>

## FMaterialCompiler::GetVolumeSampleConservativeDensity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 660 · prototype

```
int32 FMaterialCompiler::GetVolumeSampleConservativeDensity()
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372702"></a>

## FMaterialCompiler::GetCloudEmptySpaceSkippingSphereCenterWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 662 · prototype

```
int32 FMaterialCompiler::GetCloudEmptySpaceSkippingSphereCenterWorldPosition()
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372703"></a>

## FMaterialCompiler::GetCloudEmptySpaceSkippingSphereRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 663 · prototype

```
int32 FMaterialCompiler::GetCloudEmptySpaceSkippingSphereRadius()
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372704"></a>

## FMaterialCompiler::GetHairUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 665 · prototype

```
int32 FMaterialCompiler::GetHairUV()
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372705"></a>

## FMaterialCompiler::GetHairDimensions

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 666 · prototype

```
int32 FMaterialCompiler::GetHairDimensions()
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372706"></a>

## FMaterialCompiler::GetHairSeed

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 667 · prototype

```
int32 FMaterialCompiler::GetHairSeed()
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372707"></a>

## FMaterialCompiler::GetHairClumpID

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 668 · prototype

```
int32 FMaterialCompiler::GetHairClumpID()
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372708"></a>

## FMaterialCompiler::GetHairTangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 669 · prototype

```
int32 FMaterialCompiler::GetHairTangent(bool bUseTangentSpace)
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372709"></a>

## FMaterialCompiler::GetHairRootUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 670 · prototype

```
int32 FMaterialCompiler::GetHairRootUV()
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372710"></a>

## FMaterialCompiler::GetHairBaseColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 671 · prototype

```
int32 FMaterialCompiler::GetHairBaseColor()
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372711"></a>

## FMaterialCompiler::GetHairRoughness

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 672 · prototype

```
int32 FMaterialCompiler::GetHairRoughness()
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372712"></a>

## FMaterialCompiler::GetHairAO

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 673 · prototype

```
int32 FMaterialCompiler::GetHairAO()
```

Явное объявление · строки 673–673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372713"></a>

## FMaterialCompiler::GetHairDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 674 · prototype

```
int32 FMaterialCompiler::GetHairDepth()
```

Явное объявление · строки 674–674

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372714"></a>

## FMaterialCompiler::GetHairCoverage

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 675 · prototype

```
int32 FMaterialCompiler::GetHairCoverage()
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372715"></a>

## FMaterialCompiler::GetHairAuxilaryData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 676 · prototype

```
int32 FMaterialCompiler::GetHairAuxilaryData()
```

Явное объявление · строки 676–676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372716"></a>

## FMaterialCompiler::GetHairAtlasUVs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 677 · prototype

```
int32 FMaterialCompiler::GetHairAtlasUVs()
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372717"></a>

## FMaterialCompiler::GetHairGroupIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 678 · prototype

```
int32 FMaterialCompiler::GetHairGroupIndex()
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372718"></a>

## FMaterialCompiler::GetHairColorFromMelanin

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 679 · prototype

```
int32 FMaterialCompiler::GetHairColorFromMelanin(int32 Melanin,int32 Redness,int32 DyeColor)
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372719"></a>

## FMaterialCompiler::CustomPrimitiveData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 680 · prototype

```
int32 FMaterialCompiler::CustomPrimitiveData(int32 OutputIndex,EMaterialValueType Type)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372720"></a>

## FMaterialCompiler::ShadingModel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 681 · prototype

```
int32 FMaterialCompiler::ShadingModel(EMaterialShadingModel InSelectedShadingModel)
```

Явное объявление · строки 681–681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372721"></a>

## FMaterialCompiler::DefaultMaterialAttributes

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 684 · prototype

```
int32 FMaterialCompiler::DefaultMaterialAttributes()
```

Явное объявление · строки 684–684

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372722"></a>

## FMaterialCompiler::SetMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 685 · prototype

```
int32 FMaterialCompiler::SetMaterialAttribute(int32 MaterialAttributes,int32 Value,const FGuid & AttributeID)
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372723"></a>

## FMaterialCompiler::BeginScope

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 688 · prototype

```
int32 FMaterialCompiler::BeginScope()
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372724"></a>

## FMaterialCompiler::BeginScope_If

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 689 · prototype

```
int32 FMaterialCompiler::BeginScope_If(int32 Condition)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372725"></a>

## FMaterialCompiler::BeginScope_Else

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 690 · prototype

```
int32 FMaterialCompiler::BeginScope_Else()
```

Явное объявление · строки 690–690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372726"></a>

## FMaterialCompiler::BeginScope_For

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 691 · prototype

```
int32 FMaterialCompiler::BeginScope_For(const UMaterialExpression * Expression,int32 StartIndex,int32 EndIndex,int32 IndexStep)
```

Явное объявление · строки 691–691

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372727"></a>

## FMaterialCompiler::EndScope

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 692 · prototype

```
int32 FMaterialCompiler::EndScope()
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372728"></a>

## FMaterialCompiler::ForLoopIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 693 · prototype

```
int32 FMaterialCompiler::ForLoopIndex(const UMaterialExpression * Expression)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372729"></a>

## FMaterialCompiler::ReturnMaterialAttributes

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 694 · prototype

```
int32 FMaterialCompiler::ReturnMaterialAttributes(int32 MaterialAttributes)
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372730"></a>

## FMaterialCompiler::SetLocal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 695 · prototype

```
int32 FMaterialCompiler::SetLocal(const FName & LocalName,int32 Value)
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372731"></a>

## FMaterialCompiler::GetLocal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 696 · prototype

```
int32 FMaterialCompiler::GetLocal(const FName & LocalName)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372732"></a>

## FMaterialCompiler::NeuralOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 699 · prototype

```
int32 FMaterialCompiler::NeuralOutput(int32 ViewportUV,uint32 NeuralIndexType)
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372733"></a>

## FMaterialCompiler::SubstrateCreateAndRegisterNullMaterial

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 702 · prototype

```
int32 FMaterialCompiler::SubstrateCreateAndRegisterNullMaterial()
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372734"></a>

## FMaterialCompiler::SubstrateSlabBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 703 · prototype

```
int32 FMaterialCompiler::SubstrateSlabBSDF(int32 DiffuseAlbedo,int32 F0,int32 F90,int32 Roughness,int32 Anisotropy,int32 SSSProfileId,int32 SSSMFP,int32 SSSMFPScale,int32 SSSPhaseAniso,int32 SSSType,int32 EmissiveColor,int32 SecondRoughness,int32 SecondRoughnessWeight,int32 SecondRoughnessAsSimpleClearCoat,int32 ClearCoatBottomNormal,int32 FuzzAmount,int32 FuzzColor,int32 FuzzRoughness,int32 Thickness,int32 GlintValue,int32 GlintUV,int32 SpecularProfileId,bool bIsAtTheBottomOfTopology,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372735"></a>

## FMaterialCompiler::SubstrateConversionFromLegacy

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 716 · prototype

```
int32 FMaterialCompiler::SubstrateConversionFromLegacy(bool bHasDynamicShadingModels,int32 BaseColor,int32 Specular,int32 Metallic,int32 Roughness,int32 Anisotropy,int32 SubSurfaceColor,int32 SubSurfaceProfileId,int32 ClearCoat,int32 ClearCoatRoughness,int32 EmissiveColor,int32 Opacity,int32 ThinTranslucentTransmittanceColor,int32 ThinTranslucentSurfaceCoverage,int32 WaterScatteringCoefficients,int32 WaterAbsorptionCoefficients,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 ShadingModel,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,int32 ClearCoat_Normal,int32 ClearCoat_Tangent,const FString & ClearCoat_SharedLocalBasisIndexMacro,int32 CustomTangent_Tangent,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372736"></a>

## FMaterialCompiler::SubstrateVolumetricFogCloudBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 732 · prototype

```
int32 FMaterialCompiler::SubstrateVolumetricFogCloudBSDF(int32 Albedo,int32 Extinction,int32 EmissiveColor,int32 AmbientOcclusion,bool bEmissiveOnly)
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372737"></a>

## FMaterialCompiler::SubstrateUnlitBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 733 · prototype

```
int32 FMaterialCompiler::SubstrateUnlitBSDF(int32 EmissiveColor,int32 TransmittanceColor,int32 Normal,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 733–733

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372738"></a>

## FMaterialCompiler::SubstrateUIBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 734 · prototype

```
int32 FMaterialCompiler::SubstrateUIBSDF(int32 EmissiveColor,int32 Opacity,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372739"></a>

## FMaterialCompiler::SubstrateHairBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 735 · prototype

```
int32 FMaterialCompiler::SubstrateHairBSDF(int32 BaseColor,int32 Scatter,int32 Specular,int32 Roughness,int32 Backlit,int32 EmissiveColor,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 735–735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372740"></a>

## FMaterialCompiler::SubstrateEyeBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 736 · prototype

```
int32 FMaterialCompiler::SubstrateEyeBSDF(int32 DiffuseAlbedo,int32 Roughness,int32 IrisMask,int32 IrisDistance,int32 IrisNormal,int32 IrisPlaneNormal,int32 SSSProfileId,int32 EmissiveColor,int32 CorneaNormal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372741"></a>

## FMaterialCompiler::SubstrateSingleLayerWaterBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 737 · prototype

```
int32 FMaterialCompiler::SubstrateSingleLayerWaterBSDF(int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 TopMaterialOpacity,int32 WaterAlbedo,int32 WaterExtinction,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 Normal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372742"></a>

## FMaterialCompiler::SubstrateToonBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 740 · prototype

```
int32 FMaterialCompiler::SubstrateToonBSDF(int32 ToonProfileId,int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 Normal,int32 PatternUVs,int32 Anisotropy,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372743"></a>

## FMaterialCompiler::SubstrateHorizontalMixing

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 747 · prototype

```
int32 FMaterialCompiler::SubstrateHorizontalMixing(int32 Background,int32 Foreground,int32 Mix,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372744"></a>

## FMaterialCompiler::SubstrateHorizontalMixingParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 748 · prototype

```
int32 FMaterialCompiler::SubstrateHorizontalMixingParameterBlending(int32 Background,int32 Foreground,int32 HorizontalMixCodeChunk,int32 NormalMixCodeChunk,const FString & SharedLocalBasisIndexMacro,int32 BackgroundBSDFNormalCodeChunk,int32 ForegroundBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 748–748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372745"></a>

## FMaterialCompiler::SubstrateVerticalLayering

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 749 · prototype

```
int32 FMaterialCompiler::SubstrateVerticalLayering(int32 Top,int32 Base,int32 Thickness,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372746"></a>

## FMaterialCompiler::SubstrateVerticalLayeringParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 750 · prototype

```
int32 FMaterialCompiler::SubstrateVerticalLayeringParameterBlending(int32 Top,int32 Base,int32 Thickness,const FString & SharedLocalBasisIndexMacro,int32 TopBSDFNormalCodeChunk,int32 BaseBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 750–750

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372747"></a>

## FMaterialCompiler::SubstrateAdd

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 751 · prototype

```
int32 FMaterialCompiler::SubstrateAdd(int32 A,int32 B,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Явное объявление · строки 751–751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372748"></a>

## FMaterialCompiler::SubstrateAddParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 752 · prototype

```
int32 FMaterialCompiler::SubstrateAddParameterBlending(int32 A,int32 B,int32 AMixWeight,const FString & SharedLocalBasisIndexMacro,int32 ABSDFNormalCodeChunk,int32 BBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 752–752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372749"></a>

## FMaterialCompiler::SubstrateWeight

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 753 · prototype

```
int32 FMaterialCompiler::SubstrateWeight(int32 A,int32 Weight,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372750"></a>

## FMaterialCompiler::SubstrateWeightParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 754 · prototype

```
int32 FMaterialCompiler::SubstrateWeightParameterBlending(int32 A,int32 Weight,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372751"></a>

## FMaterialCompiler::SubstrateSelectParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 755 · prototype

```
int32 FMaterialCompiler::SubstrateSelectParameterBlending(int32 A,int32 B,int32 SelectValue,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Явное объявление · строки 755–755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372752"></a>

## FMaterialCompiler::SubstrateTransmittanceToMFP

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 756 · prototype

```
int32 FMaterialCompiler::SubstrateTransmittanceToMFP(int32 TransmittanceColor,int32 DesiredThickness,int32 OutputIndex)
```

Явное объявление · строки 756–756

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372753"></a>

## FMaterialCompiler::SubstrateMetalnessToDiffuseAlbedoF0

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 757 · prototype

```
int32 FMaterialCompiler::SubstrateMetalnessToDiffuseAlbedoF0(int32 BaseColor,int32 Specular,int32 Metallic,int32 OutputIndex)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372754"></a>

## FMaterialCompiler::SubstrateHazinessToSecondaryRoughness

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 758 · prototype

```
int32 FMaterialCompiler::SubstrateHazinessToSecondaryRoughness(int32 BaseRoughness,int32 Haziness,int32 OutputIndex)
```

Явное объявление · строки 758–758

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372755"></a>

## FMaterialCompiler::SubstrateThinFilm

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 759 · prototype

```
int32 FMaterialCompiler::SubstrateThinFilm(int32 NormalCodeChunk,int32 SpecularColorCodeChunk,int32 EdgeSpecularColorCodeChunk,int32 ThicknessCodeChunk,int32 IORCodeChunk,int32 OutputIndex)
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372756"></a>

## FMaterialCompiler::SubstrateCompilePreview

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 760 · prototype

```
int32 FMaterialCompiler::SubstrateCompilePreview(int32 SubstrateDataCodeChunk)
```

Явное объявление · строки 760–760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372757"></a>

## FMaterialCompiler::SubstrateSkipsOpacityEvaluation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 765 · prototype

```
bool FMaterialCompiler::SubstrateSkipsOpacityEvaluation()
```

Явное объявление · строки 765–765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372758"></a>

## FMaterialCompiler::SubstrateTreeStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 770 · prototype

```
FGuid FMaterialCompiler::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372759"></a>

## FMaterialCompiler::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 775 · prototype

```
FGuid FMaterialCompiler::SubstrateTreeStackGetPathUniqueId()
```

Явное объявление · строки 775–775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372760"></a>

## FMaterialCompiler::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 779 · prototype

```
FGuid FMaterialCompiler::SubstrateTreeStackGetParentPathUniqueId()
```

Явное объявление · строки 779–779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372761"></a>

## FMaterialCompiler::SubstrateTreeStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 783 · prototype

```
void FMaterialCompiler::SubstrateTreeStackPop()
```

Явное объявление · строки 783–783

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372762"></a>

## FMaterialCompiler::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 788 · prototype

```
bool FMaterialCompiler::GetSubstrateTreeOutOfStackDepthOccurred()
```

Явное объявление · строки 788–788

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372763"></a>

## FMaterialCompiler::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 790 · prototype

```
int32 FMaterialCompiler::SubstrateThicknessStackGetThicknessIndex()
```

Явное объявление · строки 790–790

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372764"></a>

## FMaterialCompiler::SubstrateThicknessStackGetThicknessCode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 791 · prototype

```
int32 FMaterialCompiler::SubstrateThicknessStackGetThicknessCode(int32 Index)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372765"></a>

## FMaterialCompiler::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 792 · prototype

```
int32 FMaterialCompiler::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

Явное объявление · строки 792–792

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372766"></a>

## FMaterialCompiler::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 793 · prototype

```
int32 FMaterialCompiler::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372767"></a>

## FMaterialCompiler::SubstrateThicknessStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 794 · prototype

```
void FMaterialCompiler::SubstrateThicknessStackPop()
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372768"></a>

## FMaterialCompiler::GetSubstrateTranslatorData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 796 · prototype

```
struct:FSubstrateTranslatorDataInterface & FMaterialCompiler::GetSubstrateTranslatorData()
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372769"></a>

## FMaterialCompiler::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 801 · prototype

```
FSubstrateOperator & FMaterialCompiler::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending=false)
```

Явное объявление · строки 801–801

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372770"></a>

## FMaterialCompiler::SubstrateCompilationGetOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 805 · prototype

```
FSubstrateOperator & FMaterialCompiler::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372771"></a>

## FMaterialCompiler::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 809 · prototype

```
FSubstrateOperator * FMaterialCompiler::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372772"></a>

## FMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 811 · prototype

```
FSubstrateRegisteredSharedLocalBasis FMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk)
```

Явное объявление · строки 811–811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372773"></a>

## FMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 812 · prototype

```
FSubstrateRegisteredSharedLocalBasis FMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk,int32 TangentCodeChunk)
```

Явное объявление · строки 812–812

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372774"></a>

## FMaterialCompiler::GetSubstrateSharedLocalBasisIndexMacro

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 813 · prototype

```
FString FMaterialCompiler::GetSubstrateSharedLocalBasisIndexMacro(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis)
```

Явное объявление · строки 813–813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372775"></a>

## FMaterialCompiler::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 814 · prototype

```
int32 FMaterialCompiler::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 ACodeChunk,int32 BCodeChunk)
```

Явное объявление · строки 814–814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372776"></a>

## FMaterialCompiler::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 815 · prototype

```
int32 FMaterialCompiler::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 TopCodeChunk)
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372777"></a>

## FMaterialCompiler::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 816 · prototype

```
int32 FMaterialCompiler::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 BackgroundCodeChunk,int32 ForegroundCodeChunk,int32 HorizontalMixCodeChunk)
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372778"></a>

## FMaterialCompiler::SceneDepthWithoutWater

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 819 · prototype

```
int32 FMaterialCompiler::SceneDepthWithoutWater(int32 Offset,int32 ViewportUV,bool bUseOffset,float FallbackDepth)
```

Явное объявление · строки 819–819

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372779"></a>

## FMaterialCompiler::MapARPassthroughCameraUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 821 · prototype

```
int32 FMaterialCompiler::MapARPassthroughCameraUV(int32 UV)
```

Явное объявление · строки 821–821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1372780"></a>

## FMaterialCompiler::IsCurrentlyCompilingForPreviousFrame

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 824 · function

```
bool FMaterialCompiler::IsCurrentlyCompilingForPreviousFrame() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 824–824

```
824 Возвращает false
```

<a id="sym-1372781"></a>

## FMaterialCompiler::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 825 · function

```
bool FMaterialCompiler::IsDevelopmentFeatureEnabled(const FName & FeatureName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 825–825

```
825 Возвращает true
```

<a id="sym-1372782"></a>

## FMaterialCompiler::EnableValidationMode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 828 · function

```
void FMaterialCompiler::EnableValidationMode(bool bEnable)
```

Выполняет присваивание bIsValidating из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 828–828

```
828 Записывает в bIsValidating значение bEnable
```

<a id="sym-1372783"></a>

## FMaterialCompiler::IsValidating

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 829 · function

```
bool FMaterialCompiler::IsValidating() const
```

AST · строки 829–829

```
829 Возвращает bIsValidating
```

<a id="sym-1372784"></a>

## FProxyMaterialCompiler::FProxyMaterialCompiler

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 849 · function

```
FProxyMaterialCompiler::FProxyMaterialCompiler(FMaterialCompiler * InCompiler)
```

AST · строки 849–851

```
849 Инициализирует — : Compiler(InCompiler)
851 Пустое тело функции.
```

<a id="sym-1372785"></a>

## FProxyMaterialCompiler::ShouldStopTranslating

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 855 · function

```
bool FProxyMaterialCompiler::ShouldStopTranslating() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 855–855

```
855 Возвращает false
```

<a id="sym-1372786"></a>

## FProxyMaterialCompiler::GetMaterialShadingModels

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 856 · function

```
FMaterialShadingModelField FProxyMaterialCompiler::GetMaterialShadingModels() const
```

Возвращает результат Compiler->GetMaterialShadingModels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–856

```
856 Возвращает Compiler->GetMaterialShadingModels()
```

<a id="sym-1372787"></a>

## FProxyMaterialCompiler::GetCompiledShadingModels

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 857 · function

```
FMaterialShadingModelField FProxyMaterialCompiler::GetCompiledShadingModels() const
```

Возвращает результат Compiler->GetCompiledShadingModels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает Compiler->GetCompiledShadingModels()
```

<a id="sym-1372788"></a>

## FProxyMaterialCompiler::GetParameterType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 858 · function

```
EMaterialValueType FProxyMaterialCompiler::GetParameterType(int32 Index) const
```

Возвращает результат Compiler->GetParameterType с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает Compiler->GetParameterType(Index)
```

<a id="sym-1372789"></a>

## FProxyMaterialCompiler::GetParameterUniformExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 859 · function

```
FMaterialUniformExpression * FProxyMaterialCompiler::GetParameterUniformExpression(int32 Index) const
```

Возвращает результат Compiler->GetParameterUniformExpression с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает Compiler->GetParameterUniformExpression(Index)
```

<a id="sym-1372790"></a>

## FProxyMaterialCompiler::GetTextureForExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 860 · function

```
bool FProxyMaterialCompiler::GetTextureForExpression(int32 Index,int32 & OutTextureIndex,EMaterialSamplerType & OutSamplerType,TOptional<FName> & OutParameterName) const
```

Возвращает результат Compiler->GetTextureForExpression с аргументами Index, OutTextureIndex, OutSamplerType, OutParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–860

```
860 Возвращает Compiler->GetTextureForExpression(Index, OutTextureIndex, OutSamplerType, OutParameterName)
```

<a id="sym-1372791"></a>

## FProxyMaterialCompiler::GetTextureCollectionForExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 861 · function

```
bool FProxyMaterialCompiler::GetTextureCollectionForExpression(int32 Index,int32 & OutTextureCollectionIndex,TOptional<FName> & OutParameterName) const
```

Возвращает результат Compiler->GetTextureCollectionForExpression с аргументами Index, OutTextureCollectionIndex, OutParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–861

```
861 Возвращает Compiler->GetTextureCollectionForExpression(Index, OutTextureCollectionIndex, OutParameterName)
```

<a id="sym-1372792"></a>

## FProxyMaterialCompiler::SetMaterialProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 862 · function

```
void FProxyMaterialCompiler::SetMaterialProperty(EMaterialProperty InProperty,EShaderFrequency OverrideShaderFrequency,bool bUsePreviousFrameTime)
```

Передаёт управление Compiler->SetMaterialProperty с аргументами InProperty, OverrideShaderFrequency, bUsePreviousFrameTime. Сам вызов записан как отдельная инструкция.

AST · строки 862–862

```
862 Вызывает Compiler->SetMaterialProperty(InProperty, OverrideShaderFrequency, bUsePreviousFrameTime)
```

<a id="sym-1372793"></a>

## FProxyMaterialCompiler::PushMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 863 · function

```
void FProxyMaterialCompiler::PushMaterialAttribute(const FGuid & InAttributeID)
```

Передаёт управление Compiler->PushMaterialAttribute с аргументами InAttributeID. Сам вызов записан как отдельная инструкция.

AST · строки 863–863

```
863 Вызывает Compiler->PushMaterialAttribute(InAttributeID)
```

<a id="sym-1372794"></a>

## FProxyMaterialCompiler::PopMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 864 · function

```
FGuid FProxyMaterialCompiler::PopMaterialAttribute()
```

Возвращает результат Compiler->PopMaterialAttribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–864

```
864 Возвращает Compiler->PopMaterialAttribute()
```

<a id="sym-1372795"></a>

## FProxyMaterialCompiler::GetMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 865 · function

```
const FGuid FProxyMaterialCompiler::GetMaterialAttribute()
```

Возвращает результат Compiler->GetMaterialAttribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–865

```
865 Возвращает Compiler->GetMaterialAttribute()
```

<a id="sym-1372796"></a>

## FProxyMaterialCompiler::SetBaseMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 866 · function

```
void FProxyMaterialCompiler::SetBaseMaterialAttribute(const FGuid & InAttributeID)
```

Передаёт управление Compiler->SetBaseMaterialAttribute с аргументами InAttributeID. Сам вызов записан как отдельная инструкция.

AST · строки 866–866

```
866 Вызывает Compiler->SetBaseMaterialAttribute(InAttributeID)
```

<a id="sym-1372797"></a>

## FProxyMaterialCompiler::GetTopCustomOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 868 · function

```
UMaterialExpressionCustomOutput * FProxyMaterialCompiler::GetTopCustomOutput()
```

Возвращает результат Compiler->GetTopCustomOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–868

```
868 Возвращает Compiler->GetTopCustomOutput()
```

<a id="sym-1372798"></a>

## FProxyMaterialCompiler::IsTangentSpaceNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 870 · function

```
bool FProxyMaterialCompiler::IsTangentSpaceNormal() const
```

Возвращает результат Compiler->IsTangentSpaceNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–870

```
870 Возвращает Compiler->IsTangentSpaceNormal()
```

<a id="sym-1372799"></a>

## FProxyMaterialCompiler::PushParameterOwner

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 872 · function

```
void FProxyMaterialCompiler::PushParameterOwner(const FMaterialParameterInfo & InOwnerInfo)
```

Передаёт управление Compiler->PushParameterOwner с аргументами InOwnerInfo. Сам вызов записан как отдельная инструкция.

AST · строки 872–872

```
872 Вызывает Compiler->PushParameterOwner(InOwnerInfo)
```

<a id="sym-1372800"></a>

## FProxyMaterialCompiler::PopParameterOwner

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 873 · function

```
FMaterialParameterInfo FProxyMaterialCompiler::PopParameterOwner()
```

Возвращает результат Compiler->PopParameterOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–873

```
873 Возвращает Compiler->PopParameterOwner()
```

<a id="sym-1372801"></a>

## FProxyMaterialCompiler::GetCurrentShaderFrequency

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 875 · function

```
EShaderFrequency FProxyMaterialCompiler::GetCurrentShaderFrequency() const
```

Возвращает результат Compiler->GetCurrentShaderFrequency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–875

```
875 Возвращает Compiler->GetCurrentShaderFrequency()
```

<a id="sym-1372802"></a>

## FProxyMaterialCompiler::Error

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 876 · function

```
int32 FProxyMaterialCompiler::Error(const TCHAR * Text)
```

Возвращает результат Compiler->Error с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает Compiler->Error(Text)
```

<a id="sym-1372803"></a>

## FProxyMaterialCompiler::AppendExpressionError

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 877 · function

```
void FProxyMaterialCompiler::AppendExpressionError(UMaterialExpression * Expression,const TCHAR * Text)
```

Возвращает результат Compiler->AppendExpressionError с аргументами Expression, Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–877

```
877 Возвращает Compiler->AppendExpressionError(Expression, Text)
```

<a id="sym-1372804"></a>

## FProxyMaterialCompiler::CallExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 879 · function

```
int32 FProxyMaterialCompiler::CallExpression(FMaterialExpressionKey ExpressionKey,FMaterialCompiler * InCompiler)
```

Возвращает результат Compiler->CallExpression с аргументами ExpressionKey, InCompiler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает Compiler->CallExpression(ExpressionKey, InCompiler)
```

<a id="sym-1372805"></a>

## FProxyMaterialCompiler::CallExpressionExec

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 881 · function

```
int32 FProxyMaterialCompiler::CallExpressionExec(UMaterialExpression * Expression)
```

Возвращает результат Compiler->CallExpressionExec с аргументами Expression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает Compiler->CallExpressionExec(Expression)
```

<a id="sym-1372806"></a>

## FProxyMaterialCompiler::PushFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 883 · function

```
void FProxyMaterialCompiler::PushFunction(FMaterialFunctionCompileState * FunctionState)
```

Передаёт управление Compiler->PushFunction с аргументами FunctionState. Сам вызов записан как отдельная инструкция.

AST · строки 883–883

```
883 Вызывает Compiler->PushFunction(FunctionState)
```

<a id="sym-1372807"></a>

## FProxyMaterialCompiler::PopFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 884 · function

```
FMaterialFunctionCompileState * FProxyMaterialCompiler::PopFunction()
```

Возвращает результат Compiler->PopFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–884

```
884 Возвращает Compiler->PopFunction()
```

<a id="sym-1372808"></a>

## FProxyMaterialCompiler::GetCurrentFunctionStackDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 885 · function

```
int32 FProxyMaterialCompiler::GetCurrentFunctionStackDepth()
```

Возвращает результат Compiler->GetCurrentFunctionStackDepth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает Compiler->GetCurrentFunctionStackDepth()
```

<a id="sym-1372809"></a>

## FProxyMaterialCompiler::GetType

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 887 · function

```
EMaterialValueType FProxyMaterialCompiler::GetType(int32 Code)
```

Возвращает результат Compiler->GetType с аргументами Code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–887

```
887 Возвращает Compiler->GetType(Code)
```

<a id="sym-1372810"></a>

## FProxyMaterialCompiler::GetQualityLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 888 · function

```
EMaterialQualityLevel::Type FProxyMaterialCompiler::GetQualityLevel()
```

Возвращает результат Compiler->GetQualityLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает Compiler->GetQualityLevel()
```

<a id="sym-1372811"></a>

## FProxyMaterialCompiler::GetFeatureLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 889 · function

```
ERHIFeatureLevel::Type FProxyMaterialCompiler::GetFeatureLevel()
```

Возвращает результат Compiler->GetFeatureLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–889

```
889 Возвращает Compiler->GetFeatureLevel()
```

<a id="sym-1372812"></a>

## FProxyMaterialCompiler::GetShaderPlatform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 890 · function

```
EShaderPlatform FProxyMaterialCompiler::GetShaderPlatform()
```

Возвращает результат Compiler->GetShaderPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает Compiler->GetShaderPlatform()
```

<a id="sym-1372813"></a>

## FProxyMaterialCompiler::GetTargetPlatform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 891 · function

```
const ITargetPlatform * FProxyMaterialCompiler::GetTargetPlatform() const
```

Возвращает результат Compiler->GetTargetPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает Compiler->GetTargetPlatform()
```

<a id="sym-1372814"></a>

## FProxyMaterialCompiler::IsMaterialPropertyUsed

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 892 · function

```
bool FProxyMaterialCompiler::IsMaterialPropertyUsed(EMaterialProperty Property,int32 CodeChunkIdx) const
```

Возвращает результат Compiler->IsMaterialPropertyUsed с аргументами Property, CodeChunkIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–892

```
892 Возвращает Compiler->IsMaterialPropertyUsed(Property, CodeChunkIdx)
```

<a id="sym-1372815"></a>

## FProxyMaterialCompiler::ValidCast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 893 · function

```
int32 FProxyMaterialCompiler::ValidCast(int32 Code,EMaterialValueType DestType)
```

Возвращает результат Compiler->ValidCast с аргументами Code, DestType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–893

```
893 Возвращает Compiler->ValidCast(Code, DestType)
```

<a id="sym-1372816"></a>

## FProxyMaterialCompiler::ForceCast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 894 · function

```
int32 FProxyMaterialCompiler::ForceCast(int32 Code,EMaterialValueType DestType,uint32 ForceCastFlags=0)
```

Возвращает результат Compiler->ForceCast с аргументами Code, DestType, ForceCastFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–894

```
894 Возвращает Compiler->ForceCast(Code, DestType, ForceCastFlags)
```

<a id="sym-1372817"></a>

## FProxyMaterialCompiler::CastShadingModelToFloat

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 895 · function

```
int32 FProxyMaterialCompiler::CastShadingModelToFloat(int32 Code)
```

Возвращает результат Compiler->CastShadingModelToFloat с аргументами Code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–895

```
895 Возвращает Compiler->CastShadingModelToFloat(Code)
```

<a id="sym-1372818"></a>

## FProxyMaterialCompiler::TruncateLWC

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 896 · function

```
int32 FProxyMaterialCompiler::TruncateLWC(int32 Code)
```

Возвращает результат Compiler->TruncateLWC с аргументами Code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–896

```
896 Возвращает Compiler->TruncateLWC(Code)
```

<a id="sym-1372819"></a>

## FProxyMaterialCompiler::AccessCollectionParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 898 · function

```
int32 FProxyMaterialCompiler::AccessCollectionParameter(UMaterialParameterCollection * ParameterCollection,int32 ParameterIndex,int32 ComponentIndex)
```

Возвращает результат Compiler->AccessCollectionParameter с аргументами ParameterCollection, ParameterIndex, ComponentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–898

```
898 Возвращает Compiler->AccessCollectionParameter(ParameterCollection, ParameterIndex, ComponentIndex)
```

<a id="sym-1372820"></a>

## FProxyMaterialCompiler::CollectionTransform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 899 · function

```
int32 FProxyMaterialCompiler::CollectionTransform(int32 InputIndex,const TStaticArray<int32,5> & CollectionParameters,EParameterCollectionTransformType TransformType)
```

Возвращает результат Compiler->CollectionTransform с аргументами InputIndex, CollectionParameters, TransformType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–899

```
899 Возвращает Compiler->CollectionTransform(InputIndex, CollectionParameters, TransformType)
```

<a id="sym-1372821"></a>

## FProxyMaterialCompiler::NumericParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 901 · function

```
int32 FProxyMaterialCompiler::NumericParameter(EMaterialParameterType ParameterType,FName ParameterName,const UE::Shader::FValue & DefaultValue)
```

Возвращает результат Compiler->NumericParameter с аргументами ParameterType, ParameterName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–901

```
901 Возвращает Compiler->NumericParameter(ParameterType, ParameterName, DefaultValue)
```

<a id="sym-1372822"></a>

## FProxyMaterialCompiler::Constant

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 903 · function

```
int32 FProxyMaterialCompiler::Constant(float X)
```

Возвращает результат Compiler->Constant с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–903

```
903 Возвращает Compiler->Constant(X)
```

<a id="sym-1372823"></a>

## FProxyMaterialCompiler::Constant2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 904 · function

```
int32 FProxyMaterialCompiler::Constant2(float X,float Y)
```

Возвращает результат Compiler->Constant2 с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–904

```
904 Возвращает Compiler->Constant2(X, Y)
```

<a id="sym-1372824"></a>

## FProxyMaterialCompiler::Constant3

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 905 · function

```
int32 FProxyMaterialCompiler::Constant3(float X,float Y,float Z)
```

Возвращает результат Compiler->Constant3 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–905

```
905 Возвращает Compiler->Constant3(X, Y, Z)
```

<a id="sym-1372825"></a>

## FProxyMaterialCompiler::Constant4

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 906 · function

```
int32 FProxyMaterialCompiler::Constant4(float X,float Y,float Z,float W)
```

Возвращает результат Compiler->Constant4 с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает Compiler->Constant4(X, Y, Z, W)
```

<a id="sym-1372826"></a>

## FProxyMaterialCompiler::GenericConstant

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 907 · function

```
int32 FProxyMaterialCompiler::GenericConstant(const UE::Shader::FValue & Value)
```

Возвращает результат Compiler->GenericConstant с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–907

```
907 Возвращает Compiler->GenericConstant(Value)
```

<a id="sym-1372827"></a>

## FProxyMaterialCompiler::ViewProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 909 · function

```
int32 FProxyMaterialCompiler::ViewProperty(EMaterialExposedViewProperty Property,bool InvProperty)
```

Возвращает результат Compiler->ViewProperty с аргументами Property, InvProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает Compiler->ViewProperty(Property, InvProperty)
```

<a id="sym-1372828"></a>

## FProxyMaterialCompiler::IsOrthographic

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 910 · function

```
int32 FProxyMaterialCompiler::IsOrthographic()
```

Возвращает результат Compiler->IsOrthographic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–910

```
910 Возвращает Compiler->IsOrthographic()
```

<a id="sym-1372829"></a>

## FProxyMaterialCompiler::GameTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 912 · function

```
int32 FProxyMaterialCompiler::GameTime(bool bPeriodic,float Period)
```

Возвращает результат Compiler->GameTime с аргументами bPeriodic, Period. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–912

```
912 Возвращает Compiler->GameTime(bPeriodic, Period)
```

<a id="sym-1372830"></a>

## FProxyMaterialCompiler::RealTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 913 · function

```
int32 FProxyMaterialCompiler::RealTime(bool bPeriodic,float Period)
```

Возвращает результат Compiler->RealTime с аргументами bPeriodic, Period. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–913

```
913 Возвращает Compiler->RealTime(bPeriodic, Period)
```

<a id="sym-1372831"></a>

## FProxyMaterialCompiler::DeltaTime

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 914 · function

```
int32 FProxyMaterialCompiler::DeltaTime()
```

Возвращает результат Compiler->DeltaTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–914

```
914 Возвращает Compiler->DeltaTime()
```

<a id="sym-1372832"></a>

## FProxyMaterialCompiler::PeriodicHint

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 916 · function

```
int32 FProxyMaterialCompiler::PeriodicHint(int32 PeriodicCode)
```

Возвращает результат Compiler->PeriodicHint с аргументами PeriodicCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–916

```
916 Возвращает Compiler->PeriodicHint(PeriodicCode)
```

<a id="sym-1372833"></a>

## FProxyMaterialCompiler::Sine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 918 · function

```
int32 FProxyMaterialCompiler::Sine(int32 X)
```

Возвращает результат Compiler->Sine с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–918

```
918 Возвращает Compiler->Sine(X)
```

<a id="sym-1372834"></a>

## FProxyMaterialCompiler::Cosine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 919 · function

```
int32 FProxyMaterialCompiler::Cosine(int32 X)
```

Возвращает результат Compiler->Cosine с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–919

```
919 Возвращает Compiler->Cosine(X)
```

<a id="sym-1372835"></a>

## FProxyMaterialCompiler::Tangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 920 · function

```
int32 FProxyMaterialCompiler::Tangent(int32 X)
```

Возвращает результат Compiler->Tangent с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–920

```
920 Возвращает Compiler->Tangent(X)
```

<a id="sym-1372836"></a>

## FProxyMaterialCompiler::Arcsine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 921 · function

```
int32 FProxyMaterialCompiler::Arcsine(int32 X)
```

Возвращает результат Compiler->Arcsine с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–921

```
921 Возвращает Compiler->Arcsine(X)
```

<a id="sym-1372837"></a>

## FProxyMaterialCompiler::ArcsineFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 922 · function

```
int32 FProxyMaterialCompiler::ArcsineFast(int32 X)
```

Возвращает результат Compiler->ArcsineFast с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–922

```
922 Возвращает Compiler->ArcsineFast(X)
```

<a id="sym-1372838"></a>

## FProxyMaterialCompiler::Arccosine

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 923 · function

```
int32 FProxyMaterialCompiler::Arccosine(int32 X)
```

Возвращает результат Compiler->Arccosine с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–923

```
923 Возвращает Compiler->Arccosine(X)
```

<a id="sym-1372839"></a>

## FProxyMaterialCompiler::ArccosineFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 924 · function

```
int32 FProxyMaterialCompiler::ArccosineFast(int32 X)
```

Возвращает результат Compiler->ArccosineFast с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–924

```
924 Возвращает Compiler->ArccosineFast(X)
```

<a id="sym-1372840"></a>

## FProxyMaterialCompiler::Arctangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 925 · function

```
int32 FProxyMaterialCompiler::Arctangent(int32 X)
```

Возвращает результат Compiler->Arctangent с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–925

```
925 Возвращает Compiler->Arctangent(X)
```

<a id="sym-1372841"></a>

## FProxyMaterialCompiler::ArctangentFast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 926 · function

```
int32 FProxyMaterialCompiler::ArctangentFast(int32 X)
```

Возвращает результат Compiler->ArctangentFast с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–926

```
926 Возвращает Compiler->ArctangentFast(X)
```

<a id="sym-1372842"></a>

## FProxyMaterialCompiler::Arctangent2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 927 · function

```
int32 FProxyMaterialCompiler::Arctangent2(int32 Y,int32 X)
```

Возвращает результат Compiler->Arctangent2 с аргументами Y, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–927

```
927 Возвращает Compiler->Arctangent2(Y, X)
```

<a id="sym-1372843"></a>

## FProxyMaterialCompiler::Arctangent2Fast

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 928 · function

```
int32 FProxyMaterialCompiler::Arctangent2Fast(int32 Y,int32 X)
```

Возвращает результат Compiler->Arctangent2Fast с аргументами Y, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–928

```
928 Возвращает Compiler->Arctangent2Fast(Y, X)
```

<a id="sym-1372844"></a>

## FProxyMaterialCompiler::Floor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 930 · function

```
int32 FProxyMaterialCompiler::Floor(int32 X)
```

Возвращает результат Compiler->Floor с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–930

```
930 Возвращает Compiler->Floor(X)
```

<a id="sym-1372845"></a>

## FProxyMaterialCompiler::Ceil

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 931 · function

```
int32 FProxyMaterialCompiler::Ceil(int32 X)
```

Возвращает результат Compiler->Ceil с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–931

```
931 Возвращает Compiler->Ceil(X)
```

<a id="sym-1372846"></a>

## FProxyMaterialCompiler::Round

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 932 · function

```
int32 FProxyMaterialCompiler::Round(int32 X)
```

Возвращает результат Compiler->Round с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–932

```
932 Возвращает Compiler->Round(X)
```

<a id="sym-1372847"></a>

## FProxyMaterialCompiler::Truncate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 933 · function

```
int32 FProxyMaterialCompiler::Truncate(int32 X)
```

Возвращает результат Compiler->Truncate с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–933

```
933 Возвращает Compiler->Truncate(X)
```

<a id="sym-1372848"></a>

## FProxyMaterialCompiler::Sign

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 934 · function

```
int32 FProxyMaterialCompiler::Sign(int32 X)
```

Возвращает результат Compiler->Sign с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–934

```
934 Возвращает Compiler->Sign(X)
```

<a id="sym-1372849"></a>

## FProxyMaterialCompiler::Frac

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 935 · function

```
int32 FProxyMaterialCompiler::Frac(int32 X)
```

Возвращает результат Compiler->Frac с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–935

```
935 Возвращает Compiler->Frac(X)
```

<a id="sym-1372850"></a>

## FProxyMaterialCompiler::Fmod

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 936 · function

```
int32 FProxyMaterialCompiler::Fmod(int32 A,int32 B)
```

Возвращает результат Compiler->Fmod с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–936

```
936 Возвращает Compiler->Fmod(A, B)
```

<a id="sym-1372851"></a>

## FProxyMaterialCompiler::Modulo

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 937 · function

```
int32 FProxyMaterialCompiler::Modulo(int32 A,int32 B)
```

Возвращает результат Compiler->Modulo с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–937

```
937 Возвращает Compiler->Modulo(A, B)
```

<a id="sym-1372852"></a>

## FProxyMaterialCompiler::Abs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 938 · function

```
int32 FProxyMaterialCompiler::Abs(int32 X)
```

Возвращает результат Compiler->Abs с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–938

```
938 Возвращает Compiler->Abs(X)
```

<a id="sym-1372853"></a>

## FProxyMaterialCompiler::ReflectionVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 940 · function

```
int32 FProxyMaterialCompiler::ReflectionVector()
```

Возвращает результат Compiler->ReflectionVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–940

```
940 Возвращает Compiler->ReflectionVector()
```

<a id="sym-1372854"></a>

## FProxyMaterialCompiler::CameraVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 941 · function

```
int32 FProxyMaterialCompiler::CameraVector()
```

Возвращает результат Compiler->CameraVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–941

```
941 Возвращает Compiler->CameraVector()
```

<a id="sym-1372855"></a>

## FProxyMaterialCompiler::LightVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 942 · function

```
int32 FProxyMaterialCompiler::LightVector()
```

Возвращает результат Compiler->LightVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–942

```
942 Возвращает Compiler->LightVector()
```

<a id="sym-1372856"></a>

## FProxyMaterialCompiler::GetViewportUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 944 · function

```
int32 FProxyMaterialCompiler::GetViewportUV()
```

Возвращает результат Compiler->GetViewportUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–944

```
944 Возвращает Compiler->GetViewportUV()
```

<a id="sym-1372857"></a>

## FProxyMaterialCompiler::GetPixelPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 945 · function

```
int32 FProxyMaterialCompiler::GetPixelPosition()
```

Возвращает результат Compiler->GetPixelPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–945

```
945 Возвращает Compiler->GetPixelPosition()
```

<a id="sym-1372858"></a>

## FProxyMaterialCompiler::LocalPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 946 · function

```
int32 FProxyMaterialCompiler::LocalPosition(EPositionIncludedOffsets IncludedOffsets,ELocalPositionOrigin OriginType)
```

Возвращает результат Compiler->LocalPosition с аргументами IncludedOffsets, OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–946

```
946 Возвращает Compiler->LocalPosition(IncludedOffsets, OriginType)
```

<a id="sym-1372859"></a>

## FProxyMaterialCompiler::WorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 947 · function

```
int32 FProxyMaterialCompiler::WorldPosition(EWorldPositionIncludedOffsets WorldPositionIncludedOffsets)
```

Возвращает результат Compiler->WorldPosition с аргументами WorldPositionIncludedOffsets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–947

```
947 Возвращает Compiler->WorldPosition(WorldPositionIncludedOffsets)
```

<a id="sym-1372860"></a>

## FProxyMaterialCompiler::ObjectWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 948 · function

```
int32 FProxyMaterialCompiler::ObjectWorldPosition(EPositionOrigin OriginType)
```

Возвращает результат Compiler->ObjectWorldPosition с аргументами OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–948

```
948 Возвращает Compiler->ObjectWorldPosition(OriginType)
```

<a id="sym-1372861"></a>

## FProxyMaterialCompiler::ObjectRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 949 · function

```
int32 FProxyMaterialCompiler::ObjectRadius()
```

Возвращает результат Compiler->ObjectRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–949

```
949 Возвращает Compiler->ObjectRadius()
```

<a id="sym-1372862"></a>

## FProxyMaterialCompiler::ObjectBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 950 · function

```
int32 FProxyMaterialCompiler::ObjectBounds()
```

Возвращает результат Compiler->ObjectBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–950

```
950 Возвращает Compiler->ObjectBounds()
```

<a id="sym-1372863"></a>

## FProxyMaterialCompiler::ObjectLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 951 · function

```
int32 FProxyMaterialCompiler::ObjectLocalBounds(int32 OutputIndex)
```

Возвращает результат Compiler->ObjectLocalBounds с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–951

```
951 Возвращает Compiler->ObjectLocalBounds(OutputIndex)
```

<a id="sym-1372864"></a>

## FProxyMaterialCompiler::InstanceLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 952 · function

```
int32 FProxyMaterialCompiler::InstanceLocalBounds(int32 OutputIndex)
```

Возвращает результат Compiler->InstanceLocalBounds с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–952

```
952 Возвращает Compiler->InstanceLocalBounds(OutputIndex)
```

<a id="sym-1372865"></a>

## FProxyMaterialCompiler::PreSkinnedLocalBounds

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 953 · function

```
int32 FProxyMaterialCompiler::PreSkinnedLocalBounds(int32 OutputIndex)
```

Возвращает результат Compiler->PreSkinnedLocalBounds с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–953

```
953 Возвращает Compiler->PreSkinnedLocalBounds(OutputIndex)
```

<a id="sym-1372866"></a>

## FProxyMaterialCompiler::DistanceCullFade

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 954 · function

```
int32 FProxyMaterialCompiler::DistanceCullFade()
```

Возвращает результат Compiler->DistanceCullFade без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–954

```
954 Возвращает Compiler->DistanceCullFade()
```

<a id="sym-1372867"></a>

## FProxyMaterialCompiler::ActorWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 955 · function

```
int32 FProxyMaterialCompiler::ActorWorldPosition(EPositionOrigin OriginType)
```

Возвращает результат Compiler->ActorWorldPosition с аргументами OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–955

```
955 Возвращает Compiler->ActorWorldPosition(OriginType)
```

<a id="sym-1372868"></a>

## FProxyMaterialCompiler::ParticleMacroUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 956 · function

```
int32 FProxyMaterialCompiler::ParticleMacroUV()
```

Возвращает результат Compiler->ParticleMacroUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–956

```
956 Возвращает Compiler->ParticleMacroUV()
```

<a id="sym-1372869"></a>

## FProxyMaterialCompiler::ParticleSubUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 957 · function

```
int32 FProxyMaterialCompiler::ParticleSubUV(int32 TextureIndex,EMaterialSamplerType SamplerType,int32 MipValue0Index,int32 MipValue1Index,ETextureMipValueMode MipValueMode,bool bBlend)
```

Возвращает результат Compiler->ParticleSubUV с аргументами TextureIndex, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, bBlend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–960

```
959 Возвращает Compiler->ParticleSubUV(TextureIndex, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, bBlend)
```

<a id="sym-1372870"></a>

## FProxyMaterialCompiler::ParticleSubUVProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 961 · function

```
int32 FProxyMaterialCompiler::ParticleSubUVProperty(int32 PropertyIndex)
```

Возвращает результат Compiler->ParticleSubUVProperty с аргументами PropertyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает Compiler->ParticleSubUVProperty(PropertyIndex)
```

<a id="sym-1372871"></a>

## FProxyMaterialCompiler::ParticleColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 962 · function

```
int32 FProxyMaterialCompiler::ParticleColor()
```

Возвращает результат Compiler->ParticleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–962

```
962 Возвращает Compiler->ParticleColor()
```

<a id="sym-1372872"></a>

## FProxyMaterialCompiler::ParticlePosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 963 · function

```
int32 FProxyMaterialCompiler::ParticlePosition(EPositionOrigin OriginType)
```

Возвращает результат Compiler->ParticlePosition с аргументами OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–963

```
963 Возвращает Compiler->ParticlePosition(OriginType)
```

<a id="sym-1372873"></a>

## FProxyMaterialCompiler::ParticleRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 964 · function

```
int32 FProxyMaterialCompiler::ParticleRadius()
```

Возвращает результат Compiler->ParticleRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–964

```
964 Возвращает Compiler->ParticleRadius()
```

<a id="sym-1372874"></a>

## FProxyMaterialCompiler::SphericalParticleOpacity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 965 · function

```
int32 FProxyMaterialCompiler::SphericalParticleOpacity(int32 Density)
```

Возвращает результат Compiler->SphericalParticleOpacity с аргументами Density. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–965

```
965 Возвращает Compiler->SphericalParticleOpacity(Density)
```

<a id="sym-1372875"></a>

## FProxyMaterialCompiler::DynamicBranch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 967 · function

```
int32 FProxyMaterialCompiler::DynamicBranch(int32 Condition,int32 A,int32 B)
```

Возвращает результат Compiler->DynamicBranch с аргументами Condition, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–967

```
967 Возвращает Compiler->DynamicBranch(Condition, A, B)
```

<a id="sym-1372876"></a>

## FProxyMaterialCompiler::If

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 968 · function

```
int32 FProxyMaterialCompiler::If(int32 A,int32 B,int32 AGreaterThanB,int32 AEqualsB,int32 ALessThanB,int32 Threshold)
```

Возвращает результат Compiler->If с аргументами A, B, AGreaterThanB, AEqualsB, ALessThanB, Threshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–968

```
968 Возвращает Compiler->If(A, B, AGreaterThanB, AEqualsB, ALessThanB, Threshold)
```

<a id="sym-1372877"></a>

## FProxyMaterialCompiler::Switch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 969 · function

```
int32 FProxyMaterialCompiler::Switch(int32 SwitchValueInput,int32 DefaultInput,TArray<int32> & CompiledInputs)
```

Возвращает результат Compiler->Switch с аргументами SwitchValueInput, DefaultInput, CompiledInputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–969

```
969 Возвращает Compiler->Switch(SwitchValueInput, DefaultInput, CompiledInputs)
```

<a id="sym-1372878"></a>

## FProxyMaterialCompiler::TextureSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 971 · function

```
int32 FProxyMaterialCompiler::TextureSample(int32 InTexture,int32 Coordinate,enum EMaterialSamplerType SamplerType,int32 MipValue0Index,int32 MipValue1Index,ETextureMipValueMode MipValueMode,ESamplerSourceMode SamplerSource,ETextureGatherMode GatherMode,int32 TextureReferenceIndex,bool AutomaticViewMipBias,bool AdaptiveVirtualTexture,bool EnableFeedback)
```

Возвращает результат Compiler->TextureSample с аргументами InTexture, Coordinate, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, SamplerSource, GatherMode, TextureReferenceIndex, AutomaticViewMipBias, AdaptiveVirtualTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает Compiler->TextureSample(InTexture, Coordinate, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, SamplerSource, GatherMode, TextureReferenceIndex, AutomaticViewMipBias, AdaptiveVirtualTexture)
```

<a id="sym-1372879"></a>

## FProxyMaterialCompiler::TextureProperty

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 975 · function

```
int32 FProxyMaterialCompiler::TextureProperty(int32 InTexture,EMaterialExposedTextureProperty Property)
```

Возвращает результат Compiler->TextureProperty с аргументами InTexture, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает Compiler->TextureProperty(InTexture, Property)
```

<a id="sym-1372880"></a>

## FProxyMaterialCompiler::TextureCoordinate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 980 · function

```
int32 FProxyMaterialCompiler::TextureCoordinate(uint32 CoordinateIndex,bool UnMirrorU,bool UnMirrorV)
```

Возвращает результат Compiler->TextureCoordinate с аргументами CoordinateIndex, UnMirrorU, UnMirrorV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–980

```
980 Возвращает Compiler->TextureCoordinate(CoordinateIndex, UnMirrorU, UnMirrorV)
```

<a id="sym-1372881"></a>

## FProxyMaterialCompiler::SetPotentiallyManipulateTexCoords

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 981 · function

```
void FProxyMaterialCompiler::SetPotentiallyManipulateTexCoords()
```

Передаёт управление Compiler->SetPotentiallyManipulateTexCoords без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 981–981

```
981 Вызывает Compiler->SetPotentiallyManipulateTexCoords()
```

<a id="sym-1372882"></a>

## FProxyMaterialCompiler::TextureDecalMipmapLevel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 983 · function

```
int32 FProxyMaterialCompiler::TextureDecalMipmapLevel(int32 TextureSizeInput)
```

Возвращает результат Compiler->TextureDecalMipmapLevel с аргументами TextureSizeInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает Compiler->TextureDecalMipmapLevel(TextureSizeInput)
```

<a id="sym-1372883"></a>

## FProxyMaterialCompiler::TextureDecalDerivative

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 984 · function

```
int32 FProxyMaterialCompiler::TextureDecalDerivative(bool bDDY)
```

Возвращает результат Compiler->TextureDecalDerivative с аргументами bDDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–984

```
984 Возвращает Compiler->TextureDecalDerivative(bDDY)
```

<a id="sym-1372884"></a>

## FProxyMaterialCompiler::DecalColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 985 · function

```
int32 FProxyMaterialCompiler::DecalColor()
```

Возвращает результат Compiler->DecalColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–985

```
985 Возвращает Compiler->DecalColor()
```

<a id="sym-1372885"></a>

## FProxyMaterialCompiler::DecalLifetimeOpacity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 986 · function

```
int32 FProxyMaterialCompiler::DecalLifetimeOpacity()
```

Возвращает результат Compiler->DecalLifetimeOpacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–986

```
986 Возвращает Compiler->DecalLifetimeOpacity()
```

<a id="sym-1372886"></a>

## FProxyMaterialCompiler::Texture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 988 · function

```
int32 FProxyMaterialCompiler::Texture(UTexture * InTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,ETextureMipValueMode MipValueMode=TMVM_None)
```

Возвращает результат Compiler->Texture с аргументами InTexture, TextureReferenceIndex, SamplerType, SamplerSource, MipValueMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–988

```
988 Возвращает Compiler->Texture(InTexture, TextureReferenceIndex, SamplerType, SamplerSource, MipValueMode)
```

<a id="sym-1372887"></a>

## FProxyMaterialCompiler::TextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 989 · function

```
int32 FProxyMaterialCompiler::TextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType,ESamplerSourceMode SamplerSource=SSM_FromTextureAsset)
```

Возвращает результат Compiler->TextureParameter с аргументами ParameterName, DefaultValue, TextureReferenceIndex, SamplerType, SamplerSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–989

```
989 Возвращает Compiler->TextureParameter(ParameterName, DefaultValue, TextureReferenceIndex, SamplerType, SamplerSource)
```

<a id="sym-1372888"></a>

## FProxyMaterialCompiler::TextureCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 991 · function

```
int32 FProxyMaterialCompiler::TextureCollection(UTextureCollection * TextureCollection,int32 & TextureCollectionReferenceIndex)
```

Возвращает результат Compiler->TextureCollection с аргументами TextureCollection, TextureCollectionReferenceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–994

```
993 Возвращает Compiler->TextureCollection(TextureCollection, TextureCollectionReferenceIndex)
```

<a id="sym-1372889"></a>

## FProxyMaterialCompiler::TextureCollectionParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 995 · function

```
int32 FProxyMaterialCompiler::TextureCollectionParameter(FName ParameterName,UTextureCollection * DefaultValue,int32 & TextureCollectionReferenceIndex)
```

Возвращает результат Compiler->TextureCollectionParameter с аргументами ParameterName, DefaultValue, TextureCollectionReferenceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает Compiler->TextureCollectionParameter(ParameterName, DefaultValue, TextureCollectionReferenceIndex)
```

<a id="sym-1372890"></a>

## FProxyMaterialCompiler::TextureCollectionCount

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 999 · function

```
int32 FProxyMaterialCompiler::TextureCollectionCount(int32 InTextureCollectionCodeIndex)
```

Возвращает результат Compiler->TextureCollectionCount с аргументами InTextureCollectionCodeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1002

```
1001 Возвращает Compiler->TextureCollectionCount(InTextureCollectionCodeIndex)
```

<a id="sym-1372891"></a>

## FProxyMaterialCompiler::TextureFromCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1003 · function

```
int32 FProxyMaterialCompiler::TextureFromCollection(int32 TextureCollectionCodeIndex,int32 IndexIntoCollectionCodeIndex,EMaterialValueType ResultTextureType)
```

Возвращает результат Compiler->TextureFromCollection с аргументами TextureCollectionCodeIndex, IndexIntoCollectionCodeIndex, ResultTextureType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает Compiler->TextureFromCollection(TextureCollectionCodeIndex, IndexIntoCollectionCodeIndex, ResultTextureType)
```

<a id="sym-1372892"></a>

## FProxyMaterialCompiler::TextureStreamingInfo

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1008 · function

```
int32 FProxyMaterialCompiler::TextureStreamingInfo(int32 TextureReferenceIndex,int32 TextureIndex,int32 CoordinateIndex)
```

Возвращает результат Compiler->TextureStreamingInfo с аргументами TextureReferenceIndex, TextureIndex, CoordinateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1011

```
1010 Возвращает Compiler->TextureStreamingInfo(TextureReferenceIndex, TextureIndex, CoordinateIndex)
```

<a id="sym-1372893"></a>

## FProxyMaterialCompiler::MaterialCacheTextureDescriptor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1013 · function

```
int32 FProxyMaterialCompiler::MaterialCacheTextureDescriptor(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,uint32 LayerIndex)
```

Возвращает результат Compiler->MaterialCacheTextureDescriptor с аргументами Layout, PrimitiveIDIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает Compiler->MaterialCacheTextureDescriptor(Layout, PrimitiveIDIndex, LayerIndex)
```

<a id="sym-1372894"></a>

## FProxyMaterialCompiler::SampleMaterialCache

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1018 · function

```
int32 FProxyMaterialCompiler::SampleMaterialCache(const FMaterialCacheTagLayout & Layout,int32 PrimitiveIDIndex,int32 TexCoordIndex)
```

Возвращает результат Compiler->SampleMaterialCache с аргументами Layout, PrimitiveIDIndex, TexCoordIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает Compiler->SampleMaterialCache(Layout, PrimitiveIDIndex, TexCoordIndex)
```

<a id="sym-1372895"></a>

## FProxyMaterialCompiler::DefaultMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1023 · function

```
int32 FProxyMaterialCompiler::DefaultMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout)
```

Возвращает результат Compiler->DefaultMaterialCacheAttribute с аргументами Layout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1026

```
1025 Возвращает Compiler->DefaultMaterialCacheAttribute(Layout)
```

<a id="sym-1372896"></a>

## FProxyMaterialCompiler::SetMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1028 · function

```
int32 FProxyMaterialCompiler::SetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex,int32 Value)
```

Возвращает результат Compiler->SetMaterialCacheAttribute с аргументами Layout, AttributeSet, AttributeIndex, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает Compiler->SetMaterialCacheAttribute(Layout, AttributeSet, AttributeIndex, Value)
```

<a id="sym-1372897"></a>

## FProxyMaterialCompiler::GetMaterialCacheAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1033 · function

```
int32 FProxyMaterialCompiler::GetMaterialCacheAttribute(const FMaterialCacheTagLayout & Layout,int32 AttributeSet,int32 AttributeIndex)
```

Возвращает результат Compiler->GetMaterialCacheAttribute с аргументами Layout, AttributeSet, AttributeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1036

```
1035 Возвращает Compiler->GetMaterialCacheAttribute(Layout, AttributeSet, AttributeIndex)
```

<a id="sym-1372898"></a>

## FProxyMaterialCompiler::MaterialCacheOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1038 · function

```
int32 FProxyMaterialCompiler::MaterialCacheOutput(UMaterialExpressionCustomOutput * CustomOutput,const FMaterialCacheTagLayout & Layout,int32 AttributeSet)
```

Возвращает результат Compiler->MaterialCacheOutput с аргументами CustomOutput, Layout, AttributeSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1040 Возвращает Compiler->MaterialCacheOutput(CustomOutput, Layout, AttributeSet)
```

<a id="sym-1372899"></a>

## FProxyMaterialCompiler::VirtualTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1043 · function

```
int32 FProxyMaterialCompiler::VirtualTexture(URuntimeVirtualTexture * InTexture,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Возвращает результат Compiler->VirtualTexture с аргументами InTexture, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1046

```
1045 Возвращает Compiler->VirtualTexture(InTexture, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372900"></a>

## FProxyMaterialCompiler::VirtualTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1047 · function

```
int32 FProxyMaterialCompiler::VirtualTextureParameter(FName ParameterName,URuntimeVirtualTexture * DefaultValue,int32 TextureLayerIndex,int32 PageTableLayerIndex,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Возвращает результат Compiler->VirtualTextureParameter с аргументами ParameterName, DefaultValue, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает Compiler->VirtualTextureParameter(ParameterName, DefaultValue, TextureLayerIndex, PageTableLayerIndex, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372901"></a>

## FProxyMaterialCompiler::VirtualTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1051 · function

```
int32 FProxyMaterialCompiler::VirtualTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Возвращает результат Compiler->VirtualTextureUniform с аргументами TextureIndex, VectorIndex, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1051

```
1051 Возвращает Compiler->VirtualTextureUniform(TextureIndex, VectorIndex, Type)
```

<a id="sym-1372902"></a>

## FProxyMaterialCompiler::VirtualTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1052 · function

```
int32 FProxyMaterialCompiler::VirtualTextureUniform(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Возвращает результат Compiler->VirtualTextureUniform с аргументами ParameterName, TextureIndex, VectorIndex, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1052

```
1052 Возвращает Compiler->VirtualTextureUniform(ParameterName, TextureIndex, VectorIndex, Type)
```

<a id="sym-1372903"></a>

## FProxyMaterialCompiler::VirtualTextureWorldToUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1053 · function

```
int32 FProxyMaterialCompiler::VirtualTextureWorldToUV(int32 WorldPositionIndex,int32 P0,int32 P1,int32 P2,EPositionOrigin PositionOrigin)
```

Возвращает результат Compiler->VirtualTextureWorldToUV с аргументами WorldPositionIndex, P0, P1, P2, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1053–1053

```
1053 Возвращает Compiler->VirtualTextureWorldToUV(WorldPositionIndex, P0, P1, P2, PositionOrigin)
```

<a id="sym-1372904"></a>

## FProxyMaterialCompiler::VirtualTextureUnpack

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1054 · function

```
int32 FProxyMaterialCompiler::VirtualTextureUnpack(int32 CodeIndex0,int32 CodeIndex1,int32 CodeIndex2,int32 P0,EVirtualTextureUnpackType UnpackType)
```

Возвращает результат Compiler->VirtualTextureUnpack с аргументами CodeIndex0, CodeIndex1, CodeIndex2, P0, UnpackType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1054

```
1054 Возвращает Compiler->VirtualTextureUnpack(CodeIndex0, CodeIndex1, CodeIndex2, P0, UnpackType)
```

<a id="sym-1372905"></a>

## FProxyMaterialCompiler::VirtualTextureCustomData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1055 · function

```
int32 FProxyMaterialCompiler::VirtualTextureCustomData()
```

Возвращает результат Compiler->VirtualTextureCustomData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает Compiler->VirtualTextureCustomData()
```

<a id="sym-1372906"></a>

## FProxyMaterialCompiler::ExternalTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1057 · function

```
int32 FProxyMaterialCompiler::ExternalTexture(const FGuid & ExternalTextureGuid)
```

Возвращает результат Compiler->ExternalTexture с аргументами ExternalTextureGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1057

```
1057 Возвращает Compiler->ExternalTexture(ExternalTextureGuid)
```

<a id="sym-1372907"></a>

## FProxyMaterialCompiler::ExternalTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1058 · function

```
int32 FProxyMaterialCompiler::ExternalTexture(UTexture * InTexture,int32 & TextureReferenceIndex)
```

Возвращает результат Compiler->ExternalTexture с аргументами InTexture, TextureReferenceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1058

```
1058 Возвращает Compiler->ExternalTexture(InTexture, TextureReferenceIndex)
```

<a id="sym-1372908"></a>

## FProxyMaterialCompiler::ExternalTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1059 · function

```
int32 FProxyMaterialCompiler::ExternalTextureParameter(FName ParameterName,UTexture * DefaultValue,int32 & TextureReferenceIndex)
```

Возвращает результат Compiler->ExternalTextureParameter с аргументами ParameterName, DefaultValue, TextureReferenceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1059

```
1059 Возвращает Compiler->ExternalTextureParameter(ParameterName, DefaultValue, TextureReferenceIndex)
```

<a id="sym-1372909"></a>

## FProxyMaterialCompiler::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1060 · function

```
int32 FProxyMaterialCompiler::ExternalTextureCoordinateScaleRotation(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

Возвращает результат Compiler->ExternalTextureCoordinateScaleRotation с аргументами TextureReferenceIndex, ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1060

```
1060 Возвращает Compiler->ExternalTextureCoordinateScaleRotation(TextureReferenceIndex, ParameterName)
```

<a id="sym-1372910"></a>

## FProxyMaterialCompiler::ExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1061 · function

```
int32 FProxyMaterialCompiler::ExternalTextureCoordinateScaleRotation(const FGuid & ExternalTextureGuid)
```

Возвращает результат Compiler->ExternalTextureCoordinateScaleRotation с аргументами ExternalTextureGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1061

```
1061 Возвращает Compiler->ExternalTextureCoordinateScaleRotation(ExternalTextureGuid)
```

<a id="sym-1372911"></a>

## FProxyMaterialCompiler::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1062 · function

```
int32 FProxyMaterialCompiler::ExternalTextureCoordinateOffset(int32 TextureReferenceIndex,TOptional<FName> ParameterName)
```

Возвращает результат Compiler->ExternalTextureCoordinateOffset с аргументами TextureReferenceIndex, ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1062

```
1062 Возвращает Compiler->ExternalTextureCoordinateOffset(TextureReferenceIndex, ParameterName)
```

<a id="sym-1372912"></a>

## FProxyMaterialCompiler::ExternalTextureCoordinateOffset

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1063 · function

```
int32 FProxyMaterialCompiler::ExternalTextureCoordinateOffset(const FGuid & ExternalTextureGuid)
```

Возвращает результат Compiler->ExternalTextureCoordinateOffset с аргументами ExternalTextureGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1063–1063

```
1063 Возвращает Compiler->ExternalTextureCoordinateOffset(ExternalTextureGuid)
```

<a id="sym-1372913"></a>

## FProxyMaterialCompiler::SparseVolumeTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1065 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTexture(USparseVolumeTexture * Texture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Возвращает результат Compiler->SparseVolumeTexture с аргументами Texture, TextureReferenceIndex, SamplerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1065

```
1065 Возвращает Compiler->SparseVolumeTexture(Texture, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372914"></a>

## FProxyMaterialCompiler::SparseVolumeTextureParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1066 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureParameter(FName ParameterName,USparseVolumeTexture * InDefaultTexture,int32 & TextureReferenceIndex,EMaterialSamplerType SamplerType)
```

Возвращает результат Compiler->SparseVolumeTextureParameter с аргументами ParameterName, InDefaultTexture, TextureReferenceIndex, SamplerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1066

```
1066 Возвращает Compiler->SparseVolumeTextureParameter(ParameterName, InDefaultTexture, TextureReferenceIndex, SamplerType)
```

<a id="sym-1372915"></a>

## FProxyMaterialCompiler::SparseVolumeTextureUniform

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1067 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureUniform(int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Возвращает результат Compiler->SparseVolumeTextureUniform с аргументами TextureIndex, VectorIndex, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1067

```
1067 Возвращает Compiler->SparseVolumeTextureUniform(TextureIndex, VectorIndex, Type)
```

<a id="sym-1372916"></a>

## FProxyMaterialCompiler::SparseVolumeTextureUniformParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1068 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureUniformParameter(FName ParameterName,int32 TextureIndex,int32 VectorIndex,UE::Shader::EValueType Type)
```

Возвращает результат Compiler->SparseVolumeTextureUniformParameter с аргументами ParameterName, TextureIndex, VectorIndex, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1068

```
1068 Возвращает Compiler->SparseVolumeTextureUniformParameter(ParameterName, TextureIndex, VectorIndex, Type)
```

<a id="sym-1372917"></a>

## FProxyMaterialCompiler::SparseVolumeTextureSamplePageTable

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1069 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureSamplePageTable(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipLevelIndex,ESamplerSourceMode SamplerSource,bool bIsManualLinearMipMapSecondSample)
```

Возвращает результат Compiler->SparseVolumeTextureSamplePageTable с аргументами SparseVolumeTextureIndex, UVWIndex, MipLevelIndex, SamplerSource, bIsManualLinearMipMapSecondSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1069

```
1069 Возвращает Compiler->SparseVolumeTextureSamplePageTable(SparseVolumeTextureIndex, UVWIndex, MipLevelIndex, SamplerSource, bIsManualLinearMipMapSecondSample)
```

<a id="sym-1372918"></a>

## FProxyMaterialCompiler::SparseVolumeTextureSamplePhysicalTileData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1070 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureSamplePhysicalTileData(int32 SparseVolumeTextureIndex,int32 VoxelCoordIndex,int32 PhysicalTileDataIdxIndex,bool bIsManualLinearMipMapSecondSample)
```

Возвращает результат Compiler->SparseVolumeTextureSamplePhysicalTileData с аргументами SparseVolumeTextureIndex, VoxelCoordIndex, PhysicalTileDataIdxIndex, bIsManualLinearMipMapSecondSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1070

```
1070 Возвращает Compiler->SparseVolumeTextureSamplePhysicalTileData(SparseVolumeTextureIndex, VoxelCoordIndex, PhysicalTileDataIdxIndex, bIsManualLinearMipMapSecondSample)
```

<a id="sym-1372919"></a>

## FProxyMaterialCompiler::SparseVolumeTextureSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1071 · function

```
int32 FProxyMaterialCompiler::SparseVolumeTextureSample(int32 SparseVolumeTextureIndex,int32 UVWIndex,int32 MipValue0Index,int32 MipValue1Index,int32 PhysicalTileDataIdxIndex,ETextureMipValueMode MipValueMode,ESamplerSourceMode SamplerSource)
```

Возвращает результат Compiler->SparseVolumeTextureSample с аргументами SparseVolumeTextureIndex, UVWIndex, MipValue0Index, MipValue1Index, PhysicalTileDataIdxIndex, MipValueMode, SamplerSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает Compiler->SparseVolumeTextureSample(SparseVolumeTextureIndex, UVWIndex, MipValue0Index, MipValue1Index, PhysicalTileDataIdxIndex, MipValueMode, SamplerSource)
```

<a id="sym-1372920"></a>

## FProxyMaterialCompiler::GetReferencedTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1073 · function

```
UObject * FProxyMaterialCompiler::GetReferencedTexture(int32 Index)
```

Возвращает результат Compiler->GetReferencedTexture с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1076

```
1075 Возвращает Compiler->GetReferencedTexture(Index)
```

<a id="sym-1372921"></a>

## FProxyMaterialCompiler::GetReferencedTextureCollection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1078 · function

```
UTextureCollection * FProxyMaterialCompiler::GetReferencedTextureCollection(int32 Index)
```

Возвращает результат Compiler->GetReferencedTextureCollection с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает Compiler->GetReferencedTextureCollection(Index)
```

<a id="sym-1372922"></a>

## FProxyMaterialCompiler::PixelDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1083 · function

```
int32 FProxyMaterialCompiler::PixelDepth()
```

Возвращает результат Compiler->PixelDepth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1083

```
1083 Возвращает Compiler->PixelDepth()
```

<a id="sym-1372923"></a>

## FProxyMaterialCompiler::SceneDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1084 · function

```
int32 FProxyMaterialCompiler::SceneDepth(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

Возвращает результат Compiler->SceneDepth с аргументами Offset, ViewportUV, bUseOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1084

```
1084 Возвращает Compiler->SceneDepth(Offset, ViewportUV, bUseOffset)
```

<a id="sym-1372924"></a>

## FProxyMaterialCompiler::SceneColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1085 · function

```
int32 FProxyMaterialCompiler::SceneColor(int32 Offset,int32 ViewportUV,bool bUseOffset)
```

Возвращает результат Compiler->SceneColor с аргументами Offset, ViewportUV, bUseOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1085

```
1085 Возвращает Compiler->SceneColor(Offset, ViewportUV, bUseOffset)
```

<a id="sym-1372925"></a>

## FProxyMaterialCompiler::SceneTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1086 · function

```
int32 FProxyMaterialCompiler::SceneTextureLookup(int32 ViewportUV,uint32 InSceneTextureId,bool bFiltered,bool bClamped,bool bUnused)
```

Возвращает результат Compiler->SceneTextureLookup с аргументами ViewportUV, InSceneTextureId, bFiltered, bClamped, bUnused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1086

```
1086 Возвращает Compiler->SceneTextureLookup(ViewportUV, InSceneTextureId, bFiltered, bClamped, bUnused)
```

<a id="sym-1372926"></a>

## FProxyMaterialCompiler::GetSceneTextureViewSize

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1087 · function

```
int32 FProxyMaterialCompiler::GetSceneTextureViewSize(int32 SceneTextureId,bool InvProperty)
```

Возвращает результат Compiler->GetSceneTextureViewSize с аргументами SceneTextureId, InvProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1087

```
1087 Возвращает Compiler->GetSceneTextureViewSize(SceneTextureId, InvProperty)
```

<a id="sym-1372927"></a>

## FProxyMaterialCompiler::FindOrAddUserSceneTexture

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1088 · function

```
int32 FProxyMaterialCompiler::FindOrAddUserSceneTexture(FName UserSceneTextureName)
```

Возвращает результат Compiler->FindOrAddUserSceneTexture с аргументами UserSceneTextureName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1088

```
1088 Возвращает Compiler->FindOrAddUserSceneTexture(UserSceneTextureName)
```

<a id="sym-1372928"></a>

## FProxyMaterialCompiler::DBufferTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1089 · function

```
int32 FProxyMaterialCompiler::DBufferTextureLookup(int32 ViewportUV,uint32 DBufferTextureIndex)
```

Возвращает результат Compiler->DBufferTextureLookup с аргументами ViewportUV, DBufferTextureIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1089

```
1089 Возвращает Compiler->DBufferTextureLookup(ViewportUV, DBufferTextureIndex)
```

<a id="sym-1372929"></a>

## FProxyMaterialCompiler::PathTracingBufferTextureLookup

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1090 · function

```
int32 FProxyMaterialCompiler::PathTracingBufferTextureLookup(int32 ViewportUV,uint32 PathTracingBufferTextureIndex)
```

Возвращает результат Compiler->PathTracingBufferTextureLookup с аргументами ViewportUV, PathTracingBufferTextureIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1090

```
1090 Возвращает Compiler->PathTracingBufferTextureLookup(ViewportUV, PathTracingBufferTextureIndex)
```

<a id="sym-1372930"></a>

## FProxyMaterialCompiler::StaticBool

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1092 · function

```
int32 FProxyMaterialCompiler::StaticBool(bool Value)
```

Возвращает результат Compiler->StaticBool с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1092

```
1092 Возвращает Compiler->StaticBool(Value)
```

<a id="sym-1372931"></a>

## FProxyMaterialCompiler::StaticBoolParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1093 · function

```
int32 FProxyMaterialCompiler::StaticBoolParameter(FName ParameterName,bool bDefaultValue)
```

Возвращает результат Compiler->StaticBoolParameter с аргументами ParameterName, bDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1093

```
1093 Возвращает Compiler->StaticBoolParameter(ParameterName, bDefaultValue)
```

<a id="sym-1372932"></a>

## FProxyMaterialCompiler::DynamicBoolParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1094 · function

```
int32 FProxyMaterialCompiler::DynamicBoolParameter(FName ParameterName,bool bDefaultValue)
```

Возвращает результат Compiler->DynamicBoolParameter с аргументами ParameterName, bDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1094

```
1094 Возвращает Compiler->DynamicBoolParameter(ParameterName, bDefaultValue)
```

<a id="sym-1372933"></a>

## FProxyMaterialCompiler::StaticComponentMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1095 · function

```
int32 FProxyMaterialCompiler::StaticComponentMask(int32 Vector,FName ParameterName,bool bDefaultR,bool bDefaultG,bool bDefaultB,bool bDefaultA)
```

Возвращает результат Compiler->StaticComponentMask с аргументами Vector, ParameterName, bDefaultR, bDefaultG, bDefaultB, bDefaultA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1095

```
1095 Возвращает Compiler->StaticComponentMask(Vector, ParameterName, bDefaultR, bDefaultG, bDefaultB, bDefaultA)
```

<a id="sym-1372934"></a>

## FProxyMaterialCompiler::GetMaterialLayers

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1096 · function

```
const FMaterialLayersFunctions * FProxyMaterialCompiler::GetMaterialLayers()
```

Возвращает результат Compiler->GetMaterialLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1096

```
1096 Возвращает Compiler->GetMaterialLayers()
```

<a id="sym-1372935"></a>

## FProxyMaterialCompiler::GetStaticBoolValue

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1097 · function

```
bool FProxyMaterialCompiler::GetStaticBoolValue(int32 BoolIndex,bool & bSucceeded)
```

Возвращает результат Compiler->GetStaticBoolValue с аргументами BoolIndex, bSucceeded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1097

```
1097 Возвращает Compiler->GetStaticBoolValue(BoolIndex, bSucceeded)
```

<a id="sym-1372936"></a>

## FProxyMaterialCompiler::StaticTerrainLayerWeight

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1098 · function

```
int32 FProxyMaterialCompiler::StaticTerrainLayerWeight(FName ParameterName,int32 Default,bool bTextureArray=false)
```

Возвращает результат Compiler->StaticTerrainLayerWeight с аргументами ParameterName, Default, bTextureArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1098

```
1098 Возвращает Compiler->StaticTerrainLayerWeight(ParameterName, Default, bTextureArray)
```

<a id="sym-1372937"></a>

## FProxyMaterialCompiler::ExternalCode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1100 · function

```
int32 FProxyMaterialCompiler::ExternalCode(const FMaterialExternalCodeDeclaration & InExternalCode)
```

Возвращает результат Compiler->ExternalCode с аргументами InExternalCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1100–1100

```
1100 Возвращает Compiler->ExternalCode(InExternalCode)
```

<a id="sym-1372938"></a>

## FProxyMaterialCompiler::FontSignedDistanceData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1102 · function

```
int32 FProxyMaterialCompiler::FontSignedDistanceData()
```

Возвращает результат Compiler->FontSignedDistanceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1102–1102

```
1102 Возвращает Compiler->FontSignedDistanceData()
```

<a id="sym-1372939"></a>

## FProxyMaterialCompiler::VertexColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1104 · function

```
int32 FProxyMaterialCompiler::VertexColor()
```

Возвращает результат Compiler->VertexColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1104

```
1104 Возвращает Compiler->VertexColor()
```

<a id="sym-1372940"></a>

## FProxyMaterialCompiler::MeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1105 · function

```
int32 FProxyMaterialCompiler::MeshPaintTextureCoordinateIndex()
```

Возвращает результат Compiler->MeshPaintTextureCoordinateIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1105

```
1105 Возвращает Compiler->MeshPaintTextureCoordinateIndex()
```

<a id="sym-1372941"></a>

## FProxyMaterialCompiler::MeshPaintTextureDescriptor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1106 · function

```
int32 FProxyMaterialCompiler::MeshPaintTextureDescriptor()
```

Возвращает результат Compiler->MeshPaintTextureDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1106

```
1106 Возвращает Compiler->MeshPaintTextureDescriptor()
```

<a id="sym-1372942"></a>

## FProxyMaterialCompiler::MeshPaintTextureReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1107 · function

```
int32 FProxyMaterialCompiler::MeshPaintTextureReplace(int32 Invalid,int32 Valid)
```

Возвращает результат Compiler->MeshPaintTextureReplace с аргументами Invalid, Valid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1107

```
1107 Возвращает Compiler->MeshPaintTextureReplace(Invalid, Valid)
```

<a id="sym-1372943"></a>

## FProxyMaterialCompiler::PreSkinnedPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1109 · function

```
int32 FProxyMaterialCompiler::PreSkinnedPosition()
```

Возвращает результат Compiler->PreSkinnedPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1109

```
1109 Возвращает Compiler->PreSkinnedPosition()
```

<a id="sym-1372944"></a>

## FProxyMaterialCompiler::PreSkinnedNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1110 · function

```
int32 FProxyMaterialCompiler::PreSkinnedNormal()
```

Возвращает результат Compiler->PreSkinnedNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1110–1110

```
1110 Возвращает Compiler->PreSkinnedNormal()
```

<a id="sym-1372945"></a>

## FProxyMaterialCompiler::Add

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1112 · function

```
int32 FProxyMaterialCompiler::Add(int32 A,int32 B)
```

Возвращает результат Compiler->Add с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1112

```
1112 Возвращает Compiler->Add(A, B)
```

<a id="sym-1372946"></a>

## FProxyMaterialCompiler::Sub

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1113 · function

```
int32 FProxyMaterialCompiler::Sub(int32 A,int32 B)
```

Возвращает результат Compiler->Sub с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1113

```
1113 Возвращает Compiler->Sub(A, B)
```

<a id="sym-1372947"></a>

## FProxyMaterialCompiler::Mul

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1114 · function

```
int32 FProxyMaterialCompiler::Mul(int32 A,int32 B)
```

Возвращает результат Compiler->Mul с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1114

```
1114 Возвращает Compiler->Mul(A, B)
```

<a id="sym-1372948"></a>

## FProxyMaterialCompiler::Div

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1115 · function

```
int32 FProxyMaterialCompiler::Div(int32 A,int32 B)
```

Возвращает результат Compiler->Div с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1115

```
1115 Возвращает Compiler->Div(A, B)
```

<a id="sym-1372949"></a>

## FProxyMaterialCompiler::Dot

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1116 · function

```
int32 FProxyMaterialCompiler::Dot(int32 A,int32 B)
```

Возвращает результат Compiler->Dot с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1116

```
1116 Возвращает Compiler->Dot(A, B)
```

<a id="sym-1372950"></a>

## FProxyMaterialCompiler::Cross

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1117 · function

```
int32 FProxyMaterialCompiler::Cross(int32 A,int32 B)
```

Возвращает результат Compiler->Cross с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1117

```
1117 Возвращает Compiler->Cross(A, B)
```

<a id="sym-1372951"></a>

## FProxyMaterialCompiler::Power

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1119 · function

```
int32 FProxyMaterialCompiler::Power(int32 Base,int32 Exponent)
```

Возвращает результат Compiler->Power с аргументами Base, Exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1119

```
1119 Возвращает Compiler->Power(Base, Exponent)
```

<a id="sym-1372952"></a>

## FProxyMaterialCompiler::Exponential

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1120 · function

```
int32 FProxyMaterialCompiler::Exponential(int32 X)
```

Возвращает результат Compiler->Exponential с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1120

```
1120 Возвращает Compiler->Exponential(X)
```

<a id="sym-1372953"></a>

## FProxyMaterialCompiler::Exponential2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1121 · function

```
int32 FProxyMaterialCompiler::Exponential2(int32 X)
```

Возвращает результат Compiler->Exponential2 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1121

```
1121 Возвращает Compiler->Exponential2(X)
```

<a id="sym-1372954"></a>

## FProxyMaterialCompiler::Logarithm

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1122 · function

```
int32 FProxyMaterialCompiler::Logarithm(int32 X)
```

Возвращает результат Compiler->Logarithm с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1122

```
1122 Возвращает Compiler->Logarithm(X)
```

<a id="sym-1372955"></a>

## FProxyMaterialCompiler::Logarithm2

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1123 · function

```
int32 FProxyMaterialCompiler::Logarithm2(int32 X)
```

Возвращает результат Compiler->Logarithm2 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1123

```
1123 Возвращает Compiler->Logarithm2(X)
```

<a id="sym-1372956"></a>

## FProxyMaterialCompiler::Logarithm10

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1124 · function

```
int32 FProxyMaterialCompiler::Logarithm10(int32 X)
```

Возвращает результат Compiler->Logarithm10 с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1124

```
1124 Возвращает Compiler->Logarithm10(X)
```

<a id="sym-1372957"></a>

## FProxyMaterialCompiler::SquareRoot

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1125 · function

```
int32 FProxyMaterialCompiler::SquareRoot(int32 X)
```

Возвращает результат Compiler->SquareRoot с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1125–1125

```
1125 Возвращает Compiler->SquareRoot(X)
```

<a id="sym-1372958"></a>

## FProxyMaterialCompiler::Length

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1126 · function

```
int32 FProxyMaterialCompiler::Length(int32 X)
```

Возвращает результат Compiler->Length с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1126

```
1126 Возвращает Compiler->Length(X)
```

<a id="sym-1372959"></a>

## FProxyMaterialCompiler::Normalize

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1127 · function

```
int32 FProxyMaterialCompiler::Normalize(int32 X)
```

Возвращает результат Compiler->Normalize с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1127

```
1127 Возвращает Compiler->Normalize(X)
```

<a id="sym-1372960"></a>

## FProxyMaterialCompiler::HsvToRgb

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1128 · function

```
int32 FProxyMaterialCompiler::HsvToRgb(int32 X)
```

Возвращает результат Compiler->HsvToRgb с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1128

```
1128 Возвращает Compiler->HsvToRgb(X)
```

<a id="sym-1372961"></a>

## FProxyMaterialCompiler::RgbToHsv

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1129 · function

```
int32 FProxyMaterialCompiler::RgbToHsv(int32 X)
```

Возвращает результат Compiler->RgbToHsv с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает Compiler->RgbToHsv(X)
```

<a id="sym-1372962"></a>

## FProxyMaterialCompiler::Lerp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1131 · function

```
int32 FProxyMaterialCompiler::Lerp(int32 X,int32 Y,int32 A)
```

Возвращает результат Compiler->Lerp с аргументами X, Y, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1131–1131

```
1131 Возвращает Compiler->Lerp(X, Y, A)
```

<a id="sym-1372963"></a>

## FProxyMaterialCompiler::Min

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1132 · function

```
int32 FProxyMaterialCompiler::Min(int32 A,int32 B)
```

Возвращает результат Compiler->Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1132

```
1132 Возвращает Compiler->Min(A, B)
```

<a id="sym-1372964"></a>

## FProxyMaterialCompiler::Max

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1133 · function

```
int32 FProxyMaterialCompiler::Max(int32 A,int32 B)
```

Возвращает результат Compiler->Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1133

```
1133 Возвращает Compiler->Max(A, B)
```

<a id="sym-1372965"></a>

## FProxyMaterialCompiler::Clamp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1134 · function

```
int32 FProxyMaterialCompiler::Clamp(int32 X,int32 A,int32 B)
```

Возвращает результат Compiler->Clamp с аргументами X, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1134–1134

```
1134 Возвращает Compiler->Clamp(X, A, B)
```

<a id="sym-1372966"></a>

## FProxyMaterialCompiler::Saturate

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1135 · function

```
int32 FProxyMaterialCompiler::Saturate(int32 X)
```

Возвращает результат Compiler->Saturate с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1135

```
1135 Возвращает Compiler->Saturate(X)
```

<a id="sym-1372967"></a>

## FProxyMaterialCompiler::SmoothStep

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1137 · function

```
int32 FProxyMaterialCompiler::SmoothStep(int32 X,int32 Y,int32 A)
```

Возвращает результат Compiler->SmoothStep с аргументами X, Y, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1137

```
1137 Возвращает Compiler->SmoothStep(X, Y, A)
```

<a id="sym-1372968"></a>

## FProxyMaterialCompiler::Step

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1138 · function

```
int32 FProxyMaterialCompiler::Step(int32 Y,int32 X)
```

Возвращает результат Compiler->Step с аргументами Y, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1138

```
1138 Возвращает Compiler->Step(Y, X)
```

<a id="sym-1372969"></a>

## FProxyMaterialCompiler::InvLerp

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1139 · function

```
int32 FProxyMaterialCompiler::InvLerp(int32 X,int32 Y,int32 A)
```

Возвращает результат Compiler->InvLerp с аргументами X, Y, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1139

```
1139 Возвращает Compiler->InvLerp(X, Y, A)
```

<a id="sym-1372970"></a>

## FProxyMaterialCompiler::ComponentMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1141 · function

```
int32 FProxyMaterialCompiler::ComponentMask(int32 Vector,bool R,bool G,bool B,bool A)
```

Возвращает результат Compiler->ComponentMask с аргументами Vector, R, G, B, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1141–1141

```
1141 Возвращает Compiler->ComponentMask(Vector, R, G, B, A)
```

<a id="sym-1372971"></a>

## FProxyMaterialCompiler::VectorComponent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1142 · function

```
int32 FProxyMaterialCompiler::VectorComponent(int32 Vector,int32 Component)
```

Возвращает результат Compiler->VectorComponent с аргументами Vector, Component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1142–1142

```
1142 Возвращает Compiler->VectorComponent(Vector, Component)
```

<a id="sym-1372972"></a>

## FProxyMaterialCompiler::BitfieldExtract

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1143 · function

```
int32 FProxyMaterialCompiler::BitfieldExtract(int32 Value,int32 BitOffset,int32 BitCount)
```

Возвращает результат Compiler->BitfieldExtract с аргументами Value, BitOffset, BitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1143

```
1143 Возвращает Compiler->BitfieldExtract(Value, BitOffset, BitCount)
```

<a id="sym-1372973"></a>

## FProxyMaterialCompiler::AppendVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1144 · function

```
int32 FProxyMaterialCompiler::AppendVector(int32 A,int32 B)
```

Возвращает результат Compiler->AppendVector с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1144

```
1144 Возвращает Compiler->AppendVector(A, B)
```

<a id="sym-1372974"></a>

## FProxyMaterialCompiler::TransformVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1145 · function

```
int32 FProxyMaterialCompiler::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Возвращает результат Compiler->TransformVector с аргументами SourceCoordBasis, DestCoordBasis, Parameters, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1145–1148

```
1147 Возвращает Compiler->TransformVector(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1372975"></a>

## FProxyMaterialCompiler::TransformPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1149 · function

```
int32 FProxyMaterialCompiler::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

Возвращает результат Compiler->TransformPosition с аргументами SourceCoordBasis, DestCoordBasis, Parameters, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1149–1152

```
1151 Возвращает Compiler->TransformPosition(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-1372976"></a>

## FProxyMaterialCompiler::TransformNormalFromRequestedBasisToWorld

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1153 · function

```
int32 FProxyMaterialCompiler::TransformNormalFromRequestedBasisToWorld(int32 NormalCodeChunk)
```

Возвращает результат Compiler->TransformNormalFromRequestedBasisToWorld с аргументами NormalCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1153–1153

```
1153 Возвращает Compiler->TransformNormalFromRequestedBasisToWorld(NormalCodeChunk)
```

<a id="sym-1372977"></a>

## FProxyMaterialCompiler::DynamicParameter

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1155 · function

```
int32 FProxyMaterialCompiler::DynamicParameter(FLinearColor & DefaultValue,uint32 ParameterIndex=0)
```

Возвращает результат Compiler->DynamicParameter с аргументами DefaultValue, ParameterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1155

```
1155 Возвращает Compiler->DynamicParameter(DefaultValue, ParameterIndex)
```

<a id="sym-1372978"></a>

## FProxyMaterialCompiler::LightmapUVs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1156 · function

```
int32 FProxyMaterialCompiler::LightmapUVs()
```

Возвращает результат Compiler->LightmapUVs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1156

```
1156 Возвращает Compiler->LightmapUVs()
```

<a id="sym-1372979"></a>

## FProxyMaterialCompiler::PrecomputedAOMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1157 · function

```
int32 FProxyMaterialCompiler::PrecomputedAOMask()
```

Возвращает результат Compiler->PrecomputedAOMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1157

```
1157 Возвращает Compiler->PrecomputedAOMask()
```

<a id="sym-1372980"></a>

## FProxyMaterialCompiler::GIReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1159 · function

```
int32 FProxyMaterialCompiler::GIReplace(int32 Direct,int32 StaticIndirect,int32 DynamicIndirect)
```

Возвращает результат Compiler->GIReplace с аргументами Direct, StaticIndirect, DynamicIndirect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1159

```
1159 Возвращает Compiler->GIReplace(Direct, StaticIndirect, DynamicIndirect)
```

<a id="sym-1372981"></a>

## FProxyMaterialCompiler::ShadowReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1160 · function

```
int32 FProxyMaterialCompiler::ShadowReplace(int32 Default,int32 Shadow)
```

Возвращает результат Compiler->ShadowReplace с аргументами Default, Shadow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1160

```
1160 Возвращает Compiler->ShadowReplace(Default, Shadow)
```

<a id="sym-1372982"></a>

## FProxyMaterialCompiler::NaniteReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1161 · function

```
int32 FProxyMaterialCompiler::NaniteReplace(int32 Default,int32 Nanite)
```

Возвращает результат Compiler->NaniteReplace с аргументами Default, Nanite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1161

```
1161 Возвращает Compiler->NaniteReplace(Default, Nanite)
```

<a id="sym-1372983"></a>

## FProxyMaterialCompiler::MaterialCache

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1162 · function

```
int32 FProxyMaterialCompiler::MaterialCache(int32 Default,int32 MaterialCache)
```

Возвращает результат Compiler->MaterialCache с аргументами Default, MaterialCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1162

```
1162 Возвращает Compiler->MaterialCache(Default, MaterialCache)
```

<a id="sym-1372984"></a>

## FProxyMaterialCompiler::RayTracingQualitySwitchReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1163 · function

```
int32 FProxyMaterialCompiler::RayTracingQualitySwitchReplace(int32 Normal,int32 RayTraced)
```

Возвращает результат Compiler->RayTracingQualitySwitchReplace с аргументами Normal, RayTraced. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1163

```
1163 Возвращает Compiler->RayTracingQualitySwitchReplace(Normal, RayTraced)
```

<a id="sym-1372985"></a>

## FProxyMaterialCompiler::PathTracingQualitySwitchReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1164 · function

```
int32 FProxyMaterialCompiler::PathTracingQualitySwitchReplace(int32 Normal,int32 PathTraced)
```

Возвращает результат Compiler->PathTracingQualitySwitchReplace с аргументами Normal, PathTraced. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1164–1164

```
1164 Возвращает Compiler->PathTracingQualitySwitchReplace(Normal, PathTraced)
```

<a id="sym-1372986"></a>

## FProxyMaterialCompiler::PathTracingRayTypeSwitch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1165 · function

```
int32 FProxyMaterialCompiler::PathTracingRayTypeSwitch(int32 Main,int32 Shadow,int32 IndirectDiffuse,int32 IndirectSpecular,int32 IndirectVolume)
```

Возвращает результат Compiler->PathTracingRayTypeSwitch с аргументами Main, Shadow, IndirectDiffuse, IndirectSpecular, IndirectVolume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1165

```
1165 Возвращает Compiler->PathTracingRayTypeSwitch(Main, Shadow, IndirectDiffuse, IndirectSpecular, IndirectVolume)
```

<a id="sym-1372987"></a>

## FProxyMaterialCompiler::LightmassReplace

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1166 · function

```
int32 FProxyMaterialCompiler::LightmassReplace(int32 Realtime,int32 Lightmass)
```

Возвращает результат Compiler->LightmassReplace с аргументами Realtime, Lightmass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1166–1166

```
1166 Возвращает Compiler->LightmassReplace(Realtime, Lightmass)
```

<a id="sym-1372988"></a>

## FProxyMaterialCompiler::ReflectionCapturePassSwitch

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1167 · function

```
int32 FProxyMaterialCompiler::ReflectionCapturePassSwitch(int32 Default,int32 Reflection)
```

Возвращает результат Compiler->ReflectionCapturePassSwitch с аргументами Default, Reflection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1167

```
1167 Возвращает Compiler->ReflectionCapturePassSwitch(Default, Reflection)
```

<a id="sym-1372989"></a>

## FProxyMaterialCompiler::ObjectOrientation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1169 · function

```
int32 FProxyMaterialCompiler::ObjectOrientation()
```

Возвращает результат Compiler->ObjectOrientation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1169

```
1169 Возвращает Compiler->ObjectOrientation()
```

<a id="sym-1372990"></a>

## FProxyMaterialCompiler::RotateAboutAxis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1170 · function

```
int32 FProxyMaterialCompiler::RotateAboutAxis(int32 NormalizedRotationAxisAndAngleIndex,int32 PositionOnAxisIndex,int32 PositionIndex)
```

Возвращает результат Compiler->RotateAboutAxis с аргументами NormalizedRotationAxisAndAngleIndex, PositionOnAxisIndex, PositionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает Compiler->RotateAboutAxis(NormalizedRotationAxisAndAngleIndex, PositionOnAxisIndex, PositionIndex)
```

<a id="sym-1372991"></a>

## FProxyMaterialCompiler::TwoSidedSign

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1174 · function

```
int32 FProxyMaterialCompiler::TwoSidedSign()
```

Возвращает результат Compiler->TwoSidedSign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1174

```
1174 Возвращает Compiler->TwoSidedSign()
```

<a id="sym-1372992"></a>

## FProxyMaterialCompiler::VertexNormal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1175 · function

```
int32 FProxyMaterialCompiler::VertexNormal()
```

Возвращает результат Compiler->VertexNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1175

```
1175 Возвращает Compiler->VertexNormal()
```

<a id="sym-1372993"></a>

## FProxyMaterialCompiler::VertexTangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1176 · function

```
int32 FProxyMaterialCompiler::VertexTangent()
```

Возвращает результат Compiler->VertexTangent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1176

```
1176 Возвращает Compiler->VertexTangent()
```

<a id="sym-1372994"></a>

## FProxyMaterialCompiler::PixelNormalWS

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1177 · function

```
int32 FProxyMaterialCompiler::PixelNormalWS()
```

Возвращает результат Compiler->PixelNormalWS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1177

```
1177 Возвращает Compiler->PixelNormalWS()
```

<a id="sym-1372995"></a>

## FProxyMaterialCompiler::IsFirstPerson

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1178 · function

```
int32 FProxyMaterialCompiler::IsFirstPerson()
```

Возвращает результат Compiler->IsFirstPerson без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1178

```
1178 Возвращает Compiler->IsFirstPerson()
```

<a id="sym-1372996"></a>

## FProxyMaterialCompiler::CustomExpression

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1180 · function

```
int32 FProxyMaterialCompiler::CustomExpression(class UMaterialExpressionCustom * Custom,int32 OutputIndex,TArray<int32> & CompiledInputs)
```

Возвращает результат Compiler->CustomExpression с аргументами Custom, OutputIndex, CompiledInputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1180

```
1180 Возвращает Compiler->CustomExpression(Custom, OutputIndex, CompiledInputs)
```

<a id="sym-1372997"></a>

## FProxyMaterialCompiler::CustomOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1181 · function

```
int32 FProxyMaterialCompiler::CustomOutput(class UMaterialExpressionCustomOutput * Custom,int32 OutputIndex,int32 OutputCode,EMaterialCustomOutputFlags Flags)
```

Возвращает результат Compiler->CustomOutput с аргументами Custom, OutputIndex, OutputCode, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1181–1181

```
1181 Возвращает Compiler->CustomOutput(Custom, OutputIndex, OutputCode, Flags)
```

<a id="sym-1372998"></a>

## FProxyMaterialCompiler::PushRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1183 · function

```
int32 FProxyMaterialCompiler::PushRuntimeVirtualTextureOutput()
```

Возвращает результат Compiler->PushRuntimeVirtualTextureOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1183

```
1183 Возвращает Compiler->PushRuntimeVirtualTextureOutput()
```

<a id="sym-1372999"></a>

## FProxyMaterialCompiler::PopRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1184 · function

```
int32 FProxyMaterialCompiler::PopRuntimeVirtualTextureOutput(uint8 AttributeMask)
```

Возвращает результат Compiler->PopRuntimeVirtualTextureOutput с аргументами AttributeMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1184

```
1184 Возвращает Compiler->PopRuntimeVirtualTextureOutput(AttributeMask)
```

<a id="sym-1373000"></a>

## FProxyMaterialCompiler::IsInRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1185 · function

```
bool FProxyMaterialCompiler::IsInRuntimeVirtualTextureOutput() const
```

Возвращает результат Compiler->IsInRuntimeVirtualTextureOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1185–1185

```
1185 Возвращает Compiler->IsInRuntimeVirtualTextureOutput()
```

