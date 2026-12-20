# Записи 198001–199000

[По модулям](README.md) · [Предыдущий том](symbols-0198.md) · [Следующий том](symbols-0200.md)

<a id="sym-198001"></a>

## TGLTFVector4::TGLTFVector4

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFVector.h, строка 76 · function

```
TGLTFVector4::TGLTFVector4(ComponentType X,ComponentType Y,ComponentType Z,ComponentType W)
```

AST · строки 76–86

```
82 Инициализирует — : X(X) , Y(Y) , Z(Z) , W(W)
86 Пустое тело функции.
```

<a id="sym-198002"></a>

## UGLTFAnimSequenceExporter::UGLTFAnimSequenceExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFAnimSequenceExporter.h, строка 17 · prototype

```
UE_API UGLTFAnimSequenceExporter::UGLTFAnimSequenceExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197250)

<a id="sym-198003"></a>

## UGLTFAnimSequenceExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFAnimSequenceExporter.h, строка 19 · prototype

```
UE_API bool UGLTFAnimSequenceExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197251)

<a id="sym-198004"></a>

## FGLTFExportMessages::GENERATED_USTRUCT_BODY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 17 · prototype

```
FGLTFExportMessages::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-198005"></a>

## UGLTFExporter::UGLTFExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 36 · prototype

```
UE_API UGLTFExporter::UGLTFExporter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0198.md#sym-197252)

<a id="sym-198006"></a>

## UGLTFExporter::ExportBinary

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 38 · prototype

```
UE_API bool UGLTFExporter::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Archive,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-0198.md#sym-197253)

<a id="sym-198007"></a>

## UGLTFExporter::ExportToGLTF

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 52 · prototype

```
UE_API bool UGLTFExporter::ExportToGLTF(UObject * Object,const FString & FilePath,const UGLTFExportOptions * Options,const TSet<AActor * > & SelectedActors,FGLTFExportMessages & OutMessages)
```

[Разбор связанной реализации](symbols-0198.md#sym-197254)

Комментарий исходника

```
Export the specified object to a glTF file (.gltf or .glb)

@param Object          The object to export (supported types are UMaterialInterface, UStaticMesh, USkeletalMesh, UWorld, UAnimSequence, ULevelSequence, ULevelVariantSets). Will default to the currently active world if null.
@param FilePath        The filename on disk to save as. Associated textures and binary files will be saved in the same folder, unless file extension is .glb - which results in a self-contained binary file.
@param Options         The various options to use during export. Will default to the project's user-specific editor settings if null.
@param SelectedActors  The set of actors to export, only applicable if the object to export is a UWorld. An empty set results in the export of all actors.
@param OutMessages     The resulting log messages from the export.

@return true if the object was successfully exported
```

<a id="sym-198008"></a>

## UGLTFExporter::ExportToGLTF

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 64 · prototype

```
UE_API bool UGLTFExporter::ExportToGLTF(UObject * Object,const FString & FilePath,const UGLTFExportOptions * Options=nullptr,const TSet<AActor * > & SelectedActors={})
```

[Разбор связанной реализации](symbols-0198.md#sym-197255)

Комментарий исходника

```
Export the specified object to a glTF file (.gltf or .glb)

@param Object          The object to export (supported types are UMaterialInterface, UStaticMesh, USkeletalMesh, UWorld, UAnimSequence, ULevelSequence, ULevelVariantSets). Will default to the currently active world if null.
@param FilePath        The filename on disk to save as. Associated textures and binary files will be saved in the same folder, unless file extension is .glb - which results in a self-contained binary file.
@param Options         The various options to use during export. Will default to the project's user-specific editor settings if null.
@param SelectedActors  The set of actors to export, only applicable if the object to export is a UWorld. An empty set results in the export of all actors.

@return true if the object was successfully exported
```

<a id="sym-198009"></a>

## UGLTFExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 68 · prototype

```
UE_API bool UGLTFExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197256)

<a id="sym-198010"></a>

## UGLTFExporter::GetExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 72 · prototype

```
const UGLTFExportOptions * UGLTFExporter::GetExportOptions()
```

[Разбор связанной реализации](symbols-0198.md#sym-197257)

<a id="sym-198011"></a>

## UGLTFExporter::GetFilePath

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 74 · prototype

```
FString UGLTFExporter::GetFilePath() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197258)

<a id="sym-198012"></a>

## UGLTFExporter::IsAutomated

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFExporter.h, строка 75 · prototype

```
bool UGLTFExporter::IsAutomated() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197259)

<a id="sym-198013"></a>

## UGLTFLevelExporter::UGLTFLevelExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelExporter.h, строка 17 · prototype

```
UE_API UGLTFLevelExporter::UGLTFLevelExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197282)

<a id="sym-198014"></a>

## UGLTFLevelExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelExporter.h, строка 19 · prototype

```
UE_API bool UGLTFLevelExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197283)

<a id="sym-198015"></a>

## UGLTFLevelSequenceExporter::UGLTFLevelSequenceExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelSequenceExporter.h, строка 17 · prototype

```
UE_API UGLTFLevelSequenceExporter::UGLTFLevelSequenceExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197284)

<a id="sym-198016"></a>

## UGLTFLevelSequenceExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelSequenceExporter.h, строка 19 · prototype

```
UE_API bool UGLTFLevelSequenceExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197285)

<a id="sym-198017"></a>

## UGLTFLevelVariantSetsExporter::UGLTFLevelVariantSetsExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelVariantSetsExporter.h, строка 17 · prototype

```
UE_API UGLTFLevelVariantSetsExporter::UGLTFLevelVariantSetsExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197286)

<a id="sym-198018"></a>

## UGLTFLevelVariantSetsExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFLevelVariantSetsExporter.h, строка 19 · prototype

```
UE_API bool UGLTFLevelVariantSetsExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197287)

<a id="sym-198019"></a>

## UGLTFMaterialExporter::UGLTFMaterialExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFMaterialExporter.h, строка 19 · prototype

```
UE_API UGLTFMaterialExporter::UGLTFMaterialExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197288)

<a id="sym-198020"></a>

## UGLTFMaterialExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFMaterialExporter.h, строка 21 · prototype

```
UE_API bool UGLTFMaterialExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197289)

<a id="sym-198021"></a>

## UGLTFSkeletalMeshExporter::UGLTFSkeletalMeshExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFSkeletalMeshExporter.h, строка 17 · prototype

```
UE_API UGLTFSkeletalMeshExporter::UGLTFSkeletalMeshExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197290)

<a id="sym-198022"></a>

## UGLTFSkeletalMeshExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFSkeletalMeshExporter.h, строка 19 · prototype

```
UE_API bool UGLTFSkeletalMeshExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197291)

<a id="sym-198023"></a>

## UGLTFStaticMeshExporter::UGLTFStaticMeshExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFStaticMeshExporter.h, строка 17 · prototype

```
UE_API UGLTFStaticMeshExporter::UGLTFStaticMeshExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197292)

<a id="sym-198024"></a>

## UGLTFStaticMeshExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Exporters/GLTFStaticMeshExporter.h, строка 19 · prototype

```
UE_API bool UGLTFStaticMeshExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197293)

<a id="sym-198025"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/GLTFExporterModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGLTFExporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-198026"></a>

## IGLTFExporterModule::Get

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/GLTFExporterModule.h, строка 27 · function

```
IGLTFExporterModule & IGLTFExporterModule::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked<IGLTFExporterModule>(GLTFEXPORTER_MODULE_NAME)
```

<a id="sym-198027"></a>

## IGLTFExporterModule::IsAvailable

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/GLTFExporterModule.h, строка 37 · function

```
bool IGLTFExporterModule::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded(GLTFEXPORTER_MODULE_NAME)
```

<a id="sym-198028"></a>

## FGLTFJsonAccessor::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAccessor.h, строка 24 · prototype

```
UE_API void FGLTFJsonAccessor::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197298)

<a id="sym-198029"></a>

## FGLTFJsonAccessor::FGLTFJsonAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAccessor.h, строка 30 · function

```
FGLTFJsonAccessor::FGLTFJsonAccessor(int32 Index)
```

AST · строки 30–42

```
31 Инициализирует — : IGLTFJsonIndexedObject(Index) , BufferView(nullptr) , ByteOffset(0) , Count(0) , Type(EGLTFJsonAccessorType::None) , ComponentType(EGLTFJsonComponentType::None) , bNormalized(false) , MinMaxLength(0) , Min{0} , Max{0}
41 Пустое тело функции.
```

<a id="sym-198030"></a>

## FGLTFJsonAnimationChannelTarget::FGLTFJsonAnimationChannelTarget

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 14 · function

```
FGLTFJsonAnimationChannelTarget::FGLTFJsonAnimationChannelTarget()
```

AST · строки 14–18

```
15 Инициализирует — : Node(nullptr) , Path(EGLTFJsonTargetPath::None)
17 Пустое тело функции.
```

<a id="sym-198031"></a>

## FGLTFJsonAnimationChannelTarget::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 20 · prototype

```
UE_API void FGLTFJsonAnimationChannelTarget::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197299)

<a id="sym-198032"></a>

## FGLTFJsonAnimationChannel::FGLTFJsonAnimationChannel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 28 · function

```
FGLTFJsonAnimationChannel::FGLTFJsonAnimationChannel()
```

AST · строки 28–31

```
29 Инициализирует — : Sampler(nullptr)
30 Пустое тело функции.
```

<a id="sym-198033"></a>

## FGLTFJsonAnimationChannel::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 33 · prototype

```
UE_API void FGLTFJsonAnimationChannel::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197300)

<a id="sym-198034"></a>

## FGLTFJsonAnimationSampler::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 43 · prototype

```
UE_API void FGLTFJsonAnimationSampler::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197301)

<a id="sym-198035"></a>

## FGLTFJsonAnimationSampler::FGLTFJsonAnimationSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 49 · function

```
FGLTFJsonAnimationSampler::FGLTFJsonAnimationSampler(int32 Index)
```

AST · строки 49–55

```
50 Инициализирует — : IGLTFJsonIndexedObject(Index) , Input(nullptr) , Output(nullptr) , Interpolation(EGLTFJsonInterpolation::Linear)
54 Пустое тело функции.
```

<a id="sym-198036"></a>

## FGLTFJsonAnimation::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 65 · prototype

```
UE_API void FGLTFJsonAnimation::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197302)

<a id="sym-198037"></a>

## FGLTFJsonAnimation::FGLTFJsonAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAnimation.h, строка 71 · function

```
FGLTFJsonAnimation::FGLTFJsonAnimation(int32 Index)
```

AST · строки 71–74

```
72 Инициализирует — : IGLTFJsonIndexedObject(Index)
73 Пустое тело функции.
```

<a id="sym-198038"></a>

## IGLTFJsonArray::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonArray.h, строка 11 · prototype

```
UE_API void IGLTFJsonArray::WriteValue(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197303)

<a id="sym-198039"></a>

## IGLTFJsonArray::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonArray.h, строка 13 · prototype

```
void IGLTFJsonArray::WriteArray(IGLTFJsonWriter & Writer) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198040"></a>

## FGLTFJsonAsset::FGLTFJsonAsset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAsset.h, строка 15 · function

```
FGLTFJsonAsset::FGLTFJsonAsset()
```

AST · строки 15–18

```
16 Инициализирует — : Version(TEXT("2.0"))
17 Пустое тело функции.
```

<a id="sym-198041"></a>

## FGLTFJsonAsset::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonAsset.h, строка 20 · prototype

```
UE_API void FGLTFJsonAsset::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197304)

<a id="sym-198042"></a>

## FGLTFJsonBuffer::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonBuffer.h, строка 16 · prototype

```
UE_API void FGLTFJsonBuffer::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197305)

<a id="sym-198043"></a>

## FGLTFJsonBuffer::FGLTFJsonBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonBuffer.h, строка 22 · function

```
FGLTFJsonBuffer::FGLTFJsonBuffer(int32 Index)
```

AST · строки 22–26

```
23 Инициализирует — : IGLTFJsonIndexedObject(Index) , ByteLength(0)
25 Пустое тело функции.
```

<a id="sym-198044"></a>

## FGLTFJsonBufferView::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonBufferView.h, строка 21 · prototype

```
UE_API void FGLTFJsonBufferView::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197306)

<a id="sym-198045"></a>

## FGLTFJsonBufferView::FGLTFJsonBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonBufferView.h, строка 27 · function

```
FGLTFJsonBufferView::FGLTFJsonBufferView(int32 Index)
```

AST · строки 27–35

```
28 Инициализирует — : IGLTFJsonIndexedObject(Index) , Buffer(nullptr) , ByteLength(0) , ByteOffset(0) , ByteStride(0) , Target(EGLTFJsonBufferTarget::None)
34 Пустое тело функции.
```

<a id="sym-198046"></a>

## FGLTFJsonOrthographic::FGLTFJsonOrthographic

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 16 · function

```
FGLTFJsonOrthographic::FGLTFJsonOrthographic()
```

AST · строки 16–22

```
17 Инициализирует — : XMag(0) , YMag(0) , ZFar(0) , ZNear(0)
21 Пустое тело функции.
```

<a id="sym-198047"></a>

## FGLTFJsonOrthographic::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 24 · prototype

```
UE_API void FGLTFJsonOrthographic::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197307)

<a id="sym-198048"></a>

## FGLTFJsonPerspective::FGLTFJsonPerspective

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 34 · function

```
FGLTFJsonPerspective::FGLTFJsonPerspective()
```

AST · строки 34–40

```
35 Инициализирует — : AspectRatio(0) , YFov(0) , ZFar(0) , ZNear(0)
39 Пустое тело функции.
```

<a id="sym-198049"></a>

## FGLTFJsonPerspective::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 42 · prototype

```
UE_API void FGLTFJsonPerspective::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197308)

<a id="sym-198050"></a>

## FGLTFJsonCamera::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 53 · prototype

```
UE_API void FGLTFJsonCamera::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197309)

<a id="sym-198051"></a>

## FGLTFJsonCamera::FGLTFJsonCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonCamera.h, строка 59 · function

```
FGLTFJsonCamera::FGLTFJsonCamera(int32 Index)
```

AST · строки 59–63

```
60 Инициализирует — : IGLTFJsonIndexedObject(Index) , Type(EGLTFJsonCameraType::None)
62 Пустое тело функции.
```

<a id="sym-198052"></a>

## TGLTFJsonColor::TGLTFJsonColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 14 · function

```
TGLTFJsonColor::TGLTFJsonColor(const BaseType & Other)
```

AST · строки 14–17

```
15 Инициализирует — : BaseType(Other)
16 Пустое тело функции.
```

<a id="sym-198053"></a>

## TGLTFJsonColor::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 19 · function

```
TGLTFJsonColor & TGLTFJsonColor::operator =(const BaseType & Other)
```

Границы Ctags · строки 19–23

```
21 Записывает в *static_cast<BaseType*>(this) значение Other
22 Возвращает *this
```

<a id="sym-198054"></a>

## TGLTFJsonColor::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 25 · function

```
bool TGLTFJsonColor::operator ==(const BaseType & Other) const
```

AST · строки 25–36

```
27 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
29   Если (BaseType::Components[i] != Other.Components[i])
31     Возвращает false
35 Возвращает true
```

<a id="sym-198055"></a>

## TGLTFJsonColor::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 38 · function

```
bool TGLTFJsonColor::operator !=(const BaseType & Other) const
```

AST · строки 38–41

```
40 Возвращает !(*this == Other)
```

<a id="sym-198056"></a>

## TGLTFJsonColor::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 43 · function

```
void TGLTFJsonColor::WriteArray(IGLTFJsonWriter & Writer) const
```

AST · строки 43–49

```
45 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
47   Вызывает Writer.Write(BaseType::Components[i])
```

<a id="sym-198057"></a>

## TGLTFJsonColor::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonColor.h, строка 51 · function

```
bool TGLTFJsonColor::IsNearlyEqual(const BaseType & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 51–62

```
53 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
55   Если (!FMath::IsNearlyEqual(BaseType::Components[i], Other.Components[i], Tolerance))
57     Возвращает false
61 Возвращает true
```

<a id="sym-198058"></a>

## FGLTFJsonImage::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonImage.h, строка 18 · prototype

```
UE_API void FGLTFJsonImage::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197310)

<a id="sym-198059"></a>

## FGLTFJsonImage::FGLTFJsonImage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonImage.h, строка 24 · function

```
FGLTFJsonImage::FGLTFJsonImage(int32 Index)
```

AST · строки 24–29

```
25 Инициализирует — : IGLTFJsonIndexedObject(Index) , MimeType(EGLTFJsonMimeType::None) , BufferView(nullptr)
28 Пустое тело функции.
```

<a id="sym-198060"></a>

## IGLTFJsonIndexedObject::IGLTFJsonIndexedObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObject.h, строка 13 · function

```
IGLTFJsonIndexedObject::IGLTFJsonIndexedObject(int32 Index)
```

AST · строки 13–16

```
14 Инициализирует — : Index(Index)
15 Пустое тело функции.
```

<a id="sym-198061"></a>

## TGLTFJsonIndexedObjectArray::TIterator::TIterator

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 18 · function

```
TGLTFJsonIndexedObjectArray::TIterator::TIterator(const IteratorType & Iterator)
```

AST · строки 18–21

```
19 Инициализирует — : Iterator(Iterator)
20 Пустое тело функции.
```

<a id="sym-198062"></a>

## TGLTFJsonIndexedObjectArray::TIterator::operator *

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 23 · function

```
ValueType TGLTFJsonIndexedObjectArray::TIterator::operator *() const
```

AST · строки 23–26

```
25 Возвращает (*Iterator).Get()
```

<a id="sym-198063"></a>

## TGLTFJsonIndexedObjectArray::TIterator::operator ++

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 28 · function

```
TIterator & TGLTFJsonIndexedObjectArray::TIterator::operator ++()
```

Границы Ctags · строки 28–32

```
30 Операция — ++Iterator
31 Возвращает *this
```

<a id="sym-198064"></a>

## TGLTFJsonIndexedObjectArray::TIterator::operator --

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 34 · function

```
TIterator & TGLTFJsonIndexedObjectArray::TIterator::operator --()
```

Границы Ctags · строки 34–38

```
36 Операция — --Iterator
37 Возвращает *this
```

<a id="sym-198065"></a>

## TGLTFJsonIndexedObjectArray::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 40 · function

```
bool TGLTFJsonIndexedObjectArray::operator !=(const TIterator & A,const TIterator & B)
```

Результат определяет оператор != для левого операнда A.Iterator и правого операнда B.Iterator.

AST · строки 40–43

```
42 Возвращает A.Iterator != B.Iterator
```

<a id="sym-198066"></a>

## TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 53 · prototype

```
TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198067"></a>

## TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 54 · prototype

```
TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray(TGLTFJsonIndexedObjectArray && Other)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198068"></a>

## TGLTFJsonIndexedObjectArray::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 55 · prototype

```
TGLTFJsonIndexedObjectArray & TGLTFJsonIndexedObjectArray::operator =(TGLTFJsonIndexedObjectArray && Other)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-198069"></a>

## TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 57 · prototype

```
TGLTFJsonIndexedObjectArray::TGLTFJsonIndexedObjectArray(const TGLTFJsonIndexedObjectArray &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-198070"></a>

## TGLTFJsonIndexedObjectArray::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 58 · prototype

```
TGLTFJsonIndexedObjectArray & TGLTFJsonIndexedObjectArray::operator =(const TGLTFJsonIndexedObjectArray &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-198071"></a>

## TGLTFJsonIndexedObjectArray::Add

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 60 · function

```
ElementType * TGLTFJsonIndexedObjectArray::Add()
```

AST · строки 60–65

```
62 Объявляет — ElementType* Element = new ElementType(Array.Num());
63 Вызывает Array.Add(TUniquePtr<ElementType>(Element))
64 Возвращает Element
```

<a id="sym-198072"></a>

## TGLTFJsonIndexedObjectArray::Remove

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 68 · function

```
void TGLTFJsonIndexedObjectArray::Remove(int32 Index)
```

Передаёт управление Array.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Array.RemoveAt(Index)
```

<a id="sym-198073"></a>

## TGLTFJsonIndexedObjectArray::FixElementIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 73 · function

```
void TGLTFJsonIndexedObjectArray::FixElementIndices()
```

AST · строки 73–79

```
75 Цикл — for (size_t ElementIndex = 0; ElementIndex < Array.Num(); ElementIndex++)
77   Записывает в Array[ElementIndex]->Index значение ElementIndex
```

<a id="sym-198074"></a>

## TGLTFJsonIndexedObjectArray::IsValidIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 81 · function

```
bool TGLTFJsonIndexedObjectArray::IsValidIndex(SizeType Index) const
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-198075"></a>

## TGLTFJsonIndexedObjectArray::Num

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 86 · function

```
SizeType TGLTFJsonIndexedObjectArray::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Array.Num()
```

<a id="sym-198076"></a>

## TGLTFJsonIndexedObjectArray::Contains

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 91 · function

```
bool TGLTFJsonIndexedObjectArray::Contains(const ElementType * Element) const
```

AST · строки 91–97

```
93 Объявляет — TUniquePtr<ElementType> TempPtr(Element);
94 Объявляет — const bool Result = Array.Contains(TempPtr);
95 Операция — (void)TempPtr.Release()
96 Возвращает Result
```

<a id="sym-198077"></a>

## TGLTFJsonIndexedObjectArray::Find

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 99 · function

```
SizeType TGLTFJsonIndexedObjectArray::Find(const ElementType * Element) const
```

AST · строки 99–105

```
101 Объявляет — TUniquePtr<ElementType> TempPtr(Element);
102 Объявляет — const SizeType Result = Array.Find(TempPtr);
103 Операция — (void)TempPtr.Release()
104 Возвращает Result
```

<a id="sym-198078"></a>

## TGLTFJsonIndexedObjectArray::operator []

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 107 · function

```
ElementType * TGLTFJsonIndexedObjectArray::operator [](SizeType Index)
```

AST · строки 107–110

```
109 Возвращает Array[Index].Get()
```

<a id="sym-198079"></a>

## TGLTFJsonIndexedObjectArray::operator []

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 112 · function

```
const ElementType * TGLTFJsonIndexedObjectArray::operator [](SizeType Index) const
```

AST · строки 112–115

```
114 Возвращает Array[Index].Get()
```

<a id="sym-198080"></a>

## TGLTFJsonIndexedObjectArray::begin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 117 · function

```
IteratorType TGLTFJsonIndexedObjectArray::begin()
```

AST · строки 117–117

```
117 Возвращает IteratorType(Array.begin())
```

<a id="sym-198081"></a>

## TGLTFJsonIndexedObjectArray::end

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 118 · function

```
IteratorType TGLTFJsonIndexedObjectArray::end()
```

AST · строки 118–118

```
118 Возвращает IteratorType(Array.end())
```

<a id="sym-198082"></a>

## TGLTFJsonIndexedObjectArray::begin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 119 · function

```
ConstIteratorType TGLTFJsonIndexedObjectArray::begin() const
```

AST · строки 119–119

```
119 Возвращает ConstIteratorType(Array.begin())
```

<a id="sym-198083"></a>

## TGLTFJsonIndexedObjectArray::end

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 120 · function

```
ConstIteratorType TGLTFJsonIndexedObjectArray::end() const
```

AST · строки 120–120

```
120 Возвращает ConstIteratorType(Array.end())
```

<a id="sym-198084"></a>

## TGLTFJsonIndexedObjectArray::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonIndexedObjectArray.h, строка 122 · function

```
void TGLTFJsonIndexedObjectArray::WriteArray(IGLTFJsonWriter & Writer) const
```

AST · строки 122–128

```
124 Перебор — for (const ElementType* Element : *this)
126   Вызывает Writer.Write(*Element)
```

<a id="sym-198085"></a>

## FGLTFJsonSpotLight::FGLTFJsonSpotLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 14 · function

```
FGLTFJsonSpotLight::FGLTFJsonSpotLight()
```

AST · строки 14–18

```
15 Инициализирует — : InnerConeAngle(0) , OuterConeAngle(HALF_PI)
17 Пустое тело функции.
```

<a id="sym-198086"></a>

## FGLTFJsonSpotLight::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 20 · prototype

```
UE_API void FGLTFJsonSpotLight::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197311)

<a id="sym-198087"></a>

## FGLTFJsonLight::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 36 · prototype

```
UE_API void FGLTFJsonLight::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197312)

<a id="sym-198088"></a>

## FGLTFJsonLight::FGLTFJsonLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 42 · function

```
FGLTFJsonLight::FGLTFJsonLight(int32 Index)
```

AST · строки 42–49

```
43 Инициализирует — : IGLTFJsonIndexedObject(Index) , Type(EGLTFJsonLightType::None) , Color(FGLTFJsonColor3::White) , Intensity(1) , Range(0)
48 Пустое тело функции.
```

<a id="sym-198089"></a>

## FGLTFJsonLightIES::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 62 · prototype

```
UE_API void FGLTFJsonLightIES::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197313)

<a id="sym-198090"></a>

## FGLTFJsonLightIES::FGLTFJsonLightIES

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 68 · function

```
FGLTFJsonLightIES::FGLTFJsonLightIES(int32 Index)
```

AST · строки 68–73

```
69 Инициализирует — : IGLTFJsonIndexedObject(Index) , MimeType(TEXT("application/x-ies-lm-63")) , BufferView(nullptr)
72 Пустое тело функции.
```

<a id="sym-198091"></a>

## FGLTFJsonLightIESInstance::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 81 · prototype

```
UE_API void FGLTFJsonLightIESInstance::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197314)

<a id="sym-198092"></a>

## FGLTFJsonLightIESInstance::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 85 · function

```
bool FGLTFJsonLightIESInstance::HasValue()
```

AST · строки 85–85

```
85 Возвращает LightIES && (LightIES->URI.Len() || LightIES->BufferView)
```

<a id="sym-198093"></a>

## FGLTFJsonLightIESInstance::FGLTFJsonLightIESInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLight.h, строка 91 · function

```
FGLTFJsonLightIESInstance::FGLTFJsonLightIESInstance(int32 Index)
```

AST · строки 91–96

```
92 Инициализирует — : IGLTFJsonIndexedObject(Index) , Multiplier(1) , LightIES(nullptr)
95 Пустое тело функции.
```

<a id="sym-198094"></a>

## FGLTFJsonLightMap::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLightMap.h, строка 18 · prototype

```
UE_API void FGLTFJsonLightMap::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197315)

<a id="sym-198095"></a>

## FGLTFJsonLightMap::FGLTFJsonLightMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonLightMap.h, строка 24 · function

```
FGLTFJsonLightMap::FGLTFJsonLightMap(int32 Index)
```

AST · строки 24–30

```
25 Инициализирует — : IGLTFJsonIndexedObject(Index) , LightMapScale(FGLTFJsonVector4::One) , LightMapAdd(FGLTFJsonVector4::Zero) , CoordinateScaleBias({ 1, 1, 0, 0 })
29 Пустое тело функции.
```

<a id="sym-198096"></a>

## FGLTFJsonTextureInfo::FGLTFJsonTextureInfo

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 17 · function

```
FGLTFJsonTextureInfo::FGLTFJsonTextureInfo()
```

AST · строки 17–21

```
18 Инициализирует — : Index(nullptr) , TexCoord(0)
20 Пустое тело функции.
```

<a id="sym-198097"></a>

## FGLTFJsonTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 23 · prototype

```
UE_API void FGLTFJsonTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197316)

<a id="sym-198098"></a>

## FGLTFJsonNormalTextureInfo::FGLTFJsonNormalTextureInfo

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 30 · function

```
FGLTFJsonNormalTextureInfo::FGLTFJsonNormalTextureInfo()
```

AST · строки 30–33

```
31 Инициализирует — : Scale(1)
32 Пустое тело функции.
```

<a id="sym-198099"></a>

## FGLTFJsonNormalTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 35 · prototype

```
UE_API void FGLTFJsonNormalTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197317)

<a id="sym-198100"></a>

## FGLTFJsonOcclusionTextureInfo::FGLTFJsonOcclusionTextureInfo

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 42 · function

```
FGLTFJsonOcclusionTextureInfo::FGLTFJsonOcclusionTextureInfo()
```

AST · строки 42–45

```
43 Инициализирует — : Strength(1)
44 Пустое тело функции.
```

<a id="sym-198101"></a>

## FGLTFJsonOcclusionTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 47 · prototype

```
UE_API void FGLTFJsonOcclusionTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197318)

<a id="sym-198102"></a>

## FGLTFJsonPBRMetallicRoughness::FGLTFJsonPBRMetallicRoughness

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 59 · function

```
FGLTFJsonPBRMetallicRoughness::FGLTFJsonPBRMetallicRoughness()
```

AST · строки 59–64

```
60 Инициализирует — : BaseColorFactor(FGLTFJsonColor4::White) , MetallicFactor(1) , RoughnessFactor(1)
63 Пустое тело функции.
```

<a id="sym-198103"></a>

## FGLTFJsonPBRMetallicRoughness::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 66 · prototype

```
UE_API void FGLTFJsonPBRMetallicRoughness::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197319)

<a id="sym-198104"></a>

## FGLTFJsonClearCoatExtension::FGLTFJsonClearCoatExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 79 · function

```
FGLTFJsonClearCoatExtension::FGLTFJsonClearCoatExtension()
```

AST · строки 79–83

```
80 Инициализирует — : ClearCoatFactor(0) , ClearCoatRoughnessFactor(0)
82 Пустое тело функции.
```

<a id="sym-198105"></a>

## FGLTFJsonClearCoatExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 85 · prototype

```
UE_API void FGLTFJsonClearCoatExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197320)

<a id="sym-198106"></a>

## FGLTFJsonSpecularExtension::FGLTFJsonSpecularExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 96 · function

```
FGLTFJsonSpecularExtension::FGLTFJsonSpecularExtension()
```

AST · строки 96–99

```
97 Инициализирует — : Factor(0.5)
98 Пустое тело функции.
```

<a id="sym-198107"></a>

## FGLTFJsonSpecularExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 102 · function

```
bool FGLTFJsonSpecularExtension::HasValue() const
```

AST · строки 102–102

```
102 Возвращает ((!FMath::IsNearlyEqual(Factor, 0.5f) && !FMath::IsNearlyEqual(Factor, 1.0f)) || Texture.Index != nullptr)
```

<a id="sym-198108"></a>

## FGLTFJsonSpecularExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 104 · prototype

```
UE_API void FGLTFJsonSpecularExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197321)

<a id="sym-198109"></a>

## FGLTFJsonIORExtension::FGLTFJsonIORExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 111 · function

```
FGLTFJsonIORExtension::FGLTFJsonIORExtension()
```

AST · строки 111–114

```
112 Инициализирует — : Value(1.5)
113 Пустое тело функции.
```

<a id="sym-198110"></a>

## FGLTFJsonIORExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 116 · function

```
bool FGLTFJsonIORExtension::HasValue() const
```

AST · строки 116–116

```
116 Возвращает !FMath::IsNearlyEqual(Value, 1.5f)
```

<a id="sym-198111"></a>

## FGLTFJsonIORExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 118 · prototype

```
UE_API void FGLTFJsonIORExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197322)

<a id="sym-198112"></a>

## FGLTFJsonSheenExtension::FGLTFJsonSheenExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 129 · function

```
FGLTFJsonSheenExtension::FGLTFJsonSheenExtension()
```

AST · строки 129–133

```
130 Инициализирует — : ColorFactor(FGLTFJsonColor3::Black) , RoughnessFactor(0)
132 Пустое тело функции.
```

<a id="sym-198113"></a>

## FGLTFJsonSheenExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 135 · function

```
bool FGLTFJsonSheenExtension::HasValue() const
```

AST · строки 135–135

```
135 Возвращает !ColorFactor.IsNearlyEqual(FGLTFJsonColor3::Black) || ColorTexture.Index != nullptr || !FMath::IsNearlyEqual(RoughnessFactor, 0.f) || RoughnessTexture.Index != nullptr
```

<a id="sym-198114"></a>

## FGLTFJsonSheenExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 137 · prototype

```
UE_API void FGLTFJsonSheenExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197323)

<a id="sym-198115"></a>

## FGLTFJsonTransmissionExtension::FGLTFJsonTransmissionExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 145 · function

```
FGLTFJsonTransmissionExtension::FGLTFJsonTransmissionExtension()
```

AST · строки 145–148

```
146 Инициализирует — : Factor(0.f)
147 Пустое тело функции.
```

<a id="sym-198116"></a>

## FGLTFJsonTransmissionExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 150 · function

```
bool FGLTFJsonTransmissionExtension::HasValue() const
```

AST · строки 150–150

```
150 Возвращает !FMath::IsNearlyEqual(Factor, 0.f) || Texture.Index != nullptr
```

<a id="sym-198117"></a>

## FGLTFJsonTransmissionExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 152 · prototype

```
UE_API void FGLTFJsonTransmissionExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197324)

<a id="sym-198118"></a>

## FGLTFJsonSpecularGlossinessExtension::FGLTFJsonSpecularGlossinessExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 164 · function

```
FGLTFJsonSpecularGlossinessExtension::FGLTFJsonSpecularGlossinessExtension()
```

AST · строки 164–169

```
165 Инициализирует — : DiffuseFactor(FGLTFJsonColor4::White) , SpecularFactor(FGLTFJsonColor3::White) , GlossinessFactor(1)
168 Пустое тело функции.
```

<a id="sym-198119"></a>

## FGLTFJsonSpecularGlossinessExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 171 · function

```
bool FGLTFJsonSpecularGlossinessExtension::HasValue() const
```

AST · строки 171–171

```
171 Возвращает !DiffuseFactor.IsNearlyEqual(FGLTFJsonColor4::White) || DiffuseTexture.Index != nullptr || !SpecularFactor.IsNearlyEqual(FGLTFJsonColor3::White) || !FMath::IsNearlyEqual(GlossinessFactor, 1.0f) || SpecularGlossinessTexture.Index != nullptr
```

<a id="sym-198120"></a>

## FGLTFJsonSpecularGlossinessExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 173 · prototype

```
UE_API void FGLTFJsonSpecularGlossinessExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197325)

<a id="sym-198121"></a>

## FGLTFJsonIridescenceExtension::FGLTFJsonIridescenceExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 187 · function

```
FGLTFJsonIridescenceExtension::FGLTFJsonIridescenceExtension()
```

AST · строки 187–193

```
188 Инициализирует — : IridescenceFactor(0.f) , IridescenceIOR(1.3f) , IridescenceThicknessMinimum(100.f) , IridescenceThicknessMaximum(400.f)
192 Пустое тело функции.
```

<a id="sym-198122"></a>

## FGLTFJsonIridescenceExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 195 · function

```
bool FGLTFJsonIridescenceExtension::HasValue() const
```

AST · строки 195–196

```
195 Возвращает !FMath::IsNearlyEqual(IridescenceFactor, 0.f) || IridescenceTexture.Index != nullptr || !FMath::IsNearlyEqual(IridescenceIOR, 1.3f) || !FMath::IsNearlyEqual(IridescenceThicknessMinimum, 100.f) || !FMath::IsNearlyEqual(IridescenceThicknessMaximum, 400.f) || IridescenceThicknessTexture.Index != nullptr
```

<a id="sym-198123"></a>

## FGLTFJsonIridescenceExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 198 · prototype

```
UE_API void FGLTFJsonIridescenceExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197326)

<a id="sym-198124"></a>

## FGLTFJsonAnisotropyExtension::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 207 · function

```
bool FGLTFJsonAnisotropyExtension::HasValue() const
```

AST · строки 207–207

```
207 Возвращает !FMath::IsNearlyEqual(AnisotropyStrength, 0.f) || !FMath::IsNearlyEqual(AnisotropyRotation, 0.f) || AnisotropyTexture.Index != nullptr
```

<a id="sym-198125"></a>

## FGLTFJsonAnisotropyExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 209 · prototype

```
UE_API void FGLTFJsonAnisotropyExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197327)

<a id="sym-198126"></a>

## FGLTFJsonMaterial::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 241 · prototype

```
UE_API void FGLTFJsonMaterial::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197328)

<a id="sym-198127"></a>

## FGLTFJsonMaterial::FGLTFJsonMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterial.h, строка 247 · function

```
FGLTFJsonMaterial::FGLTFJsonMaterial(int32 Index)
```

AST · строки 247–256

```
248 Инициализирует — : IGLTFJsonIndexedObject(Index) , ShadingModel(EGLTFJsonShadingModel::Default) , EmissiveFactor(FGLTFJsonColor3::Black) , EmissiveStrength(1.0f) , AlphaMode(EGLTFJsonAlphaMode::Opaque) , AlphaCutoff(0.5f) , DoubleSided(false)
255 Пустое тело функции.
```

<a id="sym-198128"></a>

## FGLTFJsonMaterialVariantMapping::FGLTFJsonMaterialVariantMapping

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterialVariant.h, строка 14 · function

```
FGLTFJsonMaterialVariantMapping::FGLTFJsonMaterialVariantMapping()
```

AST · строки 14–17

```
15 Инициализирует — : Material(nullptr)
16 Пустое тело функции.
```

<a id="sym-198129"></a>

## FGLTFJsonMaterialVariantMapping::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterialVariant.h, строка 19 · prototype

```
UE_API void FGLTFJsonMaterialVariantMapping::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197329)

<a id="sym-198130"></a>

## FGLTFJsonMaterialVariant::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterialVariant.h, строка 26 · prototype

```
UE_API void FGLTFJsonMaterialVariant::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197330)

<a id="sym-198131"></a>

## FGLTFJsonMaterialVariant::FGLTFJsonMaterialVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMaterialVariant.h, строка 32 · function

```
FGLTFJsonMaterialVariant::FGLTFJsonMaterialVariant(int32 Index)
```

AST · строки 32–35

```
33 Инициализирует — : IGLTFJsonIndexedObject(Index)
34 Пустое тело функции.
```

<a id="sym-198132"></a>

## TGLTFJsonMatrix::TGLTFJsonMatrix

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 14 · function

```
TGLTFJsonMatrix::TGLTFJsonMatrix(const BaseType & Other)
```

AST · строки 14–17

```
15 Инициализирует — : BaseType(Other)
16 Пустое тело функции.
```

<a id="sym-198133"></a>

## TGLTFJsonMatrix::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 19 · function

```
TGLTFJsonMatrix & TGLTFJsonMatrix::operator =(const BaseType & Other)
```

Границы Ctags · строки 19–23

```
21 Записывает в *static_cast<BaseType*>(this) значение Other
22 Возвращает *this
```

<a id="sym-198134"></a>

## TGLTFJsonMatrix::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 25 · function

```
bool TGLTFJsonMatrix::operator ==(const BaseType & Other) const
```

AST · строки 25–36

```
27 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Elements); ++i)
29   Если (BaseType::Elements[i] != Other.Elements[i])
31     Возвращает false
35 Возвращает true
```

<a id="sym-198135"></a>

## TGLTFJsonMatrix::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 38 · function

```
bool TGLTFJsonMatrix::operator !=(const BaseType & Other) const
```

AST · строки 38–41

```
40 Возвращает !(*this == Other)
```

<a id="sym-198136"></a>

## TGLTFJsonMatrix::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 43 · function

```
void TGLTFJsonMatrix::WriteArray(IGLTFJsonWriter & Writer) const
```

AST · строки 43–49

```
45 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Elements); ++i)
47   Вызывает Writer.Write(BaseType::Elements[i])
```

<a id="sym-198137"></a>

## TGLTFJsonMatrix::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMatrix.h, строка 51 · function

```
bool TGLTFJsonMatrix::IsNearlyEqual(const BaseType & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 51–62

```
53 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Elements); ++i)
55   Если (!FMath::IsNearlyEqual(BaseType::Elements[i], Other.Elements[i], Tolerance))
57     Возвращает false
61 Возвращает true
```

<a id="sym-198138"></a>

## FGLTFJsonTarget::FGLTFJsonTarget

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 16 · function

```
FGLTFJsonTarget::FGLTFJsonTarget()
```

AST · строки 16–20

```
17 Инициализирует — : Position(nullptr) , Normal(nullptr)
19 Пустое тело функции.
```

<a id="sym-198139"></a>

## FGLTFJsonTarget::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 22 · prototype

```
UE_API void FGLTFJsonTarget::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197331)

<a id="sym-198140"></a>

## FGLTFJsonTarget::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 24 · prototype

```
UE_API bool FGLTFJsonTarget::HasValue() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197332)

<a id="sym-198141"></a>

## FGLTFJsonAttributes::FGLTFJsonAttributes

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 38 · function

```
FGLTFJsonAttributes::FGLTFJsonAttributes()
```

AST · строки 38–44

```
39 Инициализирует — : Position(nullptr) , Color0(nullptr) , Normal(nullptr) , Tangent(nullptr)
43 Пустое тело функции.
```

<a id="sym-198142"></a>

## FGLTFJsonAttributes::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 46 · prototype

```
UE_API void FGLTFJsonAttributes::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197333)

<a id="sym-198143"></a>

## FGLTFJsonAttributes::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 48 · prototype

```
UE_API bool FGLTFJsonAttributes::HasValue() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197334)

<a id="sym-198144"></a>

## FGLTFJsonPrimitive::FGLTFJsonPrimitive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 62 · function

```
FGLTFJsonPrimitive::FGLTFJsonPrimitive()
```

AST · строки 62–67

```
63 Инициализирует — : Indices(nullptr) , Material(nullptr) , Mode(EGLTFJsonPrimitiveMode::Triangles)
66 Пустое тело функции.
```

<a id="sym-198145"></a>

## FGLTFJsonPrimitive::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 69 · prototype

```
UE_API void FGLTFJsonPrimitive::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197335)

<a id="sym-198146"></a>

## FGLTFJsonPrimitive::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 71 · prototype

```
UE_API bool FGLTFJsonPrimitive::HasValue() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197336)

<a id="sym-198147"></a>

## FGLTFJsonMesh::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 82 · prototype

```
UE_API void FGLTFJsonMesh::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197337)

<a id="sym-198148"></a>

## FGLTFJsonMesh::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 84 · prototype

```
UE_API bool FGLTFJsonMesh::HasValue() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197338)

<a id="sym-198149"></a>

## FGLTFJsonMesh::FGLTFJsonMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonMesh.h, строка 90 · function

```
FGLTFJsonMesh::FGLTFJsonMesh(int32 Index)
```

AST · строки 90–93

```
91 Инициализирует — : IGLTFJsonIndexedObject(Index)
92 Пустое тело функции.
```

<a id="sym-198150"></a>

## FGLTFJsonNode::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonNode.h, строка 23 · prototype

```
UE_API void FGLTFJsonNode::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197339)

<a id="sym-198151"></a>

## FGLTFJsonNode::FGLTFJsonNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonNode.h, строка 29 · function

```
FGLTFJsonNode::FGLTFJsonNode(int32 Index)
```

AST · строки 29–38

```
30 Инициализирует — : IGLTFJsonIndexedObject(Index) , Camera(nullptr) , Skin(nullptr) , Mesh(nullptr) , Light(nullptr) , LightMap(nullptr) , LightIESInstance(nullptr)
37 Пустое тело функции.
```

<a id="sym-198152"></a>

## IGLTFJsonObject::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonObject.h, строка 11 · prototype

```
UE_API void IGLTFJsonObject::WriteValue(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197340)

<a id="sym-198153"></a>

## IGLTFJsonObject::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonObject.h, строка 13 · prototype

```
void IGLTFJsonObject::WriteObject(IGLTFJsonWriter & Writer) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198154"></a>

## FGLTFJsonQuaternion::FGLTFJsonQuaternion

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 15 · function

```
FGLTFJsonQuaternion::FGLTFJsonQuaternion(const TGLTFQuaternion & Other)
```

AST · строки 15–18

```
16 Инициализирует — : TGLTFQuaternion(Other)
17 Пустое тело функции.
```

<a id="sym-198155"></a>

## FGLTFJsonQuaternion::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 20 · function

```
FGLTFJsonQuaternion & FGLTFJsonQuaternion::operator =(const TGLTFQuaternion & Other)
```

Границы Ctags · строки 20–24

```
22 Записывает в *static_cast<TGLTFQuaternion*>(this) значение Other
23 Возвращает *this
```

<a id="sym-198156"></a>

## FGLTFJsonQuaternion::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 26 · function

```
bool FGLTFJsonQuaternion::operator ==(const TGLTFQuaternion & Other) const
```

AST · строки 26–37

```
28 Цикл — for (SIZE_T i = 0; i < GetNum(Components); ++i)
30   Если (Components[i] != Other.Components[i])
32     Возвращает false
36 Возвращает true
```

<a id="sym-198157"></a>

## FGLTFJsonQuaternion::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 39 · function

```
bool FGLTFJsonQuaternion::operator !=(const TGLTFQuaternion & Other) const
```

AST · строки 39–42

```
41 Возвращает !(*this == Other)
```

<a id="sym-198158"></a>

## FGLTFJsonQuaternion::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 44 · function

```
void FGLTFJsonQuaternion::WriteArray(IGLTFJsonWriter & Writer) const
```

AST · строки 44–50

```
46 Цикл — for (int32 i = 0; i < 4; ++i)
48   Вызывает Writer.Write(Components[i])
```

<a id="sym-198159"></a>

## FGLTFJsonQuaternion::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonQuaternion.h, строка 52 · function

```
bool FGLTFJsonQuaternion::IsNearlyEqual(const TGLTFQuaternion & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 52–56

```
54 Возвращает (FMath::Abs(X - Other.X) <= Tolerance && FMath::Abs(Y - Other.Y) <= Tolerance && FMath::Abs(Z - Other.Z) <= Tolerance && FMath::Abs(W - Other.W) <= Tolerance) || (FMath::Abs(X + Other.X) <= Tolerance && FMath::Abs(Y + Other.Y) <= Tolerance && FMath::Abs(Z + Other.Z) <= Tolerance && FMath::Abs(W + Other.W) <= Tolerance)
```

<a id="sym-198160"></a>

## FGLTFJsonRoot::FGLTFJsonRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 54 · function

```
FGLTFJsonRoot::FGLTFJsonRoot()
```

AST · строки 54–57

```
55 Инициализирует — : DefaultScene(nullptr)
56 Пустое тело функции.
```

<a id="sym-198161"></a>

## FGLTFJsonRoot::FGLTFJsonRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 59 · prototype

```
FGLTFJsonRoot::FGLTFJsonRoot(FGLTFJsonRoot &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198162"></a>

## FGLTFJsonRoot::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 60 · prototype

```
FGLTFJsonRoot & FGLTFJsonRoot::operator =(FGLTFJsonRoot &&)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-198163"></a>

## FGLTFJsonRoot::FGLTFJsonRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 62 · prototype

```
FGLTFJsonRoot::FGLTFJsonRoot(const FGLTFJsonRoot &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-198164"></a>

## FGLTFJsonRoot::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 63 · prototype

```
FGLTFJsonRoot & FGLTFJsonRoot::operator =(const FGLTFJsonRoot &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-198165"></a>

## FGLTFJsonRoot::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 65 · prototype

```
UE_API void FGLTFJsonRoot::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197341)

<a id="sym-198166"></a>

## FGLTFJsonRoot::WriteJson

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonRoot.h, строка 67 · prototype

```
UE_API void FGLTFJsonRoot::WriteJson(FArchive & Archive,bool bPrettyJson,float DefaultTolerance)
```

[Разбор связанной реализации](symbols-0198.md#sym-197342)

<a id="sym-198167"></a>

## FGLTFJsonSampler::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonSampler.h, строка 19 · prototype

```
UE_API void FGLTFJsonSampler::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197343)

<a id="sym-198168"></a>

## FGLTFJsonSampler::FGLTFJsonSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonSampler.h, строка 25 · function

```
FGLTFJsonSampler::FGLTFJsonSampler(int32 Index)
```

AST · строки 25–32

```
26 Инициализирует — : IGLTFJsonIndexedObject(Index) , MinFilter(EGLTFJsonTextureFilter::None) , MagFilter(EGLTFJsonTextureFilter::None) , WrapS(EGLTFJsonTextureWrap::Repeat) , WrapT(EGLTFJsonTextureWrap::Repeat)
31 Пустое тело функции.
```

<a id="sym-198169"></a>

## FGLTFJsonScene::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonScene.h, строка 15 · prototype

```
UE_API void FGLTFJsonScene::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197344)

<a id="sym-198170"></a>

## FGLTFJsonScene::FGLTFJsonScene

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonScene.h, строка 21 · function

```
FGLTFJsonScene::FGLTFJsonScene(int32 Index)
```

AST · строки 21–24

```
22 Инициализирует — : IGLTFJsonIndexedObject(Index)
23 Пустое тело функции.
```

<a id="sym-198171"></a>

## FGLTFJsonSkin::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonSkin.h, строка 18 · prototype

```
UE_API void FGLTFJsonSkin::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197345)

<a id="sym-198172"></a>

## FGLTFJsonSkin::FGLTFJsonSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonSkin.h, строка 24 · function

```
FGLTFJsonSkin::FGLTFJsonSkin(int32 Index)
```

AST · строки 24–29

```
25 Инициализирует — : IGLTFJsonIndexedObject(Index) , InverseBindMatrices(nullptr) , Skeleton(nullptr)
28 Пустое тело функции.
```

<a id="sym-198173"></a>

## FGLTFJsonTexture::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTexture.h, строка 17 · prototype

```
UE_API void FGLTFJsonTexture::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197346)

<a id="sym-198174"></a>

## FGLTFJsonTexture::FGLTFJsonTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTexture.h, строка 23 · function

```
FGLTFJsonTexture::FGLTFJsonTexture(int32 Index)
```

AST · строки 23–28

```
24 Инициализирует — : IGLTFJsonIndexedObject(Index) , Sampler(nullptr) , Source(nullptr)
27 Пустое тело функции.
```

<a id="sym-198175"></a>

## FGLTFJsonTextureTransform::FGLTFJsonTextureTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 15 · function

```
FGLTFJsonTextureTransform::FGLTFJsonTextureTransform()
```

AST · строки 15–20

```
16 Инициализирует — : Offset(FGLTFJsonVector2::Zero) , Scale(FGLTFJsonVector2::One) , Rotation(0)
19 Пустое тело функции.
```

<a id="sym-198176"></a>

## FGLTFJsonTextureTransform::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 22 · prototype

```
UE_API void FGLTFJsonTextureTransform::WriteObject(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197347)

<a id="sym-198177"></a>

## FGLTFJsonTextureTransform::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 24 · prototype

```
UE_API bool FGLTFJsonTextureTransform::IsNearlyEqual(const FGLTFJsonTextureTransform & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197348)

<a id="sym-198178"></a>

## FGLTFJsonTextureTransform::IsExactlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 25 · prototype

```
UE_API bool FGLTFJsonTextureTransform::IsExactlyEqual(const FGLTFJsonTextureTransform & Other) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197349)

<a id="sym-198179"></a>

## FGLTFJsonTextureTransform::IsNearlyDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 27 · prototype

```
UE_API bool FGLTFJsonTextureTransform::IsNearlyDefault(float Tolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197350)

<a id="sym-198180"></a>

## FGLTFJsonTextureTransform::IsExactlyDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTextureTransform.h, строка 28 · prototype

```
UE_API bool FGLTFJsonTextureTransform::IsExactlyDefault() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197351)

<a id="sym-198181"></a>

## FGLTFJsonTransform::FGLTFJsonTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTransform.h, строка 17 · function

```
FGLTFJsonTransform::FGLTFJsonTransform()
```

AST · строки 17–22

```
18 Инициализирует — : Translation(FGLTFJsonVector3::Zero) , Rotation(FGLTFJsonQuaternion::Identity) , Scale(FGLTFJsonVector3::One)
21 Пустое тело функции.
```

<a id="sym-198182"></a>

## FGLTFJsonTransform::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTransform.h, строка 24 · function

```
bool FGLTFJsonTransform::operator ==(const FGLTFJsonTransform & Other) const
```

AST · строки 24–29

```
26 Возвращает Translation == Other.Translation && Rotation == Other.Rotation && Scale == Other.Scale
```

<a id="sym-198183"></a>

## FGLTFJsonTransform::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTransform.h, строка 31 · function

```
bool FGLTFJsonTransform::operator !=(const FGLTFJsonTransform & Other) const
```

AST · строки 31–36

```
33 Возвращает Translation != Other.Translation || Rotation != Other.Rotation || Scale != Other.Scale
```

<a id="sym-198184"></a>

## FGLTFJsonTransform::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTransform.h, строка 38 · prototype

```
UE_API void FGLTFJsonTransform::WriteValue(IGLTFJsonWriter & Writer) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197352)

<a id="sym-198185"></a>

## FGLTFJsonTransform::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonTransform.h, строка 40 · function

```
bool FGLTFJsonTransform::IsNearlyEqual(const FGLTFJsonTransform & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 40–45

```
42 Возвращает Translation.IsNearlyEqual(Other.Translation, Tolerance) && Rotation.IsNearlyEqual(Other.Rotation, Tolerance) && Scale.IsNearlyEqual(Other.Scale, Tolerance)
```

<a id="sym-198186"></a>

## IGLTFJsonValue::~IGLTFJsonValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonValue.h, строка 11 · prototype

```
IGLTFJsonValue::~IGLTFJsonValue()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198187"></a>

## IGLTFJsonValue::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonValue.h, строка 13 · prototype

```
void IGLTFJsonValue::WriteValue(IGLTFJsonWriter & Writer) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198188"></a>

## TGLTFJsonVector::TGLTFJsonVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 14 · function

```
TGLTFJsonVector::TGLTFJsonVector(const BaseType & Other)
```

AST · строки 14–17

```
15 Инициализирует — : BaseType(Other)
16 Пустое тело функции.
```

<a id="sym-198189"></a>

## TGLTFJsonVector::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 19 · function

```
TGLTFJsonVector & TGLTFJsonVector::operator =(const BaseType & Other)
```

Границы Ctags · строки 19–23

```
21 Записывает в *static_cast<BaseType*>(this) значение Other
22 Возвращает *this
```

<a id="sym-198190"></a>

## TGLTFJsonVector::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 25 · function

```
bool TGLTFJsonVector::operator ==(const BaseType & Other) const
```

AST · строки 25–36

```
27 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
29   Если (BaseType::Components[i] != Other.Components[i])
31     Возвращает false
35 Возвращает true
```

<a id="sym-198191"></a>

## TGLTFJsonVector::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 38 · function

```
bool TGLTFJsonVector::operator !=(const BaseType & Other) const
```

AST · строки 38–41

```
40 Возвращает !(*this == Other)
```

<a id="sym-198192"></a>

## TGLTFJsonVector::WriteArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 43 · function

```
void TGLTFJsonVector::WriteArray(IGLTFJsonWriter & Writer) const
```

AST · строки 43–49

```
45 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
47   Вызывает Writer.Write(BaseType::Components[i])
```

<a id="sym-198193"></a>

## TGLTFJsonVector::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonVector.h, строка 51 · function

```
bool TGLTFJsonVector::IsNearlyEqual(const BaseType & Other,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 51–62

```
53 Цикл — for (SIZE_T i = 0; i < GetNum(BaseType::Components); ++i)
55   Если (!FMath::IsNearlyEqual(BaseType::Components[i], Other.Components[i], Tolerance))
57     Возвращает false
61 Возвращает true
```

<a id="sym-198194"></a>

## IGLTFJsonWriter::IGLTFJsonWriter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 20 · function

```
IGLTFJsonWriter::IGLTFJsonWriter(FGLTFJsonExtensions & Extensions)
```

AST · строки 20–24

```
21 Инициализирует — : DefaultTolerance(0) , Extensions(Extensions)
23 Пустое тело функции.
```

<a id="sym-198195"></a>

## IGLTFJsonWriter::Create

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 26 · prototype

```
UE_API TSharedRef<IGLTFJsonWriter> IGLTFJsonWriter::Create(FArchive & Archive,bool bPrettyJson,FGLTFJsonExtensions & Extensions)
```

[Разбор связанной реализации](symbols-0198.md#sym-197379)

<a id="sym-198196"></a>

## IGLTFJsonWriter::~IGLTFJsonWriter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 28 · prototype

```
IGLTFJsonWriter::~IGLTFJsonWriter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198197"></a>

## IGLTFJsonWriter::Close

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 30 · prototype

```
void IGLTFJsonWriter::Close()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198198"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 32 · prototype

```
void IGLTFJsonWriter::Write(bool Boolean)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198199"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 33 · prototype

```
void IGLTFJsonWriter::Write(int32 Number)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198200"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 34 · prototype

```
void IGLTFJsonWriter::Write(int64 Number)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198201"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 35 · prototype

```
void IGLTFJsonWriter::Write(float Number)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198202"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 36 · prototype

```
void IGLTFJsonWriter::Write(const FString & String)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198203"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 37 · prototype

```
void IGLTFJsonWriter::Write(TYPE_OF_NULLPTR)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198204"></a>

## IGLTFJsonWriter::SetIdentifier

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 38 · prototype

```
void IGLTFJsonWriter::SetIdentifier(const FString & Identifier)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198205"></a>

## IGLTFJsonWriter::StartObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 40 · prototype

```
void IGLTFJsonWriter::StartObject()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198206"></a>

## IGLTFJsonWriter::EndObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 41 · prototype

```
void IGLTFJsonWriter::EndObject()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198207"></a>

## IGLTFJsonWriter::StartArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 42 · prototype

```
void IGLTFJsonWriter::StartArray()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198208"></a>

## IGLTFJsonWriter::EndArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 43 · prototype

```
void IGLTFJsonWriter::EndArray()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198209"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 45 · function

```
void IGLTFJsonWriter::Write(const TCHAR * String)
```

AST · строки 45–48

```
47 Вызывает Write(FString(String))
```

<a id="sym-198210"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 50 · function

```
void IGLTFJsonWriter::Write(const IGLTFJsonValue & Value)
```

Передаёт управление Value.WriteValue с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Value.WriteValue(*this)
```

<a id="sym-198211"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 55 · function

```
void IGLTFJsonWriter::Write(const IGLTFJsonIndexedObject * Object)
```

AST · строки 55–65

```
57 Если (Object != nullptr)
59   Вызывает Write(Object->Index)
61 Иначе
63   Вызывает Write(INDEX_NONE)
```

<a id="sym-198212"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 68 · function

```
void IGLTFJsonWriter::Write(EnumType Enum)
```

AST · строки 68–71

```
70 Вызывает Write(FGLTFJsonUtilities::GetValue(Enum))
```

<a id="sym-198213"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 74 · function

```
void IGLTFJsonWriter::Write(const ElementType * Array,SIZE_T ArraySize)
```

AST · строки 74–82

```
76 Вызывает StartArray()
77 Цикл — for (SIZE_T i = 0; i < ArraySize; ++i)
79   Вызывает Write(Array[i])
81 Вызывает EndArray()
```

<a id="sym-198214"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 85 · function

```
void IGLTFJsonWriter::Write(const ElementType (& Array)[ArraySize])
```

Передаёт управление Write с аргументами Array, ArraySize. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Write(Array, ArraySize)
```

<a id="sym-198215"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 91 · function

```
void IGLTFJsonWriter::Write(const TUniquePtr<ElementType> & Pointer)
```

AST · строки 91–101

```
93 Если (Pointer.IsValid())
95   Вызывает Write(*Pointer.Get())
97 Иначе
99   Вызывает Write(nullptr)
```

<a id="sym-198216"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 104 · function

```
void IGLTFJsonWriter::Write(const TArray<ElementType> & Array)
```

AST · строки 104–112

```
106 Вызывает StartArray()
107 Перебор — for (const auto& Element : Array)
109   Вызывает Write(Element)
111 Вызывает EndArray()
```

<a id="sym-198217"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 115 · function

```
void IGLTFJsonWriter::Write(const TSet<ElementType> & Set)
```

AST · строки 115–123

```
117 Вызывает StartArray()
118 Перебор — for (const auto& Element : Set)
120   Вызывает Write(Element)
122 Вызывает EndArray()
```

<a id="sym-198218"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 125 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,bool Boolean)
```

AST · строки 125–129

```
127 Вызывает SetIdentifier(Identifier)
128 Вызывает Write(Boolean)
```

<a id="sym-198219"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 131 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,int32 Number)
```

AST · строки 131–135

```
133 Вызывает SetIdentifier(Identifier)
134 Вызывает Write(Number)
```

<a id="sym-198220"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 137 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,int64 Number)
```

AST · строки 137–141

```
139 Вызывает SetIdentifier(Identifier)
140 Вызывает Write(Number)
```

<a id="sym-198221"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 143 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,float Number)
```

AST · строки 143–147

```
145 Вызывает SetIdentifier(Identifier)
146 Вызывает Write(Number)
```

<a id="sym-198222"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 149 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const FString & String)
```

AST · строки 149–153

```
151 Вызывает SetIdentifier(Identifier)
152 Вызывает Write(String)
```

<a id="sym-198223"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 155 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const TCHAR * String)
```

AST · строки 155–159

```
157 Вызывает SetIdentifier(Identifier)
158 Вызывает Write(String)
```

<a id="sym-198224"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 161 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const IGLTFJsonValue & Value)
```

AST · строки 161–165

```
163 Вызывает SetIdentifier(Identifier)
164 Вызывает Write(Value)
```

<a id="sym-198225"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 167 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const IGLTFJsonIndexedObject * Value)
```

AST · строки 167–171

```
169 Вызывает SetIdentifier(Identifier)
170 Вызывает Write(Value)
```

<a id="sym-198226"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 174 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,EnumType Enum)
```

AST · строки 174–178

```
176 Вызывает SetIdentifier(Identifier)
177 Вызывает Write(Enum)
```

<a id="sym-198227"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 181 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const ElementType * Array,SIZE_T ArraySize)
```

AST · строки 181–185

```
183 Вызывает SetIdentifier(Identifier)
184 Вызывает Write(Array, ArraySize)
```

<a id="sym-198228"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 188 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const ElementType (& Array)[ArraySize])
```

AST · строки 188–192

```
190 Вызывает SetIdentifier(Identifier)
191 Вызывает Write(Array)
```

<a id="sym-198229"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 195 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const TUniquePtr<ElementType> & Pointer)
```

AST · строки 195–199

```
197 Вызывает SetIdentifier(Identifier)
198 Вызывает Write(Pointer)
```

<a id="sym-198230"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 202 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const TArray<ElementType> & Array)
```

AST · строки 202–206

```
204 Вызывает SetIdentifier(Identifier)
205 Вызывает Write(Array)
```

<a id="sym-198231"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 209 · function

```
void IGLTFJsonWriter::Write(const FString & Identifier,const TSet<ElementType> & Set)
```

AST · строки 209–213

```
211 Вызывает SetIdentifier(Identifier)
212 Вызывает Write(Set)
```

<a id="sym-198232"></a>

## IGLTFJsonWriter::StartObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 215 · function

```
void IGLTFJsonWriter::StartObject(const FString & Identifier)
```

AST · строки 215–219

```
217 Вызывает SetIdentifier(Identifier)
218 Вызывает StartObject()
```

<a id="sym-198233"></a>

## IGLTFJsonWriter::StartArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 221 · function

```
void IGLTFJsonWriter::StartArray(const FString & Identifier)
```

AST · строки 221–225

```
223 Вызывает SetIdentifier(Identifier)
224 Вызывает StartArray()
```

<a id="sym-198234"></a>

## IGLTFJsonWriter::StartExtensions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 227 · function

```
void IGLTFJsonWriter::StartExtensions()
```

AST · строки 227–230

```
229 Вызывает StartObject(TEXT("extensions"))
```

<a id="sym-198235"></a>

## IGLTFJsonWriter::EndExtensions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 232 · function

```
void IGLTFJsonWriter::EndExtensions()
```

Передаёт управление EndObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает EndObject()
```

<a id="sym-198236"></a>

## IGLTFJsonWriter::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 237 · function

```
void IGLTFJsonWriter::Write(const EGLTFJsonExtension & Extension,const IGLTFJsonValue & Value,bool bIsRequired=false)
```

AST · строки 237–247

```
239 Вызывает Extensions.Used.Add(Extension)
241 Если (bIsRequired)
243   Вызывает Extensions.Required.Add(Extension)
246 Вызывает Write(FGLTFJsonUtilities::GetValue(Extension), Value)
```

<a id="sym-198237"></a>

## IGLTFJsonWriter::StartExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 249 · function

```
void IGLTFJsonWriter::StartExtension(const EGLTFJsonExtension & Extension,bool bIsRequired=false)
```

AST · строки 249–259

```
251 Вызывает Extensions.Used.Add(Extension)
253 Если (bIsRequired)
255   Вызывает Extensions.Required.Add(Extension)
258 Вызывает StartObject(FGLTFJsonUtilities::GetValue(Extension))
```

<a id="sym-198238"></a>

## IGLTFJsonWriter::EndExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Json/GLTFJsonWriter.h, строка 261 · function

```
void IGLTFJsonWriter::EndExtension()
```

Передаёт управление EndObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает EndObject()
```

<a id="sym-198239"></a>

## UGLTFExportOptions::ResetToDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Options/GLTFExportOptions.h, строка 181 · prototype

```
UE_API void UGLTFExportOptions::ResetToDefault()
```

[Разбор связанной реализации](symbols-0198.md#sym-197390)

<a id="sym-198240"></a>

## UGLTFProxyOptions::ResetToDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Options/GLTFProxyOptions.h, строка 40 · prototype

```
UE_API void UGLTFProxyOptions::ResetToDefault()
```

[Разбор связанной реализации](symbols-0198.md#sym-197392)

<a id="sym-198241"></a>

## FGLTFDelayedTask::FGLTFDelayedTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Tasks/GLTFDelayedTask.h, строка 22 · function

```
FGLTFDelayedTask::FGLTFDelayedTask(EGLTFTaskPriority Priority)
```

AST · строки 22–25

```
23 Инициализирует — : Priority(Priority)
24 Пустое тело функции.
```

<a id="sym-198242"></a>

## FGLTFDelayedTask::~FGLTFDelayedTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Tasks/GLTFDelayedTask.h, строка 27 · prototype

```
FGLTFDelayedTask::~FGLTFDelayedTask()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-198243"></a>

## FGLTFDelayedTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Tasks/GLTFDelayedTask.h, строка 29 · prototype

```
FString FGLTFDelayedTask::GetName()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198244"></a>

## FGLTFDelayedTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Tasks/GLTFDelayedTask.h, строка 31 · prototype

```
void FGLTFDelayedTask::Process()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-198245"></a>

## FGLTFOverrideMaterialBakeSettings::FGLTFOverrideMaterialBakeSettings

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 61 · prototype

```
FGLTFOverrideMaterialBakeSettings::FGLTFOverrideMaterialBakeSettings()
```

[Разбор связанной реализации](symbols-0198.md#sym-197607)

<a id="sym-198246"></a>

## UGLTFMaterialExportOptions::ResolveProxy

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 110 · prototype

```
UE_API const UMaterialInterface * UGLTFMaterialExportOptions::ResolveProxy(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197608)

<a id="sym-198247"></a>

## UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 112 · prototype

```
UE_API FGLTFMaterialBakeSize UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,FGLTFMaterialBakeSize DefaultValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197609)

<a id="sym-198248"></a>

## UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 113 · prototype

```
UE_API TextureFilter UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,TextureFilter DefaultValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197611)

<a id="sym-198249"></a>

## UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 114 · prototype

```
UE_API TextureAddress UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,TextureAddress DefaultValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197613)

<a id="sym-198250"></a>

## UGLTFMaterialExportOptions::GetBakeSettingsByPredicate

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/UserData/GLTFMaterialUserData.h, строка 119 · prototype

```
const FGLTFOverrideMaterialBakeSettings * UGLTFMaterialExportOptions::GetBakeSettingsByPredicate(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,Predicate Pred)
```

[Разбор связанной реализации](symbols-0198.md#sym-197615)

<a id="sym-198251"></a>

## FGLTFCoreUtilities::ConvertLength

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 22 · prototype

```
UE_API float FGLTFCoreUtilities::ConvertLength(const float Length,const float ConversionScale=0.01)
```

[Разбор связанной реализации](symbols-0198.md#sym-197616)

<a id="sym-198252"></a>

## FGLTFCoreUtilities::ConvertVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 24 · prototype

```
UE_API FGLTFVector3 FGLTFCoreUtilities::ConvertVector(const FVector3f & Vector)
```

[Разбор связанной реализации](symbols-0198.md#sym-197617)

<a id="sym-198253"></a>

## FGLTFCoreUtilities::ConvertPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 26 · prototype

```
UE_API FGLTFVector3 FGLTFCoreUtilities::ConvertPosition(const FVector3f & Position,const float ConversionScale=0.01)
```

[Разбор связанной реализации](symbols-0198.md#sym-197618)

<a id="sym-198254"></a>

## FGLTFCoreUtilities::ConvertScale

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 28 · prototype

```
UE_API FGLTFVector3 FGLTFCoreUtilities::ConvertScale(const FVector3f & Scale)
```

[Разбор связанной реализации](symbols-0198.md#sym-197619)

<a id="sym-198255"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 30 · prototype

```
UE_API FGLTFVector3 FGLTFCoreUtilities::ConvertNormal(const FVector3f & Normal)
```

[Разбор связанной реализации](symbols-0198.md#sym-197620)

<a id="sym-198256"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 31 · prototype

```
UE_API FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertNormal(const FPackedNormal & Normal)
```

[Разбор связанной реализации](symbols-0198.md#sym-197621)

<a id="sym-198257"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 32 · prototype

```
UE_API FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertNormal(const FPackedRGBA16N & Normal)
```

[Разбор связанной реализации](symbols-0198.md#sym-197622)

<a id="sym-198258"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 34 · prototype

```
UE_API FGLTFVector3 FGLTFCoreUtilities::ConvertNormalDelta(const FVector3f & NormalDelta)
```

[Разбор связанной реализации](symbols-0198.md#sym-197623)

<a id="sym-198259"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 35 · prototype

```
UE_API FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertNormalDelta(const FPackedNormal & NormalDelta)
```

[Разбор связанной реализации](symbols-0198.md#sym-197624)

<a id="sym-198260"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 36 · prototype

```
UE_API FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertNormalDelta(const FPackedRGBA16N & NormalDelta)
```

[Разбор связанной реализации](symbols-0198.md#sym-197625)

<a id="sym-198261"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 38 · prototype

```
UE_API FGLTFVector4 FGLTFCoreUtilities::ConvertTangent(const FVector3f & Tangent,const FVector4f & Normal=FVector4f (ForceInitToZero))
```

[Разбор связанной реализации](symbols-0198.md#sym-197626)

<a id="sym-198262"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 39 · prototype

```
UE_API FGLTFVector4 FGLTFCoreUtilities::ConvertTangent(const FVector4f & Tangent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197627)

<a id="sym-198263"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 40 · prototype

```
UE_API FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertTangent(const FPackedNormal & Tangent,const FPackedNormal & Normal=FPackedNormal ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197628)

<a id="sym-198264"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 41 · prototype

```
UE_API FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertTangent(const FPackedRGBA16N & Tangent,const FPackedRGBA16N & Normal=FPackedRGBA16N ())
```

[Разбор связанной реализации](symbols-0198.md#sym-197629)

<a id="sym-198265"></a>

## FGLTFCoreUtilities::ConvertUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 43 · prototype

```
UE_API FGLTFVector2 FGLTFCoreUtilities::ConvertUV(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0198.md#sym-197630)

<a id="sym-198266"></a>

## FGLTFCoreUtilities::ConvertUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 44 · prototype

```
UE_API FGLTFVector2 FGLTFCoreUtilities::ConvertUV(const FVector2DHalf & UV)
```

[Разбор связанной реализации](symbols-0198.md#sym-197631)

<a id="sym-198267"></a>

## FGLTFCoreUtilities::ConvertColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 46 · prototype

```
UE_API FGLTFColor4 FGLTFCoreUtilities::ConvertColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0198.md#sym-197632)

<a id="sym-198268"></a>

## FGLTFCoreUtilities::ConvertColor3

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 47 · prototype

```
UE_API FGLTFColor3 FGLTFCoreUtilities::ConvertColor3(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0198.md#sym-197633)

<a id="sym-198269"></a>

## FGLTFCoreUtilities::ConvertColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 48 · prototype

```
UE_API FGLTFUInt8Color4 FGLTFCoreUtilities::ConvertColor(const FColor & Color)
```

[Разбор связанной реализации](symbols-0198.md#sym-197634)

<a id="sym-198270"></a>

## FGLTFCoreUtilities::ConvertRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 50 · prototype

```
UE_API FGLTFQuaternion FGLTFCoreUtilities::ConvertRotation(const FRotator3f & Rotation)
```

[Разбор связанной реализации](symbols-0198.md#sym-197635)

<a id="sym-198271"></a>

## FGLTFCoreUtilities::ConvertRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 51 · prototype

```
UE_API FGLTFQuaternion FGLTFCoreUtilities::ConvertRotation(const FQuat4f & Rotation)
```

[Разбор связанной реализации](symbols-0198.md#sym-197636)

<a id="sym-198272"></a>

## FGLTFCoreUtilities::ConvertMatrix

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 53 · prototype

```
UE_API FGLTFMatrix4 FGLTFCoreUtilities::ConvertMatrix(const FMatrix44f & Matrix)
```

[Разбор связанной реализации](symbols-0198.md#sym-197637)

<a id="sym-198273"></a>

## FGLTFCoreUtilities::ConvertTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 55 · prototype

```
UE_API FGLTFMatrix4 FGLTFCoreUtilities::ConvertTransform(const FTransform3f & Transform,const float ConversionScale=0.01)
```

[Разбор связанной реализации](symbols-0198.md#sym-197638)

<a id="sym-198274"></a>

## FGLTFCoreUtilities::ConvertFieldOfView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 57 · prototype

```
UE_API float FGLTFCoreUtilities::ConvertFieldOfView(float FOVInDegrees,float AspectRatio)
```

[Разбор связанной реализации](symbols-0198.md#sym-197639)

<a id="sym-198275"></a>

## FGLTFCoreUtilities::ConvertLightAngle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 59 · prototype

```
UE_API float FGLTFCoreUtilities::ConvertLightAngle(const float Angle)
```

[Разбор связанной реализации](symbols-0198.md#sym-197640)

<a id="sym-198276"></a>

## FGLTFCoreUtilities::GetLocalCameraRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 61 · prototype

```
UE_API FGLTFQuaternion FGLTFCoreUtilities::GetLocalCameraRotation()
```

[Разбор связанной реализации](symbols-0198.md#sym-197641)

<a id="sym-198277"></a>

## FGLTFCoreUtilities::GetLocalLightRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 62 · prototype

```
UE_API FGLTFQuaternion FGLTFCoreUtilities::GetLocalLightRotation()
```

[Разбор связанной реализации](symbols-0198.md#sym-197642)

<a id="sym-198278"></a>

## FGLTFCoreUtilities::ConvertCameraType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 64 · prototype

```
UE_API EGLTFJsonCameraType FGLTFCoreUtilities::ConvertCameraType(ECameraProjectionMode::Type ProjectionMode)
```

[Разбор связанной реализации](symbols-0198.md#sym-197643)

<a id="sym-198279"></a>

## FGLTFCoreUtilities::ConvertLightType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 65 · prototype

```
UE_API EGLTFJsonLightType FGLTFCoreUtilities::ConvertLightType(ELightComponentType ComponentType)
```

[Разбор связанной реализации](symbols-0198.md#sym-197644)

<a id="sym-198280"></a>

## FGLTFCoreUtilities::ConvertInterpolation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 67 · prototype

```
UE_API EGLTFJsonInterpolation FGLTFCoreUtilities::ConvertInterpolation(const EAnimInterpolationType Type)
```

[Разбор связанной реализации](symbols-0198.md#sym-197645)

<a id="sym-198281"></a>

## FGLTFCoreUtilities::ConvertShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 69 · prototype

```
UE_API EGLTFJsonShadingModel FGLTFCoreUtilities::ConvertShadingModel(EMaterialShadingModel ShadingModel)
```

[Разбор связанной реализации](symbols-0198.md#sym-197646)

<a id="sym-198282"></a>

## FGLTFCoreUtilities::GetShadingModelString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 70 · prototype

```
UE_API FString FGLTFCoreUtilities::GetShadingModelString(EGLTFJsonShadingModel ShadingModel)
```

[Разбор связанной реализации](symbols-0198.md#sym-197647)

<a id="sym-198283"></a>

## FGLTFCoreUtilities::ConvertAlphaMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 72 · prototype

```
UE_API EGLTFJsonAlphaMode FGLTFCoreUtilities::ConvertAlphaMode(EBlendMode Mode)
```

[Разбор связанной реализации](symbols-0198.md#sym-197648)

<a id="sym-198284"></a>

## FGLTFCoreUtilities::ConvertWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 74 · prototype

```
UE_API EGLTFJsonTextureWrap FGLTFCoreUtilities::ConvertWrap(TextureAddress Address)
```

[Разбор связанной реализации](symbols-0198.md#sym-197649)

<a id="sym-198285"></a>

## FGLTFCoreUtilities::ConvertMinFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 76 · prototype

```
UE_API EGLTFJsonTextureFilter FGLTFCoreUtilities::ConvertMinFilter(TextureFilter Filter)
```

[Разбор связанной реализации](symbols-0198.md#sym-197650)

<a id="sym-198286"></a>

## FGLTFCoreUtilities::ConvertMagFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 77 · prototype

```
UE_API EGLTFJsonTextureFilter FGLTFCoreUtilities::ConvertMagFilter(TextureFilter Filter)
```

[Разбор связанной реализации](symbols-0198.md#sym-197651)

<a id="sym-198287"></a>

## FGLTFCoreUtilities::GetComponentType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFCoreUtilities.h, строка 80 · function

```
EGLTFJsonComponentType FGLTFCoreUtilities::GetComponentType()
```

AST · строки 80–90

```
82 Если (std::is_same_v<ComponentType, int8 >)
82   Возвращает EGLTFJsonComponentType::Int8
83 Иначе
83   Если (std::is_same_v<ComponentType, uint8 >)
83     Возвращает EGLTFJsonComponentType::UInt8
84   Иначе
84     Если (std::is_same_v<ComponentType, int16 >)
84       Возвращает EGLTFJsonComponentType::Int16
85     Иначе
85       Если (std::is_same_v<ComponentType, uint16>)
85         Возвращает EGLTFJsonComponentType::UInt16
86       Иначе
86         Если (std::is_same_v<ComponentType, int32 >)
86           Возвращает EGLTFJsonComponentType::Int32
87         Иначе
87           Если (std::is_same_v<ComponentType, uint32>)
87             Возвращает EGLTFJsonComponentType::UInt32
88           Иначе
88             Если (std::is_same_v<ComponentType, float >)
88               Возвращает EGLTFJsonComponentType::Float
89             Иначе
89               Возвращает EGLTFJsonComponentType::None
```

<a id="sym-198288"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 13 · function

```
int32 FGLTFJsonUtilities::GetValue(EnumType Enum)
```

AST · строки 13–16

```
15 Возвращает static_cast<int32>(Enum)
```

<a id="sym-198289"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 18 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonExtension Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197652)

<a id="sym-198290"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 19 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonAlphaMode Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197653)

<a id="sym-198291"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 20 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonMimeType Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197654)

<a id="sym-198292"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 21 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonAccessorType Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197655)

<a id="sym-198293"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 22 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonCameraType Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197656)

<a id="sym-198294"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 23 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonLightType Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197657)

<a id="sym-198295"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 24 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonInterpolation Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197658)

<a id="sym-198296"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 25 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonTargetPath Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197659)

<a id="sym-198297"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFJsonUtilities.h, строка 26 · prototype

```
UE_API const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonShadingModel Enum)
```

[Разбор связанной реализации](symbols-0198.md#sym-197660)

<a id="sym-198298"></a>

## FGLTFLandscapeComponentDataInterface::FGLTFLandscapeComponentDataInterface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 33 · prototype

```
FGLTFLandscapeComponentDataInterface::FGLTFLandscapeComponentDataInterface(const ULandscapeComponent & Component,int32 ExportLOD)
```

[Разбор связанной реализации](symbols-0198.md#sym-197661)

<a id="sym-198299"></a>

## FGLTFLandscapeComponentDataInterface::ComponentXYToSubsectionXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 35 · prototype

```
void FGLTFLandscapeComponentDataInterface::ComponentXYToSubsectionXY(int32 CompX,int32 CompY,int32 & SubNumX,int32 & SubNumY,int32 & SubX,int32 & SubY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197662)

<a id="sym-198300"></a>

## FGLTFLandscapeComponentDataInterface::TexelXYToIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 37 · prototype

```
int32 FGLTFLandscapeComponentDataInterface::TexelXYToIndex(int32 TexelX,int32 TexelY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197663)

<a id="sym-198301"></a>

## FGLTFLandscapeComponentDataInterface::VertexXYToTexelXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 39 · prototype

```
void FGLTFLandscapeComponentDataInterface::VertexXYToTexelXY(int32 VertX,int32 VertY,int32 & OutX,int32 & OutY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197664)

<a id="sym-198302"></a>

## FGLTFLandscapeComponentDataInterface::VertexIndexToXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 41 · prototype

```
void FGLTFLandscapeComponentDataInterface::VertexIndexToXY(int32 VertexIndex,int32 & OutX,int32 & OutY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197665)

<a id="sym-198303"></a>

## FGLTFLandscapeComponentDataInterface::VertexIndexToTexel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 43 · prototype

```
int32 FGLTFLandscapeComponentDataInterface::VertexIndexToTexel(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197666)

<a id="sym-198304"></a>

## FGLTFLandscapeComponentDataInterface::GetWeightmapTextureData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 45 · prototype

```
bool FGLTFLandscapeComponentDataInterface::GetWeightmapTextureData(ULandscapeLayerInfoObject * InLayerInfo,TArray<uint8> & OutData,bool bInUseEditingWeightmap=false,bool bInRemoveSubsectionDuplicates=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197667)

<a id="sym-198305"></a>

## FGLTFLandscapeComponentDataInterface::GetHeightData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 49 · prototype

```
FColor FGLTFLandscapeComponentDataInterface::GetHeightData(int32 LocalX,int32 LocalY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197668)

<a id="sym-198306"></a>

## FGLTFLandscapeComponentDataInterface::GetXYOffsetData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 52 · prototype

```
FColor FGLTFLandscapeComponentDataInterface::GetXYOffsetData(int32 LocalX,int32 LocalY) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197669)

<a id="sym-198307"></a>

## FGLTFLandscapeComponentDataInterface::GetXYOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 55 · prototype

```
void FGLTFLandscapeComponentDataInterface::GetXYOffset(int32 X,int32 Y,float & XOffset,float & YOffset) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197670)

<a id="sym-198308"></a>

## FGLTFLandscapeComponentDataInterface::GetPositionNormalUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFLandscapeComponentDataInterface.h, строка 57 · prototype

```
void FGLTFLandscapeComponentDataInterface::GetPositionNormalUV(int32 LocalX,int32 LocalY,FVector3f & Position,FVector3f & Normal,FVector2f & UV) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197671)

<a id="sym-198309"></a>

## FGLTFProxyMaterialUtilities::CreateProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 23 · prototype

```
UE_API UMaterialInstanceConstant * FGLTFProxyMaterialUtilities::CreateProxyMaterial(EGLTFJsonShadingModel ShadingModel,UObject * Outer=GetTransientPackage (),FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0198.md#sym-197672)

<a id="sym-198310"></a>

## FGLTFProxyMaterialUtilities::IsProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 26 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::IsProxyMaterial(const UMaterial * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197673)

<a id="sym-198311"></a>

## FGLTFProxyMaterialUtilities::IsProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 27 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::IsProxyMaterial(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197674)

<a id="sym-198312"></a>

## FGLTFProxyMaterialUtilities::GetBaseMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 29 · prototype

```
UE_API UMaterial * FGLTFProxyMaterialUtilities::GetBaseMaterial(EGLTFJsonShadingModel ShadingModel)
```

[Разбор связанной реализации](symbols-0198.md#sym-197675)

<a id="sym-198313"></a>

## FGLTFProxyMaterialUtilities::GetProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 31 · prototype

```
UE_API UMaterialInterface * FGLTFProxyMaterialUtilities::GetProxyMaterial(UMaterialInterface * OriginalMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197676)

<a id="sym-198314"></a>

## FGLTFProxyMaterialUtilities::SetProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 32 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetProxyMaterial(UMaterialInterface * OriginalMaterial,UMaterialInterface * ProxyMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197677)

<a id="sym-198315"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 34 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197678)

<a id="sym-198316"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 35 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197679)

<a id="sym-198317"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 36 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,UTexture * & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197680)

<a id="sym-198318"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 39 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,float Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197681)

<a id="sym-198319"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 40 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,const FLinearColor & Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197682)

<a id="sym-198320"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 41 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,UTexture * Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197683)

<a id="sym-198321"></a>

## FGLTFProxyMaterialUtilities::GetTwoSided

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 44 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetTwoSided(const UMaterialInterface * Material,bool & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197684)

<a id="sym-198322"></a>

## FGLTFProxyMaterialUtilities::GetIsThinSurface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 45 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetIsThinSurface(const UMaterialInterface * Material,bool & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197685)

<a id="sym-198323"></a>

## FGLTFProxyMaterialUtilities::GetBlendMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 46 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetBlendMode(const UMaterialInterface * Material,EBlendMode & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197686)

<a id="sym-198324"></a>

## FGLTFProxyMaterialUtilities::GetOpacityMaskClipValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 47 · prototype

```
UE_API bool FGLTFProxyMaterialUtilities::GetOpacityMaskClipValue(const UMaterialInterface * Material,float & OutValue,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197687)

<a id="sym-198325"></a>

## FGLTFProxyMaterialUtilities::SetTwoSided

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 50 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetTwoSided(UMaterialInstanceConstant * Material,bool Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197688)

<a id="sym-198326"></a>

## FGLTFProxyMaterialUtilities::SetIsThinSurface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 51 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetIsThinSurface(UMaterialInstanceConstant * Material,bool Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197689)

<a id="sym-198327"></a>

## FGLTFProxyMaterialUtilities::SetBlendMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 52 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetBlendMode(UMaterialInstanceConstant * Material,EBlendMode Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197690)

<a id="sym-198328"></a>

## FGLTFProxyMaterialUtilities::SetOpacityMaskClipValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/GLTFProxyMaterialUtilities.h, строка 53 · prototype

```
UE_API void FGLTFProxyMaterialUtilities::SetOpacityMaskClipValue(UMaterialInstanceConstant * Material,float Value,bool NonDefaultOnly=false)
```

[Разбор связанной реализации](symbols-0198.md#sym-197691)

<a id="sym-198329"></a>

## GetTypeHash

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshAttributesArray.h, строка 15 · function

```
uint32 GetTypeHash(const FMeshAttributesArray & AttributesArray)
```

AST · строки 15–23

```
17 Объявляет — uint32 Hash = GetTypeHash(AttributesArray.Num());
18 Перебор — for (const T& Attribute : AttributesArray)
20   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Attribute))
22 Возвращает Hash
```

<a id="sym-198330"></a>

## UE::MeshParser::FMeshPrimitiveDescription::IsEmpty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 43 · prototype

```
bool UE::MeshParser::FMeshPrimitiveDescription::IsEmpty()
```

[Разбор связанной реализации](symbols-0198.md#sym-197697)

<a id="sym-198331"></a>

## UE::MeshParser::FMeshPrimitiveDescription::PrepareContainers

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 46 · prototype

```
void UE::MeshParser::FMeshPrimitiveDescription::PrepareContainers(const int32 & IndexCount,const int32 & AttributesCount,const int32 & UVCount,bool bHasVertexColors,const int32 & TargetCount)
```

[Разбор связанной реализации](symbols-0198.md#sym-197698)

Комментарий исходника

```
Except for Joint related containers
```

<a id="sym-198332"></a>

## UE::MeshParser::FMeshPrimitiveDescription::PrepareJointContainers

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 48 · prototype

```
void UE::MeshParser::FMeshPrimitiveDescription::PrepareJointContainers(const uint32 & JointGroupCount,const int32 & AttributesCount)
```

[Разбор связанной реализации](symbols-0198.md#sym-197699)

<a id="sym-198333"></a>

## UE::MeshParser::FExportConfigs::FExportConfigs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 66 · prototype

```
UE::MeshParser::FExportConfigs::FExportConfigs(bool bInExportVertexSkinWeights,bool bInExportVertexColors,const USplineMeshComponent * InSplineMeshComponent,int32 InSkeletonInfluenceCountPerGroup,bool bInExportMorphTargets)
```

[Разбор связанной реализации](symbols-0198.md#sym-197700)

<a id="sym-198334"></a>

## UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 84 · prototype

```
UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser(const FMeshDescription * InMeshDescription,const TArray<T> & InMaterialSlots)
```

[Разбор связанной реализации](symbols-0198.md#sym-197701)

<a id="sym-198335"></a>

## UE::MeshParser::FMeshDescriptionParser::Parse

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 89 · prototype

```
void UE::MeshParser::FMeshDescriptionParser::Parse(TArray<FMeshPrimitiveDescription> & OutMeshPrimitiveDescriptions,TArray<FString> & OutTargetNames,const FExportConfigs & ExportConfigs)
```

[Разбор связанной реализации](symbols-0198.md#sym-197703)

Комментарий исходника

```
Parses FMeshDescription into the FMeshPrimitiveMeshDescriptions array based on the provided ExportConfigs.
```

<a id="sym-198336"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexBased

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 98 · prototype

```
bool UE::MeshParser::FMeshDescriptionParser::ParseVertexBased(const TArrayView<const FTriangleID> & TriangleIDs,FMeshPrimitiveDescription & MeshPrimitiveDescription,const FExportConfigs & ExportConfigs)
```

[Разбор связанной реализации](symbols-0198.md#sym-197704)

Комментарий исходника

```
Tries to parse the PolygonGroup to Primitive, using only the Vertices.
Checks if the VertexInstances use identical values per Vertices.
If any of the VertexInstances of a given Vertex do not match Values we fail out and return false.
(in which case we are falling back on using ParseVertexInstanceBased function)
```

<a id="sym-198337"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 104 · prototype

```
void UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased(const TArrayView<const FTriangleID> & TriangleIDs,FMeshPrimitiveDescription & MeshPrimitiveDescription,const FExportConfigs & ExportConfigs)
```

[Разбор связанной реализации](symbols-0198.md#sym-197707)

Комментарий исходника

```
Parses the PolygonGroup to Primitive, using the VertexInstances.
Each VertexInstance will be a new entry in the VertexAttribute containers (aka a new 'Vertex' in the parsed data set).
```

<a id="sym-198338"></a>

## UE::MeshParser::FMeshDescriptionParser::GetMaterialIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 109 · prototype

```
int32 UE::MeshParser::FMeshDescriptionParser::GetMaterialIndex(const FPolygonGroupID & PolygonGroupID)
```

[Разбор связанной реализации](symbols-0198.md#sym-197709)

Комментарий исходника

```
Gets the Material Index for the PolygonGroupID, based on the MeshDescription and the MaterialSlots provided in the struct's constructor.
```

<a id="sym-198339"></a>

## UE::MeshParser::Private::GetNumberOfValidPolygons

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Utilities/MeshParsingUtilities.h, строка 143 · prototype

```
int32 UE::MeshParser::Private::GetNumberOfValidPolygons(const T * Mesh,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197710)

Комментарий исходника

```
Queries number of valid polygons (polygons that have at least 1 triangle).
It queries it from Source Model (MeshDescription), and not the RenderData.
```

<a id="sym-198340"></a>

## ApplyClipping

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 124 · function

```
float3 ApplyClipping(float3 Position)
```

AST · строки 124–154

```
126 Объявляет — bool bClip = bStartClipped;
129 Если (!bEditorView)
131   Цикл — for (uint i = 0; i < NumClippingVolumes; i++)
133     Объявляет — float3 DeltaPosition = DFDemote(TransformLocalToWorld(Position)).xyz - ClippingVolume[i][0].xyz;
134     Объявляет — bool bInsideClippingBox = abs(dot(DeltaPosition, ClippingVolume[i][1].xyz)) <= ClippingVolume[i][1].w && abs(dot(DeltaPosition, ClippingVolume[i][2].xyz)) <= ClippingVolume[i][2].w && abs(dot(DeltaPosition, ClippingVolume[i][3].xyz)) <= ClippingVolume[i][3].w;
136     Если (ClippingVolume[i][0][3] == 1)
138       Если (bInsideClippingBox)
140         Записывает в bClip значение true
143     Иначе
145       Если (bInsideClippingBox)
147         Записывает в bClip значение false
153 Возвращает (!bEditorView && bClip) ? 0.0f / 0 : Position
```

<a id="sym-198341"></a>

## CalcTangentToLocal

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 156 · function

```
half3x3 CalcTangentToLocal(uint MetaData)
```

AST · строки 156–209

```
158 Объявляет — half3x3 TangentToLocal;
160 Если (bUseCameraFacing)
163   Записывает в TangentToLocal[0] значение ViewRightVector
164   Записывает в TangentToLocal[1] значение ViewUpVector
167   Записывает в TangentToLocal[2] значение float3(0, 0, 1)
169 Иначе
171   Объявляет — half3 Normal = half3((0x000000FF & MetaData) / 127.5f - 1, (0x000000FF & (MetaData >> 8)) / 127.5f - 1, (0x000000FF & (MetaData >> 16)) / 127.5f - 1);
174   Если (dot(Normal, Normal) < 0.1f)
177     Записывает в TangentToLocal[0] значение ViewRightVector
178     Записывает в TangentToLocal[1] значение ViewUpVector
181     Записывает в TangentToLocal[2] значение float3(0, 0, 1)
183   Иначе
185     Объявляет — half3 N = abs(Normal);
187     Объявляет — half3 Tangent = half3(1, 0, 0);
190     Если (N.z > N.x && N.z > N.y)
192       Записывает в Tangent значение half3(1, 0, 0)
194     Иначе
196       Записывает в Tangent значение half3(0, 0, 1)
199     Записывает в Tangent значение (Tangent - Normal * dot(Tangent, Normal))
200     Записывает в Tangent значение Tangent * rsqrt(dot(Tangent, Tangent))
202     Записывает в TangentToLocal[0] значение Tangent
203     Записывает в TangentToLocal[1] значение cross(Tangent, Normal)
204     Записывает в TangentToLocal[2] значение Normal
208 Возвращает TangentToLocal
```

<a id="sym-198342"></a>

## CalcTangentToWorldNoScale

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 211 · function

```
half3x3 CalcTangentToWorldNoScale(in half3x3 TangentToLocal)
```

AST · строки 211–219

```
213 Объявляет — half3x3 LocalToWorld = GetLocalToWorld3x3();
214 Объявляет — half3 InvScale = Primitive.InvNonUniformScale;
215 Обновляет LocalToWorld[0] операцией *= с InvScale.x
216 Обновляет LocalToWorld[1] операцией *= с InvScale.y
217 Обновляет LocalToWorld[2] операцией *= с InvScale.z
218 Возвращает mul(TangentToLocal, LocalToWorld)
```

<a id="sym-198343"></a>

## CalcSpriteSize

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 221 · function

```
float CalcSpriteSize(float3 Position)
```

AST · строки 221–268

```
223 Объявляет — float VD = VirtualDepth;
225 Ветка препроцессора — #if !RAYHITGROUPSHADER
226   Если (bUsePerPointScaling)
228     Записывает в VD значение 0
229     Объявляет — uint Idx = 0;
230     Объявляет — float3 NodeExtent = RootExtent;
231     Объявляет — float3 NodeCenter = LocationOffset;
233     Цикл с условием — while (true)
235       Объявляет — uint TreeBufferData = asuint(TreeBuffer[Idx]);
236       Объявляет — uint ChildrenBitmask = 0x000000FF & TreeBufferData;
238       Объявляет — float3 CenterRelativeLocation = Position - NodeCenter;
239       Объявляет — uint ChildNodeIndex = (CenterRelativeLocation.x > 0 ? 4 : 0) + (CenterRelativeLocation.y > 0 ? 2 : 0) + (CenterRelativeLocation.z > 0);
241       Если ((ChildrenBitmask & (1u << ChildNodeIndex)) == 0)
243         Выходит из ближайшего цикла или switch — break;
246       Обновляет Idx операцией += с (0x0000FFFF & (TreeBufferData >> 8))
247       Цикл — for (uint i = 0; i < 8; i++)
249         Если (i == ChildNodeIndex)
251           Выходит из ближайшего цикла или switch — break;
254         Если ((ChildrenBitmask & (1u << i)) != 0)
256           Операция — Idx++
260       Записывает в VD значение (0x000000FF & (TreeBufferData >> 24)) * ReversedVirtualDepthMultiplier
261       Обновляет NodeCenter операцией += с NodeExtent * (float3((ChildNodeIndex & 4) == 4, (ChildNodeIndex & 2) == 2, (ChildNodeIndex & 1) == 1) - 0.5f)
262       Обновляет NodeExtent операцией *= с 0.5f
267 Возвращает RootCellSize / pow(2.0f, VD)
```

<a id="sym-198344"></a>

## ProcessPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 270 · function

```
float3 ProcessPosition(float3 Position,half3x3 TangentToLocal,int VertexID)
```

AST · строки 270–275

```
272 Объявляет — const float Size = bUseScreenSizeScaling ? mul(float4(Position.xyz, 1), ResolvedView.TranslatedWorldToView).z * 0.01f : CalcSpriteSize(Position);
273 Объявляет — const half2 Scale = PrecomputedUV_Quad[VertexID % 4];
274 Возвращает Position + (TangentToLocal[0] * Scale.x + TangentToLocal[1] * Scale.y) * SpriteSizeMultiplier * Size
```

<a id="sym-198345"></a>

## ProcessPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 277 · function

```
float3 ProcessPosition(float3 Position,int VertexID)
```

AST · строки 277–283

```
279 Объявляет — half3x3 TangentToLocal;
280 Записывает в TangentToLocal[0] значение ViewRightVector
281 Записывает в TangentToLocal[1] значение ViewUpVector
282 Возвращает ProcessPosition(Position, TangentToLocal, VertexID)
```

<a id="sym-198346"></a>

## LidarGetInstancePosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 285 · function

```
float3 LidarGetInstancePosition(uint VertexId)
```

AST · строки 285–289

```
287 Объявляет — uint Idx = (VertexId / 4) * 5;
288 Возвращает float3(LidarVF.VertexFetch_Buffer[Idx], LidarVF.VertexFetch_Buffer[Idx + 1], LidarVF.VertexFetch_Buffer[Idx + 2])
```

<a id="sym-198347"></a>

## LidarGetInstanceNormal

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 291 · function

```
float3 LidarGetInstanceNormal(uint VertexId)
```

AST · строки 291–295

```
293 Объявляет — uint Idx = (VertexId / 4) * 5;
294 Возвращает CalcTangentToLocal(asuint(LidarVF.VertexFetch_Buffer[Idx + 4]))[2]
```

<a id="sym-198348"></a>

## GetVertexFactoryIntermediates

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 297 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 297–365

```
299 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
300 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
302 Объявляет — float3 Position;
303 Объявляет — half3 Color;
304 Объявляет — half Intensity;
305 Объявляет — uint MetaData;
307 Если (bUseStaticBuffers)
309   Записывает в Position значение Input.Position.xyz
310   Записывает в MetaData значение Input.MetaData
311   Записывает в Color значение Input.Color.rgb
312   Записывает в Intensity значение Input.Color.a
314 Иначе
316   Объявляет — uint Idx = (Input.VertexId / 4) * 5;
317   Записывает в Position значение float3(LidarVF.VertexFetch_Buffer[Idx], LidarVF.VertexFetch_Buffer[Idx + 1], LidarVF.VertexFetch_Buffer[Idx + 2])
319   Объявляет — uint ColorData = asuint(LidarVF.VertexFetch_Buffer[Idx + 3]);
320   Записывает в Color значение half3(0x000000FF & (ColorData >> 16), 0x000000FF & (ColorData >> 8), 0x000000FF & ColorData) * 0.003921568627451
321   Записывает в Intensity значение (0x000000FF & (ColorData >> 24)) * 0.003921568627451
323   Записывает в MetaData значение asuint(LidarVF.VertexFetch_Buffer[Idx + 4])
326 Записывает в Intermediates.TangentToLocal значение CalcTangentToLocal(MetaData)
327 Записывает в Intermediates.TangentToWorldSign значение Intermediates.SceneData.InstanceData.DeterminantSign
328 Записывает в Intermediates.TangentToWorld значение CalcTangentToWorldNoScale(Intermediates.TangentToLocal)
329 Записывает в Intermediates.Position значение ApplyClipping(Position + LocationOffset)
333 Записывает в MetaData значение 0x000000FF & (MetaData >> 24)
334 Объявляет — uint bSelected = clamp(0x00000040 & MetaData, 0, 1);
335 Объявляет — uint Classification = 0x0000001F & (MetaData >> 1);
337 Объявляет — half3 ElevationColor = lerp(ElevationColorBottom, ElevationColorTop, clamp((Position.z + BoundsSize.z * 0.5) / BoundsSize.z, 0, 1));
338 Объявляет — half3 PositionColor = (Position + BoundsSize * 0.5) / BoundsSize;
339 Объявляет — float4 ClassificationColor = ClassificationColors[Classification];
342 Записывает в Color значение lerp(Color, lerp(lerp(PositionColor, ClassificationColor.rgb, bUseClassification), ElevationColor, bUseElevationColor), bUseColorOverride)
345 Записывает в Color значение lerp(Color, Color * Intensity, IntensityInfluence)
349 Записывает в Color значение lerp(dot(Color, half3(0.299, 0.587, 0.144)), Color, Saturation.rgb * Saturation.a)
350 Обновляет Color операцией *= с Tint
351 Записывает в Color значение pow(Color, 2.2 * Gamma.rgb * Gamma.a)
352 Записывает в Color значение (Color - 0.5) * Contrast.rgb * Contrast.a + 0.5
353 Обновляет Color операцией += с Offset.rgb * Offset.a
354 Записывает в Color значение clamp(Color, 0, 1)
358 Записывает в Color значение lerp(Color, SelectionColor, bSelected)
360 Записывает в Intermediates.Color значение half4(Color, bUseCircle)
361 Записывает в Intermediates.Alpha значение lerp(1, ClassificationColor.a, bUseClassification || bUseClassificationAlpha)
364 Возвращает Intermediates
```

<a id="sym-198349"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 367 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 367–377

```
369 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
370 Записывает в Interpolants.TangentToWorld0 значение float4(Intermediates.TangentToWorld[0], 0)
371 Записывает в Interpolants.TangentToWorld2 значение float4(Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
372 Записывает в Interpolants.Color значение VertexParameters.VertexColor
373 Записывает в Interpolants.Alpha значение Intermediates.Alpha
374 Записывает в Interpolants.TexCoords значение PrecomputedUV_Quad[Input.VertexId % 4 + 4]
376 Возвращает Interpolants
```

<a id="sym-198350"></a>

## VertexFactoryGetTangentToLocal

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 379 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 379–382

```
381 Возвращает Intermediates.TangentToLocal
```

<a id="sym-198351"></a>

## VertexFactoryGetWorldPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 385 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 385–390

```
387 Объявляет — float4 WorldPosition = TransformLocalToTranslatedWorld(Intermediates.Position, Intermediates.SceneData.Primitive.LocalToWorld);
388 Записывает в WorldPosition.xyz значение ProcessPosition(WorldPosition.xyz, Intermediates.TangentToLocal, Input.VertexId)
389 Возвращает WorldPosition
```

<a id="sym-198352"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 392 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 392–396

```
395 Возвращает Intermediates.Position
```

<a id="sym-198353"></a>

## VertexFactoryGetWorldPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 397 · function

```
float4 VertexFactoryGetWorldPosition(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 397–404

```
399 Объявляет — float4 WorldPosition = TransformLocalToTranslatedWorld( ApplyClipping((bUseStaticBuffers ? Input.Position.xyz : LidarGetInstancePosition(Input.VertexId)) + LocationOffset), GetPrimitiveDataFromUniformBuffer().LocalToWorld);
402 Записывает в WorldPosition.xyz значение ProcessPosition(WorldPosition.xyz, Input.VertexId)
403 Возвращает WorldPosition
```

<a id="sym-198354"></a>

## VertexFactoryGetWorldPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 405 · function

```
float4 VertexFactoryGetWorldPosition(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 405–412

```
407 Объявляет — float4 WorldPosition = TransformLocalToTranslatedWorld( ApplyClipping((bUseStaticBuffers ? Input.Position.xyz : LidarGetInstancePosition(Input.VertexId)) + LocationOffset), GetPrimitiveDataFromUniformBuffer().LocalToWorld);
410 Записывает в WorldPosition.xyz значение ProcessPosition(WorldPosition.xyz, Input.VertexId)
411 Возвращает WorldPosition
```

<a id="sym-198355"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 413 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 413–416

```
415 Возвращает InWorldPosition
```

<a id="sym-198356"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 417 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 417–420

```
419 Возвращает TranslatedWorldPosition
```

<a id="sym-198357"></a>

## VertexFactoryGetWorldNormal

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 421 · function

```
float3 VertexFactoryGetWorldNormal(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 421–424

```
423 Возвращает RotateLocalToWorld(bUseStaticBuffers ? Input.Normal.xyz : LidarGetInstanceNormal(Input.VertexId))
```

<a id="sym-198358"></a>

## VertexFactoryGetWorldNormal

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 425 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат индексирования Intermediates.TangentToWorld значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Intermediates.TangentToWorld.

AST · строки 425–428

```
427 Возвращает Intermediates.TangentToWorld[2]
```

<a id="sym-198359"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 431 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 431–434

```
433 Возвращает mul(float4(Intermediates.Position, 1), DFMultiplyAffineTranslationDemote(Intermediates.SceneData.InstanceData.PrevLocalToWorld, ResolvedView.PrevPreViewTranslation))
```

<a id="sym-198360"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 437 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 437–441

```
440 Возвращает Intermediates.Position
```

<a id="sym-198361"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 443 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0199.md#sym-198360)

<a id="sym-198362"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 444 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0199.md#sym-198352)

<a id="sym-198363"></a>

## GetMaterialVertexParameters

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 447 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 447–480

```
454 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
455 Записывает в Result.SceneData значение Intermediates.SceneData
457 Записывает в Result.WorldPosition значение WorldPosition
458 Если (bIsPreviousFrame)
460   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
462 Иначе
464   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
466 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
468 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
469 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2]
470 Записывает в Result.PreSkinnedPosition значение WorldPosition
471 Записывает в Result.VertexColor значение Intermediates.Color
473 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
474   Записывает в Result.TexCoords[0] значение PrecomputedUV_Quad[Input.VertexId % 4]
477 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
479 Возвращает Result
```

<a id="sym-198364"></a>

## GetMaterialPixelParameters

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 482 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST · строки 482–500

```
484 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
486 Записывает в Result.TwoSidedSign значение 1
487 Записывает в Result.VertexColor значение Interpolants.Color
488 Записывает в Result.VertexColor.a значение saturate((lerp(1, 1 - distance(Interpolants.TexCoords, 0.5), Interpolants.Color.a) - 0.5) * 10000) * Interpolants.Alpha
490 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
491 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
492 Записывает в Result.UnMirrored значение TangentToWorld2.w
493 Записывает в Result.TangentToWorld значение AssembleTangentToWorld(TangentToWorld0, TangentToWorld2)
495 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
496   Записывает в Result.TexCoords[0] значение Interpolants.TexCoords
499 Возвращает Result
```

<a id="sym-198365"></a>

## VertexFactoryGetInstanceHitProxyId

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 505 · function

```
float4 VertexFactoryGetInstanceHitProxyId(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 505–505

```
505 Возвращает 0
```

<a id="sym-198366"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 508 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 508–512

```
510 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveDataFromUniformBuffer();
511 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-198367"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 520 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 520–527

```
522 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
523   Возвращает Interpolants.InterpolantsVSToPS.TexCoords.xy
524   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
525     Возвращает float2(0,0)
```

<a id="sym-198368"></a>

## VertexFactoryAssignInterpolants

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 529 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 529–532

```
531 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-198369"></a>

## VertexFactoryGetRayTracingInterpolants

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 534 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 534–539

```
536 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
537 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
538 Возвращает Interpolants
```

<a id="sym-198370"></a>

## VertexFactoryInterpolate

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 541 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 541–560

```
543 Объявляет — FVertexFactoryRayTracingInterpolants O;
548 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
549 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
551 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
552   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
555 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
556   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords)
559 Возвращает O
```

<a id="sym-198371"></a>

## VertexFactoryGetPrimitiveId

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 563 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 563–566

```
565 Возвращает 0
```

<a id="sym-198372"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 569 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 569–572

```
571 Возвращает 0
```

<a id="sym-198373"></a>

## LoadVertexFactoryInputFromIndices

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 575 · function

```
FVertexFactoryInput LoadVertexFactoryInputFromIndices(uint TriangleIndex,int VertexIndex)
```

AST · строки 575–601

```
577 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
579 Записывает в Input.VertexId значение TriangleIndex * 3 + VertexIndex
587 Объявляет — uint VertexOffset = (bUseStaticBuffers ? Input.VertexId : floor(Input.VertexId / 4)) * 5;
590 Объявляет — float ZOffset = 0.3;
592 Записывает в Input.Position.x значение LidarVF.VertexFetch_Buffer[VertexOffset + 0]
593 Записывает в Input.Position.y значение LidarVF.VertexFetch_Buffer[VertexOffset + 1]
594 Записывает в Input.Position.z значение LidarVF.VertexFetch_Buffer[VertexOffset + 2] - ZOffset
596 Объявляет — uint ColorData = asuint(LidarVF.VertexFetch_Buffer[VertexOffset + 3]);
597 Записывает в Input.Color значение half4(0x000000FF & (ColorData >> 16), 0x000000FF & (ColorData >> 8), 0x000000FF & ColorData, 0x000000FF & (ColorData >> 24)) * 0.003921568627451
598 Записывает в Input.MetaData значение asuint(LidarVF.VertexFetch_Buffer[VertexOffset + 4])
600 Возвращает Input
```

<a id="sym-198374"></a>

## LoadVertexFactoryInputForHGS

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 604 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 604–613

```
606 Объявляет — FVertexFactoryInput Input = LoadVertexFactoryInputFromIndices(TriangleIndex, VertexIndex);
608 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
609   Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
612 Возвращает Input
```

<a id="sym-198375"></a>

## LoadVertexFactoryInputForDynamicUpdate

Plugins/Enterprise/LidarPointCloud/Shaders/Private/LidarPointCloudVertexFactory.ush, строка 618 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 618–626

```
620 Объявляет — FVertexFactoryInput Input = LoadVertexFactoryInputFromIndices(TriangleIndex, VertexIndex);
622 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
623 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, PrimitiveData.InstanceSceneDataOffset + DrawInstanceId, DrawInstanceId)
625 Возвращает Input
```

<a id="sym-198376"></a>

## UActorFactoryLidarPointCloud::UActorFactoryLidarPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.cpp, строка 11 · function

```
UActorFactoryLidarPointCloud::UActorFactoryLidarPointCloud(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DisplayName значение LOCTEXT("LidarPointCloudDisplayName", "LiDAR Point Cloud")
15 Записывает в NewActorClass значение ALidarPointCloudActor::StaticClass()
16 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-198377"></a>

## UActorFactoryLidarPointCloud::CanCreateActorFrom

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.cpp, строка 19 · function

```
bool UActorFactoryLidarPointCloud::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 19–28

```
21 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(ULidarPointCloud::StaticClass()))
23   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoPointCloud", "A valid LiDAR Point Cloud must be specified.")
24   Возвращает false
27 Возвращает true
```

<a id="sym-198378"></a>

## UActorFactoryLidarPointCloud::PostSpawnActor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.cpp, строка 30 · function

```
void UActorFactoryLidarPointCloud::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 30–41

```
32 Вызывает Super::PostSpawnActor(Asset, NewActor)
34 Объявляет — ULidarPointCloud* PointCloud = CastChecked<ULidarPointCloud>(Asset);
36 Вызывает UE_LOGF(LogActorFactory, Log, "Actor Factory created %ls", *PointCloud->GetName())
39 Объявляет — ALidarPointCloudActor* PointCloudActor = CastChecked<ALidarPointCloudActor>(NewActor);
40 Вызывает PointCloudActor->GetPointCloudComponent()->SetPointCloud(PointCloud)
```

<a id="sym-198379"></a>

## UActorFactoryLidarPointCloud::GetAssetFromActorInstance

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.cpp, строка 43 · function

```
UObject * UActorFactoryLidarPointCloud::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 43–49

```
45 Вызывает check(Instance->IsA(NewActorClass))
46 Объявляет — ALidarPointCloudActor* PCA = CastChecked<ALidarPointCloudActor>(Instance);
48 Возвращает PCA->GetPointCloudComponent()->GetPointCloud()
```

<a id="sym-198380"></a>

## UActorFactoryLidarPointCloud::AlignObjectToSurfaceNormal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.cpp, строка 51 · function

```
FQuat UActorFactoryLidarPointCloud::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 51–55

```
54 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-198381"></a>

## UActorFactoryLidarPointCloud::CanCreateActorFrom

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.h, строка 19 · prototype

```
bool UActorFactoryLidarPointCloud::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0199.md#sym-198377)

Комментарий исходника

```
Begin UActorFactory Interface
```

<a id="sym-198382"></a>

## UActorFactoryLidarPointCloud::PostSpawnActor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.h, строка 20 · prototype

```
void UActorFactoryLidarPointCloud::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0199.md#sym-198378)

<a id="sym-198383"></a>

## UActorFactoryLidarPointCloud::GetAssetFromActorInstance

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.h, строка 21 · prototype

```
UObject * UActorFactoryLidarPointCloud::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0199.md#sym-198379)

<a id="sym-198384"></a>

## UActorFactoryLidarPointCloud::AlignObjectToSurfaceNormal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/ActorFactoryLidarPointCloud.h, строка 22 · prototype

```
FQuat UActorFactoryLidarPointCloud::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198380)

<a id="sym-198385"></a>

## UAssetDefinition_LidarPointCloud::GetAssetDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 17 · function

```
FText UAssetDefinition_LidarPointCloud::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_LidarPointCloud", "LiDAR Point Cloud". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_LidarPointCloud", "LiDAR Point Cloud")
```

<a id="sym-198386"></a>

## UAssetDefinition_LidarPointCloud::OpenAssets

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 22 · function

```
EAssetCommandResult UAssetDefinition_LidarPointCloud::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 22–31

```
24 Перебор — for (ULidarPointCloud* PointCloud : OpenArgs.LoadObjects<ULidarPointCloud>())
26   Объявляет — TSharedRef<FLidarPointCloudEditor> NewPointCloudEditor(new FLidarPointCloudEditor());
27   Вызывает NewPointCloudEditor->InitPointCloudEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, PointCloud)
30 Возвращает EAssetCommandResult::Handled
```

<a id="sym-198387"></a>

## UAssetDefinition_LidarPointCloud::GetAssetCategories

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LidarPointCloud::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
36 Возвращает Categories
```

<a id="sym-198388"></a>

## UAssetDefinition_LidarPointCloud::GetAssetClass

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 39 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LidarPointCloud::GetAssetClass() const
```

Возвращает результат ULidarPointCloud::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает ULidarPointCloud::StaticClass()
```

<a id="sym-198389"></a>

## MenuExtension_LidarPointCloud::ExecuteMerge

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 47 · function

```
void MenuExtension_LidarPointCloud::ExecuteMerge(TArray<ULidarPointCloud * > PointClouds)
```

AST · строки 47–64

```
49 Если (PointClouds.Num() < 2)
51   Завершает вызов без значения
54 Объявляет — FString PackageName = PointClouds[0]->GetOutermost()->GetName() + TEXT("_Merged");
55 Объявляет — UPackage* MergedCloudPackage = UPackageTools::FindOrCreatePackageForAssetType(FName(*PackageName), ULidarPointCloud::StaticClass());
56 Если (IsValid(MergedCloudPackage))
58   Вызывает MergedCloudPackage->SetPackageFlags(PKG_NewlyCreated)
60   Объявляет — ULidarPointCloud* PC = NewObject<ULidarPointCloud>(MergedCloudPackage, FName(*FPaths::GetBaseFilename(MergedCloudPackage->GetName())), EObjectFlags::RF_Public | EObjectFlags::RF_Standalone | EObjectFlags::RF_Transactional);
62   Вызывает FLidarPointCloudEditorHelper::MergeLidar(PC, PointClouds)
```

<a id="sym-198390"></a>

## MenuExtension_LidarPointCloud::ExecuteAlign

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 66 · function

```
void MenuExtension_LidarPointCloud::ExecuteAlign(TArray<ULidarPointCloud * > PointClouds)
```

AST · строки 66–77

```
68 Если (PointClouds.Num() < 2)
70   Завершает вызов без значения
73 Объявляет — FScopedSlowTask ProgressDialog(1, LOCTEXT("Align", "Aligning Point Clouds..."));
74 Вызывает ProgressDialog.MakeDialog()
75 Вызывает ProgressDialog.EnterProgressFrame(1.f)
76 Вызывает ULidarPointCloud::AlignClouds(PointClouds)
```

<a id="sym-198391"></a>

## MenuExtension_LidarPointCloud::ExecuteCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 79 · function

```
void MenuExtension_LidarPointCloud::ExecuteCollision(TArray<ULidarPointCloud * > PointClouds)
```

AST · строки 79–85

```
81 Перебор — for (ULidarPointCloud* PC : PointClouds)
83   Вызывает PC->BuildCollision()
```

<a id="sym-198392"></a>

## MenuExtension_LidarPointCloud::ExecuteNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 87 · function

```
void MenuExtension_LidarPointCloud::ExecuteNormals(TArray<ULidarPointCloud * > PointClouds)
```

AST · строки 87–99

```
89 Перебор — for (ULidarPointCloud* PC : PointClouds)
92   Если (!PC->IsFullyLoaded())
94     Вызывает PC->LoadAllNodes()
97   Вызывает PC->CalculateNormals(nullptr, nullptr)
```

<a id="sym-198393"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 103 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102
```

Лямбда AST · строки 103–169

```
103 Захват лямбды — []
104 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULidarPointCloud::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULidarPointCloud::StaticClass()); if (Assets.Num() > 1) { InSection.AddMenuEntry("LidarPointCloud_Merge", LOCTEXT("LidarPointCloud_Merge", "Merge Selected"), LOCTEXT("LidarPointCloud_MergeTooltip", "Merges selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitMerge"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteMerge(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); InSection.AddMenuEntry("LidarPointCloud_Align", LOCTEXT("LidarPointCloud_Align", "Align Selected"), LOCTEXT("LidarPointCloud_AlignTooltip", "Aligns selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitAlign"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteAlign(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); } InSection.AddMenuEntry("LidarPointCloud_BuildCollision", LOCTEXT("LidarPointCloud_BuildCollision", "Build Collision"), LOCTEXT("LidarPointCloud_BuildCollisionTooltip", "Builds collision for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitCollision"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteCollision(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); InSection.AddMenuEntry("LidarPointCloud_CalculateNormals", LOCTEXT("LidarPointCloud_CalculateNormals", "Calculate Normals"), LOCTEXT("LidarPointCloud_CalculateNormalsTooltip", "Calculates normals for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitNormals"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteNormals(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); } })); }))
```

<a id="sym-198394"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 105 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202()
```

Лямбда AST · строки 105–168

```
104 Захват лямбды — []
106 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
107 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULidarPointCloud::StaticClass());
109 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
110 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULidarPointCloud::StaticClass()); if (Assets.Num() > 1) { InSection.AddMenuEntry("LidarPointCloud_Merge", LOCTEXT("LidarPointCloud_Merge", "Merge Selected"), LOCTEXT("LidarPointCloud_MergeTooltip", "Merges selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitMerge"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteMerge(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); InSection.AddMenuEntry("LidarPointCloud_Align", LOCTEXT("LidarPointCloud_Align", "Align Selected"), LOCTEXT("LidarPointCloud_AlignTooltip", "Aligns selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitAlign"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteAlign(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); } InSection.AddMenuEntry("LidarPointCloud_BuildCollision", LOCTEXT("LidarPointCloud_BuildCollision", "Build Collision"), LOCTEXT("LidarPointCloud_BuildCollisionTooltip", "Builds collision for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitCollision"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteCollision(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); InSection.AddMenuEntry("LidarPointCloud_CalculateNormals", LOCTEXT("LidarPointCloud_CalculateNormals", "Calculate Normals"), LOCTEXT("LidarPointCloud_CalculateNormalsTooltip", "Calculates normals for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitNormals"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteNormals(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } })); } }))
```

<a id="sym-198395"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 111 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302(FToolMenuSection& InSection)
```

Лямбда AST · строки 111–167

```
110 Захват лямбды — []
112 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
114   Объявляет — TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULidarPointCloud::StaticClass());
116   Если (Assets.Num() > 1)
118     Вызывает InSection.AddMenuEntry("LidarPointCloud_Merge", LOCTEXT("LidarPointCloud_Merge", "Merge Selected"), LOCTEXT("LidarPointCloud_MergeTooltip", "Merges selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitMerge"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteMerge(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } }))
130     Вызывает InSection.AddMenuEntry("LidarPointCloud_Align", LOCTEXT("LidarPointCloud_Align", "Align Selected"), LOCTEXT("LidarPointCloud_AlignTooltip", "Aligns selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitAlign"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteAlign(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } }))
143   Вызывает InSection.AddMenuEntry("LidarPointCloud_BuildCollision", LOCTEXT("LidarPointCloud_BuildCollision", "Build Collision"), LOCTEXT("LidarPointCloud_BuildCollisionTooltip", "Builds collision for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitCollision"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteCollision(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } }))
155   Вызывает InSection.AddMenuEntry("LidarPointCloud_CalculateNormals", LOCTEXT("LidarPointCloud_CalculateNormals", "Calculate Normals"), LOCTEXT("LidarPointCloud_CalculateNormalsTooltip", "Calculates normals for all selected point cloud assets."), FSlateIcon("LidarPointCloudStyle", "LidarPointCloudEditor.ToolkitNormals"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { ExecuteNormals(CBContext->LoadSelectedObjects<ULidarPointCloud>()); } }))
```

<a id="sym-198396"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 123 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50402(const FToolMenuContext& Context)
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — []
124 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context))
126   Вызывает ExecuteMerge(CBContext->LoadSelectedObjects<ULidarPointCloud>())
```

<a id="sym-198397"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 135 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50502(const FToolMenuContext& Context)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — []
136 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context))
138   Вызывает ExecuteAlign(CBContext->LoadSelectedObjects<ULidarPointCloud>())
```

<a id="sym-198398"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 148 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50602(const FToolMenuContext& Context)
```

Лямбда AST · строки 148–153

```
147 Захват лямбды — []
149 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context))
151   Вызывает ExecuteCollision(CBContext->LoadSelectedObjects<ULidarPointCloud>())
```

<a id="sym-198399"></a>

## MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.cpp, строка 160 · function

```
MenuExtension_LidarPointCloud::__anon543608f50102::__anon543608f50202::__anon543608f50302::__anon543608f50702(const FToolMenuContext& Context)
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — []
161 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context))
163   Вызывает ExecuteNormals(CBContext->LoadSelectedObjects<ULidarPointCloud>())
```

<a id="sym-198400"></a>

## UAssetDefinition_LidarPointCloud::GetAssetDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 15 · prototype

```
FText UAssetDefinition_LidarPointCloud::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198385)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-198401"></a>

## UAssetDefinition_LidarPointCloud::GetAssetColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 16 · function

```
FLinearColor UAssetDefinition_LidarPointCloud::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(0, 128, 128)
```

<a id="sym-198402"></a>

## UAssetDefinition_LidarPointCloud::GetAssetClass

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_LidarPointCloud::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198388)

<a id="sym-198403"></a>

## UAssetDefinition_LidarPointCloud::OpenAssets

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_LidarPointCloud::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198386)

<a id="sym-198404"></a>

## UAssetDefinition_LidarPointCloud::GetAssetCategories

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LidarPointCloud::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198387)

<a id="sym-198405"></a>

## UAssetDefinition_LidarPointCloud::CanImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/AssetDefinition_LidarPointCloud.h, строка 20 · function

```
bool UAssetDefinition_LidarPointCloud::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-198406"></a>

## ULidarEditorMode::ULidarEditorMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 23 · function

```
ULidarEditorMode::ULidarEditorMode()
```

AST · строки 23–32

```
24 Инициализирует — : Super()
26 Записывает в Info значение FEditorModeInfo( FLidarEditorModes::EM_Lidar, NSLOCTEXT("EditorModes", "LidarMode", "Lidar"), FSlateIcon(FLidarPointCloudStyle::GetStyleSetName(), "ClassThumbnail.LidarPointCloud", "ClassIcon.LidarPointCloud"), true )
```

<a id="sym-198407"></a>

## ULidarEditorMode::Enter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 34 · function

```
void ULidarEditorMode::Enter()
```

AST · строки 34–52

```
36 Вызывает Super::Enter()
38 Вызывает GEditor->SelectNone(true, true)
40 Объявляет — const FLidarPointCloudEditorCommands& Commands = FLidarPointCloudEditorCommands::Get();
42 Операция — #define REGISTER_TOOL(Tool) RegisterTool(Commands.Toolkit##Tool, TEXT("Lidar"#Tool"Tool"), NewObject<ULidarEditorToolBuilder##Tool>())
43 Вызывает REGISTER_TOOL(Select)
44 Вызывает REGISTER_TOOL(BoxSelection)
45 Вызывает REGISTER_TOOL(PolygonalSelection)
46 Вызывает REGISTER_TOOL(LassoSelection)
47 Вызывает REGISTER_TOOL(PaintSelection)
48 Операция — #undef REGISTER_TOOL
50 Вызывает GetToolManager()->SelectActiveToolType(EToolSide::Mouse, "LidarSelectTool")
51 Вызывает GetToolManager()->ActivateTool(EToolSide::Mouse)
```

<a id="sym-198408"></a>

## ULidarEditorMode::IsSelectionAllowed

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 54 · function

```
bool ULidarEditorMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 54–57

```
56 Возвращает InActor && (InActor->IsA(ALidarPointCloudActor::StaticClass()) || InActor->IsA(ALidarClippingVolume::StaticClass()))
```

<a id="sym-198409"></a>

## ULidarEditorMode::CreateToolkit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 59 · function

```
void ULidarEditorMode::CreateToolkit()
```

AST · строки 59–62

```
61 Записывает в Toolkit значение MakeShareable(new FLidarPointCloudEdModeToolkit)
```

<a id="sym-198410"></a>

## ULidarEditorMode::GetPivotForOrbit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 64 · function

```
bool ULidarEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 64–72

```
66 Если (GCurrentLevelEditingViewportClient)
68   Записывает в OutPivot значение GCurrentLevelEditingViewportClient->GetViewTransform().GetLookAt()
69   Возвращает true
71 Возвращает false
```

<a id="sym-198411"></a>

## ULidarEditorMode::GetModeCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 74 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> ULidarEditorMode::GetModeCommands() const
```

Возвращает результат FLidarPointCloudEditorCommands::GetToolkitCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FLidarPointCloudEditorCommands::GetToolkitCommands()
```

<a id="sym-198412"></a>

## ULidarEditorMode::CancelActiveToolAction

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 79 · function

```
void ULidarEditorMode::CancelActiveToolAction()
```

AST · строки 79–88

```
81 Если (GetToolManager()->HasAnyActiveTool())
83   Если (IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(GetToolManager()->GetActiveTool(EToolSide::Mouse)))
85     Вызывает CancelAPI->ExecuteNestedCancelCommand()
```

<a id="sym-198413"></a>

## ULidarEditorMode::BindCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 90 · function

```
void ULidarEditorMode::BindCommands()
```

AST · строки 90–102

```
92 Объявляет — const FLidarPointCloudEditorCommands& Commands = FLidarPointCloudEditorCommands::Get();
93 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
95 Вызывает CommandList->MapAction( Commands.ToolktitCancelSelection, FExecuteAction::CreateUObject(this, &ULidarEditorMode::CancelActiveToolAction), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-198414"></a>

## ULidarEditorMode::OnToolStarted

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 104 · function

```
void ULidarEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 104–116

```
106 Если (const ULidarEditorToolBase* LidarTool = Cast<ULidarEditorToolBase>(Tool))
108   Вызывает GetToolManager()->DisplayMessage(LidarTool->GetToolMessage(), EToolMessageLevel::UserNotification)
110   Если (FLidarPointCloudEdModeToolkit* LidarToolkit = (FLidarPointCloudEdModeToolkit*)Toolkit.Get())
112     Вызывает LidarToolkit->SetActorSelection(LidarTool->IsActorSelection())
113     Вызывает LidarToolkit->SetBrushTool(Cast<ULidarEditorToolPaintSelection>(Tool))
```

<a id="sym-198415"></a>

## ULidarEditorMode::OnToolEnded

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.cpp, строка 118 · function

```
void ULidarEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 118–124

```
120 Если (Tool && Tool->IsA(ULidarEditorToolSelectionBase::StaticClass()))
122   Вызывает FLidarPointCloudEditorHelper::ClearSelection()
```

<a id="sym-198416"></a>

## ULidarEditorMode::ULidarEditorMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 22 · prototype

```
ULidarEditorMode::ULidarEditorMode()
```

[Разбор связанной реализации](symbols-0199.md#sym-198406)

<a id="sym-198417"></a>

## ULidarEditorMode::Enter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 24 · prototype

```
void ULidarEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0199.md#sym-198407)

<a id="sym-198418"></a>

## ULidarEditorMode::IsSelectionAllowed

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 25 · prototype

```
bool ULidarEditorMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198408)

<a id="sym-198419"></a>

## ULidarEditorMode::CreateToolkit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 26 · prototype

```
void ULidarEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0199.md#sym-198409)

<a id="sym-198420"></a>

## ULidarEditorMode::GetPivotForOrbit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 27 · prototype

```
bool ULidarEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198410)

<a id="sym-198421"></a>

## ULidarEditorMode::GetModeCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 28 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> ULidarEditorMode::GetModeCommands() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198411)

<a id="sym-198422"></a>

## ULidarEditorMode::BindCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 29 · prototype

```
void ULidarEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0199.md#sym-198413)

<a id="sym-198423"></a>

## ULidarEditorMode::OnToolStarted

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 30 · prototype

```
void ULidarEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0199.md#sym-198414)

<a id="sym-198424"></a>

## ULidarEditorMode::OnToolEnded

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 31 · prototype

```
void ULidarEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0199.md#sym-198415)

<a id="sym-198425"></a>

## ULidarEditorMode::RequiresLegacyViewportInteractions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 32 · function

```
bool ULidarEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-198426"></a>

## ULidarEditorMode::CancelActiveToolAction

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdMode.h, строка 34 · prototype

```
void ULidarEditorMode::CancelActiveToolAction()
```

[Разбор связанной реализации](symbols-0199.md#sym-198412)

<a id="sym-198427"></a>

## SLidarEditorWidget::Construct

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 23 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SLidarEditorWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 23–388

```
25 Записывает в LidarEditorMode значение (ULidarEditorMode*)GLevelEditorModeTools().GetActiveMode(FLidarEditorModes::EM_Lidar)
28 Объявляет — FMargin StandardPadding(5.f, 2.f);
29 Объявляет — FMargin HeaderPadding(8.f, 4.f);
31 Объявляет — FSlateFontInfo HeaderFont = FAppStyle::GetFontStyle(TEXT("DetailsView.CategoryFontStyle"));
31 Записывает в HeaderFont.Size значение 11
32 Объявляет — FSlateFontInfo StandardFont = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
33 Объявляет — FSlateFontInfo LabelFont = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
33 Записывает в LabelFont.Size значение 9
35 Операция — #define HEADEREX(ContText, Category) +SVerticalBox::Slot().AutoHeight().Padding(FMargin(0.0f, 5.0f))[SNew(SHeaderRow)+SHeaderRow::Column(ContText).HAlignCell(HAlign_Left).FillWidth(1).HeaderContentPadding(HeaderPadding)[SNew(STextBlock).Text(LOCTEXT(Category, ContText)).Font(HeaderFont)]]
36 Операция — #define HEADER(ContText) HEADEREX(ContText, ContText"Header")
37 Операция — #define BUTTON(Category, Context, Tooltip, Action) +SHorizontalBox::Slot().Padding(StandardPadding).FillWidth(0.5f)[SNew(SButton).HAlign(HAlign_Center).Text(LOCTEXT(Category,Context)).OnClicked_Lambda([this]{ Action return FReply::Handled(); }).ToolTipText(LOCTEXT(Category"Tip",Tooltip))]
38 Операция — #define BUTTON_ANY(Category, Context, Tooltip, Action) +SHorizontalBox::Slot().Padding(StandardPadding).FillWidth(0.5f)[SNew(SButton).HAlign(HAlign_Center).Text(LOCTEXT(Category,Context)).OnClicked_Lambda([this]{ Action return FReply::Handled(); }).IsEnabled(this, &SLidarEditorWidget::IsAnySelection).ToolTipText(LOCTEXT(Category"Tip",Tooltip))]
39 Операция — #define BUTTON_POINTS(Category, Context, Tooltip, Action) +SHorizontalBox::Slot().Padding(StandardPadding).FillWidth(0.5f)[SNew(SButton).HAlign(HAlign_Center).Text(LOCTEXT(Category,Context)).OnClicked_Lambda([this]{ Action return FReply::Handled(); }).IsEnabled(this, &SLidarEditorWidget::IsPointSelection).ToolTipText(LOCTEXT(Category"Tip",Tooltip))]
40 Операция — #define BUTTON_ACTORS(Category, Context, Tooltip, Action) +SHorizontalBox::Slot().Padding(StandardPadding).FillWidth(0.5f)[SNew(SButton).HAlign(HAlign_Center).Text(LOCTEXT(Category,Context)).OnClicked_Lambda([this]{ Action return FReply::Handled(); }).IsEnabled(this, &SLidarEditorWidget::IsActorSelection).ToolTipText(LOCTEXT(Category"Tip",Tooltip))]
42 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ANY("SelectionClear", "Clear", "Deselect all actors and points", { FLidarPointCloudEditorHelper::ClearActorSelection(); FLidarPointCloudEditorHelper::ClearSelection(); }) BUTTON("SelectionInvert", "Invert", "Invert selected actors or points", { if(IsActorSelection()) { FLidarPointCloudEditorHelper::InvertActorSelection(); } else { FLidarPointCloudEditorHelper::InvertSelection(); } }) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f)) [ SNew(SHeaderRow) .Visibility(this, &SLidarEditorWidget::GetBrushVisibility) +SHeaderRow::Column("Brush") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(HeaderPadding) [ SNew(STextBlock) .Text(LOCTEXT("BrushHeader", "Brush")) .Font(HeaderFont) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SLidarEditorWidget::GetBrushVisibility) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("BrushRadius", "Brush Radius")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(4096.0f) .MinDesiredValueWidth(50.0f) .SliderExponent(3.0f) .Value_Lambda([this] { return BrushTool ? BrushTool->BrushRadius : 0; }) .OnValueChanged_Lambda([this](float Value) { if(BrushTool) { BrushTool->BrushRadius = Value; } }) ] ] HEADER("Cleanup") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_POINTS("CleanupHideSelected", "Hide Selected", "Hide all selected points", {FLidarPointCloudEditorHelper::HideSelected();}) BUTTON("CleanupResetVisibility", "Reset Visibility", "Mark all hidden points as visible", {FLidarPointCloudEditorHelper::ResetVisibility();}) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_POINTS("CleanupDeleteSelected", "Delete Selected", "Permanently delete all selected points", {FLidarPointCloudEditorHelper::DeleteSelected();}) BUTTON("CleanupDeleteHidden", "Delete Hidden", "Permanently delete all hidden points", {FLidarPointCloudEditorHelper::DeleteHidden();}) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_POINTS("CleanupCropToSelection", "Crop To Selection", "Hides all points not within selection", { FLidarPointCloudEditorHelper::InvertSelection(); FLidarPointCloudEditorHelper::HideSelected(); }) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SSpacer) ] ] HEADER("Collisions") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("CollisionsErrorTooltip", "Determines the maximum error (in cm) of the collision. Lower values will require more time to build.")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("CollisionsError", "Max Error")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(512.0f) .MinDesiredValueWidth(50.0f) .Value_Lambda([this]{ return MaxCollisionError; }) .OnValueChanged_Lambda([this](float Value) { MaxCollisionError = Value; }) .IsEnabled(this, &SLidarEditorWidget::IsActorSelection) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ACTORS("CollisionsAdd", "Add Collision", "Generate collision for selected assets", { FLidarPointCloudEditorHelper::SetCollisionErrorForSelection(MaxCollisionError); FLidarPointCloudEditorHelper::BuildCollisionForSelection(); }) BUTTON_ACTORS("CollisionsRemove", "Remove Collision", "Removes any existing collisions from selected assets", {FLidarPointCloudEditorHelper::RemoveCollisionForSelection();}) ] HEADER("Normals") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("NormalsQualityTooltip", "Higher values will generally result in more accurate calculations, at the expense of time")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("NormalsQuality", "Quality")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SNumericEntryBox<int32>) .Font(StandardFont) .AllowSpin(true) .MinValue(0) .MaxValue(100) .Value_Lambda([this]{ return NormalsQuality; }) .OnValueChanged_Lambda([this](int32 Value) { NormalsQuality = Value; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("NormalsNoiseToleranceTooltip", "Higher values are less susceptible to noise, but will most likely lose finer details, especially around hard edges.")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("NormalsNoiseTolerance", "Noise Tolerance")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(20.0f) .MaxSliderValue(5.0f) .MinDesiredValueWidth(50.0f) .Value_Lambda([this]{ return NormalsNoiseTolerance; }) .OnValueChanged_Lambda([this](float Value) { NormalsNoiseTolerance = Value; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ANY("NormalsCalculate", "Calculate Normals", "Calculates normal vectors for all selected assets or points", { FLidarPointCloudEditorHelper::SetNormalsQuality(NormalsQuality, NormalsNoiseTolerance); if(IsPointSelection()) { FLidarPointCloudEditorHelper::CalculateNormalsForSelection(); } else { FLidarPointCloudEditorHelper::CalculateNormals(); } }) ] HEADER("Meshing") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("MeshingErrorTooltip", "Determines the maximum error (in cm) of the resulting mesh. Lower values will require more time to build.")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("MeshingError", "Max Error")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(512.0f) .MinDesiredValueWidth(50.0f) .Value_Lambda([this]{ return MaxMeshingError; }) .OnValueChanged_Lambda([this](float Value) { MaxMeshingError = Value; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("MeshingMergeTooltip", "When enabled, all elements will be combined into one big mesh")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("MeshingMerge", "Merge Meshes")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SCheckBox) .IsChecked_Lambda([this]{ return bMergeMeshes ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState Value) { bMergeMeshes = Value == ECheckBoxState::Checked; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("MeshingRetainTooltip", "When enabled, all generated meshes will retain the transforms of their source lidar data")) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(STextBlock) .Text(LOCTEXT("MeshingRetain", "Retain Transform")) .Font(LabelFont) ] + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SCheckBox) .IsChecked_Lambda([this]{ return !bMergeMeshes && bRetainTransform ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState Value) { bRetainTransform = Value == ECheckBoxState::Checked; }) .IsEnabled_Lambda([this] { return !bMergeMeshes; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ANY("MeshingBuild", "Create Static Mesh", "Generates a static mesh from selected assets or points", { FLidarPointCloudEditorHelper::MeshSelected(IsPointSelection(), MaxMeshingError, bMergeMeshes, !bMergeMeshes && bRetainTransform); }) ] HEADER("Alignment") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ACTORS("AlignmentCoords", "Original Coordinates", "Aligns all selected assets to their original coordinates", {FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection();}) BUTTON_ACTORS("AlignmentOrigin", "World Origin", "Aligns all selected assets relative to each other, while keeping the overall pivot around 0,0,0", {FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin();}) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ACTORS("AlignmentReset", "Reset Alignment", "Resets the pivot of all selected assets to 0,0,0", {FLidarPointCloudEditorHelper::CenterSelection();}) + SHorizontalBox::Slot() .Padding(StandardPadding) .FillWidth(0.5f) [ SNew(SSpacer) ] ] HEADEREX("Merge & Extract", "MergeExtract") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_POINTS("MergeExtractSelection", "Extract Selection", "Extracts the selected points as separate assets, removing them from the original one", {FLidarPointCloudEditorHelper::Extract();}) BUTTON_POINTS("MergeExtractCopy", "Extract as Copy", "Extracts the selected points as separate assets, retaining them in the original one", {FLidarPointCloudEditorHelper::ExtractAsCopy();}) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) BUTTON_ACTORS("MergeExtractActors", "Merge Actors", "Replaces all individual selected assets with a single new actor", {FLidarPointCloudEditorHelper::MergeSelectionByComponent(true);}) BUTTON_ACTORS("MergeExtractAssets", "Merge Assets", "Combines all selected assets into a single, large new asset", {FLidarPointCloudEditorHelper::MergeSelectionByData(true);}) ] ]
383 Операция — #undef BUTTON_ACTORS
384 Операция — #undef BUTTON_POINTS
385 Операция — #undef BUTTON
386 Операция — #undef HEADER
387 Операция — #undef HEADEREX
```

<a id="sym-198428"></a>

## SLidarEditorWidget::Construct::__anon796fec610102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 108 · function

```
SLidarEditorWidget::Construct::__anon796fec610102
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Возвращает BrushTool ? BrushTool->BrushRadius : 0
```

<a id="sym-198429"></a>

## SLidarEditorWidget::Construct::__anon796fec610202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 112 · function

```
SLidarEditorWidget::Construct::__anon796fec610202(float Value)
```

Лямбда AST · строки 112–117

```
111 Захват лямбды — [this]
113 Если (BrushTool)
115   Записывает в BrushTool->BrushRadius значение Value
```

<a id="sym-198430"></a>

## SLidarEditorWidget::Construct::__anon796fec610302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 176 · function

```
SLidarEditorWidget::Construct::__anon796fec610302
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Возвращает MaxCollisionError
```

<a id="sym-198431"></a>

## SLidarEditorWidget::Construct::__anon796fec610402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 177 · function

```
SLidarEditorWidget::Construct::__anon796fec610402(float Value)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Записывает в MaxCollisionError значение Value
```

<a id="sym-198432"></a>

## SLidarEditorWidget::Construct::__anon796fec610502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 215 · function

```
SLidarEditorWidget::Construct::__anon796fec610502
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [this]
215 Возвращает NormalsQuality
```

<a id="sym-198433"></a>

## SLidarEditorWidget::Construct::__anon796fec610602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 216 · function

```
SLidarEditorWidget::Construct::__anon796fec610602(int32 Value)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [this]
216 Записывает в NormalsQuality значение Value
```

<a id="sym-198434"></a>

## SLidarEditorWidget::Construct::__anon796fec610702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 243 · function

```
SLidarEditorWidget::Construct::__anon796fec610702
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает NormalsNoiseTolerance
```

<a id="sym-198435"></a>

## SLidarEditorWidget::Construct::__anon796fec610802

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 244 · function

```
SLidarEditorWidget::Construct::__anon796fec610802(float Value)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [this]
244 Записывает в NormalsNoiseTolerance значение Value
```

<a id="sym-198436"></a>

## SLidarEditorWidget::Construct::__anon796fec610902

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 289 · function

```
SLidarEditorWidget::Construct::__anon796fec610902
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Возвращает MaxMeshingError
```

<a id="sym-198437"></a>

## SLidarEditorWidget::Construct::__anon796fec610a02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 290 · function

```
SLidarEditorWidget::Construct::__anon796fec610a02(float Value)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Записывает в MaxMeshingError значение Value
```

<a id="sym-198438"></a>

## SLidarEditorWidget::Construct::__anon796fec610b02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 311 · function

```
SLidarEditorWidget::Construct::__anon796fec610b02
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [this]
311 Возвращает bMergeMeshes ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-198439"></a>

## SLidarEditorWidget::Construct::__anon796fec610c02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 312 · function

```
SLidarEditorWidget::Construct::__anon796fec610c02(ECheckBoxState Value)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [this]
312 Записывает в bMergeMeshes значение Value == ECheckBoxState::Checked
```

<a id="sym-198440"></a>

## SLidarEditorWidget::Construct::__anon796fec610d02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 333 · function

```
SLidarEditorWidget::Construct::__anon796fec610d02
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [this]
333 Возвращает !bMergeMeshes && bRetainTransform ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-198441"></a>

## SLidarEditorWidget::Construct::__anon796fec610e02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 334 · function

```
SLidarEditorWidget::Construct::__anon796fec610e02(ECheckBoxState Value)
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [this]
334 Записывает в bRetainTransform значение Value == ECheckBoxState::Checked
```

<a id="sym-198442"></a>

## SLidarEditorWidget::Construct::__anon796fec610f02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 335 · function

```
SLidarEditorWidget::Construct::__anon796fec610f02
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [this]
335 Возвращает !bMergeMeshes
```

<a id="sym-198443"></a>

## SLidarEditorWidget::IsActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 391 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SLidarEditorWidget::IsActorSelection() const
```

AST · строки 391–394

```
393 Возвращает bActorSelection && FLidarPointCloudEditorHelper::AreLidarActorsSelected() && !FLidarPointCloudEditorHelper::AreLidarPointsSelected()
```

<a id="sym-198444"></a>

## SLidarEditorWidget::IsPointSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 396 · function

```
bool SLidarEditorWidget::IsPointSelection() const
```

AST · строки 396–399

```
398 Возвращает !bActorSelection && FLidarPointCloudEditorHelper::AreLidarPointsSelected()
```

<a id="sym-198445"></a>

## SLidarEditorWidget::IsAnySelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 401 · function

```
bool SLidarEditorWidget::IsAnySelection() const
```

AST · строки 401–404

```
403 Возвращает FLidarPointCloudEditorHelper::AreLidarActorsSelected() || FLidarPointCloudEditorHelper::AreLidarPointsSelected()
```

<a id="sym-198446"></a>

## FLidarPointCloudEdModeToolkit::~FLidarPointCloudEdModeToolkit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 406 · function

```
FLidarPointCloudEdModeToolkit::~FLidarPointCloudEdModeToolkit()
```

AST · строки 406–410

```
408 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.RemoveAll(this)
409 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.RemoveAll(this)
```

<a id="sym-198447"></a>

## FLidarPointCloudEdModeToolkit::Init

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 412 · function

```
void FLidarPointCloudEdModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 412–420

```
414 Записывает в EditorWidget значение SNew(SLidarEditorWidget)
416 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
418 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.AddSP(this, &FLidarPointCloudEdModeToolkit::SetActiveToolMessage)
419 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.AddSP(this, &FLidarPointCloudEdModeToolkit::SetActiveToolMessage)
```

<a id="sym-198448"></a>

## FLidarPointCloudEdModeToolkit::GetToolkitFName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 422 · function

```
FName FLidarPointCloudEdModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "LidarEditMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает FName("LidarEditMode")
```

<a id="sym-198449"></a>

## FLidarPointCloudEdModeToolkit::GetBaseToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 427 · function

```
FText FLidarPointCloudEdModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "ToolkitName", "Lidar" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает LOCTEXT( "ToolkitName", "Lidar" )
```

<a id="sym-198450"></a>

## FLidarPointCloudEdModeToolkit::GetToolPaletteNames

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 432 · function

```
void FLidarPointCloudEdModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

Передаёт управление InPaletteName.Add с аргументами LidarEditorPalletes::Manage. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает InPaletteName.Add(LidarEditorPalletes::Manage)
```

<a id="sym-198451"></a>

## FLidarPointCloudEdModeToolkit::GetToolPaletteDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 437 · function

```
FText FLidarPointCloudEdModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

Возвращает результат LOCTEXT с аргументами "LidarMode_Manage", "Manage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает LOCTEXT("LidarMode_Manage", "Manage")
```

<a id="sym-198452"></a>

## FLidarPointCloudEdModeToolkit::GetActiveToolDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 442 · function

```
FText FLidarPointCloudEdModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 442–450

```
444 Если (UInteractiveTool* ActiveTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left))
446   Возвращает ActiveTool->GetClass()->GetDisplayNameText()
449 Возвращает LOCTEXT("LidarNoActiveTool", "LidarNoActiveTool")
```

<a id="sym-198453"></a>

## FLidarPointCloudEdModeToolkit::GetActiveToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 452 · function

```
FText FLidarPointCloudEdModeToolkit::GetActiveToolMessage() const
```

AST · строки 452–455

```
454 Возвращает ActiveToolMessageCache
```

<a id="sym-198454"></a>

## FLidarPointCloudEdModeToolkit::SetActiveToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 457 · function

```
void FLidarPointCloudEdModeToolkit::SetActiveToolMessage(const FText & Message)
```

AST · строки 457–469

```
459 Записывает в ActiveToolMessageCache значение Message
461 Если (ModeUILayer.IsValid())
463   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
464   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
465   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), Message)
468 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-198455"></a>

## FLidarPointCloudEdModeToolkit::SetActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 471 · function

```
void FLidarPointCloudEdModeToolkit::SetActorSelection(bool bNewActorSelection)
```

AST · строки 471–477

```
473 Если (EditorWidget.IsValid())
475   Записывает в EditorWidget->bActorSelection значение bNewActorSelection
```

<a id="sym-198456"></a>

## FLidarPointCloudEdModeToolkit::SetBrushTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.cpp, строка 479 · function

```
void FLidarPointCloudEdModeToolkit::SetBrushTool(ULidarEditorToolPaintSelection * NewBrushTool)
```

AST · строки 479–485

```
481 Если (EditorWidget.IsValid())
483   Записывает в EditorWidget->BrushTool значение NewBrushTool
```

<a id="sym-198457"></a>

## SLidarEditorWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 19 · function

```
SLidarEditorWidget::SLATE_BEGIN_ARGS(SLidarEditorWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-198458"></a>

## SLidarEditorWidget::Construct

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 23 · prototype

```
void SLidarEditorWidget::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-198459"></a>

## SLidarEditorWidget::IsActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 25 · prototype

```
bool SLidarEditorWidget::IsActorSelection() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-0199.md#sym-198463)

<a id="sym-198460"></a>

## SLidarEditorWidget::IsPointSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 26 · prototype

```
bool SLidarEditorWidget::IsPointSelection() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198444)

<a id="sym-198461"></a>

## SLidarEditorWidget::IsAnySelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 27 · prototype

```
bool SLidarEditorWidget::IsAnySelection() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198445)

<a id="sym-198462"></a>

## SLidarEditorWidget::IsBrushVisible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 28 · function

```
bool SLidarEditorWidget::IsBrushVisible() const
```

Результат определяет оператор != для левого операнда BrushTool и правого операнда nullptr.

AST · строки 28–28

```
28 Возвращает BrushTool != nullptr
```

<a id="sym-198463"></a>

## SLidarEditorWidget::GetActorVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 30 · function

```
EVisibility SLidarEditorWidget::GetActorVisibility() const
```

AST · строки 30–30

```
30 Возвращает IsActorSelection() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-198464"></a>

## SLidarEditorWidget::GetPointVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 31 · function

```
EVisibility SLidarEditorWidget::GetPointVisibility() const
```

AST · строки 31–31

```
31 Возвращает IsPointSelection() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-198465"></a>

## SLidarEditorWidget::GetAnyVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 32 · function

```
EVisibility SLidarEditorWidget::GetAnyVisibility() const
```

AST · строки 32–32

```
32 Возвращает IsAnySelection() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-198466"></a>

## SLidarEditorWidget::GetBrushVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 33 · function

```
EVisibility SLidarEditorWidget::GetBrushVisibility() const
```

AST · строки 33–33

```
33 Возвращает IsBrushVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-198467"></a>

## FLidarPointCloudEdModeToolkit::FLidarPointCloudEdModeToolkit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 56 · function

```
FLidarPointCloudEdModeToolkit::FLidarPointCloudEdModeToolkit()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-198468"></a>

## FLidarPointCloudEdModeToolkit::~FLidarPointCloudEdModeToolkit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 57 · prototype

```
FLidarPointCloudEdModeToolkit::~FLidarPointCloudEdModeToolkit()
```

[Разбор связанной реализации](symbols-0199.md#sym-198446)

<a id="sym-198469"></a>

## FLidarPointCloudEdModeToolkit::Init

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 60 · prototype

```
void FLidarPointCloudEdModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0199.md#sym-198447)

Комментарий исходника

```
Initializes the Lidar mode toolkit
```

<a id="sym-198470"></a>

## FLidarPointCloudEdModeToolkit::GetToolkitFName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 63 · prototype

```
FName FLidarPointCloudEdModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198448)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-198471"></a>

## FLidarPointCloudEdModeToolkit::GetBaseToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 64 · prototype

```
FText FLidarPointCloudEdModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198449)

<a id="sym-198472"></a>

## FLidarPointCloudEdModeToolkit::GetToolPaletteNames

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 65 · prototype

```
void FLidarPointCloudEdModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198450)

<a id="sym-198473"></a>

## FLidarPointCloudEdModeToolkit::GetToolPaletteDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 66 · prototype

```
FText FLidarPointCloudEdModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198451)

<a id="sym-198474"></a>

## FLidarPointCloudEdModeToolkit::HasIntegratedToolPalettes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 67 · function

```
bool FLidarPointCloudEdModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-198475"></a>

## FLidarPointCloudEdModeToolkit::GetActiveToolDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 68 · prototype

```
FText FLidarPointCloudEdModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198452)

<a id="sym-198476"></a>

## FLidarPointCloudEdModeToolkit::GetActiveToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 69 · prototype

```
FText FLidarPointCloudEdModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198453)

<a id="sym-198477"></a>

## FLidarPointCloudEdModeToolkit::GetInlineContent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 70 · function

```
TSharedPtr<SWidget> FLidarPointCloudEdModeToolkit::GetInlineContent() const
```

AST · строки 70–70

```
70 Возвращает EditorWidget
```

<a id="sym-198478"></a>

## FLidarPointCloudEdModeToolkit::SetActiveToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 72 · prototype

```
void FLidarPointCloudEdModeToolkit::SetActiveToolMessage(const FText & Message)
```

[Разбор связанной реализации](symbols-0199.md#sym-198454)

<a id="sym-198479"></a>

## FLidarPointCloudEdModeToolkit::SetActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 73 · prototype

```
void FLidarPointCloudEdModeToolkit::SetActorSelection(bool bNewActorSelection)
```

[Разбор связанной реализации](symbols-0199.md#sym-198455)

<a id="sym-198480"></a>

## FLidarPointCloudEdModeToolkit::SetBrushTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEdModeToolkit.h, строка 74 · prototype

```
void FLidarPointCloudEdModeToolkit::SetBrushTool(ULidarEditorToolPaintSelection * NewBrushTool)
```

[Разбор связанной реализации](symbols-0199.md#sym-198456)

<a id="sym-198481"></a>

## FLidarPointCloudEditor::FLidarPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 35 · function

```
FLidarPointCloudEditor::FLidarPointCloudEditor()
```

AST · строки 35–39

```
36 Инициализирует — : PointCloudBeingEdited(nullptr) , bEditMode(false)
38 Пустое тело функции.
```

<a id="sym-198482"></a>

## FLidarPointCloudEditor::~FLidarPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 41 · function

```
FLidarPointCloudEditor::~FLidarPointCloudEditor()
```

AST · строки 41–49

```
44 Если (PointCloudBeingEdited)
46   Вызывает PointCloudBeingEdited->OnPointCloudRebuilt().RemoveAll(this)
47   Вызывает PointCloudBeingEdited->OnPreSaveCleanup().RemoveAll(this)
```

<a id="sym-198483"></a>

## FLidarPointCloudEditor::RegisterTabSpawners

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 51 · function

```
void FLidarPointCloudEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 51–73

```
53 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_LidarPointCloudEditor", "LiDAR Point Cloud Editor"))
55 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
57 Вызывает InTabManager->RegisterTabSpawner(ViewportTabId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ViewportTab_Title", "Viewport")) [ Viewport.ToSharedRef() ]; Viewport->SetParentTab(SpawnedTab); return SpawnedTab; })) .SetDisplayName(LOCTEXT("ViewportTabLabel", "Viewport")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-198484"></a>

## FLidarPointCloudEditor::RegisterTabSpawners::__anona4aeb3540102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 58 · function

```
FLidarPointCloudEditor::RegisterTabSpawners::__anona4aeb3540102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 58–69

```
57 Захват лямбды — [this]
59 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ViewportTab_Title", "Viewport")) [ Viewport.ToSharedRef() ];
66 Вызывает Viewport->SetParentTab(SpawnedTab)
68 Возвращает SpawnedTab
```

<a id="sym-198485"></a>

## FLidarPointCloudEditor::UnregisterTabSpawners

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 75 · function

```
void FLidarPointCloudEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 75–80

```
77 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
79 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabId)
```

<a id="sym-198486"></a>

## FLidarPointCloudEditor::GetToolkitFName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 82 · function

```
FName FLidarPointCloudEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "LidarPointCloudEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает FName("LidarPointCloudEditor")
```

<a id="sym-198487"></a>

## FLidarPointCloudEditor::GetBaseToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 83 · function

```
FText FLidarPointCloudEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "LidarPointCloudEditorAppLabel", "LiDAR Point Cloud Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает LOCTEXT("LidarPointCloudEditorAppLabel", "LiDAR Point Cloud Editor")
```

<a id="sym-198488"></a>

## FLidarPointCloudEditor::GetToolkitToolTipText

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 84 · function

```
FText FLidarPointCloudEditor::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolTipTextForObject с аргументами PointCloudBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(PointCloudBeingEdited)
```

<a id="sym-198489"></a>

## FLidarPointCloudEditor::GetWorldCentricTabColorScale

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 85 · function

```
FLinearColor FLidarPointCloudEditor::GetWorldCentricTabColorScale() const
```

AST · строки 85–85

```
85 Возвращает FLinearColor::White
```

<a id="sym-198490"></a>

## FLidarPointCloudEditor::GetWorldCentricTabPrefix

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 86 · function

```
FString FLidarPointCloudEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "LidarPointCloudEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает TEXT("LidarPointCloudEditor")
```

<a id="sym-198491"></a>

## FLidarPointCloudEditor::GetToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 88 · function

```
FText FLidarPointCloudEditor::GetToolkitName() const
```

AST · строки 88–96

```
90 Объявляет — const bool bDirtyState = PointCloudBeingEdited->GetOutermost()->IsDirty();
92 Объявляет — FFormatNamedArguments Args;
93 Вызывает Args.Add(TEXT("PointCloudName"), FText::FromString(PointCloudBeingEdited->GetName()))
94 Вызывает Args.Add(TEXT("DirtyState"), bDirtyState ? FText::FromString(TEXT("*")) : FText::GetEmpty())
95 Возвращает FText::Format(LOCTEXT("LidarPointCloudEditorToolkitName", "{PointCloudName}{DirtyState}"), Args)
```

<a id="sym-198492"></a>

## FLidarPointCloudEditor::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 98 · function

```
void FLidarPointCloudEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 98–104

```
100 Если (IsValid(PointCloudBeingEdited))
102   Вызывает Collector.AddReferencedObject(PointCloudBeingEdited)
```

<a id="sym-198493"></a>

## FLidarPointCloudEditor::InitPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 106 · function

```
void FLidarPointCloudEditor::InitPointCloudEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class ULidarPointCloud * InitPointCloud)
```

AST · строки 106–140

```
108 Записывает в PointCloudBeingEdited значение InitPointCloud
110 Объявляет — TSharedPtr<FLidarPointCloudEditor> PointCloudEditor = SharedThis(this);
112 Записывает в Viewport значение SNew(SLidarPointCloudEditorViewport).PointCloudEditor(SharedThis(this)).ObjectToEdit(PointCloudBeingEdited)
115 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_LidarPointCloudEditor_Layout_v4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(ViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) );
135 Вызывает InitAssetEditor(Mode, InitToolkitHost, PointCloudEditorAppName, StandaloneDefaultLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InitPointCloud)
137 Вызывает ExtendToolBar()
139 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-198494"></a>

## FLidarPointCloudEditor::ExtendToolBar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 142 · function

```
void FLidarPointCloudEditor::ExtendToolBar()
```

AST · строки 142–163

```
144 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FLidarPointCloudEditor* ThisEditor) { const FLidarPointCloudEditorCommands* Commands = &FLidarPointCloudEditorCommands::Get(); ToolbarBuilder.BeginSection("Camera"); { ToolbarBuilder.AddToolBarButton(Commands->ResetCamera, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.ResetCamera")); } ToolbarBuilder.EndSection(); } }
158 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
159 Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, Viewport->GetCommandList(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this))
160 Вызывает AddToolbarExtender(ToolbarExtender)
162 Вызывает AddToolbarExtender(ILidarPointCloudEditorModule::Get().GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-198495"></a>

## FLidarPointCloudEditor::ExtendToolBar::Local::FillToolbar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.cpp, строка 146 · function

```
void FLidarPointCloudEditor::ExtendToolBar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FLidarPointCloudEditor * ThisEditor)
```

AST · строки 146–155

```
148 Объявляет — const FLidarPointCloudEditorCommands* Commands = &FLidarPointCloudEditorCommands::Get();
150 Вызывает ToolbarBuilder.BeginSection("Camera")
152 Вызывает ToolbarBuilder.AddToolBarButton(Commands->ResetCamera, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.ResetCamera"))
154 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-198496"></a>

## FLidarPointCloudEditor::FLidarPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 32 · prototype

```
FLidarPointCloudEditor::FLidarPointCloudEditor()
```

[Разбор связанной реализации](symbols-0199.md#sym-198481)

<a id="sym-198497"></a>

## FLidarPointCloudEditor::~FLidarPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 33 · prototype

```
FLidarPointCloudEditor::~FLidarPointCloudEditor()
```

[Разбор связанной реализации](symbols-0199.md#sym-198482)

<a id="sym-198498"></a>

## FLidarPointCloudEditor::RegisterTabSpawners

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 36 · prototype

```
void FLidarPointCloudEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0199.md#sym-198483)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-198499"></a>

## FLidarPointCloudEditor::UnregisterTabSpawners

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 37 · prototype

```
void FLidarPointCloudEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0199.md#sym-198485)

<a id="sym-198500"></a>

## FLidarPointCloudEditor::GetToolkitFName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 41 · prototype

```
FName FLidarPointCloudEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198486)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-198501"></a>

## FLidarPointCloudEditor::GetBaseToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 42 · prototype

```
FText FLidarPointCloudEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198487)

<a id="sym-198502"></a>

## FLidarPointCloudEditor::GetToolkitName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 43 · prototype

```
FText FLidarPointCloudEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198491)

<a id="sym-198503"></a>

## FLidarPointCloudEditor::GetToolkitToolTipText

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 44 · prototype

```
FText FLidarPointCloudEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198488)

<a id="sym-198504"></a>

## FLidarPointCloudEditor::GetWorldCentricTabColorScale

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 45 · prototype

```
FLinearColor FLidarPointCloudEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198489)

<a id="sym-198505"></a>

## FLidarPointCloudEditor::GetWorldCentricTabPrefix

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 46 · prototype

```
FString FLidarPointCloudEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198490)

<a id="sym-198506"></a>

## FLidarPointCloudEditor::OnToolkitHostingStarted

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 48 · function

```
void FLidarPointCloudEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-198507"></a>

## FLidarPointCloudEditor::OnToolkitHostingFinished

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 49 · function

```
void FLidarPointCloudEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-198508"></a>

## FLidarPointCloudEditor::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 53 · prototype

```
void FLidarPointCloudEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0199.md#sym-198492)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-198509"></a>

## FLidarPointCloudEditor::GetReferencerName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 54 · function

```
FString FLidarPointCloudEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLidarPointCloudEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("FLidarPointCloudEditor")
```

<a id="sym-198510"></a>

## FLidarPointCloudEditor::InitPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 60 · prototype

```
void FLidarPointCloudEditor::InitPointCloudEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class ULidarPointCloud * InitPointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198493)

<a id="sym-198511"></a>

## FLidarPointCloudEditor::GetPointCloudBeingEdited

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 62 · function

```
ULidarPointCloud * FLidarPointCloudEditor::GetPointCloudBeingEdited() const
```

AST · строки 62–62

```
62 Возвращает PointCloudBeingEdited
```

<a id="sym-198512"></a>

## FLidarPointCloudEditor::GetViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 64 · function

```
TSharedPtr<SLidarPointCloudEditorViewport> FLidarPointCloudEditor::GetViewport()
```

AST · строки 64–64

```
64 Возвращает Viewport
```

<a id="sym-198513"></a>

## FLidarPointCloudEditor::ExtendToolBar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditor.h, строка 68 · prototype

```
void FLidarPointCloudEditor::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0199.md#sym-198494)

Комментарий исходника

```
Builds the Point Cloud Editor toolbar.
```

<a id="sym-198514"></a>

## FLidarPointCloudEditorCommands::RegisterCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorCommands.cpp, строка 12 · function

```
void FLidarPointCloudEditorCommands::RegisterCommands()
```

AST · строки 12–35

```
14 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(SetShowBounds, "Bounds", "Toggles display of the bounds of the point cloud.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SetShowCollision, "Collision", "Toggles display of the collision of the point cloud.", EUserInterfaceActionType::ToggleButton, FInputChord())
17 Вызывает UI_COMMAND(SetShowNodes, "Nodes", "Toggles display of the nodes of the point cloud.", EUserInterfaceActionType::ToggleButton, FInputChord())
18 Вызывает UI_COMMAND(ResetCamera, "Reset Camera", "Resets the camera to focus on the point cloud.", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(Center, "Center", "Enable, to center the point cloud asset\nDisable, to use original coordinates.", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Объявляет — TArray<TSharedPtr<FUICommandInfo, ESPMode::ThreadSafe>>& EditCommands = ToolkitCommands.FindOrAdd(LidarEditorPalletes::Manage);
23 Вызывает UI_COMMAND(ToolkitSelect, "Object", "Select point cloud assets", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает EditCommands.Add(ToolkitSelect)
25 Вызывает UI_COMMAND(ToolkitBoxSelection, "Marquee", "Uses box to select points.", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает EditCommands.Add(ToolkitBoxSelection)
27 Вызывает UI_COMMAND(ToolkitPolygonalSelection, "Polygon", "Uses custom polygon to select points.", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает EditCommands.Add(ToolkitPolygonalSelection)
29 Вызывает UI_COMMAND(ToolkitLassoSelection, "Lasso", "Uses custom drawn shape to select points.", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает EditCommands.Add(ToolkitLassoSelection)
31 Вызывает UI_COMMAND(ToolkitPaintSelection, "Paint", "Uses adjustable paint brush to select points.", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает EditCommands.Add(ToolkitPaintSelection)
34 Вызывает UI_COMMAND(ToolktitCancelSelection, "Cancel Selection", "Cancel the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
```

<a id="sym-198515"></a>

## FLidarPointCloudEditorCommands::FLidarPointCloudEditorCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorCommands.h, строка 13 · function

```
FLidarPointCloudEditorCommands::FLidarPointCloudEditorCommands()
```

AST · строки 13–21

```
14 Инициализирует — : TCommands<FLidarPointCloudEditorCommands>( TEXT("LidarPointCloudEditor"), // Context name for fast lookup NSLOCTEXT("Contexts", "LidarPointCloudEditor", "LiDAR Point Cloud Editor"), // Localized context name for displaying NAME_None, // Parent FLidarPointCloudStyle::GetStyleSetName() // Icon Style Set )
20 Пустое тело функции.
```

<a id="sym-198516"></a>

## FLidarPointCloudEditorCommands::RegisterCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorCommands.h, строка 24 · prototype

```
void FLidarPointCloudEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0199.md#sym-198514)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-198517"></a>

## FLidarPointCloudEditorCommands::GetToolkitCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorCommands.h, строка 27 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FLidarPointCloudEditorCommands::GetToolkitCommands()
```

AST · строки 27–30

```
29 Возвращает Get().ToolkitCommands
```

<a id="sym-198518"></a>

## __anonbe8c0c940111::GetSaveAsLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 28 · function

```
FString __anonbe8c0c940111::GetSaveAsLocation()
```

AST · строки 28–39

```
31 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
32 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SelectDestination", "Select Destination")
33 Записывает в SaveAssetDialogConfig.DefaultPath значение "/Game"
34 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(ULidarPointCloud::StaticClass()->GetClassPathName())
35 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
37 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
38 Возвращает ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig)
```

<a id="sym-198519"></a>

## __anonbe8c0c940111::CreateNewAsset_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 41 · function

```
ULidarPointCloud * __anonbe8c0c940111::CreateNewAsset_Internal()
```

AST · строки 41–65

```
43 Объявляет — ULidarPointCloud* NewPointCloud = nullptr;
45 Объявляет — const FString SaveObjectPath = GetSaveAsLocation();
46 Если (!SaveObjectPath.IsEmpty())
49   Записывает в NewPointCloud значение FindObject<ULidarPointCloud>(nullptr, *SaveObjectPath)
52   Если (!NewPointCloud)
54     Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
55     Объявляет — const FString ObjectName = FPackageName::ObjectPathToObjectName(SaveObjectPath);
57     Записывает в NewPointCloud значение NewObject<ULidarPointCloud>(CreatePackage(*PackageName), ULidarPointCloud::StaticClass(), FName(*ObjectName), EObjectFlags::RF_Public | EObjectFlags::RF_Standalone)
59     Вызывает FAssetRegistryModule::AssetCreated(NewPointCloud)
60     Вызывает NewPointCloud->MarkPackageDirty()
64 Возвращает NewPointCloud
```

<a id="sym-198520"></a>

## __anonbe8c0c940111::ProcessSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 67 · function

```
void __anonbe8c0c940111::ProcessSelection(TFunction<void (ALidarPointCloudActor *)> Function)
```

AST · строки 67–81

```
69 Если (!Function)
71   Завершает вызов без значения
74 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
76   Если (ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It))
78     Вызывает Function(LidarActor)
```

<a id="sym-198521"></a>

## __anonbe8c0c940111::ProcessAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 83 · function

```
void __anonbe8c0c940111::ProcessAll(TFunction<void (ALidarPointCloudActor *)> Function)
```

AST · строки 83–98

```
85 Если (!Function)
87   Завершает вызов без значения
90 Цикл — for (TObjectIterator<ALidarPointCloudActor> It; It; ++It)
92   Объявляет — ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It);
93   Если (IsValid(LidarActor))
95     Вызывает Function(LidarActor)
```

<a id="sym-198522"></a>

## __anonbe8c0c940111::GetSelectedActors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 100 · function

```
TArray<ALidarPointCloudActor * > __anonbe8c0c940111::GetSelectedActors()
```

AST · строки 100–113

```
102 Объявляет — TArray<ALidarPointCloudActor*> Actors;
104 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
106   Если (ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It))
108     Вызывает Actors.Add(LidarActor)
112 Возвращает Actors
```

<a id="sym-198523"></a>

## __anonbe8c0c940111::GetNumLidarActors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 115 · function

```
int32 __anonbe8c0c940111::GetNumLidarActors()
```

AST · строки 115–129

```
117 Объявляет — int32 NumActors = 0;
119 Цикл — for (TObjectIterator<ALidarPointCloudActor> It; It; ++It)
121   Объявляет — const ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It);
122   Если (IsValid(LidarActor))
124     Операция — ++NumActors
128 Возвращает NumActors
```

<a id="sym-198524"></a>

## __anonbe8c0c940111::GetFirstWorld

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 131 · function

```
UWorld * __anonbe8c0c940111::GetFirstWorld()
```

AST · строки 131–142

```
133 Цикл — for (TObjectIterator<ALidarPointCloudActor> It; It; ++It)
135   Объявляет — ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It);
136   Если (IsValid(LidarActor))
138     Возвращает LidarActor->GetWorld()
141 Возвращает nullptr
```

<a id="sym-198525"></a>

## __anonbe8c0c940111::GetSelectedClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 144 · function

```
TArray<ULidarPointCloud * > __anonbe8c0c940111::GetSelectedClouds()
```

AST · строки 144–160

```
146 Объявляет — TArray<ULidarPointCloud*> PointClouds;
148 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
150   Если (ALidarPointCloudActor* LidarActor = Cast<ALidarPointCloudActor>(*It))
152     Если (ULidarPointCloud* PointCloud = LidarActor->GetPointCloud())
154       Вызывает PointClouds.Add(PointCloud)
159 Возвращает PointClouds
```

<a id="sym-198526"></a>

## __anonbe8c0c940111::SpawnActor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 163 · function

```
T * __anonbe8c0c940111::SpawnActor(const FString & Name)
```

AST · строки 163–174

```
165 Объявляет — T* NewActor = nullptr;
166 Если (UWorld* World = GetFirstWorld())
168   Объявляет — FActorSpawnParameters ActorSpawnParameters;
169   Записывает в ActorSpawnParameters.Name значение FName(*Name)
170   Записывает в NewActor значение Cast<T>(World->SpawnActor<T>(ActorSpawnParameters))
171   Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, NewActor->GetName())
173 Возвращает NewActor
```

<a id="sym-198527"></a>

## __anonbe8c0c940111::CreateStaticMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 176 · function

```
UStaticMesh * __anonbe8c0c940111::CreateStaticMesh()
```

AST · строки 176–206

```
178 Объявляет — UStaticMesh* StaticMesh = nullptr;
181 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
182 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SelectDestination", "Select Destination")
183 Записывает в SaveAssetDialogConfig.DefaultPath значение "/Game"
184 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UStaticMesh::StaticClass()->GetClassPathName())
185 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
187 Объявляет — const FString SaveObjectPath = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
188 Если (!SaveObjectPath.IsEmpty())
191   Записывает в StaticMesh значение FindObject<UStaticMesh>(nullptr, *SaveObjectPath)
194   Если (!StaticMesh)
196     Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
197     Объявляет — const FString ObjectName = FPackageName::ObjectPathToObjectName(SaveObjectPath);
199     Записывает в StaticMesh значение NewObject<UStaticMesh>(CreatePackage(*PackageName), UStaticMesh::StaticClass(), FName(*ObjectName), EObjectFlags::RF_Public | EObjectFlags::RF_Standalone)
201     Вызывает FAssetRegistryModule::AssetCreated(StaticMesh)
205 Возвращает StaticMesh
```

<a id="sym-198528"></a>

## __anonbe8c0c940111::MeshBuffersToMeshDescription

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 208 · function

```
void __anonbe8c0c940111::MeshBuffersToMeshDescription(LidarPointCloudMeshing::FMeshBuffers & MeshBuffers,FMeshDescription & OutMeshDescription)
```

AST · строки 208–255

```
210 Объявляет — FScopeBenchmarkTimer Timer("MeshBuffersToMeshDescription");
212 Объявляет — FStaticMeshAttributes Attributes(OutMeshDescription);
213 Вызывает Attributes.Register()
214 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
215 Объявляет — TVertexInstanceAttributesRef<FVector3f> InstanceNormals = Attributes.GetVertexInstanceNormals();
216 Объявляет — TVertexInstanceAttributesRef<FVector4f> InstanceColors = Attributes.GetVertexInstanceColors();
218 Вызывает OutMeshDescription.SuspendVertexInstanceIndexing()
219 Вызывает OutMeshDescription.SuspendEdgeIndexing()
220 Вызывает OutMeshDescription.SuspendPolygonIndexing()
221 Вызывает OutMeshDescription.SuspendPolygonGroupIndexing()
222 Вызывает OutMeshDescription.SuspendUVIndexing()
223 Вызывает OutMeshDescription.ReserveNewVertices(MeshBuffers.Vertices.Num())
224 Вызывает OutMeshDescription.ReserveNewVertexInstances(MeshBuffers.Indices.Num())
226 Объявляет — const FPolygonGroupID AllGroupID = OutMeshDescription.CreatePolygonGroup();
227 Вызывает Attributes.GetPolygonGroupMaterialSlotNames().Set(AllGroupID, NAME_None)
229 Перебор — for(LidarPointCloudMeshing::FVertexData& Vertex : MeshBuffers.Vertices)
231   Вызывает VertexPositions.Set(OutMeshDescription.CreateVertex(), Vertex.Position)
234 Объявляет — TArray<FVertexInstanceID> CornerInstanceIDs;
235 Вызывает CornerInstanceIDs.SetNumZeroed(3)
236 Цикл — for (uint32* Index = MeshBuffers.Indices.GetData(), *DataEnd = Index + MeshBuffers.Indices.Num(); Index != DataEnd;)
238   Цикл — for(int32 i = 0; i < 3; ++i, ++Index)
240     Объявляет — FVertexInstanceID& VertexInstanceID = CornerInstanceIDs[i];
241     Записывает в VertexInstanceID значение OutMeshDescription.CreateVertexInstance(*Index)
242     Объявляет — LidarPointCloudMeshing::FVertexData& VertexData = MeshBuffers.Vertices[*Index];
243     Вызывает InstanceNormals.Set(VertexInstanceID, VertexData.Normal)
244     Вызывает InstanceColors.Set(VertexInstanceID, FLinearColor(VertexData.Color))
247   Вызывает OutMeshDescription.CreateTriangle(AllGroupID, CornerInstanceIDs)
250 Вызывает OutMeshDescription.ResumeVertexInstanceIndexing()
251 Вызывает OutMeshDescription.ResumeEdgeIndexing()
252 Вызывает OutMeshDescription.ResumePolygonIndexing()
253 Вызывает OutMeshDescription.ResumePolygonGroupIndexing()
254 Вызывает OutMeshDescription.ResumeUVIndexing()
```

<a id="sym-198529"></a>

## __anonbe8c0c940111::AssignMeshDescriptionToMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 257 · function

```
void __anonbe8c0c940111::AssignMeshDescriptionToMesh(FMeshDescription & MeshDescription,UStaticMesh * StaticMesh)
```

AST · строки 257–280

```
259 Объявляет — FScopeBenchmarkTimer Timer("AssignMeshDescriptionToMesh");
261 Если (StaticMesh)
263   Вызывает StaticMesh->SetNumSourceModels(1)
264   Объявляет — FStaticMeshSourceModel& SourceModelLOD0 = StaticMesh->GetSourceModel(0);
265   Записывает в SourceModelLOD0.BuildSettings.bRecomputeNormals значение false
266   Записывает в SourceModelLOD0.BuildSettings.bRecomputeTangents значение false
267   Записывает в SourceModelLOD0.BuildSettings.bBuildReversedIndexBuffer значение false
268   Записывает в SourceModelLOD0.BuildSettings.bGenerateLightmapUVs значение false
270   Объявляет — TArray<FStaticMaterial> StaticMaterials;
271   Объявляет — static UMaterialInterface* Material = Cast<UMaterialInterface>(FSoftObjectPath(TEXT("/LidarPointCloud/Materials/M_MeshedCloud.M_MeshedCloud")).TryLoad());
272   Вызывает StaticMaterials.Emplace(Material)
273   Вызывает StaticMesh->SetStaticMaterials(StaticMaterials)
274   Вызывает StaticMesh->BuildFromMeshDescriptions({ &MeshDescription })
276   Вызывает StaticMesh->SetLightingGuid(FGuid::NewGuid())
277   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
278   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-198530"></a>

## __anonbe8c0c940111::AssignMeshBuffersToMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 282 · function

```
void __anonbe8c0c940111::AssignMeshBuffersToMesh(LidarPointCloudMeshing::FMeshBuffers * MeshBuffers,UStaticMesh * StaticMesh)
```

AST · строки 282–377

```
284 Объявляет — FScopeBenchmarkTimer Timer("AssignMeshBuffersToMesh");
286 Если (StaticMesh && MeshBuffers)
288   Объявляет — constexpr bool bCPUAccess = true;
290   Объявляет — bool bNewMesh = true;
291   Если (StaticMesh->GetRenderData())
293     Записывает в bNewMesh значение false
294     Вызывает StaticMesh->ReleaseResources()
295     Вызывает StaticMesh->ReleaseResourcesFence.Wait()
298   Вызывает StaticMesh->SetRenderData(MakeUnique<FStaticMeshRenderData>())
299   Объявляет — FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
300   Вызывает RenderData->AllocateLODResources(1)
301   Объявляет — FStaticMeshLODResources& LODResources = RenderData->LODResources[0];
303   Объявляет — TArray<FStaticMeshBuildVertex> StaticMeshBuildVertices;
304   Вызывает StaticMeshBuildVertices.SetNum(MeshBuffers->Vertices.Num())
305   Объявляет — FStaticMeshBuildVertex* StaticMeshBuildVertexPtr = StaticMeshBuildVertices.GetData();
307   Перебор — for(const LidarPointCloudMeshing::FVertexData& Vertex : MeshBuffers->Vertices)
309     Записывает в StaticMeshBuildVertexPtr->Position значение Vertex.Position
310     Записывает в StaticMeshBuildVertexPtr->Color значение Vertex.Color
311     Записывает в StaticMeshBuildVertexPtr->TangentZ значение Vertex.Normal
312     Операция — StaticMeshBuildVertexPtr++
315   Записывает в LODResources.bBuffersInlined значение true
316   Вызывает LODResources.IndexBuffer.TrySetAllowCPUAccess(bCPUAccess)
317   Вызывает LODResources.VertexBuffers.PositionVertexBuffer.Init(StaticMeshBuildVertices)
318   Вызывает LODResources.VertexBuffers.StaticMeshVertexBuffer.Init(StaticMeshBuildVertices, 1, bCPUAccess)
319   Записывает в LODResources.bHasColorVertexData значение true
320   Вызывает LODResources.VertexBuffers.ColorVertexBuffer.Init(StaticMeshBuildVertices)
321   Записывает в LODResources.bHasReversedIndices значение false
322   Записывает в LODResources.bHasReversedDepthOnlyIndices значение false
324   Объявляет — FStaticMeshSection& Section = LODResources.Sections.AddDefaulted_GetRef();
325   Записывает в Section.FirstIndex значение 0
326   Записывает в Section.NumTriangles значение MeshBuffers->Indices.Num() / 3
327   Записывает в Section.MinVertexIndex значение 0
328   Записывает в Section.MaxVertexIndex значение MeshBuffers->Vertices.Num() - 1
329   Записывает в Section.MaterialIndex значение 0
330   Записывает в Section.bEnableCollision значение true
331   Записывает в Section.bCastShadow значение true
332   Вызывает LODResources.IndexBuffer.SetIndices(MeshBuffers->Indices, EIndexBufferStride::Force32Bit)
334   Записывает в LODResources.bHasDepthOnlyIndices значение true
335   Вызывает LODResources.DepthOnlyIndexBuffer.SetIndices(MeshBuffers->Indices, EIndexBufferStride::Force32Bit)
336   Записывает в LODResources.DepthOnlyNumTriangles значение MeshBuffers->Indices.Num() / 3
338   Вызывает StaticMesh->InitResources()
341   Записывает в RenderData->Bounds значение MeshBuffers->Bounds
342   Вызывает StaticMesh->CalculateExtendedBounds()
344   Записывает в RenderData->ScreenSize[0].Default значение 1.0f
347   Вызывает StaticMesh->CreateBodySetup()
348   Вызывает check(StaticMesh->GetBodySetup())
349   Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
351   Если (!bNewMesh)
353     Цикл — for (FThreadSafeObjectIterator Iter(UStaticMeshComponent::StaticClass()); Iter; ++Iter)
355       Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(*Iter);
356       Если (StaticMeshComponent->GetStaticMesh() == StaticMesh)
359         Если (StaticMeshComponent->IsPhysicsStateCreated())
361           Вызывает StaticMeshComponent->RecreatePhysicsState()
367   Объявляет — TArray<FStaticMaterial> StaticMaterials;
368   Объявляет — static UMaterialInterface* Material = Cast<UMaterialInterface>(FSoftObjectPath(TEXT("/LidarPointCloud/Materials/M_MeshedCloud.M_MeshedCloud")).TryLoad());
369   Вызывает StaticMaterials.Emplace(Material)
370   Вызывает StaticMesh->SetStaticMaterials(StaticMaterials)
372   Вызывает StaticMesh->SetLightingGuid(FGuid::NewGuid())
373   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
374   Вызывает StaticMesh->PostEditChange()
375   Вызывает StaticMesh->MarkPackageDirty()
```

<a id="sym-198531"></a>

## __anonbe8c0c940111::GetEditorView

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 379 · function

```
TSharedPtr<FSceneView> __anonbe8c0c940111::GetEditorView(FEditorViewportClient * ViewportClient)
```

AST · строки 379–387

```
381 Объявляет — FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags).SetRealtimeUpdate(ViewportClient->IsRealtime()));
386 Возвращает MakeShareable<FSceneView>(ViewportClient->CalcSceneView(&ViewFamily))
```

<a id="sym-198532"></a>

## __anonbe8c0c940111::BuildConvexVolumeForPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 389 · function

```
FConvexVolume __anonbe8c0c940111::BuildConvexVolumeForPoints(const TArray<FVector2D> & Points,FEditorViewportClient * ViewportClient)
```

AST · строки 389–455

```
391 Если (!ViewportClient)
393   Записывает в ViewportClient значение GCurrentLevelEditingViewportClient
396 Объявляет — FConvexVolume ConvexVolume;
398 Объявляет — const TSharedPtr<const FSceneView> View = GetEditorView(ViewportClient);
399 Объявляет — const FMatrix InvViewProjectionMatrix = View->ViewMatrices.GetClipToWorld();
401 Объявляет — TArray<FVector> Origins;
401 Вызывает Origins.AddUninitialized(Points.Num() + 2)
402 Объявляет — TArray<FVector> Normals;
402 Вызывает Normals.AddUninitialized(Points.Num() + 2)
403 Объявляет — TArray<FVector> Directions;
403 Вызывает Directions.AddUninitialized(Points.Num())
404 Объявляет — FVector MeanCenter = FVector::ZeroVector;
406 Цикл — for (int32 i = 0; i < Points.Num(); ++i)
408   Вызывает FSceneView::DeprojectScreenToWorld(Points[i], FIntRect(FIntPoint(0, 0), ViewportClient->Viewport->GetSizeXY()), InvViewProjectionMatrix, Origins[i], Directions[i])
409   Обновляет MeanCenter операцией += с Origins[i]
412 Обновляет MeanCenter операцией /= с Points.Num()
414 Объявляет — const FVector& ViewDirection = View->GetViewDirection();
417 Записывает в Normals.Last(1) значение ViewDirection
418 Записывает в Normals.Last() значение -ViewDirection
419 Записывает в Origins.Last(1) значение Origins[0] + ViewDirection * 99999999.0f
422 Цикл — for (int32 i = 0; i < Points.Num(); ++i)
424   Записывает в Normals[i] значение ((Origins[(i + 1) % Points.Num()] - Origins[i]).GetSafeNormal() ^ Directions[i]).GetSafeNormal()
428 Если (FVector::DotProduct(Normals[0], (MeanCenter - Origins[0])) > 0)
430   Цикл — for (int32 i = 0; i < Points.Num(); ++i)
432     Записывает в Normals[i] значение -Normals[i]
437 Если (View->IsPerspectiveProjection())
439   Записывает в Origins.Last() значение Origins[0]
442 Иначе
444   Записывает в Origins.Last() значение -Origins.Last(1)
447 Цикл — for (int32 i = 0; i < Origins.Num(); ++i)
449   Вызывает ConvexVolume.Planes.Emplace(Origins[i], Normals[i])
452 Вызывает ConvexVolume.Init()
454 Возвращает ConvexVolume
```

<a id="sym-198533"></a>

## __anonbe8c0c940111::Extract_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 457 · function

```
ULidarPointCloud * __anonbe8c0c940111::Extract_Internal()
```

AST · строки 457–478

```
459 Объявляет — ULidarPointCloud* NewPointCloud = CreateNewAsset_Internal();
460 Если (NewPointCloud)
462   Объявляет — int64 NumPoints = 0;
463   Вызывает ProcessAll([&NumPoints](ALidarPointCloudActor* Actor) { NumPoints += Actor->GetPointCloudComponent()->NumSelectedPoints(); })
468   Объявляет — TArray64<FLidarPointCloudPoint> SelectedPoints;
469   Вызывает SelectedPoints.Reserve(NumPoints)
470   Вызывает ProcessAll([&SelectedPoints](ALidarPointCloudActor* Actor) { Actor->GetPointCloudComponent()->GetSelectedPointsAsCopies(SelectedPoints, true); })
475   Вызывает NewPointCloud->SetData(SelectedPoints)
477 Возвращает NewPointCloud
```

<a id="sym-198534"></a>

## __anonbe8c0c940111::Extract_Internal::__anonbe8c0c940202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 464 · function

```
__anonbe8c0c940111::Extract_Internal::__anonbe8c0c940202(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [&NumPoints]
465 Обновляет NumPoints операцией += с Actor->GetPointCloudComponent()->NumSelectedPoints()
```

<a id="sym-198535"></a>

## __anonbe8c0c940111::Extract_Internal::__anonbe8c0c940302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 471 · function

```
__anonbe8c0c940111::Extract_Internal::__anonbe8c0c940302(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&SelectedPoints]
472 Вызывает Actor->GetPointCloudComponent()->GetSelectedPointsAsCopies(SelectedPoints, true)
```

<a id="sym-198536"></a>

## __anonbe8c0c940111::IsPolygonConvex

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 481 · function

```
bool __anonbe8c0c940111::IsPolygonConvex(const TArray<FVector2D> & Points)
```

AST · строки 481–506

```
483 Объявляет — const int PointCount = Points.Num();
484 Объявляет — float Sign = 0;
485 Цикл — for (int32 PointIndex = 0; PointIndex < PointCount; ++PointIndex)
487   Объявляет — const FVector2D& A = Points[PointIndex];
488   Объявляет — const FVector2D& B = Points[(PointIndex + 1) % PointCount];
489   Объявляет — const FVector2D& C = Points[(PointIndex + 2) % PointCount];
490   Объявляет — float Det = (B.X - A.X) * (C.Y - B.Y) - (B.Y - A.Y) * (C.X - B.X);
491   Объявляет — float DetSign = FMath::Sign(Det);
492   Если (DetSign != 0)
494     Если (Sign == 0)
496       Записывает в Sign значение DetSign
498     Иначе
498       Если (Sign != DetSign)
500         Возвращает false
505 Возвращает true
```

<a id="sym-198537"></a>

## FLidarPointCloudEditorHelper::CreateNewAsset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 509 · function

```
ULidarPointCloud * FLidarPointCloudEditorHelper::CreateNewAsset()
```

Возвращает результат CreateNewAsset_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает CreateNewAsset_Internal()
```

<a id="sym-198538"></a>

## FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 514 · function

```
void FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin()
```

AST · строки 514–517

```
516 Вызывает ULidarPointCloud::AlignClouds(GetSelectedClouds())
```

<a id="sym-198539"></a>

## FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 519 · function

```
void FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection()
```

AST · строки 519–528

```
521 Вызывает ProcessSelection([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->RestoreOriginalCoordinates(); } })
```

<a id="sym-198540"></a>

## FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection::__anonbe8c0c940402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 522 · function

```
FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection::__anonbe8c0c940402(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 522–527

```
521 Захват лямбды — []
523 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
525   Вызывает PointCloud->RestoreOriginalCoordinates()
```

<a id="sym-198541"></a>

## FLidarPointCloudEditorHelper::CenterSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 530 · function

```
void FLidarPointCloudEditorHelper::CenterSelection()
```

AST · строки 530–539

```
532 Вызывает ProcessSelection([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->CenterPoints(); } })
```

<a id="sym-198542"></a>

## FLidarPointCloudEditorHelper::CenterSelection::__anonbe8c0c940502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 533 · function

```
FLidarPointCloudEditorHelper::CenterSelection::__anonbe8c0c940502(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 533–538

```
532 Захват лямбды — []
534 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
536   Вызывает PointCloud->CenterPoints()
```

<a id="sym-198543"></a>

## FLidarPointCloudEditorHelper::BuildCollisionForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 541 · function

```
void FLidarPointCloudEditorHelper::BuildCollisionForSelection()
```

AST · строки 541–550

```
543 Вызывает ProcessSelection([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->BuildCollision(); } })
```

<a id="sym-198544"></a>

## FLidarPointCloudEditorHelper::BuildCollisionForSelection::__anonbe8c0c940602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 544 · function

```
FLidarPointCloudEditorHelper::BuildCollisionForSelection::__anonbe8c0c940602(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 544–549

```
543 Захват лямбды — []
545 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
547   Вызывает PointCloud->BuildCollision()
```

<a id="sym-198545"></a>

## FLidarPointCloudEditorHelper::SetCollisionErrorForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 552 · function

```
void FLidarPointCloudEditorHelper::SetCollisionErrorForSelection(float Error)
```

AST · строки 552–568

```
554 Вызывает ProcessSelection([Error](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { if(Error > 0) { PointCloud->MaxCollisionError = Error; } else { PointCloud->SetOptimalCollisionError(); } } })
```

<a id="sym-198546"></a>

## FLidarPointCloudEditorHelper::SetCollisionErrorForSelection::__anonbe8c0c940702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 555 · function

```
FLidarPointCloudEditorHelper::SetCollisionErrorForSelection::__anonbe8c0c940702(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 555–567

```
554 Захват лямбды — [Error]
556 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
558   Если (Error > 0)
560     Записывает в PointCloud->MaxCollisionError значение Error
562   Иначе
564     Вызывает PointCloud->SetOptimalCollisionError()
```

<a id="sym-198547"></a>

## FLidarPointCloudEditorHelper::RemoveCollisionForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 570 · function

```
void FLidarPointCloudEditorHelper::RemoveCollisionForSelection()
```

AST · строки 570–579

```
572 Вызывает ProcessSelection([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->RemoveCollision(); } })
```

<a id="sym-198548"></a>

## FLidarPointCloudEditorHelper::RemoveCollisionForSelection::__anonbe8c0c940802

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 573 · function

```
FLidarPointCloudEditorHelper::RemoveCollisionForSelection::__anonbe8c0c940802(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 573–578

```
572 Захват лямбды — []
574 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
576   Вызывает PointCloud->RemoveCollision()
```

<a id="sym-198549"></a>

## FLidarPointCloudEditorHelper::MeshSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 581 · function

```
void FLidarPointCloudEditorHelper::MeshSelected(bool bMeshByPoints,float CellSize,bool bMergeMeshes,bool bRetainTransform)
```

AST · строки 581–680

```
583 Объявляет — const int32 NumSteps = (bMeshByPoints ? GetNumLidarActors() : GEditor->GetSelectedActorCount()) + (bMergeMeshes ? 1 : 0);
585 Объявляет — FScopedSlowTask ProgressDialog(NumSteps, LOCTEXT("Meshing", "Meshing Point Clouds..."));
586 Вызывает ProgressDialog.MakeDialog()
588 Если (bMergeMeshes)
590   Если (UStaticMesh* StaticMesh = CreateStaticMesh())
592     Объявляет — FScopeBenchmarkTimer Timer("MakeMesh");
593     Объявляет — LidarPointCloudMeshing::FMeshBuffers MeshBuffers;
595     Объявляет — TFunction<void(ALidarPointCloudActor*)> MergeFunc = [CellSize, &ProgressDialog, MeshBuffersPtr = &MeshBuffers, bMeshByPoints](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { if(bMeshByPoints) { PointCloud->BuildStaticMeshBuffersForSelection(CellSize, MeshBuffersPtr, Actor->GetActorTransform()); } else { PointCloud->BuildStaticMeshBuffers(CellSize, MeshBuffersPtr, Actor->GetActorTransform()); } } ProgressDialog.EnterProgressFrame(1.0f); };
612     Если (bMeshByPoints)
614       Вызывает ProcessAll(MoveTemp(MergeFunc))
616     Иначе
618       Вызывает ProcessSelection(MoveTemp(MergeFunc))
621     Объявляет — FMeshDescription MeshDescription;
622     Вызывает MeshBuffersToMeshDescription(MeshBuffers, MeshDescription)
623     Вызывает AssignMeshDescriptionToMesh(MeshDescription, StaticMesh)
625     Вызывает ProgressDialog.EnterProgressFrame(1.0f)
627     Если (AStaticMeshActor* MeshActor = SpawnActor<AStaticMeshActor>(StaticMesh->GetName()))
629       Вызывает MeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
633 Иначе
635   Объявляет — TFunction<void(ALidarPointCloudActor*)> MergeFunc = [CellSize, &ProgressDialog, bRetainTransform, bMeshByPoints](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { if(UStaticMesh* StaticMesh = CreateStaticMesh()) { LidarPointCloudMeshing::FMeshBuffers MeshBuffers; if(bMeshByPoints) { PointCloud->BuildStaticMeshBuffersForSelection(CellSize, &MeshBuffers, bRetainTransform ? FTransform::Identity : Actor->GetActorTransform()); } else { PointCloud->BuildStaticMeshBuffers(CellSize, &MeshBuffers, bRetainTransform ? FTransform::Identity : Actor->GetActorTransform()); } FMeshDescription MeshDescription; MeshBuffersToMeshDescription(MeshBuffers, MeshDescription); AssignMeshDescriptionToMesh(MeshDescription, StaticMesh); if(AStaticMeshActor* MeshActor = SpawnActor<AStaticMeshActor>(StaticMesh->GetName())) { if(bRetainTransform) { MeshActor->SetActorTransform(Actor->GetActorTransform()); } MeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh); } } } ProgressDialog.EnterProgressFrame(1.0f); };
671   Если (bMeshByPoints)
673     Вызывает ProcessAll(MoveTemp(MergeFunc))
675   Иначе
677     Вызывает ProcessSelection(MoveTemp(MergeFunc))
```

<a id="sym-198550"></a>

## FLidarPointCloudEditorHelper::MeshSelected::__anonbe8c0c940902

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 596 · function

```
FLidarPointCloudEditorHelper::MeshSelected::__anonbe8c0c940902(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 596–610

```
595 Захват лямбды — [CellSize, &ProgressDialog, MeshBuffersPtr = &MeshBuffers, bMeshByPoints]
597 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
599   Если (bMeshByPoints)
601     Вызывает PointCloud->BuildStaticMeshBuffersForSelection(CellSize, MeshBuffersPtr, Actor->GetActorTransform())
603   Иначе
605     Вызывает PointCloud->BuildStaticMeshBuffers(CellSize, MeshBuffersPtr, Actor->GetActorTransform())
609 Вызывает ProgressDialog.EnterProgressFrame(1.0f)
```

<a id="sym-198551"></a>

## FLidarPointCloudEditorHelper::MeshSelected::__anonbe8c0c940a02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 636 · function

```
FLidarPointCloudEditorHelper::MeshSelected::__anonbe8c0c940a02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 636–669

```
635 Захват лямбды — [CellSize, &ProgressDialog, bRetainTransform, bMeshByPoints]
637 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
639   Если (UStaticMesh* StaticMesh = CreateStaticMesh())
641     Объявляет — LidarPointCloudMeshing::FMeshBuffers MeshBuffers;
643     Если (bMeshByPoints)
645       Вызывает PointCloud->BuildStaticMeshBuffersForSelection(CellSize, &MeshBuffers, bRetainTransform ? FTransform::Identity : Actor->GetActorTransform())
647     Иначе
649       Вызывает PointCloud->BuildStaticMeshBuffers(CellSize, &MeshBuffers, bRetainTransform ? FTransform::Identity : Actor->GetActorTransform())
652     Объявляет — FMeshDescription MeshDescription;
653     Вызывает MeshBuffersToMeshDescription(MeshBuffers, MeshDescription)
654     Вызывает AssignMeshDescriptionToMesh(MeshDescription, StaticMesh)
656     Если (AStaticMeshActor* MeshActor = SpawnActor<AStaticMeshActor>(StaticMesh->GetName()))
658       Если (bRetainTransform)
660         Вызывает MeshActor->SetActorTransform(Actor->GetActorTransform())
663       Вызывает MeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
668 Вызывает ProgressDialog.EnterProgressFrame(1.0f)
```

<a id="sym-198552"></a>

## FLidarPointCloudEditorHelper::CalculateNormalsForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 682 · function

```
void FLidarPointCloudEditorHelper::CalculateNormalsForSelection()
```

AST · строки 682–691

```
684 Вызывает ProcessSelection([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->CalculateNormalsForSelection(); } })
```

<a id="sym-198553"></a>

## FLidarPointCloudEditorHelper::CalculateNormalsForSelection::__anonbe8c0c940b02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 685 · function

```
FLidarPointCloudEditorHelper::CalculateNormalsForSelection::__anonbe8c0c940b02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 685–690

```
684 Захват лямбды — []
686 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
688   Вызывает PointCloud->CalculateNormalsForSelection()
```

<a id="sym-198554"></a>

## FLidarPointCloudEditorHelper::SetNormalsQuality

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 693 · function

```
void FLidarPointCloudEditorHelper::SetNormalsQuality(int32 Quality,float NoiseTolerance)
```

AST · строки 693–703

```
695 Вызывает ProcessAll([Quality, NoiseTolerance](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->NormalsQuality = Quality; PointCloud->NormalsNoiseTolerance = NoiseTolerance; } })
```

<a id="sym-198555"></a>

## FLidarPointCloudEditorHelper::SetNormalsQuality::__anonbe8c0c940c02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 696 · function

```
FLidarPointCloudEditorHelper::SetNormalsQuality::__anonbe8c0c940c02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 696–702

```
695 Захват лямбды — [Quality, NoiseTolerance]
697 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
699   Записывает в PointCloud->NormalsQuality значение Quality
700   Записывает в PointCloud->NormalsNoiseTolerance значение NoiseTolerance
```

<a id="sym-198556"></a>

## FLidarPointCloudEditorHelper::ResetVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 705 · function

```
void FLidarPointCloudEditorHelper::ResetVisibility()
```

AST · строки 705–714

```
707 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->UnhideAll(); } })
```

<a id="sym-198557"></a>

## FLidarPointCloudEditorHelper::ResetVisibility::__anonbe8c0c940d02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 708 · function

```
FLidarPointCloudEditorHelper::ResetVisibility::__anonbe8c0c940d02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 708–713

```
707 Захват лямбды — []
709 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
711   Вызывает PointCloud->UnhideAll()
```

<a id="sym-198558"></a>

## FLidarPointCloudEditorHelper::DeleteHidden

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 716 · function

```
void FLidarPointCloudEditorHelper::DeleteHidden()
```

AST · строки 716–725

```
718 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->RemoveHiddenPoints(); } })
```

<a id="sym-198559"></a>

## FLidarPointCloudEditorHelper::DeleteHidden::__anonbe8c0c940e02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 719 · function

```
FLidarPointCloudEditorHelper::DeleteHidden::__anonbe8c0c940e02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 719–724

```
718 Захват лямбды — []
720 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
722   Вызывает PointCloud->RemoveHiddenPoints()
```

<a id="sym-198560"></a>

## FLidarPointCloudEditorHelper::Extract

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 727 · function

```
void FLidarPointCloudEditorHelper::Extract()
```

AST · строки 727–739

```
729 Если (ULidarPointCloud* NewPointCloud = Extract_Internal())
731   Если (ALidarPointCloudActor* Actor = SpawnActor<ALidarPointCloudActor>(NewPointCloud->GetName()))
733     Вызывает NewPointCloud->RestoreOriginalCoordinates()
734     Вызывает Actor->SetPointCloud(NewPointCloud)
737   Вызывает DeleteSelected()
```

<a id="sym-198561"></a>

## FLidarPointCloudEditorHelper::ExtractAsCopy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 741 · function

```
void FLidarPointCloudEditorHelper::ExtractAsCopy()
```

AST · строки 741–753

```
743 Если (ULidarPointCloud* NewPointCloud = Extract_Internal())
745   Если (ALidarPointCloudActor* Actor = SpawnActor<ALidarPointCloudActor>(NewPointCloud->GetName()))
747     Вызывает NewPointCloud->RestoreOriginalCoordinates()
748     Вызывает Actor->SetPointCloud(NewPointCloud)
751   Вызывает ClearSelection()
```

<a id="sym-198562"></a>

## FLidarPointCloudEditorHelper::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 755 · function

```
void FLidarPointCloudEditorHelper::CalculateNormals()
```

AST · строки 755–764

```
757 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { if(ULidarPointCloud* PointCloud = Actor->GetPointCloud()) { PointCloud->CalculateNormals(nullptr, nullptr); } })
```

<a id="sym-198563"></a>

## FLidarPointCloudEditorHelper::CalculateNormals::__anonbe8c0c940f02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 758 · function

```
FLidarPointCloudEditorHelper::CalculateNormals::__anonbe8c0c940f02(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 758–763

```
757 Захват лямбды — []
759 Если (ULidarPointCloud* PointCloud = Actor->GetPointCloud())
761   Вызывает PointCloud->CalculateNormals(nullptr, nullptr)
```

<a id="sym-198564"></a>

## FLidarPointCloudEditorHelper::BuildConvexVolumeFromCoordinates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 766 · function

```
FConvexVolume FLidarPointCloudEditorHelper::BuildConvexVolumeFromCoordinates(FVector2d Start,FVector2d End,FEditorViewportClient * ViewportClient)
```

AST · строки 766–779

```
768 Объявляет — FIntVector4 SelectionArea;
769 Записывает в SelectionArea.X значение FMath::Min(Start.X, End.X)
770 Записывает в SelectionArea.Y значение FMath::Min(Start.Y, End.Y)
771 Записывает в SelectionArea.Z значение FMath::Max(Start.X, End.X)
772 Записывает в SelectionArea.W значение FMath::Max(Start.Y, End.Y)
774 Возвращает BuildConvexVolumeForPoints(TArray<FVector2D>({ FVector2D(SelectionArea.X, SelectionArea.Y), FVector2D(SelectionArea.X, SelectionArea.W), FVector2D(SelectionArea.Z, SelectionArea.W), FVector2D(SelectionArea.Z, SelectionArea.Y) }), ViewportClient)
```

<a id="sym-198565"></a>

## FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 781 · function

```
TArray<FConvexVolume> FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints(TArray<FVector2d> Points,FEditorViewportClient * ViewportClient)
```

AST · строки 781–814

```
783 Объявляет — TArray<FConvexVolume> ConvexVolumes;
785 Если (IsPolygonConvex(Points))
787   Вызывает ConvexVolumes.Add(BuildConvexVolumeForPoints(Points, ViewportClient))
789 Иначе
792   Если (!IsPolygonSelfIntersecting(Points, true))
794     Объявляет — TArray<TArray<FVector2D>> ConvexShapes;
797     Если (!FGeomTools2D::IsPolygonWindingCCW(Points))
799       Вызывает Algo::Reverse(Points)
802     Объявляет — TArray<FVector2D> Triangles;
803     Вызывает FGeomTools2D::TriangulatePoly(Triangles, Points, false)
804     Вызывает FGeomTools2D::GenerateConvexPolygonsFromTriangles(ConvexShapes, Triangles)
806     Цикл — for (int32 i = 0; i < ConvexShapes.Num(); ++i)
808       Вызывает ConvexVolumes.Add(BuildConvexVolumeForPoints(ConvexShapes[i], ViewportClient))
813 Возвращает ConvexVolumes
```

<a id="sym-198566"></a>

## FLidarPointCloudEditorHelper::MakeRayFromScreenPosition

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 816 · function

```
FLidarPointCloudRay FLidarPointCloudEditorHelper::MakeRayFromScreenPosition(FVector2d Position,FEditorViewportClient * ViewportClient)
```

AST · строки 816–831

```
818 Если (!ViewportClient)
820   Записывает в ViewportClient значение GCurrentLevelEditingViewportClient
823 Объявляет — const TSharedPtr<const FSceneView> View = GetEditorView(ViewportClient);
824 Объявляет — const FMatrix InvViewProjectionMatrix = View->ViewMatrices.GetClipToWorld();
826 Объявляет — FVector3d Origin, Direction;
828 Вызывает FSceneView::DeprojectScreenToWorld(Position, FIntRect(FIntPoint(0, 0), ViewportClient->Viewport->GetSizeXY()), InvViewProjectionMatrix, Origin, Direction)
830 Возвращает FLidarPointCloudRay(Origin, Direction)
```

<a id="sym-198567"></a>

## FLidarPointCloudEditorHelper::RayTracePointClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 833 · function

```
bool FLidarPointCloudEditorHelper::RayTracePointClouds(const FLidarPointCloudRay & Ray,float RadiusMulti,FVector3f & OutHitLocation)
```

AST · строки 833–860

```
835 Объявляет — float MinDistance = FLT_MAX;
837 Вызывает ProcessAll([Ray, &MinDistance, &OutHitLocation, RadiusMulti](ALidarPointCloudActor* Actor) { if(ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent()) { if(const ULidarPointCloud* PointCloud = Component->GetPointCloud()) { const float TraceRadius = FMath::Max(PointCloud->GetEstimatedPointSpacing(), 0.5f) * RadiusMulti; if(const FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, TraceRadius, true)) { const FVector3f PointLocation = (FVector3f)(Component->GetComponentTransform().TransformPosition((FVector)Point->Location) + PointCloud->LocationOffset); const float DistanceSq = (Ray.Origin - PointLocation).SizeSquared(); if(DistanceSq < MinDistance) { MinDistance = DistanceSq; OutHitLocation = PointLocation; } } } } })
859 Возвращает MinDistance < FLT_MAX
```

<a id="sym-198568"></a>

## FLidarPointCloudEditorHelper::RayTracePointClouds::__anonbe8c0c941002

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 838 · function

```
FLidarPointCloudEditorHelper::RayTracePointClouds::__anonbe8c0c941002(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 838–857

```
837 Захват лямбды — [Ray, &MinDistance, &OutHitLocation, RadiusMulti]
839 Если (ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent())
841   Если (const ULidarPointCloud* PointCloud = Component->GetPointCloud())
843     Объявляет — const float TraceRadius = FMath::Max(PointCloud->GetEstimatedPointSpacing(), 0.5f) * RadiusMulti;
844     Если (const FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, TraceRadius, true))
846       Объявляет — const FVector3f PointLocation = (FVector3f)(Component->GetComponentTransform().TransformPosition((FVector)Point->Location) + PointCloud->LocationOffset);
848       Объявляет — const float DistanceSq = (Ray.Origin - PointLocation).SizeSquared();
849       Если (DistanceSq < MinDistance)
851         Записывает в MinDistance значение DistanceSq
852         Записывает в OutHitLocation значение PointLocation
```

<a id="sym-198569"></a>

## FLidarPointCloudEditorHelper::IsPolygonSelfIntersecting

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 862 · function

```
bool FLidarPointCloudEditorHelper::IsPolygonSelfIntersecting(const TArray<FVector2D> & Points,bool bAllowLooping)
```

AST · строки 862–904

```
866 Объявляет — const int32 MaxIndex = bAllowLooping ? Points.Num() : Points.Num() - 1;
868 Цикл — for (int32 i = 0; i < MaxIndex; ++i)
870   Объявляет — const int32 i1 = (i + 1) % Points.Num();
872   Объявляет — const FVector2D P1 = Points[i];
873   Объявляет — const FVector2D P2 = Points[i1];
875   Цикл — for (int32 j = 0; j < MaxIndex; ++j)
877     Объявляет — const int32 j1 = j < Points.Num() - 1 ? j + 1 : 0;
879     Если (j1 != i && j != i && j != i1)
883       Объявляет — const FVector2D SegmentStartA = P1;
884       Объявляет — const FVector2D SegmentEndA = P2;
885       Объявляет — const FVector2D SegmentStartB = Points[j];
886       Объявляет — const FVector2D SegmentEndB = Points[j1];
887       Объявляет — const FVector2D VectorA = P2 - SegmentStartA;
888       Объявляет — const FVector2D VectorB = SegmentEndB - SegmentStartB;
890       Объявляет — const float S = (-VectorA.Y * (SegmentStartA.X - SegmentStartB.X) + VectorA.X * (SegmentStartA.Y - SegmentStartB.Y)) / (-VectorB.X * VectorA.Y + VectorA.X * VectorB.Y);
891       Если (S >= 0 && S <= 1)
893         Объявляет — const float T = (VectorB.X * (SegmentStartA.Y - SegmentStartB.Y) - VectorB.Y * (SegmentStartA.X - SegmentStartB.X)) / (-VectorB.X * VectorA.Y + VectorA.X * VectorB.Y);
894         Если (T >= 0 && T <= 1)
896           Возвращает true
903 Возвращает false
```

<a id="sym-198570"></a>

## FLidarPointCloudEditorHelper::AreLidarActorsSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 906 · function

```
bool FLidarPointCloudEditorHelper::AreLidarActorsSelected()
```

AST · строки 906–917

```
908 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
910   Если (Cast<ALidarPointCloudActor>(*It))
912     Возвращает true
916 Возвращает false
```

<a id="sym-198571"></a>

## FLidarPointCloudEditorHelper::AreLidarPointsSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 919 · function

```
bool FLidarPointCloudEditorHelper::AreLidarPointsSelected()
```

AST · строки 919–936

```
921 Цикл — for (TObjectIterator<ALidarPointCloudActor> It; It; ++It)
923   Если (const ALidarPointCloudActor* Actor = Cast<ALidarPointCloudActor>(*It))
925     Если (const ULidarPointCloud* PointCloud = Actor->GetPointCloud())
927       Если (PointCloud->HasSelectedPoints())
929         Возвращает true
935 Возвращает false
```

<a id="sym-198572"></a>

## FLidarPointCloudEditorHelper::SelectPointsByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 938 · function

```
void FLidarPointCloudEditorHelper::SelectPointsByConvexVolume(const FConvexVolume & ConvexVolume,ELidarPointCloudSelectionMode SelectionMode)
```

AST · строки 938–947

```
940 Вызывает ProcessAll([ConvexVolume, SelectionMode](ALidarPointCloudActor* Actor) { if(ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent()) { Component->SelectByConvexVolume(ConvexVolume, SelectionMode != ELidarPointCloudSelectionMode::Subtract, true); } })
```

<a id="sym-198573"></a>

## FLidarPointCloudEditorHelper::SelectPointsByConvexVolume::__anonbe8c0c941102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 941 · function

```
FLidarPointCloudEditorHelper::SelectPointsByConvexVolume::__anonbe8c0c941102(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 941–946

```
940 Захват лямбды — [ConvexVolume, SelectionMode]
942 Если (ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent())
944   Вызывает Component->SelectByConvexVolume(ConvexVolume, SelectionMode != ELidarPointCloudSelectionMode::Subtract, true)
```

<a id="sym-198574"></a>

## FLidarPointCloudEditorHelper::SelectPointsBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 949 · function

```
void FLidarPointCloudEditorHelper::SelectPointsBySphere(FSphere Sphere,ELidarPointCloudSelectionMode SelectionMode)
```

AST · строки 949–958

```
951 Вызывает ProcessAll([Sphere, SelectionMode](ALidarPointCloudActor* Actor) { if(ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent()) { Component->SelectBySphere(Sphere, SelectionMode != ELidarPointCloudSelectionMode::Subtract, true); } })
```

<a id="sym-198575"></a>

## FLidarPointCloudEditorHelper::SelectPointsBySphere::__anonbe8c0c941202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 952 · function

```
FLidarPointCloudEditorHelper::SelectPointsBySphere::__anonbe8c0c941202(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 952–957

```
951 Захват лямбды — [Sphere, SelectionMode]
953 Если (ULidarPointCloudComponent* Component = Actor->GetPointCloudComponent())
955   Вызывает Component->SelectBySphere(Sphere, SelectionMode != ELidarPointCloudSelectionMode::Subtract, true)
```

<a id="sym-198576"></a>

## FLidarPointCloudEditorHelper::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 960 · function

```
void FLidarPointCloudEditorHelper::HideSelected()
```

AST · строки 960–966

```
962 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { Actor->GetPointCloudComponent()->HideSelected(); })
```

<a id="sym-198577"></a>

## FLidarPointCloudEditorHelper::HideSelected::__anonbe8c0c941302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 963 · function

```
FLidarPointCloudEditorHelper::HideSelected::__anonbe8c0c941302(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — []
964 Вызывает Actor->GetPointCloudComponent()->HideSelected()
```

<a id="sym-198578"></a>

## FLidarPointCloudEditorHelper::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 968 · function

```
void FLidarPointCloudEditorHelper::DeleteSelected()
```

AST · строки 968–974

```
970 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { Actor->GetPointCloudComponent()->DeleteSelected(); })
```

<a id="sym-198579"></a>

## FLidarPointCloudEditorHelper::DeleteSelected::__anonbe8c0c941402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 971 · function

```
FLidarPointCloudEditorHelper::DeleteSelected::__anonbe8c0c941402(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 971–973

```
970 Захват лямбды — []
972 Вызывает Actor->GetPointCloudComponent()->DeleteSelected()
```

<a id="sym-198580"></a>

## FLidarPointCloudEditorHelper::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 976 · function

```
void FLidarPointCloudEditorHelper::InvertSelection()
```

AST · строки 976–982

```
978 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { Actor->GetPointCloudComponent()->InvertSelection(); })
```

<a id="sym-198581"></a>

## FLidarPointCloudEditorHelper::InvertSelection::__anonbe8c0c941502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 979 · function

```
FLidarPointCloudEditorHelper::InvertSelection::__anonbe8c0c941502(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 979–981

```
978 Захват лямбды — []
980 Вызывает Actor->GetPointCloudComponent()->InvertSelection()
```

<a id="sym-198582"></a>

## FLidarPointCloudEditorHelper::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 984 · function

```
void FLidarPointCloudEditorHelper::ClearSelection()
```

AST · строки 984–990

```
986 Вызывает ProcessAll([](ALidarPointCloudActor* Actor) { Actor->GetPointCloudComponent()->ClearSelection(); })
```

<a id="sym-198583"></a>

## FLidarPointCloudEditorHelper::ClearSelection::__anonbe8c0c941602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 987 · function

```
FLidarPointCloudEditorHelper::ClearSelection::__anonbe8c0c941602(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 987–989

```
986 Захват лямбды — []
988 Вызывает Actor->GetPointCloudComponent()->ClearSelection()
```

<a id="sym-198584"></a>

## FLidarPointCloudEditorHelper::InvertActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 992 · function

```
void FLidarPointCloudEditorHelper::InvertActorSelection()
```

AST · строки 992–1000

```
994 Объявляет — TArray<ALidarPointCloudActor*> SelectedActors = GetSelectedActors();
996 Вызывает ProcessAll([&SelectedActors](ALidarPointCloudActor* Actor) { GEditor->SelectActor(Actor, !SelectedActors.Contains(Actor), true); })
```

<a id="sym-198585"></a>

## FLidarPointCloudEditorHelper::InvertActorSelection::__anonbe8c0c941702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 997 · function

```
FLidarPointCloudEditorHelper::InvertActorSelection::__anonbe8c0c941702(ALidarPointCloudActor* Actor)
```

Лямбда AST · строки 997–999

```
996 Захват лямбды — [&SelectedActors]
998 Вызывает GEditor->SelectActor(Actor, !SelectedActors.Contains(Actor), true)
```

<a id="sym-198586"></a>

## FLidarPointCloudEditorHelper::ClearActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 1002 · function

```
void FLidarPointCloudEditorHelper::ClearActorSelection()
```

Передаёт управление GEditor->SelectNone с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 1002–1005

```
1004 Вызывает GEditor->SelectNone(true, true)
```

<a id="sym-198587"></a>

## FLidarPointCloudEditorHelper::MergeLidar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 1007 · function

```
void FLidarPointCloudEditorHelper::MergeLidar(ULidarPointCloud * TargetAsset,TArray<ULidarPointCloud * > SourceAssets)
```

AST · строки 1007–1021

```
1009 Если (!IsValid(TargetAsset) || SourceAssets.Num() == 0)
1011   Завершает вызов без значения
1014 Объявляет — FScopedSlowTask ProgressDialog(SourceAssets.Num() + 2, LOCTEXT("Merge", "Merging Point Clouds..."));
1015 Вызывает ProgressDialog.MakeDialog()
1017 Вызывает TargetAsset->Merge(SourceAssets, [&ProgressDialog]() { ProgressDialog.EnterProgressFrame(1.f); })
1019 Вызывает FAssetRegistryModule::AssetCreated(TargetAsset)
1020 Вызывает TargetAsset->MarkPackageDirty()
```

<a id="sym-198588"></a>

## FLidarPointCloudEditorHelper::MergeLidar::__anonbe8c0c941802

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 1017 · function

```
FLidarPointCloudEditorHelper::MergeLidar::__anonbe8c0c941802()
```

Лямбда AST · строки 1017–1017

```
1017 Захват лямбды — [&ProgressDialog]
1017 Вызывает ProgressDialog.EnterProgressFrame(1.f)
```

<a id="sym-198589"></a>

## FLidarPointCloudEditorHelper::MergeSelectionByData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 1023 · function

```
void FLidarPointCloudEditorHelper::MergeSelectionByData(bool bReplaceSource)
```

AST · строки 1023–1051

```
1025 Объявляет — TArray<ALidarPointCloudActor*> Actors = GetSelectedActors();
1026 Объявляет — TArray<ULidarPointCloud*> PointClouds = GetSelectedClouds();
1028 Если (PointClouds.Num() > 1)
1030   Объявляет — ULidarPointCloud* NewCloud = CreateNewAsset();
1032   Вызывает MergeLidar(NewCloud, PointClouds)
1034   Если (bReplaceSource)
1037     Вызывает Actors[0]->SetPointCloud(NewCloud)
1040     Цикл — for(int32 i = 1; i < Actors.Num(); ++i)
1042       Вызывает Actors[i]->Destroy()
1045   Иначе
1047     Объявляет — ALidarPointCloudActor* NewActor = Actors[0]->GetWorld()->SpawnActor<ALidarPointCloudActor>(Actors[0]->GetActorLocation(), Actors[0]->GetActorRotation());
1048     Вызывает NewActor->SetPointCloud(NewCloud)
```

<a id="sym-198590"></a>

## FLidarPointCloudEditorHelper::MergeSelectionByComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.cpp, строка 1053 · function

```
void FLidarPointCloudEditorHelper::MergeSelectionByComponent(bool bReplaceSource)
```

AST · строки 1053–1084

```
1055 Объявляет — TArray<ALidarPointCloudActor*> Actors = GetSelectedActors();
1057 Если (Actors.Num() > 1)
1059   Объявляет — AActor* TargetActor = Actors[0]->GetWorld()->SpawnActor<ALidarPointCloudActor>();
1061   Перебор — for(ALidarPointCloudActor* Actor : Actors)
1063     Объявляет — TArray<ULidarPointCloudComponent*> Components;
1064     Вызывает Actor->GetComponents(Components)
1066     Перебор — for(const ULidarPointCloudComponent* Component : Components)
1068       Объявляет — ULidarPointCloudComponent* PCC = (ULidarPointCloudComponent*)TargetActor->AddComponentByClass(ULidarPointCloudComponent::StaticClass(), true, Component->GetComponentTransform(), false);
1069       Вызывает PCC->SetPointCloud(Component->GetPointCloud())
1070       Вызывает PCC->SetWorldTransform(Component->GetComponentTransform())
1071       Вызывает PCC->AttachToComponent(TargetActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepWorld, false))
1074     Если (bReplaceSource)
1076       Вызывает Actor->Destroy()
1078     Иначе
1080       Вызывает Actor->SetHidden(true)
```

<a id="sym-198591"></a>

## FLidarPointCloudEditorHelper::CreateNewAsset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 23 · prototype

```
ULidarPointCloud * FLidarPointCloudEditorHelper::CreateNewAsset()
```

[Разбор связанной реализации](symbols-0199.md#sym-198537)

<a id="sym-198592"></a>

## FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 25 · prototype

```
void FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin()
```

[Разбор связанной реализации](symbols-0199.md#sym-198538)

<a id="sym-198593"></a>

## FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 26 · prototype

```
void FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198539)

<a id="sym-198594"></a>

## FLidarPointCloudEditorHelper::CenterSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 27 · prototype

```
void FLidarPointCloudEditorHelper::CenterSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198541)

<a id="sym-198595"></a>

## FLidarPointCloudEditorHelper::MergeLidar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 29 · prototype

```
void FLidarPointCloudEditorHelper::MergeLidar(ULidarPointCloud * TargetAsset,TArray<ULidarPointCloud * > SourceAssets)
```

[Разбор связанной реализации](symbols-0199.md#sym-198587)

<a id="sym-198596"></a>

## FLidarPointCloudEditorHelper::MergeSelectionByData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 30 · prototype

```
void FLidarPointCloudEditorHelper::MergeSelectionByData(bool bReplaceSource)
```

[Разбор связанной реализации](symbols-0199.md#sym-198589)

<a id="sym-198597"></a>

## FLidarPointCloudEditorHelper::MergeSelectionByComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 31 · prototype

```
void FLidarPointCloudEditorHelper::MergeSelectionByComponent(bool bReplaceSource)
```

[Разбор связанной реализации](symbols-0199.md#sym-198590)

<a id="sym-198598"></a>

## FLidarPointCloudEditorHelper::BuildCollisionForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 33 · prototype

```
void FLidarPointCloudEditorHelper::BuildCollisionForSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198543)

<a id="sym-198599"></a>

## FLidarPointCloudEditorHelper::SetCollisionErrorForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 34 · prototype

```
void FLidarPointCloudEditorHelper::SetCollisionErrorForSelection(float Error)
```

[Разбор связанной реализации](symbols-0199.md#sym-198545)

<a id="sym-198600"></a>

## FLidarPointCloudEditorHelper::RemoveCollisionForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 35 · prototype

```
void FLidarPointCloudEditorHelper::RemoveCollisionForSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198547)

<a id="sym-198601"></a>

## FLidarPointCloudEditorHelper::MeshSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 37 · prototype

```
void FLidarPointCloudEditorHelper::MeshSelected(bool bMeshByPoints,float CellSize,bool bMergeMeshes,bool bRetainTransform)
```

[Разбор связанной реализации](symbols-0199.md#sym-198549)

<a id="sym-198602"></a>

## FLidarPointCloudEditorHelper::CalculateNormalsForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 39 · prototype

```
void FLidarPointCloudEditorHelper::CalculateNormalsForSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198552)

<a id="sym-198603"></a>

## FLidarPointCloudEditorHelper::SetNormalsQuality

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 40 · prototype

```
void FLidarPointCloudEditorHelper::SetNormalsQuality(int32 Quality,float NoiseTolerance)
```

[Разбор связанной реализации](symbols-0199.md#sym-198554)

<a id="sym-198604"></a>

## FLidarPointCloudEditorHelper::SelectPointsByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 42 · prototype

```
void FLidarPointCloudEditorHelper::SelectPointsByConvexVolume(const FConvexVolume & ConvexVolume,ELidarPointCloudSelectionMode SelectionMode)
```

[Разбор связанной реализации](symbols-0199.md#sym-198572)

<a id="sym-198605"></a>

## FLidarPointCloudEditorHelper::SelectPointsBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 43 · prototype

```
void FLidarPointCloudEditorHelper::SelectPointsBySphere(FSphere Sphere,ELidarPointCloudSelectionMode SelectionMode)
```

[Разбор связанной реализации](symbols-0199.md#sym-198574)

<a id="sym-198606"></a>

## FLidarPointCloudEditorHelper::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 44 · prototype

```
void FLidarPointCloudEditorHelper::HideSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198576)

<a id="sym-198607"></a>

## FLidarPointCloudEditorHelper::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 45 · prototype

```
void FLidarPointCloudEditorHelper::DeleteSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198578)

<a id="sym-198608"></a>

## FLidarPointCloudEditorHelper::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 46 · prototype

```
void FLidarPointCloudEditorHelper::InvertSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198580)

<a id="sym-198609"></a>

## FLidarPointCloudEditorHelper::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 47 · prototype

```
void FLidarPointCloudEditorHelper::ClearSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198582)

<a id="sym-198610"></a>

## FLidarPointCloudEditorHelper::InvertActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 49 · prototype

```
void FLidarPointCloudEditorHelper::InvertActorSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198584)

<a id="sym-198611"></a>

## FLidarPointCloudEditorHelper::ClearActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 50 · prototype

```
void FLidarPointCloudEditorHelper::ClearActorSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198586)

<a id="sym-198612"></a>

## FLidarPointCloudEditorHelper::ResetVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 52 · prototype

```
void FLidarPointCloudEditorHelper::ResetVisibility()
```

[Разбор связанной реализации](symbols-0199.md#sym-198556)

<a id="sym-198613"></a>

## FLidarPointCloudEditorHelper::DeleteHidden

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 53 · prototype

```
void FLidarPointCloudEditorHelper::DeleteHidden()
```

[Разбор связанной реализации](symbols-0199.md#sym-198558)

<a id="sym-198614"></a>

## FLidarPointCloudEditorHelper::Extract

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 54 · prototype

```
void FLidarPointCloudEditorHelper::Extract()
```

[Разбор связанной реализации](symbols-0199.md#sym-198560)

<a id="sym-198615"></a>

## FLidarPointCloudEditorHelper::ExtractAsCopy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 55 · prototype

```
void FLidarPointCloudEditorHelper::ExtractAsCopy()
```

[Разбор связанной реализации](symbols-0199.md#sym-198561)

<a id="sym-198616"></a>

## FLidarPointCloudEditorHelper::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 56 · prototype

```
void FLidarPointCloudEditorHelper::CalculateNormals()
```

[Разбор связанной реализации](symbols-0199.md#sym-198562)

<a id="sym-198617"></a>

## FLidarPointCloudEditorHelper::BuildConvexVolumeFromCoordinates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 58 · prototype

```
FConvexVolume FLidarPointCloudEditorHelper::BuildConvexVolumeFromCoordinates(FVector2d Start,FVector2d End,FEditorViewportClient * ViewportClient=nullptr)
```

[Разбор связанной реализации](symbols-0199.md#sym-198564)

<a id="sym-198618"></a>

## FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 59 · prototype

```
TArray<FConvexVolume> FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints(TArray<FVector2d> Points,FEditorViewportClient * ViewportClient=nullptr)
```

[Разбор связанной реализации](symbols-0199.md#sym-198565)

<a id="sym-198619"></a>

## FLidarPointCloudEditorHelper::MakeRayFromScreenPosition

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 60 · prototype

```
FLidarPointCloudRay FLidarPointCloudEditorHelper::MakeRayFromScreenPosition(FVector2d Position,FEditorViewportClient * ViewportClient=nullptr)
```

[Разбор связанной реализации](symbols-0199.md#sym-198566)

<a id="sym-198620"></a>

## FLidarPointCloudEditorHelper::RayTracePointClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 62 · prototype

```
bool FLidarPointCloudEditorHelper::RayTracePointClouds(const FLidarPointCloudRay & Ray,float RadiusMulti,FVector3f & OutHitLocation)
```

[Разбор связанной реализации](symbols-0199.md#sym-198567)

<a id="sym-198621"></a>

## FLidarPointCloudEditorHelper::IsPolygonSelfIntersecting

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 64 · prototype

```
bool FLidarPointCloudEditorHelper::IsPolygonSelfIntersecting(const TArray<FVector2D> & Points,bool bAllowLooping)
```

[Разбор связанной реализации](symbols-0199.md#sym-198569)

<a id="sym-198622"></a>

## FLidarPointCloudEditorHelper::AreLidarActorsSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 66 · prototype

```
bool FLidarPointCloudEditorHelper::AreLidarActorsSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198570)

<a id="sym-198623"></a>

## FLidarPointCloudEditorHelper::AreLidarPointsSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorHelper.h, строка 67 · prototype

```
bool FLidarPointCloudEditorHelper::AreLidarPointsSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198571)

<a id="sym-198624"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogLidarPointCloud)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-198625"></a>

## FLidarPointCloudEditorModule::GetMenuExtensibilityManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorModule.cpp, строка 24 · function

```
TSharedPtr<FExtensibilityManager> FLidarPointCloudEditorModule::GetMenuExtensibilityManager()
```

AST · строки 24–24

```
24 Возвращает MenuExtensibilityManager
```

<a id="sym-198626"></a>

## FLidarPointCloudEditorModule::GetToolBarExtensibilityManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorModule.cpp, строка 25 · function

```
TSharedPtr<FExtensibilityManager> FLidarPointCloudEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 25–25

```
25 Возвращает ToolBarExtensibilityManager
```

<a id="sym-198627"></a>

## FLidarPointCloudEditorModule::StartupModule

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorModule.cpp, строка 28 · function

```
void FLidarPointCloudEditorModule::StartupModule()
```

AST · строки 28–48

```
30 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
31 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
34 Вызывает FLidarPointCloudStyle::Initialize()
37 Если (ISettingsModule * SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
39   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "LidarPointCloud", LOCTEXT("SettingsName", "LiDAR Point Cloud"), LOCTEXT("SettingsDescription", "Configure the LiDAR Point Cloud plugin"), GetMutableDefault<ULidarPointCloudSettings>())
45 Вызывает FEngineShowFlags::RegisterCustomShowFlag(TEXT("LidarClippingVolume"), true, EShowFlagGroup::SFG_Transient, NSLOCTEXT("UnrealEd", "LidarClippingVolumeSF", "Lidar Clipping Volume"))
47 Вызывает FLidarPointCloudEditorCommands::Register()
```

<a id="sym-198628"></a>

## FLidarPointCloudEditorModule::ShutdownModule

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorModule.cpp, строка 49 · function

```
void FLidarPointCloudEditorModule::ShutdownModule()
```

AST · строки 49–69

```
51 Вызывает MenuExtensibilityManager.Reset()
52 Вызывает ToolBarExtensibilityManager.Reset()
54 Вызывает FLidarPointCloudEditorCommands::Unregister()
56 Вызывает FEditorModeRegistry::Get().UnregisterMode(FLidarEditorModes::EM_Lidar)
58 Если (UObjectInitialized())
61   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
63     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "LidarPointCloud")
68 Вызывает FLidarPointCloudStyle::Shutdown()
```

<a id="sym-198629"></a>

## ULidarEditorToolBase::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 27 · function

```
void ULidarEditorToolBase::Setup()
```

AST · строки 27–37

```
29 Вызывает Super::Setup()
31 Записывает в ToolActions значение CreateToolActions()
33 Если (ToolActions)
35   Вызывает AddToolPropertySource(ToolActions)
```

<a id="sym-198630"></a>

## ULidarEditorToolBase::GetToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 39 · function

```
FText ULidarEditorToolBase::GetToolMessage() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FText()
```

<a id="sym-198631"></a>

## ULidarEditorToolClickDragBase::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 44 · function

```
void ULidarEditorToolClickDragBase::Setup()
```

AST · строки 44–59

```
46 Вызывает Super::Setup()
48 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
49 Вызывает HoverBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
50 Вызывает HoverBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
51 Вызывает HoverBehavior->Initialize(this)
52 Вызывает AddInputBehavior(HoverBehavior, this)
54 Записывает в ClickDragBehavior значение NewObject<UClickDragInputBehavior>()
55 Вызывает ClickDragBehavior->Initialize(this)
56 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
57 Вызывает ClickDragBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
58 Вызывает AddInputBehavior(ClickDragBehavior, this)
```

<a id="sym-198632"></a>

## ULidarEditorToolClickDragBase::Render

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 61 · function

```
void ULidarEditorToolClickDragBase::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 61–66

```
63 Вызывает Super::Render(RenderAPI)
65 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
```

<a id="sym-198633"></a>

## ULidarEditorToolClickDragBase::OnUpdateModifierState

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 68 · function

```
void ULidarEditorToolClickDragBase::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 68–81

```
70 Выбор ветви — switch (ModifierID)
72   Ветка 1
73     Записывает в bShiftToggle значение bIsOn
74     Выходит из ближайшего цикла или switch — break;
75   Ветка 2
76     Записывает в bCtrlToggle значение bIsOn
77     Выходит из ближайшего цикла или switch — break;
78   Ветка default
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-198634"></a>

## ULidarToolActionsAlign::AlignAroundWorldOrigin

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 83 · function

```
void ULidarToolActionsAlign::AlignAroundWorldOrigin()
```

Передаёт управление FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает FLidarPointCloudEditorHelper::AlignSelectionAroundWorldOrigin()
```

<a id="sym-198635"></a>

## ULidarToolActionsAlign::AlignAroundOriginalCoordinates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 88 · function

```
void ULidarToolActionsAlign::AlignAroundOriginalCoordinates()
```

Передаёт управление FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает FLidarPointCloudEditorHelper::SetOriginalCoordinateForSelection()
```

<a id="sym-198636"></a>

## ULidarToolActionsAlign::ResetAlignment

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 93 · function

```
void ULidarToolActionsAlign::ResetAlignment()
```

Передаёт управление FLidarPointCloudEditorHelper::CenterSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FLidarPointCloudEditorHelper::CenterSelection()
```

<a id="sym-198637"></a>

## ULidarToolActionsMerge::MergeActors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 98 · function

```
void ULidarToolActionsMerge::MergeActors()
```

Передаёт управление FLidarPointCloudEditorHelper::MergeSelectionByComponent с аргументами bReplaceSourceActorsAfterMerging. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает FLidarPointCloudEditorHelper::MergeSelectionByComponent(bReplaceSourceActorsAfterMerging)
```

<a id="sym-198638"></a>

## ULidarToolActionsMerge::MergeData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 103 · function

```
void ULidarToolActionsMerge::MergeData()
```

Передаёт управление FLidarPointCloudEditorHelper::MergeSelectionByData с аргументами bReplaceSourceActorsAfterMerging. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает FLidarPointCloudEditorHelper::MergeSelectionByData(bReplaceSourceActorsAfterMerging)
```

<a id="sym-198639"></a>

## ULidarToolActionsCollision::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 108 · function

```
void ULidarToolActionsCollision::BuildCollision()
```

AST · строки 108–112

```
110 Вызывает FLidarPointCloudEditorHelper::SetCollisionErrorForSelection(OverrideMaxCollisionError)
111 Вызывает FLidarPointCloudEditorHelper::BuildCollisionForSelection()
```

<a id="sym-198640"></a>

## ULidarToolActionsCollision::RemoveCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 114 · function

```
void ULidarToolActionsCollision::RemoveCollision()
```

Передаёт управление FLidarPointCloudEditorHelper::RemoveCollisionForSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает FLidarPointCloudEditorHelper::RemoveCollisionForSelection()
```

<a id="sym-198641"></a>

## ULidarToolActionsMeshing::BuildStaticMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 119 · function

```
void ULidarToolActionsMeshing::BuildStaticMesh()
```

Передаёт управление FLidarPointCloudEditorHelper::MeshSelected с аргументами false, MaxMeshingError, bMergeMeshes, !bMergeMeshes && bRetainTransform. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает FLidarPointCloudEditorHelper::MeshSelected(false, MaxMeshingError, bMergeMeshes, !bMergeMeshes && bRetainTransform)
```

<a id="sym-198642"></a>

## ULidarToolActionsNormals::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 124 · function

```
void ULidarToolActionsNormals::CalculateNormals()
```

AST · строки 124–128

```
126 Вызывает FLidarPointCloudEditorHelper::SetNormalsQuality(Quality, NoiseTolerance)
127 Вызывает FLidarPointCloudEditorHelper::CalculateNormalsForSelection()
```

<a id="sym-198643"></a>

## ULidarToolActionsSelection::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 130 · function

```
void ULidarToolActionsSelection::HideSelected()
```

Передаёт управление FLidarPointCloudEditorHelper::HideSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает FLidarPointCloudEditorHelper::HideSelected()
```

<a id="sym-198644"></a>

## ULidarToolActionsSelection::ResetVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 135 · function

```
void ULidarToolActionsSelection::ResetVisibility()
```

Передаёт управление FLidarPointCloudEditorHelper::ResetVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает FLidarPointCloudEditorHelper::ResetVisibility()
```

<a id="sym-198645"></a>

## ULidarToolActionsSelection::DeleteHidden

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 140 · function

```
void ULidarToolActionsSelection::DeleteHidden()
```

Передаёт управление FLidarPointCloudEditorHelper::DeleteHidden без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FLidarPointCloudEditorHelper::DeleteHidden()
```

<a id="sym-198646"></a>

## ULidarToolActionsSelection::Extract

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 145 · function

```
void ULidarToolActionsSelection::Extract()
```

Передаёт управление FLidarPointCloudEditorHelper::Extract без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает FLidarPointCloudEditorHelper::Extract()
```

<a id="sym-198647"></a>

## ULidarToolActionsSelection::ExtractAsCopy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 150 · function

```
void ULidarToolActionsSelection::ExtractAsCopy()
```

Передаёт управление FLidarPointCloudEditorHelper::ExtractAsCopy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает FLidarPointCloudEditorHelper::ExtractAsCopy()
```

<a id="sym-198648"></a>

## ULidarToolActionsSelection::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 155 · function

```
void ULidarToolActionsSelection::CalculateNormals()
```

AST · строки 155–159

```
157 Вызывает FLidarPointCloudEditorHelper::CalculateNormals()
158 Вызывает ClearSelection()
```

<a id="sym-198649"></a>

## ULidarToolActionsSelection::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 161 · function

```
void ULidarToolActionsSelection::DeleteSelected()
```

Передаёт управление FLidarPointCloudEditorHelper::DeleteSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает FLidarPointCloudEditorHelper::DeleteSelected()
```

<a id="sym-198650"></a>

## ULidarToolActionsSelection::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 166 · function

```
void ULidarToolActionsSelection::InvertSelection()
```

Передаёт управление FLidarPointCloudEditorHelper::InvertSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает FLidarPointCloudEditorHelper::InvertSelection()
```

<a id="sym-198651"></a>

## ULidarToolActionsSelection::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 171 · function

```
void ULidarToolActionsSelection::ClearSelection()
```

Передаёт управление FLidarPointCloudEditorHelper::ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает FLidarPointCloudEditorHelper::ClearSelection()
```

<a id="sym-198652"></a>

## ULidarToolActionsSelection::BuildStaticMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 176 · function

```
void ULidarToolActionsSelection::BuildStaticMesh()
```

Передаёт управление FLidarPointCloudEditorHelper::MeshSelected с аргументами true, MaxMeshingError, bMergeMeshes, !bMergeMeshes && bRetainTransform. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает FLidarPointCloudEditorHelper::MeshSelected(true, MaxMeshingError, bMergeMeshes, !bMergeMeshes && bRetainTransform)
```

<a id="sym-198653"></a>

## ULidarEditorToolSelectionBase::DrawHUD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 181 · function

```
void ULidarEditorToolSelectionBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 181–200

```
183 Если (Clicks.Num() == 0)
185   Завершает вызов без значения
188 Объявляет — const FLinearColor Color = GetHUDColor();
190 Цикл — for(int32 i = 1; i < Clicks.Num(); ++i)
192   Объявляет — FCanvasLineItem LineItem(Clicks[i - 1] / Canvas->GetDPIScale(), Clicks[i] / Canvas->GetDPIScale());
193   Вызывает LineItem.SetColor(Color)
194   Вызывает Canvas->DrawItem(LineItem)
197 Объявляет — FCanvasLineItem LineItem(CurrentMousePos / Canvas->GetDPIScale(), Clicks.Last() / Canvas->GetDPIScale());
198 Вызывает LineItem.SetColor(Color)
199 Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-198654"></a>

## ULidarEditorToolSelectionBase::GetSelectionConvexVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 202 · function

```
TArray<FConvexVolume> ULidarEditorToolSelectionBase::GetSelectionConvexVolumes()
```

Возвращает результат FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints с аргументами Clicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает FLidarPointCloudEditorHelper::BuildConvexVolumesFromPoints(Clicks)
```

<a id="sym-198655"></a>

## ULidarEditorToolSelectionBase::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 207 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolSelectionBase::CreateToolActions()
```

AST · строки 207–210

```
209 Возвращает NewObject<ULidarToolActionsSelection>(this)
```

<a id="sym-198656"></a>

## ULidarEditorToolSelectionBase::OnUpdateHover

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 212 · function

```
bool ULidarEditorToolSelectionBase::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 212–217

```
214 Записывает в CurrentMousePos значение DevicePos.ScreenPosition
215 Вызывает PostCurrentMousePosChanged()
216 Возвращает true
```

<a id="sym-198657"></a>

## ULidarEditorToolSelectionBase::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 219 · function

```
void ULidarEditorToolSelectionBase::OnClickPress(const FInputDeviceRay & PressPos)
```

Выполняет присваивание bSelecting из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bSelecting значение true
```

<a id="sym-198658"></a>

## ULidarEditorToolSelectionBase::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 224 · function

```
void ULidarEditorToolSelectionBase::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Выполняет присваивание bSelecting из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в bSelecting значение false
```

<a id="sym-198659"></a>

## ULidarEditorToolSelectionBase::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 229 · function

```
void ULidarEditorToolSelectionBase::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 229–233

```
231 Записывает в CurrentMousePos значение DragPos.ScreenPosition
232 Вызывает PostCurrentMousePosChanged()
```

<a id="sym-198660"></a>

## ULidarEditorToolSelectionBase::OnTerminateDragSequence

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 235 · function

```
void ULidarEditorToolSelectionBase::OnTerminateDragSequence()
```

AST · строки 235–239

```
237 Вызывает Clicks.Empty()
238 Записывает в bSelecting значение false
```

<a id="sym-198661"></a>

## ULidarEditorToolSelectionBase::ExecuteNestedCancelCommand

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 241 · function

```
bool ULidarEditorToolSelectionBase::ExecuteNestedCancelCommand()
```

AST · строки 241–245

```
243 Вызывает OnTerminateDragSequence()
244 Возвращает true
```

<a id="sym-198662"></a>

## ULidarEditorToolSelectionBase::GetToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 247 · function

```
FText ULidarEditorToolSelectionBase::GetToolMessage() const
```

AST · строки 247–251

```
249 Объявляет — const FText ToolMessage = LOCTEXT("ULidarEditorToolToolMessage", "Use Left-click to start the selection. Hold Shift to add selection, hold Ctrl to subtract selection.");
250 Возвращает ToolMessage
```

<a id="sym-198663"></a>

## ULidarEditorToolSelectionBase::GetHUDColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 253 · function

```
FLinearColor ULidarEditorToolSelectionBase::GetHUDColor()
```

AST · строки 253–256

```
255 Возвращает FLinearColor::White
```

<a id="sym-198664"></a>

## ULidarEditorToolSelectionBase::FinalizeSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 258 · function

```
void ULidarEditorToolSelectionBase::FinalizeSelection()
```

AST · строки 258–273

```
260 Объявляет — const ELidarPointCloudSelectionMode SelectionMode = GetSelectionMode();
262 Если (SelectionMode == ELidarPointCloudSelectionMode::None)
264   Вызывает FLidarPointCloudEditorHelper::ClearSelection()
267 Объявляет — const TArray<FConvexVolume> ConvexVolumes = GetSelectionConvexVolumes();
268 Цикл — for (int32 i = 0; i < ConvexVolumes.Num(); ++i)
271   Вызывает FLidarPointCloudEditorHelper::SelectPointsByConvexVolume(ConvexVolumes[i], i > 0 ? ELidarPointCloudSelectionMode::Add : SelectionMode)
```

<a id="sym-198665"></a>

## ULidarEditorToolSelectionBase::GetSelectionMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 275 · function

```
ELidarPointCloudSelectionMode ULidarEditorToolSelectionBase::GetSelectionMode() const
```

AST · строки 275–287

```
277 Объявляет — ELidarPointCloudSelectionMode SelectionMode = ELidarPointCloudSelectionMode::None;
278 Если (bCtrlToggle)
280   Записывает в SelectionMode значение ELidarPointCloudSelectionMode::Subtract
282 Иначе
282   Если (bShiftToggle)
284     Записывает в SelectionMode значение ELidarPointCloudSelectionMode::Add
286 Возвращает SelectionMode
```

<a id="sym-198666"></a>

## ULidarEditorToolBoxSelection::GetSelectionConvexVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 289 · function

```
TArray<FConvexVolume> ULidarEditorToolBoxSelection::GetSelectionConvexVolumes()
```

AST · строки 289–292

```
291 Возвращает { FLidarPointCloudEditorHelper::BuildConvexVolumeFromCoordinates(Clicks[0], Clicks[2]) }
```

<a id="sym-198667"></a>

## ULidarEditorToolBoxSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 294 · function

```
void ULidarEditorToolBoxSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

Передаёт управление Clicks.Append с аргументами { PressPos.ScreenPosition, PressPos.ScreenPosition, PressPos.ScreenPosition, PressPos.ScreenPosition }. Сам вызов записан как отдельная инструкция.

AST · строки 294–302

```
296 Вызывает Clicks.Append({ PressPos.ScreenPosition, PressPos.ScreenPosition, PressPos.ScreenPosition, PressPos.ScreenPosition })
```

<a id="sym-198668"></a>

## ULidarEditorToolBoxSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 304 · function

```
void ULidarEditorToolBoxSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 304–314

```
306 Если (Clicks.Num() == 0)
308   Завершает вызов без значения
311 Записывает в Clicks[1].Y значение DragPos.ScreenPosition.Y
312 Записывает в Clicks[2] значение DragPos.ScreenPosition
313 Записывает в Clicks[3].X значение DragPos.ScreenPosition.X
```

<a id="sym-198669"></a>

## ULidarEditorToolBoxSelection::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 316 · function

```
void ULidarEditorToolBoxSelection::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 316–331

```
318 Если (Clicks.Num() == 4)
320   Если (Clicks[0] == Clicks[2])
322     Вызывает FLidarPointCloudEditorHelper::ClearSelection()
324   Иначе
326     Вызывает FinalizeSelection()
330 Вызывает Clicks.Empty()
```

<a id="sym-198670"></a>

## ULidarEditorToolPolygonalSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 333 · function

```
void ULidarEditorToolPolygonalSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 333–344

```
335 Если (IsWithinSnap())
337   Вызывает FinalizeSelection()
338   Вызывает Clicks.Empty()
340 Иначе
342   Вызывает Clicks.Add(PressPos.ScreenPosition)
```

<a id="sym-198671"></a>

## ULidarEditorToolPolygonalSelection::GetHUDColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 346 · function

```
FLinearColor ULidarEditorToolPolygonalSelection::GetHUDColor()
```

AST · строки 346–349

```
348 Возвращает IsWithinSnap() ? FLinearColor::Green : Super::GetHUDColor()
```

<a id="sym-198672"></a>

## ULidarEditorToolPolygonalSelection::PostCurrentMousePosChanged

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 351 · function

```
void ULidarEditorToolPolygonalSelection::PostCurrentMousePosChanged()
```

AST · строки 351–357

```
353 Если (IsWithinSnap())
355   Записывает в CurrentMousePos значение Clicks[0]
```

<a id="sym-198673"></a>

## ULidarEditorToolPolygonalSelection::IsWithinSnap

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 359 · function

```
bool ULidarEditorToolPolygonalSelection::IsWithinSnap()
```

AST · строки 359–362

```
361 Возвращает Clicks.Num() > 1 && (CurrentMousePos - Clicks[0]).SquaredLength() <= PolySnapDistanceSq
```

<a id="sym-198674"></a>

## ULidarEditorToolLassoSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 364 · function

```
void ULidarEditorToolLassoSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

Передаёт управление Clicks.Add с аргументами PressPos.ScreenPosition. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает Clicks.Add(PressPos.ScreenPosition)
```

<a id="sym-198675"></a>

## ULidarEditorToolLassoSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 369 · function

```
void ULidarEditorToolLassoSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 369–377

```
371 Вызывает Super::OnClickDrag(DragPos)
373 Если (Clicks.Num() > 0 && (CurrentMousePos - Clicks.Last()).SquaredLength() >= LassoSpacingSq)
375   Вызывает Clicks.Add(CurrentMousePos)
```

<a id="sym-198676"></a>

## ULidarEditorToolLassoSelection::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 379 · function

```
void ULidarEditorToolLassoSelection::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 379–387

```
381 Если (Clicks.Num() > 1)
383   Вызывает FinalizeSelection()
386 Вызывает Clicks.Empty()
```

<a id="sym-198677"></a>

## ULidarEditorToolPaintSelection::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 389 · function

```
void ULidarEditorToolPaintSelection::Setup()
```

AST · строки 389–393

```
391 Вызывает Super::Setup()
392 Записывает в BrushRadius значение GetDefault<ULidarToolActionsPaintSelection>()->BrushRadius
```

<a id="sym-198678"></a>

## ULidarEditorToolPaintSelection::Render

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 395 · function

```
void ULidarEditorToolPaintSelection::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 395–403

```
397 Вызывает Super::Render(RenderAPI)
399 Если (bHasHit)
401   Вызывает DrawWireSphere(RenderAPI->GetPrimitiveDrawInterface(), (FVector)HitLocation, FLinearColor::Red, BrushRadius, 32, SDPG_World)
```

<a id="sym-198679"></a>

## ULidarEditorToolPaintSelection::PostCurrentMousePosChanged

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 405 · function

```
void ULidarEditorToolPaintSelection::PostCurrentMousePosChanged()
```

AST · строки 405–432

```
407 Объявляет — const FLidarPointCloudRay Ray = FLidarPointCloudEditorHelper::MakeRayFromScreenPosition(CurrentMousePos);
409 Объявляет — FVector3f NewHitLocation;
410 Записывает в bHasHit значение FLidarPointCloudEditorHelper::RayTracePointClouds(Ray, 1, NewHitLocation)
412 Если (!bHasHit)
414   Завершает вызов без значения
417 Объявляет — const float NewDistance = FVector3f::Dist(NewHitLocation, Ray.Origin);
418 Объявляет — const float Deviation = (NewDistance - LastHitDistance) / LastHitDistance;
422 Если (Deviation > PaintMaxDeviation && (bSelecting || ( FLidarPointCloudEditorHelper::RayTracePointClouds(Ray, 6, NewHitLocation) && (FVector3f::Dist(NewHitLocation, Ray.Origin) - LastHitDistance) / LastHitDistance <= PaintMaxDeviation)))
426   Записывает в HitLocation значение FVector3f(Ray.Origin + Ray.GetDirection() * LastHitDistance)
427   Завершает вызов без значения
430 Записывает в HitLocation значение NewHitLocation
431 Записывает в LastHitDistance значение NewDistance
```

<a id="sym-198680"></a>

## ULidarEditorToolPaintSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 434 · function

```
void ULidarEditorToolPaintSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 434–444

```
436 Вызывает Super::OnClickPress(PressPos)
438 Если (GetSelectionMode() == ELidarPointCloudSelectionMode::None)
440   Вызывает FLidarPointCloudEditorHelper::ClearSelection()
443 Вызывает Paint()
```

<a id="sym-198681"></a>

## ULidarEditorToolPaintSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 446 · function

```
void ULidarEditorToolPaintSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 446–450

```
448 Вызывает Super::OnClickDrag(DragPos)
449 Вызывает Paint()
```

<a id="sym-198682"></a>

## ULidarEditorToolPaintSelection::OnPropertyModified

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 452 · function

```
void ULidarEditorToolPaintSelection::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 452–461

```
454 Если (const ULidarToolActionsPaintSelection* Actions = Cast<ULidarToolActionsPaintSelection>(PropertySet))
456   Если (Property && Property->GetName().Equals("BrushRadius"))
458     Записывает в BrushRadius значение Actions->BrushRadius
```

<a id="sym-198683"></a>

## ULidarEditorToolPaintSelection::Paint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.cpp, строка 463 · function

```
void ULidarEditorToolPaintSelection::Paint()
```

AST · строки 463–469

```
465 Если (bHasHit)
467   Вызывает FLidarPointCloudEditorHelper::SelectPointsBySphere(FSphere((FVector)HitLocation, BrushRadius), GetSelectionMode())
```

<a id="sym-198684"></a>

## ULidarEditorToolBase::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 21 · prototype

```
void ULidarEditorToolBase::Setup()
```

[Разбор связанной реализации](symbols-0199.md#sym-198629)

<a id="sym-198685"></a>

## ULidarEditorToolBase::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 22 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolBase::CreateToolActions()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-198686"></a>

## ULidarEditorToolBase::GetToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 23 · prototype

```
FText ULidarEditorToolBase::GetToolMessage() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198630)

<a id="sym-198687"></a>

## ULidarEditorToolBase::IsActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 24 · function

```
bool ULidarEditorToolBase::IsActorSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-198688"></a>

## ULidarEditorToolBuilderBase::CanBuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 36 · function

```
bool ULidarEditorToolBuilderBase::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-198689"></a>

## ULidarEditorToolBuilderBase::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 37 · function

```
UInteractiveTool * ULidarEditorToolBuilderBase::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 37–37

```
37 Возвращает NewObject<ULidarEditorToolBase>(SceneState.ToolManager)
```

<a id="sym-198690"></a>

## ULidarEditorToolClickDragBase::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 50 · prototype

```
void ULidarEditorToolClickDragBase::Setup()
```

[Разбор связанной реализации](symbols-0199.md#sym-198631)

<a id="sym-198691"></a>

## ULidarEditorToolClickDragBase::Render

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 51 · prototype

```
void ULidarEditorToolClickDragBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0199.md#sym-198632)

<a id="sym-198692"></a>

## ULidarEditorToolClickDragBase::IsActorSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 53 · function

```
bool ULidarEditorToolClickDragBase::IsActorSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-198693"></a>

## ULidarEditorToolClickDragBase::CanBeginClickDragSequence

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 56 · function

```
FInputRayHit ULidarEditorToolClickDragBase::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 56–56

```
56 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-198694"></a>

## ULidarEditorToolClickDragBase::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 57 · function

```
void ULidarEditorToolClickDragBase::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-198695"></a>

## ULidarEditorToolClickDragBase::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 58 · function

```
void ULidarEditorToolClickDragBase::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-198696"></a>

## ULidarEditorToolClickDragBase::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 59 · function

```
void ULidarEditorToolClickDragBase::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-198697"></a>

## ULidarEditorToolClickDragBase::OnTerminateDragSequence

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 60 · function

```
void ULidarEditorToolClickDragBase::OnTerminateDragSequence()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-198698"></a>

## ULidarEditorToolClickDragBase::BeginHoverSequenceHitTest

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 63 · function

```
FInputRayHit ULidarEditorToolClickDragBase::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 63–63

```
63 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-198699"></a>

## ULidarEditorToolClickDragBase::OnBeginHover

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 64 · function

```
void ULidarEditorToolClickDragBase::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-198700"></a>

## ULidarEditorToolClickDragBase::OnUpdateHover

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 65 · function

```
bool ULidarEditorToolClickDragBase::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-198701"></a>

## ULidarEditorToolClickDragBase::OnEndHover

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 66 · function

```
void ULidarEditorToolClickDragBase::OnEndHover()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-198702"></a>

## ULidarEditorToolClickDragBase::OnUpdateModifierState

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 67 · prototype

```
void ULidarEditorToolClickDragBase::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0199.md#sym-198633)

<a id="sym-198703"></a>

## ULidarEditorToolClickDragBase::SupportsNestedCancelCommand

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 70 · function

```
bool ULidarEditorToolClickDragBase::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-198704"></a>

## ULidarEditorToolClickDragBase::CanCurrentlyNestedCancel

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 71 · function

```
bool ULidarEditorToolClickDragBase::CanCurrentlyNestedCancel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-198705"></a>

## ULidarEditorToolClickDragBase::ExecuteNestedCancelCommand

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 72 · function

```
bool ULidarEditorToolClickDragBase::ExecuteNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-198706"></a>

## ULidarToolActionsAlign::AlignAroundWorldOrigin

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 102 · prototype

```
void ULidarToolActionsAlign::AlignAroundWorldOrigin()
```

[Разбор связанной реализации](symbols-0199.md#sym-198634)

<a id="sym-198707"></a>

## ULidarToolActionsAlign::AlignAroundOriginalCoordinates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 105 · prototype

```
void ULidarToolActionsAlign::AlignAroundOriginalCoordinates()
```

[Разбор связанной реализации](symbols-0199.md#sym-198635)

<a id="sym-198708"></a>

## ULidarToolActionsAlign::ResetAlignment

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 108 · prototype

```
void ULidarToolActionsAlign::ResetAlignment()
```

[Разбор связанной реализации](symbols-0199.md#sym-198636)

<a id="sym-198709"></a>

## ULidarEditorToolAlign::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 116 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolAlign::CreateToolActions()
```

AST · строки 116–116

```
116 Возвращает NewObject<ULidarToolActionsAlign>(this)
```

<a id="sym-198710"></a>

## ULidarEditorToolBuilderAlign::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 124 · function

```
UInteractiveTool * ULidarEditorToolBuilderAlign::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 124–124

```
124 Возвращает NewObject<ULidarEditorToolAlign>(SceneState.ToolManager)
```

<a id="sym-198711"></a>

## ULidarToolActionsMerge::MergeActors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 137 · prototype

```
void ULidarToolActionsMerge::MergeActors()
```

[Разбор связанной реализации](symbols-0199.md#sym-198637)

<a id="sym-198712"></a>

## ULidarToolActionsMerge::MergeData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 140 · prototype

```
void ULidarToolActionsMerge::MergeData()
```

[Разбор связанной реализации](symbols-0199.md#sym-198638)

<a id="sym-198713"></a>

## ULidarEditorToolMerge::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 148 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolMerge::CreateToolActions()
```

AST · строки 148–148

```
148 Возвращает NewObject<ULidarToolActionsMerge>(this)
```

<a id="sym-198714"></a>

## ULidarEditorToolBuilderMerge::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 156 · function

```
UInteractiveTool * ULidarEditorToolBuilderMerge::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 156–156

```
156 Возвращает NewObject<ULidarEditorToolMerge>(SceneState.ToolManager)
```

<a id="sym-198715"></a>

## ULidarToolActionsCollision::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 169 · prototype

```
void ULidarToolActionsCollision::BuildCollision()
```

[Разбор связанной реализации](symbols-0199.md#sym-198639)

<a id="sym-198716"></a>

## ULidarToolActionsCollision::RemoveCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 172 · prototype

```
void ULidarToolActionsCollision::RemoveCollision()
```

[Разбор связанной реализации](symbols-0199.md#sym-198640)

<a id="sym-198717"></a>

## ULidarEditorToolCollision::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 180 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolCollision::CreateToolActions()
```

AST · строки 180–180

```
180 Возвращает NewObject<ULidarToolActionsCollision>(this)
```

<a id="sym-198718"></a>

## ULidarEditorToolBuilderCollision::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 188 · function

```
UInteractiveTool * ULidarEditorToolBuilderCollision::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 188–188

```
188 Возвращает NewObject<ULidarEditorToolCollision>(SceneState.ToolManager)
```

<a id="sym-198719"></a>

## ULidarToolActionsMeshing::BuildStaticMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 209 · prototype

```
void ULidarToolActionsMeshing::BuildStaticMesh()
```

[Разбор связанной реализации](symbols-0199.md#sym-198641)

<a id="sym-198720"></a>

## ULidarEditorToolMeshing::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 217 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolMeshing::CreateToolActions()
```

AST · строки 217–217

```
217 Возвращает NewObject<ULidarToolActionsMeshing>(this)
```

<a id="sym-198721"></a>

## ULidarEditorToolBuilderMeshing::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 225 · function

```
UInteractiveTool * ULidarEditorToolBuilderMeshing::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 225–225

```
225 Возвращает NewObject<ULidarEditorToolMeshing>(SceneState.ToolManager)
```

<a id="sym-198722"></a>

## ULidarToolActionsNormals::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 247 · prototype

```
void ULidarToolActionsNormals::CalculateNormals()
```

[Разбор связанной реализации](symbols-0199.md#sym-198642)

<a id="sym-198723"></a>

## ULidarEditorToolNormals::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 255 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolNormals::CreateToolActions()
```

AST · строки 255–255

```
255 Возвращает NewObject<ULidarToolActionsNormals>(this)
```

<a id="sym-198724"></a>

## ULidarEditorToolBuilderNormals::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 263 · function

```
UInteractiveTool * ULidarEditorToolBuilderNormals::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 263–263

```
263 Возвращает NewObject<ULidarEditorToolNormals>(SceneState.ToolManager)
```

<a id="sym-198725"></a>

## ULidarToolActionsSelection::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 273 · prototype

```
void ULidarToolActionsSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198651)

<a id="sym-198726"></a>

## ULidarToolActionsSelection::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 276 · prototype

```
void ULidarToolActionsSelection::InvertSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198650)

<a id="sym-198727"></a>

## ULidarToolActionsSelection::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 279 · prototype

```
void ULidarToolActionsSelection::DeleteSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198649)

<a id="sym-198728"></a>

## ULidarToolActionsSelection::DeleteHidden

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 282 · prototype

```
void ULidarToolActionsSelection::DeleteHidden()
```

[Разбор связанной реализации](symbols-0199.md#sym-198645)

<a id="sym-198729"></a>

## ULidarToolActionsSelection::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 285 · prototype

```
void ULidarToolActionsSelection::HideSelected()
```

[Разбор связанной реализации](symbols-0199.md#sym-198643)

<a id="sym-198730"></a>

## ULidarToolActionsSelection::ResetVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 288 · prototype

```
void ULidarToolActionsSelection::ResetVisibility()
```

[Разбор связанной реализации](symbols-0199.md#sym-198644)

<a id="sym-198731"></a>

## ULidarToolActionsSelection::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 303 · prototype

```
void ULidarToolActionsSelection::CalculateNormals()
```

[Разбор связанной реализации](symbols-0199.md#sym-198648)

<a id="sym-198732"></a>

## ULidarToolActionsSelection::Extract

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 306 · prototype

```
void ULidarToolActionsSelection::Extract()
```

[Разбор связанной реализации](symbols-0199.md#sym-198646)

<a id="sym-198733"></a>

## ULidarToolActionsSelection::ExtractAsCopy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 309 · prototype

```
void ULidarToolActionsSelection::ExtractAsCopy()
```

[Разбор связанной реализации](symbols-0199.md#sym-198647)

<a id="sym-198734"></a>

## ULidarToolActionsSelection::BuildStaticMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 323 · prototype

```
void ULidarToolActionsSelection::BuildStaticMesh()
```

[Разбор связанной реализации](symbols-0199.md#sym-198652)

<a id="sym-198735"></a>

## ULidarEditorToolSelectionBase::DrawHUD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 331 · prototype

```
void ULidarEditorToolSelectionBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0199.md#sym-198653)

<a id="sym-198736"></a>

## ULidarEditorToolSelectionBase::GetSelectionConvexVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 332 · prototype

```
TArray<FConvexVolume> ULidarEditorToolSelectionBase::GetSelectionConvexVolumes()
```

[Разбор связанной реализации](symbols-0199.md#sym-198654)

<a id="sym-198737"></a>

## ULidarEditorToolSelectionBase::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 333 · prototype

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolSelectionBase::CreateToolActions()
```

[Разбор связанной реализации](symbols-0199.md#sym-198655)

<a id="sym-198738"></a>

## ULidarEditorToolSelectionBase::OnUpdateHover

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 334 · prototype

```
bool ULidarEditorToolSelectionBase::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198656)

<a id="sym-198739"></a>

## ULidarEditorToolSelectionBase::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 335 · prototype

```
void ULidarEditorToolSelectionBase::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198657)

<a id="sym-198740"></a>

## ULidarEditorToolSelectionBase::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 336 · prototype

```
void ULidarEditorToolSelectionBase::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198659)

<a id="sym-198741"></a>

## ULidarEditorToolSelectionBase::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 337 · prototype

```
void ULidarEditorToolSelectionBase::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198658)

<a id="sym-198742"></a>

## ULidarEditorToolSelectionBase::OnTerminateDragSequence

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 338 · prototype

```
void ULidarEditorToolSelectionBase::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0199.md#sym-198660)

<a id="sym-198743"></a>

## ULidarEditorToolSelectionBase::ExecuteNestedCancelCommand

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 339 · prototype

```
bool ULidarEditorToolSelectionBase::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0199.md#sym-198661)

<a id="sym-198744"></a>

## ULidarEditorToolSelectionBase::GetToolMessage

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 340 · prototype

```
FText ULidarEditorToolSelectionBase::GetToolMessage() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198662)

<a id="sym-198745"></a>

## ULidarEditorToolSelectionBase::GetHUDColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 341 · prototype

```
FLinearColor ULidarEditorToolSelectionBase::GetHUDColor()
```

[Разбор связанной реализации](symbols-0199.md#sym-198663)

<a id="sym-198746"></a>

## ULidarEditorToolSelectionBase::FinalizeSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 342 · prototype

```
void ULidarEditorToolSelectionBase::FinalizeSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198664)

<a id="sym-198747"></a>

## ULidarEditorToolSelectionBase::PostCurrentMousePosChanged

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 344 · function

```
void ULidarEditorToolSelectionBase::PostCurrentMousePosChanged()
```

AST · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-198748"></a>

## ULidarEditorToolSelectionBase::GetSelectionMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 345 · prototype

```
ELidarPointCloudSelectionMode ULidarEditorToolSelectionBase::GetSelectionMode() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198665)

<a id="sym-198749"></a>

## ULidarEditorToolBoxSelection::GetSelectionConvexVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 358 · prototype

```
TArray<FConvexVolume> ULidarEditorToolBoxSelection::GetSelectionConvexVolumes()
```

[Разбор связанной реализации](symbols-0199.md#sym-198666)

<a id="sym-198750"></a>

## ULidarEditorToolBoxSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 359 · prototype

```
void ULidarEditorToolBoxSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198667)

<a id="sym-198751"></a>

## ULidarEditorToolBoxSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 360 · prototype

```
void ULidarEditorToolBoxSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198668)

<a id="sym-198752"></a>

## ULidarEditorToolBoxSelection::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 361 · prototype

```
void ULidarEditorToolBoxSelection::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198669)

<a id="sym-198753"></a>

## ULidarEditorToolBuilderBoxSelection::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 369 · function

```
UInteractiveTool * ULidarEditorToolBuilderBoxSelection::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 369–369

```
369 Возвращает NewObject<ULidarEditorToolBoxSelection>(SceneState.ToolManager)
```

<a id="sym-198754"></a>

## ULidarEditorToolPolygonalSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 377 · prototype

```
void ULidarEditorToolPolygonalSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198670)

<a id="sym-198755"></a>

## ULidarEditorToolPolygonalSelection::GetHUDColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 378 · prototype

```
FLinearColor ULidarEditorToolPolygonalSelection::GetHUDColor()
```

[Разбор связанной реализации](symbols-0199.md#sym-198671)

<a id="sym-198756"></a>

## ULidarEditorToolPolygonalSelection::PostCurrentMousePosChanged

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 379 · prototype

```
void ULidarEditorToolPolygonalSelection::PostCurrentMousePosChanged()
```

[Разбор связанной реализации](symbols-0199.md#sym-198672)

<a id="sym-198757"></a>

## ULidarEditorToolPolygonalSelection::IsWithinSnap

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 382 · prototype

```
bool ULidarEditorToolPolygonalSelection::IsWithinSnap()
```

[Разбор связанной реализации](symbols-0199.md#sym-198673)

<a id="sym-198758"></a>

## ULidarEditorToolBuilderPolygonalSelection::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 390 · function

```
UInteractiveTool * ULidarEditorToolBuilderPolygonalSelection::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 390–390

```
390 Возвращает NewObject<ULidarEditorToolPolygonalSelection>(SceneState.ToolManager)
```

<a id="sym-198759"></a>

## ULidarEditorToolLassoSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 398 · prototype

```
void ULidarEditorToolLassoSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198674)

<a id="sym-198760"></a>

## ULidarEditorToolLassoSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 399 · prototype

```
void ULidarEditorToolLassoSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198675)

<a id="sym-198761"></a>

## ULidarEditorToolLassoSelection::OnClickRelease

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 400 · prototype

```
void ULidarEditorToolLassoSelection::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198676)

<a id="sym-198762"></a>

## ULidarEditorToolBuilderLassoSelection::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 408 · function

```
UInteractiveTool * ULidarEditorToolBuilderLassoSelection::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 408–408

```
408 Возвращает NewObject<ULidarEditorToolLassoSelection>(SceneState.ToolManager)
```

<a id="sym-198763"></a>

## ULidarEditorToolPaintSelection::Setup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 426 · prototype

```
void ULidarEditorToolPaintSelection::Setup()
```

[Разбор связанной реализации](symbols-0199.md#sym-198677)

<a id="sym-198764"></a>

## ULidarEditorToolPaintSelection::DrawHUD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 427 · function

```
void ULidarEditorToolPaintSelection::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-198765"></a>

## ULidarEditorToolPaintSelection::Render

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 428 · prototype

```
void ULidarEditorToolPaintSelection::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0199.md#sym-198678)

<a id="sym-198766"></a>

## ULidarEditorToolPaintSelection::PostCurrentMousePosChanged

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 429 · prototype

```
void ULidarEditorToolPaintSelection::PostCurrentMousePosChanged()
```

[Разбор связанной реализации](symbols-0199.md#sym-198679)

<a id="sym-198767"></a>

## ULidarEditorToolPaintSelection::OnClickPress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 430 · prototype

```
void ULidarEditorToolPaintSelection::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198680)

<a id="sym-198768"></a>

## ULidarEditorToolPaintSelection::OnClickDrag

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 431 · prototype

```
void ULidarEditorToolPaintSelection::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0199.md#sym-198681)

<a id="sym-198769"></a>

## ULidarEditorToolPaintSelection::CreateToolActions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 432 · function

```
TObjectPtr<UInteractiveToolPropertySet> ULidarEditorToolPaintSelection::CreateToolActions()
```

AST · строки 432–432

```
432 Возвращает NewObject<ULidarToolActionsPaintSelection>(this)
```

<a id="sym-198770"></a>

## ULidarEditorToolPaintSelection::OnPropertyModified

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 433 · prototype

```
void ULidarEditorToolPaintSelection::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0199.md#sym-198682)

<a id="sym-198771"></a>

## ULidarEditorToolPaintSelection::Paint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 436 · prototype

```
void ULidarEditorToolPaintSelection::Paint()
```

[Разбор связанной реализации](symbols-0199.md#sym-198683)

<a id="sym-198772"></a>

## ULidarEditorToolBuilderPaintSelection::BuildTool

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorTools.h, строка 452 · function

```
UInteractiveTool * ULidarEditorToolBuilderPaintSelection::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 452–452

```
452 Возвращает NewObject<ULidarEditorToolPaintSelection>(SceneState.ToolManager)
```

<a id="sym-198773"></a>

## SPointCloudEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 21 · function

```
SPointCloudEditorViewportToolbar::SLATE_BEGIN_ARGS(SPointCloudEditorViewportToolbar)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-198774"></a>

## SPointCloudEditorViewportToolbar::SLATE_END_ARGS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 22 · function

```
SPointCloudEditorViewportToolbar::SLATE_END_ARGS()
```

Границы Ctags · строки 22–27

```
26 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-198775"></a>

## SPointCloudEditorViewportToolbar::GenerateShowMenu

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 30 · function

```
TSharedRef<SWidget> SPointCloudEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 30–48

```
32 Вызывает GetInfoProvider().OnFloatingButtonClicked()
34 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
36 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
37 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
39 Объявляет — const FLidarPointCloudEditorCommands& Commands = FLidarPointCloudEditorCommands::Get();
41 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowGrid)
42 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowBounds)
43 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowCollision)
44 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.SetShowNodes)
47 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-198776"></a>

## SLidarPointCloudEditorViewport::Construct

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 55 · function

```
void SLidarPointCloudEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 55–86

```
57 Записывает в PointCloudEditorPtr значение InArgs._PointCloudEditor
59 Записывает в PointCloud значение InArgs._ObjectToEdit
61 Записывает в CurrentViewMode значение VMI_Lit
63 Записывает в PreviewCloudComponent значение NewObject<ULidarPointCloudComponent>()
65 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
67 Объявляет — FComponentReregisterContext ReregisterContext(PreviewCloudComponent);
69 Вызывает PreviewScene.AddComponent(PreviewCloudComponent, FTransform::Identity)
71 Вызывает SetPreviewCloud(PointCloud)
73 Операция — ViewportOverlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 35.0f)) [ SAssignNew(OverlayTextBackground, SBorder) .BorderBackgroundColor(FSlateColor(FLinearColor(0,0,0,0))) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .Padding(FMargin(10.0f)) [ SAssignNew(OverlayTextVerticalBox, SVerticalBox) ] ]
```

<a id="sym-198777"></a>

## SLidarPointCloudEditorViewport::SLidarPointCloudEditorViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 88 · function

```
SLidarPointCloudEditorViewport::SLidarPointCloudEditorViewport()
```

AST · строки 88–91

```
89 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues())
90 Пустое тело функции.
```

<a id="sym-198778"></a>

## SLidarPointCloudEditorViewport::~SLidarPointCloudEditorViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 93 · function

```
SLidarPointCloudEditorViewport::~SLidarPointCloudEditorViewport()
```

AST · строки 93–101

```
95 Если (PreviewCloudComponent)
97   Вызывает PreviewScene.RemoveComponent(PreviewCloudComponent)
98   Вызывает PreviewCloudComponent->SetPointCloud(nullptr)
99   Записывает в PreviewCloudComponent значение nullptr
```

<a id="sym-198779"></a>

## SLidarPointCloudEditorViewport::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 103 · function

```
void SLidarPointCloudEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 103–107

```
105 Вызывает Collector.AddReferencedObject(PreviewCloudComponent)
106 Вызывает Collector.AddReferencedObject(PointCloud)
```

<a id="sym-198780"></a>

## SLidarPointCloudEditorViewport::RefreshViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 109 · function

```
void SLidarPointCloudEditorViewport::RefreshViewport()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–113

```
112 Вызывает SceneViewport->Invalidate()
```

<a id="sym-198781"></a>

## SLidarPointCloudEditorViewport::ResetCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 115 · function

```
void SLidarPointCloudEditorViewport::ResetCamera()
```

AST · строки 115–121

```
117 Если (FLidarPointCloudEditorViewportClient* EditorViewportClientRawPtr = EditorViewportClient.Get())
119   Вызывает EditorViewportClientRawPtr->ResetCamera()
```

<a id="sym-198782"></a>

## SLidarPointCloudEditorViewport::SetPreviewCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 123 · function

```
void SLidarPointCloudEditorViewport::SetPreviewCloud(ULidarPointCloud * InPointCloud)
```

AST · строки 123–131

```
126 Вызывает PreviewCloudComponent->SetPointCloud(InPointCloud)
127 Записывает в PreviewCloudComponent->OwningViewportClient значение TWeakPtr<FViewportClient>(EditorViewportClient)
128 Вызывает PreviewCloudComponent->MarkRenderStateDirty()
130 Вызывает ResetCamera()
```

<a id="sym-198783"></a>

## SLidarPointCloudEditorViewport::PopulateOverlayText

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 133 · function

```
void SLidarPointCloudEditorViewport::PopulateOverlayText(const TArray<FOverlayTextItem> & TextItems)
```

AST · строки 133–148

```
135 Вызывает OverlayTextVerticalBox->ClearChildren()
137 Перебор — for (const FOverlayTextItem& TextItem : TextItems)
139   Операция — OverlayTextVerticalBox->AddSlot() [ SNew(STextBlock) .Text(TextItem.Text) .TextStyle(FAppStyle::Get(), TextItem.Style) ]
147 Вызывает OverlayTextBackground->SetBorderBackgroundColor(FSlateColor(FLinearColor(0, 0, 0, TextItems.Num() > 0 ? 0.45f : 0)))
```

<a id="sym-198784"></a>

## SLidarPointCloudEditorViewport::IsVisible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 150 · function

```
bool SLidarPointCloudEditorViewport::IsVisible() const
```

AST · строки 150–153

```
152 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground())
```

<a id="sym-198785"></a>

## SLidarPointCloudEditorViewport::MakeEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 155 · function

```
TSharedRef<FEditorViewportClient> SLidarPointCloudEditorViewport::MakeEditorViewportClient()
```

AST · строки 155–165

```
157 Записывает в EditorViewportClient значение MakeShareable(new FLidarPointCloudEditorViewportClient(PointCloudEditorPtr, SharedThis(this), &PreviewScene, PreviewCloudComponent))
159 Записывает в EditorViewportClient->bSetListenerPosition значение false
161 Вызывает EditorViewportClient->SetRealtime(true)
162 Вызывает EditorViewportClient->VisibilityDelegate.BindSP(this, &SLidarPointCloudEditorViewport::IsVisible)
164 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-198786"></a>

## SLidarPointCloudEditorViewport::BuildViewportToolbar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 167 · function

```
TSharedPtr<SWidget> SLidarPointCloudEditorViewport::BuildViewportToolbar()
```

AST · строки 167–170

```
169 Возвращает SNew(SPointCloudEditorViewportToolbar, SharedThis(this))
```

<a id="sym-198787"></a>

## SLidarPointCloudEditorViewport::BindCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 172 · function

```
void SLidarPointCloudEditorViewport::BindCommands()
```

AST · строки 172–207

```
174 Вызывает SEditorViewport::BindCommands()
176 Объявляет — const FLidarPointCloudEditorCommands& Commands = FLidarPointCloudEditorCommands::Get();
178 Объявляет — TSharedRef<FLidarPointCloudEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
180 Вызывает CommandList->MapAction( Commands.ResetCamera, FExecuteAction::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::ResetCamera))
184 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::SetShowGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::IsSetShowGridChecked))
190 Вызывает CommandList->MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::ToggleShowBounds), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::IsSetShowBoundsChecked))
196 Вызывает CommandList->MapAction( Commands.SetShowCollision, FExecuteAction::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::SetShowCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::IsSetShowCollisionChecked))
202 Вызывает CommandList->MapAction( Commands.SetShowNodes, FExecuteAction::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::ToggleShowNodes), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FLidarPointCloudEditorViewportClient::IsSetShowNodesChecked))
```

<a id="sym-198788"></a>

## SLidarPointCloudEditorViewport::OnFocusViewportToSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.cpp, строка 209 · function

```
void SLidarPointCloudEditorViewport::OnFocusViewportToSelection()
```

AST · строки 209–215

```
211 Если (PreviewCloudComponent)
213   Вызывает EditorViewportClient->FocusViewportOnBox(PreviewCloudComponent->Bounds.GetBox())
```

<a id="sym-198789"></a>

## SLidarPointCloudEditorViewport::SLATE_BEGIN_ARGS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 25 · function

```
SLidarPointCloudEditorViewport::SLATE_BEGIN_ARGS(SLidarPointCloudEditorViewport)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-198790"></a>

## SLidarPointCloudEditorViewport::SLATE_ARGUMENT

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 26 · prototype

```
SLidarPointCloudEditorViewport::SLATE_ARGUMENT(TWeakPtr<FLidarPointCloudEditor>,PointCloudEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-198791"></a>

## SLidarPointCloudEditorViewport::SLidarPointCloudEditorViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 31 · prototype

```
SLidarPointCloudEditorViewport::SLidarPointCloudEditorViewport()
```

[Разбор связанной реализации](symbols-0199.md#sym-198777)

<a id="sym-198792"></a>

## SLidarPointCloudEditorViewport::~SLidarPointCloudEditorViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 32 · prototype

```
SLidarPointCloudEditorViewport::~SLidarPointCloudEditorViewport()
```

[Разбор связанной реализации](symbols-0199.md#sym-198778)

<a id="sym-198793"></a>

## SLidarPointCloudEditorViewport::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 35 · prototype

```
void SLidarPointCloudEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0199.md#sym-198779)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-198794"></a>

## SLidarPointCloudEditorViewport::GetReferencerName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 36 · function

```
FString SLidarPointCloudEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SLidarPointCloudEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("SLidarPointCloudEditorViewport")
```

<a id="sym-198795"></a>

## SLidarPointCloudEditorViewport::RefreshViewport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 42 · prototype

```
void SLidarPointCloudEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0199.md#sym-198780)

<a id="sym-198796"></a>

## SLidarPointCloudEditorViewport::ResetCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 44 · prototype

```
void SLidarPointCloudEditorViewport::ResetCamera()
```

[Разбор связанной реализации](symbols-0199.md#sym-198781)

<a id="sym-198797"></a>

## SLidarPointCloudEditorViewport::SetPreviewCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 54 · prototype

```
void SLidarPointCloudEditorViewport::SetPreviewCloud(ULidarPointCloud * InPointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198782)

Комментарий исходника

```
Sets up the point cloud that the Point Cloud editor is viewing.

@param	InPointCloud		The point cloud being viewed in the editor.
```

<a id="sym-198798"></a>

## SLidarPointCloudEditorViewport::SetParentTab

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 57 · function

```
void SLidarPointCloudEditorViewport::SetParentTab(TSharedRef<SDockTab> InParentTab)
```

Выполняет присваивание ParentTab из InParentTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в ParentTab значение InParentTab
```

<a id="sym-198799"></a>

## SLidarPointCloudEditorViewport::FOverlayTextItem::FOverlayTextItem

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 62 · function

```
SLidarPointCloudEditorViewport::FOverlayTextItem::FOverlayTextItem(const FText & InText,const FName & InStyle="TextBlock.ShadowedText")
```

AST · строки 62–64

```
63 Инициализирует — : Text(InText), Style(InStyle)
64 Пустое тело функции.
```

<a id="sym-198800"></a>

## SLidarPointCloudEditorViewport::PopulateOverlayText

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 71 · prototype

```
void SLidarPointCloudEditorViewport::PopulateOverlayText(const TArray<FOverlayTextItem> & TextItems)
```

[Разбор связанной реализации](symbols-0199.md#sym-198783)

Комментарий исходника

```
Specifies an array of text items which will be added to the viewport overlay
```

<a id="sym-198801"></a>

## SLidarPointCloudEditorViewport::GetViewportWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 74 · function

```
TSharedRef<class SEditorViewport> SLidarPointCloudEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает SharedThis(this)
```

<a id="sym-198802"></a>

## SLidarPointCloudEditorViewport::GetExtenders

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 75 · function

```
TSharedPtr<FExtender> SLidarPointCloudEditorViewport::GetExtenders() const
```

AST · строки 75–75

```
75 Возвращает TSharedPtr<FExtender>(MakeShareable(new FExtender))
```

<a id="sym-198803"></a>

## SLidarPointCloudEditorViewport::OnFloatingButtonClicked

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 76 · function

```
void SLidarPointCloudEditorViewport::OnFloatingButtonClicked()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-198804"></a>

## SLidarPointCloudEditorViewport::GetEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 79 · function

```
TSharedPtr<FLidarPointCloudEditorViewportClient> SLidarPointCloudEditorViewport::GetEditorViewportClient()
```

AST · строки 79–79

```
79 Возвращает EditorViewportClient
```

<a id="sym-198805"></a>

## SLidarPointCloudEditorViewport::MakeEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 83 · prototype

```
TSharedRef<FEditorViewportClient> SLidarPointCloudEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0199.md#sym-198785)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-198806"></a>

## SLidarPointCloudEditorViewport::OnGetViewportContentVisibility

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 84 · function

```
EVisibility SLidarPointCloudEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 84–84

```
84 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-198807"></a>

## SLidarPointCloudEditorViewport::BindCommands

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 85 · prototype

```
void SLidarPointCloudEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0199.md#sym-198787)

<a id="sym-198808"></a>

## SLidarPointCloudEditorViewport::OnFocusViewportToSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 86 · prototype

```
void SLidarPointCloudEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0199.md#sym-198788)

<a id="sym-198809"></a>

## SLidarPointCloudEditorViewport::BuildViewportToolbar

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 87 · prototype

```
TSharedPtr<SWidget> SLidarPointCloudEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0199.md#sym-198786)

<a id="sym-198810"></a>

## SLidarPointCloudEditorViewport::IsVisible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewport.h, строка 91 · prototype

```
bool SLidarPointCloudEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198784)

Комментарий исходника

```
Determines the visibility of the viewport.
```

<a id="sym-198811"></a>

## FLidarPointCloudEditorViewportClient::FLidarPointCloudEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 34 · function

```
FLidarPointCloudEditorViewportClient::FLidarPointCloudEditorViewportClient(TWeakPtr<FLidarPointCloudEditor> InPointCloudEditor,const TSharedRef<SLidarPointCloudEditorViewport> & InPointCloudEditorViewport,FPreviewScene * InPreviewScene,ULidarPointCloudComponent * InPreviewPointCloudComponent)
```

AST · строки 34–61

```
35 Инициализирует — : FEditorViewportClient(nullptr, InPreviewScene, StaticCastSharedRef<SEditorViewport>(InPointCloudEditorViewport)) , PointCloudComponent(InPreviewPointCloudComponent) , PointCloudEditorPtr(InPointCloudEditor) , PointCloudEditorViewportPtr(InPointCloudEditorViewport)
41 Записывает в DrawHelper.bDrawPivot значение false
42 Записывает в DrawHelper.bDrawWorldBox значение false
43 Записывает в DrawHelper.bDrawKillZ значение false
44 Записывает в DrawHelper.bDrawGrid значение true
45 Записывает в DrawHelper.GridColorAxis значение FColor(160, 160, 160)
46 Записывает в DrawHelper.GridColorMajor значение FColor(144, 144, 144)
47 Записывает в DrawHelper.GridColorMinor значение FColor(128, 128, 128)
48 Записывает в DrawHelper.PerspectiveGridSize значение UE::Lidar::Private::Editor::GridSize
49 Записывает в DrawHelper.NumCells значение DrawHelper.PerspectiveGridSize / (UE::Lidar::Private::Editor::CellSize * 2)
51 Вызывает SetViewMode(VMI_Unlit)
53 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
54 Вызывает EngineShowFlags.SetSnap(0)
55 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
56 Вызывает OverrideNearClipPlane(1.0f)
57 Записывает в bUsingOrbitCamera значение true
60 Вызывает SetAdvancedShowFlagsForScene(UAssetViewerSettings::Get()->Profiles[GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex].bPostProcessingEnabled)
```

<a id="sym-198812"></a>

## FLidarPointCloudEditorViewportClient::~FLidarPointCloudEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 63 · function

```
FLidarPointCloudEditorViewportClient::~FLidarPointCloudEditorViewportClient()
```

AST · строки 63–66

```
65 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().RemoveAll(this)
```

<a id="sym-198813"></a>

## FLidarPointCloudEditorViewportClient::DrawCanvas

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 68 · function

```
void FLidarPointCloudEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 68–92

```
70 Объявляет — TArray<SLidarPointCloudEditorViewport::FOverlayTextItem> TextItems;
72 Если (TSharedPtr<FLidarPointCloudEditor> Editor = PointCloudEditorPtr.Pin())
74   Если (const ULidarPointCloud* PC = Editor->GetPointCloudBeingEdited())
76     Объявляет — const FIntVector BoundingSize(PC->GetBounds().GetSize());
78     Операция — #define AS_NUM(Val) FText::AsNumber(Val, &FNumberFormattingOptions::DefaultWithGrouping())
79     Вызывает TextItems.Emplace(FText::Format(LOCTEXT("PointCount", "Point Count: {0}"), AS_NUM(PC->GetNumPoints())))
80     Вызывает TextItems.Emplace(FText::Format(LOCTEXT("NodeCount", "Node Count: {0}"), AS_NUM(PC->GetNumNodes())))
81     Вызывает TextItems.Emplace(FText::Format(LOCTEXT("Bounds", "Bounds: {0} x {1} x {2}"), AS_NUM(BoundingSize.X), AS_NUM(BoundingSize.Y), AS_NUM(BoundingSize.Z)))
82     Вызывает TextItems.Emplace(FText::Format(LOCTEXT("Collider", "Collider: {0} poly"), AS_NUM(PC->GetColliderPolys())))
83     Вызывает TextItems.Emplace(FText::Format(LOCTEXT("DataSize", "Data Size: {0} MB"), AS_NUM(PC->GetDataSize())))
84     Операция — #undef AS_NUM
88 Если (TSharedPtr<SLidarPointCloudEditorViewport> PointCloudEditorViewport = PointCloudEditorViewportPtr.Pin())
90   Вызывает PointCloudEditorViewport->PopulateOverlayText(TextItems)
```

<a id="sym-198814"></a>

## FLidarPointCloudEditorViewportClient::ShouldOrbitCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 94 · function

```
bool FLidarPointCloudEditorViewportClient::ShouldOrbitCamera() const
```

AST · строки 94–97

```
96 Возвращает GetDefault<ULevelEditorViewportSettings>()->bUseUE3OrbitControls || FEditorViewportClient::ShouldOrbitCamera()
```

<a id="sym-198815"></a>

## FLidarPointCloudEditorViewportClient::PerspectiveCameraMoved

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 99 · function

```
void FLidarPointCloudEditorViewportClient::PerspectiveCameraMoved()
```

AST · строки 99–112

```
101 Вызывает FEditorViewportClient::PerspectiveCameraMoved()
106 Если (GetViewTransform().IsPlaying())
108   Завершает вызов без значения
111 Вызывает ToggleOrbitCamera(bUsingOrbitCamera)
```

<a id="sym-198816"></a>

## FLidarPointCloudEditorViewportClient::SetAdvancedShowFlagsForScene

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 114 · function

```
void FLidarPointCloudEditorViewportClient::SetAdvancedShowFlagsForScene(const bool bAdvancedShowFlags)
```

AST · строки 114–124

```
116 Если (bAdvancedShowFlags)
118   Вызывает EngineShowFlags.EnableAdvancedFeatures()
120 Иначе
122   Вызывает EngineShowFlags.DisableAdvancedFeatures()
```

<a id="sym-198817"></a>

## FLidarPointCloudEditorViewportClient::ResetCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 126 · function

```
void FLidarPointCloudEditorViewportClient::ResetCamera()
```

AST · строки 126–133

```
128 Если (ULidarPointCloudComponent* PointCloudComponentRawPtr = PointCloudComponent.Get())
130   Вызывает FocusViewportOnBox(PointCloudComponentRawPtr->Bounds.GetBox())
131   Вызывает Invalidate()
```

<a id="sym-198818"></a>

## FLidarPointCloudEditorViewportClient::ToggleShowNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 135 · function

```
void FLidarPointCloudEditorViewportClient::ToggleShowNodes()
```

AST · строки 135–142

```
137 Если (ULidarPointCloudComponent* PointCloudComponentRawPtr = PointCloudComponent.Get())
139   Записывает в PointCloudComponentRawPtr->bDrawNodeBounds значение !PointCloudComponentRawPtr->bDrawNodeBounds
140   Вызывает Invalidate()
```

<a id="sym-198819"></a>

## FLidarPointCloudEditorViewportClient::IsSetShowNodesChecked

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.cpp, строка 144 · function

```
bool FLidarPointCloudEditorViewportClient::IsSetShowNodesChecked() const
```

AST · строки 144–152

```
146 Если (ULidarPointCloudComponent* PointCloudComponentRawPtr = PointCloudComponent.Get())
148   Возвращает PointCloudComponentRawPtr->bDrawNodeBounds
151 Возвращает false
```

<a id="sym-198820"></a>

## FLidarPointCloudEditorViewportClient::FLidarPointCloudEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 23 · prototype

```
FLidarPointCloudEditorViewportClient::FLidarPointCloudEditorViewportClient(TWeakPtr<FLidarPointCloudEditor> InPointCloudEditor,const TSharedRef<SLidarPointCloudEditorViewport> & InPointCloudEditorViewport,FPreviewScene * InPreviewScene,ULidarPointCloudComponent * InPreviewPointCloudComponent)
```

[Разбор связанной реализации](symbols-0199.md#sym-198811)

<a id="sym-198821"></a>

## FLidarPointCloudEditorViewportClient::~FLidarPointCloudEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 24 · prototype

```
FLidarPointCloudEditorViewportClient::~FLidarPointCloudEditorViewportClient()
```

[Разбор связанной реализации](symbols-0199.md#sym-198812)

<a id="sym-198822"></a>

## FLidarPointCloudEditorViewportClient::DrawCanvas

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 27 · prototype

```
void FLidarPointCloudEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0199.md#sym-198813)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-198823"></a>

## FLidarPointCloudEditorViewportClient::InputWidgetDelta

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 28 · function

```
bool FLidarPointCloudEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-198824"></a>

## FLidarPointCloudEditorViewportClient::TrackingStarted

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 29 · function

```
void FLidarPointCloudEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-198825"></a>

## FLidarPointCloudEditorViewportClient::TrackingStopped

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 30 · function

```
void FLidarPointCloudEditorViewportClient::TrackingStopped()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-198826"></a>

## FLidarPointCloudEditorViewportClient::GetWidgetMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 31 · function

```
UE::Widget::EWidgetMode FLidarPointCloudEditorViewportClient::GetWidgetMode() const
```

AST · строки 31–31

```
31 Возвращает UE::Widget::WM_None
```

<a id="sym-198827"></a>

## FLidarPointCloudEditorViewportClient::SetWidgetMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 32 · function

```
void FLidarPointCloudEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-198828"></a>

## FLidarPointCloudEditorViewportClient::CanSetWidgetMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 33 · function

```
bool FLidarPointCloudEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-198829"></a>

## FLidarPointCloudEditorViewportClient::CanCycleWidgetMode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 34 · function

```
bool FLidarPointCloudEditorViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-198830"></a>

## FLidarPointCloudEditorViewportClient::GetWidgetLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 35 · function

```
FVector FLidarPointCloudEditorViewportClient::GetWidgetLocation() const
```

AST · строки 35–35

```
35 Возвращает FVector::ZeroVector
```

<a id="sym-198831"></a>

## FLidarPointCloudEditorViewportClient::GetWidgetCoordSystem

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 36 · function

```
FMatrix FLidarPointCloudEditorViewportClient::GetWidgetCoordSystem() const
```

AST · строки 36–36

```
36 Возвращает FMatrix::Identity
```

<a id="sym-198832"></a>

## FLidarPointCloudEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 37 · function

```
ECoordSystem FLidarPointCloudEditorViewportClient::GetWidgetCoordSystemSpace() const
```

AST · строки 37–37

```
37 Возвращает COORD_Local
```

<a id="sym-198833"></a>

## FLidarPointCloudEditorViewportClient::ShouldOrbitCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 38 · prototype

```
bool FLidarPointCloudEditorViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198814)

<a id="sym-198834"></a>

## FLidarPointCloudEditorViewportClient::ResetCamera

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 40 · prototype

```
void FLidarPointCloudEditorViewportClient::ResetCamera()
```

[Разбор связанной реализации](symbols-0199.md#sym-198817)

<a id="sym-198835"></a>

## FLidarPointCloudEditorViewportClient::ToggleShowNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 43 · prototype

```
void FLidarPointCloudEditorViewportClient::ToggleShowNodes()
```

[Разбор связанной реализации](symbols-0199.md#sym-198818)

Комментарий исходника

```
Callback for toggling the nodes show flag.
```

<a id="sym-198836"></a>

## FLidarPointCloudEditorViewportClient::IsSetShowNodesChecked

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 46 · prototype

```
bool FLidarPointCloudEditorViewportClient::IsSetShowNodesChecked() const
```

[Разбор связанной реализации](symbols-0199.md#sym-198819)

Комментарий исходника

```
Callback for checking the nodes show flag.
```

<a id="sym-198837"></a>

## FLidarPointCloudEditorViewportClient::PerspectiveCameraMoved

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 50 · prototype

```
void FLidarPointCloudEditorViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-0199.md#sym-198815)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-198838"></a>

## FLidarPointCloudEditorViewportClient::SetAdvancedShowFlagsForScene

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudEditorViewportClient.h, строка 53 · prototype

```
void FLidarPointCloudEditorViewportClient::SetAdvancedShowFlagsForScene(const bool bAdvancedShowFlags)
```

[Разбор связанной реализации](symbols-0199.md#sym-198816)

Комментарий исходника

```
Used to (re)-set the viewport show flags related to post processing
```

<a id="sym-198839"></a>

## ULidarPointCloudFactory::ULidarPointCloudFactory

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 19 · function

```
ULidarPointCloudFactory::ULidarPointCloudFactory()
```

AST · строки 19–31

```
21 Записывает в bImportingAll значение false
22 Записывает в bCreateNew значение true
23 Записывает в bEditorImport значение true
24 Записывает в SupportedClass значение ULidarPointCloud::StaticClass()
26 Объявляет — TArray<FString> exts = ULidarPointCloudFileIO::GetSupportedImportExtensions();
27 Перебор — for (FString ext : exts)
29   Вызывает Formats.Add(*ext.Append(";LiDAR Point Cloud"))
```

<a id="sym-198840"></a>

## ULidarPointCloudFactory::ImportObject

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 33 · function

```
UObject * ULidarPointCloudFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & OutCanceled)
```

AST · строки 33–40

```
35 Записывает в bCreateNew значение false
36 Объявляет — UObject* NewPC = Super::ImportObject(InClass, InOuter, InName, Flags, Filename, Parms, OutCanceled);
37 Записывает в bCreateNew значение true
39 Возвращает NewPC
```

<a id="sym-198841"></a>

## ULidarPointCloudFactory::FactoryCreateFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 42 · function

```
UObject * ULidarPointCloudFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 42–81

```
44 Объявляет — UObject *OutObject = nullptr;
46 Объявляет — UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>();
47 Вызывает ImportSubsystem->OnAssetPreImport.Broadcast(this, InClass, InParent, InName, *FPaths::GetExtension(Filename))
50 Если (bImportingAll && ImportSettings.IsValid())
52   Если (!ImportSettings->IsFileCompatible(Filename))
54     Вызывает PC_WARNING("Inconsistent header information between files - batch import cancelled.")
55     Записывает в bImportingAll значение false
57   Иначе
59     Вызывает ImportSettings->SetNewFilename(Filename)
63 Если (!bImportingAll)
65   Записывает в ImportSettings значение FLidarPointCloudImportUI::ShowImportDialog(Filename, false)
66   Записывает в bImportingAll значение ImportSettings.IsValid() && ImportSettings->bImportAll
69 Если (ImportSettings.IsValid())
71   Записывает в OutObject значение ULidarPointCloud::CreateFromFile(Filename, ImportSettings->Clone(), InParent, InName, Flags)
73 Иначе
75   Записывает в bOutOperationCanceled значение true
78 Вызывает ImportSubsystem->OnAssetPostImport.Broadcast(this, OutObject)
80 Возвращает OutObject
```

<a id="sym-198842"></a>

## ULidarPointCloudFactory::FactoryCreateNew

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 83 · function

```
UObject * ULidarPointCloudFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 83–86

```
85 Возвращает NewObject<ULidarPointCloud>(InParent, InName, Flags)
```

<a id="sym-198843"></a>

## ULidarPointCloudFactory::DoesSupportClass

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 88 · function

```
bool ULidarPointCloudFactory::DoesSupportClass(UClass * Class)
```

AST · строки 88–88

```
88 Возвращает Class == ULidarPointCloud::StaticClass()
```

<a id="sym-198844"></a>

## ULidarPointCloudFactory::CanReimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 90 · function

```
bool ULidarPointCloudFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 90–99

```
92 Объявляет — ULidarPointCloud* PC = Cast<ULidarPointCloud>(Obj);
93 Если (PC)
95   Вызывает OutFilenames.Add(*PC->GetSourcePath())
96   Возвращает true
98 Возвращает false
```

<a id="sym-198845"></a>

## ULidarPointCloudFactory::SetReimportPaths

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 101 · function

```
void ULidarPointCloudFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 101–108

```
103 Объявляет — ULidarPointCloud *PC = Cast<ULidarPointCloud>(Obj);
104 Если (PC && NewReimportPaths.Num())
106   Вызывает PC->SetSourcePath(NewReimportPaths[0])
```

<a id="sym-198846"></a>

## ULidarPointCloudFactory::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.cpp, строка 110 · function

```
EReimportResult::Type ULidarPointCloudFactory::Reimport(UObject * Obj)
```

AST · строки 110–142

```
112 Объявляет — ULidarPointCloud *PC = Cast<ULidarPointCloud>(Obj);
114 Если (PC)
116   Объявляет — bool bSuccess = false;
119   Если (PC->ImportSettings.IsValid())
121     Записывает в bSuccess значение FLidarPointCloudImportUI::ShowImportDialog(PC->ImportSettings, true)
124   Иначе
124     Если (FPaths::FileExists(PC->GetSourcePath()))
126       Записывает в PC->ImportSettings значение FLidarPointCloudImportUI::ShowImportDialog(PC->GetSourcePath(), true)
127       Записывает в bSuccess значение PC->ImportSettings.IsValid()
129     Иначе
131       Вызывает PC_ERROR("Cannot reimport, source path is incorrect.")
134   Если (bSuccess)
136     Вызывает PC->Reimport(GetDefault<ULidarPointCloudSettings>()->bUseAsyncImport)
141 Возвращает EReimportResult::Cancelled
```

<a id="sym-198847"></a>

## ULidarPointCloudFactory::ULidarPointCloudFactory

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 21 · prototype

```
ULidarPointCloudFactory::ULidarPointCloudFactory()
```

[Разбор связанной реализации](symbols-0199.md#sym-198839)

<a id="sym-198848"></a>

## ULidarPointCloudFactory::ImportObject

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 24 · prototype

```
UObject * ULidarPointCloudFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & OutCanceled)
```

[Разбор связанной реализации](symbols-0199.md#sym-198840)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-198849"></a>

## ULidarPointCloudFactory::FactoryCreateFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 25 · prototype

```
UObject * ULidarPointCloudFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0199.md#sym-198841)

<a id="sym-198850"></a>

## ULidarPointCloudFactory::FactoryCreateNew

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 26 · prototype

```
UObject * ULidarPointCloudFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0199.md#sym-198842)

<a id="sym-198851"></a>

## ULidarPointCloudFactory::DoesSupportClass

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 27 · prototype

```
bool ULidarPointCloudFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0199.md#sym-198843)

<a id="sym-198852"></a>

## ULidarPointCloudFactory::FactoryCanImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 28 · function

```
bool ULidarPointCloudFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-198853"></a>

## ULidarPointCloudFactory::GetDisplayName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 29 · function

```
FText ULidarPointCloudFactory::GetDisplayName() const
```

Возвращает результат FText::FromString с аргументами "LiDAR Point Cloud". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FText::FromString("LiDAR Point Cloud")
```

<a id="sym-198854"></a>

## ULidarPointCloudFactory::CanReimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 33 · prototype

```
bool ULidarPointCloudFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0199.md#sym-198844)

Комментарий исходника

```
Begin FReimportHandler Interface
```

<a id="sym-198855"></a>

## ULidarPointCloudFactory::SetReimportPaths

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 34 · prototype

```
void ULidarPointCloudFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0199.md#sym-198845)

<a id="sym-198856"></a>

## ULidarPointCloudFactory::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudFactory.h, строка 35 · prototype

```
EReimportResult::Type ULidarPointCloudFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0199.md#sym-198846)

<a id="sym-198857"></a>

## SLidarPointCloudOptionWindow::Construct

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.cpp, строка 21 · function

```
void SLidarPointCloudOptionWindow::Construct(const FArguments & InArgs)
```

AST · строки 21–134

```
23 Объявляет — bool bIsReimport = InArgs._IsReimport;
25 Записывает в ImportUI значение InArgs._ImportUI
26 Записывает в WidgetWindow значение InArgs._WidgetWindow
28 Вызывает check (ImportUI.IsValid())
30 Записывает в ImportAllButton значение SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("LidarPointCloudOptionWindow_ImportAll", "Import All")) .ToolTipText(LOCTEXT("LidarPointCloudOptionWindow_ImportAll_ToolTip", "Import all files with these same settings")) .IsEnabled(this, &SLidarPointCloudOptionWindow::CanImport) .OnClicked(this, &SLidarPointCloudOptionWindow::OnImportAll)
37 Записывает в ImportButton значение SNew(SButton) .HAlign(HAlign_Center) .Text(bIsReimport ? LOCTEXT("LidarPointCloudOptionWindow_Reimport", "Reimport") : LOCTEXT("LidarPointCloudOptionWindow_Import", "Import")) .IsEnabled(this, &SLidarPointCloudOptionWindow::CanImport) .OnClicked(this, &SLidarPointCloudOptionWindow::OnImport)
43 Записывает в CancelButton значение SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("LidarPointCloudOptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("LidarPointCloudOptionWindow_Cancel_ToolTip", "Cancels importing this Point Cloud file")) .OnClicked(this, &SLidarPointCloudOptionWindow::OnCancel)
49 Объявляет — TSharedPtr<SHorizontalBox> HeaderButtons;
50 Объявляет — TSharedPtr<SBox> InspectorBox;
51 Операция — this->ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current File: ")) ] +SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(InspectorBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ bIsReimport ? ( SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ ImportButton->AsShared() ] + SUniformGridPanel::Slot(1, 0) [ CancelButton->AsShared() ] ) : ( SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ ImportAllButton->AsShared() ] + SUniformGridPanel::Slot(1, 0) [ ImportButton->AsShared() ] + SUniformGridPanel::Slot(2, 0) [ CancelButton->AsShared() ] ) ] ] ]
129 Объявляет — TSharedPtr<SWidget> SettingsWidget = ImportUI.Get()->GetWidget();
130 Если (SettingsWidget.IsValid())
132   Вызывает InspectorBox->SetContent(SettingsWidget.ToSharedRef())
```

<a id="sym-198858"></a>

## FLidarPointCloudImportUI::ShowImportDialog

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.cpp, строка 139 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportUI::ShowImportDialog(const FString & Filename,bool bIsReimport)
```

AST · строки 139–149

```
141 Объявляет — TSharedPtr<FLidarPointCloudImportSettings> ImportUI = ULidarPointCloudFileIO::GetImportSettings(Filename);
143 Если (!ShowImportDialog(ImportUI, bIsReimport))
145   Записывает в ImportUI значение nullptr
148 Возвращает ImportUI
```

<a id="sym-198859"></a>

## FLidarPointCloudImportUI::ShowImportDialog

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.cpp, строка 151 · function

```
bool FLidarPointCloudImportUI::ShowImportDialog(TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,bool bIsReimport)
```

AST · строки 151–191

```
153 Если (!ImportSettings.IsValid())
155   Возвращает false
158 Если (!ImportSettings->HasImportUI())
160   Возвращает true
163 Объявляет — TSharedPtr<SWindow> ParentWindow;
165 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
167   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
168   Записывает в ParentWindow значение MainFrame.GetParentWindow()
171 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UnrealEd", "LidarPointCloudImportOpionsTitle", "LiDAR Point Cloud Import Options")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea);
176 Объявляет — TSharedPtr<SLidarPointCloudOptionWindow> PointCloudOptionWindow;
177 Вызывает Window->SetContent ( SAssignNew(PointCloudOptionWindow, SLidarPointCloudOptionWindow) .ImportUI(ImportSettings) .WidgetWindow(Window) .FullPath(FText::FromString(ImportSettings->GetFilename().Len() > 58 ? ("..." + ImportSettings->GetFilename().Right(55)) : ImportSettings->GetFilename())) .IsReimport(bIsReimport) )
186 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
188 Записывает в ImportSettings->bImportAll значение PointCloudOptionWindow->ShouldImportAll()
190 Возвращает !PointCloudOptionWindow->bCancelled
```

<a id="sym-198860"></a>

## SLidarPointCloudOptionWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 17 · function

```
SLidarPointCloudOptionWindow::SLATE_BEGIN_ARGS(SLidarPointCloudOptionWindow)
```

AST · строки 17–24

```
18 Инициализирует — : _ImportUI(nullptr) , _WidgetWindow() , _FullPath() , _IsReimport() , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f)
24 Пустое тело функции.
```

<a id="sym-198861"></a>

## SLidarPointCloudOptionWindow::SLidarPointCloudOptionWindow

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 46 · function

```
SLidarPointCloudOptionWindow::SLidarPointCloudOptionWindow()
```

AST · строки 46–46

```
46 Инициализирует — : bCancelled(true), bImportAll(false), ImportUI(nullptr)
46 Пустое тело функции.
```

<a id="sym-198862"></a>

## SLidarPointCloudOptionWindow::Construct

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 48 · prototype

```
void SLidarPointCloudOptionWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0199.md#sym-198857)

<a id="sym-198863"></a>

## SLidarPointCloudOptionWindow::SupportsKeyboardFocus

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 49 · function

```
bool SLidarPointCloudOptionWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-198864"></a>

## SLidarPointCloudOptionWindow::OnKeyDown

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 51 · function

```
FReply SLidarPointCloudOptionWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 51–59

```
53 Если (InKeyEvent.GetKey() == EKeys::Escape)
55   Возвращает OnCancel()
58 Возвращает FReply::Unhandled()
```

<a id="sym-198865"></a>

## SLidarPointCloudOptionWindow::OnImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 61 · function

```
FReply SLidarPointCloudOptionWindow::OnImport()
```

AST · строки 61–69

```
63 Записывает в bCancelled значение false
64 Если (WidgetWindow.IsValid())
66   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
68 Возвращает FReply::Handled()
```

<a id="sym-198866"></a>

## SLidarPointCloudOptionWindow::OnImportAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 71 · function

```
FReply SLidarPointCloudOptionWindow::OnImportAll()
```

AST · строки 71–75

```
73 Записывает в bImportAll значение true
74 Возвращает OnImport()
```

<a id="sym-198867"></a>

## SLidarPointCloudOptionWindow::OnCancel

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 77 · function

```
FReply SLidarPointCloudOptionWindow::OnCancel()
```

AST · строки 77–85

```
79 Записывает в bImportAll значение false
80 Если (WidgetWindow.IsValid())
82   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
84 Возвращает FReply::Handled()
```

<a id="sym-198868"></a>

## SLidarPointCloudOptionWindow::ShouldImportAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 87 · function

```
bool SLidarPointCloudOptionWindow::ShouldImportAll()
```

AST · строки 87–87

```
87 Возвращает bImportAll
```

<a id="sym-198869"></a>

## SLidarPointCloudOptionWindow::CanImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 90 · function

```
bool SLidarPointCloudOptionWindow::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-198870"></a>

## FLidarPointCloudImportUI::ShowImportDialog

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 100 · prototype

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportUI::ShowImportDialog(const FString & Filename,bool bIsReimport)
```

[Разбор связанной реализации](symbols-0199.md#sym-198858)

Комментарий исходника

```
This version queries the default ImportSettings based on the Filename provided
Returns the ImportSettings object
```

<a id="sym-198871"></a>

## FLidarPointCloudImportUI::ShowImportDialog

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudImportUI.h, строка 106 · prototype

```
bool FLidarPointCloudImportUI::ShowImportDialog(TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,bool bIsReimport)
```

[Разбор связанной реализации](symbols-0199.md#sym-198859)

Комментарий исходника

```
This version uses existing ImportSettings
Returns true if ImportSettings are valid and the action has been accepted by the user
```

<a id="sym-198872"></a>

## FLidarPointCloudStyle::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.cpp, строка 14 · function

```
TSharedPtr<class ISlateStyle> FLidarPointCloudStyle::Get()
```

AST · строки 14–14

```
14 Возвращает StyleSet
```

<a id="sym-198873"></a>

## FLidarPointCloudStyle::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.cpp, строка 16 · function

```
void FLidarPointCloudStyle::Initialize()
```

AST · строки 16–63

```
19 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
20 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
21 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
22 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
23 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
26 Если (StyleSet.IsValid())
28   Завершает вызов без значения
31 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
33 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("LidarPointCloud"))->GetContentDir() / TEXT("Icons"))
35 Вызывает StyleSet->Set("ClassIcon.LidarPointCloud", new IMAGE_PLUGIN_BRUSH("icon_32", Icon16x16))
36 Вызывает StyleSet->Set("ClassIcon32.LidarPointCloud", new IMAGE_PLUGIN_BRUSH("icon_32", Icon32x32))
37 Вызывает StyleSet->Set("ClassThumbnail.LidarPointCloud", new IMAGE_PLUGIN_BRUSH("icon_128", Icon128x128))
39 Вызывает StyleSet->Set("ClassIcon.LidarPointCloudActor", new IMAGE_PLUGIN_BRUSH("icon_32", Icon16x16))
40 Вызывает StyleSet->Set("ClassThumbnail.LidarPointCloudActor", new IMAGE_PLUGIN_BRUSH("icon_128", Icon128x128))
42 Вызывает StyleSet->Set("ClassIcon.LidarPointCloudComponent", new IMAGE_PLUGIN_BRUSH("icon_32", Icon16x16))
43 Вызывает StyleSet->Set("ClassThumbnail.LidarPointCloudComponent", new IMAGE_PLUGIN_BRUSH("icon_128", Icon128x128))
45 Вызывает StyleSet->Set("ClassIcon.LidarClippingVolume", new IMAGE_PLUGIN_BRUSH("icon_32", Icon16x16))
46 Вызывает StyleSet->Set("ClassIcon32.LidarClippingVolume", new IMAGE_PLUGIN_BRUSH("icon_32", Icon32x32))
47 Вызывает StyleSet->Set("ClassThumbnail.LidarClippingVolume", new IMAGE_PLUGIN_BRUSH("icon_128", Icon128x128))
49 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitCollision", new IMAGE_PLUGIN_BRUSH_SVG("Collision_20", Icon20x20))
50 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitMerge", new IMAGE_PLUGIN_BRUSH_SVG("Merge_20", Icon20x20))
51 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitAlign", new IMAGE_PLUGIN_BRUSH_SVG("AlignLidar", Icon20x20))
52 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitBoxSelection", new IMAGE_PLUGIN_BRUSH_SVG("BoxSelection", Icon20x20))
53 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitPolygonalSelection", new IMAGE_PLUGIN_BRUSH_SVG("PolySelection", Icon20x20))
54 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitLassoSelection", new IMAGE_PLUGIN_BRUSH_SVG("Lasso", Icon20x20))
55 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitNormals", new IMAGE_PLUGIN_BRUSH_SVG( TEXT("SetShowNormals_20"), Icon20x20 ))
57 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
59 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitSelect", new IMAGE_PLUGIN_BRUSH( TEXT("Icons/GeneralTools/Select_40x"), Icon20x20 ))
60 Вызывает StyleSet->Set("LidarPointCloudEditor.ToolkitPaintSelection", new IMAGE_PLUGIN_BRUSH_SVG( TEXT("Starship/Common/Paintbrush"), Icon20x20))
62 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-198874"></a>

## FLidarPointCloudStyle::Shutdown

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.cpp, строка 67 · function

```
void FLidarPointCloudStyle::Shutdown()
```

AST · строки 67–75

```
69 Если (StyleSet.IsValid())
71   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
72   Вызывает ensure(StyleSet.IsUnique())
73   Вызывает StyleSet.Reset()
```

<a id="sym-198875"></a>

## FLidarPointCloudStyle::GetStyleSetName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.cpp, строка 77 · function

```
FName FLidarPointCloudStyle::GetStyleSetName()
```

AST · строки 77–81

```
79 Объявляет — static FName PaperStyleName(TEXT("LidarPointCloudStyle"));
80 Возвращает PaperStyleName
```

<a id="sym-198876"></a>

## FLidarPointCloudStyle::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.h, строка 12 · prototype

```
void FLidarPointCloudStyle::Initialize()
```

[Разбор связанной реализации](symbols-0199.md#sym-198873)

<a id="sym-198877"></a>

## FLidarPointCloudStyle::Shutdown

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.h, строка 14 · prototype

```
void FLidarPointCloudStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0199.md#sym-198874)

<a id="sym-198878"></a>

## FLidarPointCloudStyle::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.h, строка 16 · prototype

```
TSharedPtr<class ISlateStyle> FLidarPointCloudStyle::Get()
```

[Разбор связанной реализации](symbols-0199.md#sym-198872)

<a id="sym-198879"></a>

## FLidarPointCloudStyle::GetStyleSetName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Private/LidarPointCloudStyle.h, строка 18 · prototype

```
FName FLidarPointCloudStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0199.md#sym-198875)

<a id="sym-198880"></a>

## ILidarPointCloudEditorModule::GetMenuExtensibilityManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Public/ILidarPointCloudEditorModule.h, строка 17 · function

```
TSharedPtr<class FExtensibilityManager> ILidarPointCloudEditorModule::GetMenuExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 17–17

```
17 Возвращает nullptr
```

<a id="sym-198881"></a>

## ILidarPointCloudEditorModule::GetToolBarExtensibilityManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Public/ILidarPointCloudEditorModule.h, строка 18 · function

```
TSharedPtr<class FExtensibilityManager> ILidarPointCloudEditorModule::GetToolBarExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–18

```
18 Возвращает nullptr
```

<a id="sym-198882"></a>

## ILidarPointCloudEditorModule::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Public/ILidarPointCloudEditorModule.h, строка 26 · function

```
ILidarPointCloudEditorModule & ILidarPointCloudEditorModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<ILidarPointCloudEditorModule>("LidarPointCloudEditor")
```

<a id="sym-198883"></a>

## ILidarPointCloudEditorModule::IsAvailable

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/Public/ILidarPointCloudEditorModule.h, строка 36 · function

```
bool ILidarPointCloudEditorModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded("LidarPointCloudEditor")
```

<a id="sym-198884"></a>

## FLidarPointCloudImportSettings::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 13 · function

```
void FLidarPointCloudImportSettings::Serialize(FArchive & Ar)
```

AST · строки 13–29

```
15 Объявляет — int32 Dummy;
16 Объявляет — bool bDummy = false;
18 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 12)
21 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 10)
23   Операция — Ar << bDummy << Dummy << Dummy
25 Иначе
25   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 8)
27     Операция — Ar << bDummy
```

<a id="sym-198885"></a>

## FLidarPointCloudImportResults::FLidarPointCloudImportResults

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 33 · function

```
FLidarPointCloudImportResults::FLidarPointCloudImportResults(FThreadSafeBool * bInCancelled,TFunction<void (float)> InProgressCallback)
```

AST · строки 33–43

```
34 Инициализирует — : Bounds(EForceInit::ForceInit) , OriginalCoordinates(0) , ProgressCallback(MoveTemp(InProgressCallback)) , bCancelled(bInCancelled) , ProgressFrequency(UINT64_MAX) , ProgressCounter(0) , TotalProgressCounter(0) , MaxProgressCounter(0)
42 Пустое тело функции.
```

<a id="sym-198886"></a>

## FLidarPointCloudImportResults::FLidarPointCloudImportResults

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 45 · function

```
FLidarPointCloudImportResults::FLidarPointCloudImportResults(FThreadSafeBool * bInCancelled,TFunction<void (float)> InProgressCallback,TFunction<void (const FBox & Bounds,FVector)> InInitCallback,TFunction<void (TArray64<FLidarPointCloudPoint> *)> InBufferCallback)
```

AST · строки 45–50

```
46 Инициализирует — : FLidarPointCloudImportResults(bInCancelled, MoveTemp(InProgressCallback))
48 Записывает в InitCallback значение MoveTemp(InInitCallback)
49 Записывает в BufferCallback значение MoveTemp(InBufferCallback)
```

<a id="sym-198887"></a>

## FLidarPointCloudImportResults::InitializeOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 52 · function

```
void FLidarPointCloudImportResults::InitializeOctree(const FBox & InBounds)
```

Передаёт управление InitCallback с аргументами InBounds, OriginalCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает InitCallback(InBounds, OriginalCoordinates)
```

<a id="sym-198888"></a>

## FLidarPointCloudImportResults::ProcessBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 57 · function

```
void FLidarPointCloudImportResults::ProcessBuffer(TArray64<FLidarPointCloudPoint> * InPoints)
```

AST · строки 57–61

```
59 Вызывает BufferCallback(InPoints)
60 Вызывает IncrementProgressCounter(InPoints->Num())
```

<a id="sym-198889"></a>

## FLidarPointCloudImportResults::SetPointCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 63 · function

```
void FLidarPointCloudImportResults::SetPointCount(const uint64 & InTotalPointCount)
```

AST · строки 63–67

```
65 Вызывает SetMaxProgressCounter(InTotalPointCount)
66 Вызывает Points.Empty(InTotalPointCount)
```

<a id="sym-198890"></a>

## FLidarPointCloudImportResults::AddPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 69 · function

```
void FLidarPointCloudImportResults::AddPoint(const float & X,const float & Y,const float & Z,const float & R,const float & G,const float & B,const float & A)
```

AST · строки 69–74

```
71 Вызывает Points.Emplace(X, Y, Z, R, G, B, A)
72 Обновляет Bounds операцией += с (FVector)Points.Last().Location
73 Вызывает IncrementProgressCounter(1)
```

<a id="sym-198891"></a>

## FLidarPointCloudImportResults::AddPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 76 · function

```
void FLidarPointCloudImportResults::AddPoint(const float & X,const float & Y,const float & Z,const float & R,const float & G,const float & B,const float & A,const float & NX,const float & NY,const float & NZ)
```

AST · строки 76–81

```
78 Вызывает Points.Emplace(X, Y, Z, R, G, B, A, NX, NY, NZ)
79 Обновляет Bounds операцией += с (FVector)Points.Last().Location
80 Вызывает IncrementProgressCounter(1)
```

<a id="sym-198892"></a>

## FLidarPointCloudImportResults::AddPointsBulk

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 83 · function

```
void FLidarPointCloudImportResults::AddPointsBulk(TArray64<FLidarPointCloudPoint> & InPoints)
```

AST · строки 83–87

```
85 Вызывает Points.Append(InPoints)
86 Вызывает IncrementProgressCounter(InPoints.Num())
```

<a id="sym-198893"></a>

## FLidarPointCloudImportResults::CenterPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 89 · function

```
void FLidarPointCloudImportResults::CenterPoints()
```

AST · строки 89–105

```
92 Объявляет — FVector CenterOffset = Bounds.GetCenter();
95 Перебор — for (FLidarPointCloudPoint& Point : Points)
97   Обновляет Point.Location операцией -= с (FVector3f)CenterOffset
101 Обновляет OriginalCoordinates операцией += с CenterOffset
104 Записывает в Bounds значение Bounds.ShiftBy(-CenterOffset)
```

<a id="sym-198894"></a>

## FLidarPointCloudImportResults::SetMaxProgressCounter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 107 · function

```
void FLidarPointCloudImportResults::SetMaxProgressCounter(uint64 MaxCounter)
```

AST · строки 107–111

```
109 Записывает в MaxProgressCounter значение MaxCounter
110 Записывает в ProgressFrequency значение MaxProgressCounter / 100
```

<a id="sym-198895"></a>

## FLidarPointCloudImportResults::IncrementProgressCounter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 113 · function

```
void FLidarPointCloudImportResults::IncrementProgressCounter(uint64 Increment)
```

AST · строки 113–123

```
115 Обновляет ProgressCounter операцией += с Increment
117 Если (ProgressCallback && ProgressCounter >= ProgressFrequency)
119   Обновляет TotalProgressCounter операцией += с ProgressCounter
120   Записывает в ProgressCounter значение 0
121   Вызывает ProgressCallback(FMath::Min((double)TotalProgressCounter / MaxProgressCounter, 1.0))
```

<a id="sym-198896"></a>

## FLidarPointCloudFileIOHandler::PrepareImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 127 · function

```
void FLidarPointCloudFileIOHandler::PrepareImport()
```

AST · строки 127–133

```
129 Записывает в PrecisionCorrectionOffset[0] значение 0
130 Записывает в PrecisionCorrectionOffset[1] значение 0
131 Записывает в PrecisionCorrectionOffset[2] значение 0
132 Записывает в bPrecisionCorrected значение false
```

<a id="sym-198897"></a>

## FLidarPointCloudFileIOHandler::ValidateImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 135 · function

```
bool FLidarPointCloudFileIOHandler::ValidateImportSettings(TSharedPtr<FLidarPointCloudImportSettings> & ImportSettings,const FString & Filename)
```

AST · строки 135–158

```
137 Если (ImportSettings.IsValid())
139   Если (ImportSettings->IsGeneric())
142     Объявляет — TSharedPtr<FLidarPointCloudImportSettings> NewSettings = GetImportSettings(ImportSettings->Filename);
143     Записывает в NewSettings->bImportAll значение ImportSettings->bImportAll
144     Записывает в ImportSettings значение NewSettings
146   Иначе
146     Если (!IsSettingsUIDSupported(ImportSettings->GetUID()))
148       Вызывает PC_ERROR("Provided type of ImportSettings does not match the selected importer. Aborting.")
149       Записывает в ImportSettings значение nullptr
152 Иначе
154   Записывает в ImportSettings значение GetImportSettings(Filename)
157 Возвращает ImportSettings.IsValid()
```

<a id="sym-198898"></a>

## ULidarPointCloudFileIO::Import

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 162 · function

```
bool ULidarPointCloudFileIO::Import(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

AST · строки 162–188

```
164 Объявляет — bool bSuccess = false;
166 Объявляет — FScopeBenchmarkTimer BenchmarkTimer("Importing");
168 Объявляет — FLidarPointCloudFileIOHandler* Handler = FindHandlerByFilename(Filename);
169 Если (Handler && Handler->SupportsImport())
171   Если (Handler->ValidateImportSettings(ImportSettings, Filename))
173     Вызывает Handler->PrepareImport()
174     Записывает в bSuccess значение Handler->HandleImport(Filename, ImportSettings, OutImportResults)
177 Иначе
179   Вызывает PC_ERROR("No registered importer found for file: %s", *Filename)
182 Если (!bSuccess)
184   Записывает в BenchmarkTimer.bActive значение false
187 Возвращает bSuccess
```

<a id="sym-198899"></a>

## ULidarPointCloudFileIO::Export

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 190 · function

```
bool ULidarPointCloudFileIO::Export(const FString & Filename,ULidarPointCloud * AssetToExport)
```

AST · строки 190–208

```
192 Если (AssetToExport)
194   Объявляет — FScopeBenchmarkTimer Timer("Exporting");
196   Объявляет — FLidarPointCloudFileIOHandler* Handler = ULidarPointCloudFileIO::FindHandlerByFilename(Filename);
197   Если (Handler && Handler->SupportsExport() && Handler->HandleExport(Filename, AssetToExport))
199     Возвращает true
201   Иначе
203     Записывает в Timer.bActive значение false
207 Возвращает false
```

<a id="sym-198900"></a>

## ULidarPointCloudFileIO::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 210 · function

```
TSharedPtr<FLidarPointCloudImportSettings> ULidarPointCloudFileIO::GetImportSettings(const FString & Filename)
```

AST · строки 210–219

```
212 Объявляет — FLidarPointCloudFileIOHandler *Handler = FindHandlerByFilename(Filename);
213 Если (Handler && Handler->SupportsImport())
215   Возвращает Handler->GetImportSettings(Filename)
218 Возвращает nullptr
```

<a id="sym-198901"></a>

## ULidarPointCloudFileIO::GetSupportedImportExtensions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 221 · function

```
TArray<FString> ULidarPointCloudFileIO::GetSupportedImportExtensions()
```

AST · строки 221–234

```
223 Объявляет — TArray<FString> Extensions;
225 Перебор — for (const TPair<FString, FLidarPointCloudFileIOHandler*>& Handler : RegisteredHandlers)
227   Если (Handler.Value->SupportsImport())
229     Вызывает Extensions.Add(Handler.Key)
233 Возвращает Extensions
```

<a id="sym-198902"></a>

## ULidarPointCloudFileIO::GetSupportedExportExtensions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 236 · function

```
TArray<FString> ULidarPointCloudFileIO::GetSupportedExportExtensions()
```

AST · строки 236–249

```
238 Объявляет — TArray<FString> Extensions;
240 Перебор — for (const TPair<FString, FLidarPointCloudFileIOHandler*>& Handler : RegisteredHandlers)
242   Если (Handler.Value->SupportsExport())
244     Вызывает Extensions.Add(Handler.Key)
248 Возвращает Extensions
```

<a id="sym-198903"></a>

## ULidarPointCloudFileIO::RegisterHandler

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 251 · function

```
void ULidarPointCloudFileIO::RegisterHandler(FLidarPointCloudFileIOHandler * Handler,const TArray<FString> & Extensions)
```

AST · строки 251–257

```
253 Перебор — for (const FString& Extension : Extensions)
255   Вызывает RegisteredHandlers.Emplace(Extension, Handler)
```

<a id="sym-198904"></a>

## ULidarPointCloudFileIO::FindHandlerByType

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 259 · function

```
FLidarPointCloudFileIOHandler * ULidarPointCloudFileIO::FindHandlerByType(const FString & Type)
```

AST · строки 259–263

```
261 Объявляет — FLidarPointCloudFileIOHandler** Handler = RegisteredHandlers.Find(Type);
262 Возвращает Handler ? *Handler : nullptr
```

<a id="sym-198905"></a>

## ULidarPointCloudFileIO::SerializeImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 265 · function

```
void ULidarPointCloudFileIO::SerializeImportSettings(FArchive & Ar,TSharedPtr<FLidarPointCloudImportSettings> & ImportSettings)
```

AST · строки 265–300

```
267 Если (Ar.IsLoading())
269   Объявляет — FString FilePath;
270   Операция — Ar << FilePath
273   Если (FilePath.IsEmpty())
275     Завершает вызов без значения
278   Объявляет — FLidarPointCloudFileIOHandler* Handler = FindHandlerByFilename(FilePath);
281   Вызывает check(Handler)
283   Записывает в ImportSettings значение Handler->GetImportSettings(FilePath)
284   Вызывает ImportSettings->Serialize(Ar)
286 Иначе
288   Если (ImportSettings.IsValid())
290     Операция — Ar << ImportSettings->Filename
291     Вызывает ImportSettings->Serialize(Ar)
293   Иначе
296     Объявляет — FString FilePath = "";
297     Операция — Ar << FilePath
```

<a id="sym-198906"></a>

## ULidarPointCloudFileIO::FileSupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 302 · function

```
bool ULidarPointCloudFileIO::FileSupportsConcurrentInsertion(const FString & Filename)
```

AST · строки 302–306

```
304 Объявляет — FLidarPointCloudFileIOHandler* Handler = FindHandlerByFilename(Filename);
305 Возвращает Handler && Handler->SupportsImport() && Handler->SupportsConcurrentInsertion(Filename)
```

<a id="sym-198907"></a>

## ULidarPointCloudFileIO::ULidarPointCloudFileIO

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 308 · function

```
ULidarPointCloudFileIO::ULidarPointCloudFileIO(const FObjectInitializer & ObjectInitializer)
```

AST · строки 308–323

```
309 Инициализирует — : Super(ObjectInitializer)
311 Записывает в SupportedClass значение ULidarPointCloud::StaticClass()
312 Записывает в PreferredFormatIndex значение 0
315 Если (!HasAnyFlags(RF_ClassDefaultObject))
317   Вызывает FormatExtension.Append(ULidarPointCloudFileIO::GetSupportedExportExtensions())
318   Цикл — for (int32 i = 0; i < FormatExtension.Num(); i++)
320     Вызывает FormatDescription.Add(TEXT("Point Cloud"))
```

<a id="sym-198908"></a>

## ULidarPointCloudFileIO::SupportsObject

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 325 · function

```
bool ULidarPointCloudFileIO::SupportsObject(UObject * Object) const
```

AST · строки 325–340

```
327 Объявляет — bool bSupportsObject = false;
330 Если (Super::SupportsObject(Object) && GetSupportedExportExtensions().Num() > 0)
332   Объявляет — ULidarPointCloud* PointCloud = Cast<ULidarPointCloud>(Object);
333   Если (PointCloud)
335     Записывает в bSupportsObject значение PointCloud->GetNumPoints() > 0
339 Возвращает bSupportsObject
```

<a id="sym-198909"></a>

## ULidarPointCloudFileIO::ExportBinary

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO.cpp, строка 342 · function

```
bool ULidarPointCloudFileIO::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 342–348

```
344 Вызывает Export(CurrentFilename, Cast<ULidarPointCloud>(Object))
347 Возвращает false
```

<a id="sym-198910"></a>

## MakeImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 37 · function

```
TSharedPtr<FLidarPointCloudImportSettings_ASCII> MakeImportSettings(const FString & Filename,const FVector2D & RGBRange,const FLidarPointCloudImportSettings_ASCII_Columns & Columns)
```

AST · строки 37–54

```
39 Объявляет — TSharedPtr<FLidarPointCloudImportSettings_ASCII> ImportSettings = MakeShared<FLidarPointCloudImportSettings_ASCII>(Filename);
40 Записывает в ImportSettings->RGBRange значение RGBRange
41 Записывает в ImportSettings->SelectedColumns значение { FMath::Max(-1, Columns.LocationX), FMath::Max(-1, Columns.LocationY), FMath::Max(-1, Columns.LocationZ), FMath::Max(-1, Columns.Red), FMath::Max(-1, Columns.Green), FMath::Max(-1, Columns.Blue), FMath::Max(-1, Columns.Intensity), FMath::Max(-1, Columns.NormalX), FMath::Max(-1, Columns.NormalY), FMath::Max(-1, Columns.NormalZ)}
53 Возвращает ImportSettings
```

<a id="sym-198911"></a>

## ULidarPointCloudFileIO_ASCII::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 56 · function

```
bool ULidarPointCloudFileIO_ASCII::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

AST · строки 56–273

```
58 Если (!ValidateImportSettings(ImportSettings, Filename))
60   Возвращает false
63 Объявляет — FLidarPointCloudImportSettings_ASCII* Settings = (FLidarPointCloudImportSettings_ASCII*)ImportSettings.Get();
66 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Filename));
67 Если (Reader)
69   Объявляет — TArray<int32> SelectedColumns = Settings->SelectedColumns;
70   Объявляет — const FVector2D IntensityRange = Settings->ReadFileMinMaxColumns({ SelectedColumns[6] }, true);
71   Объявляет — FVector2D RGBRange = Settings->RGBRange;
74   Если (FMath::IsNearlyZero(RGBRange.X) && FMath::IsNearlyZero(RGBRange.Y))
76     Записывает в RGBRange значение Settings->ReadFileMinMaxColumns({ SelectedColumns[3], SelectedColumns[4], SelectedColumns[5] }, true)
79   Объявляет — const float RGBMulti = 1 / (RGBRange.Y - RGBRange.X);
80   Объявляет — const float IntensityMulti = 1 / (IntensityRange.Y - IntensityRange.X);
83   Объявляет — TArray<bool> IsColumnPopulated;
84   Вызывает IsColumnPopulated.AddZeroed(SelectedColumns.Num())
86   Вызывает OutImportResults.SetPointCount(Settings->EstimatedPointCount)
87   Вызывает OutImportResults.ClassificationsImported.Empty()
88   Вызывает OutImportResults.ClassificationsImported.Add(0)
90   Объявляет — uint8 LoadedColumns = 0;
92   Объявляет — int32 LargestColumnIndex = -1;
93   Объявляет — TArray<int32> ColumnUsageCount;
94   Объявляет — TArray<TArray<int32>> LookupTable;
99   Перебор — for (int32 SelectedColumnIndex : SelectedColumns)
101     Записывает в LargestColumnIndex значение FMath::Max(LargestColumnIndex, SelectedColumnIndex)
105   Если (LargestColumnIndex > -1)
108     Вызывает ColumnUsageCount.AddDefaulted(LargestColumnIndex + 1)
110     Цикл — for (int32 ColumnIndex = 0; ColumnIndex <= LargestColumnIndex; ++ColumnIndex)
112       Записывает в ColumnUsageCount[ColumnIndex] значение 0
115       Перебор — for (int32 SelectedColumnIndex : SelectedColumns)
117         Если (ColumnIndex == SelectedColumnIndex)
119           Операция — ColumnUsageCount[ColumnIndex]++
125     Вызывает LookupTable.AddDefaulted(LargestColumnIndex + 1)
127     Цикл — for (int32 ColumnIndex = 0; ColumnIndex <= LargestColumnIndex; ++ColumnIndex)
130       Вызывает LookupTable[ColumnIndex].AddDefaulted(ColumnUsageCount[ColumnIndex])
133       Цикл — for (int32 AssociatedDataSourceIndex = 0, UsageIndex = 0; AssociatedDataSourceIndex < SelectedColumns.Num(); ++AssociatedDataSourceIndex)
135         Если (SelectedColumns[AssociatedDataSourceIndex] == ColumnIndex)
137           Записывает в LookupTable[ColumnIndex][UsageIndex++] значение AssociatedDataSourceIndex
145   Если (LookupTable.Num() > 0)
147     Объявляет — int64 TotalSize = Reader->TotalSize();
148     Объявляет — int64 RemainingSize = TotalSize;
149     Объявляет — int64 RemainingLoadedSize = 0;
151     Объявляет — const float ImportScale = GetDefault<ULidarPointCloudSettings>()->ImportScale;
153     Объявляет — bool bFirstPointSet = false;
156     Объявляет — uint8 *Data = (uint8*)FMemory::Malloc(MAX_BUFFER_SIZE);
157     Объявляет — uint8 *DataPtr = nullptr;
159     Операция — PC_STREAMTEXTFILE
161     Объявляет — TArray<double> TempDoubles;
162     Вызывает TempDoubles.AddZeroed(SelectedColumns.Num())
163     Объявляет — int32 CurrentColumnIndex = 0;
164     Объявляет — int64 LineIndex = 0;
165     Объявляет — bool bEndOfLine = false;
166     Цикл с условием — while (RemainingLoadedSize > 0 && !OutImportResults.IsCancelled())
168       Объявляет — const char* ChunkStart = (char*)DataPtr;
169       Цикл с условием — while (RemainingLoadedSize > 0 && *DataPtr != '\r' && *DataPtr != '\n' && *DataPtr != Settings->Delimiter[0])
171         Операция — DataPtr++
172         Операция — PC_STREAMTEXTFILE_WITHCHECK
176       Если (LineIndex >= Settings->LinesToSkip)
179         Объявляет — int32 DataAssociationCount = CurrentColumnIndex <= LargestColumnIndex ? ColumnUsageCount[CurrentColumnIndex] : 0;
181         Если (DataAssociationCount)
183           Объявляет — double value = atof(ChunkStart);
185           Цикл — for (int32 UsageIndex = 0; UsageIndex < DataAssociationCount; ++UsageIndex)
187             Объявляет — const int32 AssociatedDataSourceIndex = LookupTable[CurrentColumnIndex][UsageIndex];
189             Записывает в IsColumnPopulated[AssociatedDataSourceIndex] значение true
190             Записывает в TempDoubles[AssociatedDataSourceIndex] значение value
193           Обновляет LoadedColumns операцией += с DataAssociationCount
196         Операция — ++CurrentColumnIndex
199       Если (*DataPtr == Settings->Delimiter[0])
201         Операция — DataPtr++
202         Операция — PC_STREAMTEXTFILE
204       Если (*DataPtr == '\r')
206         Операция — DataPtr++
207         Операция — PC_STREAMTEXTFILE
208         Записывает в bEndOfLine значение true
210       Если (*DataPtr == '\n')
212         Операция — DataPtr++
213         Операция — PC_STREAMTEXTFILE
214         Записывает в bEndOfLine значение true
216       Если (*DataPtr == 0)
218         Записывает в bEndOfLine значение true
221       Если (bEndOfLine)
224         Если (LoadedColumns > 1)
227           Объявляет — FVector Location(TempDoubles[0] * ImportScale, -TempDoubles[1] * ImportScale, TempDoubles[2] * ImportScale);
229           Если (!bFirstPointSet)
231             Записывает в OutImportResults.OriginalCoordinates значение Location
232             Записывает в bFirstPointSet значение true
236           Обновляет Location операцией -= с OutImportResults.OriginalCoordinates
238           Объявляет — const float X = IsColumnPopulated[0] ? Location.X : 0;
239           Объявляет — const float Y = IsColumnPopulated[1] ? Location.Y : 0;
240           Объявляет — const float Z = IsColumnPopulated[2] ? Location.Z : 0;
241           Объявляет — const float R = IsColumnPopulated[3] ? FMath::Clamp((float(TempDoubles[3]) - RGBRange.X) * RGBMulti, 0.0f, 1.0f) : 1;
242           Объявляет — const float G = IsColumnPopulated[4] ? FMath::Clamp((float(TempDoubles[4]) - RGBRange.X) * RGBMulti, 0.0f, 1.0f) : 1;
243           Объявляет — const float B = IsColumnPopulated[5] ? FMath::Clamp((float(TempDoubles[5]) - RGBRange.X) * RGBMulti, 0.0f, 1.0f) : 1;
244           Объявляет — const float A = IsColumnPopulated[6] ? FMath::Clamp((float(TempDoubles[6]) - IntensityRange.X) * IntensityMulti, 0.0f, 1.0f) : 1;
247           Если (IsColumnPopulated[7] && IsColumnPopulated[8] && IsColumnPopulated[9])
249             Вызывает OutImportResults.AddPoint(X, Y, Z, R, G, B, A, TempDoubles[7], TempDoubles[8], TempDoubles[9])
251           Иначе
253             Вызывает OutImportResults.AddPoint(X, Y, Z, R, G, B, A)
257         Записывает в CurrentColumnIndex значение 0
258         Операция — ++LineIndex
259         Записывает в bEndOfLine значение false
260         Записывает в LoadedColumns значение 0
264     Вызывает FMemory::Free(Data)
267   Вызывает Reader->Close()
269   Возвращает !OutImportResults.IsCancelled()
272 Возвращает false
```

<a id="sym-198912"></a>

## ULidarPointCloudFileIO_ASCII::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 275 · function

```
bool ULidarPointCloudFileIO_ASCII::HandleExport(const FString & Filename,class ULidarPointCloud * PointCloud)
```

AST · строки 275–301

```
278 Вызывает FFileHelper::SaveStringToFile(FString::Printf(TEXT("%lld\n"), PointCloud->GetNumPoints()), *Filename)
280 Объявляет — const float ExportScale = GetDefault<ULidarPointCloudSettings>()->ExportScale;
282 Объявляет — const FVector LocationOffset = PointCloud->LocationOffset;
284 Объявляет — TArray<FString> Lines;
285 Вызывает Lines.Reserve(5000000)
286 Вызывает PointCloud->Octree.GetPointsAsCopiesInBatches([&LocationOffset, &ExportScale, Filename, &Lines](TSharedPtr<TArray64<FLidarPointCloudPoint>> Points) { Lines.Reset(); for (FLidarPointCloudPoint* Data = Points->GetData(), *DestEnd = Data + Points->Num(); Data != DestEnd; ++Data) { const FVector Location = (LocationOffset + (FVector)Data->Location) * ExportScale; const FVector Normal = (FVector)Data->Normal.ToVector(); Lines.Emplace(FString::Printf(TEXT("%f,%f,%f,%d,%d,%d,%d,%f,%f,%f"), Location.X, -Location.Y, Location.Z, Data->Color.R, Data->Color.G, Data->Color.B, Data->Color.A, Normal.X, Normal.Y, Normal.Z)); } FFileHelper::SaveStringArrayToFile(Lines, *Filename, FFileHelper::EEncodingOptions::ForceAnsi, &IFileManager::Get(), EFileWrite::FILEWRITE_Append); }, 5000000, false)
300 Возвращает true
```

<a id="sym-198913"></a>

## ULidarPointCloudFileIO_ASCII::HandleExport::__anon873ac6710102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 287 · function

```
ULidarPointCloudFileIO_ASCII::HandleExport::__anon873ac6710102(TSharedPtr<TArray64<FLidarPointCloudPoint>> Points)
```

Лямбда AST · строки 287–298

```
286 Захват лямбды — [&LocationOffset, &ExportScale, Filename, &Lines]
288 Вызывает Lines.Reset()
290 Цикл — for (FLidarPointCloudPoint* Data = Points->GetData(), *DestEnd = Data + Points->Num(); Data != DestEnd; ++Data)
292   Объявляет — const FVector Location = (LocationOffset + (FVector)Data->Location) * ExportScale;
293   Объявляет — const FVector Normal = (FVector)Data->Normal.ToVector();
294   Вызывает Lines.Emplace(FString::Printf(TEXT("%f,%f,%f,%d,%d,%d,%d,%f,%f,%f"), Location.X, -Location.Y, Location.Z, Data->Color.R, Data->Color.G, Data->Color.B, Data->Color.A, Normal.X, Normal.Y, Normal.Z))
297 Вызывает FFileHelper::SaveStringArrayToFile(Lines, *Filename, FFileHelper::EEncodingOptions::ForceAnsi, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
```

<a id="sym-198914"></a>

## ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 303 · function

```
void ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FVector2D RGBRange,FLidarPointCloudImportSettings_ASCII_Columns Columns,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

AST · строки 303–306

```
305 Вызывает ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile(WorldContextObject, Filename, bUseAsync, LatentInfo, MakeImportSettings(Filename, RGBRange, Columns), AsyncMode, Progress, PointCloud)
```

<a id="sym-198915"></a>

## ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 308 · function

```
ULidarPointCloud * ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile(const FString & Filename,const FLidarPointCloudAsyncParameters & AsyncParameters,const FVector2D & RGBRange,const FLidarPointCloudImportSettings_ASCII_Columns & Columns)
```

AST · строки 308–311

```
310 Возвращает ULidarPointCloud::CreateFromFile(Filename, AsyncParameters, MakeImportSettings(Filename, RGBRange, Columns))
```

<a id="sym-198916"></a>

## FLidarPointCloudImportSettings_ASCII::FLidarPointCloudImportSettings_ASCII

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 313 · function

```
FLidarPointCloudImportSettings_ASCII::FLidarPointCloudImportSettings_ASCII(const FString & Filename)
```

AST · строки 313–326

```
314 Инициализирует — : FLidarPointCloudImportSettings(Filename) , LinesToSkip(0) , EstimatedPointCount(0) , RGBRange(FVector2D::ZeroVector)
320 Цикл — for (int32 i = 0; i < 10; i++)
322   Вызывает SelectedColumns.Add(-1)
325 Вызывает ReadFileHeader(Filename)
```

<a id="sym-198917"></a>

## FLidarPointCloudImportSettings_ASCII::IsFileCompatible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 328 · function

```
bool FLidarPointCloudImportSettings_ASCII::IsFileCompatible(const FString & InFilename) const
```

AST · строки 328–332

```
330 Объявляет — FLidarPointCloudImportSettings_ASCII OtherFile(InFilename);
331 Возвращает (OtherFile.LinesToSkip == LinesToSkip) && (OtherFile.Columns.Num() == Columns.Num())
```

<a id="sym-198918"></a>

## FLidarPointCloudImportSettings_ASCII::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 334 · function

```
void FLidarPointCloudImportSettings_ASCII::Serialize(FArchive & Ar)
```

AST · строки 334–353

```
336 Вызывает FLidarPointCloudImportSettings::Serialize(Ar)
339 Объявляет — int32 Dummy32;
341 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 18)
343   Операция — Ar << LinesToSkip << Delimiter << Columns << SelectedColumns << RGBRange
345 Иначе
345   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 10)
347     Операция — Ar << LinesToSkip << Dummy32 << Delimiter << Columns << SelectedColumns << RGBRange
349   Иначе
351     Операция — Ar << LinesToSkip << Dummy32 << Delimiter << Columns << SelectedColumns << RGBRange << Dummy32 << Dummy32
```

<a id="sym-198919"></a>

## FLidarPointCloudImportSettings_ASCII::ReadFileHeader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 355 · function

```
void FLidarPointCloudImportSettings_ASCII::ReadFileHeader(const FString & InFilename)
```

AST · строки 355–564

```
357 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*InFilename));
358 Если (Reader)
360   Объявляет — int64 TotalSize = Reader->TotalSize();
361   Если (TotalSize > 0)
363     Записывает в Filename значение FPaths::IsRelative(InFilename) ? FPaths::ConvertRelativePathToFull(InFilename) : InFilename
365     Объявляет — int64 Size = FMath::Min(TotalSize, (int64)204800);
367     Объявляет — uint8* Data = (uint8*)FMemory::Malloc(Size + 1);
368     Вызывает Reader->Serialize(Data, Size)
369     Вызывает Reader->Close()
370     Записывает в Reader значение nullptr
371     Объявляет — uint8* DataPtr = Data;
373     Записывает в Data[Size] значение 0
374     Записывает в LinesToSkip значение 0
376     Объявляет — FString Line;
377     Объявляет — uint8* LineStart = nullptr;
379     Цикл с условием — while (*DataPtr != 0)
381       Записывает в LineStart значение DataPtr
383       Цикл с условием — while (*DataPtr != 0 && *DataPtr != '\r' && *DataPtr != '\n')
385         Операция — DataPtr++
388       Вызывает FFileHelper::BufferToString(Line, LineStart, DataPtr - LineStart)
391       Если (Line.Contains(","))
393         Записывает в Delimiter значение ","
395       Иначе
395         Если (Line.Contains(" "))
397           Записывает в Delimiter значение " "
399         Иначе
399           Если (Line.Contains("\t"))
401             Записывает в Delimiter значение "\t"
404       Вызывает Line.ParseIntoArray(Columns, *Delimiter)
406       Если (Columns.Num() >= 3)
409         Цикл — for (int32 i = 0; i < Columns.Num(); ++i)
411           Если (!FCString::IsNumeric(*Columns[i]))
413             Операция — LinesToSkip++
414             Выходит из ближайшего цикла или switch — break;
418         Выходит из ближайшего цикла или switch — break;
421       Операция — LinesToSkip++
423       Если (*DataPtr == '\r')
425         Операция — DataPtr++
427       Если (*DataPtr == '\n')
429         Операция — DataPtr++
433     Записывает в LineStart значение nullptr
436     Объявляет — bool bNamedColumns = false;
437     Цикл — for (int32 i = 0; i < Columns.Num(); i++)
439       Объявляет — FString ColName = *Columns[i];
442       Записывает в ColName значение ColName.Replace(TEXT("\\"), TEXT("")).Replace(TEXT("/"), TEXT(""))
444       Объявляет — bool bNamedColumn = true;
446       Если (ColName.Equals("x", ESearchCase::IgnoreCase))
448         Записывает в SelectedColumns[0] значение i
450       Иначе
450         Если (ColName.Equals("y", ESearchCase::IgnoreCase))
452           Записывает в SelectedColumns[1] значение i
454         Иначе
454           Если (ColName.Equals("z", ESearchCase::IgnoreCase))
456             Записывает в SelectedColumns[2] значение i
458           Иначе
458             Если (ColName.Equals("r", ESearchCase::IgnoreCase) || ColName.Contains("red"))
460               Записывает в SelectedColumns[3] значение i
462             Иначе
462               Если (ColName.Equals("g", ESearchCase::IgnoreCase) || ColName.Contains("green"))
464                 Записывает в SelectedColumns[4] значение i
466               Иначе
466                 Если (ColName.Equals("b", ESearchCase::IgnoreCase) || ColName.Contains("blue"))
468                   Записывает в SelectedColumns[5] значение i
470                 Иначе
470                   Если (ColName.Equals("intensity", ESearchCase::IgnoreCase) || ColName.Contains("alpha"))
472                     Записывает в SelectedColumns[6] значение i
474                   Иначе
476                     Записывает в bNamedColumn значение false
479       Обновляет bNamedColumns операцией |= с bNamedColumn
483     Если (!bNamedColumns)
486       Если (Columns.Num() >= 3)
488         Записывает в SelectedColumns[0] значение 0
489         Записывает в SelectedColumns[1] значение 1
490         Записывает в SelectedColumns[2] значение 2
493         Если (Columns.Num() == 4)
495           Записывает в SelectedColumns[6] значение 3
498         Иначе
498           Если (Columns.Num() == 7)
500             Записывает в SelectedColumns[3] значение 4
501             Записывает в SelectedColumns[4] значение 5
502             Записывает в SelectedColumns[5] значение 6
503             Записывает в SelectedColumns[6] значение 3
506           Иначе
506             Если (Columns.Num() >= 6)
508               Записывает в SelectedColumns[3] значение 3
509               Записывает в SelectedColumns[4] значение 4
510               Записывает в SelectedColumns[5] значение 5
516     Объявляет — uint64 ContentSize = TotalSize;
517     Если (LinesToSkip > 0)
519       Обновляет Size операцией -= с Line.Len() + 1
520       Обновляет ContentSize операцией -= с Line.Len() + 1
522       Если (*DataPtr == '\r')
524         Операция — DataPtr++
526       Если (*DataPtr == '\n')
528         Операция — DataPtr++
532     Объявляет — int64 LineCount = 0;
533     Объявляет — int32 Count = 0;
534     Цикл с условием — while (*DataPtr != 0)
536       Цикл с условием — while (*DataPtr != 0 && *DataPtr != '\r' && *DataPtr != '\n')
538         Операция — Count++
539         Операция — DataPtr++
542       Если (Count > 0)
544         Операция — LineCount++
545         Записывает в Count значение 0
548       Если (*DataPtr == '\r')
550         Операция — DataPtr++
552       Если (*DataPtr == '\n')
554         Операция — DataPtr++
558     Записывает в EstimatedPointCount значение ContentSize * LineCount / Size
560     Вызывает FMemory::Free(Data)
561     Записывает в DataPtr значение nullptr
```

<a id="sym-198920"></a>

## FLidarPointCloudImportSettings_ASCII::ReadFileMinMaxColumns

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 566 · function

```
FVector2D FLidarPointCloudImportSettings_ASCII::ReadFileMinMaxColumns(TArray<int32> ColumnsToScan,bool bBestMatch)
```

AST · строки 566–678

```
569 Объявляет — bool bHasValidColumns = false;
570 Цикл — for (int32 i = 0; i < ColumnsToScan.Num(); i++)
572   Если (ColumnsToScan[i] > -1)
574     Записывает в bHasValidColumns значение true
575     Выходит из ближайшего цикла или switch — break;
579 Если (!bHasValidColumns)
581   Возвращает FVector2D::ZeroVector
584 Объявляет — FVector2D Result = FVector2D::ZeroVector;
586 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Filename));
587 Если (Reader)
589   Записывает в Result значение FVector2D(FLT_MAX, -FLT_MAX)
590   Объявляет — float Tmp = 0;
592   Объявляет — const int64 TotalSize = Reader->TotalSize();
593   Объявляет — int64 RemainingSize = TotalSize;
594   Объявляет — int64 RemainingLoadedSize = 0;
597   Объявляет — uint8 *Data = (uint8*)FMemory::Malloc(MAX_BUFFER_SIZE);
598   Объявляет — uint8 *DataPtr = nullptr;
600   Операция — PC_STREAMTEXTFILE
602   Объявляет — uint8 Iterator = 0;
603   Объявляет — bool bEndOfLine = false;
604   Объявляет — int64 LineNumber = 0;
605   Цикл с условием — while (RemainingLoadedSize > 0 && LineNumber < 100000)
607     Объявляет — const char* ChunkStart = (char*)DataPtr;
608     Цикл с условием — while (RemainingLoadedSize > 0 && *DataPtr != '\r' && *DataPtr != '\n' && *DataPtr != Delimiter[0])
610       Операция — DataPtr++
611       Операция — PC_STREAMTEXTFILE_WITHCHECK
615     Если (LineNumber >= LinesToSkip && ColumnsToScan.Contains(Iterator++))
617       Записывает в Tmp значение (float)atof(ChunkStart)
618       Записывает в Result.X значение FMath::Min(Result.X, Tmp)
619       Записывает в Result.Y значение FMath::Max(Result.Y, Tmp)
622     Если (*DataPtr == Delimiter[0])
624       Операция — DataPtr++
625       Операция — PC_STREAMTEXTFILE
627     Если (*DataPtr == '\r')
629       Операция — DataPtr++
630       Операция — PC_STREAMTEXTFILE
631       Записывает в bEndOfLine значение true
633     Если (*DataPtr == '\n')
635       Операция — DataPtr++
636       Операция — PC_STREAMTEXTFILE
637       Записывает в bEndOfLine значение true
640     Если (bEndOfLine)
642       Записывает в Iterator значение 0
643       Записывает в bEndOfLine значение false
644       Операция — LineNumber++
648   Вызывает Reader->Close()
649   Записывает в Reader значение nullptr
650   Вызывает FMemory::Free(Data)
651   Записывает в Data значение nullptr
652   Записывает в DataPtr значение nullptr
655 Если (bBestMatch)
657   Если (Result.X < 0)
659     Если (Result.Y > 32768)
659       Возвращает Result
660     Иначе
660       Если (Result.Y > 512)
660         Возвращает FVector2D(-32767, 32768)
661       Иначе
661         Если (Result.Y > 128)
661           Возвращает FVector2D(-511, 512)
662         Иначе
662           Возвращает FVector2D(-127, 128)
664   Иначе
666     Если (Result.Y > 65535)
666       Возвращает Result
667     Иначе
667       Если (Result.Y > 4095)
667         Возвращает FVector2D(0, 65535)
668       Иначе
668         Если (Result.Y > 1023)
668           Возвращает FVector2D(0, 4095)
669         Иначе
669           Если (Result.Y > 255)
669             Возвращает FVector2D(0, 1023)
670           Иначе
670             Если (Result.Y > 1)
670               Возвращает FVector2D(0, 255)
671             Иначе
671               Возвращает FVector2D(0, 1)
674 Иначе
676   Возвращает Result
```

<a id="sym-198921"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 701 · function

```
TSharedPtr<SWidget> FLidarPointCloudImportSettings_ASCII::GetWidget()
```

AST с фрагментами · строки 701–816

```
703 Вызывает Options.Empty()
704 Вызывает Options.Add(MakeShared<FString>(TEXT("- NONE -")))
706 Цикл — for (int32 i = 0; i < Columns.Num(); i++)
708   Вызывает Options.Add(MakeShared<FString>(*Columns[i]))
711 Объявляет — TSharedPtr<SVerticalBox> SettingsWidget;
715 Операция — SAssignNew(SettingsWidget, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock).Text(FText::Format(LOCTEXT("PointCount", "Estimated Point Count: {0}"), FText::AsNumber(EstimatedPointCount))).Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2, 10, 2, 2) [ SNew(STextBlock).Text(LOCTEXT("AssignColumns", "Specify data source for each property.")).Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) ADD_DROPDOWN(0, "Loc X") ADD_DROPDOWN(1, "Loc Y") ADD_DROPDOWN(2, "Loc Z") ADD_DROPDOWN(3, "Red") ADD_DROPDOWN(4, "Green") ADD_DROPDOWN(5, "Blue") ADD_DROPDOWN(6, "Intensity") ADD_DROPDOWN(7, "Norm X") ADD_DROPDOWN(8, "Norm Y") ADD_DROPDOWN(9, "Norm Z") ] + SVerticalBox::Slot() .AutoHeight() .Padding(2, 10, 2, 2) [ SNew(STextBlock).Text(LOCTEXT("RGBRange", "Specify color range to use for normalization. Leave both at 0 for auto-matching.")).Font(IDetailLayoutBuilder::GetDetailFont()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.65f) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PointCloudImportSettings_RGBRange_ToolTip", "Values outside the specified range will be clamped to either MIN or MAX value.\nLeaving both values at 0 will auto-determine the range.")) + SHorizontalBox::Slot() .Padding(2) .FillWidth(0.5f) [ SAssignNew(RGBRangeMin, SSpinBox<float>) .MinValue(-FLT_MAX) .MaxValue(FLT_MAX) .Value(RGBRange.X) .OnValueChanged_Lambda([this](float NewValue) { RGBRange.X = NewValue; }) ] + SHorizontalBox::Slot() .Padding(2) .FillWidth(0.5f) [ SAssignNew(RGBRangeMax, SSpinBox<float>) .MinValue(-FLT_MAX) .MaxValue(FLT_MAX) .Value(RGBRange.Y) .OnValueChanged_Lambda([this](float NewValue) { RGBRange.Y = NewValue; }) ] ] + SHorizontalBox::Slot() .FillWidth(0.125f) .Padding(2) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("GetMinMaxScal", "Scan")) .ToolTipText(LOCTEXT("GetMinMaxScan_ToolTip", "This will scan through the file to determine the min and max values.")) .OnClicked_Lambda([this]() { RGBRange = ReadFileMinMaxColumns({ SelectedColumns[3], SelectedColumns[4], SelectedColumns[5] }, false); RGBRangeMin->SetValue(RGBRange.X); RGBRangeMax->SetValue(RGBRange.Y); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .FillWidth(0.225f) .Padding(2) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("GetMinMaxMatch", "Scan & Match")) .ToolTipText(LOCTEXT("GetMinMaxMatch_ToolTip", "This will scan through the file to determine the min and max values. Best matching range will be chosen.")) .OnClicked_Lambda([this]() { RGBRange = ReadFileMinMaxColumns({ SelectedColumns[3], SelectedColumns[4], SelectedColumns[5] }, true); RGBRangeMin->SetValue(RGBRange.X); RGBRangeMax->SetValue(RGBRange.Y); return FReply::Handled(); }) ] ]
815 Возвращает SettingsWidget
```

<a id="sym-198922"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 767 · function

```
FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710202(float NewValue)
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — [this]
767 Записывает в RGBRange.X значение NewValue
```

<a id="sym-198923"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 777 · function

```
FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710302(float NewValue)
```

Лямбда AST · строки 777–777

```
777 Захват лямбды — [this]
777 Записывает в RGBRange.Y значение NewValue
```

<a id="sym-198924"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 789 · function

```
FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710402()
```

Лямбда AST · строки 789–794

```
788 Захват лямбды — [this]
790 Записывает в RGBRange значение ReadFileMinMaxColumns({ SelectedColumns[3], SelectedColumns[4], SelectedColumns[5] }, false)
791 Вызывает RGBRangeMin->SetValue(RGBRange.X)
792 Вызывает RGBRangeMax->SetValue(RGBRange.Y)
793 Возвращает FReply::Handled()
```

<a id="sym-198925"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 805 · function

```
FLidarPointCloudImportSettings_ASCII::GetWidget::__anon873ac6710502()
```

Лямбда AST · строки 805–810

```
804 Захват лямбды — [this]
806 Записывает в RGBRange значение ReadFileMinMaxColumns({ SelectedColumns[3], SelectedColumns[4], SelectedColumns[5] }, true)
807 Вызывает RGBRangeMin->SetValue(RGBRange.X)
808 Вызывает RGBRangeMax->SetValue(RGBRange.Y)
809 Возвращает FReply::Handled()
```

<a id="sym-198926"></a>

## FLidarPointCloudImportSettings_ASCII::HandleGenerateWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_ASCII.cpp, строка 818 · function

```
TSharedRef<SWidget> FLidarPointCloudImportSettings_ASCII::HandleGenerateWidget(FString Item) const
```

AST · строки 818–823

```
820 Объявляет — TSharedPtr<STextBlock> NewItem = SNew(STextBlock).Text(FText::FromString(Item)).Font(IDetailLayoutBuilder::GetDetailFont());
821 Вызывает NewItem->SetMargin(FMargin(2, 2, 5, 2))
822 Возвращает NewItem.ToSharedRef()
```

<a id="sym-198927"></a>

## FE57PoseTransform::FE57PoseTransform

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 34 · function

```
FE57PoseTransform::FE57PoseTransform()
```

AST · строки 34–38

```
35 Инициализирует — : Rotation(FQuat::Identity) , Translation(FVector::ZeroVector)
37 Пустое тело функции.
```

<a id="sym-198928"></a>

## FE57Wrapper::FE57Wrapper

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 48 · function

```
FE57Wrapper::FE57Wrapper()
```

AST · строки 48–48

```
48 Инициализирует — : ImageFile(nullptr)
48 Пустое тело функции.
```

<a id="sym-198929"></a>

## FE57Wrapper::~FE57Wrapper

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 49 · function

```
FE57Wrapper::~FE57Wrapper()
```

Передаёт управление CloseFile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает CloseFile()
```

<a id="sym-198930"></a>

## FE57Wrapper::OpenFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 54 · function

```
bool FE57Wrapper::OpenFile(const FString & Filename)
```

AST с фрагментами · строки 54–59

```
56 Фрагмент с неоднозначным синтаксисом — LOADFUNC(void*, OpenFile, const char*)
56 Операция — ;
57 Записывает в ImageFile значение hOpenFile(TCHAR_TO_ANSI(*Filename.Replace(TEXT("\\"), TEXT("/"))))
58 Возвращает !!ImageFile
```

<a id="sym-198931"></a>

## FE57Wrapper::CloseFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 61 · function

```
void FE57Wrapper::CloseFile()
```

AST с фрагментами · строки 61–68

```
63 Если (ImageFile)
65   Фрагмент с неоднозначным синтаксисом — LOADFUNC(void, CloseFile, void*&)
65   Операция — ;
66   Вызывает hCloseFile(ImageFile)
```

<a id="sym-198932"></a>

## FE57Wrapper::GetNumPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 70 · function

```
int64 FE57Wrapper::GetNumPoints()
```

AST с фрагментами · строки 70–81

```
72 Если (ImageFile)
74   Фрагмент с неоднозначным синтаксисом — LOADFUNC(int64, GetNumPoints, void*)
74   Операция — ;
75   Возвращает hGetNumPoints(ImageFile)
77 Иначе
79   Возвращает -1
```

<a id="sym-198933"></a>

## FE57Wrapper::GetNumScans

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 83 · function

```
uint32 FE57Wrapper::GetNumScans()
```

AST с фрагментами · строки 83–94

```
85 Если (ImageFile)
87   Фрагмент с неоднозначным синтаксисом — LOADFUNC(uint32, GetNumScans, void*)
87   Операция — ;
88   Возвращает hGetNumScans(ImageFile)
90 Иначе
92   Возвращает -1
```

<a id="sym-198934"></a>

## FE57Wrapper::GetBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 96 · function

```
FBox FE57Wrapper::GetBounds(uint32 ScanID)
```

AST с фрагментами · строки 96–107

```
98 Если (ImageFile)
100   Фрагмент с неоднозначным синтаксисом — LOADFUNC(FBox, GetBounds, void*, uint32)
100   Операция — ;
101   Возвращает hGetBounds(ImageFile, ScanID)
103 Иначе
105   Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-198935"></a>

## FE57Wrapper::GetPoseTransform

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 109 · function

```
FE57PoseTransform FE57Wrapper::GetPoseTransform(uint32 ScanID)
```

AST с фрагментами · строки 109–120

```
111 Если (ImageFile)
113   Фрагмент с неоднозначным синтаксисом — LOADFUNC(FE57PoseTransform, GetPoseTransform, void*, uint32)
113   Операция — ;
114   Возвращает hGetPoseTransform(ImageFile, ScanID)
116 Иначе
118   Возвращает FE57PoseTransform()
```

<a id="sym-198936"></a>

## FE57Wrapper::GetFirstLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 122 · function

```
void FE57Wrapper::GetFirstLocation(FVector & OutLocation,FE57PoseTransform & OutTransform)
```

AST с фрагментами · строки 122–129

```
124 Если (ImageFile)
126   Фрагмент с неоднозначным синтаксисом — LOADFUNC(void, GetFirstLocation, void*, FVector&, FE57PoseTransform&)
126   Операция — ;
127   Возвращает hGetFirstLocation(ImageFile, OutLocation, OutTransform)
```

<a id="sym-198937"></a>

## FE57Wrapper::ReadPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 131 · function

```
void FE57Wrapper::ReadPoints(void * Buffer,uint32 BatchSize,FBatchCallback InBatchCallback)
```

AST с фрагментами · строки 131–138

```
133 Если (ImageFile)
135   Фрагмент с неоднозначным синтаксисом — LOADFUNC(void, ReadPoints, void*, void*, uint32, void*, void*)
135   Операция — ;
136   Вызывает hReadPoints(ImageFile, Buffer, BatchSize, &ReadPointsCallbackFunc, &InBatchCallback)
```

<a id="sym-198938"></a>

## FE57Wrapper::ReadPointsCallbackFunc

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 141 · function

```
bool FE57Wrapper::ReadPointsCallbackFunc(uint32 ScanID,uint32 NumPointsRead,bool bHasRGB,bool bHasIntensity,FE57PoseTransform Transform,FBatchCallback * Callback)
```

AST · строки 141–144

```
143 Возвращает (*Callback)(ScanID, NumPointsRead, bHasRGB, bHasIntensity, Transform)
```

<a id="sym-198939"></a>

## FE57Wrapper::GetDLLHandle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 146 · function

```
void * FE57Wrapper::GetDLLHandle()
```

AST · строки 146–160

```
148 Объявляет — static void* v_dllHandle = nullptr;
150 Если (!v_dllHandle)
152   Объявляет — FString DllDirectory = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("LidarPointCloud"))->GetBaseDir(), TEXT("Source/ThirdParty/LibE57"));
153   Ветка препроцессора — #if PLATFORM_WINDOWS
154     Вызывает FPlatformProcess::GetDllHandle(*FPaths::Combine(DllDirectory, TEXT("Win64/xerces-c_3_2.dll")))
155     Записывает в v_dllHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(DllDirectory, TEXT("Win64/E57UE4.dll")))
159 Возвращает v_dllHandle
```

<a id="sym-198940"></a>

## ULidarPointCloudFileIO_E57::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 165 · function

```
bool ULidarPointCloudFileIO_E57::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

AST · строки 165–270

```
167 Объявляет — FScopeLock DllLock(&_E57DLLLock);
169 Объявляет — FE57Wrapper Reader;
170 Если (!Reader.OpenFile(Filename))
172   Вызывает PC_ERROR("ULidarPointCloudFileIO_E57: Cannot create reader for file: '%s'", *Filename)
173   Возвращает false
176 Объявляет — const int64 TotalPointsToRead = Reader.GetNumPoints();
178 Если (TotalPointsToRead < 1)
180   Вызывает PC_ERROR("ULidarPointCloudFileIO_E57: Incorrect number of points: %lld", TotalPointsToRead)
181   Возвращает false
184 Вызывает OutImportResults.SetMaxProgressCounter(TotalPointsToRead)
186 Объявляет — const float ImportScale = GetDefault<ULidarPointCloudSettings>()->ImportScale;
189 Вызывает OutImportResults.Bounds.Init()
190 Вызывает OutImportResults.Points.Empty()
194 Объявляет — FE57PoseTransform Transform;
195 Вызывает Reader.GetFirstLocation(OutImportResults.OriginalCoordinates, Transform)
197 Записывает в OutImportResults.OriginalCoordinates значение (Transform.Rotation.RotateVector(OutImportResults.OriginalCoordinates) + Transform.Translation) * ImportScale
198 Записывает в OutImportResults.OriginalCoordinates.Y значение -OutImportResults.OriginalCoordinates.Y
201 Объявляет — FCriticalSection SyncLock;
202 Объявляет — TArray<TFuture<void>> ThreadResults;
204 Объявляет — constexpr int64 MaxBufferSize = 2000000LL;
205 Объявляет — const uint32 MaxPointsToRead = FMath::Min(TotalPointsToRead, MaxBufferSize);
207 Объявляет — static FLidarPointCloudDataBufferManager BufferManager(MaxBufferSize * sizeof(FE57Point));
208 Объявляет — FLidarPointCloudDataBuffer* Buffer = BufferManager.GetFreeBuffer();
211 Вызывает Reader.ReadPoints(Buffer->GetData(), MaxPointsToRead, [Buffer, &OutImportResults, ImportScale, &SyncLock, &ThreadResults](uint32 ScanID, uint32 NumPointsRead, bool bHasRGB, bool bHasIntensity, FE57PoseTransform Transform) { FLidarPointCloudDataBuffer* ThreadBuffer = BufferManager.GetFreeBuffer(); FMemory::Memcpy(ThreadBuffer->GetData(), Buffer->GetData(), NumPointsRead * sizeof(FE57Point)); ThreadResults.Add(Async(EAsyncExecution::Thread, [NumPointsRead, bHasRGB, bHasIntensity, Transform, &OutImportResults, ImportScale, &SyncLock, ThreadBuffer]{ TArray64<FLidarPointCloudPoint> Points; Points.Reserve(NumPointsRead); FBox Bounds(EForceInit::ForceInit); for (FE57Point* Data = (FE57Point*)ThreadBuffer->GetData(), *DataEnd = Data + NumPointsRead; Data != DataEnd; ++Data) { // Apply transformations Data->Location = (Transform.Rotation.RotateVector(Data->Location) + Transform.Translation) * ImportScale; Data->Location.Y = -Data->Location.Y; // Shift to protect from precision loss Data->Location -= OutImportResults.OriginalCoordinates; Bounds += Data->Location; if (!bHasRGB) { Data->Color.R = Data->Color.G = Data->Color.B = 255; } if(!bHasIntensity) { Data->Color.A = 255; } Points.Emplace((FVector3f)Data->Location, Data->Color, true, 0, FLidarPointCloudNormal(Data->Normal)); } ThreadBuffer->MarkAsFree(); // Data Sync FScopeLock Sync(&SyncLock); OutImportResults.AddPointsBulk(Points); OutImportResults.Bounds += Bounds; })); return !OutImportResults.IsCancelled(); })
258 Вызывает Buffer->MarkAsFree()
261 Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
263   Вызывает ThreadResult.Get()
267 Вызывает OutImportResults.IncrementProgressCounter(TotalPointsToRead)
269 Возвращает !OutImportResults.IsCancelled()
```

<a id="sym-198941"></a>

## ULidarPointCloudFileIO_E57::HandleImport::__anon485c52590102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 213 · function

```
ULidarPointCloudFileIO_E57::HandleImport::__anon485c52590102(uint32 ScanID, uint32 NumPointsRead, bool bHasRGB, bool bHasIntensity, FE57PoseTransform Transform)
```

Лямбда AST · строки 213–256

```
212 Захват лямбды — [Buffer, &OutImportResults, ImportScale, &SyncLock, &ThreadResults]
214 Объявляет — FLidarPointCloudDataBuffer* ThreadBuffer = BufferManager.GetFreeBuffer();
215 Вызывает FMemory::Memcpy(ThreadBuffer->GetData(), Buffer->GetData(), NumPointsRead * sizeof(FE57Point))
217 Вызывает ThreadResults.Add(Async(EAsyncExecution::Thread, [NumPointsRead, bHasRGB, bHasIntensity, Transform, &OutImportResults, ImportScale, &SyncLock, ThreadBuffer]{ TArray64<FLidarPointCloudPoint> Points; Points.Reserve(NumPointsRead); FBox Bounds(EForceInit::ForceInit); for (FE57Point* Data = (FE57Point*)ThreadBuffer->GetData(), *DataEnd = Data + NumPointsRead; Data != DataEnd; ++Data) { // Apply transformations Data->Location = (Transform.Rotation.RotateVector(Data->Location) + Transform.Translation) * ImportScale; Data->Location.Y = -Data->Location.Y; // Shift to protect from precision loss Data->Location -= OutImportResults.OriginalCoordinates; Bounds += Data->Location; if (!bHasRGB) { Data->Color.R = Data->Color.G = Data->Color.B = 255; } if(!bHasIntensity) { Data->Color.A = 255; } Points.Emplace((FVector3f)Data->Location, Data->Color, true, 0, FLidarPointCloudNormal(Data->Normal)); } ThreadBuffer->MarkAsFree(); // Data Sync FScopeLock Sync(&SyncLock); OutImportResults.AddPointsBulk(Points); OutImportResults.Bounds += Bounds; }))
255 Возвращает !OutImportResults.IsCancelled()
```

<a id="sym-198942"></a>

## ULidarPointCloudFileIO_E57::HandleImport::__anon485c52590102::__anon485c52590202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_E57.cpp, строка 217 · function

```
ULidarPointCloudFileIO_E57::HandleImport::__anon485c52590102::__anon485c52590202
```

Лямбда AST · строки 217–253

```
217 Захват лямбды — [NumPointsRead, bHasRGB, bHasIntensity, Transform, &OutImportResults, ImportScale, &SyncLock, ThreadBuffer]
218 Объявляет — TArray64<FLidarPointCloudPoint> Points;
219 Вызывает Points.Reserve(NumPointsRead)
220 Объявляет — FBox Bounds(EForceInit::ForceInit);
222 Цикл — for (FE57Point* Data = (FE57Point*)ThreadBuffer->GetData(), *DataEnd = Data + NumPointsRead; Data != DataEnd; ++Data)
225   Записывает в Data->Location значение (Transform.Rotation.RotateVector(Data->Location) + Transform.Translation) * ImportScale
226   Записывает в Data->Location.Y значение -Data->Location.Y
229   Обновляет Data->Location операцией -= с OutImportResults.OriginalCoordinates
231   Обновляет Bounds операцией += с Data->Location
233   Если (!bHasRGB)
235     Записывает в Data->Color.R значение Data->Color.G = Data->Color.B = 255
238   Если (!bHasIntensity)
240     Записывает в Data->Color.A значение 255
243   Вызывает Points.Emplace((FVector3f)Data->Location, Data->Color, true, 0, FLidarPointCloudNormal(Data->Normal))
246 Вызывает ThreadBuffer->MarkAsFree()
249 Объявляет — FScopeLock Sync(&SyncLock);
251 Вызывает OutImportResults.AddPointsBulk(Points)
252 Обновляет OutImportResults.Bounds операцией += с Bounds
```

<a id="sym-198943"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::FLidarPointCloudFileIO_LAS_PublicHeaderBlock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 69 · function

```
FLidarPointCloudFileIO_LAS_PublicHeaderBlock::FLidarPointCloudFileIO_LAS_PublicHeaderBlock()
```

AST · строки 69–89

```
71 Вызывает FMemory::Memzero(this, sizeof(FLidarPointCloudFileIO_LAS_PublicHeaderBlock))
73 Записывает в VersionMajor значение 1
74 Записывает в VersionMinor значение 2
76 Объявляет — const char* _SystemIdentifier = "Unreal Engine 4";
77 Вызывает FMemory::Memcpy(SystemIdentifier, _SystemIdentifier, 15)
79 Объявляет — const char* _GeneratingSoftware = "LiDAR Point Cloud Plugin";
80 Вызывает FMemory::Memcpy(GeneratingSoftware, _GeneratingSoftware, 24)
82 Записывает в FileCreationDayofYear значение FDateTime::Now().GetDayOfYear()
83 Записывает в FileCreationYear значение FDateTime::Now().GetYear()
85 Записывает в HeaderSize значение OffsetToPointData = 227
87 Записывает в PointDataRecordFormat значение 2
88 Записывает в PointDataRecordLength значение 26
```

<a id="sym-198944"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::IsValid

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 91 · function

```
bool FLidarPointCloudFileIO_LAS_PublicHeaderBlock::IsValid()
```

AST · строки 91–94

```
93 Возвращает VersionMajor > 0 || VersionMinor > 0
```

<a id="sym-198945"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetNumberOfPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 96 · function

```
uint64 FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetNumberOfPoints()
```

AST · строки 96–99

```
98 Возвращает VersionMinor < 4 ? LegacyNumberOfPointRecords : NumberOfPointRecords
```

<a id="sym-198946"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::SetNumberOfPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 101 · function

```
void FLidarPointCloudFileIO_LAS_PublicHeaderBlock::SetNumberOfPoints(uint64 NewNumberOfPoints)
```

AST · строки 101–111

```
103 Записывает в LegacyNumberOfPointRecords значение NumberOfPointRecords = NewNumberOfPoints
106 Если (NewNumberOfPoints > UINT32_MAX)
108   Записывает в VersionMinor значение 4
109   Записывает в HeaderSize значение OffsetToPointData = 375
```

<a id="sym-198947"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::SetBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 113 · function

```
void FLidarPointCloudFileIO_LAS_PublicHeaderBlock::SetBounds(const FVector & InMin,const FVector & InMax)
```

AST · строки 113–121

```
115 Записывает в Min значение InMin
116 Записывает в Max значение InMax
117 Записывает в Offset значение InMin
119 Объявляет — FVector Size = Max - Min;
120 Записывает в ScaleFactor значение FVector(FMath::Pow(2.0, FMath::CeilToInt(FMath::Log2(Size.X)) - 31), FMath::Pow(2.0, FMath::CeilToInt(FMath::Log2(Size.Y)) - 31), FMath::Pow(2.0, FMath::CeilToInt(FMath::Log2(Size.Z)) - 31))
```

<a id="sym-198948"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::HasValidBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 123 · function

```
bool FLidarPointCloudFileIO_LAS_PublicHeaderBlock::HasValidBounds()
```

AST · строки 123–126

```
125 Возвращает (Max.X > Min.X || (Max.X == Min.X && Max.X != 0)) && (Max.Y > Min.Y || (Max.Y == Min.Y && Max.Y != 0)) && (Max.Z > Min.Z || (Max.Z == Min.Z && Max.Z != 0))
```

<a id="sym-198949"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::HasRGB

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 128 · function

```
bool FLidarPointCloudFileIO_LAS_PublicHeaderBlock::HasRGB()
```

AST · строки 128–142

```
130 Выбор ветви — switch (PointDataRecordFormat)
132   Ветка 2
133   Ветка 3
134   Ветка 5
135   Ветка 7
136   Ветка 8
137   Ветка 10
138     Возвращает true
141 Возвращает false
```

<a id="sym-198950"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetRGBOffset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 144 · function

```
int32 FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetRGBOffset()
```

AST · строки 144–162

```
146 Выбор ветви — switch (PointDataRecordFormat)
148   Ветка 2
149     Возвращает 20
151   Ветка 3
152   Ветка 5
153     Возвращает 28
155   Ветка 7
156   Ветка 8
157   Ветка 10
158     Возвращает 30
161 Возвращает 0
```

<a id="sym-198951"></a>

## FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetClassificationOffset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 164 · function

```
int32 FLidarPointCloudFileIO_LAS_PublicHeaderBlock::GetClassificationOffset()
```

AST · строки 164–167

```
166 Возвращает PointDataRecordFormat < 6 ? 15 : 16
```

<a id="sym-198952"></a>

## operator <<

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 170 · function

```
FArchive & operator <<(FArchive & Ar,FLidarPointCloudFileIO_LAS_PublicHeaderBlock & Header)
```

Границы Ctags · строки 170–218

```
173 Объявляет — uint32 FileSignature = 1179861324;
174 Операция — Ar << FileSignature
175 Операция — Ar << Header.FileSourceID
176 Операция — Ar << Header.GlobalEncoding
177 Операция — Ar << Header.ProjectID_GUIDData1 << Header.ProjectID_GUIDData2 << Header.ProjectID_GUIDData3
178 Вызывает Ar.Serialize(&Header.ProjectID_GUIDData4, 8)
179 Операция — Ar << Header.VersionMajor << Header.VersionMinor
180 Вызывает Ar.Serialize(&Header.SystemIdentifier, 32)
181 Вызывает Ar.Serialize(&Header.GeneratingSoftware, 32)
182 Операция — Ar << Header.FileCreationDayofYear << Header.FileCreationYear
183 Операция — Ar << Header.HeaderSize << Header.OffsetToPointData
184 Операция — Ar << Header.NumberOfVLRs
185 Операция — Ar << Header.PointDataRecordFormat
186 Операция — Ar << Header.PointDataRecordLength
187 Операция — Ar << Header.LegacyNumberOfPointRecords
188 Вызывает Ar.Serialize(&Header.LegacyNumberOfPointsByReturn, 20)
189 Операция — Ar << Header.ScaleFactor << Header.Offset
190 Операция — Ar << Header.Max << Header.Min
193 Если (Header.VersionMinor < 4 || !Header.HasValidBounds())
195   Объявляет — FVector Min = Header.Min;
196   Объявляет — FVector Max = Header.Max;
198   Записывает в Header.Max.X значение Max.X
199   Записывает в Header.Max.Y значение Max.Z
200   Записывает в Header.Max.Z значение Min.Y
201   Записывает в Header.Min.X значение Max.Y
202   Записывает в Header.Min.Y значение Min.X
203   Записывает в Header.Min.Z значение Min.Z
206 Если (Header.VersionMinor >= 3)
208   Операция — Ar << Header.StartOfWaveformDataPacketRecord
211 Если (Header.VersionMinor >= 4)
213   Операция — Ar << Header.StartOfFirstEVLR << Header.NumberOfEVLRs << Header.NumberOfPointRecords
214   Вызывает Ar.Serialize(&Header.NumberOfPointsByReturn, 120)
217 Возвращает Ar
```

<a id="sym-198953"></a>

## FLASZipWrapper::FLASZipWrapper

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 314 · function

```
FLASZipWrapper::FLASZipWrapper()
```

AST · строки 314–320

```
315 Инициализирует — : laszip_ptr(nullptr) , point(nullptr)
318 Объявляет — static laszip_create_def laszip_create = (laszip_create_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_create"));
319 Вызывает laszip_create(&laszip_ptr)
```

<a id="sym-198954"></a>

## FLASZipWrapper::~FLASZipWrapper

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 321 · function

```
FLASZipWrapper::~FLASZipWrapper()
```

AST · строки 321–339

```
323 Если (!!laszip_ptr)
325   Если (Mode == Reader)
327     Объявляет — static laszip_close_reader_def laszip_close_reader = (laszip_close_reader_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_close_reader"));
328     Вызывает laszip_close_reader(laszip_ptr)
330   Иначе
332     Объявляет — static laszip_close_writer_def laszip_close_writer = (laszip_close_writer_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_close_writer"));
333     Вызывает laszip_close_writer(laszip_ptr)
336   Объявляет — static laszip_destroy_def laszip_destroy = (laszip_destroy_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_destroy"));
337   Вызывает laszip_destroy(laszip_ptr)
```

<a id="sym-198955"></a>

## FLASZipWrapper::OpenFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 341 · function

```
bool FLASZipWrapper::OpenFile(const FString & Filename,OpenFileMode InMode)
```

AST · строки 341–356

```
343 Объявляет — FString ConvertedPath = Filename.Replace(TEXT("\\"), TEXT("/"));
344 Записывает в Mode значение InMode
345 Если (Mode == Reader)
347   Объявляет — static laszip_open_reader_def laszip_open_reader = (laszip_open_reader_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_open_reader"));
348   Объявляет — int32 is_compressed = 1;
349   Возвращает !laszip_open_reader(laszip_ptr, TCHAR_TO_ANSI(*ConvertedPath), &is_compressed)
351 Иначе
353   Объявляет — static laszip_open_writer_def laszip_open_writer = (laszip_open_writer_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_open_writer"));
354   Возвращает !laszip_open_writer(laszip_ptr, TCHAR_TO_ANSI(*ConvertedPath), 1)
```

<a id="sym-198956"></a>

## FLASZipWrapper::ReadHeader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 358 · function

```
bool FLASZipWrapper::ReadHeader(FLidarPointCloudFileIO_LAS_PublicHeaderBlock * & OutHeader)
```

AST · строки 358–377

```
360 Объявляет — static laszip_get_header_pointer_def laszip_get_header_pointer = (laszip_get_header_pointer_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_get_header_pointer"));
361 Объявляет — bool bSuccess = !laszip_get_header_pointer(laszip_ptr, &OutHeader);
363 Если (bSuccess)
366   Объявляет — FVector Min = OutHeader->Min;
367   Объявляет — FVector Max = OutHeader->Max;
368   Записывает в OutHeader->Min.X значение Min.Y
369   Записывает в OutHeader->Min.Y значение Max.X
370   Записывает в OutHeader->Min.Z значение Max.Z
371   Записывает в OutHeader->Max.X значение Min.X
372   Записывает в OutHeader->Max.Y значение Min.Z
373   Записывает в OutHeader->Max.Z значение Max.Y
376 Возвращает bSuccess
```

<a id="sym-198957"></a>

## FLASZipWrapper::ReadHeader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 379 · function

```
bool FLASZipWrapper::ReadHeader(FLidarPointCloudFileIO_LAS_PublicHeaderBlock & OutHeader)
```

AST · строки 379–389

```
381 Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock* Header;
382 Если (ReadHeader(Header))
384   Записывает в OutHeader значение *Header
385   Возвращает true
388 Возвращает false
```

<a id="sym-198958"></a>

## FLASZipWrapper::SetHeader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 391 · function

```
bool FLASZipWrapper::SetHeader(FLidarPointCloudFileIO_LAS_PublicHeaderBlock & Header)
```

AST · строки 391–406

```
393 Объявляет — static laszip_set_header_def laszip_set_header = (laszip_set_header_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_set_header"));
396 Объявляет — FVector Min = Header.Min;
397 Объявляет — FVector Max = Header.Max;
398 Записывает в Header.Min.X значение Max.X
399 Записывает в Header.Min.Y значение Min.X
400 Записывает в Header.Min.Z значение Max.Y
401 Записывает в Header.Max.X значение Min.Y
402 Записывает в Header.Max.Y значение Max.Z
403 Записывает в Header.Max.Z значение Min.Z
405 Возвращает !laszip_set_header(laszip_ptr, &Header)
```

<a id="sym-198959"></a>

## FLASZipWrapper::ReadNextPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 408 · function

```
bool FLASZipWrapper::ReadNextPoint(FLASZipPoint & OutPoint)
```

AST · строки 408–425

```
410 Объявляет — static laszip_get_point_pointer_def laszip_get_point_pointer = (laszip_get_point_pointer_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_get_point_pointer"));
411 Объявляет — static laszip_read_point_def laszip_read_point = (laszip_read_point_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_read_point"));
413 Если (!point)
415   Вызывает laszip_get_point_pointer(laszip_ptr, &point)
418 Если (!laszip_read_point(laszip_ptr))
420   Записывает в OutPoint значение *point
421   Возвращает true
424 Возвращает false
```

<a id="sym-198960"></a>

## FLASZipWrapper::WritePoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 427 · function

```
bool FLASZipWrapper::WritePoint(FLASZipPoint & Point)
```

AST · строки 427–433

```
429 Объявляет — static laszip_set_point_def laszip_set_point = (laszip_set_point_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_set_point"));
430 Объявляет — static laszip_write_point_def laszip_write_point = (laszip_write_point_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_write_point"));
432 Возвращает !laszip_set_point(laszip_ptr, &Point) && !laszip_write_point(laszip_ptr)
```

<a id="sym-198961"></a>

## FLASZipWrapper::Seek

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 435 · function

```
void FLASZipWrapper::Seek(int64 Position)
```

AST · строки 435–439

```
437 Объявляет — static laszip_seek_point_def laszip_seek_point = (laszip_seek_point_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_seek_point"));
438 Вызывает laszip_seek_point(laszip_ptr, Position)
```

<a id="sym-198962"></a>

## FLASZipWrapper::GetError

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 441 · function

```
FString FLASZipWrapper::GetError()
```

AST · строки 441–454

```
443 Объявляет — static laszip_get_error_def laszip_get_error = (laszip_get_error_def)FPlatformProcess::GetDllExport(GetDLLHandle(), TEXT("laszip_get_error"));
445 Объявляет — FString Error;
447 Объявляет — char* _Error;
448 Если (!laszip_get_error(laszip_ptr, &_Error))
450   Записывает в Error значение FString(_Error)
453 Возвращает Error
```

<a id="sym-198963"></a>

## FLASZipWrapper::GetDLLHandle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 457 · function

```
void * FLASZipWrapper::GetDLLHandle()
```

AST · строки 457–472

```
459 Объявляет — static void* v_dllHandle = nullptr;
461 Если (!v_dllHandle)
463   Объявляет — FString DllDirectory = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("LidarPointCloud"))->GetBaseDir(), TEXT("Source/ThirdParty/LasZip"));
464   Ветка препроцессора — #if PLATFORM_MAC
465     Записывает в v_dllHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(DllDirectory, TEXT("Mac/laszip.dylib")))
466     Ветка препроцессора — #elif PLATFORM_WINDOWS
467       Записывает в v_dllHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(DllDirectory, TEXT("Win64/laszip.dll")))
471 Возвращает v_dllHandle
```

<a id="sym-198964"></a>

## ULidarPointCloudFileIO_LAS::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 476 · function

```
bool ULidarPointCloudFileIO_LAS::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

AST с фрагментами · строки 476–494

```
478 Объявляет — const FString Extension = FPaths::GetExtension(Filename).ToLower();
480 Если (Extension.Equals("las"))
482   Возвращает HandleImportLAS(Filename, OutImportResults)
484 Ветка препроцессора — #if LASZIPSUPPORTED
485   Объявляет — else if (Extension.Equals("laz"))
487   Возвращает HandleImportLAZ(Filename, OutImportResults)
490 Операция — else { return false; }
```

<a id="sym-198965"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 496 · function

```
bool ULidarPointCloudFileIO_LAS::HandleImportLAS(const FString & Filename,FLidarPointCloudImportResults & OutImportResults)
```

AST · строки 496–725

```
498 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Filename));
499 Если (!Reader)
501   Вызывает PC_ERROR("LiDAR LAS Importer: Cannot create reader for file: '%s'", *Filename)
502   Возвращает false
505 Объявляет — int64 TotalSize = Reader->TotalSize();
507 Если (TotalSize < 227)
509   Вызывает PC_ERROR("LiDAR LAS Importer: Incorrect file size: %lld", TotalSize)
510   Возвращает false
513 Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
514 Операция — (*Reader) << Header
516 Если (!Header.IsValid())
518   Вызывает PC_ERROR("LiDAR LAS Importer: Incorrect header")
519   Возвращает false
522 Объявляет — int64 TotalPointsToRead = Header.GetNumberOfPoints();
524 Если (TotalPointsToRead < 1)
526   Вызывает PC_ERROR("LiDAR LAS Importer: Incorrect number of points: %lld", TotalPointsToRead)
527   Возвращает false
530 Вызывает OutImportResults.SetMaxProgressCounter(TotalPointsToRead)
532 Объявляет — const bool bUseConcurrentImport = SupportsConcurrentInsertion(Filename);
534 Объявляет — bool bHasIntensityData = false;
535 Объявляет — uint8 IntensityBitShift = 0;
536 Объявляет — uint8 RGBBitShift = 0;
538 Объявляет — const bool bHasRGB = Header.HasRGB();
539 Объявляет — const int32 RGBOffset = Header.GetRGBOffset();
540 Объявляет — const int32 ClassificationOffset = Header.GetClassificationOffset();
542 Объявляет — const float ImportScale = GetDefault<ULidarPointCloudSettings>()->ImportScale;
545 Объявляет — const int64 MaxPointsToRead = FMath::Min(TotalPointsToRead, 2000000LL);
549 Объявляет — uint16 MaxIntensity = 0;
550 Объявляет — uint16 MaxRGB = 0;
551 Объявляет — bool bFirstPointSet = false;
554 Вызывает Reader->Seek(Header.OffsetToPointData)
557 Объявляет — int64 PointsToRead = FMath::Min(1000000LL, TotalPointsToRead);
560 Объявляет — TArray<uint8> Data;
561 Вызывает Data.AddUninitialized(PointsToRead * Header.PointDataRecordLength)
564 Вызывает Reader->Serialize(Data.GetData(), Data.Num())
566 Цикл — for (uint8* DataPtr = Data.GetData(), *DataEnd = DataPtr + Data.Num(); DataPtr != DataEnd; DataPtr += Header.PointDataRecordLength)
568   Объявляет — const FLidarPointCloudFileIO_LAS_PointDataRecordFormat0* Record = (FLidarPointCloudFileIO_LAS_PointDataRecordFormat0*)DataPtr;
570   Записывает в MaxIntensity значение FMath::Max(MaxIntensity, Record->Intensity)
572   Если (bHasRGB)
574     Объявляет — const FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB* RecordRGB = (FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB*)(DataPtr + RGBOffset);
575     Записывает в MaxRGB значение FMath::Max(MaxRGB, FMath::Max3(RecordRGB->Red, RecordRGB->Green, RecordRGB->Blue))
578   Если (!bFirstPointSet)
580     Записывает в OutImportResults.OriginalCoordinates значение FVector(Header.ScaleFactor.X * Record->Location.X + Header.Offset.X, Header.ScaleFactor.Y * Record->Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Record->Location.Z + Header.Offset.Z) * ImportScale
583     Записывает в OutImportResults.OriginalCoordinates.Y значение -OutImportResults.OriginalCoordinates.Y
584     Записывает в bFirstPointSet значение true
588 Записывает в bHasIntensityData значение MaxIntensity > 0
589 Записывает в IntensityBitShift значение MaxIntensity > 255 ? MaxIntensity > 4095 ? 8 : 4 : 0
590 Записывает в RGBBitShift значение MaxRGB > 255 ? MaxRGB > 4095 ? 8 : 4 : 0
593 Если (bUseConcurrentImport)
595   Объявляет — FBox Bounds(Header.Min * ImportScale, Header.Max * ImportScale);
598   Объявляет — const double Tmp = Bounds.Min.Y;
599   Записывает в Bounds.Min.Y значение -Bounds.Max.Y
600   Записывает в Bounds.Max.Y значение -Tmp
602   Вызывает OutImportResults.InitializeOctree(Bounds)
608 Вызывает Reader->Seek(Header.OffsetToPointData)
610 Объявляет — int64 PointsRead = 0;
613 Вызывает OutImportResults.Points.Empty(bUseConcurrentImport ? 0 : TotalPointsToRead)
614 Вызывает OutImportResults.ClassificationsImported.Empty()
617 Объявляет — FCriticalSection PointsLock;
618 Объявляет — TArray<TFuture<void>> ThreadResults;
619 Объявляет — FLidarPointCloudDataBufferManager BufferManager(MaxPointsToRead * Header.PointDataRecordLength, FPlatformMisc::NumberOfCoresIncludingHyperthreads() - 1);
622 Цикл с условием — while (PointsRead < TotalPointsToRead && !OutImportResults.IsCancelled())
624   Объявляет — FLidarPointCloudDataBuffer* Buffer = BufferManager.GetFreeBuffer();
627   Вызывает check(Buffer->GetData())
630   Объявляет — int64 PointsToRead = FMath::Min(MaxPointsToRead, TotalPointsToRead - PointsRead);
633   Вызывает Reader->Serialize(Buffer->GetData(), PointsToRead * Header.PointDataRecordLength)
635   Вызывает ThreadResults.Add(Async(EAsyncExecution::Thread, [PointsToRead, Buffer, &ImportScale, &bHasIntensityData, IntensityBitShift, RGBBitShift, &Header, &OutImportResults, &PointsLock, bHasRGB, RGBOffset, ClassificationOffset, bUseConcurrentImport] { uint8* Data = Buffer->GetData(); TArray64<FLidarPointCloudPoint> Points; Points.Reserve(PointsToRead); FBox _Bounds(EForceInit::ForceInit); TArray<uint8> Classifications; // Parse the data for (int64 j = 0; j < PointsToRead && !OutImportResults.IsCancelled(); j++) { FLidarPointCloudFileIO_LAS_PointDataRecordFormat0* Record = (FLidarPointCloudFileIO_LAS_PointDataRecordFormat0*)Data; const uint8 Intensity = (bHasIntensityData ? (Record->Intensity >> IntensityBitShift) : 255); const uint8 Classification = *(Data + ClassificationOffset); Classifications.AddUnique(Classification); // Calculate the actual location of the point, convert to UU and flip the Y axis FVector Location = FVector(Header.ScaleFactor.X * Record->Location.X + Header.Offset.X, Header.ScaleFactor.Y * Record->Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Record->Location.Z + Header.Offset.Z) * ImportScale; Location.Y = -Location.Y; // Shift to protect from precision loss Location -= OutImportResults.OriginalCoordinates; // Convert location to floats const FVector ProcessedLocation = Location; _Bounds += ProcessedLocation; if (bHasRGB) { FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB* RecordRGB = (FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB*)(Data + RGBOffset); Points.Emplace((FVector3f)ProcessedLocation, RecordRGB->Red >> RGBBitShift, RecordRGB->Green >> RGBBitShift, RecordRGB->Blue >> RGBBitShift, Intensity, Classification); } else { Points.Emplace((FVector3f)ProcessedLocation, 255, 255, 255, Intensity, Classification); } // Increment the data pointer Data += Header.PointDataRecordLength; } Buffer->MarkAsFree(); if (bUseConcurrentImport) { OutImportResults.ProcessBuffer(&Points); } else { // Data Sync FScopeLock Lock(&PointsLock); OutImportResults.AddPointsBulk(Points); OutImportResults.Bounds += _Bounds; } // Data Sync FScopeLock Lock(&PointsLock); for (uint8& Classification : Classifications) { OutImportResults.ClassificationsImported.AddUnique(Classification); } }))
708   Обновляет PointsRead операцией += с PointsToRead
712 Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
714   Вызывает ThreadResult.Get()
718 Вызывает OutImportResults.IncrementProgressCounter(TotalPointsToRead)
722 Вызывает Reader->Close()
724 Возвращает !OutImportResults.IsCancelled()
```

<a id="sym-198966"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAS::__anon812c91480102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 636 · function

```
ULidarPointCloudFileIO_LAS::HandleImportLAS::__anon812c91480102
```

Лямбда AST · строки 636–706

```
635 Захват лямбды — [PointsToRead, Buffer, &ImportScale, &bHasIntensityData, IntensityBitShift, RGBBitShift, &Header, &OutImportResults, &PointsLock, bHasRGB, RGBOffset, ClassificationOffset, bUseConcurrentImport]
637 Объявляет — uint8* Data = Buffer->GetData();
639 Объявляет — TArray64<FLidarPointCloudPoint> Points;
640 Вызывает Points.Reserve(PointsToRead)
642 Объявляет — FBox _Bounds(EForceInit::ForceInit);
644 Объявляет — TArray<uint8> Classifications;
647 Цикл — for (int64 j = 0; j < PointsToRead && !OutImportResults.IsCancelled(); j++)
649   Объявляет — FLidarPointCloudFileIO_LAS_PointDataRecordFormat0* Record = (FLidarPointCloudFileIO_LAS_PointDataRecordFormat0*)Data;
651   Объявляет — const uint8 Intensity = (bHasIntensityData ? (Record->Intensity >> IntensityBitShift) : 255);
652   Объявляет — const uint8 Classification = *(Data + ClassificationOffset);
654   Вызывает Classifications.AddUnique(Classification)
657   Объявляет — FVector Location = FVector(Header.ScaleFactor.X * Record->Location.X + Header.Offset.X, Header.ScaleFactor.Y * Record->Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Record->Location.Z + Header.Offset.Z) * ImportScale;
660   Записывает в Location.Y значение -Location.Y
663   Обновляет Location операцией -= с OutImportResults.OriginalCoordinates
666   Объявляет — const FVector ProcessedLocation = Location;
668   Обновляет _Bounds операцией += с ProcessedLocation
670   Если (bHasRGB)
672     Объявляет — FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB* RecordRGB = (FLidarPointCloudFileIO_LAS_PointDataRecordFormatCommonRGB*)(Data + RGBOffset);
673     Вызывает Points.Emplace((FVector3f)ProcessedLocation, RecordRGB->Red >> RGBBitShift, RecordRGB->Green >> RGBBitShift, RecordRGB->Blue >> RGBBitShift, Intensity, Classification)
675   Иначе
677     Вызывает Points.Emplace((FVector3f)ProcessedLocation, 255, 255, 255, Intensity, Classification)
681   Обновляет Data операцией += с Header.PointDataRecordLength
684 Вызывает Buffer->MarkAsFree()
686 Если (bUseConcurrentImport)
688   Вызывает OutImportResults.ProcessBuffer(&Points)
690 Иначе
693   Объявляет — FScopeLock Lock(&PointsLock);
695   Вызывает OutImportResults.AddPointsBulk(Points)
696   Обновляет OutImportResults.Bounds операцией += с _Bounds
700 Объявляет — FScopeLock Lock(&PointsLock);
702 Перебор — for (uint8& Classification : Classifications)
704   Вызывает OutImportResults.ClassificationsImported.AddUnique(Classification)
```

<a id="sym-198967"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAZ

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 728 · function

```
bool ULidarPointCloudFileIO_LAS::HandleImportLAZ(const FString & Filename,FLidarPointCloudImportResults & OutImportResults)
```

AST · строки 728–934

```
730 Объявляет — TArray<FLASZipWrapper> LASZipWrappers;
731 Вызывает LASZipWrappers.AddDefaulted(1)
732 Объявляет — TArray<FLASZipPoint> Points;
733 Вызывает Points.AddDefaulted(1)
735 Объявляет — FLASZipWrapper& LASZipWrapper = LASZipWrappers[0];
736 Если (!LASZipWrapper.OpenFile(Filename, FLASZipWrapper::Reader))
738   Вызывает PC_ERROR("LiDAR LAZ Importer: Cannot create reader for file: '%s'", *Filename)
739   Возвращает false
742 Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
743 Вызывает LASZipWrapper.ReadHeader(Header)
745 Если (!Header.IsValid())
747   Вызывает PC_ERROR("LiDAR LAZ Importer: Incorrect header")
748   Возвращает false
751 Объявляет — int64 TotalPointsToRead = Header.GetNumberOfPoints();
753 Если (TotalPointsToRead < 1)
755   Вызывает PC_ERROR("LiDAR LAZ Importer: Incorrect number of points: %lld", TotalPointsToRead)
756   Возвращает false
759 Вызывает OutImportResults.SetMaxProgressCounter(TotalPointsToRead)
761 Объявляет — const bool bUseConcurrentImport = SupportsConcurrentInsertion(Filename);
763 Объявляет — const bool bHasRGB = Header.HasRGB();
764 Объявляет — bool bHasIntensityData = false;
765 Объявляет — uint8 IntensityBitShift = 0;
766 Объявляет — uint8 RGBBitShift = 0;
768 Объявляет — const float ImportScale = GetDefault<ULidarPointCloudSettings>()->ImportScale;
772 Объявляет — FLASZipPoint& Point = Points[0];
774 Объявляет — bool bFirstPointSet = false;
775 Объявляет — uint16 MaxIntensity = 0;
776 Объявляет — uint16 MaxRGB = 0;
779 Объявляет — int64 PointsToRead = FMath::Min(1000000LL, TotalPointsToRead);
781 Цикл с условием — while (LASZipWrapper.ReadNextPoint(Point) && !OutImportResults.IsCancelled() && (PointsToRead--) > 0)
783   Записывает в MaxIntensity значение FMath::Max(MaxIntensity, Point.Intensity)
785   Если (bHasRGB)
787     Записывает в MaxRGB значение FMath::Max(MaxRGB, FMath::Max3(Point.rgb[0], Point.rgb[1], Point.rgb[2]))
790   Если (!bFirstPointSet)
792     Записывает в OutImportResults.OriginalCoordinates значение FVector(Header.ScaleFactor.X * Point.Location.X + Header.Offset.X, Header.ScaleFactor.Y * Point.Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Point.Location.Z + Header.Offset.Z) * ImportScale
795     Записывает в OutImportResults.OriginalCoordinates.Y значение -OutImportResults.OriginalCoordinates.Y
796     Записывает в bFirstPointSet значение true
800 Записывает в bHasIntensityData значение MaxIntensity > 0
801 Записывает в IntensityBitShift значение MaxIntensity > 255 ? MaxIntensity > 4095 ? 8 : 4 : 0
802 Записывает в RGBBitShift значение MaxRGB > 255 ? MaxRGB > 4095 ? 8 : 4 : 0
806 Если (bUseConcurrentImport)
808   Объявляет — FBox Bounds(Header.Min * ImportScale, Header.Max * ImportScale);
811   Объявляет — const double Tmp = Bounds.Min.Y;
812   Записывает в Bounds.Min.Y значение -Bounds.Max.Y
813   Записывает в Bounds.Max.Y значение -Tmp
815   Вызывает OutImportResults.InitializeOctree(Bounds)
821 Вызывает OutImportResults.Bounds.Init()
822 Вызывает OutImportResults.Points.Empty(TotalPointsToRead)
823 Вызывает OutImportResults.ClassificationsImported.Empty()
825 Объявляет — FCriticalSection PointsLock;
826 Объявляет — TArray<TFuture<void>> ThreadResults;
829 Объявляет — const int32 NumThreads = FMath::Min(TotalPointsToRead / 3000000 + 1, FPlatformMisc::NumberOfCoresIncludingHyperthreads() - 1LL);
830 Объявляет — const int64 Batch = TotalPointsToRead / NumThreads + 1;
833 Вызывает LASZipWrappers.AddDefaulted(NumThreads - 1)
834 Вызывает Points.AddDefaulted(NumThreads - 1)
836 Цикл — for (int32 t = 0; t < NumThreads; ++t)
838   Объявляет — FLASZipWrapper& Wrapper = LASZipWrappers[t];
839   Объявляет — FLASZipPoint& Point = Points[t];
841   Если (t > 0)
843     Вызывает Wrapper.OpenFile(Filename, FLASZipWrapper::Reader)
846   Объявляет — const int64 StartIdx = Batch * t;
847   Объявляет — const int64 EndIdx = t == NumThreads - 1 ? TotalPointsToRead : StartIdx + Batch;
849   Вызывает Wrapper.Seek(StartIdx)
851   Вызывает ThreadResults.Add(Async(EAsyncExecution::Thread, [t, StartIdx, EndIdx, &Wrapper, &Point, &OutImportResults, bHasIntensityData, IntensityBitShift, bHasRGB, RGBBitShift, ImportScale, Header, &PointsLock, bUseConcurrentImport] { // Local batching to avoid spiking RAM const int64 BatchSize = 1000000; TArray64<FLidarPointCloudPoint> _Points; _Points.Reserve(BatchSize); TArray<uint8> Classifications; FBox _Bounds(EForceInit::ForceInit); for (int64 i = StartIdx; i < EndIdx && !OutImportResults.IsCancelled(); ++i) { Wrapper.ReadNextPoint(Point); const uint8 Classification = Point.Classification; Classifications.AddUnique(Classification); // Calculate the actual location of the point, convert to UU and flip the Y axis FVector Location = FVector(Header.ScaleFactor.X * Point.Location.X + Header.Offset.X, Header.ScaleFactor.Y * Point.Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Point.Location.Z + Header.Offset.Z) * ImportScale; Location.Y = -Location.Y; // Shift to protect from precision loss Location -= OutImportResults.OriginalCoordinates; const FVector ProcessedLocation = Location; const uint8 Intensity = bHasIntensityData ? Point.Intensity >> IntensityBitShift : 255; if (bHasRGB) { _Points.Emplace((FVector3f)ProcessedLocation, Point.rgb[0] >> RGBBitShift, Point.rgb[1] >> RGBBitShift, Point.rgb[2] >> RGBBitShift, Intensity, Classification); } else { _Points.Emplace((FVector3f)ProcessedLocation, 255, 255, 255, Intensity, Classification); } if (bUseConcurrentImport) { if (_Points.Num() == BatchSize) { OutImportResults.ProcessBuffer(&_Points); _Points.Reset(); } } else { _Bounds += ProcessedLocation; } } if (bUseConcurrentImport && _Points.Num() > 0) { OutImportResults.ProcessBuffer(&_Points); } // Data Sync FScopeLock Lock(&PointsLock); if (!bUseConcurrentImport) { OutImportResults.AddPointsBulk(_Points); OutImportResults.Bounds += _Bounds; } for (uint8& Classification : Classifications) { OutImportResults.ClassificationsImported.AddUnique(Classification); } }))
927 Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
929   Вызывает ThreadResult.Get()
933 Возвращает !OutImportResults.IsCancelled()
```

<a id="sym-198968"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAZ::__anon812c91480202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 852 · function

```
ULidarPointCloudFileIO_LAS::HandleImportLAZ::__anon812c91480202
```

Лямбда AST · строки 852–923

```
851 Захват лямбды — [t, StartIdx, EndIdx, &Wrapper, &Point, &OutImportResults, bHasIntensityData, IntensityBitShift, bHasRGB, RGBBitShift, ImportScale, Header, &PointsLock, bUseConcurrentImport]
854 Объявляет — const int64 BatchSize = 1000000;
856 Объявляет — TArray64<FLidarPointCloudPoint> _Points;
857 Вызывает _Points.Reserve(BatchSize)
858 Объявляет — TArray<uint8> Classifications;
860 Объявляет — FBox _Bounds(EForceInit::ForceInit);
862 Цикл — for (int64 i = StartIdx; i < EndIdx && !OutImportResults.IsCancelled(); ++i)
864   Вызывает Wrapper.ReadNextPoint(Point)
866   Объявляет — const uint8 Classification = Point.Classification;
867   Вызывает Classifications.AddUnique(Classification)
870   Объявляет — FVector Location = FVector(Header.ScaleFactor.X * Point.Location.X + Header.Offset.X, Header.ScaleFactor.Y * Point.Location.Y + Header.Offset.Y, Header.ScaleFactor.Z * Point.Location.Z + Header.Offset.Z) * ImportScale;
873   Записывает в Location.Y значение -Location.Y
876   Обновляет Location операцией -= с OutImportResults.OriginalCoordinates
878   Объявляет — const FVector ProcessedLocation = Location;
880   Объявляет — const uint8 Intensity = bHasIntensityData ? Point.Intensity >> IntensityBitShift : 255;
882   Если (bHasRGB)
884     Вызывает _Points.Emplace((FVector3f)ProcessedLocation, Point.rgb[0] >> RGBBitShift, Point.rgb[1] >> RGBBitShift, Point.rgb[2] >> RGBBitShift, Intensity, Classification)
886   Иначе
888     Вызывает _Points.Emplace((FVector3f)ProcessedLocation, 255, 255, 255, Intensity, Classification)
891   Если (bUseConcurrentImport)
893     Если (_Points.Num() == BatchSize)
895       Вызывает OutImportResults.ProcessBuffer(&_Points)
896       Вызывает _Points.Reset()
899   Иначе
901     Обновляет _Bounds операцией += с ProcessedLocation
905 Если (bUseConcurrentImport && _Points.Num() > 0)
907   Вызывает OutImportResults.ProcessBuffer(&_Points)
911 Объявляет — FScopeLock Lock(&PointsLock);
913 Если (!bUseConcurrentImport)
915   Вызывает OutImportResults.AddPointsBulk(_Points)
916   Обновляет OutImportResults.Bounds операцией += с _Bounds
919 Перебор — for (uint8& Classification : Classifications)
921   Вызывает OutImportResults.ClassificationsImported.AddUnique(Classification)
```

<a id="sym-198969"></a>

## ULidarPointCloudFileIO_LAS::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 937 · function

```
bool ULidarPointCloudFileIO_LAS::HandleExport(const FString & Filename,ULidarPointCloud * PointCloud)
```

AST с фрагментами · строки 937–955

```
939 Объявляет — const FString Extension = FPaths::GetExtension(Filename).ToLower();
941 Если (Extension.Equals("las"))
943   Возвращает HandleExportLAS(Filename, PointCloud)
945 Ветка препроцессора — #if LASZIPSUPPORTED
946   Объявляет — else if (Extension.Equals("laz"))
948   Возвращает HandleExportLAZ(Filename, PointCloud)
951 Операция — else { return false; }
```

<a id="sym-198970"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 957 · function

```
bool ULidarPointCloudFileIO_LAS::HandleExportLAS(const FString & Filename,ULidarPointCloud * PointCloud)
```

AST · строки 957–1017

```
959 Если (FArchive* Ar = IFileManager::Get().CreateFileWriter(*Filename, 0))
961   Объявляет — FVector Min = PointCloud->GetBounds().Min;
962   Объявляет — FVector Max = PointCloud->GetBounds().Max;
965   Объявляет — float MaxY = Max.Y;
966   Записывает в Max.Y значение -Min.Y
967   Записывает в Min.Y значение -MaxY
969   Объявляет — const float ExportScale = GetDefault<ULidarPointCloudSettings>()->ExportScale;
972   Обновляет Min операцией *= с ExportScale
973   Обновляет Max операцией *= с ExportScale
975   Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
976   Вызывает Header.SetNumberOfPoints(PointCloud->GetNumPoints())
977   Вызывает Header.SetBounds(Min, Max)
979   Операция — (*Ar) << Header
981   Объявляет — const FVector Size = Max - Min;
982   Объявляет — const FVector ForwardScale(FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.X))), FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.Y))), FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.Z))));
983   Объявляет — const FVector LocationOffset = PointCloud->LocationOffset;
985   Объявляет — const int32 BatchSize = 500000;
986   Объявляет — TArray<FLidarPointCloudFileIO_LAS_PointDataRecordFormat2> PointRecords;
987   Вызывает PointRecords.AddUninitialized(BatchSize)
988   Объявляет — FLidarPointCloudFileIO_LAS_PointDataRecordFormat2* PointRecordsPtr = PointRecords.GetData();
990   Вызывает PointCloud->Octree.GetPointsAsCopiesInBatches([&LocationOffset, &ExportScale, &Min, &ForwardScale, &Header, Ar, PointRecordsPtr](TSharedPtr<TArray64<FLidarPointCloudPoint>> Points) { const int64 Size = Header.PointDataRecordLength * Points->Num(); FMemory::Memzero(PointRecordsPtr, Size); FLidarPointCloudPoint* Data = Points->GetData(); for (FLidarPointCloudFileIO_LAS_PointDataRecordFormat2* Dest = PointRecordsPtr, *DestEnd = Dest + Points->Num(); Dest != DestEnd; ++Dest, ++Data) { FVector Location = (LocationOffset + (FVector)Data->Location) * ExportScale; Location.Y = -Location.Y; Dest->Location = FIntVector(ForwardScale * (Location - Min)); Dest->Intensity = (Data->Color.A << 8) + Data->Color.A; Dest->Red = (Data->Color.R << 8) + Data->Color.R; Dest->Green = (Data->Color.G << 8) + Data->Color.G; Dest->Blue = (Data->Color.B << 8) + Data->Color.B; Dest->Classification = Data->ClassificationID; } Ar->Serialize(PointRecordsPtr, Size); }, BatchSize, false)
1012   Операция — delete Ar
1013   Возвращает true
1016 Возвращает false
```

<a id="sym-198971"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAS::__anon812c91480302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 991 · function

```
ULidarPointCloudFileIO_LAS::HandleExportLAS::__anon812c91480302(TSharedPtr<TArray64<FLidarPointCloudPoint>> Points)
```

Лямбда AST · строки 991–1010

```
990 Захват лямбды — [&LocationOffset, &ExportScale, &Min, &ForwardScale, &Header, Ar, PointRecordsPtr]
992 Объявляет — const int64 Size = Header.PointDataRecordLength * Points->Num();
993 Вызывает FMemory::Memzero(PointRecordsPtr, Size)
995 Объявляет — FLidarPointCloudPoint* Data = Points->GetData();
996 Цикл — for (FLidarPointCloudFileIO_LAS_PointDataRecordFormat2* Dest = PointRecordsPtr, *DestEnd = Dest + Points->Num(); Dest != DestEnd; ++Dest, ++Data)
998   Объявляет — FVector Location = (LocationOffset + (FVector)Data->Location) * ExportScale;
999   Записывает в Location.Y значение -Location.Y
1001   Записывает в Dest->Location значение FIntVector(ForwardScale * (Location - Min))
1002   Записывает в Dest->Intensity значение (Data->Color.A << 8) + Data->Color.A
1003   Записывает в Dest->Red значение (Data->Color.R << 8) + Data->Color.R
1004   Записывает в Dest->Green значение (Data->Color.G << 8) + Data->Color.G
1005   Записывает в Dest->Blue значение (Data->Color.B << 8) + Data->Color.B
1006   Записывает в Dest->Classification значение Data->ClassificationID
1009 Вызывает Ar->Serialize(PointRecordsPtr, Size)
```

<a id="sym-198972"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAZ

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 1020 · function

```
bool ULidarPointCloudFileIO_LAS::HandleExportLAZ(const FString & Filename,ULidarPointCloud * PointCloud)
```

AST · строки 1020–1068

```
1022 Объявляет — FLASZipWrapper LASZipWrapper;
1024 Объявляет — FVector Min = PointCloud->GetBounds(false).Min;
1025 Объявляет — FVector Max = PointCloud->GetBounds(false).Max;
1028 Объявляет — float MaxY = Max.Y;
1029 Записывает в Max.Y значение -Min.Y
1030 Записывает в Min.Y значение -MaxY
1032 Объявляет — const float ExportScale = GetDefault<ULidarPointCloudSettings>()->ExportScale;
1035 Обновляет Min операцией *= с ExportScale
1036 Обновляет Max операцией *= с ExportScale
1038 Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
1039 Вызывает Header.SetNumberOfPoints(PointCloud->GetNumPoints())
1040 Вызывает Header.SetBounds(Min, Max)
1042 Вызывает LASZipWrapper.SetHeader(Header)
1043 Вызывает LASZipWrapper.OpenFile(Filename, FLASZipWrapper::Writer)
1045 Объявляет — FLASZipPoint PointRecord;
1046 Вызывает FMemory::Memzero(&PointRecord, sizeof(FLASZipPoint))
1048 Объявляет — const FVector Size = Max - Min;
1049 Объявляет — const FVector ForwardScale(FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.X))), FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.Y))), FMath::Pow(2.0, 31 - FMath::CeilToInt(FMath::Log2(Size.Z))));
1050 Объявляет — const FVector LocationOffset = PointCloud->LocationOffset;
1052 Вызывает PointCloud->ExecuteActionOnAllPoints([&PointRecord, &LASZipWrapper, &LocationOffset, &ExportScale, &Min, &ForwardScale](FLidarPointCloudPoint* Point) { FVector Location = (LocationOffset + (FVector)Point->Location) * ExportScale; Location.Y = -Location.Y; PointRecord.Location = FIntVector(ForwardScale * (Location - Min)); PointRecord.Intensity = Point->Color.A << 8; PointRecord.rgb[0] = Point->Color.R << 8; PointRecord.rgb[1] = Point->Color.G << 8; PointRecord.rgb[2] = Point->Color.B << 8; PointRecord.Classification = Point->ClassificationID; LASZipWrapper.WritePoint(PointRecord); }, false)
1067 Возвращает true
```

<a id="sym-198973"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAZ::__anon812c91480402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 1053 · function

```
ULidarPointCloudFileIO_LAS::HandleExportLAZ::__anon812c91480402(FLidarPointCloudPoint* Point)
```

Лямбда AST · строки 1053–1065

```
1052 Захват лямбды — [&PointRecord, &LASZipWrapper, &LocationOffset, &ExportScale, &Min, &ForwardScale]
1054 Объявляет — FVector Location = (LocationOffset + (FVector)Point->Location) * ExportScale;
1055 Записывает в Location.Y значение -Location.Y
1057 Записывает в PointRecord.Location значение FIntVector(ForwardScale * (Location - Min))
1058 Записывает в PointRecord.Intensity значение Point->Color.A << 8
1059 Записывает в PointRecord.rgb[0] значение Point->Color.R << 8
1060 Записывает в PointRecord.rgb[1] значение Point->Color.G << 8
1061 Записывает в PointRecord.rgb[2] значение Point->Color.B << 8
1062 Записывает в PointRecord.Classification значение Point->ClassificationID
1064 Вызывает LASZipWrapper.WritePoint(PointRecord)
```

<a id="sym-198974"></a>

## ULidarPointCloudFileIO_LAS::SupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 1071 · function

```
bool ULidarPointCloudFileIO_LAS::SupportsConcurrentInsertion(const FString & Filename) const
```

AST с фрагментами · строки 1071–1099

```
1073 Объявляет — const FString Extension = FPaths::GetExtension(Filename).ToLower();
1075 Если (Extension.Equals("las"))
1077   Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Filename));
1078   Если (Reader)
1080     Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
1081     Операция — (*Reader) << Header
1082     Возвращает Header.HasValidBounds()
1085 Ветка препроцессора — #if LASZIPSUPPORTED
1086   Объявляет — else if (Extension.Equals("laz"))
1088   Объявляет — FLASZipWrapper LASZipWrapper;
1089   Если (LASZipWrapper.OpenFile(Filename, FLASZipWrapper::Reader))
1091     Объявляет — FLidarPointCloudFileIO_LAS_PublicHeaderBlock Header;
1092     Вызывает LASZipWrapper.ReadHeader(Header)
1093     Возвращает Header.HasValidBounds()
1098 Возвращает false
```

<a id="sym-198975"></a>

## FLidarPointCloudImportSettings_LAS::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/IO/LidarPointCloudFileIO_LAS.cpp, строка 1103 · function

```
void FLidarPointCloudImportSettings_LAS::Serialize(FArchive & Ar)
```

AST · строки 1103–1121

```
1105 Вызывает FLidarPointCloudImportSettings::Serialize(Ar)
1107 Объявляет — int32 Dummy32;
1108 Объявляет — uint8 Dummy;
1110 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 11)
1113 Иначе
1113   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 10)
1115     Операция — Ar << Dummy
1117   Иначе
1117     Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 7)
1119       Операция — Ar << Dummy32 << Dummy32 << Dummy
```

<a id="sym-198976"></a>

## FLidarPackageReloader::FLidarPackageReloader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 51 · function

```
FLidarPackageReloader::FLidarPackageReloader()
```

Передаёт управление UPackage::PackageSavedWithContextEvent.AddRaw с аргументами this, &FLidarPackageReloader::OnPackageSaved. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FLidarPackageReloader::OnPackageSaved)
```

<a id="sym-198977"></a>

## FLidarPackageReloader::~FLidarPackageReloader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 52 · function

```
FLidarPackageReloader::~FLidarPackageReloader()
```

Передаёт управление UPackage::PackageSavedWithContextEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
```

<a id="sym-198978"></a>

## FLidarPackageReloader::GetStatId

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 53 · function

```
TStatId FLidarPackageReloader::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами LidarPackageReloader, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(LidarPackageReloader, STATGROUP_Tickables)
```

<a id="sym-198979"></a>

## FLidarPackageReloader::GetTickableTickType

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 54 · function

```
ETickableTickType FLidarPackageReloader::GetTickableTickType() const
```

AST · строки 54–54

```
54 Возвращает ETickableTickType::Always
```

<a id="sym-198980"></a>

## FLidarPackageReloader::IsTickableInEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 55 · function

```
bool FLidarPackageReloader::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-198981"></a>

## FLidarPackageReloader::Tick

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 57 · function

```
void FLidarPackageReloader::Tick(float DeltaTime)
```

AST · строки 57–75

```
59 Объявляет — TArray<UPackage*> TopLevelPackages;
61 Перебор — for (TWeakObjectPtr<UPackage> Package : PackagesToReload)
63   Если (UPackage* PackagePtr = Package.Get())
65     Вызывает TopLevelPackages.Add(PackagePtr)
69 Если (TopLevelPackages.Num() > 0)
71   Вызывает UPackageTools::ReloadPackages(TopLevelPackages)
74 Вызывает PackagesToReload.Reset()
```

<a id="sym-198982"></a>

## FLidarPackageReloader::OnPackageSaved

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 78 · function

```
void FLidarPackageReloader::OnPackageSaved(const FString & Filename,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 78–90

```
80 Если (GetDefault<ULidarPointCloudSettings>()->bReleaseAssetAfterSaving)
82   Если (Package->GetLinker())
84     Если (Cast<ULidarPointCloud>(Package->FindAssetInPackage()))
86       Вызывает PackagesToReload.Add(Package)
```

<a id="sym-198983"></a>

## FPointCloudSimpleLatentAction::FPointCloudSimpleLatentAction

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 106 · function

```
FPointCloudSimpleLatentAction::FPointCloudSimpleLatentAction(const FLatentActionInfo & LatentInfo)
```

AST · строки 106–112

```
107 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , bComplete(false)
111 Пустое тело функции.
```

<a id="sym-198984"></a>

## FPointCloudSimpleLatentAction::UpdateOperation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 114 · function

```
void FPointCloudSimpleLatentAction::UpdateOperation(FLatentResponse & Response)
```

Передаёт управление Response.FinishAndTriggerIf с аргументами bComplete, ExecutionFunction, OutputLink, CallbackTarget. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает Response.FinishAndTriggerIf(bComplete, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-198985"></a>

## FPointCloudLatentAction::FPointCloudLatentAction

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 128 · function

```
FPointCloudLatentAction::FPointCloudLatentAction(const FLatentActionInfo & LatentInfo,ELidarPointCloudAsyncMode & Mode)
```

AST · строки 128–134

```
129 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , Mode(&Mode)
133 Пустое тело функции.
```

<a id="sym-198986"></a>

## FPointCloudLatentAction::UpdateOperation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 136 · function

```
void FPointCloudLatentAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 136–146

```
138 Если (*Mode != ELidarPointCloudAsyncMode::Progress)
140   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
142 Иначе
144   Вызывает Response.TriggerLink(ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-198987"></a>

## FLidarPointCloudNotification::FLidarPointCloudNotification

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 162 · function

```
FLidarPointCloudNotification::FLidarPointCloudNotification(const FString & Text,TWeakObjectPtr<ULidarPointCloud> Owner,FThreadSafeBool * bCancelPtr,const FString & Icon)
```

AST · строки 162–203

```
163 Инициализирует — : CurrentText(Text) , CurrentProgress(-1)
166 Ветка препроцессора — #if WITH_EDITOR
167   Если (GIsEditor)
170     Объявляет — FNotificationInfo Info(FText::FromString(CurrentText));
171     Записывает в Info.bFireAndForget значение false
172     Записывает в Info.Image значение FSlateStyleRegistry::FindSlateStyle("LidarPointCloudStyle")->GetBrush(*Icon)
174     Если (ULidarPointCloud* OwnerPtr = Owner.Get())
176       Объявляет — const FSoftObjectPath SoftObjectPath(OwnerPtr);
178       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([SoftObjectPath] { // Select the cloud in Content Browser when the hyperlink is clicked TArray<FAssetData> AssetData; AssetData.Add(FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get().GetAssetByObjectPath(SoftObjectPath.GetWithoutSubPath())); FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(AssetData); })
184       Записывает в Info.HyperlinkText значение FText::FromString(FPaths::GetBaseFilename(SoftObjectPath.ToString()))
187     Если (bCancelPtr)
189       Вызывает Info.ButtonDetails.Emplace( LOCTEXT("OpCancel", "Cancel"), LOCTEXT("OpCancelToolTip", "Cancels the point cloud operation in progress."), FSimpleDelegate::CreateLambda([bCancelPtr] { *bCancelPtr = true; }) )
196     Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
197     Если (NotificationItem.IsValid())
199       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-198988"></a>

## FLidarPointCloudNotification::FLidarPointCloudNotification::__anonf7874a8a0102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 178 · function

```
FLidarPointCloudNotification::FLidarPointCloudNotification::__anonf7874a8a0102
```

Лямбда AST · строки 178–183

```
178 Захват лямбды — [SoftObjectPath]
180 Объявляет — TArray<FAssetData> AssetData;
181 Вызывает AssetData.Add(FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get().GetAssetByObjectPath(SoftObjectPath.GetWithoutSubPath()))
182 Вызывает FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(AssetData)
```

<a id="sym-198989"></a>

## FLidarPointCloudNotification::FLidarPointCloudNotification::__anonf7874a8a0202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 192 · function

```
FLidarPointCloudNotification::FLidarPointCloudNotification::__anonf7874a8a0202
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [bCancelPtr]
192 Записывает в *bCancelPtr значение true
```

<a id="sym-198990"></a>

## FLidarPointCloudNotification::~FLidarPointCloudNotification

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 204 · function

```
FLidarPointCloudNotification::~FLidarPointCloudNotification()
```

Передаёт управление Close с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Close(false)
```

<a id="sym-198991"></a>

## FLidarPointCloudNotification::SetText

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 209 · function

```
void FLidarPointCloudNotification::SetText(const FString & Text)
```

AST · строки 209–215

```
211 Ветка препроцессора — #if WITH_EDITOR
212   Записывает в CurrentText значение Text
213   Вызывает UpdateStatus()
```

<a id="sym-198992"></a>

## FLidarPointCloudNotification::SetProgress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 216 · function

```
void FLidarPointCloudNotification::SetProgress(int8 Progress)
```

AST · строки 216–222

```
218 Ветка препроцессора — #if WITH_EDITOR
219   Записывает в CurrentProgress значение Progress
220   Вызывает UpdateStatus()
```

<a id="sym-198993"></a>

## FLidarPointCloudNotification::SetTextWithProgress

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 223 · function

```
void FLidarPointCloudNotification::SetTextWithProgress(const FString & Text,int8 Progress)
```

AST · строки 223–230

```
225 Ветка препроцессора — #if WITH_EDITOR
226   Записывает в CurrentText значение Text
227   Записывает в CurrentProgress значение Progress
228   Вызывает UpdateStatus()
```

<a id="sym-198994"></a>

## FLidarPointCloudNotification::Close

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 231 · function

```
void FLidarPointCloudNotification::Close(bool bSuccess)
```

AST · строки 231–248

```
233 Ветка препроцессора — #if WITH_EDITOR
234   Если (NotificationItem.IsValid())
237     Если (FSlateApplication::IsInitialized())
239       Вызывает CurrentText.Append(bSuccess ? " Complete" : " Failed")
240       Записывает в CurrentProgress значение -1
241       Вызывает UpdateStatus()
242       Вызывает NotificationItem->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
243       Вызывает NotificationItem->ExpireAndFadeout()
245     Вызывает NotificationItem.Reset()
```

<a id="sym-198995"></a>

## FLidarPointCloudNotification::UpdateStatus

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 251 · function

```
void FLidarPointCloudNotification::UpdateStatus()
```

AST · строки 251–277

```
253 Ветка препроцессора — #if WITH_EDITOR
254   Если (NotificationItem.IsValid())
256     Если (IsInGameThread())
258       Объявляет — FString Message;
260       Если (CurrentProgress >= 0)
262         Записывает в Message значение FString::Printf(TEXT("%s: %d%%"), *CurrentText, CurrentProgress)
264       Иначе
266         Записывает в Message значение FString::Printf(TEXT("%s"), *CurrentText)
269       Вызывает NotificationItem->SetText(FText::FromString(Message))
271     Иначе
273       Вызывает AsyncTask(ENamedThreads::GameThread, [this] { UpdateStatus(); })
```

<a id="sym-198996"></a>

## FLidarPointCloudNotification::UpdateStatus::__anonf7874a8a0302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 273 · function

```
FLidarPointCloudNotification::UpdateStatus::__anonf7874a8a0302
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [this]
273 Вызывает UpdateStatus()
```

<a id="sym-198997"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::Create

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 280 · function

```
TSharedRef<FLidarPointCloudNotification,ESPMode::ThreadSafe> ULidarPointCloud::FLidarPointCloudNotificationManager::Create(const FString & Text,FThreadSafeBool * bCancelPtr,const FString & Icon)
```

Границы Ctags · строки 280–283

```
282 Возвращает Notifications[Notifications.Add(MakeShared<FLidarPointCloudNotification, ESPMode::ThreadSafe>(Text, Owner, bCancelPtr, Icon))]
```

<a id="sym-198998"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::CloseAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 285 · function

```
void ULidarPointCloud::FLidarPointCloudNotificationManager::CloseAll()
```

Границы Ctags · строки 285–293

```
287 Перебор — for (TSharedRef<FLidarPointCloudNotification, ESPMode::ThreadSafe> Notification : Notifications)
289   Вызывает Notification->Close(false)
292 Вызывает Notifications.Empty()
```

<a id="sym-198999"></a>

## ULidarPointCloud::ULidarPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 298 · function

```
ULidarPointCloud::ULidarPointCloud()
```

AST · строки 298–317

```
299 Инициализирует — : MaxCollisionError(100) , NormalsQuality(40) , NormalsNoiseTolerance(1) , OriginalCoordinates(FVector::ZeroVector) , bOptimizedForDynamicData(false) , Octree(this) , LocationOffset(FVector::ZeroVector) , Notifications(this) , BodySetup(nullptr) , NewBodySetup(nullptr) , bCollisionBuildInProgress(false)
312 Вызывает this->SetFlags(RF_Transactional)
314 Ветка препроцессора — #if WITH_EDITOR
315   Объявляет — static FLidarPackageReloader LidarPackageReloader;
```

<a id="sym-199000"></a>

## ULidarPointCloud::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 319 · function

```
void ULidarPointCloud::Serialize(FArchive & Ar)
```

AST · строки 319–362

```
321 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULidarPointCloud::Serialize"), STAT_PointCLoud_Serialize, STATGROUP_LoadTime)
323 Вызывает Ar.UsingCustomVersion(PointCloudFileGUID)
325 Вызывает Super::Serialize(Ar)
327 Объявляет — int32 Version = Ar.CustomVer(PointCloudFileGUID);
329 Если (Version > 13)
331   Операция — Ar << BodySetup
333   Если (Ar.IsCountingMemory())
335     Если (BodySetup)
337       Вызывает BodySetup->Serialize(Ar)
343 Если (Ar.ShouldSkipBulkData() || Ar.IsObjectReferenceCollector() || !Ar.IsPersistent())
345   Завершает вызов без значения
348 Вызывает ULidarPointCloudFileIO::SerializeImportSettings(Ar, ImportSettings)
352 Объявляет — FScopeTryLock LockProcessing(&ProcessingLock);
353 Объявляет — FScopeTryLock LockOctree(&Octree.DataLock);
355 Объявляет — bool bValidOctree = LockProcessing.IsLocked() && LockOctree.IsLocked();
356 Операция — Ar << bValidOctree
357 Если (bValidOctree)
359   Операция — Ar << Octree
```

