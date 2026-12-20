# Записи 913001–914000

[По модулям](README.md) · [Предыдущий том](symbols-0913.md) · [Следующий том](symbols-0915.md)

<a id="sym-913001"></a>

## FTextureShareDeviceVulkanResource::GetNativeResourcePtr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 87 · function

```
void * FTextureShareDeviceVulkanResource::GetNativeResourcePtr() const
```

AST · строки 87–90

```
89 Возвращает AllocationHandle
```

<a id="sym-913002"></a>

## FTextureShareDeviceVulkanResource::GetAllocationHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 92 · function

```
VkDeviceMemory FTextureShareDeviceVulkanResource::GetAllocationHandle() const
```

AST · строки 92–95

```
94 Возвращает (VkDeviceMemory)(AllocationHandle)
```

<a id="sym-913003"></a>

## FTextureShareDeviceVulkanResource::GetAllocationOffset

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 97 · function

```
uint64 FTextureShareDeviceVulkanResource::GetAllocationOffset() const
```

AST · строки 97–100

```
99 Возвращает AllocationOffset
```

<a id="sym-913004"></a>

## FTextureShareDeviceVulkanResource::~FTextureShareDeviceVulkanResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 103 · prototype

```
FTextureShareDeviceVulkanResource::~FTextureShareDeviceVulkanResource()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913005"></a>

## FTextureShareDeviceVulkanResource::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_DeviceVulkan.h, строка 105 · function

```
ITextureShareSerializeStream & FTextureShareDeviceVulkanResource::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 105–108

```
107 Возвращает Stream << AllocationHandle << AllocationOffset
```

<a id="sym-913006"></a>

## FTextureShareCoreFrameMarker::~FTextureShareCoreFrameMarker

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 17 · prototype

```
FTextureShareCoreFrameMarker::~FTextureShareCoreFrameMarker()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913007"></a>

## FTextureShareCoreFrameMarker::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 19 · function

```
ITextureShareSerializeStream & FTextureShareCoreFrameMarker::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 19–22

```
21 Возвращает Stream << CustomFrameIndex1 << CustomFrameIndex2
```

<a id="sym-913008"></a>

## FTextureShareCoreFrameMarker::NextFrame

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 25 · function

```
void FTextureShareCoreFrameMarker::NextFrame()
```

AST · строки 25–30

```
28 Операция — CustomFrameIndex1++
29 Операция — CustomFrameIndex2++
```

<a id="sym-913009"></a>

## FTextureShareCoreObjectFrameMarker::~FTextureShareCoreObjectFrameMarker

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 47 · prototype

```
FTextureShareCoreObjectFrameMarker::~FTextureShareCoreObjectFrameMarker()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913010"></a>

## FTextureShareCoreObjectFrameMarker::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 49 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectFrameMarker::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 49–52

```
51 Возвращает Stream << ObjectDesc << FrameMarker
```

<a id="sym-913011"></a>

## FTextureShareCoreObjectFrameMarker::FTextureShareCoreObjectFrameMarker

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 55 · prototype

```
FTextureShareCoreObjectFrameMarker::FTextureShareCoreObjectFrameMarker()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913012"></a>

## FTextureShareCoreObjectFrameMarker::FTextureShareCoreObjectFrameMarker

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 57 · function

```
FTextureShareCoreObjectFrameMarker::FTextureShareCoreObjectFrameMarker(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareCoreFrameMarker & InFrameMarker)
```

AST · строки 57–59

```
58 Инициализирует — : ObjectDesc(InObjectDesc), FrameMarker(InFrameMarker)
59 Пустое тело функции.
```

<a id="sym-913013"></a>

## FTextureShareCoreObjectFrameMarker::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 61 · function

```
bool FTextureShareCoreObjectFrameMarker::EqualsFunc(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

Возвращает результат InObjectDesc.EqualsFunc с аргументами ObjectDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает InObjectDesc.EqualsFunc(ObjectDesc)
```

<a id="sym-913014"></a>

## FTextureShareCoreObjectFrameMarker::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 66 · function

```
bool FTextureShareCoreObjectFrameMarker::EqualsFunc(const FTextureShareCoreObjectFrameMarker & InObjectFrameMarker) const
```

Возвращает результат InObjectFrameMarker.ObjectDesc.EqualsFunc с аргументами ObjectDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает InObjectFrameMarker.ObjectDesc.EqualsFunc(ObjectDesc)
```

<a id="sym-913015"></a>

## FTextureShareCoreObjectFrameMarker::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_FrameMarker.h, строка 71 · function

```
bool FTextureShareCoreObjectFrameMarker::operator ==(const FTextureShareCoreObjectFrameMarker & InObjectFrameMarker) const
```

Результат определяет оператор == для левого операнда InObjectFrameMarker.ObjectDesc и правого операнда ObjectDesc.

AST · строки 71–74

```
73 Возвращает InObjectFrameMarker.ObjectDesc == ObjectDesc
```

<a id="sym-913016"></a>

## FTextureShareCoreManualProjection::~FTextureShareCoreManualProjection

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 42 · prototype

```
FTextureShareCoreManualProjection::~FTextureShareCoreManualProjection()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913017"></a>

## FTextureShareCoreManualProjection::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 44 · function

```
ITextureShareSerializeStream & FTextureShareCoreManualProjection::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 44–49

```
46 Возвращает Stream << ViewDesc << ProjectionType << ViewRotationType << ViewLocationType << ProjectionMatrix << ViewRotation << ViewLocation << FrustumAngles.Left << FrustumAngles.Right << FrustumAngles.Top << FrustumAngles.Bottom
```

<a id="sym-913018"></a>

## FTextureShareCoreManualProjection::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 52 · function

```
bool FTextureShareCoreManualProjection::EqualsFunc(const FString & InViewId) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает ViewDesc.EqualsFunc(InViewId)
```

<a id="sym-913019"></a>

## FTextureShareCoreManualProjection::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 57 · function

```
bool FTextureShareCoreManualProjection::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ViewDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913020"></a>

## FTextureShareCoreManualProjection::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 62 · function

```
bool FTextureShareCoreManualProjection::EqualsFunc(const FTextureShareCoreManualProjection & InManualProjection) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InManualProjection.ViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает ViewDesc.EqualsFunc(InManualProjection.ViewDesc)
```

<a id="sym-913021"></a>

## FTextureShareCoreManualProjectionSource::~FTextureShareCoreManualProjectionSource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 83 · prototype

```
FTextureShareCoreManualProjectionSource::~FTextureShareCoreManualProjectionSource()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913022"></a>

## FTextureShareCoreManualProjectionSource::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 85 · function

```
ITextureShareSerializeStream & FTextureShareCoreManualProjectionSource::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 85–88

```
87 Возвращает Stream << ViewDesc << ObjectFrameMarker
```

<a id="sym-913023"></a>

## FTextureShareCoreManualProjectionSource::FTextureShareCoreManualProjectionSource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 91 · prototype

```
FTextureShareCoreManualProjectionSource::FTextureShareCoreManualProjectionSource()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913024"></a>

## FTextureShareCoreManualProjectionSource::FTextureShareCoreManualProjectionSource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 93 · function

```
FTextureShareCoreManualProjectionSource::FTextureShareCoreManualProjectionSource(const FTextureShareCoreViewDesc & InViewDesc,const FTextureShareCoreObjectFrameMarker & InObjectFrameMarker)
```

AST · строки 93–95

```
94 Инициализирует — : ViewDesc(InViewDesc), ObjectFrameMarker(InObjectFrameMarker)
95 Пустое тело функции.
```

<a id="sym-913025"></a>

## FTextureShareCoreManualProjectionSource::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 97 · function

```
bool FTextureShareCoreManualProjectionSource::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает ViewDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913026"></a>

## FTextureShareCoreManualProjectionSource::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 102 · function

```
bool FTextureShareCoreManualProjectionSource::EqualsFunc(const FTextureShareCoreManualProjectionSource & InManualProjectionSource) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InManualProjectionSource.ViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ViewDesc.EqualsFunc(InManualProjectionSource.ViewDesc)
```

<a id="sym-913027"></a>

## FTextureShareCoreManualProjectionSource::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ManualProjection.h, строка 107 · function

```
bool FTextureShareCoreManualProjectionSource::operator ==(const FTextureShareCoreManualProjectionSource & InManualProjectionSource) const
```

Результат определяет оператор == для левого операнда ViewDesc и правого операнда InManualProjectionSource.ViewDesc.

AST · строки 107–110

```
109 Возвращает ViewDesc == InManualProjectionSource.ViewDesc
```

<a id="sym-913028"></a>

## FTextureShareCoreObjectProcessDesc::~FTextureShareCoreObjectProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 27 · prototype

```
FTextureShareCoreObjectProcessDesc::~FTextureShareCoreObjectProcessDesc()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913029"></a>

## FTextureShareCoreObjectProcessDesc::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 29 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectProcessDesc::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 29–32

```
31 Возвращает Stream << ProcessId << ProcessGuid << ProcessType << DeviceType
```

<a id="sym-913030"></a>

## FTextureShareCoreObjectSyncState::~FTextureShareCoreObjectSyncState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 49 · prototype

```
FTextureShareCoreObjectSyncState::~FTextureShareCoreObjectSyncState()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913031"></a>

## FTextureShareCoreObjectSyncState::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 50 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectSyncState::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 50–53

```
52 Возвращает Stream << Step << State << NextStep << PrevStep
```

<a id="sym-913032"></a>

## FTextureShareCoreObjectSync::~FTextureShareCoreObjectSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 74 · prototype

```
FTextureShareCoreObjectSync::~FTextureShareCoreObjectSync()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913033"></a>

## FTextureShareCoreObjectSync::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 75 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectSync::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 75–78

```
77 Возвращает Stream << SyncState << SyncStepSettings << LastAccessTime
```

<a id="sym-913034"></a>

## FTextureShareCoreObjectSync::IsStepEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 81 · function

```
bool FTextureShareCoreObjectSync::IsStepEnabled(const ETextureShareSyncStep InStep) const
```

AST · строки 81–96

```
83 Если (InStep == ETextureShareSyncStep::InterprocessConnection)
85   Возвращает true
88 Объявляет — const uint8 BitIndex = (uint8)InStep;
90 Если (BitIndex >= 0 && BitIndex < 64)
92   Возвращает (SyncStepSettings & (1ULL << BitIndex)) != 0
95 Возвращает false
```

<a id="sym-913035"></a>

## FTextureShareCoreObjectSync::SetSyncStepSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 98 · function

```
void FTextureShareCoreObjectSync::SetSyncStepSettings(const FTextureShareCoreSyncSettings & InSyncSettings)
```

AST · строки 98–110

```
101 Записывает в SyncStepSettings значение 0
102 Перебор — for (const ETextureShareSyncStep& StepIt : InSyncSettings.FrameSyncSettings.Steps)
104   Объявляет — const uint8 BitIndex = (uint8)StepIt;
105   Если (BitIndex >= 0 && BitIndex < 64)
107     Обновляет SyncStepSettings операцией |= с (1ULL << BitIndex)
```

<a id="sym-913036"></a>

## FTextureShareCoreObjectDesc::~FTextureShareCoreObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 133 · prototype

```
FTextureShareCoreObjectDesc::~FTextureShareCoreObjectDesc()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913037"></a>

## FTextureShareCoreObjectDesc::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 135 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectDesc::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 135–138

```
137 Возвращает Stream << ShareName << ObjectGuid << Sync << ProcessDesc
```

<a id="sym-913038"></a>

## FTextureShareCoreObjectDesc::FTextureShareCoreObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 141 · prototype

```
FTextureShareCoreObjectDesc::FTextureShareCoreObjectDesc()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913039"></a>

## FTextureShareCoreObjectDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 143 · function

```
bool FTextureShareCoreObjectDesc::EqualsFunc(const FGuid & InObjectGuid) const
```

Результат определяет оператор == для левого операнда ObjectGuid и правого операнда InObjectGuid.

AST · строки 143–146

```
145 Возвращает ObjectGuid == InObjectGuid
```

<a id="sym-913040"></a>

## FTextureShareCoreObjectDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 148 · function

```
bool FTextureShareCoreObjectDesc::EqualsFunc(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

Результат определяет оператор == для левого операнда ObjectGuid и правого операнда InObjectDesc.ObjectGuid.

AST · строки 148–151

```
150 Возвращает ObjectGuid == InObjectDesc.ObjectGuid
```

<a id="sym-913041"></a>

## FTextureShareCoreObjectDesc::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ObjectDesc.h, строка 153 · function

```
bool FTextureShareCoreObjectDesc::operator ==(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

Результат определяет оператор == для левого операнда ObjectGuid и правого операнда InObjectDesc.ObjectGuid.

AST · строки 153–156

```
155 Возвращает ObjectGuid == InObjectDesc.ObjectGuid
```

<a id="sym-913042"></a>

## FTextureShareCoreProxyData::~FTextureShareCoreProxyData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ProxyData.h, строка 34 · prototype

```
FTextureShareCoreProxyData::~FTextureShareCoreProxyData()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913043"></a>

## FTextureShareCoreProxyData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ProxyData.h, строка 36 · function

```
ITextureShareSerializeStream & FTextureShareCoreProxyData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 36–39

```
38 Возвращает Stream << FrameMarker << RemoteFrameMarkers << SceneData << ResourceHandles
```

<a id="sym-913044"></a>

## FTextureShareCoreProxyData::ResetProxyData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ProxyData.h, строка 42 · function

```
void FTextureShareCoreProxyData::ResetProxyData()
```

AST · строки 42–47

```
44 Вызывает RemoteFrameMarkers.Empty()
45 Вызывает SceneData.Empty()
46 Вызывает ResourceHandles.Empty()
```

<a id="sym-913045"></a>

## FTextureShareCoreResourceDesc::~FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 29 · prototype

```
FTextureShareCoreResourceDesc::~FTextureShareCoreResourceDesc()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913046"></a>

## FTextureShareCoreResourceDesc::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 31 · function

```
ITextureShareSerializeStream & FTextureShareCoreResourceDesc::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 31–34

```
33 Возвращает Stream << ResourceName << ViewDesc << OperationType << SyncStep << ResourceType
```

<a id="sym-913047"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 37 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName,const FTextureShareCoreViewDesc & InViewDesc,const ETextureShareTextureOp InOperationType,const ETextureShareSyncStep InSyncStep,const ETextureShareResourceType & InResourceType)
```

AST · строки 37–39

```
38 Инициализирует — : ResourceName(InResourceName), ViewDesc(InViewDesc), OperationType(InOperationType), SyncStep(InSyncStep), ResourceType(InResourceType)
39 Пустое тело функции.
```

<a id="sym-913048"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 41 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName,const FTextureShareCoreViewDesc & InViewDesc,const ETextureShareTextureOp InOperationType,const ETextureShareSyncStep InSyncStep)
```

AST · строки 41–43

```
42 Инициализирует — : ResourceName(InResourceName), ViewDesc(InViewDesc), OperationType(InOperationType), SyncStep(InSyncStep)
43 Пустое тело функции.
```

<a id="sym-913049"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 45 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName,const FTextureShareCoreViewDesc & InViewDesc,const ETextureShareTextureOp InOperationType)
```

AST · строки 45–47

```
46 Инициализирует — : ResourceName(InResourceName), ViewDesc(InViewDesc), OperationType(InOperationType)
47 Пустое тело функции.
```

<a id="sym-913050"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 49 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName,const ETextureShareTextureOp InOperationType,const ETextureShareSyncStep InSyncStep)
```

AST · строки 49–51

```
50 Инициализирует — : ResourceName(InResourceName), OperationType(InOperationType), SyncStep(InSyncStep)
51 Пустое тело функции.
```

<a id="sym-913051"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 53 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName,const ETextureShareTextureOp InOperationType)
```

AST · строки 53–55

```
54 Инициализирует — : ResourceName(InResourceName), OperationType(InOperationType)
55 Пустое тело функции.
```

<a id="sym-913052"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 57 · function

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc(const FString & InResourceName)
```

AST · строки 57–59

```
58 Инициализирует — : ResourceName(InResourceName)
59 Пустое тело функции.
```

<a id="sym-913053"></a>

## FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 61 · prototype

```
FTextureShareCoreResourceDesc::FTextureShareCoreResourceDesc()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913054"></a>

## FTextureShareCoreResourceDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 64 · function

```
bool FTextureShareCoreResourceDesc::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ViewDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913055"></a>

## FTextureShareCoreResourceDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 69 · function

```
bool FTextureShareCoreResourceDesc::EqualsFunc(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

AST · строки 69–77

```
71 Возвращает ViewDesc.EqualsFunc(InResourceDesc.ViewDesc) && ResourceName == InResourceDesc.ResourceName && ResourceType == InResourceDesc.ResourceType && (OperationType == InResourceDesc.OperationType || OperationType == ETextureShareTextureOp::Undefined || InResourceDesc.OperationType == ETextureShareTextureOp::Undefined)
```

<a id="sym-913056"></a>

## FTextureShareCoreResourceDesc::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceDesc.h, строка 79 · function

```
bool FTextureShareCoreResourceDesc::operator ==(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

AST · строки 79–85

```
81 Возвращает ViewDesc == InResourceDesc.ViewDesc && ResourceName == InResourceDesc.ResourceName && ResourceType == InResourceDesc.ResourceType && OperationType == InResourceDesc.OperationType
```

<a id="sym-913057"></a>

## FTextureShareCoreResourceHandle::~FTextureShareCoreResourceHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 29 · prototype

```
FTextureShareCoreResourceHandle::~FTextureShareCoreResourceHandle()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913058"></a>

## FTextureShareCoreResourceHandle::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 31 · function

```
ITextureShareSerializeStream & FTextureShareCoreResourceHandle::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 31–34

```
33 Возвращает Stream << ResourceDesc << NTHandle << SharedHandle << SharedHandleGuid << GPUIndex
```

<a id="sym-913059"></a>

## FTextureShareCoreResourceHandle::HandleEquals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 37 · function

```
bool FTextureShareCoreResourceHandle::HandleEquals(const FTextureShareCoreResourceHandle & In) const
```

AST · строки 37–42

```
39 Возвращает NTHandle == In.NTHandle && SharedHandleGuid == In.SharedHandleGuid && SharedHandle == In.SharedHandle
```

<a id="sym-913060"></a>

## FTextureShareCoreResourceHandle::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 44 · function

```
bool FTextureShareCoreResourceHandle::EqualsFunc(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

Возвращает результат ResourceDesc.EqualsFunc с аргументами InResourceDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ResourceDesc.EqualsFunc(InResourceDesc)
```

<a id="sym-913061"></a>

## FTextureShareCoreResourceHandle::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 49 · function

```
bool FTextureShareCoreResourceHandle::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ResourceDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ResourceDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913062"></a>

## FTextureShareCoreResourceHandle::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceHandle.h, строка 54 · function

```
bool FTextureShareCoreResourceHandle::operator ==(const FTextureShareCoreResourceHandle & In) const
```

Результат определяет оператор == для левого операнда ResourceDesc и правого операнда In.ResourceDesc.

AST · строки 54–57

```
56 Возвращает ResourceDesc == In.ResourceDesc
```

<a id="sym-913063"></a>

## FTextureShareCoreResourceRequest::~FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 38 · prototype

```
FTextureShareCoreResourceRequest::~FTextureShareCoreResourceRequest()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913064"></a>

## FTextureShareCoreResourceRequest::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 40 · function

```
ITextureShareSerializeStream & FTextureShareCoreResourceRequest::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 40–43

```
42 Возвращает Stream << ResourceDesc << GPUIndex << PixelFormat << Format << Size << Gamma << NumMips
```

<a id="sym-913065"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 46 · prototype

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913066"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 48 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const float InGamma=-1.f)
```

AST · строки 48–51

```
49 Инициализирует — : ResourceDesc(InResourceDesc) , Gamma(InGamma)
51 Пустое тело функции.
```

<a id="sym-913067"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 53 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const FIntPoint & InSize,const float InGamma=-1.f)
```

AST · строки 53–57

```
54 Инициализирует — : ResourceDesc(InResourceDesc) , Size(InSize) , Gamma(InGamma)
57 Пустое тело функции.
```

<a id="sym-913068"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 59 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const DXGI_FORMAT InFormat,const float InGamma=-1.f)
```

AST · строки 59–63

```
60 Инициализирует — : ResourceDesc(InResourceDesc) , Format(InFormat) , Gamma(InGamma)
63 Пустое тело функции.
```

<a id="sym-913069"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 65 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const FIntPoint & InSize,const DXGI_FORMAT InFormat,const float InGamma=-1.f)
```

AST · строки 65–70

```
66 Инициализирует — : ResourceDesc(InResourceDesc) , Format(InFormat) , Size(InSize) , Gamma(InGamma)
70 Пустое тело функции.
```

<a id="sym-913070"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 72 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const EPixelFormat InPixelFormat,const float InGamma=-1.f)
```

AST · строки 72–76

```
73 Инициализирует — : ResourceDesc(InResourceDesc) , PixelFormat(InPixelFormat) , Gamma(InGamma)
76 Пустое тело функции.
```

<a id="sym-913071"></a>

## FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 78 · function

```
FTextureShareCoreResourceRequest::FTextureShareCoreResourceRequest(const FTextureShareCoreResourceDesc & InResourceDesc,const FIntPoint & InSize,const EPixelFormat InPixelFormat,const float InGamma=-1.f)
```

AST · строки 78–83

```
79 Инициализирует — : ResourceDesc(InResourceDesc) , PixelFormat(InPixelFormat) , Size(InSize) , Gamma(InGamma)
83 Пустое тело функции.
```

<a id="sym-913072"></a>

## FTextureShareCoreResourceRequest::SetPixelFormat

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 88 · function

```
void FTextureShareCoreResourceRequest::SetPixelFormat(uint32 InPixelFormat)
```

AST · строки 88–91

```
90 Записывает в PixelFormat значение (EPixelFormat)InPixelFormat
```

<a id="sym-913073"></a>

## FTextureShareCoreResourceRequest::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 93 · function

```
bool FTextureShareCoreResourceRequest::EqualsFunc(const FTextureShareCoreResourceDesc & InResourceDesc) const
```

Возвращает результат ResourceDesc.EqualsFunc с аргументами InResourceDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ResourceDesc.EqualsFunc(InResourceDesc)
```

<a id="sym-913074"></a>

## FTextureShareCoreResourceRequest::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 98 · function

```
bool FTextureShareCoreResourceRequest::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ResourceDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ResourceDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913075"></a>

## FTextureShareCoreResourceRequest::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ResourceRequest.h, строка 103 · function

```
bool FTextureShareCoreResourceRequest::operator ==(const FTextureShareCoreResourceRequest & InResourceRequest) const
```

Результат определяет оператор == для левого операнда ResourceDesc и правого операнда InResourceRequest.ResourceDesc.

AST · строки 103–106

```
105 Возвращает ResourceDesc == InResourceRequest.ResourceDesc
```

<a id="sym-913076"></a>

## FTextureShareCoreSceneViewMatrices::~FTextureShareCoreSceneViewMatrices

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 44 · prototype

```
FTextureShareCoreSceneViewMatrices::~FTextureShareCoreSceneViewMatrices()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913077"></a>

## FTextureShareCoreSceneViewMatrices::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 46 · function

```
ITextureShareSerializeStream & FTextureShareCoreSceneViewMatrices::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 46–51

```
48 Возвращает Stream << ProjectionMatrix << ProjectionNoAAMatrix << ViewMatrix << ViewProjectionMatrix << TranslatedViewProjectionMatrix << PreViewTranslation << ViewOrigin << ProjectionScale << TemporalAAProjectionJitter << ScreenScale
```

<a id="sym-913078"></a>

## FTextureShareCoreSceneView::~FTextureShareCoreSceneView

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 87 · prototype

```
FTextureShareCoreSceneView::~FTextureShareCoreSceneView()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913079"></a>

## FTextureShareCoreSceneView::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 89 · function

```
ITextureShareSerializeStream & FTextureShareCoreSceneView::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 89–95

```
91 Возвращает Stream << ViewMatrices << UnscaledViewRect << UnconstrainedViewRect << ViewLocation << ViewRotation << BaseHmdOrientation << BaseHmdLocation << WorldToMetersScale << StereoViewIndex << PrimaryViewIndex << FOV << DesiredFOV
```

<a id="sym-913080"></a>

## FTextureShareCoreSceneGameTime::~FTextureShareCoreSceneGameTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 112 · prototype

```
FTextureShareCoreSceneGameTime::~FTextureShareCoreSceneGameTime()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913081"></a>

## FTextureShareCoreSceneGameTime::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 114 · function

```
ITextureShareSerializeStream & FTextureShareCoreSceneGameTime::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 114–118

```
116 Возвращает Stream << RealTimeSeconds << WorldTimeSeconds << DeltaRealTimeSeconds << DeltaWorldTimeSeconds
```

<a id="sym-913082"></a>

## FTextureShareCoreSceneViewFamily::~FTextureShareCoreSceneViewFamily

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 144 · prototype

```
FTextureShareCoreSceneViewFamily::~FTextureShareCoreSceneViewFamily()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913083"></a>

## FTextureShareCoreSceneViewFamily::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 146 · function

```
ITextureShareSerializeStream & FTextureShareCoreSceneViewFamily::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 146–149

```
148 Возвращает Stream << GameTime << FrameNumber << bIsHDR << GammaCorrection << SecondaryViewFraction
```

<a id="sym-913084"></a>

## FTextureShareCoreSceneViewData::~FTextureShareCoreSceneViewData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 169 · prototype

```
FTextureShareCoreSceneViewData::~FTextureShareCoreSceneViewData()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913085"></a>

## FTextureShareCoreSceneViewData::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 171 · function

```
ITextureShareSerializeStream & FTextureShareCoreSceneViewData::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 171–174

```
173 Возвращает Stream << ViewDesc << View << ViewFamily
```

<a id="sym-913086"></a>

## FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 177 · prototype

```
FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913087"></a>

## FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 179 · function

```
FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData(const FString & InViewId,const ETextureShareEyeType InEyeType=ETextureShareEyeType::Default)
```

AST · строки 179–181

```
180 Инициализирует — : ViewDesc(InViewId, InEyeType)
181 Пустое тело функции.
```

<a id="sym-913088"></a>

## FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 183 · function

```
FTextureShareCoreSceneViewData::FTextureShareCoreSceneViewData(const FTextureShareCoreViewDesc & InViewDesc)
```

AST · строки 183–185

```
184 Инициализирует — : ViewDesc(InViewDesc)
185 Пустое тело функции.
```

<a id="sym-913089"></a>

## FTextureShareCoreSceneViewData::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 188 · function

```
bool FTextureShareCoreSceneViewData::EqualsFunc(const FTextureShareCoreSceneViewData & InViewData) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewData.ViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает ViewDesc.EqualsFunc(InViewData.ViewDesc)
```

<a id="sym-913090"></a>

## FTextureShareCoreSceneViewData::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 193 · function

```
bool FTextureShareCoreSceneViewData::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

Возвращает результат ViewDesc.EqualsFunc с аргументами InViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает ViewDesc.EqualsFunc(InViewDesc)
```

<a id="sym-913091"></a>

## FTextureShareCoreSceneViewData::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SceneData.h, строка 198 · function

```
bool FTextureShareCoreSceneViewData::operator ==(const FTextureShareCoreSceneViewData & InSceneViewData) const
```

Результат определяет оператор == для левого операнда ViewDesc и правого операнда InSceneViewData.ViewDesc.

AST · строки 198–201

```
200 Возвращает ViewDesc == InSceneViewData.ViewDesc
```

<a id="sym-913092"></a>

## FTextureShareCoreFrameConnectionsSettings::~FTextureShareCoreFrameConnectionsSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 33 · prototype

```
FTextureShareCoreFrameConnectionsSettings::~FTextureShareCoreFrameConnectionsSettings()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913093"></a>

## FTextureShareCoreFrameConnectionsSettings::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 35 · function

```
ITextureShareSerializeStream & FTextureShareCoreFrameConnectionsSettings::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 35–38

```
37 Возвращает Stream << MinValue << AllowedProcessNames << BannedProcessNames
```

<a id="sym-913094"></a>

## FTextureShareCoreFrameConnectionsSettings::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 40 · function

```
bool FTextureShareCoreFrameConnectionsSettings::operator ==(const FTextureShareCoreFrameConnectionsSettings & In) const
```

AST · строки 40–45

```
42 Возвращает MinValue == In.MinValue && AllowedProcessNames.EqualsFunc(In.AllowedProcessNames) && BannedProcessNames.EqualsFunc(In.BannedProcessNames)
```

<a id="sym-913095"></a>

## FTextureShareCoreFrameConnectionsSettings::GetConnectionsState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 48 · function

```
ETextureShareCoreFrameConnectionsState FTextureShareCoreFrameConnectionsSettings::GetConnectionsState(const int32 InReadyToConnectObjectsCount,const int32 InFrameConnectionsCount) const
```

AST · строки 48–65

```
51 Если (MinValue < 1 && InFrameConnectionsCount < 1)
53   Возвращает ETextureShareCoreFrameConnectionsState::SkipFrame
56 Если (InFrameConnectionsCount == InReadyToConnectObjectsCount)
58   Если (MinValue < InReadyToConnectObjectsCount)
60     Возвращает ETextureShareCoreFrameConnectionsState::Accept
64 Возвращает ETextureShareCoreFrameConnectionsState::Wait
```

<a id="sym-913096"></a>

## FTextureShareCoreFrameSyncSettings::~FTextureShareCoreFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 80 · prototype

```
FTextureShareCoreFrameSyncSettings::~FTextureShareCoreFrameSyncSettings()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913097"></a>

## FTextureShareCoreFrameSyncSettings::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 82 · function

```
ITextureShareSerializeStream & FTextureShareCoreFrameSyncSettings::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 82–85

```
84 Возвращает Stream << Steps
```

<a id="sym-913098"></a>

## FTextureShareCoreFrameSyncSettings::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 88 · function

```
bool FTextureShareCoreFrameSyncSettings::EqualsFunc(const FTextureShareCoreFrameSyncSettings & In) const
```

Возвращает результат Steps.EqualsFunc с аргументами In.Steps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Steps.EqualsFunc(In.Steps)
```

<a id="sym-913099"></a>

## FTextureShareCoreTimeOutSettings::~FTextureShareCoreTimeOutSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 126 · prototype

```
FTextureShareCoreTimeOutSettings::~FTextureShareCoreTimeOutSettings()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913100"></a>

## FTextureShareCoreTimeOutSettings::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 128 · function

```
ITextureShareSerializeStream & FTextureShareCoreTimeOutSettings::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 128–134

```
130 Возвращает Stream << MemoryMutexTimeout << FrameBeginTimeOut << FrameSyncTimeOut << FrameBeginTimeOutSplit << FrameSyncTimeOutSplit << ProcessLostStatusTimeOut << ThreadMutexTimeout
```

<a id="sym-913101"></a>

## FTextureShareCoreTimeOutSettings::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 136 · function

```
bool FTextureShareCoreTimeOutSettings::operator ==(const FTextureShareCoreTimeOutSettings & In) const
```

AST · строки 136–145

```
138 Возвращает MemoryMutexTimeout == In.MemoryMutexTimeout && FrameBeginTimeOut == In.FrameBeginTimeOut && FrameSyncTimeOut == In.FrameSyncTimeOut && FrameBeginTimeOutSplit == In.FrameBeginTimeOutSplit && FrameSyncTimeOutSplit == In.FrameSyncTimeOutSplit && ProcessLostStatusTimeOut == In.ProcessLostStatusTimeOut && ThreadMutexTimeout == In.ThreadMutexTimeout
```

<a id="sym-913102"></a>

## FTextureShareCoreSyncSettings::~FTextureShareCoreSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 166 · prototype

```
FTextureShareCoreSyncSettings::~FTextureShareCoreSyncSettings()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913103"></a>

## FTextureShareCoreSyncSettings::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 168 · function

```
ITextureShareSerializeStream & FTextureShareCoreSyncSettings::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 168–171

```
170 Возвращает Stream << FrameConnectionSettings << TimeoutSettings << FrameSyncSettings
```

<a id="sym-913104"></a>

## FTextureShareCoreSyncSettings::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_SyncSettings.h, строка 173 · function

```
bool FTextureShareCoreSyncSettings::operator ==(const FTextureShareCoreSyncSettings & In) const
```

AST · строки 173–178

```
175 Возвращает FrameConnectionSettings == (In.FrameConnectionSettings) && TimeoutSettings == In.TimeoutSettings && FrameSyncSettings.EqualsFunc(In.FrameSyncSettings)
```

<a id="sym-913105"></a>

## FTextureShareCoreViewDesc::~FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 24 · prototype

```
FTextureShareCoreViewDesc::~FTextureShareCoreViewDesc()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913106"></a>

## FTextureShareCoreViewDesc::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 26 · function

```
ITextureShareSerializeStream & FTextureShareCoreViewDesc::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 26–29

```
28 Возвращает Stream << SrcId << Id << EyeType
```

<a id="sym-913107"></a>

## FTextureShareCoreViewDesc::FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 32 · prototype

```
FTextureShareCoreViewDesc::FTextureShareCoreViewDesc()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913108"></a>

## FTextureShareCoreViewDesc::FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 34 · function

```
FTextureShareCoreViewDesc::FTextureShareCoreViewDesc(const FTextureShareCoreViewDesc & In)
```

AST · строки 34–36

```
35 Инициализирует — : SrcId(In.SrcId), Id(In.Id), EyeType(In.EyeType)
36 Пустое тело функции.
```

<a id="sym-913109"></a>

## FTextureShareCoreViewDesc::FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 38 · function

```
FTextureShareCoreViewDesc::FTextureShareCoreViewDesc(const FString & InSrcViewId,const FString & InViewId,const ETextureShareEyeType InEyeType=ETextureShareEyeType::Default)
```

AST · строки 38–40

```
39 Инициализирует — : SrcId(InSrcViewId), Id(InViewId), EyeType(InEyeType)
40 Пустое тело функции.
```

<a id="sym-913110"></a>

## FTextureShareCoreViewDesc::FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 42 · function

```
FTextureShareCoreViewDesc::FTextureShareCoreViewDesc(const FString & InViewId,const ETextureShareEyeType InEyeType=ETextureShareEyeType::Default)
```

AST · строки 42–44

```
43 Инициализирует — : Id(InViewId), EyeType(InEyeType)
44 Пустое тело функции.
```

<a id="sym-913111"></a>

## FTextureShareCoreViewDesc::FTextureShareCoreViewDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 46 · function

```
FTextureShareCoreViewDesc::FTextureShareCoreViewDesc(const ETextureShareEyeType InEyeType)
```

AST · строки 46–48

```
47 Инициализирует — : EyeType(InEyeType)
48 Пустое тело функции.
```

<a id="sym-913112"></a>

## FTextureShareCoreViewDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 50 · function

```
bool FTextureShareCoreViewDesc::EqualsFunc(const FString & InViewId) const
```

Результат определяет оператор == для левого операнда InViewId и правого операнда Id.

AST · строки 50–53

```
52 Возвращает InViewId == Id
```

<a id="sym-913113"></a>

## FTextureShareCoreViewDesc::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 55 · function

```
bool FTextureShareCoreViewDesc::EqualsFunc(const FTextureShareCoreViewDesc & InViewDesc) const
```

AST · строки 55–58

```
57 Возвращает InViewDesc.Id == Id && EyeType == InViewDesc.EyeType
```

<a id="sym-913114"></a>

## FTextureShareCoreViewDesc::operator ==

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Containers/TextureShareCoreContainers_ViewDesc.h, строка 60 · function

```
bool FTextureShareCoreViewDesc::operator ==(const FTextureShareCoreViewDesc & InViewDesc) const
```

AST · строки 60–63

```
62 Возвращает InViewDesc.Id == Id && EyeType == InViewDesc.EyeType
```

<a id="sym-913115"></a>

## FTextureShareCoreD3D11ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.cpp, строка 12 · function

```
bool FTextureShareCoreD3D11ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,ID3D11Texture2D * InResourceD3D11,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

AST · строки 12–37

```
14 Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
17 Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.FindByNativeResourcePtr(InResourceD3D11))
19   Записывает в OutResourceHandle значение ExistResourcesCacheItem->GetHandle()
21   Вызывает check(OutResourceHandle.EqualsFunc(InResourceDesc))
23   Возвращает true
27 Объявляет — TSharedPtr<FTextureShareCoreResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreD3D11ResourcesCacheItem>(InResourceD3D11, InResourceDesc, SecurityAttributes->GetSecurityAttributes(ETextureShareSecurityAttributesType::Resource));
28 Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
30   Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
31   Записывает в OutResourceHandle значение NewResourcesCacheItem->GetHandle()
33   Возвращает true
36 Возвращает false
```

<a id="sym-913116"></a>

## FTextureShareCoreD3D11ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.cpp, строка 39 · function

```
ID3D11Texture2D * FTextureShareCoreD3D11ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 39–59

```
41 Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
44 Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.Find(InResourceHandle))
46   Возвращает static_cast<ID3D11Texture2D*>(ExistResourcesCacheItem->GetNativeResource())
50 Объявляет — TSharedPtr<FTextureShareCoreResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreD3D11ResourcesCacheItem>(InD3D11Device, InResourceHandle);
51 Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
53   Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
55   Возвращает static_cast<ID3D11Texture2D*>(NewResourcesCacheItem->GetNativeResource())
58 Возвращает nullptr
```

<a id="sym-913117"></a>

## FTextureShareCoreD3D11ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.cpp, строка 61 · function

```
bool FTextureShareCoreD3D11ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Texture2D * InResourceD3D11)
```

AST · строки 61–64

```
63 Возвращает GetObjectCachedResources(InObjectDesc).RemoveByNativeResourcePtr(InResourceD3D11)
```

<a id="sym-913118"></a>

## FTextureShareCoreD3D11ResourcesCache::FTextureShareCoreD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.h, строка 18 · function

```
FTextureShareCoreD3D11ResourcesCache::FTextureShareCoreD3D11ResourcesCache(const TSharedPtr<FTextureShareCoreSecurityAttributes> & InSecurityAttributes)
```

AST · строки 18–20

```
19 Инициализирует — : SecurityAttributes(InSecurityAttributes)
20 Пустое тело функции.
```

<a id="sym-913119"></a>

## FTextureShareCoreD3D11ResourcesCache::~FTextureShareCoreD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.h, строка 21 · prototype

```
FTextureShareCoreD3D11ResourcesCache::~FTextureShareCoreD3D11ResourcesCache()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913120"></a>

## FTextureShareCoreD3D11ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.h, строка 24 · prototype

```
bool FTextureShareCoreD3D11ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,ID3D11Texture2D * InResourceD3D11,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913115)

<a id="sym-913121"></a>

## FTextureShareCoreD3D11ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.h, строка 25 · prototype

```
ID3D11Texture2D * FTextureShareCoreD3D11ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913116)

<a id="sym-913122"></a>

## FTextureShareCoreD3D11ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCache.h, строка 26 · prototype

```
bool FTextureShareCoreD3D11ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Texture2D * InResourceD3D11)
```

[Разбор связанной реализации](symbols-0914.md#sym-913117)

<a id="sym-913123"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::GetD3D11ComErrorDescription

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 11 · function

```
const FString UE::TextureShareCore::D3D11ResourcesCacheItem::GetD3D11ComErrorDescription(HRESULT Res)
```

AST · строки 11–29

```
13 Объявляет — const uint32 BufSize = 4096;
14 Объявляет — WIDECHAR buffer[4096];
15 Если (::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Res, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), buffer, sizeof(buffer) / sizeof(*buffer), nullptr))
23   Возвращает buffer
25 Иначе
27   Возвращает TEXT("[cannot find d3d11 error description]")
```

<a id="sym-913124"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::GetUniqueD3D11ResourceHandleName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 31 · function

```
FString UE::TextureShareCore::D3D11ResourcesCacheItem::GetUniqueD3D11ResourceHandleName(const FGuid & InResourceGuid)
```

AST · строки 31–34

```
33 Возвращает FString::Printf(TEXT("Global\\%s"), *InResourceGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces))
```

<a id="sym-913125"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11CreateSharedNTHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 36 · function

```
bool UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11CreateSharedNTHandle(ID3D11Texture2D * InResourceD3D11,const void * InSecurityAttributes,FGuid & OutResourceHandleGuid,HANDLE & OutSharedNTHandle)
```

AST · строки 36–72

```
38 Объявляет — TRefCountPtr<IDXGIResource1> DXGIResource1;
41 Объявляет — HRESULT Result = InResourceD3D11->QueryInterface(IID_PPV_ARGS(DXGIResource1.GetInitReference()));
42 Если (FAILED(Result))
44   Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateNamedNTHandle::QueryInterface failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
46   Возвращает false
50 Если (DXGIResource1.IsValid())
52   Записывает в OutResourceHandleGuid значение FGuid::NewGuid()
55   Объявляет — const DWORD dwAccess = GENERIC_ALL;
58   Объявляет — HRESULT Result = DXGIResource1->CreateSharedHandle((const SECURITY_ATTRIBUTES*)InSecurityAttributes, dwAccess, *GetUniqueD3D11ResourceHandleName(OutResourceHandleGuid), &OutSharedNTHandle);
59   Если (FAILED(Result))
61     Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateNamedNTHandle::CreateSharedHandle failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
63     Возвращает false
66   Возвращает OutSharedNTHandle != NULL
69 Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateNamedNTHandle::DXGIResource1 invalid")
71 Возвращает false
```

<a id="sym-913126"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11CreateSharedHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 74 · function

```
bool UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11CreateSharedHandle(ID3D11Texture2D * InResourceD3D11,HANDLE & OutSharedHandle)
```

AST · строки 74–107

```
77 Объявляет — TRefCountPtr<IDXGIResource> DXGIResource;
79 Объявляет — HRESULT Result = InResourceD3D11->QueryInterface(IID_PPV_ARGS(DXGIResource.GetInitReference()));
80 Если (FAILED(Result))
82   Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateSharedHandle::QueryInterface failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
84   Возвращает false
88 Если (DXGIResource.IsValid())
93   Объявляет — HRESULT Result = DXGIResource->GetSharedHandle(&OutSharedHandle);
94   Если (FAILED(Result))
96     Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateSharedHandle::GetSharedHandle failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
98     Возвращает false
101   Возвращает OutSharedHandle != NULL
104 Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11CreateSharedHandle::DXGIResource invalid")
106 Возвращает false
```

<a id="sym-913127"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11OpenSharedHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 109 · function

```
ID3D11Texture2D * UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11OpenSharedHandle(ID3D11Device * InD3D11Device,const HANDLE InSharedResourceHandle)
```

AST · строки 109–125

```
112 Если (InD3D11Device && InSharedResourceHandle)
114   Объявляет — ID3D11Texture2D* D3D11Resource = nullptr;
115   Объявляет — HRESULT Result = InD3D11Device->OpenSharedResource(InSharedResourceHandle, __uuidof(ID3D11Texture2D), (LPVOID*)&D3D11Resource);
116   Если (SUCCEEDED(Result))
118     Возвращает D3D11Resource
121   Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11OpenSharedResourceFromHandle::OpenSharedResource failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
124 Возвращает nullptr
```

<a id="sym-913128"></a>

## UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11OpenSharedNTHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 127 · function

```
ID3D11Texture2D * UE::TextureShareCore::D3D11ResourcesCacheItem::D3D11OpenSharedNTHandle(ID3D11Device * InD3D11Device,const FGuid & InResourceHandleGuid,const HANDLE & InSharedNTHandle)
```

AST · строки 127–178

```
129 Объявляет — const bool bOpenNamedHandle = InResourceHandleGuid.IsValid();
130 Если (bOpenNamedHandle || InSharedNTHandle)
135   Объявляет — TRefCountPtr <ID3D11Device1> D3D11Device1;
137   Объявляет — HRESULT Result = InD3D11Device->QueryInterface(__uuidof(ID3D11Device1), (void**)D3D11Device1.GetInitReference());
138   Если (FAILED(Result))
140     Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11OpenSharedNTHandle::QueryInterface failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
142     Возвращает nullptr
146   Если (D3D11Device1.IsValid())
148     Объявляет — ID3D11Texture2D* D3D11Resource = nullptr;
150     Если (bOpenNamedHandle)
152       Объявляет — const DWORD dwDesiredAccess = DXGI_SHARED_RESOURCE_READ | DXGI_SHARED_RESOURCE_WRITE;
154       Объявляет — HRESULT Result = D3D11Device1->OpenSharedResourceByName(*GetUniqueD3D11ResourceHandleName(InResourceHandleGuid), dwDesiredAccess, __uuidof(ID3D11Texture2D), (LPVOID*)&D3D11Resource);
155       Если (SUCCEEDED(Result))
157         Возвращает D3D11Resource
160       Вызывает UE_LOGF(LogTextureShareCoreD3D, Warning, "D3D11OpenSharedNTHandle::OpenSharedResourceByName failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
164     Если (InSharedNTHandle)
166       Объявляет — HRESULT Result = D3D11Device1->OpenSharedResource1(InSharedNTHandle, __uuidof(ID3D11Texture2D), (LPVOID*)&D3D11Resource);
167       Если (SUCCEEDED(Result))
169         Возвращает D3D11Resource
172       Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D11OpenSharedNTHandle::OpenSharedResource1 failed: 0x%X - %ls", Result, *GetD3D11ComErrorDescription(Result))
177 Возвращает nullptr
```

<a id="sym-913129"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::~FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 185 · function

```
FTextureShareCoreD3D11ResourcesCacheItem::~FTextureShareCoreD3D11ResourcesCacheItem()
```

AST · строки 185–192

```
187 Если (bNeedReleaseD3D11Resource && D3D11Resource)
189   Вызывает D3D11Resource->Release()
190   Записывает в D3D11Resource значение nullptr
```

<a id="sym-913130"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 195 · function

```
FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem(ID3D11Texture2D * InResourceD3D11,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

AST · строки 195–245

```
197 Если (InResourceD3D11)
199   Объявляет — D3D11_TEXTURE2D_DESC InDesc;
200   Вызывает InResourceD3D11->GetDesc(&InDesc)
210   Объявляет — bool bResourceUseNTHandle = (InDesc.MiscFlags & D3D11_RESOURCE_MISC_SHARED_NTHANDLE) != 0;
211   Если (bResourceUseNTHandle)
213     Объявляет — FGuid ResourceHandleGuid;
214     Объявляет — HANDLE SharedNTHandle;
215     Если (D3D11CreateSharedNTHandle(InResourceD3D11, InSecurityAttributes, ResourceHandleGuid, SharedNTHandle))
218       Записывает в bNeedReleaseNTHandle значение true
220       Записывает в Handle.ResourceDesc значение InResourceDesc
221       Записывает в Handle.NTHandle значение SharedNTHandle
222       Записывает в Handle.SharedHandleGuid значение ResourceHandleGuid
223       Записывает в Handle.SharedHandle значение NULL
226       Записывает в D3D11Resource значение InResourceD3D11
228       Завершает вызов без значения
233   Объявляет — HANDLE SharedHandle;
234   Если (D3D11CreateSharedHandle(InResourceD3D11, SharedHandle))
236     Записывает в Handle.ResourceDesc значение InResourceDesc
237     Записывает в Handle.NTHandle значение NULL
238     Записывает в Handle.SharedHandleGuid значение FGuid()
239     Записывает в Handle.SharedHandle значение SharedHandle
242     Записывает в D3D11Resource значение InResourceD3D11
```

<a id="sym-913131"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.cpp, строка 248 · function

```
FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem(ID3D11Device * InD3D11Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 248–269

```
250 Записывает в Handle значение InResourceHandle
252 Если (InD3D11Device)
255   Если (Handle.SharedHandle)
257     Записывает в D3D11Resource значение D3D11OpenSharedHandle(InD3D11Device, Handle.SharedHandle)
261   Если (D3D11Resource == nullptr)
263     Записывает в D3D11Resource значение D3D11OpenSharedNTHandle(InD3D11Device, Handle.SharedHandleGuid, Handle.NTHandle)
267   Записывает в bNeedReleaseD3D11Resource значение (D3D11Resource != nullptr)
```

<a id="sym-913132"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.h, строка 15 · prototype

```
FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem(ID3D11Texture2D * InResourceD3D11,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913130)

Комментарий исходника

```
Create shared resource
```

<a id="sym-913133"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.h, строка 18 · prototype

```
FTextureShareCoreD3D11ResourcesCacheItem::FTextureShareCoreD3D11ResourcesCacheItem(ID3D11Device * InD3D11Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913131)

Комментарий исходника

```
Open shared resource
```

<a id="sym-913134"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::~FTextureShareCoreD3D11ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.h, строка 20 · prototype

```
FTextureShareCoreD3D11ResourcesCacheItem::~FTextureShareCoreD3D11ResourcesCacheItem()
```

[Разбор связанной реализации](symbols-0914.md#sym-913129)

<a id="sym-913135"></a>

## FTextureShareCoreD3D11ResourcesCacheItem::GetNativeResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D11/TextureShareCoreD3D11ResourcesCacheItem.h, строка 22 · function

```
void * FTextureShareCoreD3D11ResourcesCacheItem::GetNativeResource() const
```

AST · строки 22–25

```
24 Возвращает D3D11Resource
```

<a id="sym-913136"></a>

## FTextureShareCoreD3D12ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.cpp, строка 12 · function

```
bool FTextureShareCoreD3D12ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const uint32 InResourceGPUIndex,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

AST · строки 12–40

```
14 Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
17 Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.FindByNativeResourcePtr(InResourceD3D12))
19   Записывает в OutResourceHandle значение ExistResourcesCacheItem->GetHandle()
21   Вызывает check(OutResourceHandle.EqualsFunc(InResourceDesc))
23   Возвращает true
27 Объявляет — TSharedPtr<FTextureShareCoreD3D12ResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreD3D12ResourcesCacheItem>(InD3D12Device, InResourceD3D12, InResourceDesc, SecurityAttributes->GetSecurityAttributes(ETextureShareSecurityAttributesType::Resource));
28 Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
31   Вызывает NewResourcesCacheItem->SetResourceHandleGPUIndex(InResourceGPUIndex)
33   Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
34   Записывает в OutResourceHandle значение NewResourcesCacheItem->GetHandle()
36   Возвращает true
39 Возвращает false
```

<a id="sym-913137"></a>

## FTextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.cpp, строка 42 · function

```
ID3D12Resource * FTextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

AST · строки 42–67

```
44 Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
47 Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.FindByResourceDesc(InResourceDesc))
49   Записывает в OutResourceHandle значение ExistResourcesCacheItem->GetHandle()
51   Вызывает check(OutResourceHandle.EqualsFunc(InResourceDesc))
53   Возвращает (ID3D12Resource*)ExistResourcesCacheItem->GetNativeResource()
57 Объявляет — TSharedPtr<FTextureShareCoreD3D12ResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreD3D12ResourcesCacheItem>(InD3D12Device, InWidth, InHeight, InFormat, InResourceDesc, SecurityAttributes->GetSecurityAttributes(ETextureShareSecurityAttributesType::Resource));
58 Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
60   Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
61   Записывает в OutResourceHandle значение NewResourcesCacheItem->GetHandle()
63   Возвращает NewResourcesCacheItem->D3D12Resource
66 Возвращает nullptr
```

<a id="sym-913138"></a>

## FTextureShareCoreD3D12ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.cpp, строка 69 · function

```
ID3D12Resource * FTextureShareCoreD3D12ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 69–89

```
71 Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
74 Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.Find(InResourceHandle))
76   Возвращает static_cast<ID3D12Resource*>(ExistResourcesCacheItem->GetNativeResource())
80 Объявляет — TSharedPtr<FTextureShareCoreResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreD3D12ResourcesCacheItem>(InD3D12Device, InResourceHandle);
81 Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
83   Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
85   Возвращает static_cast<ID3D12Resource*>(NewResourcesCacheItem->GetNativeResource())
88 Возвращает nullptr
```

<a id="sym-913139"></a>

## FTextureShareCoreD3D12ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.cpp, строка 91 · function

```
bool FTextureShareCoreD3D12ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Resource * InResourceD3D12)
```

AST · строки 91–94

```
93 Возвращает GetObjectCachedResources(InObjectDesc).RemoveByNativeResourcePtr(InResourceD3D12)
```

<a id="sym-913140"></a>

## FTextureShareCoreD3D12ResourcesCache::FTextureShareCoreD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 18 · function

```
FTextureShareCoreD3D12ResourcesCache::FTextureShareCoreD3D12ResourcesCache(const TSharedPtr<FTextureShareCoreSecurityAttributes> & InSecurityAttributes)
```

AST · строки 18–20

```
19 Инициализирует — : SecurityAttributes(InSecurityAttributes)
20 Пустое тело функции.
```

<a id="sym-913141"></a>

## FTextureShareCoreD3D12ResourcesCache::~FTextureShareCoreD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 21 · prototype

```
FTextureShareCoreD3D12ResourcesCache::~FTextureShareCoreD3D12ResourcesCache()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913142"></a>

## FTextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 24 · prototype

```
ID3D12Resource * FTextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913137)

<a id="sym-913143"></a>

## FTextureShareCoreD3D12ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 26 · prototype

```
bool FTextureShareCoreD3D12ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const uint32 InResourceGPUIndex,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913136)

<a id="sym-913144"></a>

## FTextureShareCoreD3D12ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 27 · prototype

```
ID3D12Resource * FTextureShareCoreD3D12ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913138)

<a id="sym-913145"></a>

## FTextureShareCoreD3D12ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCache.h, строка 28 · prototype

```
bool FTextureShareCoreD3D12ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Resource * InResourceD3D12)
```

[Разбор связанной реализации](symbols-0914.md#sym-913139)

<a id="sym-913146"></a>

## UE::TextureShareCore::D3D12ResourcesCacheItem::GetD3D12ComErrorDescription

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 11 · function

```
const FString UE::TextureShareCore::D3D12ResourcesCacheItem::GetD3D12ComErrorDescription(HRESULT Res)
```

AST · строки 11–29

```
13 Объявляет — const uint32 BufSize = 4096;
14 Объявляет — WIDECHAR buffer[4096];
15 Если (::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Res, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), buffer, sizeof(buffer) / sizeof(*buffer), nullptr))
23   Возвращает buffer
25 Иначе
27   Возвращает TEXT("[cannot find d3d12 error description]")
```

<a id="sym-913147"></a>

## UE::TextureShareCore::D3D12ResourcesCacheItem::GetUniqueD3D12ResourceHandleName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 31 · function

```
FString UE::TextureShareCore::D3D12ResourcesCacheItem::GetUniqueD3D12ResourceHandleName(const FGuid & InResourceGuid)
```

AST · строки 31–34

```
33 Возвращает FString::Printf(TEXT("Global\\%s"), *InResourceGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces))
```

<a id="sym-913148"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::~FTextureShareCoreD3D12ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 41 · function

```
FTextureShareCoreD3D12ResourcesCacheItem::~FTextureShareCoreD3D12ResourcesCacheItem()
```

AST · строки 41–48

```
43 Если (bNeedReleaseD3D12Resource && D3D12Resource)
45   Вызывает D3D12Resource->Release()
46   Записывает в D3D12Resource значение nullptr
```

<a id="sym-913149"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 51 · function

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedResource(ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

AST · строки 51–84

```
53 Если (InD3D12Device && InResourceD3D12)
55   Объявляет — FGuid ResourceHandleGuid = FGuid::NewGuid();
58   Объявляет — const DWORD dwAccess = GENERIC_ALL;
61   Объявляет — HANDLE SharedNTHandle;
63   Объявляет — HRESULT Result = InD3D12Device->CreateSharedHandle(InResourceD3D12, (const SECURITY_ATTRIBUTES*)InSecurityAttributes, dwAccess, *GetUniqueD3D12ResourceHandleName(ResourceHandleGuid), &SharedNTHandle);
64   Если (FAILED(Result))
66     Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12CreateSharedHandle failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
67     Завершает вызов без значения
71   Если (SharedNTHandle)
73     Записывает в bNeedReleaseNTHandle значение true
75     Записывает в Handle.ResourceDesc значение InResourceDesc
76     Записывает в Handle.SharedHandleGuid значение ResourceHandleGuid
77     Записывает в Handle.NTHandle значение SharedNTHandle
78     Записывает в Handle.SharedHandle значение NULL
81     Записывает в D3D12Resource значение InResourceD3D12
```

<a id="sym-913150"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedCrossAdapterResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 86 · function

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedCrossAdapterResource(ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

AST · строки 86–126

```
88 Объявляет — const uint32 ActualMSAACount = 1;
89 Объявляет — const uint32 ActualMSAAQuality = 0;
91 Объявляет — D3D12_RESOURCE_DESC CrossAdapterResourceDesc = CD3DX12_RESOURCE_DESC::Tex2D( InFormat, InWidth, InHeight, 1, // Array size 1, ActualMSAACount, ActualMSAAQuality, D3D12_RESOURCE_FLAG_NONE);
101 Записывает в CrossAdapterResourceDesc.Flags значение D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER | D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
102 Записывает в CrossAdapterResourceDesc.Layout значение D3D12_TEXTURE_LAYOUT_ROW_MAJOR
104 Объявляет — CD3DX12_HEAP_PROPERTIES HeapProperty(D3D12_HEAP_TYPE_DEFAULT);
106 Объявляет — ID3D12Resource* D3D12CrossAdapterResource = nullptr;
108 Объявляет — HRESULT Result = InD3D12Device->CreateCommittedResource( &HeapProperty, D3D12_HEAP_FLAG_SHARED | D3D12_HEAP_FLAG_SHARED_CROSS_ADAPTER, &CrossAdapterResourceDesc, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, nullptr, IID_PPV_ARGS(&D3D12CrossAdapterResource) );
117 Если (SUCCEEDED(Result))
119   Вызывает ImplCreateSharedResource(InD3D12Device, D3D12CrossAdapterResource, InResourceDesc, InSecurityAttributes)
120   Записывает в bNeedReleaseD3D12Resource значение true
122   Завершает вызов без значения
125 Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12CreateCrossAdapterResource failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
```

<a id="sym-913151"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplOpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.cpp, строка 129 · function

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplOpenSharedResource(ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 129–186

```
131 Записывает в Handle значение InResourceHandle
133 Если (InD3D12Device)
135   Если (Handle.SharedHandleGuid.IsValid())
137     Объявляет — HANDLE NamedNTHandleHandle = nullptr;
139     Объявляет — HRESULT Result = InD3D12Device->OpenSharedHandleByName(*GetUniqueD3D12ResourceHandleName(InResourceHandle.SharedHandleGuid), GENERIC_ALL, &NamedNTHandleHandle);
140     Если (FAILED(Result))
142       Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12OpenSharedHandleByName failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
143       Завершает вызов без значения
147     Если (NamedNTHandleHandle)
149       Объявляет — HRESULT Result = InD3D12Device->OpenSharedHandle(NamedNTHandleHandle, __uuidof(ID3D12Resource), (LPVOID*)&D3D12Resource);
150       Вызывает CloseHandle(NamedNTHandleHandle)
152       Если (FAILED(Result))
154         Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12OpenSharedHandle failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
155         Завершает вызов без значения
161   Если (D3D12Resource == nullptr && InResourceHandle.NTHandle)
163     Объявляет — HRESULT Result = InD3D12Device->OpenSharedHandle(InResourceHandle.NTHandle, __uuidof(ID3D12Resource), (LPVOID*)&D3D12Resource);
165     Если (FAILED(Result))
167       Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12OpenSharedNTHandle failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
168       Завершает вызов без значения
172   Если (D3D12Resource == nullptr && InResourceHandle.SharedHandle)
174     Объявляет — HRESULT Result = InD3D12Device->OpenSharedHandle(InResourceHandle.SharedHandle, __uuidof(ID3D12Resource), (LPVOID*)&D3D12Resource);
176     Если (FAILED(Result))
178       Вызывает UE_LOGF(LogTextureShareCoreD3D, Error, "D3D12OpenSharedHandle failed: 0x%X - %ls", Result, *GetD3D12ComErrorDescription(Result))
179       Завершает вызов без значения
184   Записывает в bNeedReleaseD3D12Resource значение D3D12Resource != nullptr
```

<a id="sym-913152"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 15 · function

```
FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem(ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

Передаёт управление ImplCreateSharedResource с аргументами InD3D12Device, InResourceD3D12, InResourceDesc, InSecurityAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает ImplCreateSharedResource(InD3D12Device, InResourceD3D12, InResourceDesc, InSecurityAttributes)
```

<a id="sym-913153"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 21 · function

```
FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem(ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

Передаёт управление ImplCreateSharedCrossAdapterResource с аргументами InD3D12Device, InWidth, InHeight, InFormat, InResourceDesc, InSecurityAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает ImplCreateSharedCrossAdapterResource(InD3D12Device, InWidth, InHeight, InFormat, InResourceDesc, InSecurityAttributes)
```

<a id="sym-913154"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 27 · function

```
FTextureShareCoreD3D12ResourcesCacheItem::FTextureShareCoreD3D12ResourcesCacheItem(ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

Передаёт управление ImplOpenSharedResource с аргументами InD3D12Device, InResourceHandle. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ImplOpenSharedResource(InD3D12Device, InResourceHandle)
```

<a id="sym-913155"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::~FTextureShareCoreD3D12ResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 32 · prototype

```
FTextureShareCoreD3D12ResourcesCacheItem::~FTextureShareCoreD3D12ResourcesCacheItem()
```

[Разбор связанной реализации](symbols-0914.md#sym-913148)

<a id="sym-913156"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::GetNativeResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 34 · function

```
void * FTextureShareCoreD3D12ResourcesCacheItem::GetNativeResource() const
```

AST · строки 34–37

```
36 Возвращает D3D12Resource
```

<a id="sym-913157"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 40 · prototype

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedResource(ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913149)

<a id="sym-913158"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedCrossAdapterResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 41 · prototype

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplCreateSharedCrossAdapterResource(ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913150)

<a id="sym-913159"></a>

## FTextureShareCoreD3D12ResourcesCacheItem::ImplOpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/D3D12/TextureShareCoreD3D12ResourcesCacheItem.h, строка 42 · prototype

```
void FTextureShareCoreD3D12ResourcesCacheItem::ImplOpenSharedResource(ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913151)

<a id="sym-913160"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::Find

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 9 · function

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::Find(const FTextureShareCoreResourceHandle & InResourceHandle)
```

Границы Ctags · строки 9–22

```
11 Объявляет — const int32 Index = Resources.IndexOfByPredicate([InResourceHandle](const TSharedPtr<FTextureShareCoreResourcesCacheItem>& CachedResourcePtrIt) { return CachedResourcePtrIt.IsValid() && CachedResourcePtrIt->HandleEquals(InResourceHandle); });
16 Если (Index != INDEX_NONE)
18   Возвращает Resources[Index].Get()
21 Возвращает nullptr
```

<a id="sym-913161"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::Find::__anon9144564f0102

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 12 · function

```
FTextureShareCoreResourcesCache::FObjectCachedResources::Find::__anon9144564f0102(const TSharedPtr<FTextureShareCoreResourcesCacheItem>& CachedResourcePtrIt)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [InResourceHandle]
13 Возвращает CachedResourcePtrIt.IsValid() && CachedResourcePtrIt->HandleEquals(InResourceHandle)
```

<a id="sym-913162"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 24 · function

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr(const void * InNativeResourcePtr)
```

Границы Ctags · строки 24–40

```
26 Если (InNativeResourcePtr)
28   Объявляет — const int32 Index = Resources.IndexOfByPredicate([InNativeResourcePtr](const TSharedPtr<FTextureShareCoreResourcesCacheItem>& It) { return It.IsValid() && It->GetNativeResource() == InNativeResourcePtr; });
33   Если (Index != INDEX_NONE)
35     Возвращает Resources[Index].Get()
39 Возвращает nullptr
```

<a id="sym-913163"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr::__anon9144564f0202

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 29 · function

```
FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr::__anon9144564f0202(const TSharedPtr<FTextureShareCoreResourcesCacheItem>& It)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [InNativeResourcePtr]
30 Возвращает It.IsValid() && It->GetNativeResource() == InNativeResourcePtr
```

<a id="sym-913164"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 42 · function

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc(const FTextureShareCoreResourceDesc & InResourceDesc)
```

Границы Ctags · строки 42–55

```
44 Объявляет — const int32 Index = Resources.IndexOfByPredicate([InResourceDesc](const TSharedPtr<FTextureShareCoreResourcesCacheItem>& It) { return It.IsValid() && It->GetHandle().ResourceDesc.EqualsFunc(InResourceDesc); });
49 Если (Index != INDEX_NONE)
51   Возвращает Resources[Index].Get()
54 Возвращает nullptr
```

<a id="sym-913165"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc::__anon9144564f0302

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 45 · function

```
FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc::__anon9144564f0302(const TSharedPtr<FTextureShareCoreResourcesCacheItem>& It)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [InResourceDesc]
46 Возвращает It.IsValid() && It->GetHandle().ResourceDesc.EqualsFunc(InResourceDesc)
```

<a id="sym-913166"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::RemoveByNativeResourcePtr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 57 · function

```
bool FTextureShareCoreResourcesCache::FObjectCachedResources::RemoveByNativeResourcePtr(const void * InNativeResourcePtr)
```

Границы Ctags · строки 57–73

```
59 Объявляет — bool bResult = false;
61 Перебор — for (TSharedPtr<FTextureShareCoreResourcesCacheItem>& ItemIt : Resources)
63   Если (ItemIt.IsValid() && ItemIt->GetNativeResource() == InNativeResourcePtr)
65     Вызывает ItemIt.Reset()
66     Записывает в bResult значение true
70 Вызывает Resources.Remove(nullptr)
72 Возвращает bResult
```

<a id="sym-913167"></a>

## FTextureShareCoreResourcesCache::GetObjectCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 78 · function

```
FTextureShareCoreResourcesCache::FObjectCachedResources & FTextureShareCoreResourcesCache::GetObjectCachedResources(const FTextureShareCoreObjectDesc & InObjectDesc)
```

Границы Ctags · строки 78–87

```
80 Объявляет — FObjectCachedResources* const ExistObjectCache = Objects.Find(InObjectDesc.ObjectGuid);
81 Если (ExistObjectCache)
83   Возвращает *ExistObjectCache
86 Возвращает Objects.Add(InObjectDesc.ObjectGuid)
```

<a id="sym-913168"></a>

## FTextureShareCoreResourcesCache::RemoveObjectCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 89 · function

```
bool FTextureShareCoreResourcesCache::RemoveObjectCachedResources(const FTextureShareCoreObjectDesc & InObjectDesc)
```

AST · строки 89–101

```
91 Объявляет — FObjectCachedResources* const ExistObjectCache = Objects.Find(InObjectDesc.ObjectGuid);
92 Если (ExistObjectCache)
94   Вызывает ExistObjectCache->Resources.Empty()
95   Вызывает Objects.Remove(InObjectDesc.ObjectGuid)
97   Возвращает true
100 Возвращает false
```

<a id="sym-913169"></a>

## FTextureShareCoreResourcesCache::RemoveUnusedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.cpp, строка 103 · function

```
void FTextureShareCoreResourcesCache::RemoveUnusedResources(const uint32 InMilisecondsTimeOut)
```

AST · строки 103–122

```
105 Перебор — for (TPair<FGuid, FObjectCachedResources> ObjectCachedResourcesIt : Objects)
107   Перебор — for (TSharedPtr<FTextureShareCoreResourcesCacheItem>& ResourceIt : ObjectCachedResourcesIt.Value.Resources)
109     Если (ResourceIt.IsValid())
111       Если (ResourceIt->IsResourceUnused(InMilisecondsTimeOut))
114         Вызывает ResourceIt.Reset()
120   Вызывает ObjectCachedResourcesIt.Value.Resources.Remove(nullptr)
```

<a id="sym-913170"></a>

## FTextureShareCoreResourcesCache::~FTextureShareCoreResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 13 · prototype

```
FTextureShareCoreResourcesCache::~FTextureShareCoreResourcesCache()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913171"></a>

## FTextureShareCoreResourcesCache::RemoveObjectCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 16 · prototype

```
bool FTextureShareCoreResourcesCache::RemoveObjectCachedResources(const FTextureShareCoreObjectDesc & InObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913168)

<a id="sym-913172"></a>

## FTextureShareCoreResourcesCache::RemoveUnusedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 19 · prototype

```
void FTextureShareCoreResourcesCache::RemoveUnusedResources(const uint32 InMilisecondsTimeOut)
```

[Разбор связанной реализации](symbols-0914.md#sym-913169)

Комментарий исходника

```
Release all resources last used more than specified timeout value
```

<a id="sym-913173"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::Find

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 24 · prototype

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::Find(const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913160)

<a id="sym-913174"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 25 · prototype

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::FindByNativeResourcePtr(const void * InNativeResourcePtr)
```

[Разбор связанной реализации](symbols-0914.md#sym-913162)

<a id="sym-913175"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 26 · prototype

```
FTextureShareCoreResourcesCacheItem * FTextureShareCoreResourcesCache::FObjectCachedResources::FindByResourceDesc(const FTextureShareCoreResourceDesc & InResourceDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913164)

<a id="sym-913176"></a>

## FTextureShareCoreResourcesCache::FObjectCachedResources::RemoveByNativeResourcePtr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 28 · prototype

```
bool FTextureShareCoreResourcesCache::FObjectCachedResources::RemoveByNativeResourcePtr(const void * InNativeResourcePtr)
```

[Разбор связанной реализации](symbols-0914.md#sym-913166)

<a id="sym-913177"></a>

## FTextureShareCoreResourcesCache::GetObjectCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCache.h, строка 35 · prototype

```
FObjectCachedResources & FTextureShareCoreResourcesCache::GetObjectCachedResources(const FTextureShareCoreObjectDesc & InObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913167)

<a id="sym-913178"></a>

## FTextureShareCoreResourcesCacheItem::ReleaseHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.cpp, строка 18 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FTextureShareCoreResourcesCacheItem::ReleaseHandle()
```

AST · строки 18–26

```
21 Если (bNeedReleaseNTHandle && Handle.NTHandle)
23   Вызывает CloseHandle(Handle.NTHandle)
24   Записывает в Handle.NTHandle значение nullptr
```

<a id="sym-913179"></a>

## FTextureShareCoreResourcesCacheItem::UpdateLastAccessTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.cpp, строка 28 · function

```
void FTextureShareCoreResourcesCacheItem::UpdateLastAccessTime()
```

AST · строки 28–31

```
30 Записывает в LastAccessTime значение FTextureShareCoreTime::Cycles64()
```

<a id="sym-913180"></a>

## FTextureShareCoreResourcesCacheItem::IsResourceUnused

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.cpp, строка 33 · function

```
bool FTextureShareCoreResourcesCacheItem::IsResourceUnused(const uint32 InMilisecondsTimeOut) const
```

AST · строки 33–39

```
35 Объявляет — const uint64 ElaspsedCycle64 = FTextureShareCoreTime::Cycles64() - LastAccessTime;
36 Объявляет — const uint32 ElapsedMiliseconds = FTextureShareCoreTime::Cycles64ToMiliseconds(ElaspsedCycle64);
38 Возвращает ElapsedMiliseconds > InMilisecondsTimeOut
```

<a id="sym-913181"></a>

## FTextureShareCoreResourcesCacheItem::FTextureShareCoreResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 13 · function

```
FTextureShareCoreResourcesCacheItem::FTextureShareCoreResourcesCacheItem()
```

Передаёт управление UpdateLastAccessTime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает UpdateLastAccessTime()
```

<a id="sym-913182"></a>

## FTextureShareCoreResourcesCacheItem::~FTextureShareCoreResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 18 · function

```
FTextureShareCoreResourcesCacheItem::~FTextureShareCoreResourcesCacheItem()
```

Передаёт управление ReleaseHandle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ReleaseHandle()
```

<a id="sym-913183"></a>

## FTextureShareCoreResourcesCacheItem::GetNativeResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 23 · function

```
void * FTextureShareCoreResourcesCacheItem::GetNativeResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–26

```
25 Возвращает nullptr
```

<a id="sym-913184"></a>

## FTextureShareCoreResourcesCacheItem::GetHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 29 · function

```
const FTextureShareCoreResourceHandle & FTextureShareCoreResourcesCacheItem::GetHandle() const
```

Границы Ctags · строки 29–32

```
31 Возвращает Handle
```

<a id="sym-913185"></a>

## FTextureShareCoreResourcesCacheItem::SetResourceHandleGPUIndex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 34 · function

```
void FTextureShareCoreResourcesCacheItem::SetResourceHandleGPUIndex(const uint32 InGPUIndex)
```

Выполняет присваивание Handle.GPUIndex из InGPUIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в Handle.GPUIndex значение InGPUIndex
```

<a id="sym-913186"></a>

## FTextureShareCoreResourcesCacheItem::HandleEquals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 39 · function

```
bool FTextureShareCoreResourcesCacheItem::HandleEquals(const FTextureShareCoreResourceHandle & InResourceHandle) const
```

Возвращает результат Handle.HandleEquals с аргументами InResourceHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Handle.HandleEquals(InResourceHandle)
```

<a id="sym-913187"></a>

## FTextureShareCoreResourcesCacheItem::UpdateLastAccessTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 44 · prototype

```
void FTextureShareCoreResourcesCacheItem::UpdateLastAccessTime()
```

[Разбор связанной реализации](symbols-0914.md#sym-913179)

<a id="sym-913188"></a>

## FTextureShareCoreResourcesCacheItem::IsResourceUnused

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 46 · prototype

```
bool FTextureShareCoreResourcesCacheItem::IsResourceUnused(const uint32 InMilisecondsTimeOut) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913180)

<a id="sym-913189"></a>

## FTextureShareCoreResourcesCacheItem::ReleaseHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/TextureShareCoreResourcesCacheItem.h, строка 49 · prototype

```
void FTextureShareCoreResourcesCacheItem::ReleaseHandle()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-0914.md#sym-913182)

<a id="sym-913190"></a>

## FTextureShareCoreVulkanResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.cpp, строка 12 · function

```
bool FTextureShareCoreVulkanResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

AST · строки 12–42

```
14 Ветка препроцессора — #if TEXTURESHARECORE_VULKAN
15   Если (InDeviceVulkanContext.IsValid() && InVulkanResource.IsValid())
17     Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
20     Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.FindByNativeResourcePtr(InVulkanResource.GetNativeResourcePtr()))
22       Записывает в OutResourceHandle значение ExistResourcesCacheItem->GetHandle()
24       Вызывает check(OutResourceHandle.EqualsFunc(InResourceDesc))
26       Возвращает true
30     Объявляет — TSharedPtr<FTextureShareCoreResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreVulkanResourcesCacheItem>(InDeviceVulkanContext, InVulkanResource, InResourceDesc, SecurityAttributes->GetResourceSecurityAttributes());
31     Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
33       Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
34       Записывает в OutResourceHandle значение NewResourcesCacheItem->GetHandle()
36       Возвращает true
41 Возвращает false
```

<a id="sym-913191"></a>

## FTextureShareCoreVulkanResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.cpp, строка 44 · function

```
FTextureShareDeviceVulkanResource FTextureShareCoreVulkanResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 44–72

```
46 Ветка препроцессора — #if TEXTURESHARECORE_VULKAN
47   Если (InDeviceVulkanContext.IsValid())
49     Объявляет — FObjectCachedResources& ObjectResources = GetObjectCachedResources(InObjectDesc);
52     Если (FTextureShareCoreResourcesCacheItem* ExistResourcesCacheItem = ObjectResources.Find(InResourceHandle))
54       Если (FTextureShareCoreVulkanResourcesCacheItem* VulkanResource = static_cast<FTextureShareCoreVulkanResourcesCacheItem*>(ExistResourcesCacheItem))
56         Возвращает VulkanResource->VulkanResource
61     Объявляет — TSharedPtr<FTextureShareCoreVulkanResourcesCacheItem> NewResourcesCacheItem = MakeShared<FTextureShareCoreVulkanResourcesCacheItem>(InDeviceVulkanContext, InResourceHandle);
62     Если (NewResourcesCacheItem.IsValid() && NewResourcesCacheItem->GetNativeResource())
64       Вызывает ObjectResources.Resources.Add(NewResourcesCacheItem)
66       Возвращает NewResourcesCacheItem->VulkanResource
71 Возвращает FTextureShareDeviceVulkanResource()
```

<a id="sym-913192"></a>

## FTextureShareCoreVulkanResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.cpp, строка 74 · function

```
bool FTextureShareCoreVulkanResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource)
```

AST · строки 74–84

```
76 Ветка препроцессора — #if TEXTURESHARECORE_VULKAN
77   Если (InVulkanResource.IsValid())
79     Возвращает GetObjectCachedResources(InObjectDesc).RemoveByNativeResourcePtr(InVulkanResource.GetNativeResourcePtr())
83 Возвращает false
```

<a id="sym-913193"></a>

## FTextureShareCoreVulkanResourcesCache::FTextureShareCoreVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.h, строка 17 · function

```
FTextureShareCoreVulkanResourcesCache::FTextureShareCoreVulkanResourcesCache(const TSharedPtr<FTextureShareCoreSecurityAttributes> & InSecurityAttributes)
```

AST · строки 17–19

```
18 Инициализирует — : SecurityAttributes(InSecurityAttributes)
19 Пустое тело функции.
```

<a id="sym-913194"></a>

## FTextureShareCoreVulkanResourcesCache::~FTextureShareCoreVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.h, строка 20 · prototype

```
FTextureShareCoreVulkanResourcesCache::~FTextureShareCoreVulkanResourcesCache()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913195"></a>

## FTextureShareCoreVulkanResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.h, строка 23 · prototype

```
bool FTextureShareCoreVulkanResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913190)

<a id="sym-913196"></a>

## FTextureShareCoreVulkanResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.h, строка 24 · prototype

```
FTextureShareDeviceVulkanResource FTextureShareCoreVulkanResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913191)

<a id="sym-913197"></a>

## FTextureShareCoreVulkanResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCache.h, строка 25 · prototype

```
bool FTextureShareCoreVulkanResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource)
```

[Разбор связанной реализации](symbols-0914.md#sym-913192)

<a id="sym-913198"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::FTextureShareCoreVulkanLibrary

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 36 · prototype

```
UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::FTextureShareCoreVulkanLibrary()
```

[Разбор связанной реализации](symbols-0914.md#sym-913206)

<a id="sym-913199"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::~FTextureShareCoreVulkanLibrary

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 37 · prototype

```
UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::~FTextureShareCoreVulkanLibrary()
```

[Разбор связанной реализации](symbols-0914.md#sym-913207)

<a id="sym-913200"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::IsValid

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 40 · function

```
bool UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::IsValid() const
```

AST · строки 40–43

```
42 Возвращает VulkanLibraryPtr != nullptr && vkGetInstanceProcAddr != nullptr
```

<a id="sym-913201"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetInstanceProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 45 · prototype

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetInstanceProcAddr(const FTextureShareDeviceVulkanContext & InDeviceContext,LPCSTR InProcName) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913208)

<a id="sym-913202"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 46 · prototype

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetProcAddr(LPCSTR InProcName) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913209)

<a id="sym-913203"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetDeviceInstanceProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 47 · prototype

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetDeviceInstanceProcAddr(const FTextureShareDeviceVulkanContext & InDeviceContext,LPCSTR InProcName) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913210)

<a id="sym-913204"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Load

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 51 · prototype

```
bool UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Load()
```

[Разбор связанной реализации](symbols-0914.md#sym-913211)

Комментарий исходника

```
Load the library
```

<a id="sym-913205"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Unload

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 53 · prototype

```
void UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Unload()
```

[Разбор связанной реализации](symbols-0914.md#sym-913212)

Комментарий исходника

```
Unload the library
```

<a id="sym-913206"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::FTextureShareCoreVulkanLibrary

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 61 · function

```
UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::FTextureShareCoreVulkanLibrary()
```

AST · строки 61–67

```
63 Если (!Load())
65   Вызывает Unload()
```

<a id="sym-913207"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::~FTextureShareCoreVulkanLibrary

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 69 · function

```
UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::~FTextureShareCoreVulkanLibrary()
```

Передаёт управление Unload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Unload()
```

<a id="sym-913208"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetInstanceProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 74 · function

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetInstanceProcAddr(const FTextureShareDeviceVulkanContext & InDeviceContext,LPCSTR InProcName) const
```

AST · строки 74–82

```
76 Если (IsValid() && InProcName && *InProcName)
78   Возвращает vkGetInstanceProcAddr(InDeviceContext.GetInstance(), InProcName)
81 Возвращает nullptr
```

<a id="sym-913209"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 84 · function

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetProcAddr(LPCSTR InProcName) const
```

AST · строки 84–92

```
86 Если (IsValid() && InProcName && *InProcName)
88   Возвращает vkGetInstanceProcAddr(nullptr, InProcName)
91 Возвращает nullptr
```

<a id="sym-913210"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetDeviceInstanceProcAddr

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 94 · function

```
void * UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::GetDeviceInstanceProcAddr(const FTextureShareDeviceVulkanContext & InDeviceContext,LPCSTR InProcName) const
```

AST · строки 94–103

```
96 Объявляет — const PFN_vkGetDeviceProcAddr GetDeviceProcAddr = (PFN_vkGetDeviceProcAddr)GetInstanceProcAddr(InDeviceContext, "vkGetDeviceProcAddr");
97 Если (GetDeviceProcAddr)
99   Возвращает GetDeviceProcAddr(InDeviceContext.GetDevice(), InProcName)
102 Возвращает nullptr
```

<a id="sym-913211"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Load

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 105 · function

```
bool UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Load()
```

AST · строки 105–119

```
107 Записывает в VulkanLibraryPtr значение ::LoadLibraryA(VK_LIBRARY_NAME)
108 Если (VulkanLibraryPtr)
110   Записывает в vkGetInstanceProcAddr значение (PFN_vkGetInstanceProcAddr)(::GetProcAddress((Windows::HMODULE)VulkanLibraryPtr, "vkGetInstanceProcAddr"))
112   Если (!vkGetInstanceProcAddr)
113     Возвращает false
115   Возвращает true
118 Возвращает false
```

<a id="sym-913212"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Unload

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 121 · function

```
void UE::TextureShareCore::VulkanResourcesCacheItem::FTextureShareCoreVulkanLibrary::Unload()
```

AST · строки 121–128

```
123 Если (VulkanLibraryPtr)
125   Вызывает Windows::FreeLibrary((Windows::HMODULE)VulkanLibraryPtr)
126   Записывает в VulkanLibraryPtr значение nullptr
```

<a id="sym-913213"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::GetVulkanLibrary

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 130 · function

```
FTextureShareCoreVulkanLibrary & UE::TextureShareCore::VulkanResourcesCacheItem::GetVulkanLibrary()
```

Границы Ctags · строки 130–134

```
132 Объявляет — static FTextureShareCoreVulkanLibrary VulkanLibrary;
133 Возвращает VulkanLibrary
```

<a id="sym-913214"></a>

## UE::TextureShareCore::VulkanResourcesCacheItem::VulkanCreateSharedHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 136 · function

```
bool UE::TextureShareCore::VulkanResourcesCacheItem::VulkanCreateSharedHandle(const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const bool bUseNTHandle,HANDLE & OutSharedHandle)
```

AST · строки 136–162

```
138 Если (GetVulkanLibrary().IsValid())
140   Если (InVulkanResource.IsValid() && InDeviceVulkanContext.IsValid())
143     Объявляет — VkMemoryGetWin32HandleInfoKHR MemoryGetHandleInfoKHR = {};
145     Записывает в MemoryGetHandleInfoKHR.sType значение VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
146     Записывает в MemoryGetHandleInfoKHR.pNext значение NULL
147     Записывает в MemoryGetHandleInfoKHR.memory значение InVulkanResource.GetAllocationHandle()
148     Записывает в MemoryGetHandleInfoKHR.handleType значение bUseNTHandle ? VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT : VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT
150     Если (GetVulkanDeviceProc(GetMemoryWin32HandleKHR))
152       Объявляет — const VkResult Result = GetMemoryWin32HandleKHR(InDeviceVulkanContext.GetDevice(), &MemoryGetHandleInfoKHR, &OutSharedHandle);
153       Если (Result == VK_SUCCESS)
155         Возвращает OutSharedHandle != 0 && OutSharedHandle != INVALID_HANDLE_VALUE
161 Возвращает false
```

<a id="sym-913215"></a>

## FTextureShareCoreVulkanResourcesCacheItem::~FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 170 · function

```
FTextureShareCoreVulkanResourcesCacheItem::~FTextureShareCoreVulkanResourcesCacheItem()
```

AST · строки 170–176

```
172 Если (bNeedReleaseVulkanResource && VulkanResource.IsValid())
```

<a id="sym-913216"></a>

## FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 179 · function

```
FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem(const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

AST · строки 179–220

```
180 Инициализирует — : DeviceVulkanContext(InDeviceVulkanContext)
183 Ветка препроцессора — #if TEXTURESHARECORE_VULKAN
184   Если (InDeviceVulkanContext.IsValid() && InVulkanResource.IsValid())
188     Объявляет — HANDLE SharedNTHandle;
189     Если (VulkanCreateSharedHandle(InDeviceVulkanContext, InVulkanResource, true, SharedNTHandle))
191       Записывает в Handle.ResourceDesc значение InResourceDesc
192       Записывает в Handle.NTHandle значение SharedNTHandle
193       Записывает в Handle.SharedHandleGuid значение FGuid()
194       Записывает в Handle.SharedHandle значение nullptr
197       Записывает в VulkanResource значение InVulkanResource
199       Завершает вызов без значения
204     Объявляет — HANDLE SharedHandle;
205     Если (VulkanCreateSharedHandle(InDeviceVulkanContext, InVulkanResource, false, SharedHandle))
207       Записывает в Handle.ResourceDesc значение InResourceDesc
208       Записывает в Handle.NTHandle значение nullptr
209       Записывает в Handle.SharedHandleGuid значение FGuid()
210       Записывает в Handle.SharedHandle значение SharedHandle
213       Записывает в VulkanResource значение InVulkanResource
215       Завершает вызов без значения
```

<a id="sym-913217"></a>

## FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.cpp, строка 223 · function

```
FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem(const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareCoreResourceHandle & InResourceHandle)
```

AST · строки 223–229

```
224 Инициализирует — : DeviceVulkanContext(InDeviceVulkanContext)
226 Ветка препроцессора — #if TEXTURESHARECORE_VULKAN
```

<a id="sym-913218"></a>

## FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.h, строка 15 · prototype

```
FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem(const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const FTextureShareCoreResourceDesc & InResourceDesc,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913216)

Комментарий исходника

```
Create shared resource
```

<a id="sym-913219"></a>

## FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.h, строка 18 · prototype

```
FTextureShareCoreVulkanResourcesCacheItem::FTextureShareCoreVulkanResourcesCacheItem(const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareCoreResourceHandle & InResourceHandle)
```

[Разбор связанной реализации](symbols-0914.md#sym-913217)

Комментарий исходника

```
Open shared resource
```

<a id="sym-913220"></a>

## FTextureShareCoreVulkanResourcesCacheItem::~FTextureShareCoreVulkanResourcesCacheItem

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.h, строка 20 · prototype

```
FTextureShareCoreVulkanResourcesCacheItem::~FTextureShareCoreVulkanResourcesCacheItem()
```

[Разбор связанной реализации](symbols-0914.md#sym-913215)

<a id="sym-913221"></a>

## FTextureShareCoreVulkanResourcesCacheItem::GetNativeResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/ResourcesCache/Vulkan/TextureShareCoreVulkanResourcesCacheItem.h, строка 22 · function

```
void * FTextureShareCoreVulkanResourcesCacheItem::GetNativeResource() const
```

Возвращает результат VulkanResource.GetNativeResourcePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает VulkanResource.GetNativeResourcePtr()
```

<a id="sym-913222"></a>

## ITextureShareCoreSerializeStream::~ITextureShareCoreSerializeStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 15 · prototype

```
ITextureShareCoreSerializeStream::~ITextureShareCoreSerializeStream()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913223"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 18 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ITextureShareSerialize & InOutData)
```

Возвращает результат InOutData.Serialize с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–21

```
20 Возвращает InOutData.Serialize(*this)
```

<a id="sym-913224"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 25 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(int8 & In)
```

Границы Ctags · строки 25–25

```
25 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913225"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 26 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(int16 & In)
```

Границы Ctags · строки 26–26

```
26 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913226"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 27 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(int32 & In)
```

Границы Ctags · строки 27–27

```
27 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913227"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 28 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(int64 & In)
```

Границы Ctags · строки 28–28

```
28 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913228"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 30 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(uint8 & In)
```

Границы Ctags · строки 30–30

```
30 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913229"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 31 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(uint16 & In)
```

Границы Ctags · строки 31–31

```
31 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913230"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 32 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(uint32 & In)
```

Границы Ctags · строки 32–32

```
32 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913231"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 33 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(uint64 & In)
```

Границы Ctags · строки 33–33

```
33 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913232"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 35 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(float & In)
```

Границы Ctags · строки 35–35

```
35 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913233"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 36 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(double & In)
```

Границы Ctags · строки 36–36

```
36 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913234"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 37 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(bool & In)
```

Границы Ctags · строки 37–37

```
37 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913235"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 41 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareFrameSyncTemplate & In)
```

Границы Ctags · строки 41–41

```
41 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913236"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 42 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareSyncPass & In)
```

Границы Ctags · строки 42–42

```
42 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913237"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 43 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareSyncState & In)
```

Границы Ctags · строки 43–43

```
43 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913238"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 45 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareSyncStep & In)
```

Границы Ctags · строки 45–45

```
45 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913239"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 46 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareResourceType & In)
```

Границы Ctags · строки 46–46

```
46 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913240"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 48 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareTextureOp & In)
```

Границы Ctags · строки 48–48

```
48 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913241"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 49 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareEyeType & In)
```

Границы Ctags · строки 49–49

```
49 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913242"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 50 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareProcessType & In)
```

Границы Ctags · строки 50–50

```
50 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913243"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 51 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareDeviceType & In)
```

Границы Ctags · строки 51–51

```
51 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913244"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 53 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareCoreSceneViewManualProjectionType & In)
```

Границы Ctags · строки 53–53

```
53 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913245"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 54 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareViewRotationDataType & In)
```

Границы Ctags · строки 54–54

```
54 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913246"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 55 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(ETextureShareViewLocationDataType & In)
```

Границы Ctags · строки 55–55

```
55 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913247"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 59 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(EPixelFormat & In)
```

Границы Ctags · строки 59–59

```
59 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913248"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 60 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(DXGI_FORMAT & In)
```

Границы Ctags · строки 60–60

```
60 Возвращает this->SerializeData(&In, sizeof(In))
```

<a id="sym-913249"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 64 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FString & InOutData)
```

Границы Ctags · строки 64–89

```
66 Объявляет — int32 StrLen = InOutData.Len();
67 Операция — *this << StrLen
70 Если (StrLen > 0)
72   Если (IsWriteStream())
74     Объявляет — FTCHARToWChar WCharString(*InOutData, StrLen);
75     Вызывает SerializeData(WCharString.Get(), sizeof(wchar_t) * StrLen)
77   Иначе
79     Объявляет — TArray<wchar_t> WCharBuffer;
80     Вызывает WCharBuffer.AddZeroed(StrLen + 1)
81     Вызывает SerializeData(WCharBuffer.GetData(), sizeof(wchar_t) * StrLen)
83     Объявляет — FWCharToTCHAR TCHARString(WCharBuffer.GetData());
84     Записывает в InOutData значение TCHARString.Get()
88 Возвращает *this
```

<a id="sym-913250"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 91 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FVector & InOutData)
```

Границы Ctags · строки 91–94

```
93 Возвращает (*this) << InOutData.X << InOutData.Y << InOutData.Z
```

<a id="sym-913251"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 96 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FVector2D & InOutData)
```

Границы Ctags · строки 96–99

```
98 Возвращает (*this) << InOutData.X << InOutData.Y
```

<a id="sym-913252"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 101 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FRotator & InOutData)
```

Границы Ctags · строки 101–104

```
103 Возвращает (*this) << InOutData.Pitch << InOutData.Yaw << InOutData.Roll
```

<a id="sym-913253"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 106 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FQuat & InOutData)
```

Границы Ctags · строки 106–109

```
108 Возвращает (*this) << InOutData.X << InOutData.Y << InOutData.Z << InOutData.W
```

<a id="sym-913254"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 111 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FMatrix & InOutData)
```

Границы Ctags · строки 111–118

```
113 Возвращает (*this) << InOutData.M[0][0] << InOutData.M[0][1] << InOutData.M[0][2] << InOutData.M[0][3] << InOutData.M[1][0] << InOutData.M[1][1] << InOutData.M[1][2] << InOutData.M[1][3] << InOutData.M[2][0] << InOutData.M[2][1] << InOutData.M[2][2] << InOutData.M[2][3] << InOutData.M[3][0] << InOutData.M[3][1] << InOutData.M[3][2] << InOutData.M[3][3]
```

<a id="sym-913255"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 120 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FIntRect & InOutData)
```

Границы Ctags · строки 120–123

```
122 Возвращает (*this) << InOutData.Min << InOutData.Max
```

<a id="sym-913256"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 125 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FIntPoint & InOutData)
```

Границы Ctags · строки 125–128

```
127 Возвращает (*this) << InOutData.X << InOutData.Y
```

<a id="sym-913257"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 130 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(FGuid & InOutData)
```

Границы Ctags · строки 130–133

```
132 Возвращает (*this) << InOutData.A << InOutData.B << InOutData.C << InOutData.D
```

<a id="sym-913258"></a>

## ITextureShareCoreSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/Serialize/ITextureShareCoreSerializeStream.h, строка 135 · function

```
ITextureShareSerializeStream & ITextureShareCoreSerializeStream::operator <<(Windows::HANDLE & InOutData)
```

Границы Ctags · строки 135–138

```
137 Возвращает SerializeData(&InOutData, sizeof(Windows::HANDLE))
```

<a id="sym-913259"></a>

## UE::TextureShareCore::GetValidTextureShareProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 24 · function

```
FString UE::TextureShareCore::GetValidTextureShareProcessName(const FString & InProcessName)
```

AST · строки 24–36

```
26 Если (InProcessName.IsEmpty())
28   Ветка препроцессора — #if TEXTURESHARECORE_SDK
29     Возвращает UE::TextureShareCoreStrings::DefaultProcessName::SDK
30     Ветка препроцессора — #else
31       Возвращает UE::TextureShareCoreStrings::DefaultProcessName::UE
33 Операция — ;
35 Возвращает InProcessName
```

<a id="sym-913260"></a>

## FTextureShareCore::FTextureShareCore

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 43 · function

```
FTextureShareCore::FTextureShareCore()
```

AST · строки 43–47

```
45 Записывает в SecurityAttributes значение MakeShared<FTextureShareCoreSecurityAttributes>()
46 Вызывает FTextureShareCoreTime::InitTiming()
```

<a id="sym-913261"></a>

## FTextureShareCore::~FTextureShareCore

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 49 · function

```
FTextureShareCore::~FTextureShareCore()
```

AST · строки 49–54

```
51 Вызывает EndSession()
53 Вызывает SecurityAttributes.Reset()
```

<a id="sym-913262"></a>

## FTextureShareCore::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 57 · function

```
bool FTextureShareCore::BeginSession()
```

AST · строки 57–91

```
59 Вызывает check(IsInGameThread())
60 Вызывает check(SecurityAttributes.IsValid())
62 Если (!bIsSessionActive && InitializeInterprocessMemory())
64   Ветка препроцессора — #if TEXTURESHARECORE_SDK
66     Записывает в ProcessDesc.ProcessType значение ETextureShareProcessType::SDK
67     Ветка препроцессора — #else
69       Записывает в ProcessDesc.ProcessType значение ETextureShareProcessType::UE
73   Записывает в ProcessDesc.ProcessId значение GetValidTextureShareProcessName(ProcessDesc.ProcessId)
76   Записывает в ProcessDesc.ProcessGuid значение FGuid::NewGuid()
79   Записывает в D3D11ResourcesCache значение MakeShared<FTextureShareCoreD3D11ResourcesCache, ESPMode::ThreadSafe>(SecurityAttributes)
80   Записывает в D3D12ResourcesCache значение MakeShared<FTextureShareCoreD3D12ResourcesCache, ESPMode::ThreadSafe>(SecurityAttributes)
81   Записывает в VulkanResourcesCache значение MakeShared<FTextureShareCoreVulkanResourcesCache, ESPMode::ThreadSafe>(SecurityAttributes)
83   Записывает в bIsSessionActive значение true
85   Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Begin session '%s'"), *ProcessDesc.ProcessId)
87   Возвращает true
90 Возвращает false
```

<a id="sym-913263"></a>

## FTextureShareCore::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 93 · function

```
void FTextureShareCore::EndSession()
```

AST · строки 93–117

```
95 Вызывает check(IsInGameThread())
97 Если (bIsSessionActive)
100   Перебор — for (TPair<FString, TSharedPtr<FTextureShareCoreObject, ESPMode::ThreadSafe>>& It : Objects)
102     Вызывает It.Value.Reset()
104   Вызывает Objects.Empty()
106   Вызывает D3D11ResourcesCache.Reset()
107   Вызывает D3D12ResourcesCache.Reset()
108   Вызывает VulkanResourcesCache.Reset()
110   Вызывает ReleaseInterprocessMemory()
113   Записывает в bIsSessionActive значение false
115   Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("End session '%s'"), *ProcessDesc.ProcessId)
```

<a id="sym-913264"></a>

## FTextureShareCore::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 120 · function

```
bool FTextureShareCore::IsActive() const
```

AST · строки 120–123

```
122 Возвращает InterprocessMemoryRegion.IsValid() && InterprocessMemoryMutex.IsValid()
```

<a id="sym-913265"></a>

## FTextureShareCore::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 125 · function

```
bool FTextureShareCore::IsSessionActive() const
```

AST · строки 125–129

```
127 Возвращает IsActive() && bIsSessionActive
```

<a id="sym-913266"></a>

## FTextureShareCore::CreateInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 132 · function

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCore::CreateInterprocessEvent(const FGuid & InEventGuid)
```

AST · строки 132–137

```
134 Вызывает check(SecurityAttributes.IsValid())
136 Возвращает FTextureShareCoreInterprocessEventWin::CreateInterprocessEvent(InEventGuid, SecurityAttributes->GetSecurityAttributes(ETextureShareSecurityAttributesType::Event))
```

<a id="sym-913267"></a>

## FTextureShareCore::OpenInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 139 · function

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCore::OpenInterprocessEvent(const FGuid & InEventGuid)
```

AST · строки 139–144

```
141 Вызывает check(SecurityAttributes.IsValid())
143 Возвращает FTextureShareCoreInterprocessEventWin::OpenInterprocessEvent(InEventGuid, SecurityAttributes->GetSecurityAttributes(ETextureShareSecurityAttributesType::Event))
```

<a id="sym-913268"></a>

## FTextureShareCore::GetInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 147 · function

```
FTextureShareCoreInterprocessMemory * FTextureShareCore::GetInterprocessMemory() const
```

AST · строки 147–150

```
149 Возвращает IsSessionActive() ? InterprocessMemoryRegion->GetInterprocessMemory() : nullptr
```

<a id="sym-913269"></a>

## FTextureShareCore::LockInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 152 · function

```
bool FTextureShareCore::LockInterprocessMemory(const uint32 MaxMillisecondsToWait) const
```

AST · строки 152–177

```
155 Если (InterprocessMemoryMutex.IsValid())
157   Если (InterprocessMemoryMutex->LockMutex(MaxMillisecondsToWait))
159     Возвращает true
163   Вызывает UE_LOGF(LogTextureShareCore, Error, "MemoryMutex deadlock. released")
164   Вызывает InterprocessMemoryMutex->UnlockMutex()
166   Если (InterprocessMemoryMutex->LockMutex(MaxMillisecondsToWait))
168     Возвращает true
171   Вызывает UE_LOGF(LogTextureShareCore, Error, "MemoryMutex deadlock#2 in-row. Disable mem access")
173   Возвращает false
176 Возвращает false
```

<a id="sym-913270"></a>

## FTextureShareCore::UnlockInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 179 · function

```
void FTextureShareCore::UnlockInterprocessMemory() const
```

AST · строки 179–185

```
181 Если (InterprocessMemoryMutex.IsValid())
183   Вызывает InterprocessMemoryMutex->UnlockMutex()
```

<a id="sym-913271"></a>

## FTextureShareCore::InitializeInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 188 · function

```
bool FTextureShareCore::InitializeInterprocessMemory()
```

AST · строки 188–237

```
191 Если (!InterprocessMemoryMutex.IsValid())
193   Записывает в InterprocessMemoryMutex значение MakeShared<FTextureShareCoreInterprocessMutex, ESPMode::ThreadSafe>()
194   Если (!InterprocessMemoryMutex.IsValid() || !InterprocessMemoryMutex->InitializeInterprocessMutex(InterprocessMemoryMutexName))
196     Вызывает UE_LOGF(LogTextureShareCore, Error, "Can't initialize process shared memory mutex")
198     Вызывает InterprocessMemoryMutex.Reset()
200     Возвращает false
205 Если (!InterprocessMemoryRegion.IsValid())
207   Записывает в InterprocessMemoryRegion значение MakeShared<FTextureShareCoreInterprocessMemoryRegion, ESPMode::ThreadSafe>(InterprocessMemoryName)
208   Вызывает check(InterprocessMemoryRegion.IsValid())
214   Если (LockInterprocessMemory(500))
216     Объявляет — const bool bResult = InterprocessMemoryRegion->Initialize();
218     Вызывает UnlockInterprocessMemory()
220     Если (!bResult)
222       Вызывает UE_LOGF(LogTextureShareCore, Error, "Can't initialize shared memory region")
224       Вызывает InterprocessMemoryRegion.Reset()
225       Вызывает InterprocessMemoryMutex.Reset()
227       Возвращает false
231   Возвращает true
234 Вызывает UE_LOGF(LogTextureShareCore, Error, "Can't lock process shared memory mutex")
236 Возвращает false
```

<a id="sym-913272"></a>

## FTextureShareCore::ReleaseInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 239 · function

```
void FTextureShareCore::ReleaseInterprocessMemory()
```

AST · строки 239–243

```
241 Вызывает InterprocessMemoryMutex.Reset()
242 Вызывает InterprocessMemoryRegion.Reset()
```

<a id="sym-913273"></a>

## FTextureShareCore::GetOrCreateCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 248 · function

```
TSharedPtr<ITextureShareCoreObject,ESPMode::ThreadSafe> FTextureShareCore::GetOrCreateCoreObject(const FString & InShareName,const ETextureShareProcessType InProcessType)
```

AST · строки 248–284

```
250 Если (bIsSessionActive)
252   Если (InShareName.IsEmpty())
254     Вызывает UE_LOGF(LogTextureShareCore, Error, "GetGetOrCreate: the name is empty")
256     Возвращает nullptr
258   Объявляет — const FString ShareNameLwr = InShareName.ToLower();
261   Объявляет — const TSharedPtr<FTextureShareCoreObject, ESPMode::ThreadSafe>* ShareItem = Objects.Find(ShareNameLwr);
262   Если (ShareItem && ShareItem->IsValid())
264     Возвращает *ShareItem
268   Объявляет — TSharedPtr<FTextureShareCoreObject, ESPMode::ThreadSafe> NewTextureShareCoreObject = MakeShared<FTextureShareCoreObject, ESPMode::ThreadSafe>(*this, ShareNameLwr, InProcessType);
271   Если (NewTextureShareCoreObject.IsValid() && NewTextureShareCoreObject->IsActive())
273     Вызывает Objects.Add(ShareNameLwr, NewTextureShareCoreObject)
274     Вызывает UE_LOGF(LogTextureShareCore, Verbose, "Created object: '%ls'", *InShareName)
276     Возвращает NewTextureShareCoreObject
279   Вызывает NewTextureShareCoreObject.Reset()
280   Вызывает UE_LOGF(LogTextureShareCore, Error, "Create Object: the object with name '%ls' not created", *InShareName)
283 Возвращает nullptr
```

<a id="sym-913274"></a>

## FTextureShareCore::IsCoreObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 286 · function

```
bool FTextureShareCore::IsCoreObjectExist(const FString & ShareName) const
```

AST · строки 286–289

```
288 Возвращает !ShareName.IsEmpty() && Objects.Contains(ShareName.ToLower())
```

<a id="sym-913275"></a>

## FTextureShareCore::RemoveCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 291 · function

```
bool FTextureShareCore::RemoveCoreObject(const FString & InShareName)
```

AST · строки 291–301

```
293 Если (!InShareName.IsEmpty() && Objects.Remove(InShareName.ToLower()) > 0)
295   Вызывает UE_LOGF(LogTextureShareCore, Verbose, "Removed object '%ls'", *InShareName)
297   Возвращает true
300 Возвращает false
```

<a id="sym-913276"></a>

## FTextureShareCore::GetD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 304 · function

```
TSharedPtr<ITextureShareCoreD3D11ResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetD3D11ResourcesCache()
```

AST · строки 304–307

```
306 Возвращает D3D11ResourcesCache
```

<a id="sym-913277"></a>

## FTextureShareCore::GetD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 309 · function

```
TSharedPtr<ITextureShareCoreD3D12ResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetD3D12ResourcesCache()
```

AST · строки 309–312

```
311 Возвращает D3D12ResourcesCache
```

<a id="sym-913278"></a>

## FTextureShareCore::GetVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 314 · function

```
TSharedPtr<ITextureShareCoreVulkanResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetVulkanResourcesCache()
```

AST · строки 314–317

```
316 Возвращает VulkanResourcesCache
```

<a id="sym-913279"></a>

## FTextureShareCore::RemoveCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 320 · function

```
bool FTextureShareCore::RemoveCachedResources(const FTextureShareCoreObjectDesc & InObjectDesc)
```

AST · строки 320–349

```
322 Объявляет — bool bResult = false;
324 Если (D3D11ResourcesCache.IsValid())
326   Если (D3D11ResourcesCache->RemoveObjectCachedResources(InObjectDesc))
328     Записывает в bResult значение true
332 Если (D3D12ResourcesCache.IsValid())
334   Если (D3D12ResourcesCache->RemoveObjectCachedResources(InObjectDesc))
336     Записывает в bResult значение true
340 Если (VulkanResourcesCache.IsValid())
342   Если (VulkanResourcesCache->RemoveObjectCachedResources(InObjectDesc))
344     Записывает в bResult значение true
348 Возвращает bResult
```

<a id="sym-913280"></a>

## FTextureShareCore::RemoveUnusedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 351 · function

```
void FTextureShareCore::RemoveUnusedResources(const uint32 InMilisecondsTimeOut)
```

AST · строки 351–367

```
353 Если (D3D11ResourcesCache.IsValid())
355   Вызывает D3D11ResourcesCache->RemoveUnusedResources(InMilisecondsTimeOut)
358 Если (D3D12ResourcesCache.IsValid())
360   Вызывает D3D12ResourcesCache->RemoveUnusedResources(InMilisecondsTimeOut)
363 Если (VulkanResourcesCache.IsValid())
365   Вызывает VulkanResourcesCache->RemoveUnusedResources(InMilisecondsTimeOut)
```

<a id="sym-913281"></a>

## FTextureShareCore::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 370 · function

```
bool FTextureShareCore::GetInterprocessObjects(const FString & InShareName,TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

AST · строки 370–392

```
372 Объявляет — bool bResult = false;
374 Если (LockInterprocessMemory(100))
376   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = GetInterprocessMemory())
378     Если (InShareName.IsEmpty())
380       Записывает в bResult значение InterprocessMemory->FindInterprocessObjects(OutInterprocessObjects) > 0
382     Иначе
384       Записывает в bResult значение InterprocessMemory->FindInterprocessObjects(OutInterprocessObjects, InShareName) > 0
388   Вызывает UnlockInterprocessMemory()
391 Возвращает bResult
```

<a id="sym-913282"></a>

## FTextureShareCore::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 394 · function

```
const FTextureShareCoreObjectProcessDesc & FTextureShareCore::GetProcessDesc() const
```

Границы Ctags · строки 394–397

```
396 Возвращает ProcessDesc
```

<a id="sym-913283"></a>

## FTextureShareCore::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 399 · function

```
void FTextureShareCore::SetProcessName(const FString & InProcessName)
```

AST · строки 399–406

```
401 Вызывает check(IsInGameThread())
403 Записывает в ProcessDesc.ProcessId значение GetValidTextureShareProcessName(InProcessName)
405 Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Set global process name '%s'"), *InProcessName)
```

<a id="sym-913284"></a>

## FTextureShareCore::SetProcessDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.cpp, строка 408 · function

```
bool FTextureShareCore::SetProcessDeviceType(const ETextureShareDeviceType InDeviceType)
```

AST · строки 408–417

```
410 Вызывает check(IsInGameThread())
412 Записывает в ProcessDesc.DeviceType значение InDeviceType
414 Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Set global device type to '%s'"), GetTEXT(InDeviceType))
416 Возвращает true
```

<a id="sym-913285"></a>

## FTextureShareCore::FTextureShareCore

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 24 · prototype

```
FTextureShareCore::FTextureShareCore()
```

[Разбор связанной реализации](symbols-0914.md#sym-913260)

<a id="sym-913286"></a>

## FTextureShareCore::~FTextureShareCore

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 25 · prototype

```
FTextureShareCore::~FTextureShareCore()
```

[Разбор связанной реализации](symbols-0914.md#sym-913261)

<a id="sym-913287"></a>

## FTextureShareCore::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 28 · prototype

```
bool FTextureShareCore::BeginSession()
```

[Разбор связанной реализации](symbols-0914.md#sym-913262)

<a id="sym-913288"></a>

## FTextureShareCore::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 29 · prototype

```
void FTextureShareCore::EndSession()
```

[Разбор связанной реализации](symbols-0914.md#sym-913263)

<a id="sym-913289"></a>

## FTextureShareCore::GetOrCreateCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 33 · prototype

```
TSharedPtr<class ITextureShareCoreObject,ESPMode::ThreadSafe> FTextureShareCore::GetOrCreateCoreObject(const FString & ShareName,const ETextureShareProcessType InProcessType=ETextureShareProcessType::Undefined)
```

[Разбор связанной реализации](symbols-0914.md#sym-913273)

Комментарий исходника

```
~ITextureShareCoreAPI
```

<a id="sym-913290"></a>

## FTextureShareCore::IsCoreObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 34 · prototype

```
bool FTextureShareCore::IsCoreObjectExist(const FString & ShareName) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913274)

<a id="sym-913291"></a>

## FTextureShareCore::RemoveCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 35 · prototype

```
bool FTextureShareCore::RemoveCoreObject(const FString & ShareName)
```

[Разбор связанной реализации](symbols-0914.md#sym-913275)

<a id="sym-913292"></a>

## FTextureShareCore::GetD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 37 · prototype

```
TSharedPtr<class ITextureShareCoreD3D11ResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetD3D11ResourcesCache()
```

[Разбор связанной реализации](symbols-0914.md#sym-913276)

<a id="sym-913293"></a>

## FTextureShareCore::GetD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 38 · prototype

```
TSharedPtr<class ITextureShareCoreD3D12ResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetD3D12ResourcesCache()
```

[Разбор связанной реализации](symbols-0914.md#sym-913277)

<a id="sym-913294"></a>

## FTextureShareCore::GetVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 39 · prototype

```
TSharedPtr<class ITextureShareCoreVulkanResourcesCache,ESPMode::ThreadSafe> FTextureShareCore::GetVulkanResourcesCache()
```

[Разбор связанной реализации](symbols-0914.md#sym-913278)

<a id="sym-913295"></a>

## FTextureShareCore::RemoveUnusedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 41 · prototype

```
void FTextureShareCore::RemoveUnusedResources(const uint32 InMilisecondsTimeOut)
```

[Разбор связанной реализации](symbols-0914.md#sym-913280)

<a id="sym-913296"></a>

## FTextureShareCore::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 43 · prototype

```
bool FTextureShareCore::GetInterprocessObjects(const FString & InShareName,TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913281)

<a id="sym-913297"></a>

## FTextureShareCore::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 45 · prototype

```
const FTextureShareCoreObjectProcessDesc & FTextureShareCore::GetProcessDesc() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913282)

<a id="sym-913298"></a>

## FTextureShareCore::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 47 · prototype

```
void FTextureShareCore::SetProcessName(const FString & InProcessId)
```

[Разбор связанной реализации](symbols-0914.md#sym-913283)

<a id="sym-913299"></a>

## FTextureShareCore::SetProcessDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 48 · prototype

```
bool FTextureShareCore::SetProcessDeviceType(const ETextureShareDeviceType InDeviceType)
```

[Разбор связанной реализации](symbols-0914.md#sym-913284)

<a id="sym-913300"></a>

## FTextureShareCore::GetCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 50 · function

```
ITextureShareCoreCallbacks & FTextureShareCore::GetCallbacks()
```

Границы Ctags · строки 50–53

```
52 Возвращает Callbacks
```

<a id="sym-913301"></a>

## FTextureShareCore::RemoveCachedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 56 · prototype

```
bool FTextureShareCore::RemoveCachedResources(const FTextureShareCoreObjectDesc & ObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913279)

<a id="sym-913302"></a>

## FTextureShareCore::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 59 · prototype

```
bool FTextureShareCore::IsActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913264)

<a id="sym-913303"></a>

## FTextureShareCore::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 60 · prototype

```
bool FTextureShareCore::IsSessionActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913265)

<a id="sym-913304"></a>

## FTextureShareCore::GetInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 63 · prototype

```
struct:FTextureShareCoreInterprocessMemory * FTextureShareCore::GetInterprocessMemory() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913268)

<a id="sym-913305"></a>

## FTextureShareCore::LockInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 65 · prototype

```
bool FTextureShareCore::LockInterprocessMemory(const uint32 MaxMillisecondsToWait) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913269)

<a id="sym-913306"></a>

## FTextureShareCore::UnlockInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 66 · prototype

```
void FTextureShareCore::UnlockInterprocessMemory() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913270)

<a id="sym-913307"></a>

## FTextureShareCore::CreateInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 68 · prototype

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCore::CreateInterprocessEvent(const FGuid & InEventGuid)
```

[Разбор связанной реализации](symbols-0914.md#sym-913266)

<a id="sym-913308"></a>

## FTextureShareCore::OpenInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 69 · prototype

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCore::OpenInterprocessEvent(const FGuid & InEventGuid)
```

[Разбор связанной реализации](symbols-0914.md#sym-913267)

<a id="sym-913309"></a>

## FTextureShareCore::InitializeInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 72 · prototype

```
bool FTextureShareCore::InitializeInterprocessMemory()
```

[Разбор связанной реализации](symbols-0914.md#sym-913271)

<a id="sym-913310"></a>

## FTextureShareCore::ReleaseInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCore.h, строка 73 · prototype

```
void FTextureShareCore::ReleaseInterprocessMemory()
```

[Разбор связанной реализации](symbols-0914.md#sym-913272)

<a id="sym-913311"></a>

## ITextureShareCoreCallbacks::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.cpp, строка 9 · function

```
ITextureShareCoreCallbacks & ITextureShareCoreCallbacks::Get()
```

Границы Ctags · строки 9–14

```
11 Объявляет — static ITextureShareCoreCallbacks& TSCallbacksAPI = ITextureShareCore::Get().GetTextureShareCoreAPI().GetCallbacks();
13 Возвращает TSCallbacksAPI
```

<a id="sym-913312"></a>

## FTextureShareCoreCallbacks::~FTextureShareCoreCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 14 · prototype

```
FTextureShareCoreCallbacks::~FTextureShareCoreCallbacks()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913313"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreBeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 17 · function

```
FTextureShareCoreBeginSessionEvent & FTextureShareCoreCallbacks::OnTextureShareCoreBeginSession()
```

Границы Ctags · строки 17–20

```
19 Возвращает TextureShareCoreBeginSessionEvent
```

<a id="sym-913314"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreEndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 22 · function

```
FTextureShareCoreEndSessionEvent & FTextureShareCoreCallbacks::OnTextureShareCoreEndSession()
```

Границы Ctags · строки 22–25

```
24 Возвращает TextureShareCoreEndSessionEvent
```

<a id="sym-913315"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 27 · function

```
FTextureShareCoreBeginFrameSyncEvent & FTextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync()
```

Границы Ctags · строки 27–30

```
29 Возвращает TextureShareCoreBeginFrameSyncEvent
```

<a id="sym-913316"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 32 · function

```
FTextureShareCoreEndFrameSyncEvent & FTextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync()
```

Границы Ctags · строки 32–35

```
34 Возвращает TextureShareCoreEndFrameSyncEvent
```

<a id="sym-913317"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 37 · function

```
FTextureShareCoreFrameSyncEvent & FTextureShareCoreCallbacks::OnTextureShareCoreFrameSync()
```

Границы Ctags · строки 37–40

```
39 Возвращает TextureShareCoreFrameSyncEvent
```

<a id="sym-913318"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 42 · function

```
FTextureShareCoreBeginFrameSyncEvent_RenderThread & FTextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync_RenderThread()
```

Границы Ctags · строки 42–45

```
44 Возвращает TextureShareCoreBeginFrameSyncEvent_RenderThread
```

<a id="sym-913319"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 47 · function

```
FTextureShareCoreEndFrameSyncEvent_RenderThread & FTextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync_RenderThread()
```

Границы Ctags · строки 47–50

```
49 Возвращает TextureShareCoreEndFrameSyncEvent_RenderThread
```

<a id="sym-913320"></a>

## FTextureShareCoreCallbacks::OnTextureShareCoreFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreCallbacks.h, строка 52 · function

```
FTextureShareCoreFrameSyncEvent_RenderThread & FTextureShareCoreCallbacks::OnTextureShareCoreFrameSync_RenderThread()
```

Границы Ctags · строки 52–55

```
54 Возвращает TextureShareCoreFrameSyncEvent_RenderThread
```

<a id="sym-913321"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 15 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareDeviceType In)
```

AST · строки 15–27

```
17 Выбор ветви — switch (In)
19   Ветка ETextureShareDeviceType::D3D11
19     Возвращает TEXT("D3D11")
20   Ветка ETextureShareDeviceType::D3D12
20     Возвращает TEXT("D3D12")
21   Ветка ETextureShareDeviceType::Vulkan
21     Возвращает TEXT("Vulkan")
22   Ветка default
23     Выходит из ближайшего цикла или switch — break;
26 Возвращает TEXT("Undefined")
```

<a id="sym-913322"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 29 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareFrameSyncTemplate In)
```

AST · строки 29–41

```
31 Выбор ветви — switch (In)
33   Ветка ETextureShareFrameSyncTemplate::Default
33     Возвращает TEXT("Default")
34   Ветка ETextureShareFrameSyncTemplate::SDK
34     Возвращает TEXT("SDK")
35   Ветка ETextureShareFrameSyncTemplate::DisplayCluster
35     Возвращает TEXT("DisplayCluster")
36   Ветка default
37     Выходит из ближайшего цикла или switch — break;
40 Возвращает TEXT("?")
```

<a id="sym-913323"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 43 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareThreadMutex In)
```

AST · строки 43–59

```
45 Выбор ветви — switch (In)
47   Ветка ETextureShareThreadMutex::GameThread
47     Возвращает TEXT("GameThread")
48   Ветка ETextureShareThreadMutex::RenderingThread
48     Возвращает TEXT("RenderingThread")
49   Ветка ETextureShareThreadMutex::InternalLock
49     Возвращает TEXT("InternalLock")
51   Ветка ETextureShareThreadMutex::InternalObjectDescMT
51     Возвращает TEXT("InternalObjectDescMT")
52   Ветка ETextureShareThreadMutex::InternalFrameConnectionsMT
52     Возвращает TEXT("InternalFrameConnectionsMT")
53   Ветка ETextureShareThreadMutex::InternalSyncSettingsMT
53     Возвращает TEXT("InternalSyncSettingsMT")
54   Ветка default
55     Выходит из ближайшего цикла или switch — break;
58 Возвращает TEXT("?")
```

<a id="sym-913324"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 61 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareTextureOp In)
```

AST · строки 61–72

```
63 Выбор ветви — switch (In)
65   Ветка ETextureShareTextureOp::Write
65     Возвращает TEXT("Write")
66   Ветка ETextureShareTextureOp::Read
66     Возвращает TEXT("Read")
67   Ветка default
68     Выходит из ближайшего цикла или switch — break;
71 Возвращает TEXT("?")
```

<a id="sym-913325"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 74 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareEyeType InEyeType)
```

AST · строки 74–86

```
76 Выбор ветви — switch (InEyeType)
78   Ветка ETextureShareEyeType::Default
78     Возвращает TEXT("Default")
79   Ветка ETextureShareEyeType::StereoLeft
79     Возвращает TEXT("StereoLeft")
80   Ветка ETextureShareEyeType::StereoRight
80     Возвращает TEXT("StereoRight")
81   Ветка default
82     Выходит из ближайшего цикла или switch — break;
85 Возвращает TEXT("?")
```

<a id="sym-913326"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 88 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareSyncStep In)
```

AST · строки 88–144

```
90 Выбор ветви — switch (In)
92   Ветка ETextureShareSyncStep::InterprocessConnection
92     Возвращает TEXT("IC")
98   Ветка ETextureShareSyncStep::FrameBegin
98     Возвращает TEXT("f")
100   Ветка ETextureShareSyncStep::FramePreSetupBegin
100     Возвращает TEXT("fpS")
101   Ветка ETextureShareSyncStep::FramePreSetupEnd
101     Возвращает TEXT("fpS+")
103   Ветка ETextureShareSyncStep::FrameSetupBegin
103     Возвращает TEXT("fS")
104   Ветка ETextureShareSyncStep::FrameSetupEnd
104     Возвращает TEXT("fS+")
106   Ветка ETextureShareSyncStep::FramePostSetupBegin
106     Возвращает TEXT("fPS")
107   Ветка ETextureShareSyncStep::FramePostSetupEnd
107     Возвращает TEXT("fPS+")
109   Ветка ETextureShareSyncStep::FrameFlush
109     Возвращает TEXT("flush")
110   Ветка ETextureShareSyncStep::FrameEnd
110     Возвращает TEXT("f+")
116   Ветка ETextureShareSyncStep::FrameProxyBegin
116     Возвращает TEXT("F")
118   Ветка ETextureShareSyncStep::FrameSceneFinalColorBegin
118     Возвращает TEXT("F_fc")
119   Ветка ETextureShareSyncStep::FrameSceneFinalColorEnd
119     Возвращает TEXT("F_fc+")
121   Ветка ETextureShareSyncStep::FrameProxyPreRenderBegin
121     Возвращает TEXT("FpR")
122   Ветка ETextureShareSyncStep::FrameProxyPreRenderEnd
122     Возвращает TEXT("FpR+")
124   Ветка ETextureShareSyncStep::FrameProxyRenderBegin
124     Возвращает TEXT("FR")
125   Ветка ETextureShareSyncStep::FrameProxyRenderEnd
125     Возвращает TEXT("FR+")
127   Ветка ETextureShareSyncStep::FrameProxyPostWarpBegin
127     Возвращает TEXT("FPW")
128   Ветка ETextureShareSyncStep::FrameProxyPostWarpEnd
128     Возвращает TEXT("FPW+")
130   Ветка ETextureShareSyncStep::FrameProxyPostRenderBegin
130     Возвращает TEXT("FPR")
131   Ветка ETextureShareSyncStep::FrameProxyPostRenderEnd
131     Возвращает TEXT("FPR+")
133   Ветка ETextureShareSyncStep::FrameProxyBackBufferReadyToPresentBegin
133     Возвращает TEXT("FBbPr")
134   Ветка ETextureShareSyncStep::FrameProxyBackBufferReadyToPresentEnd
134     Возвращает TEXT("FBbPr+")
136   Ветка ETextureShareSyncStep::FrameProxyFlush
136     Возвращает TEXT("FLUSH")
137   Ветка ETextureShareSyncStep::FrameProxyEnd
137     Возвращает TEXT("F+")
139   Ветка default
140     Выходит из ближайшего цикла или switch — break;
143 Возвращает TEXT("?")
```

<a id="sym-913327"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 146 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareSyncPass In)
```

AST · строки 146–158

```
148 Выбор ветви — switch (In)
150   Ветка ETextureShareSyncPass::Enter
150     Возвращает TEXT("Enter")
151   Ветка ETextureShareSyncPass::Exit
151     Возвращает TEXT("Exit")
152   Ветка ETextureShareSyncPass::Complete
152     Возвращает TEXT("Complete")
153   Ветка default
154     Выходит из ближайшего цикла или switch — break;
157 Возвращает TEXT("?")
```

<a id="sym-913328"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 160 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareSyncState In)
```

AST · строки 160–177

```
162 Выбор ветви — switch (In)
164   Ветка ETextureShareSyncState::Enter
164     Возвращает TEXT("1")
165   Ветка ETextureShareSyncState::EnterCompleted
165     Возвращает TEXT("1+")
167   Ветка ETextureShareSyncState::Exit
167     Возвращает TEXT("2")
168   Ветка ETextureShareSyncState::ExitCompleted
168     Возвращает TEXT("2+")
170   Ветка ETextureShareSyncState::Completed
170     Возвращает TEXT("##")
172   Ветка ETextureShareSyncState::Undefined
173     Выходит из ближайшего цикла или switch — break;
176 Возвращает TEXT("?")
```

<a id="sym-913329"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 179 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreObjectSyncState & InObjectSyncState)
```

AST · строки 179–182

```
181 Возвращает FString::Printf(TEXT("%s[%s] {%s < %s}"), GetTEXT(InObjectSyncState.Step), GetTEXT(InObjectSyncState.State), GetTEXT(InObjectSyncState.NextStep), GetTEXT(InObjectSyncState.PrevStep))
```

<a id="sym-913330"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 184 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreObjectDesc & InObject)
```

AST · строки 184–187

```
186 Возвращает FString::Printf(TEXT("%s(%s)"), *InObject.ProcessDesc.ProcessId, *ToString(InObject.Sync.SyncState))
```

<a id="sym-913331"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 189 · function

```
FString UE::TextureShareCore::ToString(const TArraySerializable<FTextureShareCoreObjectDesc> & InObjects)
```

AST · строки 189–203

```
191 Объявляет — FString Result;
192 Перебор — for (const FTextureShareCoreObjectDesc& ObjectDescIt : InObjects)
194   Если (!Result.IsEmpty())
196     Обновляет Result операцией += с TEXT(", ")
199   Обновляет Result операцией += с ToString(ObjectDescIt)
202 Возвращает Result
```

<a id="sym-913332"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 205 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreViewDesc & InViewDesc)
```

AST · строки 205–208

```
207 Возвращает FString::Printf(TEXT("%s[%s]"), *InViewDesc.Id, GetTEXT(InViewDesc.EyeType))
```

<a id="sym-913333"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 210 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreResourceDesc & InResourceDesc)
```

AST · строки 210–217

```
212 Возвращает FString::Printf(TEXT("%s.%s, Eye=%s, Op=%s, SyncStep=%s, SrcViewId='%s'"), *InResourceDesc.ViewDesc.Id, *InResourceDesc.ResourceName, GetTEXT(InResourceDesc.ViewDesc.EyeType), GetTEXT(InResourceDesc.OperationType), GetTEXT(InResourceDesc.SyncStep), *InResourceDesc.ViewDesc.SrcId )
```

<a id="sym-913334"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreHelpers.h, строка 219 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreResourceRequest & InResourceRequest)
```

AST · строки 219–222

```
221 Возвращает FString::Printf(TEXT("%s, GPU#=%d"), *ToString(InResourceRequest.ResourceDesc), InResourceRequest.GPUIndex)
```

<a id="sym-913335"></a>

## FWindowsSecurityAttributesHelper::FWindowsSecurityAttributesHelper

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 21 · function

```
FWindowsSecurityAttributesHelper::FWindowsSecurityAttributesHelper(const ETextureShareSecurityAttributesType InType)
```

Передаёт управление Initialize с аргументами InType. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Initialize(InType)
```

<a id="sym-913336"></a>

## FWindowsSecurityAttributesHelper::~FWindowsSecurityAttributesHelper

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 26 · function

```
FWindowsSecurityAttributesHelper::~FWindowsSecurityAttributesHelper()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Release()
```

<a id="sym-913337"></a>

## FWindowsSecurityAttributesHelper::GetSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 31 · function

```
SECURITY_ATTRIBUTES * FWindowsSecurityAttributesHelper::GetSecurityAttributes()
```

AST · строки 31–34

```
33 Возвращает bEnabled ? &SecurityAttributes : nullptr
```

<a id="sym-913338"></a>

## FWindowsSecurityAttributesHelper::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 37 · prototype

```
bool FWindowsSecurityAttributesHelper::Initialize(const ETextureShareSecurityAttributesType InType)
```

[Разбор связанной реализации](symbols-0914.md#sym-913343)

<a id="sym-913339"></a>

## FWindowsSecurityAttributesHelper::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 38 · prototype

```
void FWindowsSecurityAttributesHelper::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913344)

<a id="sym-913340"></a>

## FTextureShareCoreSecurityAttributes::FTextureShareCoreSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 55 · function

```
FTextureShareCoreSecurityAttributes::FTextureShareCoreSecurityAttributes()
```

AST · строки 55–61

```
57 Цикл — for (int32 TypeIndex= 0; TypeIndex < (uint8)ETextureShareSecurityAttributesType::COUNT; TypeIndex++)
59   Записывает в SecurityAttributes[TypeIndex] значение MakeUnique<FWindowsSecurityAttributesHelper>((ETextureShareSecurityAttributesType)TypeIndex)
```

<a id="sym-913341"></a>

## FTextureShareCoreSecurityAttributes::~FTextureShareCoreSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 63 · function

```
FTextureShareCoreSecurityAttributes::~FTextureShareCoreSecurityAttributes()
```

AST · строки 63–69

```
65 Цикл — for (int32 TypeIndex = 0; TypeIndex < (uint8)ETextureShareSecurityAttributesType::COUNT; TypeIndex++)
67   Вызывает SecurityAttributes[TypeIndex].Reset()
```

<a id="sym-913342"></a>

## FTextureShareCoreSecurityAttributes::GetSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 70 · function

```
const void * FTextureShareCoreSecurityAttributes::GetSecurityAttributes(const ETextureShareSecurityAttributesType InType) const
```

AST · строки 70–81

```
72 Если (InType < ETextureShareSecurityAttributesType::COUNT)
74   Если (SecurityAttributes[(uint8)InType].IsValid())
76     Вызывает SecurityAttributes[(uint8)InType]->GetSecurityAttributes()
80 Возвращает nullptr
```

<a id="sym-913343"></a>

## FWindowsSecurityAttributesHelper::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 86 · function

```
bool FWindowsSecurityAttributesHelper::Initialize(const ETextureShareSecurityAttributesType InType)
```

AST · строки 86–201

```
88 Объявляет — DWORD dwRes;
90 Объявляет — EXPLICIT_ACCESS ExplicitAccess[2];
91 Объявляет — SID_IDENTIFIER_AUTHORITY SIDAuthWorld = SECURITY_WORLD_SID_AUTHORITY;
92 Объявляет — SID_IDENTIFIER_AUTHORITY SIDAuthNT = SECURITY_NT_AUTHORITY;
94 Объявляет — DWORD InGRFAccessPermissions = KEY_ALL_ACCESS;
96 Выбор ветви — switch (InType)
98   Ветка ETextureShareSecurityAttributesType::Event
99     Записывает в InGRFAccessPermissions значение KEY_NOTIFY
100   Ветка default
101     Выходит из ближайшего цикла или switch — break;
106 Если (!AllocateAndInitializeSid(&SIDAuthWorld, 1, SECURITY_WORLD_RID, 0, 0, 0, 0, 0, 0, 0, &pEveryoneSID))
111   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "AllocateAndInitializeSid Error %u", GetLastError())
112   Вызывает Release()
114   Возвращает false
119 Вызывает ZeroMemory(&ExplicitAccess, 2 * sizeof(EXPLICIT_ACCESS))
120 Записывает в ExplicitAccess[0].grfAccessPermissions значение InGRFAccessPermissions
121 Записывает в ExplicitAccess[0].grfAccessMode значение SET_ACCESS
122 Записывает в ExplicitAccess[0].grfInheritance значение NO_INHERITANCE
123 Записывает в ExplicitAccess[0].Trustee.TrusteeForm значение TRUSTEE_IS_SID
125 Записывает в ExplicitAccess[0].Trustee.TrusteeType значение TRUSTEE_IS_GROUP
126 Записывает в ExplicitAccess[0].Trustee.ptstrName значение (LPTSTR)pEveryoneSID
129 Если (!AllocateAndInitializeSid(&SIDAuthNT, 2, SECURITY_BUILTIN_DOMAIN_RID, DOMAIN_ALIAS_RID_ADMINS, 0, 0, 0, 0, 0, 0, &pAdminSID))
135   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "AllocateAndInitializeSid Error %u", GetLastError())
136   Вызывает Release()
138   Возвращает false
144 Записывает в ExplicitAccess[1].grfAccessPermissions значение InGRFAccessPermissions
145 Записывает в ExplicitAccess[1].grfAccessMode значение SET_ACCESS
146 Записывает в ExplicitAccess[1].grfInheritance значение NO_INHERITANCE
147 Записывает в ExplicitAccess[1].Trustee.TrusteeForm значение TRUSTEE_IS_SID
148 Записывает в ExplicitAccess[1].Trustee.TrusteeType значение TRUSTEE_IS_GROUP
149 Записывает в ExplicitAccess[1].Trustee.ptstrName значение (LPTSTR)pAdminSID
152 Записывает в dwRes значение SetEntriesInAcl(2, ExplicitAccess, NULL, &pACL)
153 Если (ERROR_SUCCESS != dwRes)
155   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "SetEntriesInAcl Error %u", GetLastError())
156   Вызывает Release()
158   Возвращает false
163 Записывает в SecurityDescriptorPtr значение (PSECURITY_DESCRIPTOR)LocalAlloc(LPTR, SECURITY_DESCRIPTOR_MIN_LENGTH)
164 Если (NULL == SecurityDescriptorPtr)
166   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "LocalAlloc Error %u", GetLastError())
167   Вызывает Release()
169   Возвращает false
173 Если (!InitializeSecurityDescriptor(SecurityDescriptorPtr, SECURITY_DESCRIPTOR_REVISION))
175   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "InitializeSecurityDescriptor Error %u", GetLastError())
176   Вызывает Release()
178   Возвращает false
182 Если (!SetSecurityDescriptorDacl(SecurityDescriptorPtr, true, // bDaclPresent flag pACL, false))
187   Вызывает UE_LOGF(LogTextureShareCoreWindows, Error, "SetSecurityDescriptorDacl Error %u", GetLastError())
188   Вызывает Release()
190   Возвращает false
194 Записывает в SecurityAttributes.nLength значение sizeof(SECURITY_ATTRIBUTES)
195 Записывает в SecurityAttributes.lpSecurityDescriptor значение SecurityDescriptorPtr
196 Записывает в SecurityAttributes.bInheritHandle значение false
198 Записывает в bEnabled значение true
200 Возвращает true
```

<a id="sym-913344"></a>

## FWindowsSecurityAttributesHelper::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.cpp, строка 203 · function

```
void FWindowsSecurityAttributesHelper::Release()
```

AST · строки 203–226

```
205 Если (pEveryoneSID)
207   Вызывает FreeSid(pEveryoneSID)
210 Если (pAdminSID)
212   Вызывает FreeSid(pAdminSID)
215 Если (pACL)
217   Вызывает LocalFree(pACL)
220 Если (SecurityDescriptorPtr)
222   Вызывает LocalFree(SecurityDescriptorPtr)
225 Записывает в bEnabled значение false
```

<a id="sym-913345"></a>

## FTextureShareCoreSecurityAttributes::FTextureShareCoreSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.h, строка 22 · prototype

```
FTextureShareCoreSecurityAttributes::FTextureShareCoreSecurityAttributes()
```

[Разбор связанной реализации](symbols-0914.md#sym-913340)

<a id="sym-913346"></a>

## FTextureShareCoreSecurityAttributes::~FTextureShareCoreSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.h, строка 23 · prototype

```
FTextureShareCoreSecurityAttributes::~FTextureShareCoreSecurityAttributes()
```

[Разбор связанной реализации](symbols-0914.md#sym-913341)

<a id="sym-913347"></a>

## FTextureShareCoreSecurityAttributes::GetSecurityAttributes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreSecurityAttributes.h, строка 26 · prototype

```
const void * FTextureShareCoreSecurityAttributes::GetSecurityAttributes(const ETextureShareSecurityAttributesType InType) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913342)

<a id="sym-913348"></a>

## FTextureShareCoreTime::InitTiming

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreTime.cpp, строка 13 · function

```
void FTextureShareCoreTime::InitTiming()
```

AST · строки 13–19

```
15 Объявляет — LARGE_INTEGER Frequency;
16 Вызывает verify(QueryPerformanceFrequency(&Frequency))
18 Записывает в Cycle64PerSecond значение Frequency.QuadPart
```

<a id="sym-913349"></a>

## FTextureShareCoreTime::InitTiming

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreTime.h, строка 12 · prototype

```
void FTextureShareCoreTime::InitTiming()
```

[Разбор связанной реализации](symbols-0914.md#sym-913348)

<a id="sym-913350"></a>

## FTextureShareCoreTime::Cycles64

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreTime.h, строка 14 · function

```
uint64 FTextureShareCoreTime::Cycles64()
```

AST · строки 14–19

```
16 Объявляет — Windows::LARGE_INTEGER Cycles;
17 Вызывает Windows::QueryPerformanceCounter(&Cycles)
18 Возвращает Cycles.QuadPart
```

<a id="sym-913351"></a>

## FTextureShareCoreTime::Cycles64ToMiliseconds

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreTime.h, строка 21 · function

```
uint32 FTextureShareCoreTime::Cycles64ToMiliseconds(const uint64 InCycles64)
```

AST · строки 21–24

```
23 Возвращает (InCycles64 * 1000) / Cycle64PerSecond
```

<a id="sym-913352"></a>

## FTextureShareCoreTime::MilisecondsToCycles64

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Core/TextureShareCoreTime.h, строка 26 · function

```
uint64 FTextureShareCoreTime::MilisecondsToCycles64(const uint32 InMiliseconds)
```

AST · строки 26–29

```
28 Возвращает (InMiliseconds * Cycle64PerSecond) / 1000
```

<a id="sym-913353"></a>

## UE::TextureShareCore::InterprocessContainers::CreateEmptySMD5Hash

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.cpp, строка 10 · function

```
FTextureShareCoreSMD5Hash UE::TextureShareCore::InterprocessContainers::CreateEmptySMD5Hash()
```

AST · строки 10–16

```
12 Объявляет — FTextureShareCoreSMD5Hash Result;
13 Вызывает Result.Empty()
15 Возвращает Result
```

<a id="sym-913354"></a>

## FTextureShareCoreSMD5Hash::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.cpp, строка 26 · function

```
void FTextureShareCoreSMD5Hash::Initialize(const FString & InText)
```

AST · строки 26–34

```
28 Вызывает Empty()
31 Объявляет — FMD5 Md5Gen;
32 Вызывает Md5Gen.Update((const uint8*)GetData(InText), GetNum(InText) * sizeof(TCHAR))
33 Вызывает Md5Gen.Final(MD5Digest)
```

<a id="sym-913355"></a>

## FTextureShareCoreSMD5HashList::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.cpp, строка 39 · function

```
void FTextureShareCoreSMD5HashList::Initialize(const TArraySerializable<FString> & InStringList)
```

AST · строки 39–57

```
41 Вызывает Empty()
43 Объявляет — int32 Index = 0;
44 Перебор — for (const FString& StringIt : InStringList)
46   Если (Index < MaxStringsCnt)
48     Вызывает List[Index].Initialize(StringIt)
50   Иначе
52     Выходит из ближайшего цикла или switch — break;
55   Операция — Index++
```

<a id="sym-913356"></a>

## FTextureShareCoreStringHash::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.cpp, строка 62 · function

```
void FTextureShareCoreStringHash::Initialize(const FString & InText)
```

AST · строки 62–76

```
64 Вызывает Empty()
66 Вызывает Hash.Initialize(InText)
68 Объявляет — FTCHARToWChar WCharString(*InText);
70 Объявляет — const int32 StrLength = FMath::Min(WCharString.Length(), MaxStringLength - 1);
73 Вызывает FPlatformMemory::Memset(&String[0], 0, sizeof(String))
74 Вызывает FPlatformMemory::Memcpy(&String[0], WCharString.Get(), sizeof(wchar_t) * StrLength)
```

<a id="sym-913357"></a>

## FTextureShareCoreTimestump::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 19 · function

```
void FTextureShareCoreTimestump::Empty()
```

Выполняет присваивание Time из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в Time значение 0
```

<a id="sym-913358"></a>

## FTextureShareCoreTimestump::IsEmpty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 24 · function

```
bool FTextureShareCoreTimestump::IsEmpty() const
```

Результат определяет оператор == для левого операнда Time и правого операнда 0.

AST · строки 24–27

```
26 Возвращает Time == 0
```

<a id="sym-913359"></a>

## FTextureShareCoreTimestump::Update

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 30 · function

```
void FTextureShareCoreTimestump::Update()
```

AST · строки 30–33

```
32 Записывает в Time значение FTextureShareCoreTime::Cycles64()
```

<a id="sym-913360"></a>

## FTextureShareCoreTimestump::GetElapsedMilisecond

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 36 · function

```
uint32 FTextureShareCoreTimestump::GetElapsedMilisecond() const
```

AST · строки 36–39

```
38 Возвращает FTextureShareCoreTime::Cycles64ToMiliseconds(FTextureShareCoreTime::Cycles64() - Time)
```

<a id="sym-913361"></a>

## FTextureShareCoreGuid::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 54 · function

```
bool FTextureShareCoreGuid::Equals(const FTextureShareCoreGuid & In) const
```

AST · строки 54–57

```
56 Возвращает A == In.A && B == In.B && C == In.C && D == In.D
```

<a id="sym-913362"></a>

## FTextureShareCoreGuid::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 59 · function

```
void FTextureShareCoreGuid::Empty()
```

AST · строки 59–62

```
61 Записывает в A значение B = C = D = 0
```

<a id="sym-913363"></a>

## FTextureShareCoreGuid::IsEmpty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 64 · function

```
bool FTextureShareCoreGuid::IsEmpty() const
```

AST · строки 64–67

```
66 Возвращает A == 0 || B == 0 || C == 0 || D == 0
```

<a id="sym-913364"></a>

## FTextureShareCoreGuid::ToGuid

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 69 · function

```
FGuid FTextureShareCoreGuid::ToGuid() const
```

Возвращает результат FGuid с аргументами A, B, C, D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FGuid(A, B, C, D)
```

<a id="sym-913365"></a>

## FTextureShareCoreGuid::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 74 · function

```
void FTextureShareCoreGuid::Initialize(const FGuid & InGuid)
```

AST · строки 74–80

```
76 Записывает в A значение InGuid.A
77 Записывает в B значение InGuid.B
78 Записывает в C значение InGuid.C
79 Записывает в D значение InGuid.D
```

<a id="sym-913366"></a>

## FTextureShareCoreGuid::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 82 · function

```
FTextureShareCoreGuid FTextureShareCoreGuid::Create(const FGuid & InGuid)
```

AST · строки 82–88

```
84 Объявляет — FTextureShareCoreGuid Result;
85 Вызывает Result.Initialize(InGuid)
87 Возвращает Result
```

<a id="sym-913367"></a>

## FTextureShareCoreSMD5Hash::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 105 · function

```
bool FTextureShareCoreSMD5Hash::Equals(const FTextureShareCoreSMD5Hash & In) const
```

AST · строки 105–108

```
107 Возвращает FPlatformMemory::Memcmp(&MD5Digest[0], &In.MD5Digest[0], sizeof(MD5Digest)) == 0
```

<a id="sym-913368"></a>

## FTextureShareCoreSMD5Hash::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 110 · function

```
bool FTextureShareCoreSMD5Hash::IsEnabled() const
```

AST · строки 110–113

```
112 Возвращает !Equals(EmptyValue)
```

<a id="sym-913369"></a>

## FTextureShareCoreSMD5Hash::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 115 · function

```
void FTextureShareCoreSMD5Hash::Empty()
```

AST · строки 115–118

```
117 Вызывает FPlatformMemory::Memset(&MD5Digest[0], 0, sizeof(MD5Digest))
```

<a id="sym-913370"></a>

## FTextureShareCoreSMD5Hash::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 120 · prototype

```
void FTextureShareCoreSMD5Hash::Initialize(const FString & InText)
```

[Разбор связанной реализации](symbols-0914.md#sym-913354)

<a id="sym-913371"></a>

## FTextureShareCoreSMD5Hash::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 122 · function

```
FTextureShareCoreSMD5Hash FTextureShareCoreSMD5Hash::Create(const FString & InString)
```

AST · строки 122–128

```
124 Объявляет — FTextureShareCoreSMD5Hash StrHash;
125 Вызывает StrHash.Initialize(InString)
127 Возвращает StrHash
```

<a id="sym-913372"></a>

## FTextureShareCoreSMD5HashList::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 148 · function

```
void FTextureShareCoreSMD5HashList::Empty()
```

AST · строки 148–151

```
150 Вызывает FPlatformMemory::Memset(&List[0], 0, sizeof(List))
```

<a id="sym-913373"></a>

## FTextureShareCoreSMD5HashList::IsEmpty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 153 · function

```
bool FTextureShareCoreSMD5HashList::IsEmpty() const
```

AST · строки 153–156

```
155 Возвращает List[0].IsEnabled() == false
```

<a id="sym-913374"></a>

## FTextureShareCoreSMD5HashList::Find

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 158 · function

```
int32 FTextureShareCoreSMD5HashList::Find(const FTextureShareCoreSMD5Hash & InHash) const
```

AST · строки 158–174

```
160 Цикл — for (int32 Index = 0; Index < MaxStringsCnt; Index++)
162   Если (List[Index].Equals(InHash))
164     Возвращает Index
167   Если (!List[Index].IsEnabled())
169     Выходит из ближайшего цикла или switch — break;
173 Возвращает INDEX_NONE
```

<a id="sym-913375"></a>

## FTextureShareCoreSMD5HashList::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 176 · prototype

```
void FTextureShareCoreSMD5HashList::Initialize(const TArraySerializable<FString> & InStringList)
```

[Разбор связанной реализации](symbols-0914.md#sym-913355)

<a id="sym-913376"></a>

## FTextureShareCoreSMD5HashList::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 178 · function

```
FTextureShareCoreSMD5HashList FTextureShareCoreSMD5HashList::Create(const TArraySerializable<FString> & InStringList)
```

AST · строки 178–184

```
180 Объявляет — FTextureShareCoreSMD5HashList Result;
181 Вызывает Result.Initialize(InStringList)
183 Возвращает Result
```

<a id="sym-913377"></a>

## FTextureShareCoreStringHash::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 204 · function

```
bool FTextureShareCoreStringHash::Equals(const FTextureShareCoreStringHash & In) const
```

Возвращает результат Hash.Equals с аргументами In.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Hash.Equals(In.Hash)
```

<a id="sym-913378"></a>

## FTextureShareCoreStringHash::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 209 · function

```
bool FTextureShareCoreStringHash::Equals(const FTextureShareCoreSMD5Hash & InHash) const
```

Возвращает результат Hash.Equals с аргументами InHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Hash.Equals(InHash)
```

<a id="sym-913379"></a>

## FTextureShareCoreStringHash::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 214 · function

```
FString FTextureShareCoreStringHash::ToString() const
```

Возвращает результат FString с аргументами &String[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает FString(&String[0])
```

<a id="sym-913380"></a>

## FTextureShareCoreStringHash::Empty

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 219 · function

```
void FTextureShareCoreStringHash::Empty()
```

AST · строки 219–224

```
221 Вызывает Hash.Empty()
223 Вызывает FPlatformMemory::Memset(&String[0], 0, sizeof(wchar_t)* MaxStringLength)
```

<a id="sym-913381"></a>

## FTextureShareCoreStringHash::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 226 · prototype

```
void FTextureShareCoreStringHash::Initialize(const FString & InText)
```

[Разбор связанной реализации](symbols-0914.md#sym-913356)

<a id="sym-913382"></a>

## FTextureShareCoreStringHash::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessContainers.h, строка 228 · function

```
FTextureShareCoreStringHash FTextureShareCoreStringHash::Create(const FString & InText)
```

AST · строки 228–233

```
230 Объявляет — FTextureShareCoreStringHash Result;
231 Вызывает Result.Initialize(InText)
232 Возвращает Result
```

<a id="sym-913383"></a>

## FTextureShareCoreInterprocessMemory::IsUsedSyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 12 · function

```
bool FTextureShareCoreInterprocessMemory::IsUsedSyncBarrierPass(const TArraySerializable<FTextureShareCoreObjectDesc> & ObjectsDesc,const ETextureShareSyncStep InSyncStep)
```

AST · строки 12–26

```
14 Перебор — for (const FTextureShareCoreObjectDesc& ObjectDescIt : ObjectsDesc)
16   Если (const FTextureShareCoreInterprocessObject* InterprocessObject = FindObject(ObjectDescIt))
18     Если (InterprocessObject->IsEnabled() && InterprocessObject->Sync.GetSyncSettings().IsStepEnabled(InSyncStep))
20       Возвращает true
25 Возвращает false
```

<a id="sym-913384"></a>

## FTextureShareCoreInterprocessMemory::FindConnectableObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 28 · function

```
int32 FTextureShareCoreInterprocessMemory::FindConnectableObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutConnectableObjects,const FTextureShareCoreInterprocessObject & InObject) const
```

AST · строки 28–69

```
30 Объявляет — int32 ReadyToConnectObjectsCount = 0;
31 Вызывает OutConnectableObjects.Reset()
34 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
36   Объявляет — const FTextureShareCoreInterprocessObject& ObjectIt = Objects[ObjectIndex];
37   Объявляет — const bool bIsInObject = (&InObject) == (&ObjectIt);
39   Если (!bIsInObject && ObjectIt.Desc.IsConnectable(InObject.Desc))
42     Если (ObjectIt.Sync.GetSyncSettings().IsShouldBeConnected(ObjectIt.Desc.ProcessName, InObject.Desc.ProcessName ,InObject.Sync.GetSyncSettings()))
45       Объявляет — FTextureShareCoreObjectDesc ObjectDesc;
46       Если (ObjectIt.GetDesc(ObjectDesc))
48         Вызывает OutConnectableObjects.AddUnique(ObjectDesc)
51         Объявляет — const ETextureShareInterprocessObjectSyncBarrierState BarrierState = ObjectIt.Sync.GetBarrierState(InObject.Sync);
52         Выбор ветви — switch (BarrierState)
54           Ветка ETextureShareInterprocessObjectSyncBarrierState::AcceptConnection
56             Операция — ReadyToConnectObjectsCount++
57             Выходит из ближайшего цикла или switch — break;
59           Ветка ETextureShareInterprocessObjectSyncBarrierState::WaitConnection
60           Ветка default
61             Выходит из ближайшего цикла или switch — break;
68 Возвращает ReadyToConnectObjectsCount
```

<a id="sym-913385"></a>

## FTextureShareCoreInterprocessMemory::UpdateFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 71 · function

```
void FTextureShareCoreInterprocessMemory::UpdateFrameConnections(TArraySerializable<FTextureShareCoreObjectDesc> & InOutFrameConnections) const
```

AST · строки 71–85

```
73 Перебор — for (FTextureShareCoreObjectDesc& ObjectDescIt : InOutFrameConnections)
75   Если (const FTextureShareCoreInterprocessObject* InterprocessObject = FindObject(ObjectDescIt))
78     Объявляет — FTextureShareCoreObjectDesc ObjectDesc;
79     Если (InterprocessObject->GetDesc(ObjectDesc))
81       Записывает в ObjectDescIt значение ObjectDesc
```

<a id="sym-913386"></a>

## FTextureShareCoreInterprocessMemory::GetBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 87 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessMemory::GetBarrierState(const FTextureShareCoreInterprocessObject & InObject,const TArraySerializable<FTextureShareCoreObjectDesc> & InFrameConnections) const
```

AST · строки 87–127

```
89 Объявляет — int32 TotalAcceptedCnt = 0;
90 Перебор — for (const FTextureShareCoreObjectDesc& ObjectDescIt : InFrameConnections)
92   Объявляет — const FTextureShareCoreInterprocessObject* InterprocessObject = FindObject(ObjectDescIt);
95   Если (InterprocessObject == nullptr || InterprocessObject->IsEnabled() == false)
97     Возвращает ETextureShareInterprocessObjectSyncBarrierState::ObjectLost
100   Выбор ветви — switch (const ETextureShareInterprocessObjectSyncBarrierState BarrierState = InterprocessObject->Sync.GetBarrierState(InObject.Sync))
102     Ветка ETextureShareInterprocessObjectSyncBarrierState::Accept
103     Ветка ETextureShareInterprocessObjectSyncBarrierState::UnusedSyncStep
105       Операция — TotalAcceptedCnt++
106       Выходит из ближайшего цикла или switch — break;
107     Ветка ETextureShareInterprocessObjectSyncBarrierState::Wait
109       Выходит из ближайшего цикла или switch — break;
110     Ветка ETextureShareInterprocessObjectSyncBarrierState::WaitConnection
111       Если (InObject.Sync.SyncState.Step != ETextureShareSyncStep::InterprocessConnection)
114         Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:GetBarrierState: skip sync for process %s"), *InObject.Desc.ShareName.ToString(), *InterprocessObject->Desc.ProcessName.ToString())
115         Операция — TotalAcceptedCnt++
116         Выходит из ближайшего цикла или switch — break;
118       Возвращает BarrierState
120     Ветка default
122       Возвращает BarrierState
126 Возвращает TotalAcceptedCnt == InFrameConnections.Num() ? ETextureShareInterprocessObjectSyncBarrierState::Accept : ETextureShareInterprocessObjectSyncBarrierState::Wait
```

<a id="sym-913387"></a>

## FTextureShareCoreInterprocessMemory::FindEmptyObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 130 · function

```
FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindEmptyObject()
```

AST · строки 130–143

```
132 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
134   Если (Objects[ObjectIndex].Desc.IsEnabled() == false)
136     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("Found Empty Object slot %d"), ObjectIndex)
138     Возвращает &Objects[ObjectIndex]
142 Возвращает nullptr
```

<a id="sym-913388"></a>

## FTextureShareCoreInterprocessMemory::FindInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 145 · function

```
int32 FTextureShareCoreInterprocessMemory::FindInterprocessObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

AST · строки 145–159

```
147 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
149   Объявляет — const FTextureShareCoreInterprocessObject& Object = Objects[ObjectIndex];
151   Объявляет — FTextureShareCoreObjectDesc ObjectDesc;
152   Если (Object.IsEnabled() && Object.GetDesc(ObjectDesc))
154     Вызывает OutInterprocessObjects.AddUnique(ObjectDesc)
158 Возвращает OutInterprocessObjects.Num()
```

<a id="sym-913389"></a>

## FTextureShareCoreInterprocessMemory::FindObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 161 · function

```
const FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindObject(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

AST · строки 161–175

```
164 Объявляет — const FTextureShareCoreGuid InObjectGuid = FTextureShareCoreGuid::Create(InObjectDesc.ObjectGuid);
166 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
168   Если (Objects[ObjectIndex].Desc.Equals(InObjectGuid))
170     Возвращает &Objects[ObjectIndex]
174 Возвращает nullptr
```

<a id="sym-913390"></a>

## FTextureShareCoreInterprocessMemory::FindObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 177 · function

```
FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindObject(const FTextureShareCoreObjectDesc & InObjectDesc)
```

AST · строки 177–191

```
180 Объявляет — const FTextureShareCoreGuid InObjectGuid = FTextureShareCoreGuid::Create(InObjectDesc.ObjectGuid);
182 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
184   Если (Objects[ObjectIndex].Desc.Equals(InObjectGuid))
186     Возвращает &Objects[ObjectIndex]
190 Возвращает nullptr
```

<a id="sym-913391"></a>

## FTextureShareCoreInterprocessMemory::FindInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 193 · function

```
int32 FTextureShareCoreInterprocessMemory::FindInterprocessObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects,const FTextureShareCoreSMD5Hash & InHash) const
```

AST · строки 193–210

```
195 Вызывает OutInterprocessObjects.Reset()
198 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
200   Объявляет — const FTextureShareCoreInterprocessObject& Object = Objects[ObjectIndex];
202   Объявляет — FTextureShareCoreObjectDesc ObjectDesc;
203   Если (Object.IsEnabled() && Object.Desc.IsShareNameEquals(InHash) && Object.GetDesc(ObjectDesc))
205     Вызывает OutInterprocessObjects.AddUnique(ObjectDesc)
209 Возвращает OutInterprocessObjects.Num()
```

<a id="sym-913392"></a>

## FTextureShareCoreInterprocessMemory::FindObjectEventListeners

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 212 · function

```
int32 FTextureShareCoreInterprocessMemory::FindObjectEventListeners(TArray<const FTextureShareCoreInterprocessObject * > & OutObjects,const FTextureShareCoreObjectDesc & InObjectDesc) const
```

AST · строки 212–232

```
214 Вызывает OutObjects.Reset()
216 Объявляет — const FTextureShareCoreSMD5Hash InHash = FTextureShareCoreSMD5Hash::Create(InObjectDesc.ShareName);
217 Объявляет — const FTextureShareCoreGuid InObjectGuid = FTextureShareCoreGuid::Create(InObjectDesc.ObjectGuid);
219 Объявляет — const ETextureShareProcessType ProcessType = InObjectDesc.ProcessDesc.ProcessType;
222 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
224   Объявляет — const FTextureShareCoreInterprocessObject& Object = Objects[ObjectIndex];
225   Если (!Object.Desc.Equals(InObjectGuid) && Object.Desc.IsConnectable(InHash, ProcessType))
227     Вызывает OutObjects.Add(&Object)
231 Возвращает OutObjects.Num()
```

<a id="sym-913393"></a>

## FTextureShareCoreInterprocessMemory::ReleaseDirtyObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.cpp, строка 234 · function

```
void FTextureShareCoreInterprocessMemory::ReleaseDirtyObjects(const FTextureShareCoreObjectDesc & InObjectDesc)
```

AST · строки 234–252

```
237 Объявляет — FTextureShareCoreStringHash InShareNameHash = FTextureShareCoreStringHash::Create(InObjectDesc.ShareName);
238 Объявляет — FTextureShareCoreStringHash InProcessNameHash = FTextureShareCoreStringHash::Create(InObjectDesc.ProcessDesc.ProcessId);
240 Объявляет — TArray<const FTextureShareCoreInterprocessObject*> OutObjects;
241 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < MaxNumberOfInterprocessObject; ObjectIndex++)
243   Если (Objects[ObjectIndex].Desc.IsShareNameEquals(InShareNameHash) && Objects[ObjectIndex].Desc.ProcessName.Equals(InProcessNameHash))
246     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("Release lost object at slot %d, Guid='%s'"), ObjectIndex, *Objects[ObjectIndex].Desc.ObjectGuid.ToGuid().ToString(EGuidFormats::DigitsWithHyphens))
249     Вызывает Objects[ObjectIndex].Release()
```

<a id="sym-913394"></a>

## FTextureShareCoreInterprocessMemory::FindObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 22 · prototype

```
const FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindObject(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913389)

Комментарий исходника

```
Find all not empty objects
```

<a id="sym-913395"></a>

## FTextureShareCoreInterprocessMemory::FindObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 23 · prototype

```
FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindObject(const FTextureShareCoreObjectDesc & InObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913390)

<a id="sym-913396"></a>

## FTextureShareCoreInterprocessMemory::FindEmptyObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 25 · prototype

```
FTextureShareCoreInterprocessObject * FTextureShareCoreInterprocessMemory::FindEmptyObject()
```

[Разбор связанной реализации](symbols-0914.md#sym-913387)

<a id="sym-913397"></a>

## FTextureShareCoreInterprocessMemory::ReleaseDirtyObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 27 · prototype

```
void FTextureShareCoreInterprocessMemory::ReleaseDirtyObjects(const FTextureShareCoreObjectDesc & InObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913393)

<a id="sym-913398"></a>

## FTextureShareCoreInterprocessMemory::IsUsedSyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 30 · prototype

```
bool FTextureShareCoreInterprocessMemory::IsUsedSyncBarrierPass(const TArraySerializable<FTextureShareCoreObjectDesc> & ObjectsDesc,const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913383)

<a id="sym-913399"></a>

## FTextureShareCoreInterprocessMemory::FindConnectableObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 31 · prototype

```
int32 FTextureShareCoreInterprocessMemory::FindConnectableObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutConnectableObjects,const FTextureShareCoreInterprocessObject & InObject) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913384)

<a id="sym-913400"></a>

## FTextureShareCoreInterprocessMemory::GetBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 33 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessMemory::GetBarrierState(const FTextureShareCoreInterprocessObject & InObject,const TArraySerializable<FTextureShareCoreObjectDesc> & InFrameConnections) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913386)

<a id="sym-913401"></a>

## FTextureShareCoreInterprocessMemory::UpdateFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 35 · prototype

```
void FTextureShareCoreInterprocessMemory::UpdateFrameConnections(TArraySerializable<FTextureShareCoreObjectDesc> & InOutFrameConnections) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913385)

<a id="sym-913402"></a>

## FTextureShareCoreInterprocessMemory::FindInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 38 · prototype

```
int32 FTextureShareCoreInterprocessMemory::FindInterprocessObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913388)

<a id="sym-913403"></a>

## FTextureShareCoreInterprocessMemory::FindInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 41 · prototype

```
int32 FTextureShareCoreInterprocessMemory::FindInterprocessObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects,const FTextureShareCoreSMD5Hash & InHash) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913391)

Комментарий исходника

```
Return all IPC objects with same name
```

<a id="sym-913404"></a>

## FTextureShareCoreInterprocessMemory::FindInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 43 · function

```
int32 FTextureShareCoreInterprocessMemory::FindInterprocessObjects(TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects,const FString & InShareName) const
```

AST · строки 43–46

```
45 Возвращает FindInterprocessObjects(OutInterprocessObjects, FTextureShareCoreSMD5Hash::Create(InShareName))
```

<a id="sym-913405"></a>

## FTextureShareCoreInterprocessMemory::FindObjectEventListeners

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessMemory.h, строка 49 · prototype

```
int32 FTextureShareCoreInterprocessMemory::FindObjectEventListeners(TArray<const FTextureShareCoreInterprocessObject * > & OutObjects,const FTextureShareCoreObjectDesc & InObjectDesc) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913392)

Комментарий исходника

```
return remote IPC who may listen this object
```

<a id="sym-913406"></a>

## FTextureShareCoreInterprocessObject::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObject.h, строка 24 · function

```
bool FTextureShareCoreInterprocessObject::IsEnabled() const
```

AST · строки 24–27

```
26 Возвращает Desc.IsEnabled() && Sync.IsEnabled()
```

<a id="sym-913407"></a>

## FTextureShareCoreInterprocessObject::GetDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObject.h, строка 29 · function

```
bool FTextureShareCoreInterprocessObject::GetDesc(FTextureShareCoreObjectDesc & OutDesc) const
```

AST · строки 29–32

```
31 Возвращает Desc.GetDesc(OutDesc) && Sync.GetDesc(OutDesc)
```

<a id="sym-913408"></a>

## FTextureShareCoreInterprocessObject::InitializeInterprocessObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObject.h, строка 34 · function

```
void FTextureShareCoreInterprocessObject::InitializeInterprocessObject(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareCoreSyncSettings & InSyncSettings)
```

AST · строки 34–44

```
36 Вызывает Desc.Initialize(InObjectDesc)
39 Вызывает Sync.Release()
40 Вызывает Sync.SyncSettings.UpdateInterprocessObjectSyncSettings(InObjectDesc, InSyncSettings)
41 Вызывает Sync.UpdateLastAccessTime()
43 Вызывает Data.Initialize()
```

<a id="sym-913409"></a>

## FTextureShareCoreInterprocessObject::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObject.h, строка 46 · function

```
void FTextureShareCoreInterprocessObject::Release()
```

AST · строки 46–51

```
48 Вызывает Desc.Release()
49 Вызывает Sync.Release()
50 Вызывает Data.Release()
```

<a id="sym-913410"></a>

## FTextureShareCoreInterprocessObject::UpdateInterprocessObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObject.h, строка 53 · function

```
void FTextureShareCoreInterprocessObject::UpdateInterprocessObject(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareCoreSyncSettings & InSyncSettings)
```

AST · строки 53–59

```
55 Вызывает Desc.Initialize(InObjectDesc)
57 Вызывает Sync.SyncSettings.UpdateInterprocessObjectSyncSettings(InObjectDesc, InSyncSettings)
58 Вызывает Sync.UpdateLastAccessTime()
```

<a id="sym-913411"></a>

## FTextureShareCoreObjectDataRef::~FTextureShareCoreObjectDataRef

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 21 · prototype

```
FTextureShareCoreObjectDataRef::~FTextureShareCoreObjectDataRef()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913412"></a>

## FTextureShareCoreObjectDataRef::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 23 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectDataRef::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 23–26

```
25 Возвращает Stream << ObjectDesc << Data
```

<a id="sym-913413"></a>

## FTextureShareCoreObjectDataRef::FTextureShareCoreObjectDataRef

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 29 · function

```
FTextureShareCoreObjectDataRef::FTextureShareCoreObjectDataRef(const FTextureShareCoreObjectDesc & InObjectDesc,FTextureShareCoreData & InData)
```

AST · строки 29–31

```
30 Инициализирует — : ObjectDesc(InObjectDesc), Data(InData)
31 Пустое тело функции.
```

<a id="sym-913414"></a>

## FTextureShareCoreObjectProxyDataRef::~FTextureShareCoreObjectProxyDataRef

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 47 · prototype

```
FTextureShareCoreObjectProxyDataRef::~FTextureShareCoreObjectProxyDataRef()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913415"></a>

## FTextureShareCoreObjectProxyDataRef::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 49 · function

```
ITextureShareSerializeStream & FTextureShareCoreObjectProxyDataRef::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 49–52

```
51 Возвращает Stream << ObjectDesc << ProxyData
```

<a id="sym-913416"></a>

## FTextureShareCoreObjectProxyDataRef::FTextureShareCoreObjectProxyDataRef

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectContainers.h, строка 55 · function

```
FTextureShareCoreObjectProxyDataRef::FTextureShareCoreObjectProxyDataRef(const FTextureShareCoreObjectDesc & InObjectDesc,FTextureShareCoreProxyData & InProxyData)
```

AST · строки 55–57

```
56 Инициализирует — : ObjectDesc(InObjectDesc), ProxyData(InProxyData)
57 Пустое тело функции.
```

<a id="sym-913417"></a>

## FTextureShareCoreInterprocessObjectDataHeader::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 9 · function

```
void FTextureShareCoreInterprocessObjectDataHeader::Initialize()
```

AST · строки 9–14

```
11 Вызывает Release()
13 Вызывает LastWriteTime.Update()
```

<a id="sym-913418"></a>

## FTextureShareCoreInterprocessObjectDataHeader::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 16 · function

```
void FTextureShareCoreInterprocessObjectDataHeader::Release()
```

AST · строки 16–21

```
18 Записывает в Type значение ETextureShareCoreInterprocessObjectDataType::Undefined
19 Записывает в Size значение 0
20 Вызывает LastWriteTime.Empty()
```

<a id="sym-913419"></a>

## FTextureShareCoreInterprocessObjectData::Write

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 26 · function

```
bool FTextureShareCoreInterprocessObjectData::Write(FTextureShareCoreObjectDataRef & InObjectData)
```

AST · строки 26–34

```
28 Операция — FTextureShareCoreSerializeStreamWrite(*this) << InObjectData
30 Записывает в DataHeader.Type значение ETextureShareCoreInterprocessObjectDataType::Frame
31 Вызывает DataHeader.LastWriteTime.Update()
33 Возвращает true
```

<a id="sym-913420"></a>

## FTextureShareCoreInterprocessObjectData::Write

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 36 · function

```
bool FTextureShareCoreInterprocessObjectData::Write(FTextureShareCoreObjectProxyDataRef & InObjectProxyData)
```

AST · строки 36–44

```
38 Операция — FTextureShareCoreSerializeStreamWrite(*this) << InObjectProxyData
40 Записывает в DataHeader.Type значение ETextureShareCoreInterprocessObjectDataType::FrameProxy
41 Вызывает DataHeader.LastWriteTime.Update()
43 Возвращает true
```

<a id="sym-913421"></a>

## FTextureShareCoreInterprocessObjectData::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 46 · function

```
bool FTextureShareCoreInterprocessObjectData::Read(FTextureShareCoreObjectData & OutObjectData) const
```

AST · строки 46–55

```
48 Если (DataHeader.Type == ETextureShareCoreInterprocessObjectDataType::Frame)
50   Операция — FTextureShareCoreSerializeStreamRead(*this) << OutObjectData
51   Возвращает true
54 Возвращает false
```

<a id="sym-913422"></a>

## FTextureShareCoreInterprocessObjectData::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.cpp, строка 57 · function

```
bool FTextureShareCoreInterprocessObjectData::Read(FTextureShareCoreObjectProxyData & OutObjectProxyData) const
```

AST · строки 57–66

```
59 Если (DataHeader.Type == ETextureShareCoreInterprocessObjectDataType::FrameProxy)
61   Операция — FTextureShareCoreSerializeStreamRead(*this) << OutObjectProxyData
62   Возвращает true
65 Возвращает false
```

<a id="sym-913423"></a>

## FTextureShareCoreInterprocessObjectDataHeader::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 22 · prototype

```
void FTextureShareCoreInterprocessObjectDataHeader::Initialize()
```

[Разбор связанной реализации](symbols-0914.md#sym-913417)

<a id="sym-913424"></a>

## FTextureShareCoreInterprocessObjectDataHeader::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 23 · prototype

```
void FTextureShareCoreInterprocessObjectDataHeader::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913418)

<a id="sym-913425"></a>

## FTextureShareCoreInterprocessObjectDataMemory::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 40 · function

```
void FTextureShareCoreInterprocessObjectDataMemory::Initialize()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-913426"></a>

## FTextureShareCoreInterprocessObjectDataMemory::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 43 · function

```
void FTextureShareCoreInterprocessObjectDataMemory::Release()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-913427"></a>

## FTextureShareCoreInterprocessObjectData::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 60 · function

```
bool FTextureShareCoreInterprocessObjectData::IsEnabled(const ETextureShareCoreInterprocessObjectDataType InDataType) const
```

Результат определяет оператор == для левого операнда DataHeader.Type и правого операнда InDataType.

AST · строки 60–63

```
62 Возвращает DataHeader.Type == InDataType
```

<a id="sym-913428"></a>

## FTextureShareCoreInterprocessObjectData::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 65 · function

```
void FTextureShareCoreInterprocessObjectData::Initialize()
```

AST · строки 65–69

```
67 Вызывает DataHeader.Initialize()
68 Вызывает DataMemory.Initialize()
```

<a id="sym-913429"></a>

## FTextureShareCoreInterprocessObjectData::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 71 · function

```
void FTextureShareCoreInterprocessObjectData::Release()
```

AST · строки 71–75

```
73 Вызывает DataHeader.Release()
74 Вызывает DataMemory.Release()
```

<a id="sym-913430"></a>

## FTextureShareCoreInterprocessObjectData::Write

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 79 · prototype

```
bool FTextureShareCoreInterprocessObjectData::Write(struct FTextureShareCoreObjectDataRef & InObjectData)
```

[Разбор связанной реализации](symbols-0914.md#sym-913419)

Комментарий исходника

```
Serialize
```

<a id="sym-913431"></a>

## FTextureShareCoreInterprocessObjectData::Write

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 80 · prototype

```
bool FTextureShareCoreInterprocessObjectData::Write(struct FTextureShareCoreObjectProxyDataRef & InObjectProxyData)
```

[Разбор связанной реализации](symbols-0914.md#sym-913420)

<a id="sym-913432"></a>

## FTextureShareCoreInterprocessObjectData::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 83 · prototype

```
bool FTextureShareCoreInterprocessObjectData::Read(struct FTextureShareCoreObjectData & OutObjectData) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913421)

Комментарий исходника

```
De-Serialize
```

<a id="sym-913433"></a>

## FTextureShareCoreInterprocessObjectData::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectData.h, строка 84 · prototype

```
bool FTextureShareCoreInterprocessObjectData::Read(struct FTextureShareCoreObjectProxyData & OutObjectProxyData) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913422)

<a id="sym-913434"></a>

## FTextureShareCoreInterprocessObjectDesc::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.cpp, строка 8 · function

```
void FTextureShareCoreInterprocessObjectDesc::Initialize(const FTextureShareCoreObjectDesc & InCoreObjectDesc)
```

AST · строки 8–19

```
10 Вызывает Release()
12 Вызывает ObjectGuid.Initialize(InCoreObjectDesc.ObjectGuid)
13 Вызывает ShareName.Initialize(InCoreObjectDesc.ShareName)
15 Вызывает ProcessName.Initialize(InCoreObjectDesc.ProcessDesc.ProcessId)
16 Вызывает ProcessGuid.Initialize(InCoreObjectDesc.ProcessDesc.ProcessGuid)
18 Записывает в ProcessType значение InCoreObjectDesc.ProcessDesc.ProcessType
```

<a id="sym-913435"></a>

## FTextureShareCoreInterprocessObjectDesc::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.cpp, строка 21 · function

```
void FTextureShareCoreInterprocessObjectDesc::Release()
```

AST · строки 21–30

```
23 Вызывает ObjectGuid.Empty()
24 Вызывает ShareName.Empty()
26 Вызывает ProcessName.Empty()
27 Вызывает ProcessGuid.Empty()
29 Записывает в ProcessType значение ETextureShareProcessType::Undefined
```

<a id="sym-913436"></a>

## FTextureShareCoreInterprocessObjectDesc::GetDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.cpp, строка 32 · function

```
bool FTextureShareCoreInterprocessObjectDesc::GetDesc(FTextureShareCoreObjectDesc & OutDesc) const
```

AST · строки 32–48

```
34 Если (IsEnabled())
36   Записывает в OutDesc.ProcessDesc.ProcessId значение ProcessName.ToString()
37   Записывает в OutDesc.ProcessDesc.ProcessGuid значение ProcessGuid.ToGuid()
39   Записывает в OutDesc.ProcessDesc.ProcessType значение ProcessType
41   Записывает в OutDesc.ShareName значение ShareName.ToString()
42   Записывает в OutDesc.ObjectGuid значение ObjectGuid.ToGuid()
44   Возвращает true
47 Возвращает false
```

<a id="sym-913437"></a>

## FTextureShareCoreInterprocessObjectDesc::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 29 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsEnabled() const
```

AST · строки 29–32

```
31 Возвращает ObjectGuid.IsEmpty() == false
```

<a id="sym-913438"></a>

## FTextureShareCoreInterprocessObjectDesc::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 34 · function

```
bool FTextureShareCoreInterprocessObjectDesc::Equals(const FTextureShareCoreGuid & InObjectGuid) const
```

Возвращает результат ObjectGuid.Equals с аргументами InObjectGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает ObjectGuid.Equals(InObjectGuid)
```

<a id="sym-913439"></a>

## FTextureShareCoreInterprocessObjectDesc::Equals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 39 · function

```
bool FTextureShareCoreInterprocessObjectDesc::Equals(const FTextureShareCoreObjectDesc & InObjectDesc) const
```

AST · строки 39–42

```
41 Возвращает ObjectGuid.Equals(FTextureShareCoreGuid::Create(InObjectDesc.ObjectGuid))
```

<a id="sym-913440"></a>

## FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 44 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals(const FString & InShareName) const
```

AST · строки 44–47

```
46 Возвращает ShareName.Equals(FTextureShareCoreSMD5Hash::Create(InShareName))
```

<a id="sym-913441"></a>

## FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 49 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals(const FTextureShareCoreStringHash & InShareNameHash) const
```

Возвращает результат ShareName.Equals с аргументами InShareNameHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ShareName.Equals(InShareNameHash)
```

<a id="sym-913442"></a>

## FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 54 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsShareNameEquals(const FTextureShareCoreSMD5Hash & InHash) const
```

Возвращает результат ShareName.Equals с аргументами InHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает ShareName.Equals(InHash)
```

<a id="sym-913443"></a>

## FTextureShareCoreInterprocessObjectDesc::IsConnectable

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 59 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsConnectable(const FTextureShareCoreInterprocessObjectDesc & In) const
```

Возвращает результат IsConnectable с аргументами In.ShareName.Hash, In.ProcessType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает IsConnectable(In.ShareName.Hash, In.ProcessType)
```

<a id="sym-913444"></a>

## FTextureShareCoreInterprocessObjectDesc::IsConnectable

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 64 · function

```
bool FTextureShareCoreInterprocessObjectDesc::IsConnectable(const FTextureShareCoreSMD5Hash & InHash,const ETextureShareProcessType InProcessType) const
```

AST · строки 64–123

```
66 Если (!IsEnabled())
68   Возвращает false
72 Если (!IsShareNameEquals(InHash))
74   Возвращает false
78 Выбор ветви — switch (ProcessType)
80   Ветка ETextureShareProcessType::SDK
82     Выбор ветви — switch (InProcessType)
84       Ветка ETextureShareProcessType::UE
85       Ветка ETextureShareProcessType::UE2UE
86         Выходит из ближайшего цикла или switch — break;
87       Ветка default
88         Возвращает false
90     Выходит из ближайшего цикла или switch — break;
92   Ветка ETextureShareProcessType::UE
94     Выбор ветви — switch (InProcessType)
96       Ветка ETextureShareProcessType::SDK
97         Выходит из ближайшего цикла или switch — break;
98       Ветка default
99         Возвращает false
101     Выходит из ближайшего цикла или switch — break;
103   Ветка ETextureShareProcessType::UE2UE
105     Выбор ветви — switch (InProcessType)
107       Ветка ETextureShareProcessType::SDK
108       Ветка ETextureShareProcessType::UE2UE
109         Выходит из ближайшего цикла или switch — break;
110       Ветка default
111         Возвращает false
113     Выходит из ближайшего цикла или switch — break;
115   Ветка ETextureShareProcessType::Undefined
116     Возвращает false
118   Ветка default
119     Выходит из ближайшего цикла или switch — break;
122 Возвращает true
```

<a id="sym-913445"></a>

## FTextureShareCoreInterprocessObjectDesc::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 126 · prototype

```
void FTextureShareCoreInterprocessObjectDesc::Initialize(const FTextureShareCoreObjectDesc & InCoreObjectDesc)
```

[Разбор связанной реализации](symbols-0914.md#sym-913434)

<a id="sym-913446"></a>

## FTextureShareCoreInterprocessObjectDesc::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 127 · prototype

```
void FTextureShareCoreInterprocessObjectDesc::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913435)

<a id="sym-913447"></a>

## FTextureShareCoreInterprocessObjectDesc::GetDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectDesc.h, строка 128 · prototype

```
bool FTextureShareCoreInterprocessObjectDesc::GetDesc(FTextureShareCoreObjectDesc & OutDesc) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913436)

<a id="sym-913448"></a>

## FTextureShareCoreInterprocessObjectSync::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.cpp, строка 8 · function

```
void FTextureShareCoreInterprocessObjectSync::Release()
```

AST · строки 8–16

```
10 Вызывает SyncSettings.Release()
11 Вызывает SyncState.Release()
13 Вызывает LastAccessTime.Empty()
15 Записывает в bProcessStuck значение false
```

<a id="sym-913449"></a>

## FTextureShareCoreInterprocessObjectSync::GetDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.cpp, строка 18 · function

```
bool FTextureShareCoreInterprocessObjectSync::GetDesc(FTextureShareCoreObjectDesc & OutDesc) const
```

AST · строки 18–35

```
20 Если (IsEnabled())
23   Записывает в OutDesc.Sync.LastAccessTime значение LastAccessTime.Time
26   Записывает в OutDesc.Sync.SyncStepSettings значение SyncSettings.GetData()
29   Вызывает SyncState.Read(OutDesc.Sync.SyncState)
31   Возвращает true
34 Возвращает false
```

<a id="sym-913450"></a>

## FTextureShareCoreInterprocessObjectSync::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 28 · prototype

```
void FTextureShareCoreInterprocessObjectSync::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913448)

<a id="sym-913451"></a>

## FTextureShareCoreInterprocessObjectSync::GetDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 29 · prototype

```
bool FTextureShareCoreInterprocessObjectSync::GetDesc(FTextureShareCoreObjectDesc & OutDesc) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913449)

<a id="sym-913452"></a>

## FTextureShareCoreInterprocessObjectSync::UpdateLastAccessTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 37 · function

```
void FTextureShareCoreInterprocessObjectSync::UpdateLastAccessTime()
```

AST · строки 37–43

```
39 Вызывает LastAccessTime.Update()
42 Записывает в bProcessStuck значение false
```

<a id="sym-913453"></a>

## FTextureShareCoreInterprocessObjectSync::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 45 · function

```
bool FTextureShareCoreInterprocessObjectSync::IsEnabled() const
```

AST · строки 45–53

```
47 Если (LastAccessTime.IsEmpty() || bProcessStuck || SyncSettings.IsProcessLost(LastAccessTime.GetElapsedMilisecond()))
49   Возвращает false
52 Возвращает true
```

<a id="sym-913454"></a>

## FTextureShareCoreInterprocessObjectSync::GetBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 59 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSync::GetBarrierState(const FTextureShareCoreInterprocessObjectSync & InObjectSync) const
```

AST · строки 59–87

```
61 Объявляет — const ETextureShareSyncStep InStep = InObjectSync.SyncState.Step;
62 Объявляет — const ETextureShareSyncState InState = InObjectSync.SyncState.State;
64 Выбор ветви — switch (SyncState.Step)
66   Ветка ETextureShareSyncStep::Undefined
67   Ветка ETextureShareSyncStep::InterprocessConnection
69     Выходит из ближайшего цикла или switch — break;
71   Ветка default
73     Если (!SyncSettings.IsStepEnabled(InStep))
76       Возвращает ETextureShareInterprocessObjectSyncBarrierState::UnusedSyncStep
79     Если (!InObjectSync.SyncSettings.IsStepEnabled(SyncState.Step))
82       Возвращает ETextureShareInterprocessObjectSyncBarrierState::Wait
86 Возвращает SyncState.GetBarrierState(InObjectSync.SyncState)
```

<a id="sym-913455"></a>

## FTextureShareCoreInterprocessObjectSync::MarkProcessStuck

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 89 · function

```
void FTextureShareCoreInterprocessObjectSync::MarkProcessStuck()
```

Выполняет присваивание bProcessStuck из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–94

```
93 Записывает в bProcessStuck значение true
```

<a id="sym-913456"></a>

## FTextureShareCoreInterprocessObjectSync::BeginSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 96 · function

```
bool FTextureShareCoreInterprocessObjectSync::BeginSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass,const ETextureShareSyncStep InNextSyncStep)
```

AST · строки 96–100

```
98 Вызывает UpdateLastAccessTime()
99 Возвращает SyncState.BeginSyncBarrier(InSyncStep, InSyncPass, InNextSyncStep)
```

<a id="sym-913457"></a>

## FTextureShareCoreInterprocessObjectSync::AcceptSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 102 · function

```
bool FTextureShareCoreInterprocessObjectSync::AcceptSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 102–106

```
104 Вызывает UpdateLastAccessTime()
105 Возвращает SyncState.AcceptSyncBarrier(InSyncStep, InSyncPass)
```

<a id="sym-913458"></a>

## FTextureShareCoreInterprocessObjectSync::IsBarrierCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 108 · function

```
bool FTextureShareCoreInterprocessObjectSync::IsBarrierCompleted(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass) const
```

AST · строки 108–126

```
110 Если (SyncState.Step == InSyncStep)
112   Выбор ветви — switch (InSyncPass)
114     Ветка ETextureShareSyncPass::Enter
115       Возвращает SyncState.State == ETextureShareSyncState::EnterCompleted
117     Ветка ETextureShareSyncPass::Exit
118       Возвращает SyncState.State == ETextureShareSyncState::ExitCompleted
120     Ветка default
121       Выходит из ближайшего цикла или switch — break;
125 Возвращает false
```

<a id="sym-913459"></a>

## FTextureShareCoreInterprocessObjectSync::ResetSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 128 · function

```
void FTextureShareCoreInterprocessObjectSync::ResetSync()
```

AST · строки 128–132

```
130 Вызывает UpdateLastAccessTime()
131 Вызывает SyncState.ResetSync()
```

<a id="sym-913460"></a>

## FTextureShareCoreInterprocessObjectSync::GetSyncState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 134 · function

```
const FTextureShareCoreInterprocessObjectSyncState & FTextureShareCoreInterprocessObjectSync::GetSyncState() const
```

Границы Ctags · строки 134–137

```
136 Возвращает SyncState
```

<a id="sym-913461"></a>

## FTextureShareCoreInterprocessObjectSync::GetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSync.h, строка 139 · function

```
const FTextureShareCoreInterprocessObjectSyncSettings & FTextureShareCoreInterprocessObjectSync::GetSyncSettings() const
```

Границы Ctags · строки 139–142

```
141 Возвращает SyncSettings
```

<a id="sym-913462"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::UpdateInterprocessObjectSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.cpp, строка 8 · function

```
void FTextureShareCoreInterprocessObjectSyncSettings::UpdateInterprocessObjectSyncSettings(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareCoreSyncSettings & InSyncSettings)
```

AST · строки 8–19

```
11 Вызывает AllowedProcessNames.Initialize(InSyncSettings.FrameConnectionSettings.AllowedProcessNames)
12 Вызывает BannedProcessNames.Initialize(InSyncSettings.FrameConnectionSettings.BannedProcessNames)
15 Записывает в ProcessLostStatusTimeOut значение InSyncSettings.TimeoutSettings.ProcessLostStatusTimeOut
18 Записывает в Data значение InObjectDesc.Sync.SyncStepSettings
```

<a id="sym-913463"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.cpp, строка 21 · function

```
void FTextureShareCoreInterprocessObjectSyncSettings::Release()
```

AST · строки 21–26

```
23 Вызывает FPlatformMemory::Memset(&Data, 0, sizeof(Data))
25 Записывает в ProcessLostStatusTimeOut значение 0
```

<a id="sym-913464"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::UpdateInterprocessObjectSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 26 · prototype

```
void FTextureShareCoreInterprocessObjectSyncSettings::UpdateInterprocessObjectSyncSettings(const struct FTextureShareCoreObjectDesc & InObjectDesc,const struct FTextureShareCoreSyncSettings & InSyncSettings)
```

[Разбор связанной реализации](symbols-0914.md#sym-913462)

<a id="sym-913465"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 27 · prototype

```
void FTextureShareCoreInterprocessObjectSyncSettings::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913463)

<a id="sym-913466"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::IsStepEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 30 · function

```
bool FTextureShareCoreInterprocessObjectSyncSettings::IsStepEnabled(const ETextureShareSyncStep InStep) const
```

AST · строки 30–45

```
32 Если (InStep == ETextureShareSyncStep::InterprocessConnection)
34   Возвращает true
37 Объявляет — const uint8 BitIndex = (uint8)InStep;
39 Если (BitIndex >= 0 && BitIndex < 64)
41   Возвращает (Data & (1ULL << BitIndex)) != 0
44 Возвращает false
```

<a id="sym-913467"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::IsProcessLost

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 47 · function

```
bool FTextureShareCoreInterprocessObjectSyncSettings::IsProcessLost(const uint32 InElapsedMilisecond) const
```

AST · строки 47–61

```
52 Если (ProcessLostStatusTimeOut)
54   Если (InElapsedMilisecond > static_cast<uint32>(ProcessLostStatusTimeOut))
56     Возвращает true
60 Возвращает false
```

<a id="sym-913468"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::IsShouldBeConnected

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 64 · function

```
bool FTextureShareCoreInterprocessObjectSyncSettings::IsShouldBeConnected(const FTextureShareCoreStringHash & LocalProcessName,const FTextureShareCoreStringHash & RemoteProcessName,const FTextureShareCoreInterprocessObjectSyncSettings & RemoteProcessSyncSettings) const
```

AST · строки 64–68

```
66 Возвращает RemoteProcessSyncSettings.IsProcessNameShouldBeConnected(LocalProcessName.Hash) && IsProcessNameShouldBeConnected(RemoteProcessName.Hash)
```

<a id="sym-913469"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 70 · function

```
uint64 FTextureShareCoreInterprocessObjectSyncSettings::GetData() const
```

AST · строки 70–73

```
72 Возвращает Data
```

<a id="sym-913470"></a>

## FTextureShareCoreInterprocessObjectSyncSettings::IsProcessNameShouldBeConnected

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncSettings.h, строка 76 · function

```
bool FTextureShareCoreInterprocessObjectSyncSettings::IsProcessNameShouldBeConnected(const FTextureShareCoreSMD5Hash & InProcessName) const
```

AST · строки 76–98

```
78 Объявляет — const bool bUseAllowList = AllowedProcessNames.IsEmpty() == false;
79 Объявляет — const bool bUseBanList = BannedProcessNames.IsEmpty() == false;
81 Если (bUseAllowList || bUseBanList)
83   Объявляет — const bool bAllowListResult = AllowedProcessNames.Find(InProcessName) != INDEX_NONE;
84   Объявляет — const bool bBanListResult = BannedProcessNames.Find(InProcessName) != INDEX_NONE;
86   Если (bUseAllowList && !bAllowListResult)
88     Возвращает false
91   Если (bUseBanList && bBanListResult)
93     Возвращает false
97 Возвращает true
```

<a id="sym-913471"></a>

## FTextureShareCoreInterprocessObjectSyncState::HandleBarrierStateResult

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 14 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::HandleBarrierStateResult(const FTextureShareCoreInterprocessObjectSyncState & InSync,const ETextureShareInterprocessObjectSyncBarrierState InBarrierState) const
```

AST · строки 14–31

```
16 Выбор ветви — switch (InBarrierState)
18   Ветка ETextureShareInterprocessObjectSyncBarrierState::Accept
19   Ветка ETextureShareInterprocessObjectSyncBarrierState::AcceptConnection
20   Ветка ETextureShareInterprocessObjectSyncBarrierState::Wait
21   Ветка ETextureShareInterprocessObjectSyncBarrierState::WaitConnection
22     Выходит из ближайшего цикла или switch — break;
24   Ветка default
26     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("\t\tBarrierState=%s : %s ask from %s"), GetTEXT(InBarrierState), *ToString(InSync), *ToString(*this))
27     Выходит из ближайшего цикла или switch — break;
30 Возвращает InBarrierState
```

<a id="sym-913472"></a>

## FTextureShareCoreInterprocessObjectSyncState::HandleLogicBroken

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 34 · function

```
bool FTextureShareCoreInterprocessObjectSyncState::HandleLogicBroken()
```

AST · строки 34–40

```
37 Вызывает Release()
39 Возвращает false
```

<a id="sym-913473"></a>

## FTextureShareCoreInterprocessObjectSyncState::FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_Enter

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 42 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_Enter(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

Границы Ctags · строки 42–69

```
46 Выбор ветви — switch (State)
48   Ветка ETextureShareSyncState::ExitCompleted
49   Ветка ETextureShareSyncState::Completed
50     Если (InSync.Step != Step)
52       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::WaitConnection)
54     Выходит из ближайшего цикла или switch — break;
56   Ветка ETextureShareSyncState::Enter
57   Ветка ETextureShareSyncState::EnterCompleted
58     Если (InSync.Step == Step)
60       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::AcceptConnection)
62     Выходит из ближайшего цикла или switch — break;
64   Ветка default
65     Выходит из ближайшего цикла или switch — break;
68 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913474"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_EnterCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 71 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_EnterCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 71–97

```
75 Выбор ветви — switch (State)
77   Ветка ETextureShareSyncState::Enter
78     Если (InSync.Step == Step)
80       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::WaitConnection)
82     Выходит из ближайшего цикла или switch — break;
84   Ветка ETextureShareSyncState::EnterCompleted
85   Ветка ETextureShareSyncState::Exit
86     Если (InSync.Step == Step)
88       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::AcceptConnection)
90     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93     Выходит из ближайшего цикла или switch — break;
96 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913475"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 99 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 99–112

```
101 Вызывает check(InSync.Step == ETextureShareSyncStep::InterprocessConnection)
103 Выбор ветви — switch (InSync.State)
105   Ветка ETextureShareSyncState::Enter
105     Возвращает GetConnectionBarrierState_Enter(InSync)
106   Ветка ETextureShareSyncState::EnterCompleted
106     Возвращает GetConnectionBarrierState_EnterCompleted(InSync)
107   Ветка default
108     Выходит из ближайшего цикла или switch — break;
111 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::InvalidLogic)
```

<a id="sym-913476"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Enter

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 114 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Enter(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 114–140

```
117 Выбор ветви — switch (State)
119   Ветка ETextureShareSyncState::ExitCompleted
120   Ветка ETextureShareSyncState::Completed
121     Если (InSync.Step != Step)
123       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Wait)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка ETextureShareSyncState::Enter
128   Ветка ETextureShareSyncState::EnterCompleted
129     Если (InSync.Step == Step)
131       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
133     Выходит из ближайшего цикла или switch — break;
135   Ветка default
136     Выходит из ближайшего цикла или switch — break;
139 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913477"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_EnterCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 142 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_EnterCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 142–173

```
145 Если (InSync.Step > Step)
148   Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
151 Выбор ветви — switch (State)
153   Ветка ETextureShareSyncState::Enter
154     Если (InSync.Step == Step)
156       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Wait)
158     Выходит из ближайшего цикла или switch — break;
160   Ветка ETextureShareSyncState::EnterCompleted
161   Ветка ETextureShareSyncState::Exit
162     Если (InSync.Step == Step)
164       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
166     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169     Выходит из ближайшего цикла или switch — break;
172 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913478"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Exit

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 175 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Exit(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 175–201

```
178 Выбор ветви — switch (State)
180   Ветка ETextureShareSyncState::Enter
181   Ветка ETextureShareSyncState::EnterCompleted
182     Если (InSync.Step == Step)
184       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Wait)
186     Выходит из ближайшего цикла или switch — break;
188   Ветка ETextureShareSyncState::Exit
189   Ветка ETextureShareSyncState::ExitCompleted
190     Если (InSync.Step == Step)
192       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
194     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Выходит из ближайшего цикла или switch — break;
200 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913479"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_ExitCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 203 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_ExitCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 203–237

```
206 Выбор ветви — switch (State)
208   Ветка ETextureShareSyncState::Enter
209     Если (Step > InSync.Step)
212       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
214     Выходит из ближайшего цикла или switch — break;
216   Ветка ETextureShareSyncState::EnterCompleted
217   Ветка ETextureShareSyncState::Exit
218     Если (InSync.Step == Step)
220       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Wait)
222     Выходит из ближайшего цикла или switch — break;
224   Ветка ETextureShareSyncState::ExitCompleted
225   Ветка ETextureShareSyncState::Completed
226     Если (InSync.Step == Step)
228       Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::Accept)
230     Выходит из ближайшего цикла или switch — break;
232   Ветка default
233     Выходит из ближайшего цикла или switch — break;
236 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost)
```

<a id="sym-913480"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 239 · function

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

AST · строки 239–276

```
241 Если (Step == ETextureShareSyncStep::Undefined)
243   Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::WaitConnection)
246 Если (State == ETextureShareSyncState::Undefined)
248   Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::InvalidLogic)
251 Если (InSync.Step == ETextureShareSyncStep::InterprocessConnection)
253   Выбор ветви — switch (InSync.State)
255     Ветка ETextureShareSyncState::Enter
256     Ветка ETextureShareSyncState::EnterCompleted
257       Возвращает GetConnectionBarrierState(InSync)
259     Ветка default
260       Выходит из ближайшего цикла или switch — break;
265 Выбор ветви — switch (InSync.State)
267   Ветка ETextureShareSyncState::Enter
267     Возвращает GetBarrierState_Enter(InSync)
268   Ветка ETextureShareSyncState::EnterCompleted
268     Возвращает GetBarrierState_EnterCompleted(InSync)
269   Ветка ETextureShareSyncState::Exit
269     Возвращает GetBarrierState_Exit(InSync)
270   Ветка ETextureShareSyncState::ExitCompleted
270     Возвращает GetBarrierState_ExitCompleted(InSync)
271   Ветка default
272     Выходит из ближайшего цикла или switch — break;
275 Возвращает HandleBarrierStateResult(InSync, ETextureShareInterprocessObjectSyncBarrierState::InvalidLogic)
```

<a id="sym-913481"></a>

## FTextureShareCoreInterprocessObjectSyncState::BeginSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 278 · function

```
bool FTextureShareCoreInterprocessObjectSyncState::BeginSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass,const ETextureShareSyncStep InNextSyncStep)
```

AST · строки 278–326

```
280 Выбор ветви — switch (State)
282   Ветка ETextureShareSyncState::Undefined
284     Если (InSyncStep != ETextureShareSyncStep::InterprocessConnection || InSyncPass != ETextureShareSyncPass::Enter)
286       Возвращает HandleLogicBroken()
290     Записывает в State значение ETextureShareSyncState::Enter
291     Выходит из ближайшего цикла или switch — break;
293   Ветка ETextureShareSyncState::Completed
295     Если (InSyncPass != ETextureShareSyncPass::Enter)
297       Возвращает HandleLogicBroken()
301     Записывает в State значение ETextureShareSyncState::Enter
302     Выходит из ближайшего цикла или switch — break;
304   Ветка ETextureShareSyncState::EnterCompleted
305     Если (InSyncPass != ETextureShareSyncPass::Exit || Step != InSyncStep)
307       Возвращает HandleLogicBroken()
311     Записывает в State значение ETextureShareSyncState::Exit
312     Выходит из ближайшего цикла или switch — break;
314   Ветка default
315     Возвращает HandleLogicBroken()
316 Операция — ;
318 Если (InSyncStep != Step || NextStep != InNextSyncStep)
320   Записывает в PrevStep значение Step
321   Записывает в Step значение InSyncStep
322   Записывает в NextStep значение InNextSyncStep
325 Возвращает true
```

<a id="sym-913482"></a>

## FTextureShareCoreInterprocessObjectSyncState::AcceptSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 328 · function

```
bool FTextureShareCoreInterprocessObjectSyncState::AcceptSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 328–367

```
330 Если (InSyncStep == Step)
332   Выбор ветви — switch (InSyncPass)
334     Ветка ETextureShareSyncPass::Enter
335       Если (State == ETextureShareSyncState::Enter)
337         Записывает в State значение ETextureShareSyncState::EnterCompleted
339         Возвращает true
341       Выходит из ближайшего цикла или switch — break;
343     Ветка ETextureShareSyncPass::Exit
344       Если (State == ETextureShareSyncState::Exit)
346         Записывает в State значение ETextureShareSyncState::ExitCompleted
348         Возвращает true
350       Выходит из ближайшего цикла или switch — break;
352     Ветка ETextureShareSyncPass::Complete
353       Если (State == ETextureShareSyncState::ExitCompleted)
355         Записывает в State значение ETextureShareSyncState::Completed
357         Возвращает true
359       Выходит из ближайшего цикла или switch — break;
361     Ветка default
362       Выходит из ближайшего цикла или switch — break;
366 Возвращает HandleLogicBroken()
```

<a id="sym-913483"></a>

## FTextureShareCoreInterprocessObjectSyncState::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 370 · function

```
void FTextureShareCoreInterprocessObjectSyncState::Read(FTextureShareCoreObjectSyncState & OutSyncState) const
```

AST · строки 370–376

```
372 Записывает в OutSyncState.State значение State
373 Записывает в OutSyncState.Step значение Step
374 Записывает в OutSyncState.NextStep значение NextStep
375 Записывает в OutSyncState.PrevStep значение PrevStep
```

<a id="sym-913484"></a>

## FTextureShareCoreInterprocessObjectSyncState::ResetSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 378 · function

```
void FTextureShareCoreInterprocessObjectSyncState::ResetSync()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает Release()
```

<a id="sym-913485"></a>

## FTextureShareCoreInterprocessObjectSyncState::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 384 · function

```
void FTextureShareCoreInterprocessObjectSyncState::Initialize()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает Release()
```

<a id="sym-913486"></a>

## FTextureShareCoreInterprocessObjectSyncState::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.cpp, строка 389 · function

```
void FTextureShareCoreInterprocessObjectSyncState::Release()
```

AST · строки 389–396

```
391 Записывает в Step значение ETextureShareSyncStep::Undefined
392 Записывает в State значение ETextureShareSyncState::Undefined
394 Записывает в NextStep значение ETextureShareSyncStep::Undefined
395 Записывает в PrevStep значение ETextureShareSyncStep::Undefined
```

<a id="sym-913487"></a>

## FTextureShareCoreInterprocessObjectSyncState::BeginSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 27 · prototype

```
bool FTextureShareCoreInterprocessObjectSyncState::BeginSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass,const ETextureShareSyncStep InNextSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913481)

Комментарий исходника

```
Enter barrier
```

<a id="sym-913488"></a>

## FTextureShareCoreInterprocessObjectSyncState::AcceptSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 30 · prototype

```
bool FTextureShareCoreInterprocessObjectSyncState::AcceptSyncBarrier(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913482)

Комментарий исходника

```
Accept barrier (Called agter BeginSyncBarrier)
```

<a id="sym-913489"></a>

## FTextureShareCoreInterprocessObjectSyncState::ResetSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 33 · prototype

```
void FTextureShareCoreInterprocessObjectSyncState::ResetSync()
```

[Разбор связанной реализации](symbols-0914.md#sym-913484)

Комментарий исходника

```
Whe error or sync is lost
```

<a id="sym-913490"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 36 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913480)

Комментарий исходника

```
Return barrier state
```

<a id="sym-913491"></a>

## FTextureShareCoreInterprocessObjectSyncState::Read

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 39 · prototype

```
void FTextureShareCoreInterprocessObjectSyncState::Read(FTextureShareCoreObjectSyncState & OutSyncState) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913483)

Комментарий исходника

```
Export barrier state from compressed POD to UE struct
```

<a id="sym-913492"></a>

## FTextureShareCoreInterprocessObjectSyncState::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 42 · prototype

```
void FTextureShareCoreInterprocessObjectSyncState::Initialize()
```

[Разбор связанной реализации](symbols-0914.md#sym-913485)

<a id="sym-913493"></a>

## FTextureShareCoreInterprocessObjectSyncState::Release

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 43 · prototype

```
void FTextureShareCoreInterprocessObjectSyncState::Release()
```

[Разбор связанной реализации](symbols-0914.md#sym-913486)

<a id="sym-913494"></a>

## FTextureShareCoreInterprocessObjectSyncState::HandleLogicBroken

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 46 · prototype

```
bool FTextureShareCoreInterprocessObjectSyncState::HandleLogicBroken()
```

[Разбор связанной реализации](symbols-0914.md#sym-913472)

<a id="sym-913495"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 48 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913475)

<a id="sym-913496"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_Enter

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 49 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_Enter(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-0914.md#sym-913475)

<a id="sym-913497"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_EnterCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 50 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetConnectionBarrierState_EnterCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913474)

<a id="sym-913498"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Enter

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 52 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Enter(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913476)

<a id="sym-913499"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_EnterCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 53 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_EnterCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913477)

<a id="sym-913500"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Exit

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 54 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_Exit(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913478)

<a id="sym-913501"></a>

## FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_ExitCompleted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 55 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::GetBarrierState_ExitCompleted(const FTextureShareCoreInterprocessObjectSyncState & InSync) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913479)

<a id="sym-913502"></a>

## FTextureShareCoreInterprocessObjectSyncState::HandleBarrierStateResult

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/Containers/TextureShareCoreInterprocessObjectSyncState.h, строка 57 · prototype

```
ETextureShareInterprocessObjectSyncBarrierState FTextureShareCoreInterprocessObjectSyncState::HandleBarrierStateResult(const FTextureShareCoreInterprocessObjectSyncState & InSync,const ETextureShareInterprocessObjectSyncBarrierState InBarrierState) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913471)

<a id="sym-913503"></a>

## UE::TextureShareCore::InterprocessEvent::CreateNamedInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 16 · function

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> UE::TextureShareCore::InterprocessEvent::CreateNamedInterprocessEvent(const FString & EventName,const bool bOpenExistEvent,const void * InSecurityAttributes)
```

AST · строки 16–46

```
18 Объявляет — const FString GlobalEventName = FString::Printf(TEXT("Global\\%s"), *EventName);
20 Объявляет — HANDLE EventHandle = NULL;
22 Если (bOpenExistEvent)
24   Объявляет — const DWORD AccessRights = EVENT_ALL_ACCESS | EVENT_MODIFY_STATE;
25   Записывает в EventHandle значение OpenEventA(AccessRights, false, TCHAR_TO_ANSI(*GlobalEventName))
26   Если (NULL == EventHandle)
28     Вызывает UE_LOGF(LogTextureShareCore, Warning, "OpenEvent(AccessRights=0x%08x, bInherit=false, Name='%ls') failed with LastError = %d", AccessRights, *EventName, GetLastError())
30     Возвращает nullptr
33 Иначе
36   Записывает в EventHandle значение CreateEventA((SECURITY_ATTRIBUTES*)InSecurityAttributes, true, false, TCHAR_TO_ANSI(*GlobalEventName))
37   Если (NULL == EventHandle)
39     Вызывает UE_LOGF(LogTextureShareCore, Warning, "CreateEvent(NULL, bInherit=false, Name='%ls') failed with LastError = %d", *EventName, GetLastError())
41     Возвращает nullptr
45 Возвращает MakeShared<FTextureShareCoreInterprocessEventWin, ESPMode::ThreadSafe>(EventHandle)
```

<a id="sym-913504"></a>

## UE::TextureShareCore::InterprocessEvent::WaitForSingleInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 48 · function

```
DWORD UE::TextureShareCore::InterprocessEvent::WaitForSingleInterprocessEvent(const HANDLE EventHandle,DWORD dwMilliseconds)
```

Возвращает результат WaitForSingleObject с аргументами EventHandle, dwMilliseconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает WaitForSingleObject(EventHandle, dwMilliseconds)
```

<a id="sym-913505"></a>

## UE::TextureShareCore::InterprocessEvent::SetInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 53 · function

```
bool UE::TextureShareCore::InterprocessEvent::SetInterprocessEvent(const HANDLE EventHandle)
```

Возвращает результат SetEvent с аргументами EventHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SetEvent(EventHandle)
```

<a id="sym-913506"></a>

## UE::TextureShareCore::InterprocessEvent::ResetInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 58 · function

```
bool UE::TextureShareCore::InterprocessEvent::ResetInterprocessEvent(const HANDLE EventHandle)
```

Возвращает результат ResetEvent с аргументами EventHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ResetEvent(EventHandle)
```

<a id="sym-913507"></a>

## UE::TextureShareCore::InterprocessEvent::CloseInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 63 · function

```
bool UE::TextureShareCore::InterprocessEvent::CloseInterprocessEvent(const HANDLE EventHandle)
```

Возвращает результат CloseHandle с аргументами EventHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает CloseHandle(EventHandle)
```

<a id="sym-913508"></a>

## FTextureShareCoreInterprocessEventWin::ReleaseEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 75 · function

```
void FTextureShareCoreInterprocessEventWin::ReleaseEvent()
```

AST · строки 75–81

```
77 Если (Event != nullptr)
79   Вызывает CloseInterprocessEvent(Event)
```

<a id="sym-913509"></a>

## FTextureShareCoreInterprocessEventWin::Trigger

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 83 · function

```
void FTextureShareCoreInterprocessEventWin::Trigger()
```

AST · строки 83–89

```
85 Вызывает TriggerForStats()
87 Вызывает check(Event)
88 Вызывает SetInterprocessEvent(Event)
```

<a id="sym-913510"></a>

## FTextureShareCoreInterprocessEventWin::Reset

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 91 · function

```
void FTextureShareCoreInterprocessEventWin::Reset()
```

AST · строки 91–97

```
93 Вызывает ResetForStats()
95 Вызывает check(Event)
96 Вызывает ResetInterprocessEvent(Event)
```

<a id="sym-913511"></a>

## FTextureShareCoreInterprocessEventWin::Wait

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 99 · function

```
bool FTextureShareCoreInterprocessEventWin::Wait(uint32 MaxMillisecondsToWait,const bool bIgnoreThreadIdleStats)
```

AST · строки 99–126

```
101 Вызывает check(Event)
103 Вызывает WaitForStats()
105 Ветка препроцессора — #if !TEXTURESHARECORE_SDK
106   Вызывает CSV_SCOPED_WAIT(MaxMillisecondsToWait)
107   Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle Scope(bIgnoreThreadIdleStats);
110 Если (!MaxMillisecondsToWait)
112   Если (WaitForSingleInterprocessEvent(Event, INFINITE) == WAIT_OBJECT_0)
114     Возвращает true
117 Иначе
119   Если (WaitForSingleInterprocessEvent(Event, MaxMillisecondsToWait) == WAIT_OBJECT_0)
121     Возвращает true
125 Возвращает false
```

<a id="sym-913512"></a>

## FTextureShareCoreInterprocessEventWin::CreateInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 129 · function

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCoreInterprocessEventWin::CreateInterprocessEvent(const FGuid & InEventGuid,const void * InSecurityAttributes)
```

AST · строки 129–133

```
131 Объявляет — FString EventName = InEventGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces);
132 Возвращает CreateNamedInterprocessEvent(EventName, false, InSecurityAttributes)
```

<a id="sym-913513"></a>

## FTextureShareCoreInterprocessEventWin::OpenInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.cpp, строка 135 · function

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCoreInterprocessEventWin::OpenInterprocessEvent(const FGuid & InEventGuid,const void * InSecurityAttributes)
```

AST · строки 135–139

```
137 Объявляет — FString EventName = InEventGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces);
138 Возвращает CreateNamedInterprocessEvent(EventName, true, InSecurityAttributes)
```

<a id="sym-913514"></a>

## FTextureShareCoreInterprocessEventWin::FTextureShareCoreInterprocessEventWin

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 14 · function

```
FTextureShareCoreInterprocessEventWin::FTextureShareCoreInterprocessEventWin(Windows::HANDLE InEvent)
```

AST · строки 14–16

```
15 Инициализирует — : Event(InEvent)
16 Пустое тело функции.
```

<a id="sym-913515"></a>

## FTextureShareCoreInterprocessEventWin::~FTextureShareCoreInterprocessEventWin

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 18 · function

```
FTextureShareCoreInterprocessEventWin::~FTextureShareCoreInterprocessEventWin()
```

Передаёт управление ReleaseEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ReleaseEvent()
```

<a id="sym-913516"></a>

## FTextureShareCoreInterprocessEventWin::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 24 · function

```
bool FTextureShareCoreInterprocessEventWin::Create(bool bIsManualReset=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-913517"></a>

## FTextureShareCoreInterprocessEventWin::Trigger

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 29 · prototype

```
void FTextureShareCoreInterprocessEventWin::Trigger()
```

[Разбор связанной реализации](symbols-0914.md#sym-913509)

<a id="sym-913518"></a>

## FTextureShareCoreInterprocessEventWin::Reset

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 30 · prototype

```
void FTextureShareCoreInterprocessEventWin::Reset()
```

[Разбор связанной реализации](symbols-0914.md#sym-913510)

<a id="sym-913519"></a>

## FTextureShareCoreInterprocessEventWin::Wait

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 31 · prototype

```
bool FTextureShareCoreInterprocessEventWin::Wait(uint32 MaxMillisecondsToWait,const bool bIgnoreThreadIdleStats=false)
```

[Разбор связанной реализации](symbols-0914.md#sym-913511)

<a id="sym-913520"></a>

## FTextureShareCoreInterprocessEventWin::IsManualReset

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 32 · function

```
bool FTextureShareCoreInterprocessEventWin::IsManualReset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-913521"></a>

## FTextureShareCoreInterprocessEventWin::GetEventHandle

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 38 · function

```
Windows::HANDLE FTextureShareCoreInterprocessEventWin::GetEventHandle() const
```

AST · строки 38–41

```
40 Возвращает Event
```

<a id="sym-913522"></a>

## FTextureShareCoreInterprocessEventWin::ReleaseEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 44 · prototype

```
void FTextureShareCoreInterprocessEventWin::ReleaseEvent()
```

[Разбор связанной реализации](symbols-0914.md#sym-913508)

<a id="sym-913523"></a>

## FTextureShareCoreInterprocessEventWin::CreateInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 47 · prototype

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCoreInterprocessEventWin::CreateInterprocessEvent(const FGuid & InEventGuid,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913512)

<a id="sym-913524"></a>

## FTextureShareCoreInterprocessEventWin::OpenInterprocessEvent

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessEvent.h, строка 48 · prototype

```
TSharedPtr<FEvent,ESPMode::ThreadSafe> FTextureShareCoreInterprocessEventWin::OpenInterprocessEvent(const FGuid & InEventGuid,const void * InSecurityAttributes)
```

[Разбор связанной реализации](symbols-0914.md#sym-913513)

<a id="sym-913525"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessHelpers.h, строка 11 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareInterprocessObjectSyncBarrierState InBarrierState)
```

AST · строки 11–31

```
13 Выбор ветви — switch (InBarrierState)
15   Ветка ETextureShareInterprocessObjectSyncBarrierState::Undefined
15     Возвращает TEXT("Undefined")
16   Ветка ETextureShareInterprocessObjectSyncBarrierState::UnusedSyncStep
16     Возвращает TEXT("UnusedSyncStep")
18   Ветка ETextureShareInterprocessObjectSyncBarrierState::WaitConnection
18     Возвращает TEXT("WaitConnection")
19   Ветка ETextureShareInterprocessObjectSyncBarrierState::AcceptConnection
19     Возвращает TEXT("AcceptConnection")
21   Ветка ETextureShareInterprocessObjectSyncBarrierState::Wait
21     Возвращает TEXT("Wait")
22   Ветка ETextureShareInterprocessObjectSyncBarrierState::Accept
22     Возвращает TEXT("Accept")
24   Ветка ETextureShareInterprocessObjectSyncBarrierState::ObjectLost
24     Возвращает TEXT("ObjectLost")
25   Ветка ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost
25     Возвращает TEXT("FrameSyncLost")
27   Ветка ETextureShareInterprocessObjectSyncBarrierState::InvalidLogic
27     Возвращает TEXT("InvalidLogic")
30 Возвращает TEXT("Unknown")
```

<a id="sym-913526"></a>

## UE::TextureShareCore::GetTEXT

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessHelpers.h, строка 33 · function

```
auto UE::TextureShareCore::GetTEXT(const ETextureShareCoreInterprocessObjectFrameSyncState InSyncState)
```

AST · строки 33–52

```
35 Выбор ветви — switch (InSyncState)
37   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::Undefined
37     Возвращает TEXT("Undefined")
38   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameSyncLost
38     Возвращает TEXT("FrameSyncLost")
40   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::NewFrame
40     Возвращает TEXT("NewFrame")
41   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameConnected
41     Возвращает TEXT("FrameConnected")
42   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameBegin
42     Возвращает TEXT("FrameBegin")
43   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameEnd
43     Возвращает TEXT("FrameEnd")
45   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin
45     Возвращает TEXT("FrameProxyBegin")
46   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyEnd
46     Возвращает TEXT("FrameProxyEnd")
47   Ветка default
48     Выходит из ближайшего цикла или switch — break;
51 Возвращает TEXT("Unknown")
```

<a id="sym-913527"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessHelpers.h, строка 54 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreInterprocessObjectSyncState & InObjectSyncState)
```

AST · строки 54–57

```
56 Возвращает FString::Printf(TEXT("%s[%s]{%s < %s}"), GetTEXT(InObjectSyncState.Step), GetTEXT(InObjectSyncState.State), GetTEXT(InObjectSyncState.NextStep), GetTEXT(InObjectSyncState.PrevStep))
```

<a id="sym-913528"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessHelpers.h, строка 59 · function

```
FString UE::TextureShareCore::ToString(const FTextureShareCoreInterprocessObject & InObject)
```

AST · строки 59–62

```
61 Возвращает FString::Printf(TEXT("%s(%s)"), *InObject.Desc.ProcessName.ToString(), *ToString(InObject.Sync.GetSyncState()))
```

<a id="sym-913529"></a>

## UE::TextureShareCore::ToString

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessHelpers.h, строка 64 · function

```
FString UE::TextureShareCore::ToString(const TArray<FTextureShareCoreInterprocessObject * > & InObjects)
```

AST · строки 64–78

```
66 Объявляет — FString Result;
67 Перебор — for (const FTextureShareCoreInterprocessObject* It : InObjects)
69   Если (!Result.IsEmpty())
71     Обновляет Result операцией += с TEXT(", ")
74   Обновляет Result операцией += с ToString(*It)
77 Возвращает Result
```

<a id="sym-913530"></a>

## FTextureShareCoreInterprocessMemoryRegion::FTextureShareCoreInterprocessMemoryRegion

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 14 · function

```
FTextureShareCoreInterprocessMemoryRegion::FTextureShareCoreInterprocessMemoryRegion(const FString & InSharedMemoryRegionName)
```

AST · строки 14–16

```
15 Инициализирует — : SharedMemoryRegionName(InSharedMemoryRegionName)
16 Пустое тело функции.
```

<a id="sym-913531"></a>

## FTextureShareCoreInterprocessMemoryRegion::~FTextureShareCoreInterprocessMemoryRegion

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 18 · function

```
FTextureShareCoreInterprocessMemoryRegion::~FTextureShareCoreInterprocessMemoryRegion()
```

Передаёт управление ReleaseInterprocessObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ReleaseInterprocessObjects()
```

<a id="sym-913532"></a>

## FTextureShareCoreInterprocessMemoryRegion::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 23 · function

```
bool FTextureShareCoreInterprocessMemoryRegion::Initialize()
```

AST · строки 23–67

```
25 Если (PlatformMemoryRegion)
27   Возвращает false
30 Объявляет — uint32 AccessMode = FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write;
31 Объявляет — SIZE_T SharedMemorySize = sizeof(FTextureShareCoreInterprocessMemory);
33 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogHAL, ELogVerbosity::Error)
36 Объявляет — FPlatformMemory::FSharedMemoryRegion* SharedMemoryRegion = FPlatformMemory::MapNamedSharedMemoryRegion(*SharedMemoryRegionName, false, AccessMode, SharedMemorySize);
37 Если (SharedMemoryRegion)
39   Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Open exist shared memory region '%s'."), *SharedMemoryRegionName)
42   Записывает в PlatformMemoryRegion значение SharedMemoryRegion
44   Возвращает true
46 Иначе
49   Записывает в SharedMemoryRegion значение FPlatformMemory::MapNamedSharedMemoryRegion(*SharedMemoryRegionName, true, AccessMode, SharedMemorySize)
50   Если (SharedMemoryRegion)
52     Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Create new shared memory region '%s'. Memory cleared."), *SharedMemoryRegionName)
55     Вызывает check(SharedMemoryRegion->GetAddress())
56     Вызывает FMemory::Memzero(SharedMemoryRegion->GetAddress(), SharedMemoryRegion->GetSize())
58     Записывает в PlatformMemoryRegion значение SharedMemoryRegion
60     Возвращает true
64 Вызывает UE_TS_LOG(LogTextureShareCore, Error, TEXT("Failed to open shared memory area '%s'"), *SharedMemoryRegionName)
66 Возвращает false
```

<a id="sym-913533"></a>

## FTextureShareCoreInterprocessMemoryRegion::GetInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 69 · function

```
FTextureShareCoreInterprocessMemory * FTextureShareCoreInterprocessMemoryRegion::GetInterprocessMemory() const
```

AST · строки 69–77

```
71 Если (FPlatformMemory::FSharedMemoryRegion* SharedMemoryRegion = static_cast<FPlatformMemory::FSharedMemoryRegion*>(PlatformMemoryRegion))
73   Возвращает static_cast<FTextureShareCoreInterprocessMemory*>(SharedMemoryRegion->GetAddress())
76 Возвращает nullptr
```

<a id="sym-913534"></a>

## FTextureShareCoreInterprocessMemoryRegion::CleanupInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 79 · function

```
bool FTextureShareCoreInterprocessMemoryRegion::CleanupInterprocessObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–83

```
82 Возвращает false
```

<a id="sym-913535"></a>

## FTextureShareCoreInterprocessMemoryRegion::ReleaseInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.cpp, строка 85 · function

```
void FTextureShareCoreInterprocessMemoryRegion::ReleaseInterprocessObjects()
```

AST · строки 85–96

```
87 Если (FPlatformMemory::FSharedMemoryRegion* SharedMemoryRegion = static_cast<FPlatformMemory::FSharedMemoryRegion*>(PlatformMemoryRegion))
89   Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogHAL, ELogVerbosity::Error)
91   Вызывает UE_TS_LOG(LogTextureShareCore, Log, TEXT("Release shared memory area '%s'"), *SharedMemoryRegionName)
93   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(SharedMemoryRegion)
94   Записывает в SharedMemoryRegion значение nullptr
```

<a id="sym-913536"></a>

## FTextureShareCoreInterprocessMemoryRegion::FTextureShareCoreInterprocessMemoryRegion

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 12 · prototype

```
FTextureShareCoreInterprocessMemoryRegion::FTextureShareCoreInterprocessMemoryRegion(const FString & InSharedMemoryRegionName)
```

[Разбор связанной реализации](symbols-0914.md#sym-913530)

<a id="sym-913537"></a>

## FTextureShareCoreInterprocessMemoryRegion::~FTextureShareCoreInterprocessMemoryRegion

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 13 · prototype

```
FTextureShareCoreInterprocessMemoryRegion::~FTextureShareCoreInterprocessMemoryRegion()
```

[Разбор связанной реализации](symbols-0914.md#sym-913531)

<a id="sym-913538"></a>

## FTextureShareCoreInterprocessMemoryRegion::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 16 · prototype

```
bool FTextureShareCoreInterprocessMemoryRegion::Initialize()
```

[Разбор связанной реализации](symbols-0914.md#sym-913532)

Комментарий исходника

```
Initialize shared memory resources
```

<a id="sym-913539"></a>

## FTextureShareCoreInterprocessMemoryRegion::GetInterprocessMemory

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 18 · prototype

```
struct:FTextureShareCoreInterprocessMemory * FTextureShareCoreInterprocessMemoryRegion::GetInterprocessMemory() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913533)

<a id="sym-913540"></a>

## FTextureShareCoreInterprocessMemoryRegion::CleanupInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 21 · prototype

```
bool FTextureShareCoreInterprocessMemoryRegion::CleanupInterprocessObjects() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913534)

<a id="sym-913541"></a>

## FTextureShareCoreInterprocessMemoryRegion::ReleaseInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMemoryRegion.h, строка 22 · prototype

```
void FTextureShareCoreInterprocessMemoryRegion::ReleaseInterprocessObjects()
```

[Разбор связанной реализации](symbols-0914.md#sym-913535)

<a id="sym-913542"></a>

## FTextureShareCoreInterprocessMutex::~FTextureShareCoreInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.cpp, строка 10 · function

```
FTextureShareCoreInterprocessMutex::~FTextureShareCoreInterprocessMutex()
```

Передаёт управление ReleaseInterprocessMutex без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает ReleaseInterprocessMutex()
```

<a id="sym-913543"></a>

## FTextureShareCoreInterprocessMutex::ReleaseInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.cpp, строка 15 · function

```
void FTextureShareCoreInterprocessMutex::ReleaseInterprocessMutex()
```

AST · строки 15–28

```
17 Если (PlatformMutex)
19   Вызывает UnlockMutex()
21   Если (PlatformMutex)
23     Вызывает FWindowsPlatformProcess::DeleteInterprocessSynchObject(PlatformMutex)
25     Записывает в PlatformMutex значение nullptr
```

<a id="sym-913544"></a>

## FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.cpp, строка 30 · function

```
bool FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex(bool bInGlobalNameSpace,const FString & InMutexId)
```

AST · строки 30–59

```
32 Если (IsValid())
35   Возвращает false
38 Объявляет — const FString FullMutexName = bInGlobalNameSpace ? FString::Printf(TEXT("Global\\%s"), *InMutexId) : FString::Printf(TEXT("Local\\%s"), *InMutexId);
42 Объявляет — FPlatformProcess::FSemaphore* ProcessMutex = nullptr;
45 Если (bInGlobalNameSpace)
48   Записывает в PlatformMutex значение FPlatformProcess::NewInterprocessSynchObject(*FullMutexName, false)
52 Если (!PlatformMutex)
55   Записывает в PlatformMutex значение FPlatformProcess::NewInterprocessSynchObject(*FullMutexName, true)
58 Возвращает IsValid()
```

<a id="sym-913545"></a>

## FTextureShareCoreInterprocessMutex::LockMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.cpp, строка 61 · function

```
bool FTextureShareCoreInterprocessMutex::LockMutex(const uint32 InMaxMillisecondsToWait)
```

AST · строки 61–75

```
63 Если (!IsValid())
65   Возвращает false
70 Объявляет — const uint64 MaxNanosecondsToWait = InMaxMillisecondsToWait * 1000000ULL;
74 Возвращает PlatformMutex->TryLock(MaxNanosecondsToWait)
```

<a id="sym-913546"></a>

## FTextureShareCoreInterprocessMutex::UnlockMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.cpp, строка 77 · function

```
void FTextureShareCoreInterprocessMutex::UnlockMutex()
```

AST · строки 77–86

```
79 Если (IsValid())
83   Вызывает PlatformMutex->TryLock(0)
84   Вызывает PlatformMutex->Unlock()
```

<a id="sym-913547"></a>

## FTextureShareCoreInterprocessMutex::FTextureShareCoreInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 15 · function

```
FTextureShareCoreInterprocessMutex::FTextureShareCoreInterprocessMutex()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-913548"></a>

## FTextureShareCoreInterprocessMutex::~FTextureShareCoreInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 18 · prototype

```
FTextureShareCoreInterprocessMutex::~FTextureShareCoreInterprocessMutex()
```

[Разбор связанной реализации](symbols-0914.md#sym-913542)

<a id="sym-913549"></a>

## FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 23 · function

```
bool FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex(const FString & InMutexId)
```

Возвращает результат InitializeInterprocessMutex с аргументами /** bInGlobalNameSpace= */ true, InMutexId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает InitializeInterprocessMutex(/** bInGlobalNameSpace= */ true, InMutexId)
```

<a id="sym-913550"></a>

## FTextureShareCoreInterprocessMutex::Initialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 29 · function

```
bool FTextureShareCoreInterprocessMutex::Initialize()
```

AST · строки 29–34

```
31 Объявляет — const FString UniqueMutexName = FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensInBraces);
33 Возвращает InitializeInterprocessMutex(/** bInGlobalNameSpace= */ false, UniqueMutexName)
```

<a id="sym-913551"></a>

## FTextureShareCoreInterprocessMutex::LockMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 42 · prototype

```
bool FTextureShareCoreInterprocessMutex::LockMutex(const uint32 InMaxMillisecondsToWait)
```

[Разбор связанной реализации](symbols-0914.md#sym-913545)

Комментарий исходника

```
Tries to acquire and exclusive access for a specified amount of nanoseconds (also known as TryWait()).

@param InMaxMillisecondsToWait - milliseconds to wait for
@return false if was not able to lock within given time
```

<a id="sym-913552"></a>

## FTextureShareCoreInterprocessMutex::UnlockMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 45 · prototype

```
void FTextureShareCoreInterprocessMutex::UnlockMutex()
```

[Разбор связанной реализации](symbols-0914.md#sym-913546)

Комментарий исходника

```
Relinquishes an exclusive access (also known as Release())
```

<a id="sym-913553"></a>

## FTextureShareCoreInterprocessMutex::IsValid

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 48 · function

```
bool FTextureShareCoreInterprocessMutex::IsValid() const
```

Результат определяет оператор != для левого операнда PlatformMutex и правого операнда nullptr.

AST · строки 48–51

```
50 Возвращает PlatformMutex != nullptr
```

<a id="sym-913554"></a>

## FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 55 · prototype

```
bool FTextureShareCoreInterprocessMutex::InitializeInterprocessMutex(bool bGlobalNameSpace,const FString & InMutexId)
```

[Разбор связанной реализации](symbols-0914.md#sym-913544)

Комментарий исходника

```
Implementation of mutex opening/creation.
```

<a id="sym-913555"></a>

## FTextureShareCoreInterprocessMutex::ReleaseInterprocessMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessMutex.h, строка 58 · prototype

```
void FTextureShareCoreInterprocessMutex::ReleaseInterprocessMutex()
```

[Разбор связанной реализации](symbols-0914.md#sym-913543)

Комментарий исходника

```
Implementation of mutex releasing.
```

<a id="sym-913556"></a>

## FTextureShareCoreSerializeStreamRead::ReadDataFromStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.cpp, строка 9 · function

```
FTextureShareCoreSerializeStreamRead & FTextureShareCoreSerializeStreamRead::ReadDataFromStream(void * InDataPtr,const uint32_t InDataSize)
```

Границы Ctags · строки 9–24

```
12 Объявляет — const uint32 TotalSize = SrcObject.DataHeader.Size;
13 Объявляет — const uint32_t NextPos = CurrentPos + InDataSize;
16 Вызывает check(NextPos <= TotalSize)
18 Вызывает FPlatformMemory::Memcpy(InDataPtr, &SrcObject.DataMemory.Data[0] + CurrentPos, InDataSize)
21 Записывает в CurrentPos значение NextPos
23 Возвращает *this
```

<a id="sym-913557"></a>

## FTextureShareCoreSerializeStreamWrite::WriteDataToStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.cpp, строка 29 · function

```
FTextureShareCoreSerializeStreamWrite & FTextureShareCoreSerializeStreamWrite::WriteDataToStream(const void * InDataPtr,const uint32_t InDataSize)
```

Границы Ctags · строки 29–47

```
31 Объявляет — const uint32 TotalSize = sizeof(FTextureShareCoreInterprocessObjectDataMemory);
32 Объявляет — const uint32_t NextPos = CurrentPos + InDataSize;
35 Вызывает check(NextPos <= TotalSize)
38 Вызывает FPlatformMemory::Memcpy(&DstObject.DataMemory.Data[0] + CurrentPos, InDataPtr, InDataSize)
41 Записывает в CurrentPos значение NextPos
44 Записывает в DstObject.DataHeader.Size значение NextPos
46 Возвращает *this
```

<a id="sym-913558"></a>

## FTextureShareCoreSerializeStreamRead::FTextureShareCoreSerializeStreamRead

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 17 · function

```
FTextureShareCoreSerializeStreamRead::FTextureShareCoreSerializeStreamRead(const FTextureShareCoreInterprocessObjectData & InSrcObject)
```

AST · строки 17–19

```
18 Инициализирует — : SrcObject(InSrcObject)
19 Пустое тело функции.
```

<a id="sym-913559"></a>

## FTextureShareCoreSerializeStreamRead::IsWriteStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 21 · function

```
bool FTextureShareCoreSerializeStreamRead::IsWriteStream() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-913560"></a>

## FTextureShareCoreSerializeStreamRead::SerializeData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 27 · function

```
FTextureShareCoreSerializeStreamRead & FTextureShareCoreSerializeStreamRead::SerializeData(void * InDataPtr,const uint32_t InDataSize)
```

Возвращает результат ReadDataFromStream с аргументами InDataPtr, InDataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–30

```
29 Возвращает ReadDataFromStream(InDataPtr, InDataSize)
```

<a id="sym-913561"></a>

## FTextureShareCoreSerializeStreamRead::ReadDataFromStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 33 · prototype

```
FTextureShareCoreSerializeStreamRead & FTextureShareCoreSerializeStreamRead::ReadDataFromStream(void * InDataPtr,const uint32_t InDataSize)
```

[Разбор связанной реализации](symbols-0914.md#sym-913556)

<a id="sym-913562"></a>

## FTextureShareCoreSerializeStreamWrite::FTextureShareCoreSerializeStreamWrite

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 47 · function

```
FTextureShareCoreSerializeStreamWrite::FTextureShareCoreSerializeStreamWrite(FTextureShareCoreInterprocessObjectData & InDstObject)
```

AST · строки 47–49

```
48 Инициализирует — : DstObject(InDstObject)
49 Пустое тело функции.
```

<a id="sym-913563"></a>

## FTextureShareCoreSerializeStreamWrite::IsWriteStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 51 · function

```
bool FTextureShareCoreSerializeStreamWrite::IsWriteStream() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-913564"></a>

## FTextureShareCoreSerializeStreamWrite::SerializeData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 57 · function

```
FTextureShareCoreSerializeStreamWrite & FTextureShareCoreSerializeStreamWrite::SerializeData(void * InDataPtr,const uint32_t InDataSize)
```

Возвращает результат WriteDataToStream с аргументами InDataPtr, InDataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–60

```
59 Возвращает WriteDataToStream(InDataPtr, InDataSize)
```

<a id="sym-913565"></a>

## FTextureShareCoreSerializeStreamWrite::SerializeData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 62 · function

```
FTextureShareCoreSerializeStreamWrite & FTextureShareCoreSerializeStreamWrite::SerializeData(const void * InDataPtr,const uint32_t InDataSize)
```

Возвращает результат WriteDataToStream с аргументами InDataPtr, InDataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает WriteDataToStream(InDataPtr, InDataSize)
```

<a id="sym-913566"></a>

## FTextureShareCoreSerializeStreamWrite::WriteDataToStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/IPC/TextureShareCoreInterprocessSerializer.h, строка 68 · prototype

```
FTextureShareCoreSerializeStreamWrite & FTextureShareCoreSerializeStreamWrite::WriteDataToStream(const void * InDataPtr,const uint32_t InDataSize)
```

[Разбор связанной реализации](symbols-0914.md#sym-913557)

<a id="sym-913567"></a>

## ITextureShareCoreAPI::~ITextureShareCoreAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 19 · prototype

```
ITextureShareCoreAPI::~ITextureShareCoreAPI()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913568"></a>

## ITextureShareCoreAPI::GetD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 25 · prototype

```
TSharedPtr<ITextureShareCoreD3D11ResourcesCache,ESPMode::ThreadSafe> ITextureShareCoreAPI::GetD3D11ResourcesCache()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913569"></a>

## ITextureShareCoreAPI::GetD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 30 · prototype

```
TSharedPtr<ITextureShareCoreD3D12ResourcesCache,ESPMode::ThreadSafe> ITextureShareCoreAPI::GetD3D12ResourcesCache()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913570"></a>

## ITextureShareCoreAPI::GetVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 35 · prototype

```
TSharedPtr<ITextureShareCoreVulkanResourcesCache,ESPMode::ThreadSafe> ITextureShareCoreAPI::GetVulkanResourcesCache()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913571"></a>

## ITextureShareCoreAPI::GetOrCreateCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 45 · prototype

```
TSharedPtr<class ITextureShareCoreObject,ESPMode::ThreadSafe> ITextureShareCoreAPI::GetOrCreateCoreObject(const FString & ShareName,const ETextureShareProcessType ProcessType=ETextureShareProcessType::Undefined)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913572"></a>

## ITextureShareCoreAPI::IsCoreObjectExist

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 54 · prototype

```
bool ITextureShareCoreAPI::IsCoreObjectExist(const FString & ShareName) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913573"></a>

## ITextureShareCoreAPI::RemoveCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 63 · prototype

```
bool ITextureShareCoreAPI::RemoveCoreObject(const FString & ShareName)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913574"></a>

## ITextureShareCoreAPI::GetInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 74 · prototype

```
bool ITextureShareCoreAPI::GetInterprocessObjects(const FString & InShareName,TArraySerializable<FTextureShareCoreObjectDesc> & OutInterprocessObjects) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913575"></a>

## ITextureShareCoreAPI::GetProcessDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 79 · prototype

```
const struct FTextureShareCoreObjectProcessDesc & ITextureShareCoreAPI::GetProcessDesc() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913576"></a>

## ITextureShareCoreAPI::SetProcessName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 86 · prototype

```
void ITextureShareCoreAPI::SetProcessName(const FString & InProcessId)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913577"></a>

## ITextureShareCoreAPI::SetProcessDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 93 · prototype

```
bool ITextureShareCoreAPI::SetProcessDeviceType(const ETextureShareDeviceType InDeviceType)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913578"></a>

## ITextureShareCoreAPI::RemoveUnusedResources

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 100 · prototype

```
void ITextureShareCoreAPI::RemoveUnusedResources(const uint32 InMilisecondsTimeOut)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913579"></a>

## ITextureShareCoreAPI::GetCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreAPI.h, строка 108 · prototype

```
ITextureShareCoreCallbacks & ITextureShareCoreAPI::GetCallbacks()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913580"></a>

## ITextureShareCoreCallbacks::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 16 · prototype

```
ITextureShareCoreCallbacks & ITextureShareCoreCallbacks::Get()
```

[Разбор связанной реализации](symbols-0914.md#sym-913311)

<a id="sym-913581"></a>

## ITextureShareCoreCallbacks::~ITextureShareCoreCallbacks

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 18 · prototype

```
ITextureShareCoreCallbacks::~ITextureShareCoreCallbacks()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913582"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 22 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreBeginSessionEvent,ITextureShareCoreObject &)
```

Явное объявление · строки 22–22

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreBeginSessionEvent,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913583"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreBeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 23 · prototype

```
FTextureShareCoreBeginSessionEvent & ITextureShareCoreCallbacks::OnTextureShareCoreBeginSession()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913584"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 26 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreEndSessionEvent,ITextureShareCoreObject &)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreEndSessionEvent,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913585"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreEndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 27 · prototype

```
FTextureShareCoreEndSessionEvent & ITextureShareCoreCallbacks::OnTextureShareCoreEndSession()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913586"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 31 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreBeginFrameSyncEvent,ITextureShareCoreObject &)
```

Явное объявление · строки 31–31

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreBeginFrameSyncEvent,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913587"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 32 · prototype

```
FTextureShareCoreBeginFrameSyncEvent & ITextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913588"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 35 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreEndFrameSyncEvent,ITextureShareCoreObject &)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreEndFrameSyncEvent,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913589"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 36 · prototype

```
FTextureShareCoreEndFrameSyncEvent & ITextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913590"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 39 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCoreCallbacks,FTextureShareCoreFrameSyncEvent,ITextureShareCoreObject &,const ETextureShareSyncStep)
```

Явное объявление · строки 39–39

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreFrameSyncEvent,ITextureShareCoreObject &,const ETextureShareSyncStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-913591"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 40 · prototype

```
FTextureShareCoreFrameSyncEvent & ITextureShareCoreCallbacks::OnTextureShareCoreFrameSync()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913592"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 44 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreBeginFrameSyncEvent_RenderThread,ITextureShareCoreObject &)
```

Явное объявление · строки 44–44

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreBeginFrameSyncEvent_RenderThread,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913593"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 45 · prototype

```
FTextureShareCoreBeginFrameSyncEvent_RenderThread & ITextureShareCoreCallbacks::OnTextureShareCoreBeginFrameSync_RenderThread()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913594"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 48 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_OneParam(ITextureShareCoreCallbacks,FTextureShareCoreEndFrameSyncEvent_RenderThread,ITextureShareCoreObject &)
```

Явное объявление · строки 48–48

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreEndFrameSyncEvent_RenderThread,ITextureShareCoreObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-913595"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 49 · prototype

```
FTextureShareCoreEndFrameSyncEvent_RenderThread & ITextureShareCoreCallbacks::OnTextureShareCoreEndFrameSync_RenderThread()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913596"></a>

## ITextureShareCoreCallbacks::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 52 · prototype

```
ITextureShareCoreCallbacks::DECLARE_EVENT_TwoParams(ITextureShareCoreCallbacks,FTextureShareCoreFrameSyncEvent_RenderThread,ITextureShareCoreObject &,const ETextureShareSyncStep)
```

Явное объявление · строки 52–52

```
Объявляет событие. Аргументы объявления — (ITextureShareCoreCallbacks,FTextureShareCoreFrameSyncEvent_RenderThread,ITextureShareCoreObject &,const ETextureShareSyncStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-913597"></a>

## ITextureShareCoreCallbacks::OnTextureShareCoreFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreCallbacks.h, строка 53 · prototype

```
FTextureShareCoreFrameSyncEvent_RenderThread & ITextureShareCoreCallbacks::OnTextureShareCoreFrameSync_RenderThread()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913598"></a>

## ITextureShareCoreD3D11ResourcesCache::~ITextureShareCoreD3D11ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D11ResourcesCache.h, строка 18 · prototype

```
ITextureShareCoreD3D11ResourcesCache::~ITextureShareCoreD3D11ResourcesCache()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913599"></a>

## ITextureShareCoreD3D11ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D11ResourcesCache.h, строка 32 · prototype

```
bool ITextureShareCoreD3D11ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,ID3D11Texture2D * InResourceD3D11,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913600"></a>

## ITextureShareCoreD3D11ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D11ResourcesCache.h, строка 43 · prototype

```
ID3D11Texture2D * ITextureShareCoreD3D11ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Device * InD3D11Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913601"></a>

## ITextureShareCoreD3D11ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D11ResourcesCache.h, строка 53 · prototype

```
bool ITextureShareCoreD3D11ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D11Texture2D * InResourceD3D11)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913602"></a>

## ITextureShareCoreD3D12ResourcesCache::~ITextureShareCoreD3D12ResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D12ResourcesCache.h, строка 18 · prototype

```
ITextureShareCoreD3D12ResourcesCache::~ITextureShareCoreD3D12ResourcesCache()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913603"></a>

## ITextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D12ResourcesCache.h, строка 34 · prototype

```
ID3D12Resource * ITextureShareCoreD3D12ResourcesCache::CreateCrossAdapterResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const int32 InWidth,const int32 InHeight,const DXGI_FORMAT InFormat,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913604"></a>

## ITextureShareCoreD3D12ResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D12ResourcesCache.h, строка 47 · prototype

```
bool ITextureShareCoreD3D12ResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,ID3D12Resource * InResourceD3D12,const uint32 InResourceGPUIndex,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913605"></a>

## ITextureShareCoreD3D12ResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D12ResourcesCache.h, строка 58 · prototype

```
ID3D12Resource * ITextureShareCoreD3D12ResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Device * InD3D12Device,const FTextureShareCoreResourceHandle & InResourceHandle)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913606"></a>

## ITextureShareCoreD3D12ResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreD3D12ResourcesCache.h, строка 68 · prototype

```
bool ITextureShareCoreD3D12ResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,ID3D12Resource * InResourceD3D12)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913607"></a>

## ITextureShareCoreObject::~ITextureShareCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 13 · prototype

```
ITextureShareCoreObject::~ITextureShareCoreObject()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913608"></a>

## ITextureShareCoreObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 21 · prototype

```
const FString & ITextureShareCoreObject::GetName() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913609"></a>

## ITextureShareCoreObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 26 · prototype

```
FTextureShareCoreObjectDesc ITextureShareCoreObject::GetObjectDesc() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913610"></a>

## ITextureShareCoreObject::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 31 · prototype

```
FTextureShareCoreObjectDesc ITextureShareCoreObject::GetObjectDesc_RenderThread() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913611"></a>

## ITextureShareCoreObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 36 · prototype

```
bool ITextureShareCoreObject::IsActive() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913612"></a>

## ITextureShareCoreObject::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 41 · prototype

```
bool ITextureShareCoreObject::IsActive_RenderThread() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913613"></a>

## ITextureShareCoreObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 46 · prototype

```
bool ITextureShareCoreObject::IsFrameSyncActive() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913614"></a>

## ITextureShareCoreObject::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 51 · prototype

```
bool ITextureShareCoreObject::IsFrameSyncActive_RenderThread() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913615"></a>

## ITextureShareCoreObject::IsBeginFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 56 · prototype

```
bool ITextureShareCoreObject::IsBeginFrameSyncActive() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913616"></a>

## ITextureShareCoreObject::IsBeginFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 61 · prototype

```
bool ITextureShareCoreObject::IsBeginFrameSyncActive_RenderThread() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913617"></a>

## ITextureShareCoreObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 74 · prototype

```
bool ITextureShareCoreObject::SetProcessId(const FString & InProcessId)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913618"></a>

## ITextureShareCoreObject::SetDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 81 · prototype

```
bool ITextureShareCoreObject::SetDeviceType(const ETextureShareDeviceType InDeviceType)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913619"></a>

## ITextureShareCoreObject::SetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 91 · prototype

```
bool ITextureShareCoreObject::SetSyncSettings(const FTextureShareCoreSyncSettings & InSyncSettings)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913620"></a>

## ITextureShareCoreObject::GetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 96 · prototype

```
FTextureShareCoreSyncSettings ITextureShareCoreObject::GetSyncSettings() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913621"></a>

## ITextureShareCoreObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 106 · prototype

```
FTextureShareCoreFrameSyncSettings ITextureShareCoreObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913622"></a>

## ITextureShareCoreObject::FindSkippedSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 117 · prototype

```
bool ITextureShareCoreObject::FindSkippedSyncStep(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913623"></a>

## ITextureShareCoreObject::FindSkippedSyncStep_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 128 · prototype

```
bool ITextureShareCoreObject::FindSkippedSyncStep_RenderThread(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913624"></a>

## ITextureShareCoreObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 140 · prototype

```
bool ITextureShareCoreObject::BeginSession()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913625"></a>

## ITextureShareCoreObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 147 · prototype

```
bool ITextureShareCoreObject::EndSession()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913626"></a>

## ITextureShareCoreObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 152 · prototype

```
bool ITextureShareCoreObject::IsSessionActive() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913627"></a>

## ITextureShareCoreObject::LockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 166 · prototype

```
bool ITextureShareCoreObject::LockThreadMutex(const ETextureShareThreadMutex InThreadMutex,bool bForceLockNoWait=false) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913628"></a>

## ITextureShareCoreObject::UnlockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 176 · prototype

```
bool ITextureShareCoreObject::UnlockThreadMutex(const ETextureShareThreadMutex InThreadMutex) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913629"></a>

## ITextureShareCoreObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 186 · prototype

```
bool ITextureShareCoreObject::BeginFrameSync()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913630"></a>

## ITextureShareCoreObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 197 · prototype

```
bool ITextureShareCoreObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913631"></a>

## ITextureShareCoreObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 203 · prototype

```
bool ITextureShareCoreObject::EndFrameSync()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913632"></a>

## ITextureShareCoreObject::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 208 · prototype

```
bool ITextureShareCoreObject::BeginFrameSync_RenderThread()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913633"></a>

## ITextureShareCoreObject::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 219 · prototype

```
bool ITextureShareCoreObject::FrameSync_RenderThread(const ETextureShareSyncStep InSyncStep)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913634"></a>

## ITextureShareCoreObject::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 225 · prototype

```
bool ITextureShareCoreObject::EndFrameSync_RenderThread()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913635"></a>

## ITextureShareCoreObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 234 · prototype

```
TArraySerializable<FTextureShareCoreObjectDesc> ITextureShareCoreObject::GetConnectedInterprocessObjects() const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913636"></a>

## ITextureShareCoreObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 243 · prototype

```
FTextureShareCoreData & ITextureShareCoreObject::GetData()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913637"></a>

## ITextureShareCoreObject::GetProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 249 · prototype

```
FTextureShareCoreProxyData & ITextureShareCoreObject::GetProxyData_RenderThread()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913638"></a>

## ITextureShareCoreObject::GetReceivedData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 254 · prototype

```
TArraySerializable<FTextureShareCoreObjectData> ITextureShareCoreObject::GetReceivedData() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913639"></a>

## ITextureShareCoreObject::GetReceivedProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 259 · prototype

```
TArraySerializable<FTextureShareCoreObjectProxyData> ITextureShareCoreObject::GetReceivedProxyData_RenderThread() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913640"></a>

## ITextureShareCoreObject::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreObject.h, строка 268 · prototype

```
bool ITextureShareCoreObject::RemoveObject()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913641"></a>

## ITextureShareCoreVulkanResourcesCache::~ITextureShareCoreVulkanResourcesCache

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreVulkanResourcesCache.h, строка 18 · prototype

```
ITextureShareCoreVulkanResourcesCache::~ITextureShareCoreVulkanResourcesCache()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913642"></a>

## ITextureShareCoreVulkanResourcesCache::CreateSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreVulkanResourcesCache.h, строка 32 · prototype

```
bool ITextureShareCoreVulkanResourcesCache::CreateSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource,const FTextureShareCoreResourceDesc & InResourceDesc,FTextureShareCoreResourceHandle & OutResourceHandle)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913643"></a>

## ITextureShareCoreVulkanResourcesCache::OpenSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreVulkanResourcesCache.h, строка 43 · prototype

```
FTextureShareDeviceVulkanResource ITextureShareCoreVulkanResourcesCache::OpenSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareCoreResourceHandle & InResourceHandle)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913644"></a>

## ITextureShareCoreVulkanResourcesCache::RemoveSharedResource

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/ITextureShareCoreVulkanResourcesCache.h, строка 54 · prototype

```
bool ITextureShareCoreVulkanResourcesCache::RemoveSharedResource(const FTextureShareCoreObjectDesc & InObjectDesc,const FTextureShareDeviceVulkanContext & InDeviceVulkanContext,const FTextureShareDeviceVulkanResource & InVulkanResource)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913645"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913646"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCoreD3D)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913647"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCoreWindows)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913648"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCoreObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913649"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCoreObjectSync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913650"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareCoreProxyObjectSync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913651"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCore,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913652"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreD3D,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913653"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreWindows,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913654"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreObject,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913655"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreObjectSync,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913656"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreProxyObjectSync,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913657"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913658"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreD3D,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913659"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreWindows,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913660"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913661"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreObjectSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913662"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLog.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareCoreProxyObjectSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913663"></a>

## FTextureShareCoreLogHelpers::WriteLine

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLogDefines.cpp, строка 11 · function

```
void FTextureShareCoreLogHelpers::WriteLine(const FString & In)
```

AST · строки 11–14

```
13 Вызывает OutputDebugStringW(FTCHARToWChar(*FString::Printf(TEXT("%s\n\t"), *In)).Get())
```

<a id="sym-913664"></a>

## FTextureShareCoreLogHelpers::WriteLine

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreLogDefines.h, строка 24 · prototype

```
void FTextureShareCoreLogHelpers::WriteLine(const FString & In)
```

[Разбор связанной реализации](symbols-0914.md#sym-913663)

<a id="sym-913665"></a>

## FTextureShareCoreModule::GetTextureShareCoreAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.cpp, строка 11 · function

```
ITextureShareCoreAPI & FTextureShareCoreModule::GetTextureShareCoreAPI()
```

Границы Ctags · строки 11–20

```
13 Если (!TextureShareCoreAPI.IsValid())
15   Записывает в TextureShareCoreAPI значение MakeUnique<FTextureShareCore>()
16   Вызывает TextureShareCoreAPI->BeginSession()
19 Возвращает *TextureShareCoreAPI
```

<a id="sym-913666"></a>

## FTextureShareCoreModule::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.cpp, строка 22 · function

```
void FTextureShareCoreModule::StartupModule()
```

Передаёт управление UE_LOGF с аргументами LogTextureShareCore, Log, "TextureShareCore module startup". Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UE_LOGF(LogTextureShareCore, Log, "TextureShareCore module startup")
```

<a id="sym-913667"></a>

## FTextureShareCoreModule::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.cpp, строка 27 · function

```
void FTextureShareCoreModule::ShutdownModule()
```

AST · строки 27–32

```
29 Вызывает UE_LOGF(LogTextureShareCore, Log, "TextureShareCore module shutdown")
31 Вызывает ShutdownModuleImpl()
```

<a id="sym-913668"></a>

## FTextureShareCoreModule::ShutdownModuleImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.cpp, строка 34 · function

```
void FTextureShareCoreModule::ShutdownModuleImpl()
```

AST · строки 34–41

```
36 Если (TextureShareCoreAPI.IsValid())
38   Вызывает TextureShareCoreAPI->EndSession()
39   Вызывает TextureShareCoreAPI.Reset()
```

<a id="sym-913669"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FTextureShareCoreModule,TextureShareCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-913670"></a>

## FTextureShareCoreModule::~FTextureShareCoreModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.h, строка 14 · function

```
FTextureShareCoreModule::~FTextureShareCoreModule()
```

Передаёт управление ShutdownModuleImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает ShutdownModuleImpl()
```

<a id="sym-913671"></a>

## FTextureShareCoreModule::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.h, строка 19 · prototype

```
void FTextureShareCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913666)

<a id="sym-913672"></a>

## FTextureShareCoreModule::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.h, строка 20 · prototype

```
void FTextureShareCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913667)

<a id="sym-913673"></a>

## FTextureShareCoreModule::GetTextureShareCoreAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.h, строка 28 · prototype

```
ITextureShareCoreAPI & FTextureShareCoreModule::GetTextureShareCoreAPI()
```

[Разбор связанной реализации](symbols-0914.md#sym-913665)

Комментарий исходника

```
Returns Core API Interface
Put headers in an Internal folder.
This limits visibility to other engine modules, and allows implementations to be changed in hotfixes.
```

<a id="sym-913674"></a>

## FTextureShareCoreModule::ShutdownModuleImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Module/TextureShareCoreModule.h, строка 31 · prototype

```
void FTextureShareCoreModule::ShutdownModuleImpl()
```

[Разбор связанной реализации](symbols-0914.md#sym-913668)

<a id="sym-913675"></a>

## UE::TextureShareCore::CreateNewObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 19 · function

```
FTextureShareCoreObjectDesc UE::TextureShareCore::CreateNewObjectDesc(const FTextureShareCore & InOwner,const FString & InTextureShareName,const ETextureShareProcessType InProcessType)
```

AST · строки 19–39

```
21 Объявляет — FTextureShareCoreObjectDesc OutObjectDesc;
24 Записывает в OutObjectDesc.ShareName значение InTextureShareName
27 Записывает в OutObjectDesc.ObjectGuid значение FGuid::NewGuid()
30 Записывает в OutObjectDesc.ProcessDesc значение InOwner.GetProcessDesc()
33 Если (InProcessType != ETextureShareProcessType::Undefined)
35   Записывает в OutObjectDesc.ProcessDesc.ProcessType значение InProcessType
38 Возвращает OutObjectDesc
```

<a id="sym-913676"></a>

## FTextureShareCoreObject::FTextureShareCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 46 · function

```
FTextureShareCoreObject::FTextureShareCoreObject(FTextureShareCore & InOwner,const FString & InTextureShareName,const ETextureShareProcessType InProcessType)
```

AST · строки 46–51

```
47 Инициализирует — : ObjectDescMT(CreateNewObjectDesc(InOwner, InTextureShareName, InProcessType)) , Owner(InOwner)
50 Записывает в NotificationEvent значение Owner.CreateInterprocessEvent(ObjectDescMT.ObjectGuid)
```

<a id="sym-913677"></a>

## FTextureShareCoreObject::~FTextureShareCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 53 · function

```
FTextureShareCoreObject::~FTextureShareCoreObject()
```

Передаёт управление EndSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает EndSession()
```

<a id="sym-913678"></a>

## FTextureShareCoreObject::HandleResetSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 61 · function

```
void FTextureShareCoreObject::HandleResetSync(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

AST · строки 61–89

```
63 Ветка препроцессора — #if TEXTURESHARECORE_DEBUGLOG
64   Вызывает UpdateFrameConnections(InterprocessMemory)
65   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:ResetSync(%s) %s"), *GetName(), *ToString(LocalObject), *ToString(GetFrameConnections()))
69 Если (LockThreadMutex(ETextureShareThreadMutex::InternalLock))
75   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::GameThread)
76   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::RenderingThread)
78   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalLock)
81 Вызывает SetCurrentSyncStep(ETextureShareSyncStep::Undefined)
83 Вызывает LocalObject.Sync.ResetSync()
85 Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameSyncLost)
88 Вызывает ResetFrameConnections()
```

<a id="sym-913679"></a>

## FTextureShareCoreObject::SendNotificationEvents

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 92 · function

```
void FTextureShareCoreObject::SendNotificationEvents(const bool bInterprocessMemoryLockRequired)
```

AST · строки 92–134

```
94 Если (IsSessionActive() && IsActive())
96   Если (!bInterprocessMemoryLockRequired || Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
98     Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
101       Объявляет — TArray<const FTextureShareCoreInterprocessObject*> EventListeners;
102       Если (InterprocessMemory->FindObjectEventListeners(EventListeners, GetObjectDesc()))
104         Перебор — for (const FTextureShareCoreInterprocessObject* RemoteObjectIt : EventListeners)
106           Объявляет — const FGuid EventGuid = RemoteObjectIt->Desc.ObjectGuid.ToGuid();
108           Если (!CachedNotificationEvents.Contains(EventGuid))
110             Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> Event = Owner.OpenInterprocessEvent(EventGuid);
111             Если (!Event.IsValid())
113               Вызывает UE_LOGF(LogTextureShareCoreObject, Error, "TS'%ls': Can't open remote event from process '%ls'", *GetName(), *RemoteObjectIt->Desc.ProcessName.ToString())
116             Вызывает CachedNotificationEvents.Emplace(EventGuid, Event)
119           Если (CachedNotificationEvents[EventGuid].IsValid())
122             Вызывает CachedNotificationEvents[EventGuid]->Trigger()
128     Если (bInterprocessMemoryLockRequired)
130       Вызывает Owner.UnlockInterprocessMemory()
```

<a id="sym-913680"></a>

## FTextureShareCoreObject::HandleFrameSkip

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 136 · function

```
void FTextureShareCoreObject::HandleFrameSkip(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

AST · строки 136–145

```
138 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:FrameSkip()"), *GetName())
141 Вызывает SendNotificationEvents(false)
144 Вызывает HandleResetSync(InterprocessMemory, LocalObject)
```

<a id="sym-913681"></a>

## FTextureShareCoreObject::HandleFrameLost

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 147 · function

```
void FTextureShareCoreObject::HandleFrameLost(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

AST · строки 147–157

```
150 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:HandleFrameLost()"), *GetName())
153 Вызывает SendNotificationEvents(false)
156 Вызывает HandleResetSync(InterprocessMemory, LocalObject)
```

<a id="sym-913682"></a>

## FTextureShareCoreObject::TryWaitFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 159 · function

```
bool FTextureShareCoreObject::TryWaitFrameProcesses(const uint32 InRemainMaxMillisecondsToWait)
```

AST · строки 159–175

```
162 Вызывает SendNotificationEvents(false)
165 Вызывает NotificationEvent->Reset()
168 Вызывает Owner.UnlockInterprocessMemory()
171 Вызывает NotificationEvent->Wait(InRemainMaxMillisecondsToWait)
174 Возвращает Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout)
```

<a id="sym-913683"></a>

## FTextureShareCoreObject::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.cpp, строка 177 · function

```
bool FTextureShareCoreObject::RemoveObject()
```

AST · строки 177–180

```
179 Возвращает Owner.RemoveCoreObject(GetName())
```

<a id="sym-913684"></a>

## FTextureShareCoreObject::FTextureShareCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 18 · prototype

```
FTextureShareCoreObject::FTextureShareCoreObject(FTextureShareCore & InOwner,const FString & InTextureShareName,const ETextureShareProcessType InProcessType)
```

[Разбор связанной реализации](symbols-0914.md#sym-913676)

<a id="sym-913685"></a>

## FTextureShareCoreObject::~FTextureShareCoreObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 19 · prototype

```
FTextureShareCoreObject::~FTextureShareCoreObject()
```

[Разбор связанной реализации](symbols-0914.md#sym-913677)

<a id="sym-913686"></a>

## FTextureShareCoreObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 24 · prototype

```
const FString & FTextureShareCoreObject::GetName() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913789)

<a id="sym-913687"></a>

## FTextureShareCoreObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 26 · prototype

```
FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913791)

<a id="sym-913688"></a>

## FTextureShareCoreObject::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 27 · prototype

```
FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc_RenderThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913792)

<a id="sym-913689"></a>

## FTextureShareCoreObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 29 · prototype

```
bool FTextureShareCoreObject::IsActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913793)

<a id="sym-913690"></a>

## FTextureShareCoreObject::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 30 · prototype

```
bool FTextureShareCoreObject::IsActive_RenderThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913794)

<a id="sym-913691"></a>

## FTextureShareCoreObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 32 · prototype

```
bool FTextureShareCoreObject::IsFrameSyncActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913795)

<a id="sym-913692"></a>

## FTextureShareCoreObject::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 33 · prototype

```
bool FTextureShareCoreObject::IsFrameSyncActive_RenderThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913796)

<a id="sym-913693"></a>

## FTextureShareCoreObject::IsBeginFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 35 · prototype

```
bool FTextureShareCoreObject::IsBeginFrameSyncActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913797)

<a id="sym-913694"></a>

## FTextureShareCoreObject::IsBeginFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 36 · prototype

```
bool FTextureShareCoreObject::IsBeginFrameSyncActive_RenderThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913798)

<a id="sym-913695"></a>

## FTextureShareCoreObject::GetObjectDesc_AnyThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 39 · prototype

```
const FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc_AnyThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913790)

<a id="sym-913696"></a>

## FTextureShareCoreObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 48 · prototype

```
bool FTextureShareCoreObject::SetProcessId(const FString & InProcessId)
```

[Разбор связанной реализации](symbols-0914.md#sym-913781)

<a id="sym-913697"></a>

## FTextureShareCoreObject::SetDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 49 · prototype

```
bool FTextureShareCoreObject::SetDeviceType(const ETextureShareDeviceType InDeviceType)
```

[Разбор связанной реализации](symbols-0914.md#sym-913782)

<a id="sym-913698"></a>

## FTextureShareCoreObject::SetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 51 · prototype

```
bool FTextureShareCoreObject::SetSyncSettings(const FTextureShareCoreSyncSettings & InSyncSettings)
```

[Разбор связанной реализации](symbols-0914.md#sym-913785)

<a id="sym-913699"></a>

## FTextureShareCoreObject::GetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 52 · prototype

```
FTextureShareCoreSyncSettings FTextureShareCoreObject::GetSyncSettings() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913784)

<a id="sym-913700"></a>

## FTextureShareCoreObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 54 · prototype

```
FTextureShareCoreFrameSyncSettings FTextureShareCoreObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913788)

<a id="sym-913701"></a>

## FTextureShareCoreObject::AddNewSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 62 · prototype

```
void FTextureShareCoreObject::AddNewSyncStep(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913786)

<a id="sym-913702"></a>

## FTextureShareCoreObject::UpdateInterprocessObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 63 · prototype

```
void FTextureShareCoreObject::UpdateInterprocessObject()
```

[Разбор связанной реализации](symbols-0914.md#sym-913787)

<a id="sym-913703"></a>

## FTextureShareCoreObject::GetTimeOutSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 66 · prototype

```
const FTextureShareCoreTimeOutSettings & FTextureShareCoreObject::GetTimeOutSettings() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913783)

Комментарий исходника

```
Special exception for timeout settings: they do not use arrays and are thread-safe.
```

<a id="sym-913704"></a>

## FTextureShareCoreObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 71 · prototype

```
bool FTextureShareCoreObject::BeginSession()
```

[Разбор связанной реализации](symbols-0914.md#sym-913778)

<a id="sym-913705"></a>

## FTextureShareCoreObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 72 · prototype

```
bool FTextureShareCoreObject::EndSession()
```

[Разбор связанной реализации](symbols-0914.md#sym-913779)

<a id="sym-913706"></a>

## FTextureShareCoreObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 73 · prototype

```
bool FTextureShareCoreObject::IsSessionActive() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913780)

<a id="sym-913707"></a>

## FTextureShareCoreObject::LockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 81 · prototype

```
bool FTextureShareCoreObject::LockThreadMutex(const ETextureShareThreadMutex InThreadMutex,bool bForceLockNoWait=false) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913832)

<a id="sym-913708"></a>

## FTextureShareCoreObject::UnlockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 82 · prototype

```
bool FTextureShareCoreObject::UnlockThreadMutex(const ETextureShareThreadMutex InThreadMutex) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913833)

<a id="sym-913709"></a>

## FTextureShareCoreObject::GetThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 85 · prototype

```
TSharedPtr<FTextureShareCoreInterprocessMutex,ESPMode::ThreadSafe> FTextureShareCoreObject::GetThreadMutex(const ETextureShareThreadMutex InThreadMutex) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913835)

<a id="sym-913710"></a>

## FTextureShareCoreObject::InitializeThreadMutexes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 87 · prototype

```
void FTextureShareCoreObject::InitializeThreadMutexes()
```

[Разбор связанной реализации](symbols-0914.md#sym-913834)

<a id="sym-913711"></a>

## FTextureShareCoreObject::ReleaseThreadMutexes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 88 · prototype

```
void FTextureShareCoreObject::ReleaseThreadMutexes()
```

[Разбор связанной реализации](symbols-0914.md#sym-913836)

<a id="sym-913712"></a>

## FTextureShareCoreObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 96 · prototype

```
bool FTextureShareCoreObject::BeginFrameSync()
```

[Разбор связанной реализации](symbols-0914.md#sym-913804)

<a id="sym-913713"></a>

## FTextureShareCoreObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 97 · prototype

```
bool FTextureShareCoreObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913802)

<a id="sym-913714"></a>

## FTextureShareCoreObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 98 · prototype

```
bool FTextureShareCoreObject::EndFrameSync()
```

[Разбор связанной реализации](symbols-0914.md#sym-913806)

<a id="sym-913715"></a>

## FTextureShareCoreObject::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 100 · prototype

```
bool FTextureShareCoreObject::BeginFrameSync_RenderThread()
```

[Разбор связанной реализации](symbols-0914.md#sym-913805)

<a id="sym-913716"></a>

## FTextureShareCoreObject::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 101 · prototype

```
bool FTextureShareCoreObject::FrameSync_RenderThread(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913803)

<a id="sym-913717"></a>

## FTextureShareCoreObject::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 102 · prototype

```
bool FTextureShareCoreObject::EndFrameSync_RenderThread()
```

[Разбор связанной реализации](symbols-0914.md#sym-913807)

<a id="sym-913718"></a>

## FTextureShareCoreObject::FindSkippedSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 104 · prototype

```
bool FTextureShareCoreObject::FindSkippedSyncStep(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913799)

<a id="sym-913719"></a>

## FTextureShareCoreObject::FindSkippedSyncStep_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 105 · prototype

```
bool FTextureShareCoreObject::FindSkippedSyncStep_RenderThread(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913800)

<a id="sym-913720"></a>

## FTextureShareCoreObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 107 · prototype

```
TArraySerializable<FTextureShareCoreObjectDesc> FTextureShareCoreObject::GetConnectedInterprocessObjects() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913814)

<a id="sym-913721"></a>

## FTextureShareCoreObject::FindSkippedSyncStepImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 110 · prototype

```
bool FTextureShareCoreObject::FindSkippedSyncStepImpl(const ETextureShareSyncStep InSyncStep,bool bIsProxyFrame,ETextureShareSyncStep & OutSkippedSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913801)

<a id="sym-913722"></a>

## FTextureShareCoreObject::ReleaseSyncData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 111 · prototype

```
void FTextureShareCoreObject::ReleaseSyncData()
```

[Разбор связанной реализации](symbols-0914.md#sym-913813)

<a id="sym-913723"></a>

## FTextureShareCoreObject::TryFrameProcessesConnection

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 132 · prototype

```
bool FTextureShareCoreObject::TryFrameProcessesConnection(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

[Разбор связанной реализации](symbols-0914.md#sym-913766)

<a id="sym-913724"></a>

## FTextureShareCoreObject::ConnectFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 133 · prototype

```
bool FTextureShareCoreObject::ConnectFrameProcesses()
```

[Разбор связанной реализации](symbols-0914.md#sym-913767)

<a id="sym-913725"></a>

## FTextureShareCoreObject::DisconnectFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 134 · prototype

```
bool FTextureShareCoreObject::DisconnectFrameProcesses()
```

[Разбор связанной реализации](symbols-0914.md#sym-913768)

<a id="sym-913726"></a>

## FTextureShareCoreObject::GetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 137 · prototype

```
const TArraySerializable<FTextureShareCoreObjectDesc> FTextureShareCoreObject::GetFrameConnections() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913820)

Комментарий исходника

```
Return FrameConnectionsMT.
```

<a id="sym-913727"></a>

## FTextureShareCoreObject::IsEmptyFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 140 · prototype

```
bool FTextureShareCoreObject::IsEmptyFrameConnections() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913819)

Комментарий исходника

```
Return true is FrameConnectionsMT is empty.
```

<a id="sym-913728"></a>

## FTextureShareCoreObject::ResetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 143 · prototype

```
void FTextureShareCoreObject::ResetFrameConnections()
```

[Разбор связанной реализации](symbols-0914.md#sym-913818)

Комментарий исходника

```
Reset FrameConnectionsMT array.
```

<a id="sym-913729"></a>

## FTextureShareCoreObject::SetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 146 · prototype

```
void FTextureShareCoreObject::SetFrameConnections(const TArraySerializable<FTextureShareCoreObjectDesc> & InNewFrameConnections)
```

[Разбор связанной реализации](symbols-0914.md#sym-913817)

Комментарий исходника

```
Set FrameConnectionsMT array.
```

<a id="sym-913730"></a>

## FTextureShareCoreObject::UpdateFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 149 · prototype

```
void FTextureShareCoreObject::UpdateFrameConnections(FTextureShareCoreInterprocessMemory & InterprocessMemory)
```

[Разбор связанной реализации](symbols-0914.md#sym-913815)

Комментарий исходника

```
Update frame connections data from the IPC memory.
```

<a id="sym-913731"></a>

## FTextureShareCoreObject::FindFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 152 · prototype

```
int32 FTextureShareCoreObject::FindFrameConnections(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

[Разбор связанной реализации](symbols-0914.md#sym-913816)

Комментарий исходника

```
Search for a frame connections.
```

<a id="sym-913732"></a>

## FTextureShareCoreObject::DoFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 154 · prototype

```
bool FTextureShareCoreObject::DoFrameSync(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913808)

<a id="sym-913733"></a>

## FTextureShareCoreObject::DoFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 155 · prototype

```
bool FTextureShareCoreObject::DoFrameSync_RenderThread(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913809)

<a id="sym-913734"></a>

## FTextureShareCoreObject::BeginSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 158 · prototype

```
bool FTextureShareCoreObject::BeginSyncBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913821)

Комментарий исходника

```
Barrier
```

<a id="sym-913735"></a>

## FTextureShareCoreObject::AcceptSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 159 · prototype

```
bool FTextureShareCoreObject::AcceptSyncBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913822)

<a id="sym-913736"></a>

## FTextureShareCoreObject::PrepareSyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 161 · prototype

```
bool FTextureShareCoreObject::PrepareSyncBarrierPass(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913823)

<a id="sym-913737"></a>

## FTextureShareCoreObject::PrepareSyncBarrierPass_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 162 · prototype

```
bool FTextureShareCoreObject::PrepareSyncBarrierPass_RenderThread(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913824)

<a id="sym-913738"></a>

## FTextureShareCoreObject::TryEnterSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 164 · prototype

```
bool FTextureShareCoreObject::TryEnterSyncBarrier(const ETextureShareSyncStep InSyncStep) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913825)

<a id="sym-913739"></a>

## FTextureShareCoreObject::TryFrameProcessesBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 165 · prototype

```
bool FTextureShareCoreObject::TryFrameProcessesBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913826)

<a id="sym-913740"></a>

## FTextureShareCoreObject::SyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 168 · prototype

```
bool FTextureShareCoreObject::SyncBarrierPass(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913827)

Комментарий исходника

```
Wait until all connected processes entered to desired sync step
```

<a id="sym-913741"></a>

## FTextureShareCoreObject::SyncBarrierPass_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 169 · prototype

```
bool FTextureShareCoreObject::SyncBarrierPass_RenderThread(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913828)

<a id="sym-913742"></a>

## FTextureShareCoreObject::SyncBarrierPassImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 171 · prototype

```
bool FTextureShareCoreObject::SyncBarrierPassImpl(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

[Разбор связанной реализации](symbols-0914.md#sym-913829)

<a id="sym-913743"></a>

## FTextureShareCoreObject::SetCurrentSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 173 · prototype

```
void FTextureShareCoreObject::SetCurrentSyncStep(const ETextureShareSyncStep InSyncStep)
```

[Разбор связанной реализации](symbols-0914.md#sym-913810)

<a id="sym-913744"></a>

## FTextureShareCoreObject::SetFrameSyncState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 174 · prototype

```
void FTextureShareCoreObject::SetFrameSyncState(const ETextureShareCoreInterprocessObjectFrameSyncState InFrameSyncState)
```

[Разбор связанной реализации](symbols-0914.md#sym-913811)

<a id="sym-913745"></a>

## FTextureShareCoreObject::FindNextSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 176 · prototype

```
ETextureShareSyncStep FTextureShareCoreObject::FindNextSyncStep(const ETextureShareSyncStep InSyncStep) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913830)

<a id="sym-913746"></a>

## FTextureShareCoreObject::UpdateLastAccessTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 178 · prototype

```
void FTextureShareCoreObject::UpdateLastAccessTime() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913812)

<a id="sym-913747"></a>

## FTextureShareCoreObject::TryWaitFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 180 · prototype

```
bool FTextureShareCoreObject::TryWaitFrameProcesses(const uint32 InRemainMaxMillisecondsToWait)
```

[Разбор связанной реализации](symbols-0914.md#sym-913682)

<a id="sym-913748"></a>

## FTextureShareCoreObject::SendNotificationEvents

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 181 · prototype

```
void FTextureShareCoreObject::SendNotificationEvents(const bool bInterprocessMemoryLockRequired)
```

[Разбор связанной реализации](symbols-0914.md#sym-913679)

<a id="sym-913749"></a>

## FTextureShareCoreObject::HandleResetSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 183 · prototype

```
void FTextureShareCoreObject::HandleResetSync(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

[Разбор связанной реализации](symbols-0914.md#sym-913678)

<a id="sym-913750"></a>

## FTextureShareCoreObject::HandleFrameLost

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 184 · prototype

```
void FTextureShareCoreObject::HandleFrameLost(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

[Разбор связанной реализации](symbols-0914.md#sym-913681)

<a id="sym-913751"></a>

## FTextureShareCoreObject::HandleFrameSkip

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 185 · prototype

```
void FTextureShareCoreObject::HandleFrameSkip(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

[Разбор связанной реализации](symbols-0914.md#sym-913680)

<a id="sym-913752"></a>

## FTextureShareCoreObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 190 · prototype

```
FTextureShareCoreData & FTextureShareCoreObject::GetData()
```

[Разбор связанной реализации](symbols-0914.md#sym-913769)

<a id="sym-913753"></a>

## FTextureShareCoreObject::GetProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 191 · prototype

```
FTextureShareCoreProxyData & FTextureShareCoreObject::GetProxyData_RenderThread()
```

[Разбор связанной реализации](symbols-0914.md#sym-913770)

<a id="sym-913754"></a>

## FTextureShareCoreObject::GetReceivedData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 193 · prototype

```
TArraySerializable<FTextureShareCoreObjectData> FTextureShareCoreObject::GetReceivedData() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913771)

<a id="sym-913755"></a>

## FTextureShareCoreObject::GetReceivedProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 194 · prototype

```
TArraySerializable<FTextureShareCoreObjectProxyData> FTextureShareCoreObject::GetReceivedProxyData_RenderThread() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913772)

<a id="sym-913756"></a>

## FTextureShareCoreObject::ReleaseData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 197 · prototype

```
void FTextureShareCoreObject::ReleaseData()
```

[Разбор связанной реализации](symbols-0914.md#sym-913777)

<a id="sym-913757"></a>

## FTextureShareCoreObject::RemoveObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 211 · prototype

```
bool FTextureShareCoreObject::RemoveObject()
```

[Разбор связанной реализации](symbols-0914.md#sym-913683)

<a id="sym-913758"></a>

## FTextureShareCoreObject::SendFrameData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 215 · prototype

```
bool FTextureShareCoreObject::SendFrameData()
```

[Разбор связанной реализации](symbols-0914.md#sym-913773)

Комментарий исходника

```
Data
```

<a id="sym-913759"></a>

## FTextureShareCoreObject::ReceiveFrameData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 216 · prototype

```
bool FTextureShareCoreObject::ReceiveFrameData()
```

[Разбор связанной реализации](symbols-0914.md#sym-913774)

<a id="sym-913760"></a>

## FTextureShareCoreObject::SendFrameProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 218 · prototype

```
bool FTextureShareCoreObject::SendFrameProxyData_RenderThread()
```

[Разбор связанной реализации](symbols-0914.md#sym-913775)

<a id="sym-913761"></a>

## FTextureShareCoreObject::ReceiveFrameProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject.h, строка 219 · prototype

```
bool FTextureShareCoreObject::ReceiveFrameProxyData_RenderThread()
```

[Разбор связанной реализации](symbols-0914.md#sym-913776)

<a id="sym-913762"></a>

## FTextureShareCoreObjectTimeout::FTextureShareCoreObjectTimeout

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObjectContainers.h, строка 12 · function

```
FTextureShareCoreObjectTimeout::FTextureShareCoreObjectTimeout(const uint32 InMaxMillisecondsToWait,const uint32 InMaxRemainMillisecondsToWait)
```

AST · строки 12–17

```
13 Инициализирует — : InitCycles64(FTextureShareCoreTime::Cycles64()) , MaxCycles64ToWait(FTextureShareCoreTime::MilisecondsToCycles64(InMaxMillisecondsToWait)) , MaxMillisecondsToWait(InMaxMillisecondsToWait) , MaxRemainMillisecondsToWait(InMaxRemainMillisecondsToWait)
17 Пустое тело функции.
```

<a id="sym-913763"></a>

## FTextureShareCoreObjectTimeout::GetLastCycles64

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObjectContainers.h, строка 19 · function

```
uint64 FTextureShareCoreObjectTimeout::GetLastCycles64() const
```

AST · строки 19–22

```
21 Возвращает InitCycles64 + MaxCycles64ToWait
```

<a id="sym-913764"></a>

## FTextureShareCoreObjectTimeout::IsTimeOut

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObjectContainers.h, строка 24 · function

```
bool FTextureShareCoreObjectTimeout::IsTimeOut() const
```

AST · строки 24–33

```
26 Если (MaxMillisecondsToWait > 0)
28   Возвращает FTextureShareCoreTime::Cycles64() > GetLastCycles64()
32 Возвращает false
```

<a id="sym-913765"></a>

## FTextureShareCoreObjectTimeout::GetRemainMaxMillisecondsToWait

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObjectContainers.h, строка 35 · function

```
uint32 FTextureShareCoreObjectTimeout::GetRemainMaxMillisecondsToWait() const
```

AST · строки 35–57

```
37 Если (MaxMillisecondsToWait > 0)
39   Объявляет — const uint64 LastCycles64 = GetLastCycles64();
40   Объявляет — const uint64 CurrentCycles64 = FTextureShareCoreTime::Cycles64();
42   Если (CurrentCycles64 < LastCycles64)
44     Если (uint32 Result = FTextureShareCoreTime::Cycles64ToMiliseconds(LastCycles64 - CurrentCycles64))
47       Возвращает FMath::Min(Result, MaxRemainMillisecondsToWait)
52   Возвращает 1
56 Возвращает MaxRemainMillisecondsToWait
```

<a id="sym-913766"></a>

## FTextureShareCoreObject::TryFrameProcessesConnection

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Connect.cpp, строка 22 · function

```
bool FTextureShareCoreObject::TryFrameProcessesConnection(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

AST · строки 22–85

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::TryFrameProcessesConnection(%s)"), *GetName()))
27 Вызывает LocalObject.Sync.UpdateLastAccessTime()
30 Объявляет — const int32 ReadyToConnectObjectsCount = FindFrameConnections(InterprocessMemory, LocalObject);
32 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:TryFrameProcessesConnection(%s)=%d %s"), *GetName(), *ToString(LocalObject), ReadyToConnectObjectsCount, *ToString(GetFrameConnections()))
35 Объявляет — const ETextureShareCoreFrameConnectionsState ConnectionsState = GetSyncSettings().FrameConnectionSettings.GetConnectionsState(ReadyToConnectObjectsCount, GetFrameConnections().Num());
36 Выбор ветви — switch (ConnectionsState)
38   Ветка ETextureShareCoreFrameConnectionsState::SkipFrame
39   Ветка default
41     Вызывает HandleFrameSkip(InterprocessMemory, LocalObject)
44     Записывает в bIsFrameConnectionTimeoutReached значение false
47     Возвращает false
49   Ветка ETextureShareCoreFrameConnectionsState::Accept
52     Записывает в bIsFrameConnectionTimeoutReached значение false
54     Если (LocalObject.Sync.IsBarrierCompleted(ETextureShareSyncStep::InterprocessConnection, ETextureShareSyncPass::Enter))
56       Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameConnected)
59       Возвращает false
63     Вызывает AcceptSyncBarrier(InterprocessMemory, LocalObject, ETextureShareSyncStep::InterprocessConnection, ETextureShareSyncPass::Enter)
66     Возвращает true
68   Ветка ETextureShareCoreFrameConnectionsState::Wait
69     Если (bIsFrameConnectionTimeoutReached)
72       Вызывает HandleFrameSkip(InterprocessMemory, LocalObject)
73       Возвращает false
77     Выходит из ближайшего цикла или switch — break;
81 Вызывает ResetFrameConnections()
84 Возвращает true
```

<a id="sym-913767"></a>

## FTextureShareCoreObject::ConnectFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Connect.cpp, строка 87 · function

```
bool FTextureShareCoreObject::ConnectFrameProcesses()
```

AST · строки 87–169

```
89 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:ConnectFrameProcesses()"), *GetName())
91 Вызывает ResetFrameConnections()
93 Если (IsSessionActive() && IsActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
95   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
97     Если (FTextureShareCoreInterprocessObject* LocalObject = InterprocessMemory->FindObject(GetObjectDesc()))
99       Вызывает SetCurrentSyncStep(ETextureShareSyncStep::InterprocessConnection)
100       Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::NewFrame)
103       Если (BeginSyncBarrier(*InterprocessMemory, *LocalObject, ETextureShareSyncStep::InterprocessConnection, ETextureShareSyncPass::Enter))
106         Объявляет — FTextureShareCoreObjectTimeout FrameBeginTimer(GetTimeOutSettings().FrameBeginTimeOut, GetTimeOutSettings().FrameBeginTimeOutSplit);
107         Цикл с условием — while (TryFrameProcessesConnection(*InterprocessMemory, *LocalObject))
109           Если (FrameBeginTimer.IsTimeOut())
112             Записывает в bIsFrameConnectionTimeoutReached значение true
113             Вызывает HandleFrameLost(*InterprocessMemory, *LocalObject)
114             Выходит из ближайшего цикла или switch — break;
118           Если (!TryWaitFrameProcesses(FrameBeginTimer.GetRemainMaxMillisecondsToWait()))
120             Вызывает HandleFrameLost(*InterprocessMemory, *LocalObject)
123             Выходит из ближайшего цикла или switch — break;
129       Если (IsEmptyFrameConnections() && FrameSyncState == ETextureShareCoreInterprocessObjectFrameSyncState::NewFrame)
133         Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameSyncLost)
136     Иначе
138       Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:ConnectFrameProcesses: cant find local process desriptor in shared memory, GUID='%s'"), *GetName(), *GetObjectDesc().ObjectGuid.ToString(EGuidFormats::DigitsWithHyphens))
141   Иначе
143     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:ConnectFrameProcesses Cant open Share memory"), *GetName())
147   Вызывает SendNotificationEvents(false)
149   Вызывает Owner.UnlockInterprocessMemory()
152 Если (!IsEmptyFrameConnections())
156   Если (SyncBarrierPass(ETextureShareSyncStep::InterprocessConnection, ETextureShareSyncPass::Exit))
158     Возвращает true
161   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:ConnectFrameProcesses return FAILED (Exit barrier)"), *GetName())
163   Возвращает false
166 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Warning, TEXT("%s:ConnectFrameProcesses - no processes"), *GetName())
168 Возвращает false
```

<a id="sym-913768"></a>

## FTextureShareCoreObject::DisconnectFrameProcesses

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Connect.cpp, строка 171 · function

```
bool FTextureShareCoreObject::DisconnectFrameProcesses()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–174

```
173 Возвращает true
```

<a id="sym-913769"></a>

## FTextureShareCoreObject::GetData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 23 · function

```
FTextureShareCoreData & FTextureShareCoreObject::GetData()
```

Границы Ctags · строки 23–26

```
25 Возвращает Data
```

<a id="sym-913770"></a>

## FTextureShareCoreObject::GetProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 28 · function

```
FTextureShareCoreProxyData & FTextureShareCoreObject::GetProxyData_RenderThread()
```

Границы Ctags · строки 28–31

```
30 Возвращает ProxyData
```

<a id="sym-913771"></a>

## FTextureShareCoreObject::GetReceivedData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 33 · function

```
TArraySerializable<FTextureShareCoreObjectData> FTextureShareCoreObject::GetReceivedData() const
```

AST · строки 33–36

```
35 Возвращает ReceivedObjectsData
```

<a id="sym-913772"></a>

## FTextureShareCoreObject::GetReceivedProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 38 · function

```
TArraySerializable<FTextureShareCoreObjectProxyData> FTextureShareCoreObject::GetReceivedProxyData_RenderThread() const
```

AST · строки 38–41

```
40 Возвращает ReceivedObjectsProxyData
```

<a id="sym-913773"></a>

## FTextureShareCoreObject::SendFrameData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 44 · function

```
bool FTextureShareCoreObject::SendFrameData()
```

AST · строки 44–63

```
46 Объявляет — bool bResult = false;
47 Если (IsFrameSyncActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
49   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
52     Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(GetObjectDesc()))
54       Объявляет — FTextureShareCoreObjectDataRef FrameDataRef(GetObjectDesc(), Data);
55       Записывает в bResult значение InterprocessObject->Data.Write(FrameDataRef)
59   Вызывает Owner.UnlockInterprocessMemory()
62 Возвращает bResult
```

<a id="sym-913774"></a>

## FTextureShareCoreObject::ReceiveFrameData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 65 · function

```
bool FTextureShareCoreObject::ReceiveFrameData()
```

AST · строки 65–98

```
68 Вызывает ReceivedObjectsData.Empty()
70 Объявляет — bool bResult = false;
71 Если (IsFrameSyncActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
73   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
75     Записывает в bResult значение true
77     Перебор — for (const FTextureShareCoreObjectDesc& RemoteObjDescIt : GetFrameConnections())
79       Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(RemoteObjDescIt))
81         Если (InterprocessObject->Data.IsEnabled(ETextureShareCoreInterprocessObjectDataType::Frame))
83           Вызывает ReceivedObjectsData.AddDefaulted()
84           Если (!InterprocessObject->Data.Read(ReceivedObjectsData.Last()))
86             Вызывает ReceivedObjectsData.RemoveAt(ReceivedObjectsData.Num() - 1)
87             Записывает в bResult значение false
94   Вызывает Owner.UnlockInterprocessMemory()
97 Возвращает bResult
```

<a id="sym-913775"></a>

## FTextureShareCoreObject::SendFrameProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 101 · function

```
bool FTextureShareCoreObject::SendFrameProxyData_RenderThread()
```

AST · строки 101–120

```
103 Объявляет — bool bResult = false;
104 Если (IsFrameSyncActive_RenderThread() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
106   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
109     Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(GetObjectDesc()))
111       Объявляет — FTextureShareCoreObjectProxyDataRef FrameProxyDataRef(GetObjectDesc(), ProxyData);
112       Записывает в bResult значение InterprocessObject->Data.Write(FrameProxyDataRef)
116   Вызывает Owner.UnlockInterprocessMemory()
119 Возвращает bResult
```

<a id="sym-913776"></a>

## FTextureShareCoreObject::ReceiveFrameProxyData_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 122 · function

```
bool FTextureShareCoreObject::ReceiveFrameProxyData_RenderThread()
```

AST · строки 122–155

```
125 Вызывает ReceivedObjectsProxyData.Empty()
127 Объявляет — bool bResult = false;
128 Если (IsFrameSyncActive_RenderThread() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
130   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
132     Записывает в bResult значение true
134     Перебор — for (const FTextureShareCoreObjectDesc& RemoteObjDescIt : GetFrameConnections())
136       Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(RemoteObjDescIt))
138         Если (InterprocessObject->Data.IsEnabled(ETextureShareCoreInterprocessObjectDataType::FrameProxy))
140           Вызывает ReceivedObjectsProxyData.AddDefaulted()
141           Если (!InterprocessObject->Data.Read(ReceivedObjectsProxyData.Last()))
143             Записывает в bResult значение false
144             Вызывает ReceivedObjectsProxyData.RemoveAt(ReceivedObjectsProxyData.Num() - 1)
151   Вызывает Owner.UnlockInterprocessMemory()
154 Возвращает bResult
```

<a id="sym-913777"></a>

## FTextureShareCoreObject::ReleaseData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Data.cpp, строка 157 · function

```
void FTextureShareCoreObject::ReleaseData()
```

AST · строки 157–165

```
159 Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:ReleaseData()"), *GetName())
161 Вызывает Data.ResetData()
162 Вызывает ProxyData.ResetProxyData()
163 Вызывает ReceivedObjectsData.Empty()
164 Вызывает ReceivedObjectsProxyData.Empty()
```

<a id="sym-913778"></a>

## FTextureShareCoreObject::BeginSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Session.cpp, строка 24 · function

```
bool FTextureShareCoreObject::BeginSession()
```

AST · строки 24–62

```
26 Если (!IsSessionActive() && IsActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
28   Объявляет — const FTextureShareCoreSyncSettings CurrentSyncSettings = GetSyncSettings();
31   Вызывает ObjectDescMT.Sync.SetSyncStepSettings(CurrentSyncSettings)
33   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
36     Вызывает InterprocessMemory->ReleaseDirtyObjects(GetObjectDesc())
39     Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindEmptyObject())
42       Вызывает InterprocessObject->InitializeInterprocessObject(GetObjectDesc(), CurrentSyncSettings)
44       Вызывает InitializeThreadMutexes()
47       Записывает в bSessionActive значение true
49       Если (ITextureShareCoreCallbacks::Get().OnTextureShareCoreBeginSession().IsBound())
51         Вызывает ITextureShareCoreCallbacks::Get().OnTextureShareCoreBeginSession().Broadcast(*this)
54       Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:BeginSession()"), *GetName())
58   Вызывает Owner.UnlockInterprocessMemory()
61 Возвращает bSessionActive
```

<a id="sym-913779"></a>

## FTextureShareCoreObject::EndSession

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Session.cpp, строка 64 · function

```
bool FTextureShareCoreObject::EndSession()
```

AST · строки 64–108

```
66 Объявляет — bool bResult = false;
68 Если (IsSessionActive() && IsActive())
70   Записывает в bSessionActive значение false
73   Если (Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
75     Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
78       Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(GetObjectDesc()))
81         Вызывает InterprocessObject->Release()
83         Если (ITextureShareCoreCallbacks::Get().OnTextureShareCoreEndSession().IsBound())
85           Вызывает ITextureShareCoreCallbacks::Get().OnTextureShareCoreEndSession().Broadcast(*this)
88         Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:EndSession()"), *GetName())
90         Записывает в bResult значение true
94     Вызывает Owner.UnlockInterprocessMemory()
98   Вызывает Owner.RemoveCachedResources(GetObjectDesc())
101   Вызывает ReleaseThreadMutexes()
103   Вызывает ReleaseSyncData()
104   Вызывает ReleaseData()
107 Возвращает bResult
```

<a id="sym-913780"></a>

## FTextureShareCoreObject::IsSessionActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Session.cpp, строка 110 · function

```
bool FTextureShareCoreObject::IsSessionActive() const
```

AST · строки 110–113

```
112 Возвращает bSessionActive
```

<a id="sym-913781"></a>

## FTextureShareCoreObject::SetProcessId

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 22 · function

```
bool FTextureShareCoreObject::SetProcessId(const FString & InProcessId)
```

AST · строки 22–61

```
24 Если (InProcessId.IsEmpty())
27   Возвращает false
30 Объявляет — bool bShouldSetProcessId = false;
31 Если (!IsSessionActive())
33   Записывает в bShouldSetProcessId значение (ObjectDescMT.ProcessDesc.ProcessId != InProcessId)
34   Если (bShouldSetProcessId)
36     Записывает в ObjectDescMT.ProcessDesc.ProcessId значение InProcessId
39 Иначе
39   Если (LockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT))
41     Записывает в bShouldSetProcessId значение (ObjectDescMT.ProcessDesc.ProcessId != InProcessId)
42     Если (bShouldSetProcessId)
44       Записывает в ObjectDescMT.ProcessDesc.ProcessId значение InProcessId
46     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT)
50 Если (bShouldSetProcessId)
52   Вызывает UpdateInterprocessObject()
55 Если (bShouldSetProcessId)
57   Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:SetProcessId('%s')"), *GetName(), *InProcessId)
60 Возвращает true
```

<a id="sym-913782"></a>

## FTextureShareCoreObject::SetDeviceType

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 63 · function

```
bool FTextureShareCoreObject::SetDeviceType(const ETextureShareDeviceType InDeviceType)
```

AST · строки 63–96

```
65 Объявляет — bool bShouldSetDeviceType = false;
66 Если (!IsSessionActive())
68   Записывает в bShouldSetDeviceType значение (ObjectDescMT.ProcessDesc.DeviceType != InDeviceType)
69   Если (bShouldSetDeviceType)
71     Записывает в ObjectDescMT.ProcessDesc.DeviceType значение InDeviceType
74 Иначе
74   Если (LockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT))
76     Записывает в bShouldSetDeviceType значение (ObjectDescMT.ProcessDesc.DeviceType != InDeviceType)
77     Если (bShouldSetDeviceType)
79       Записывает в ObjectDescMT.ProcessDesc.DeviceType значение InDeviceType
81     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT)
85 Если (bShouldSetDeviceType)
87   Вызывает UpdateInterprocessObject()
90 Если (bShouldSetDeviceType)
92   Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:SetDeviceType(%s)"), *GetName(), GetTEXT(InDeviceType))
95 Возвращает true
```

<a id="sym-913783"></a>

## FTextureShareCoreObject::GetTimeOutSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 99 · function

```
const FTextureShareCoreTimeOutSettings & FTextureShareCoreObject::GetTimeOutSettings() const
```

Границы Ctags · строки 99–103

```
102 Возвращает SyncSettingsMT.TimeoutSettings
```

<a id="sym-913784"></a>

## FTextureShareCoreObject::GetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 105 · function

```
FTextureShareCoreSyncSettings FTextureShareCoreObject::GetSyncSettings() const
```

AST · строки 105–119

```
107 Объявляет — FTextureShareCoreSyncSettings OutSyncSettings;
108 Если (!IsSessionActive())
110   Записывает в OutSyncSettings значение SyncSettingsMT
112 Иначе
112   Если (LockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT))
114     Записывает в OutSyncSettings значение SyncSettingsMT
115     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT)
118 Возвращает OutSyncSettings
```

<a id="sym-913785"></a>

## FTextureShareCoreObject::SetSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 121 · function

```
bool FTextureShareCoreObject::SetSyncSettings(const FTextureShareCoreSyncSettings & InSyncSettings)
```

AST · строки 121–156

```
123 Объявляет — bool bShouldUpdateSyncSettings = false;
124 Если (!IsSessionActive())
126   Записывает в bShouldUpdateSyncSettings значение SyncSettingsMT != InSyncSettings
127   Записывает в SyncSettingsMT значение InSyncSettings
129 Иначе
129   Если (LockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT))
131     Записывает в bShouldUpdateSyncSettings значение SyncSettingsMT != InSyncSettings
132     Если (bShouldUpdateSyncSettings)
134       Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:SetSyncSettings()"), *GetName())
136       Записывает в SyncSettingsMT значение InSyncSettings
138       Если (LockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT))
141         Вызывает ObjectDescMT.Sync.SetSyncStepSettings(SyncSettingsMT)
142         Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT)
146     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT)
150 Если (bShouldUpdateSyncSettings)
152   Вызывает UpdateInterprocessObject()
155 Возвращает true
```

<a id="sym-913786"></a>

## FTextureShareCoreObject::AddNewSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 158 · function

```
void FTextureShareCoreObject::AddNewSyncStep(const ETextureShareSyncStep InSyncStep)
```

AST · строки 158–191

```
160 Объявляет — bool bShouldUpdateSyncSettings = false;
161 Если (!IsSessionActive())
163   Записывает в bShouldUpdateSyncSettings значение !SyncSettingsMT.FrameSyncSettings.Steps.Contains(InSyncStep)
164   Вызывает SyncSettingsMT.FrameSyncSettings.Steps.AddSorted(InSyncStep)
166 Иначе
166   Если (LockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT))
168     Записывает в bShouldUpdateSyncSettings значение !SyncSettingsMT.FrameSyncSettings.Steps.Contains(InSyncStep)
169     Если (bShouldUpdateSyncSettings)
171       Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:AddNewSyncStep(%s)"), *GetName(), GetTEXT(InSyncStep))
174       Вызывает SyncSettingsMT.FrameSyncSettings.Steps.AddSorted(InSyncStep)
176       Если (LockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT))
179         Вызывает ObjectDescMT.Sync.SetSyncStepSettings(SyncSettingsMT)
180         Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT)
183     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalSyncSettingsMT)
187 Если (bShouldUpdateSyncSettings)
189   Вызывает UpdateInterprocessObject()
```

<a id="sym-913787"></a>

## FTextureShareCoreObject::UpdateInterprocessObject

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 193 · function

```
void FTextureShareCoreObject::UpdateInterprocessObject()
```

AST · строки 193–210

```
196 Если (IsSessionActive() && IsActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
198   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
200     Если (FTextureShareCoreInterprocessObject* LocalObject = InterprocessMemory->FindObject(GetObjectDesc()))
202       Вызывает LocalObject->UpdateInterprocessObject(GetObjectDesc(), GetSyncSettings())
206   Вызывает Owner.UnlockInterprocessMemory()
209 Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:UpdateInterprocessObject()"), *GetName())
```

<a id="sym-913788"></a>

## FTextureShareCoreObject::GetFrameSyncSettings

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Settings.cpp, строка 212 · function

```
FTextureShareCoreFrameSyncSettings FTextureShareCoreObject::GetFrameSyncSettings(const ETextureShareFrameSyncTemplate InType) const
```

AST · строки 212–307

```
214 Объявляет — FTextureShareCoreFrameSyncSettings Result;
216 Выбор ветви — switch (InType)
218   Ветка ETextureShareFrameSyncTemplate::Default
219     Вызывает Result.Steps.Append({ // GameThread logic ETextureShareSyncStep::FrameBegin, ETextureShareSyncStep::FramePreSetupBegin, ETextureShareSyncStep::FrameFlush, ETextureShareSyncStep::FrameEnd, // Proxy object sync settings (RenderingThread) ETextureShareSyncStep::FrameProxyBegin, ETextureShareSyncStep::FrameSceneFinalColorEnd, ETextureShareSyncStep::FrameProxyPreRenderEnd, ETextureShareSyncStep::FrameProxyBackBufferReadyToPresentEnd, ETextureShareSyncStep::FrameProxyFlush, ETextureShareSyncStep::FrameProxyEnd })
238     Выходит из ближайшего цикла или switch — break;
240   Ветка ETextureShareFrameSyncTemplate::SDK
241     Вызывает Result.Steps.Append({ // GameThread logic ETextureShareSyncStep::FrameBegin, // Synchronization steps are added upon request from the SDK ETextureShareSyncStep::FrameFlush, ETextureShareSyncStep::FrameEnd, // Proxy object sync settings (RenderingThread) ETextureShareSyncStep::FrameProxyBegin, // Synchronization steps are added upon request from the SDK ETextureShareSyncStep::FrameProxyFlush, ETextureShareSyncStep::FrameProxyEnd })
258     Выходит из ближайшего цикла или switch — break;
260   Ветка ETextureShareFrameSyncTemplate::DisplayCluster
261     Вызывает Result.Steps.Append({ // GameThread logic ETextureShareSyncStep::FrameBegin, ETextureShareSyncStep::FramePreSetupBegin, ETextureShareSyncStep::FrameSetupBegin, ETextureShareSyncStep::FrameFlush, ETextureShareSyncStep::FrameEnd, // Proxy object sync settings (RenderingThread) ETextureShareSyncStep::FrameProxyBegin, ETextureShareSyncStep::FrameProxyPreRenderEnd, ETextureShareSyncStep::FrameProxyRenderEnd, ETextureShareSyncStep::FrameProxyPostWarpEnd, ETextureShareSyncStep::FrameProxyPostRenderEnd, ETextureShareSyncStep::FrameProxyFlush, ETextureShareSyncStep::FrameProxyEnd })
282     Выходит из ближайшего цикла или switch — break;
284   Ветка ETextureShareFrameSyncTemplate::DisplayClusterCrossNode
285     Вызывает Result.Steps.Append({ // GameThread logic ETextureShareSyncStep::FrameBegin, // Synchronization steps are added upon request ETextureShareSyncStep::FrameFlush, ETextureShareSyncStep::FrameEnd, // Proxy object sync settings (RenderingThread) ETextureShareSyncStep::FrameProxyBegin, // Synchronization steps are added upon request ETextureShareSyncStep::FrameProxyFlush, ETextureShareSyncStep::FrameProxyEnd })
298     Выходит из ближайшего цикла или switch — break;
300   Ветка default
301     Вызывает UE_LOGF(LogTextureShareCoreObject, Error, "GetFrameSyncSettings: Not implemented for type '%ls'", GetTEXT(InType))
302     Выходит из ближайшего цикла или switch — break;
306 Возвращает Result
```

<a id="sym-913789"></a>

## FTextureShareCoreObject::GetName

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 22 · function

```
const FString & FTextureShareCoreObject::GetName() const
```

Границы Ctags · строки 22–25

```
24 Возвращает ObjectDescMT.ShareName
```

<a id="sym-913790"></a>

## FTextureShareCoreObject::GetObjectDesc_AnyThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 27 · function

```
const FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc_AnyThread() const
```

AST · строки 27–41

```
29 Объявляет — FTextureShareCoreObjectDesc OutObjectDesc;
30 Если (!IsSessionActive())
32   Записывает в OutObjectDesc значение ObjectDescMT
34 Иначе
34   Если (LockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT))
36     Записывает в OutObjectDesc значение ObjectDescMT
37     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalObjectDescMT)
40 Возвращает OutObjectDesc
```

<a id="sym-913791"></a>

## FTextureShareCoreObject::GetObjectDesc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 43 · function

```
FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc() const
```

Возвращает результат GetObjectDesc_AnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetObjectDesc_AnyThread()
```

<a id="sym-913792"></a>

## FTextureShareCoreObject::GetObjectDesc_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 48 · function

```
FTextureShareCoreObjectDesc FTextureShareCoreObject::GetObjectDesc_RenderThread() const
```

Возвращает результат GetObjectDesc_AnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetObjectDesc_AnyThread()
```

<a id="sym-913793"></a>

## FTextureShareCoreObject::IsActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 53 · function

```
bool FTextureShareCoreObject::IsActive() const
```

AST · строки 53–56

```
55 Возвращает NotificationEvent.IsValid() && Owner.IsActive()
```

<a id="sym-913794"></a>

## FTextureShareCoreObject::IsActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 58 · function

```
bool FTextureShareCoreObject::IsActive_RenderThread() const
```

AST · строки 58–61

```
60 Возвращает NotificationEvent.IsValid() && Owner.IsActive()
```

<a id="sym-913795"></a>

## FTextureShareCoreObject::IsFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 63 · function

```
bool FTextureShareCoreObject::IsFrameSyncActive() const
```

AST · строки 63–66

```
65 Возвращает IsSessionActive() && IsActive() && !IsEmptyFrameConnections()
```

<a id="sym-913796"></a>

## FTextureShareCoreObject::IsFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 68 · function

```
bool FTextureShareCoreObject::IsFrameSyncActive_RenderThread() const
```

AST · строки 68–71

```
70 Возвращает IsSessionActive() && IsActive_RenderThread() && !IsEmptyFrameConnections()
```

<a id="sym-913797"></a>

## FTextureShareCoreObject::IsBeginFrameSyncActive

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 74 · function

```
bool FTextureShareCoreObject::IsBeginFrameSyncActive() const
```

AST · строки 74–93

```
76 Выбор ветви — switch (FrameSyncState)
78   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin
79   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyEnd
80   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameEnd
81   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::Undefined
82   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameSyncLost
83     Выходит из ближайшего цикла или switch — break;
85   Ветка default
87     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:BeginFrameSync() - frame logic broken = %s"), *GetName(), GetTEXT(FrameSyncState))
89     Возвращает false
92 Возвращает true
```

<a id="sym-913798"></a>

## FTextureShareCoreObject::IsBeginFrameSyncActive_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_State.cpp, строка 95 · function

```
bool FTextureShareCoreObject::IsBeginFrameSyncActive_RenderThread() const
```

AST · строки 95–118

```
97 Если (IsEmptyFrameConnections())
99   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:IsBeginFrameSyncActive_RenderThread() - canceled: no connections"), *GetName())
101   Возвращает false
104 Выбор ветви — switch (FrameSyncState)
106   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin
107   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyEnd
109     Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:BeginFrameProxySync() - frame logic broken = %s"), *GetName(), GetTEXT(FrameSyncState))
111     Возвращает false
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
117 Возвращает true
```

<a id="sym-913799"></a>

## FTextureShareCoreObject::FindSkippedSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 24 · function

```
bool FTextureShareCoreObject::FindSkippedSyncStep(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

Возвращает результат FindSkippedSyncStepImpl с аргументами InSyncStep, false, OutSkippedSyncStep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FindSkippedSyncStepImpl(InSyncStep, false, OutSkippedSyncStep)
```

<a id="sym-913800"></a>

## FTextureShareCoreObject::FindSkippedSyncStep_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 29 · function

```
bool FTextureShareCoreObject::FindSkippedSyncStep_RenderThread(const ETextureShareSyncStep InSyncStep,ETextureShareSyncStep & OutSkippedSyncStep)
```

Возвращает результат FindSkippedSyncStepImpl с аргументами InSyncStep, true, OutSkippedSyncStep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FindSkippedSyncStepImpl(InSyncStep, true, OutSkippedSyncStep)
```

<a id="sym-913801"></a>

## FTextureShareCoreObject::FindSkippedSyncStepImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 34 · function

```
bool FTextureShareCoreObject::FindSkippedSyncStepImpl(const ETextureShareSyncStep InSyncStep,bool bIsProxyFrame,ETextureShareSyncStep & OutSkippedSyncStep)
```

AST · строки 34–52

```
37 Вызывает AddNewSyncStep(InSyncStep)
39 Объявляет — const TArraySerializable<ETextureShareSyncStep> SyncSteps = GetSyncSettings().FrameSyncSettings.Steps;
40 Если (const int32 NextStepIndex = SyncSteps.Find(CurrentSyncStep) + 1)
42   Объявляет — const ETextureShareSyncStep FrameEndSyncStep = bIsProxyFrame ? ETextureShareSyncStep::FrameProxyEnd : ETextureShareSyncStep::FrameEnd;
44   Записывает в OutSkippedSyncStep значение SyncSteps[NextStepIndex]
45   Если (OutSkippedSyncStep < InSyncStep && OutSkippedSyncStep < FrameEndSyncStep)
47     Возвращает true
51 Возвращает false
```

<a id="sym-913802"></a>

## FTextureShareCoreObject::FrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 55 · function

```
bool FTextureShareCoreObject::FrameSync(const ETextureShareSyncStep InSyncStep)
```

AST · строки 55–94

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::FrameSync(%s, %s)"), *GetName(), GetTEXT(InSyncStep)))
59 Если (!IsFrameSyncActive())
61   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:FrameSync(%s) failed: no sync for this frame"), *GetName(), GetTEXT(InSyncStep))
63   Возвращает false
66 Если (CurrentSyncStep == InSyncStep)
68   Возвращает true
71 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:FrameSync(%s)"), *GetName(), GetTEXT(InSyncStep))
74 Объявляет — ETextureShareSyncStep SkippedSyncStep;
75 Цикл с условием — while (FindSkippedSyncStep(InSyncStep, SkippedSyncStep))
77   Если (!DoFrameSync(SkippedSyncStep))
79     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:FrameSync(%s) failed handle skipped syncstep '%s'"), *GetName(), GetTEXT(InSyncStep), GetTEXT(SkippedSyncStep))
81     Возвращает false
86 Если (!DoFrameSync(InSyncStep))
88   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:FrameSync(%s) failed"), *GetName(), GetTEXT(InSyncStep))
90   Возвращает false
93 Возвращает true
```

<a id="sym-913803"></a>

## FTextureShareCoreObject::FrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 96 · function

```
bool FTextureShareCoreObject::FrameSync_RenderThread(const ETextureShareSyncStep InSyncStep)
```

AST · строки 96–136

```
98 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::FrameSync_RenderThread(%s, %s)"), *GetName(), GetTEXT(InSyncStep)))
100 Если (!IsFrameSyncActive_RenderThread())
102   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:FrameSync_RenderThread(%s) failed: no sync for this frame"), *GetName(), GetTEXT(InSyncStep))
104   Возвращает false
107 Если (CurrentSyncStep == InSyncStep)
110   Возвращает true
113 Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:FrameSync_RenderThread(%s)"), *GetName(), GetTEXT(InSyncStep))
116 Объявляет — ETextureShareSyncStep SkippedSyncStep;
117 Цикл с условием — while (FindSkippedSyncStep(InSyncStep, SkippedSyncStep))
119   Если (!DoFrameSync_RenderThread(SkippedSyncStep))
121     Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:FrameSync_RenderThread(%s) failed handle skipped syncstep '%s'"), *GetName(), GetTEXT(InSyncStep), GetTEXT(SkippedSyncStep))
123     Возвращает false
128 Если (!DoFrameSync_RenderThread(InSyncStep))
130   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:FrameSync_RenderThread(%s) failed"), *GetName(), GetTEXT(InSyncStep))
132   Возвращает false
135 Возвращает true
```

<a id="sym-913804"></a>

## FTextureShareCoreObject::BeginFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 138 · function

```
bool FTextureShareCoreObject::BeginFrameSync()
```

AST · строки 138–164

```
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::BeginFrameSync(%s)"), *GetName()))
142 Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:BeginFrameSync()"), *GetName())
144 Если (!IsBeginFrameSyncActive())
146   Возвращает false
150 Вызывает Data.ResetData()
153 Если (!ConnectFrameProcesses())
155   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:BeginFrameSync() failed"), *GetName())
157   Возвращает false
160 Вызывает SetCurrentSyncStep(ETextureShareSyncStep::FrameBegin)
161 Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameBegin)
163 Возвращает true
```

<a id="sym-913805"></a>

## FTextureShareCoreObject::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 166 · function

```
bool FTextureShareCoreObject::BeginFrameSync_RenderThread()
```

AST · строки 166–191

```
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::BeginFrameSync_RenderThread(%s)"), *GetName()))
170 Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:BeginFrameSync_RenderThread()"), *GetName())
172 Если (!IsBeginFrameSyncActive_RenderThread())
174   Возвращает false
177 Если (!IsFrameSyncActive_RenderThread())
179   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:BeginFrameSync_RenderThread() failed: no sync for this frame"), *GetName())
181   Возвращает false
185 Вызывает ProxyData.ResetProxyData()
187 Вызывает SetCurrentSyncStep(ETextureShareSyncStep::FrameProxyBegin)
188 Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin)
190 Возвращает true
```

<a id="sym-913806"></a>

## FTextureShareCoreObject::EndFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 193 · function

```
bool FTextureShareCoreObject::EndFrameSync()
```

AST · строки 193–219

```
195 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::EndFrameSync(%s)"), *GetName()))
197 Если (!IsFrameSyncActive())
199   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:EndFrameSync() failed: no sync for this frame"), *GetName())
201   Возвращает false
204 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:EndFrameSync()"), *GetName())
207 Если (!FrameSync(ETextureShareSyncStep::FrameFlush) || FrameSyncState != ETextureShareCoreInterprocessObjectFrameSyncState::FrameBegin)
210   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:EndFrameSync() - failed"), *GetName())
212   Возвращает false
215 Вызывает SetCurrentSyncStep(ETextureShareSyncStep::FrameEnd)
216 Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameEnd)
218 Возвращает true
```

<a id="sym-913807"></a>

## FTextureShareCoreObject::EndFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 221 · function

```
bool FTextureShareCoreObject::EndFrameSync_RenderThread()
```

AST · строки 221–255

```
223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::EndFrameSync_RenderThread(%s)"), *GetName()))
225 Если (!IsFrameSyncActive_RenderThread())
227   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:EndFrameSync_RenderThread() failed: no sync for this frame"), *GetName())
229   Возвращает false
232 Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:EndFrameSync_RenderThread()"), *GetName())
235 Если (!FrameSync_RenderThread(ETextureShareSyncStep::FrameProxyFlush) || FrameSyncState != ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin)
238   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:EndFrameSync_RenderThread() - failed"), *GetName())
240   Возвращает false
244 Если (!DisconnectFrameProcesses())
246   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:EndFrameSync_RenderThread() DisconnectFrameProcesses failed"), *GetName())
248   Возвращает false
251 Вызывает SetCurrentSyncStep(ETextureShareSyncStep::FrameProxyEnd)
252 Вызывает SetFrameSyncState(ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyEnd)
254 Возвращает true
```

<a id="sym-913808"></a>

## FTextureShareCoreObject::DoFrameSync

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 258 · function

```
bool FTextureShareCoreObject::DoFrameSync(const ETextureShareSyncStep InSyncStep)
```

AST · строки 258–319

```
260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::DoFrameSync(%s, %s)"), *GetName(), GetTEXT(InSyncStep)))
262 Если (InSyncStep == ETextureShareSyncStep::FrameFlush)
265   Возвращает true
268 Если (!IsFrameSyncActive())
270   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:DoFrameSync(%s) - disabled sync"), *GetName(), GetTEXT(InSyncStep))
272   Возвращает false
275 Если (!TryEnterSyncBarrier(InSyncStep))
277   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:DoFrameSync(%s) - failed entering to barriers"), *GetName(), GetTEXT(InSyncStep))
279   Возвращает false
282 Если (!PrepareSyncBarrierPass(InSyncStep))
285   Вызывает SetCurrentSyncStep(InSyncStep)
286   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:DoFrameSync(%s) - Skipped"), *GetName(), GetTEXT(InSyncStep))
288   Возвращает true
291 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:DoFrameSync(%s)"), *GetName(), GetTEXT(InSyncStep))
294 Вызывает SendFrameData()
297 Если (!SyncBarrierPass(InSyncStep, ETextureShareSyncPass::Enter))
299   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:DoFrameSync(%s) - Enter barrier failed"), *GetName(), GetTEXT(InSyncStep))
301   Возвращает false
305 Вызывает ReceiveFrameData()
308 Вызывает SetCurrentSyncStep(InSyncStep)
311 Если (!SyncBarrierPass(InSyncStep, ETextureShareSyncPass::Exit))
313   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:DoFrameSync(%s) - Exit barrier failed"), *GetName(), GetTEXT(InSyncStep))
315   Возвращает false
318 Возвращает true
```

<a id="sym-913809"></a>

## FTextureShareCoreObject::DoFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 321 · function

```
bool FTextureShareCoreObject::DoFrameSync_RenderThread(const ETextureShareSyncStep InSyncStep)
```

AST · строки 321–383

```
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TextureShareCore::DoFrameSync_RenderThread(%s, %s)"), *GetName(), GetTEXT(InSyncStep)))
325 Если (InSyncStep == ETextureShareSyncStep::FrameProxyFlush)
328   Возвращает true
331 Если (!IsFrameSyncActive_RenderThread())
333   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:FrameSync_RenderThread(%s) - disabled sync"), *GetName(), GetTEXT(InSyncStep))
335   Возвращает false
338 Если (!TryEnterSyncBarrier(InSyncStep))
340   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:FrameSync_RenderThread(%s)  - failed entering to barriers"), *GetName(), GetTEXT(InSyncStep))
342   Возвращает false
345 Если (!PrepareSyncBarrierPass_RenderThread(InSyncStep))
347   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:FrameSync_RenderThread(%s) - Skipped"), *GetName(), GetTEXT(InSyncStep))
349   Вызывает SetCurrentSyncStep(InSyncStep)
352   Возвращает true
355 Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Log, TEXT("%s:DoFrameSync_RenderThread(%s)"), *GetName(), GetTEXT(InSyncStep))
358 Вызывает SendFrameProxyData_RenderThread()
361 Если (!SyncBarrierPass_RenderThread(InSyncStep, ETextureShareSyncPass::Enter))
363   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:DoFrameSync_RenderThread(%s) - Enter barrier failed"), *GetName(), GetTEXT(InSyncStep))
365   Возвращает false
369 Вызывает ReceiveFrameProxyData_RenderThread()
372 Вызывает SetCurrentSyncStep(InSyncStep)
375 Если (!SyncBarrierPass_RenderThread(InSyncStep, ETextureShareSyncPass::Exit))
377   Вызывает UE_TS_LOG(LogTextureShareCoreProxyObjectSync, Error, TEXT("%s:DoFrameSync_RenderThread(%s) - Exit barrier failed"), *GetName(), GetTEXT(InSyncStep))
379   Возвращает false
382 Возвращает true
```

<a id="sym-913810"></a>

## FTextureShareCoreObject::SetCurrentSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 386 · function

```
void FTextureShareCoreObject::SetCurrentSyncStep(const ETextureShareSyncStep InCurrentSyncStep)
```

AST · строки 386–391

```
388 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:SetCurrentSyncStep(%s->%s)"), *GetName(), GetTEXT(CurrentSyncStep), GetTEXT(InCurrentSyncStep))
390 Записывает в CurrentSyncStep значение InCurrentSyncStep
```

<a id="sym-913811"></a>

## FTextureShareCoreObject::SetFrameSyncState

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 393 · function

```
void FTextureShareCoreObject::SetFrameSyncState(const ETextureShareCoreInterprocessObjectFrameSyncState InFrameSyncState)
```

AST · строки 393–398

```
395 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:SetFrameSyncState(%s->%s)"), *GetName(), GetTEXT(FrameSyncState), GetTEXT(InFrameSyncState))
397 Записывает в FrameSyncState значение InFrameSyncState
```

<a id="sym-913812"></a>

## FTextureShareCoreObject::UpdateLastAccessTime

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 401 · function

```
void FTextureShareCoreObject::UpdateLastAccessTime() const
```

AST · строки 401–416

```
403 Если (IsSessionActive() && IsActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
405   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
408     Если (FTextureShareCoreInterprocessObject* InterprocessObject = InterprocessMemory->FindObject(GetObjectDesc()))
410       Вызывает InterprocessObject->Sync.UpdateLastAccessTime()
414   Вызывает Owner.UnlockInterprocessMemory()
```

<a id="sym-913813"></a>

## FTextureShareCoreObject::ReleaseSyncData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 418 · function

```
void FTextureShareCoreObject::ReleaseSyncData()
```

AST · строки 418–428

```
420 Вызывает UE_TS_LOG(LogTextureShareCoreObject, Log, TEXT("%s:ReleaseSyncData()"), *GetName())
422 Вызывает ResetFrameConnections()
424 Записывает в FrameSyncState значение ETextureShareCoreInterprocessObjectFrameSyncState::Undefined
425 Записывает в CurrentSyncStep значение ETextureShareSyncStep::Undefined
427 Вызывает CachedNotificationEvents.Empty()
```

<a id="sym-913814"></a>

## FTextureShareCoreObject::GetConnectedInterprocessObjects

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 431 · function

```
TArraySerializable<FTextureShareCoreObjectDesc> FTextureShareCoreObject::GetConnectedInterprocessObjects() const
```

Возвращает результат GetFrameConnections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает GetFrameConnections()
```

<a id="sym-913815"></a>

## FTextureShareCoreObject::UpdateFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 436 · function

```
void FTextureShareCoreObject::UpdateFrameConnections(FTextureShareCoreInterprocessMemory & InterprocessMemory)
```

AST · строки 436–444

```
438 Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
440   Вызывает InterprocessMemory.UpdateFrameConnections(FrameConnectionsMT)
442   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
```

<a id="sym-913816"></a>

## FTextureShareCoreObject::FindFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 446 · function

```
int32 FTextureShareCoreObject::FindFrameConnections(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject)
```

AST · строки 446–457

```
448 Объявляет — int32 ProcessNum = 0;
449 Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
451   Записывает в ProcessNum значение InterprocessMemory.FindConnectableObjects(FrameConnectionsMT, LocalObject)
453   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
456 Возвращает ProcessNum
```

<a id="sym-913817"></a>

## FTextureShareCoreObject::SetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 459 · function

```
void FTextureShareCoreObject::SetFrameConnections(const TArraySerializable<FTextureShareCoreObjectDesc> & InNewFrameConnections)
```

AST · строки 459–467

```
461 Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
463   Записывает в FrameConnectionsMT значение InNewFrameConnections
465   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
```

<a id="sym-913818"></a>

## FTextureShareCoreObject::ResetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 469 · function

```
void FTextureShareCoreObject::ResetFrameConnections()
```

AST · строки 469–481

```
471 Если (!IsSessionActive())
473   Вызывает FrameConnectionsMT.Reset()
475 Иначе
475   Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
477     Вызывает FrameConnectionsMT.Reset()
479     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
```

<a id="sym-913819"></a>

## FTextureShareCoreObject::IsEmptyFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 483 · function

```
bool FTextureShareCoreObject::IsEmptyFrameConnections() const
```

AST · строки 483–494

```
485 Объявляет — bool bIsEmptyFrameConnections = true;
486 Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
488   Записывает в bIsEmptyFrameConnections значение FrameConnectionsMT.IsEmpty()
490   Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
493 Возвращает bIsEmptyFrameConnections
```

<a id="sym-913820"></a>

## FTextureShareCoreObject::GetFrameConnections

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_Sync.cpp, строка 496 · function

```
const TArraySerializable<FTextureShareCoreObjectDesc> FTextureShareCoreObject::GetFrameConnections() const
```

AST · строки 496–511

```
498 Объявляет — TArraySerializable<FTextureShareCoreObjectDesc> OutFrameConnections;
499 Если (!IsSessionActive())
501   Записывает в OutFrameConnections значение FrameConnectionsMT
503 Иначе
503   Если (LockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT))
505     Записывает в OutFrameConnections значение FrameConnectionsMT
507     Вызывает UnlockThreadMutex(ETextureShareThreadMutex::InternalFrameConnectionsMT)
510 Возвращает OutFrameConnections
```

<a id="sym-913821"></a>

## FTextureShareCoreObject::BeginSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 22 · function

```
bool FTextureShareCoreObject::BeginSyncBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 22–32

```
24 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:BeginSyncBarrier(%s[%s]) %s In << %s >>"), *GetName(), GetTEXT(InSyncStep), GetTEXT(InSyncPass), *ToString(LocalObject), *ToString(GetFrameConnections()))
26 Если (LocalObject.Sync.BeginSyncBarrier(InSyncStep, InSyncPass, FindNextSyncStep(InSyncStep)))
28   Возвращает true
31 Возвращает false
```

<a id="sym-913822"></a>

## FTextureShareCoreObject::AcceptSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 34 · function

```
bool FTextureShareCoreObject::AcceptSyncBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 34–45

```
36 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:AcceptSyncBarrier(%s[%s]) %s In << %s >>"), *GetName(), GetTEXT(InSyncStep), GetTEXT(InSyncPass), *ToString(LocalObject), *ToString(GetFrameConnections()))
38 Если (LocalObject.Sync.AcceptSyncBarrier(InSyncStep, InSyncPass))
40   Возвращает true
44 Возвращает false
```

<a id="sym-913823"></a>

## FTextureShareCoreObject::PrepareSyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 47 · function

```
bool FTextureShareCoreObject::PrepareSyncBarrierPass(const ETextureShareSyncStep InSyncStep)
```

AST · строки 47–65

```
49 Объявляет — bool bResult = false;
52 Если (IsFrameSyncActive() && !IsEmptyFrameConnections() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
54   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
56     Вызывает UpdateFrameConnections(*InterprocessMemory)
58     Записывает в bResult значение InterprocessMemory->IsUsedSyncBarrierPass(GetFrameConnections(), InSyncStep)
61   Вызывает Owner.UnlockInterprocessMemory()
64 Возвращает bResult
```

<a id="sym-913824"></a>

## FTextureShareCoreObject::PrepareSyncBarrierPass_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 67 · function

```
bool FTextureShareCoreObject::PrepareSyncBarrierPass_RenderThread(const ETextureShareSyncStep InSyncStep)
```

AST · строки 67–85

```
69 Объявляет — bool bResult = false;
72 Если (IsFrameSyncActive_RenderThread() && !IsEmptyFrameConnections() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
74   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
76     Вызывает UpdateFrameConnections(*InterprocessMemory)
78     Записывает в bResult значение InterprocessMemory->IsUsedSyncBarrierPass(GetFrameConnections(), InSyncStep)
81   Вызывает Owner.UnlockInterprocessMemory()
84 Возвращает bResult
```

<a id="sym-913825"></a>

## FTextureShareCoreObject::TryEnterSyncBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 87 · function

```
bool FTextureShareCoreObject::TryEnterSyncBarrier(const ETextureShareSyncStep InSyncStep) const
```

AST · строки 87–128

```
89 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:TryEnterSyncBarrier(%s)"), *GetName(), GetTEXT(InSyncStep))
91 Выбор ветви — switch (FrameSyncState)
93   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameBegin
94     Если ((InSyncStep > ETextureShareSyncStep::FrameBegin) && (InSyncStep < ETextureShareSyncStep::FrameEnd))
96       Если (GetSyncSettings().FrameSyncSettings.Steps.Contains(InSyncStep))
98         Возвращает true
101       Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s: Unsupported Frame sync pass '%s' - Ignored - sync logic broken"), *GetName(), GetTEXT(InSyncStep))
103       Возвращает false
105     Выходит из ближайшего цикла или switch — break;
107   Ветка ETextureShareCoreInterprocessObjectFrameSyncState::FrameProxyBegin
108     Если ((InSyncStep > ETextureShareSyncStep::FrameProxyBegin) && (InSyncStep < ETextureShareSyncStep::FrameProxyEnd))
110       Если (GetSyncSettings().FrameSyncSettings.Steps.Contains(InSyncStep))
112         Возвращает true
115       Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s: Unsupported FrameProxy sync pass '%s' - Ignored - sync logic broken"), *GetName(), GetTEXT(InSyncStep))
117       Возвращает false
119     Выходит из ближайшего цикла или switch — break;
121   Ветка default
122     Выходит из ближайшего цикла или switch — break;
125 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:TryEnterSyncBarrier(%s) - Skip sync step - %s"), *GetName(), GetTEXT(InSyncStep), GetTEXT(FrameSyncState))
127 Возвращает false
```

<a id="sym-913826"></a>

## FTextureShareCoreObject::TryFrameProcessesBarrier

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 130 · function

```
bool FTextureShareCoreObject::TryFrameProcessesBarrier(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 130–187

```
133 Вызывает LocalObject.Sync.UpdateLastAccessTime()
135 Если (IsEmptyFrameConnections())
137   Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:TryFrameProcessesBarrier(%s) Failed"), *GetName(), *ToString(LocalObject))
139   Возвращает false
142 Ветка препроцессора — #if TEXTURESHARECORE_BARRIER_DEBUGLOG
143   Вызывает UpdateFrameConnections(InterprocessMemory)
144   Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:TryFrameProcessesBarrier(%s) %s"), *GetName(), *ToString(LocalObject), *ToString(GetFrameConnections()))
148 Объявляет — const ETextureShareInterprocessObjectSyncBarrierState BarrierState = InterprocessMemory.GetBarrierState(LocalObject, GetFrameConnections());
149 Выбор ветви — switch (BarrierState)
151   Ветка ETextureShareInterprocessObjectSyncBarrierState::Accept
153     Если (LocalObject.Sync.IsBarrierCompleted(InSyncStep, InSyncPass))
157       Если (InSyncPass == ETextureShareSyncPass::Exit)
159         Вызывает AcceptSyncBarrier(InterprocessMemory, LocalObject, InSyncStep, ETextureShareSyncPass::Complete)
162       Возвращает false
166     Вызывает AcceptSyncBarrier(InterprocessMemory, LocalObject, InSyncStep, InSyncPass)
169     Возвращает true
171   Ветка ETextureShareInterprocessObjectSyncBarrierState::Wait
173     Возвращает true
175   Ветка ETextureShareInterprocessObjectSyncBarrierState::ObjectLost
176   Ветка ETextureShareInterprocessObjectSyncBarrierState::FrameSyncLost
177   Ветка default
178     Выходит из ближайшего цикла или switch — break;
181 Вызывает HandleFrameLost(InterprocessMemory, LocalObject)
183 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:TryFrameProcessesBarrier(%s) BarrierState Failed"), *GetName(), *ToString(LocalObject))
186 Возвращает false
```

<a id="sym-913827"></a>

## FTextureShareCoreObject::SyncBarrierPass

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 189 · function

```
bool FTextureShareCoreObject::SyncBarrierPass(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 189–218

```
191 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:SyncBarrierPass(%s, %s)"), *GetName(), GetTEXT(InSyncStep), GetTEXT(InSyncPass))
193 Объявляет — bool bBarrierResult = false;
194 Если (IsFrameSyncActive() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
196   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
198     Если (FTextureShareCoreInterprocessObject* LocalObject = InterprocessMemory->FindObject(GetObjectDesc()))
200       Записывает в bBarrierResult значение SyncBarrierPassImpl(*InterprocessMemory, *LocalObject, InSyncStep, InSyncPass)
201     Операция — ;
205   Вызывает SendNotificationEvents(false)
207   Вызывает Owner.UnlockInterprocessMemory()
210 Если (bBarrierResult)
212   Возвращает true
215 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:SyncBarrierPass()  FAILED"), *GetName())
217 Возвращает false
```

<a id="sym-913828"></a>

## FTextureShareCoreObject::SyncBarrierPass_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 220 · function

```
bool FTextureShareCoreObject::SyncBarrierPass_RenderThread(const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 220–249

```
222 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:SyncBarrierPass_RenderThread(%s, %s)"), *GetName(), GetTEXT(InSyncStep), GetTEXT(InSyncPass))
224 Объявляет — bool bBarrierResult = false;
225 Если (IsFrameSyncActive_RenderThread() && Owner.LockInterprocessMemory(GetTimeOutSettings().MemoryMutexTimeout))
227   Если (FTextureShareCoreInterprocessMemory* InterprocessMemory = Owner.GetInterprocessMemory())
229     Если (FTextureShareCoreInterprocessObject* LocalObject = InterprocessMemory->FindObject(GetObjectDesc()))
231       Записывает в bBarrierResult значение SyncBarrierPassImpl(*InterprocessMemory, *LocalObject, InSyncStep, InSyncPass)
232     Операция — ;
236   Вызывает SendNotificationEvents(false)
238   Вызывает Owner.UnlockInterprocessMemory()
241 Если (bBarrierResult)
243   Возвращает true
246 Вызывает UE_TS_BARRIER_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:SyncBarrierPass_RenderThread()  FAILED"), *GetName())
248 Возвращает false
```

<a id="sym-913829"></a>

## FTextureShareCoreObject::SyncBarrierPassImpl

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 251 · function

```
bool FTextureShareCoreObject::SyncBarrierPassImpl(FTextureShareCoreInterprocessMemory & InterprocessMemory,FTextureShareCoreInterprocessObject & LocalObject,const ETextureShareSyncStep InSyncStep,const ETextureShareSyncPass InSyncPass)
```

AST · строки 251–280

```
254 Вызывает BeginSyncBarrier(InterprocessMemory, LocalObject, InSyncStep, InSyncPass)
257 Объявляет — FTextureShareCoreObjectTimeout FrameSyncTimer(GetTimeOutSettings().FrameSyncTimeOut, GetTimeOutSettings().FrameSyncTimeOutSplit);
260 Цикл с условием — while (TryFrameProcessesBarrier(InterprocessMemory, LocalObject, InSyncStep, InSyncPass))
263   Если (FrameSyncTimer.IsTimeOut())
265     Вызывает HandleFrameLost(InterprocessMemory, LocalObject)
267     Возвращает false
271   Если (!TryWaitFrameProcesses(FrameSyncTimer.GetRemainMaxMillisecondsToWait()))
273     Вызывает HandleFrameLost(InterprocessMemory, LocalObject)
275     Возвращает false
279 Возвращает LocalObject.IsEnabled() && !IsEmptyFrameConnections()
```

<a id="sym-913830"></a>

## FTextureShareCoreObject::FindNextSyncStep

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_SyncBarrier.cpp, строка 282 · function

```
ETextureShareSyncStep FTextureShareCoreObject::FindNextSyncStep(const ETextureShareSyncStep InSyncStep) const
```

AST · строки 282–326

```
284 Объявляет — const TArray<ETextureShareSyncStep> SyncSteps = GetSyncSettings().FrameSyncSettings.Steps;
285 Если (SyncSteps.IsEmpty() == false)
287   Объявляет — int32 Index = (InSyncStep == ETextureShareSyncStep::InterprocessConnection) ? 0 : SyncSteps.Find(InSyncStep);
288   Если (Index != INDEX_NONE)
290     Цикл с условием — while (++Index < SyncSteps.Num())
292       Объявляет — const ETextureShareSyncStep NextStep = SyncSteps[Index];
293       Выбор ветви — switch (NextStep)
295         Ветка ETextureShareSyncStep::FrameBegin
296         Ветка ETextureShareSyncStep::FrameEnd
297         Ветка ETextureShareSyncStep::FrameProxyBegin
298         Ветка ETextureShareSyncStep::FrameProxyEnd
299         Ветка ETextureShareSyncStep::Undefined
301           Выходит из ближайшего цикла или switch — break;
303         Ветка default
304           Если (IsEmptyFrameConnections())
306             Возвращает NextStep
310           Перебор — for (const FTextureShareCoreObjectDesc& ObjIt : GetFrameConnections())
312             Если (ObjIt.Sync.IsStepEnabled(NextStep))
314               Возвращает NextStep
321     Возвращает ETextureShareSyncStep::InterprocessConnection
325 Возвращает ETextureShareSyncStep::Undefined
```

<a id="sym-913831"></a>

## UE::TextureShareCore::Helpers::IsThreadMutexEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 33 · function

```
bool UE::TextureShareCore::Helpers::IsThreadMutexEnabled(const ETextureShareThreadMutex InThreadMutex)
```

AST · строки 33–44

```
35 Выбор ветви — switch (InThreadMutex)
37   Ветка ETextureShareThreadMutex::InternalObjectDescMT
38   Ветка ETextureShareThreadMutex::InternalFrameConnectionsMT
39   Ветка ETextureShareThreadMutex::InternalSyncSettingsMT
40     Возвращает GTextureShareMultithreadDataLock != 0
43 Возвращает true
```

<a id="sym-913832"></a>

## FTextureShareCoreObject::LockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 50 · function

```
bool FTextureShareCoreObject::LockThreadMutex(const ETextureShareThreadMutex InThreadMutex,bool bForceLockNoWait) const
```

AST · строки 50–94

```
52 Если (!UE::TextureShareCore::Helpers::IsThreadMutexEnabled(InThreadMutex))
54   Возвращает true
57 Объявляет — TSharedPtr<FTextureShareCoreInterprocessMutex, ESPMode::ThreadSafe> ThreadMutex = GetThreadMutex(InThreadMutex);
58 Если (!ThreadMutex.IsValid())
60   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:LockThreadMutex(%s) Mutex object not exist"), *GetName(), GetTEXT(InThreadMutex))
62   Возвращает true
65 Если (bForceLockNoWait)
67   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:LockThreadMutex(%s) ForceLock"), *GetName(), GetTEXT(InThreadMutex))
69   Возвращает ThreadMutex->LockMutex(0)
72 Если (InThreadMutex < ETextureShareThreadMutex::MAX_LOG)
74   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, VeryVerbose, TEXT("%s:LockThreadMutex(%s) try"), *GetName(), GetTEXT(InThreadMutex))
77 Если (ThreadMutex->LockMutex(GetTimeOutSettings().ThreadMutexTimeout))
79   Если (InThreadMutex < ETextureShareThreadMutex::MAX_LOG)
81     Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:LockThreadMutex(%s)"), *GetName(), GetTEXT(InThreadMutex))
84   Возвращает true
88 Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:LockThreadMutex(%s) DEADLOCK"), *GetName(), GetTEXT(InThreadMutex))
91 Вызывает ThreadMutex->UnlockMutex()
93 Возвращает false
```

<a id="sym-913833"></a>

## FTextureShareCoreObject::UnlockThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 96 · function

```
bool FTextureShareCoreObject::UnlockThreadMutex(const ETextureShareThreadMutex InThreadMutex) const
```

AST · строки 96–119

```
98 Если (!UE::TextureShareCore::Helpers::IsThreadMutexEnabled(InThreadMutex))
100   Возвращает true
103 Объявляет — TSharedPtr<FTextureShareCoreInterprocessMutex, ESPMode::ThreadSafe> ThreadMutex = GetThreadMutex(InThreadMutex);
104 Если (!ThreadMutex.IsValid())
106   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Error, TEXT("%s:UnlockThreadMutex(%s) Mutex object not exist"), *GetName(), GetTEXT(InThreadMutex))
108   Возвращает true
111 Если (InThreadMutex < ETextureShareThreadMutex::MAX_LOG)
113   Вызывает UE_TS_LOG(LogTextureShareCoreObjectSync, Log, TEXT("%s:UnlockThreadMutex(%s)"), *GetName(), GetTEXT(InThreadMutex))
116 Вызывает ThreadMutex->UnlockMutex()
118 Возвращает true
```

<a id="sym-913834"></a>

## FTextureShareCoreObject::InitializeThreadMutexes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 122 · function

```
void FTextureShareCoreObject::InitializeThreadMutexes()
```

AST · строки 122–132

```
124 Цикл — for (int32 Index = 0; Index < (uint8)ETextureShareThreadMutex::COUNT; Index++)
126   Вызывает ThreadMutexes.Add(MakeShared<FTextureShareCoreInterprocessMutex, ESPMode::ThreadSafe>())
127   Если (ThreadMutexes.Last().IsValid())
129     Вызывает ThreadMutexes.Last()->Initialize()
```

<a id="sym-913835"></a>

## FTextureShareCoreObject::GetThreadMutex

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 134 · function

```
TSharedPtr<FTextureShareCoreInterprocessMutex,ESPMode::ThreadSafe> FTextureShareCoreObject::GetThreadMutex(const ETextureShareThreadMutex InThreadMutex) const
```

AST · строки 134–146

```
136 Объявляет — const uint8 ThreadMutexIndex = (uint8)InThreadMutex;
137 Если (ThreadMutexes.IsValidIndex(ThreadMutexIndex))
139   Если (ThreadMutexes[ThreadMutexIndex].IsValid() && ThreadMutexes[ThreadMutexIndex]->IsValid())
141     Возвращает ThreadMutexes[ThreadMutexIndex]
145 Возвращает nullptr
```

<a id="sym-913836"></a>

## FTextureShareCoreObject::ReleaseThreadMutexes

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Object/TextureShareCoreObject_ThreadMutex.cpp, строка 148 · function

```
void FTextureShareCoreObject::ReleaseThreadMutexes()
```

Передаёт управление ThreadMutexes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает ThreadMutexes.Empty()
```

<a id="sym-913837"></a>

## ITextureShareSerialize::~ITextureShareSerialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 26 · prototype

```
ITextureShareSerialize::~ITextureShareSerialize()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913838"></a>

## ITextureShareSerialize::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 27 · prototype

```
ITextureShareSerializeStream & ITextureShareSerialize::Serialize(ITextureShareSerializeStream & Stream)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913839"></a>

## ITextureShareSerializeStream::~ITextureShareSerializeStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 36 · prototype

```
ITextureShareSerializeStream::~ITextureShareSerializeStream()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913840"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 40 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ITextureShareSerialize & InOutData)
```

Явное объявление · строки 40–40

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913841"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 44 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(int8 & In)
```

Явное объявление · строки 44–44

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913842"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 45 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(int16 & In)
```

Явное объявление · строки 45–45

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913843"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 46 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(int32 & In)
```

Явное объявление · строки 46–46

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913844"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 47 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(int64 & In)
```

Явное объявление · строки 47–47

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913845"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 49 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(uint8 & In)
```

Явное объявление · строки 49–49

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913846"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 50 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(uint16 & In)
```

Явное объявление · строки 50–50

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913847"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 51 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(uint32 & In)
```

Явное объявление · строки 51–51

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913848"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 52 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(uint64 & In)
```

Явное объявление · строки 52–52

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913849"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 54 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(float & In)
```

Явное объявление · строки 54–54

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913850"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 55 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(double & In)
```

Явное объявление · строки 55–55

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913851"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 56 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(bool & In)
```

Явное объявление · строки 56–56

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913852"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 60 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareFrameSyncTemplate & In)
```

Явное объявление · строки 60–60

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913853"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 61 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareSyncPass & In)
```

Явное объявление · строки 61–61

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913854"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 62 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareSyncState & In)
```

Явное объявление · строки 62–62

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913855"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 64 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareSyncStep & In)
```

Явное объявление · строки 64–64

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913856"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 65 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareResourceType & In)
```

Явное объявление · строки 65–65

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913857"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 67 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareTextureOp & In)
```

Явное объявление · строки 67–67

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913858"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 68 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareEyeType & In)
```

Явное объявление · строки 68–68

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913859"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 69 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareProcessType & In)
```

Явное объявление · строки 69–69

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913860"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 70 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareDeviceType & In)
```

Явное объявление · строки 70–70

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913861"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 72 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareCoreSceneViewManualProjectionType & In)
```

Явное объявление · строки 72–72

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913862"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 73 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareViewRotationDataType & In)
```

Явное объявление · строки 73–73

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913863"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 74 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(ETextureShareViewLocationDataType & In)
```

Явное объявление · строки 74–74

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913864"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 78 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(EPixelFormat & In)
```

Явное объявление · строки 78–78

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913865"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 79 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(DXGI_FORMAT & In)
```

Явное объявление · строки 79–79

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913866"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 83 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FString & InOutData)
```

Явное объявление · строки 83–83

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913867"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 84 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FVector & InOutData)
```

Явное объявление · строки 84–84

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913868"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 85 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FVector2D & InOutData)
```

Явное объявление · строки 85–85

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913869"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 86 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FRotator & InOutData)
```

Явное объявление · строки 86–86

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913870"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 87 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FQuat & InOutData)
```

Явное объявление · строки 87–87

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913871"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 88 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FMatrix & InOutData)
```

Явное объявление · строки 88–88

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913872"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 89 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FIntRect & InOutData)
```

Явное объявление · строки 89–89

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913873"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 90 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FIntPoint & InOutData)
```

Явное объявление · строки 90–90

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913874"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 91 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(FGuid & InOutData)
```

Явное объявление · строки 91–91

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913875"></a>

## ITextureShareSerializeStream::operator <<

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 92 · prototype

```
ITextureShareSerializeStream & ITextureShareSerializeStream::operator <<(Windows::HANDLE & InOutData)
```

Явное объявление · строки 92–92

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-913876"></a>

## ITextureShareSerializeStream::IsWriteStream

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 95 · prototype

```
bool ITextureShareSerializeStream::IsWriteStream() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913877"></a>

## ITextureShareSerializeStream::SerializeData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 96 · function

```
ITextureShareSerializeStream & ITextureShareSerializeStream::SerializeData(void *,const uint32_t)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 96–99

```
98 Возвращает *this
```

<a id="sym-913878"></a>

## ITextureShareSerializeStream::SerializeData

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/ITextureShareSerialize.h, строка 101 · function

```
ITextureShareSerializeStream & ITextureShareSerializeStream::SerializeData(const void *,const uint32_t)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 101–104

```
103 Возвращает *this
```

<a id="sym-913879"></a>

## TextureShareCoreForward

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 18 · function

```
T && TextureShareCoreForward(typename TTextureShareCoreRemoveReference<T>::Type & Obj)
```

Границы Ctags · строки 18–21

```
20 Возвращает (T&&)Obj
```

<a id="sym-913880"></a>

## TextureShareCoreForward

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 24 · function

```
T && TextureShareCoreForward(typename TTextureShareCoreRemoveReference<T>::Type && Obj)
```

Границы Ctags · строки 24–27

```
26 Возвращает (T&&)Obj
```

<a id="sym-913881"></a>

## TextureShareCoreInvoke

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 34 · function

```
decltype(TextureShareCoreForward<FuncType> (Func)(TextureShareCoreForward<ArgTypes> (Args)...)) TextureShareCoreInvoke(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 34–38

```
37 Возвращает TextureShareCoreForward<FuncType>(Func)(TextureShareCoreForward<ArgTypes>(Args)...)
```

<a id="sym-913882"></a>

## TArraySerializable::Serialize

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 49 · function

```
ITextureShareSerializeStream & TArraySerializable::Serialize(ITextureShareSerializeStream & Stream)
```

Границы Ctags · строки 49–65

```
51 Объявляет — uint32 ItemsCount = this->Num();
52 Операция — Stream << ItemsCount
54 Если (!Stream.IsWriteStream())
56   Вызывает this->AddDefaulted(ItemsCount)
59 Перебор — for (T& It : *this)
61   Операция — Stream << It
64 Возвращает Stream
```

<a id="sym-913883"></a>

## TArraySerializable::AppendSorted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 69 · function

```
void TArraySerializable::AppendSorted(const TArray<T> & InArrayValues)
```

AST · строки 69–75

```
71 Перебор — for (const T& ValueIt : InArrayValues)
73   Вызывает AddSorted(ValueIt)
```

<a id="sym-913884"></a>

## TArraySerializable::AddSorted

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 78 · function

```
void TArraySerializable::AddSorted(const T InValue)
```

AST с фрагментами · строки 78–91

```
80 Если (this->Find(InValue) == INDEX_NONE)
82   Цикл — for (int32 Index = this->Num() - 1; Index >= 0; Index--)
84     Если (this->operator[](Index) < InValue)
86       Вызывает this->Insert(InValue, Index + 1)
87       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-913885"></a>

## TArraySerializable::EqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 94 · function

```
bool TArraySerializable::EqualsFunc(const TArray<T> & InArrayValues) const
```

AST с фрагментами · строки 94–110

```
96 Если (this->Num() == InArrayValues.Num())
98   Цикл — for (int32 Index = 0; Index < this->Num(); Index++)
100     Если (!(this->operator[](Index) == InArrayValues[Index]))
102       Возвращает false
106   Возвращает true
109 Возвращает false
```

<a id="sym-913886"></a>

## TArraySerializable::FindByPredicate

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 119 · function

```
T * TArraySerializable::FindByPredicate(Predicate Pred)
```

AST с фрагментами · строки 119–131

```
121 Цикл — for (int32 Index = 0; Index < this->Num(); Index++)
123   Объявляет — T& ValueIt = this->operator[](Index);
124   Если (TextureShareCoreInvoke(Pred, ValueIt))
126     Возвращает &ValueIt
130 Возвращает nullptr
```

<a id="sym-913887"></a>

## TArraySerializable::FindByPredicate

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 134 · function

```
const T * TArraySerializable::FindByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 134–146

```
136 Цикл — for (int32 Index = 0; Index < this->Num(); Index++)
138   Объявляет — const T& ValueIt = this->operator[](Index);
139   Если (TextureShareCoreInvoke(Pred, ValueIt))
141     Возвращает &ValueIt
145 Возвращает nullptr
```

<a id="sym-913888"></a>

## TArraySerializable::IndexOfByPredicate

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 155 · function

```
int32 TArraySerializable::IndexOfByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 155–167

```
157 Цикл — for (int32 Index = 0; Index < this->Num(); Index++)
159   Объявляет — const T& ValueIt = this->operator[](Index);
160   Если (TextureShareCoreInvoke(Pred, ValueIt))
162     Возвращает Index
166 Возвращает INDEX_NONE
```

<a id="sym-913889"></a>

## TArraySerializable::FindByEqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 170 · function

```
const T * TArraySerializable::FindByEqualsFunc(const SubT & InValue) const
```

AST · строки 170–175

```
172 Возвращает FindByPredicate([InValue](const T& DataIt) { return DataIt.EqualsFunc(InValue); })
```

<a id="sym-913890"></a>

## TArraySerializable::FindByEqualsFunc::__anon176dad0e0102

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 172 · function

```
TArraySerializable::FindByEqualsFunc::__anon176dad0e0102(const T& DataIt)
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — [InValue]
173 Возвращает DataIt.EqualsFunc(InValue)
```

<a id="sym-913891"></a>

## TArraySerializable::FindByEqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 178 · function

```
T * TArraySerializable::FindByEqualsFunc(const SubT & InValue)
```

AST · строки 178–183

```
180 Возвращает FindByPredicate([InValue](const T& DataIt) { return DataIt.EqualsFunc(InValue); })
```

<a id="sym-913892"></a>

## TArraySerializable::FindByEqualsFunc::__anon176dad0e0202

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 180 · function

```
TArraySerializable::FindByEqualsFunc::__anon176dad0e0202(const T& DataIt)
```

Лямбда AST · строки 180–182

```
180 Захват лямбды — [InValue]
181 Возвращает DataIt.EqualsFunc(InValue)
```

<a id="sym-913893"></a>

## TArraySerializable::GetValuesByEqualsFunc

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 186 · function

```
bool TArraySerializable::GetValuesByEqualsFunc(const SubT & InValue,TArray<T> & OutValues) const
```

AST с фрагментами · строки 186–198

```
188 Цикл — for (int32 Index = 0; Index < this->Num(); Index++)
190   Объявляет — const T& ValueIt = this->operator[](Index);
191   Если (ValueIt.EqualsFunc(InValue))
193     Вызывает OutValues.Add(ValueIt)
197 Возвращает OutValues.Num() > 0
```

<a id="sym-913894"></a>

## TArraySerializable::EmplaceValue

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 200 · function

```
bool TArraySerializable::EmplaceValue(const T & InValue,const bool bOverrideExist=false)
```

AST · строки 200–217

```
202 Если (T* ExistValue = FindByPredicate([InValue](const T& DataIt) { return DataIt.EqualsFunc(InValue); }))
206   Если (bOverrideExist)
208     Записывает в *ExistValue значение InValue
211   Возвращает bOverrideExist
214 Вызывает this->Add(InValue)
216 Возвращает true
```

<a id="sym-913895"></a>

## TArraySerializable::EmplaceValue::__anon176dad0e0302

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 202 · function

```
TArraySerializable::EmplaceValue::__anon176dad0e0302(const T& DataIt)
```

Лямбда AST · строки 202–204

```
202 Захват лямбды — [InValue]
203 Возвращает DataIt.EqualsFunc(InValue)
```

<a id="sym-913896"></a>

## TArraySerializable::AppendValues

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Private/Serialize/TextureShareCoreSerialize.h, строка 219 · function

```
bool TArraySerializable::AppendValues(const TArraySerializable<T> & In,const bool bOverrideExist=false)
```

AST · строки 219–232

```
221 Объявляет — bool bResult = true;
223 Перебор — for (const T& ResourceIt : *this)
225   Если (EmplaceValue(ResourceIt, bOverrideExist) == false)
227     Записывает в bResult значение false
231 Возвращает bResult
```

<a id="sym-913897"></a>

## ITextureShareCore::Get

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Public/ITextureShareCore.h, строка 23 · function

```
ITextureShareCore & ITextureShareCore::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<ITextureShareCore>(ITextureShareCore::ModuleName)
```

<a id="sym-913898"></a>

## ITextureShareCore::IsAvailable

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Public/ITextureShareCore.h, строка 33 · function

```
bool ITextureShareCore::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(ITextureShareCore::ModuleName)
```

<a id="sym-913899"></a>

## ITextureShareCore::GetTextureShareCoreAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/Public/ITextureShareCore.h, строка 44 · prototype

```
class:ITextureShareCoreAPI & ITextureShareCore::GetTextureShareCoreAPI()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913900"></a>

## ITextureShareDisplayClusterAPI::~ITextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/ITextureShareDisplayClusterAPI.h, строка 12 · prototype

```
ITextureShareDisplayClusterAPI::~ITextureShareDisplayClusterAPI()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913901"></a>

## ITextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/ITextureShareDisplayClusterAPI.h, строка 23 · prototype

```
bool ITextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData(const TSharedPtr<class IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,const TArray<struct FTextureShareCoreManualProjection> & InProjectionData)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-913902"></a>

## UE::TextureShare::DisplayCluster::DisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 18 · function

```
IDisplayCluster & UE::TextureShare::DisplayCluster::DisplayClusterAPI()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static IDisplayCluster& DisplayClusterSingleton = IDisplayCluster::Get();
21 Возвращает DisplayClusterSingleton
```

<a id="sym-913903"></a>

## FTextureShareDisplayClusterAPI::FTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 30 · function

```
FTextureShareDisplayClusterAPI::FTextureShareDisplayClusterAPI()
```

AST · строки 30–42

```
32 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicyFactory> Factory;
35 Записывает в Factory значение MakeShared<FTextureShareProjectionPolicyFactory>()
36 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterStrings::Projection::TextureShare, Factory)
38 Объявляет — TSharedPtr<IDisplayClusterPostProcessFactory> Postprocess;
40 Записывает в Postprocess значение MakeShared<FTextureSharePostprocessFactory>()
41 Вызывает PostprocessAssets.Emplace(DisplayClusterStrings::Postprocess::TextureShare, Postprocess)
```

<a id="sym-913904"></a>

## FTextureShareDisplayClusterAPI::~FTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 44 · function

```
FTextureShareDisplayClusterAPI::~FTextureShareDisplayClusterAPI()
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-913905"></a>

## FTextureShareDisplayClusterAPI::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 48 · function

```
bool FTextureShareDisplayClusterAPI::StartupModule()
```

AST · строки 48–84

```
50 Если (!IDisplayCluster::IsAvailable())
52   Вызывает UE_LOGF(LogTextureShareDisplayCluster, Error, "nDisplay plugin not found.")
54   Возвращает false
57 Объявляет — IDisplayClusterRenderManager* RenderMgr = DisplayClusterAPI().GetRenderMgr();
58 Если (RenderMgr)
60   Цикл — for (auto it = ProjectionPolicyFactories.CreateIterator(); it; ++it)
62     Вызывает UE_LOGF(LogTextureShareDisplayCluster, Verbose, "Registering <%ls> projection policy factory...", *it->Key)
64     Если (!RenderMgr->RegisterProjectionPolicyFactory(it->Key, it->Value))
66       Вызывает UE_LOGF(LogTextureShareDisplayCluster, Warning, "Couldn't register <%ls> projection policy factory", *it->Key)
70   Перебор — for (TPair<FString, TSharedPtr<IDisplayClusterPostProcessFactory>>& PPFactoryIt : PostprocessAssets)
72     Вызывает UE_LOGF(LogTextureShareDisplayCluster, Verbose, "Registering <%ls> postprocess factory...", *PPFactoryIt.Key)
74     Если (!RenderMgr->RegisterPostProcessFactory(PPFactoryIt.Key, PPFactoryIt.Value))
76       Вызывает UE_LOGF(LogTextureShareDisplayCluster, Warning, "Couldn't register <%ls> postprocess factory", *PPFactoryIt.Key)
81 Записывает в bModuleActive значение true
83 Возвращает true
```

<a id="sym-913906"></a>

## FTextureShareDisplayClusterAPI::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 86 · function

```
void FTextureShareDisplayClusterAPI::ShutdownModule()
```

AST · строки 86–116

```
88 Если (bModuleActive)
90   Записывает в bModuleActive значение false
92   Объявляет — IDisplayClusterRenderManager* RenderMgr = DisplayClusterAPI().GetRenderMgr();
93   Если (RenderMgr)
95     Цикл — for (auto it = ProjectionPolicyFactories.CreateConstIterator(); it; ++it)
97       Вызывает UE_LOGF(LogTextureShareDisplayCluster, Verbose, "Un-registering <%ls> projection factory...", *it->Key)
99       Если (!RenderMgr->UnregisterProjectionPolicyFactory(it->Key))
101         Вызывает UE_LOGF(LogTextureShareDisplayCluster, Warning, "An error occurred during un-registering the <%ls> projection factory", *it->Key)
105     Перебор — for (TPair<FString, TSharedPtr<IDisplayClusterPostProcessFactory>>& PPFactoryIt : PostprocessAssets)
107       Вызывает UE_LOGF(LogTextureShareDisplayCluster, Verbose, "Un-registering <%ls> postprocess factory...", *PPFactoryIt.Key)
109       Если (!RenderMgr->UnregisterPostProcessFactory(PPFactoryIt.Key))
111         Вызывает UE_LOGF(LogTextureShareDisplayCluster, Warning, "An error occurred during un-registering the <%ls> postprocess  factory", *PPFactoryIt.Key)
```

<a id="sym-913907"></a>

## FTextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.cpp, строка 118 · function

```
bool FTextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,const TArray<FTextureShareCoreManualProjection> & InProjectionData)
```

AST · строки 118–132

```
120 Если (bModuleActive)
122   Если (InPolicy.IsValid())
124     Если (FTextureShareProjectionPolicy* TSPolicyObject = static_cast<FTextureShareProjectionPolicy*>(InPolicy.Get()))
126       Возвращает TSPolicyObject->SetCustomProjection(InProjectionData)
131 Возвращает false
```

<a id="sym-913908"></a>

## FTextureShareDisplayClusterAPI::FTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.h, строка 13 · prototype

```
FTextureShareDisplayClusterAPI::FTextureShareDisplayClusterAPI()
```

[Разбор связанной реализации](symbols-0914.md#sym-913903)

<a id="sym-913909"></a>

## FTextureShareDisplayClusterAPI::~FTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.h, строка 14 · prototype

```
FTextureShareDisplayClusterAPI::~FTextureShareDisplayClusterAPI()
```

[Разбор связанной реализации](symbols-0914.md#sym-913904)

<a id="sym-913910"></a>

## FTextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.h, строка 17 · prototype

```
bool FTextureShareDisplayClusterAPI::TextureSharePolicySetProjectionData(const TSharedPtr<class IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,const TArray<FTextureShareCoreManualProjection> & InProjectionData)
```

[Разбор связанной реализации](symbols-0914.md#sym-913907)

<a id="sym-913911"></a>

## FTextureShareDisplayClusterAPI::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.h, строка 20 · prototype

```
bool FTextureShareDisplayClusterAPI::StartupModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913905)

<a id="sym-913912"></a>

## FTextureShareDisplayClusterAPI::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterAPI.h, строка 21 · prototype

```
void FTextureShareDisplayClusterAPI::ShutdownModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913906)

<a id="sym-913913"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareDisplayCluster)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913914"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareDisplayClusterProjection)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913915"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureShareDisplayClusterPostProcess)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-913916"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayCluster,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913917"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayClusterProjection,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913918"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayClusterPostProcess,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913919"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayCluster,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913920"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayClusterProjection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913921"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterLog.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureShareDisplayClusterPostProcess,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-913922"></a>

## FTextureShareDisplayCluster::FTextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 9 · function

```
FTextureShareDisplayCluster::FTextureShareDisplayCluster()
```

AST · строки 9–12

```
11 Записывает в TextureShareDisplayClusterAPI значение MakeUnique<FTextureShareDisplayClusterAPI>()
```

<a id="sym-913923"></a>

## FTextureShareDisplayCluster::~FTextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 14 · function

```
FTextureShareDisplayCluster::~FTextureShareDisplayCluster()
```

AST · строки 14–18

```
16 Вызывает TextureShareDisplayClusterAPI.Reset()
17 Вызывает UE_LOGF(LogTextureShareDisplayCluster, Log, "TextureShareDisplayCluster module has been destroyed")
```

<a id="sym-913924"></a>

## FTextureShareDisplayCluster::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 21 · function

```
void FTextureShareDisplayCluster::StartupModule()
```

AST · строки 21–32

```
23 Вызывает UE_LOGF(LogTextureShareDisplayCluster, Log, "TextureShareDisplayCluster module startup")
24 Если (TextureShareDisplayClusterAPI->StartupModule())
26   Вызывает UE_LOGF(LogTextureShareDisplayCluster, Log, "TextureShareDisplayCluster module has started")
28 Иначе
30   Вызывает UE_LOGF(LogTextureShareDisplayCluster, Log, "TextureShareDisplayCluster module disabled")
```

<a id="sym-913925"></a>

## FTextureShareDisplayCluster::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 34 · function

```
void FTextureShareDisplayCluster::ShutdownModule()
```

AST · строки 34–38

```
36 Вызывает UE_LOGF(LogTextureShareDisplayCluster, Log, "TextureShareDisplayCluster module shutdown")
37 Вызывает TextureShareDisplayClusterAPI->ShutdownModule()
```

<a id="sym-913926"></a>

## FTextureShareDisplayCluster::GetTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 40 · function

```
ITextureShareDisplayClusterAPI & FTextureShareDisplayCluster::GetTextureShareDisplayClusterAPI()
```

Границы Ctags · строки 40–43

```
42 Возвращает *TextureShareDisplayClusterAPI
```

<a id="sym-913927"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FTextureShareDisplayCluster,TextureShareDisplayCluster)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-913928"></a>

## FTextureShareDisplayCluster::FTextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.h, строка 14 · prototype

```
FTextureShareDisplayCluster::FTextureShareDisplayCluster()
```

[Разбор связанной реализации](symbols-0914.md#sym-913922)

<a id="sym-913929"></a>

## FTextureShareDisplayCluster::~FTextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.h, строка 15 · prototype

```
FTextureShareDisplayCluster::~FTextureShareDisplayCluster()
```

[Разбор связанной реализации](symbols-0914.md#sym-913923)

<a id="sym-913930"></a>

## FTextureShareDisplayCluster::StartupModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.h, строка 19 · prototype

```
void FTextureShareDisplayCluster::StartupModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913924)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-913931"></a>

## FTextureShareDisplayCluster::ShutdownModule

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.h, строка 20 · prototype

```
void FTextureShareDisplayCluster::ShutdownModule()
```

[Разбор связанной реализации](symbols-0914.md#sym-913925)

<a id="sym-913932"></a>

## FTextureShareDisplayCluster::GetTextureShareDisplayClusterAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Module/TextureShareDisplayClusterModule.h, строка 23 · prototype

```
ITextureShareDisplayClusterAPI & FTextureShareDisplayCluster::GetTextureShareDisplayClusterAPI()
```

[Разбор связанной реализации](symbols-0914.md#sym-913926)

<a id="sym-913933"></a>

## UE::TextureShare::PostProcess::TextureShareAPI

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 34 · function

```
ITextureShareAPI & UE::TextureShare::PostProcess::TextureShareAPI()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static ITextureShareAPI& TextureShareAPISingleton = ITextureShare::Get().GetTextureShareAPI();
37 Возвращает TextureShareAPISingleton
```

<a id="sym-913934"></a>

## UE::TextureShare::PostProcess::GetDisplayViewport

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 40 · function

```
FViewport * UE::TextureShare::PostProcess::GetDisplayViewport(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 40–54

```
42 Если (InViewportManager)
44   Если (UWorld* CurrentWorld = InViewportManager->GetConfiguration().GetCurrentWorld())
46     Если (UGameViewportClient* GameViewportClientPtr = CurrentWorld->GetGameViewport())
48       Возвращает GameViewportClientPtr->Viewport
53 Возвращает nullptr
```

<a id="sym-913935"></a>

## FTextureSharePostprocess::FTextureSharePostprocess

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 62 · function

```
FTextureSharePostprocess::FTextureSharePostprocess(const FString & PostprocessId,const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

AST · строки 62–64

```
63 Инициализирует — : FTextureSharePostprocessBase(PostprocessId, InConfigurationPostprocess)
64 Пустое тело функции.
```

<a id="sym-913936"></a>

## FTextureSharePostprocess::~FTextureSharePostprocess

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 66 · function

```
FTextureSharePostprocess::~FTextureSharePostprocess()
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-913937"></a>

## FTextureSharePostprocess::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 70 · function

```
bool FTextureSharePostprocess::IsEnabled() const
```

AST · строки 70–73

```
72 Возвращает Object.IsValid() && ObjectProxy.IsValid() && GTextureShareEnableDisplayCluster != 0
```

<a id="sym-913938"></a>

## FTextureSharePostprocess::GetType

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 75 · function

```
const FString & FTextureSharePostprocess::GetType() const
```

Границы Ctags · строки 75–80

```
77 Объявляет — static const FString Type(DisplayClusterStrings::Postprocess::TextureShare);
79 Возвращает Type
```

<a id="sym-913939"></a>

## FTextureSharePostprocess::ReleaseDisplayClusterPostProcessTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 82 · function

```
void FTextureSharePostprocess::ReleaseDisplayClusterPostProcessTextureShare()
```

AST · строки 82–88

```
84 Вызывает ObjectProxy.Reset()
85 Вызывает Object.Reset()
87 Вызывает TextureShareAPI().RemoveObject(DisplayClusterStrings::DefaultShareName)
```

<a id="sym-913940"></a>

## FTextureSharePostprocess::HandleStartScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 90 · function

```
bool FTextureSharePostprocess::HandleStartScene(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 90–166

```
92 Если (TextureShareAPI().IsObjectExist(DisplayClusterStrings::DefaultShareName))
96   Вызывает UE_LOGF(LogTextureShareDisplayClusterPostProcess, Warning, "TextureShareDisplayCluster: TS object for nDisplay are still referenced by someone")
98   Возвращает false
103 Записывает в Object значение TextureShareAPI().GetOrCreateObject(DisplayClusterStrings::DefaultShareName)
104 Если (Object.IsValid())
109   Объявляет — TSharedRef<FTextureSharePostprocessContext, ESPMode::ThreadSafe> TextureShareContext = MakeShared<FTextureSharePostprocessContext, ESPMode::ThreadSafe>();
113   Вызывает Object->SetTextureShareContext(TextureShareContext)
117   Объявляет — FString UniqueProcessId;
119   Объявляет — IDisplayCluster& DisplayCluster = IDisplayCluster::Get();
120   Если (ADisplayClusterRootActor* RootActor = DisplayCluster.GetGameMgr()->GetRootActor())
122     Объявляет — const FString RootActorName = RootActor->GetName();
123     Объявляет — const FString LocalNodeId = DisplayCluster.GetConfigMgr()->GetLocalNodeId();
126     Записывает в UniqueProcessId значение FString::Printf(TEXT("%s::%s"), *RootActorName, *LocalNodeId)
129   Если (UniqueProcessId.IsEmpty())
132     Записывает в UniqueProcessId значение Object->GetObjectDesc().ProcessDesc.ProcessGuid.ToString(EGuidFormats::Digits)
135   Вызывает UE_TS_LOG(LogTextureShareDisplayClusterPostProcess, Log, TEXT("%s:SetProcessName '%s'"), *Object->GetName(), *UniqueProcessId)
136   Вызывает Object->SetProcessId(UniqueProcessId)
140   Записывает в ObjectProxy значение Object->GetProxy()
143 Если (IsEnabled())
146   Объявляет — FTextureShareCoreSyncSettings SyncSetting;
147   Записывает в SyncSetting.FrameSyncSettings значение Object->GetFrameSyncSettings(ETextureShareFrameSyncTemplate::DisplayCluster)
149   Вызывает Object->SetSyncSetting(SyncSetting)
151   Вызывает Object->BeginSession(GetDisplayViewport(InViewportManager))
153   Вызывает UE_LOGF(LogTextureShareDisplayClusterPostProcess, Log, "TextureShareDisplayCluster: Initialized")
155   Возвращает true
157 Иначе
159   Вызывает ReleaseDisplayClusterPostProcessTextureShare()
161   Вызывает UE_LOGF(LogTextureShareDisplayClusterPostProcess, Error, "TextureShareDisplayCluster: Failed - initization failed")
165 Возвращает false
```

<a id="sym-913941"></a>

## FTextureSharePostprocess::HandleEndScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 168 · function

```
void FTextureSharePostprocess::HandleEndScene(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 168–174

```
170 Если (Object.IsValid())
172   Вызывает ReleaseDisplayClusterPostProcessTextureShare()
```

<a id="sym-913942"></a>

## FTextureSharePostprocess::HandleSetupNewFrame

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 177 · function

```
void FTextureSharePostprocess::HandleSetupNewFrame(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 177–194

```
179 Если (IsEnabled() && Object->BeginFrameSync() && Object->IsFrameSyncActive())
182   Вызывает Object->GetCoreData().FrameMarker.NextFrame()
185   Вызывает UpdateSupportedViews(InViewportManager)
188   Если (Object->FrameSync(ETextureShareSyncStep::FramePreSetupBegin) && Object->IsFrameSyncActive())
191     Вызывает UpdateManualProjectionPolicy(InViewportManager)
```

<a id="sym-913943"></a>

## FTextureSharePostprocess::HandleBeginNewFrame

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 196 · function

```
void FTextureSharePostprocess::HandleBeginNewFrame(IDisplayClusterViewportManager * InViewportManager,FDisplayClusterRenderFrame & InOutRenderFrame)
```

AST · строки 196–218

```
198 Если (IsEnabled())
200   Если (Object->IsFrameSyncActive())
203     Вызывает UpdateViews(InViewportManager)
205     Если (Object->FrameSync(ETextureShareSyncStep::FrameSetupBegin) && Object->IsFrameSyncActive())
208       Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterPostProcessTextureShare_UpdateObjectProxy)( [TextureSharePostprocess = SharedThis(this)](FRHICommandListImmediate& RHICmdList) { TextureSharePostprocess->BeginFrameSync_RenderThread(RHICmdList); })
216   Вызывает Object->EndFrameSync()
```

<a id="sym-913944"></a>

## FTextureSharePostprocess::HandleBeginNewFrame::__anona1a9e4c90102

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 210 · function

```
FTextureSharePostprocess::HandleBeginNewFrame::__anona1a9e4c90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [TextureSharePostprocess = SharedThis(this)]
211 Вызывает TextureSharePostprocess->BeginFrameSync_RenderThread(RHICmdList)
```

<a id="sym-913945"></a>

## FTextureSharePostprocess::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 221 · function

```
void FTextureSharePostprocess::BeginFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 221–229

```
223 Вызывает check(IsInRenderingThread())
225 Если (ObjectProxy.IsValid())
227   Вызывает ObjectProxy->BeginFrameSync_RenderThread(RHICmdList)
```

<a id="sym-913946"></a>

## FTextureSharePostprocess::HandleRenderFrameSetup_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 231 · function

```
void FTextureSharePostprocess::HandleRenderFrameSetup_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 231–242

```
233 Вызывает check(IsInRenderingThread())
235 Если (IsEnabled() && ObjectProxy->IsFrameSyncActive_RenderThread())
238   Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPreRenderEnd, EDisplayClusterViewportResourceType::InternalRenderTargetResource, DisplayClusterStrings::Viewport::FinalColor)
240   Вызывает ObjectProxy->FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyPreRenderEnd)
```

<a id="sym-913947"></a>

## FTextureSharePostprocess::HandleBeginUpdateFrameResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 244 · function

```
void FTextureSharePostprocess::HandleBeginUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 244–256

```
246 Вызывает check(IsInRenderingThread())
248 Если (IsEnabled() && ObjectProxy->IsFrameSyncActive_RenderThread())
251   Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyRenderEnd, EDisplayClusterViewportResourceType::InputShaderResource, DisplayClusterStrings::Viewport::Input)
252   Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyRenderEnd, EDisplayClusterViewportResourceType::MipsShaderResource, DisplayClusterStrings::Viewport::Mips)
254   Вызывает ObjectProxy->FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyRenderEnd)
```

<a id="sym-913948"></a>

## FTextureSharePostprocess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 258 · function

```
void FTextureSharePostprocess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 258–269

```
260 Вызывает check(IsInRenderingThread())
262 Если (IsEnabled() && ObjectProxy->IsFrameSyncActive_RenderThread())
265   Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPostWarpEnd, EDisplayClusterViewportResourceType::InputShaderResource, DisplayClusterStrings::Viewport::Warped, true)
267   Вызывает ObjectProxy->FrameSync_RenderThread(RHICmdList, ETextureShareSyncStep::FrameProxyPostWarpEnd)
```

<a id="sym-913949"></a>

## FTextureSharePostprocess::HandleEndUpdateFrameResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.cpp, строка 271 · function

```
void FTextureSharePostprocess::HandleEndUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 271–290

```
273 Вызывает check(IsInRenderingThread())
275 Если (IsEnabled())
277   Если (ObjectProxy->IsFrameSyncActive_RenderThread())
280     Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPostRenderEnd, EDisplayClusterViewportResourceType::OutputFrameTargetableResource, DisplayClusterStrings::Output::Backbuffer)
281     Вызывает ShareViewport_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPostRenderEnd, EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource, DisplayClusterStrings::Output::BackbufferTemp)
284     Вызывает ShareFrame_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPostRenderEnd, EDisplayClusterViewportResourceType::OutputFrameTargetableResource, DisplayClusterStrings::Output::Backbuffer)
285     Вызывает ShareFrame_RenderThread(RHICmdList, InViewportManagerProxy, ETextureShareSyncStep::FrameProxyPostRenderEnd, EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource, DisplayClusterStrings::Output::BackbufferTemp)
288   Вызывает ObjectProxy->EndFrameSync_RenderThread(RHICmdList)
```

<a id="sym-913950"></a>

## FTextureSharePostprocess::FTextureSharePostprocess

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 26 · prototype

```
FTextureSharePostprocess::FTextureSharePostprocess(const FString & PostprocessId,const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

[Разбор связанной реализации](symbols-0914.md#sym-913935)

<a id="sym-913951"></a>

## FTextureSharePostprocess::~FTextureSharePostprocess

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 27 · prototype

```
FTextureSharePostprocess::~FTextureSharePostprocess()
```

[Разбор связанной реализации](symbols-0914.md#sym-913936)

<a id="sym-913952"></a>

## FTextureSharePostprocess::GetType

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 29 · prototype

```
const FString & FTextureSharePostprocess::GetType() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913938)

<a id="sym-913953"></a>

## FTextureSharePostprocess::HandleStartScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 32 · prototype

```
bool FTextureSharePostprocess::HandleStartScene(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913940)

Комментарий исходника

```
Handle scene loading, viewport re-new etc
```

<a id="sym-913954"></a>

## FTextureSharePostprocess::HandleEndScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 33 · prototype

```
void FTextureSharePostprocess::HandleEndScene(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913941)

<a id="sym-913955"></a>

## FTextureSharePostprocess::HandleSetupNewFrame

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 36 · prototype

```
void FTextureSharePostprocess::HandleSetupNewFrame(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913942)

Комментарий исходника

```
Handle frame on game thread
```

<a id="sym-913956"></a>

## FTextureSharePostprocess::HandleBeginNewFrame

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 37 · prototype

```
void FTextureSharePostprocess::HandleBeginNewFrame(IDisplayClusterViewportManager * InViewportManager,FDisplayClusterRenderFrame & InOutRenderFrame)
```

[Разбор связанной реализации](symbols-0914.md#sym-913943)

<a id="sym-913957"></a>

## FTextureSharePostprocess::BeginFrameSync_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 40 · prototype

```
void FTextureSharePostprocess::BeginFrameSync_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0914.md#sym-913945)

Комментарий исходника

```
Handle frame on rendering thread
```

<a id="sym-913958"></a>

## FTextureSharePostprocess::HandleRenderFrameSetup_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 41 · prototype

```
void FTextureSharePostprocess::HandleRenderFrameSetup_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0914.md#sym-913946)

<a id="sym-913959"></a>

## FTextureSharePostprocess::HandleBeginUpdateFrameResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 42 · prototype

```
void FTextureSharePostprocess::HandleBeginUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0914.md#sym-913947)

<a id="sym-913960"></a>

## FTextureSharePostprocess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 43 · prototype

```
void FTextureSharePostprocess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0914.md#sym-913948)

<a id="sym-913961"></a>

## FTextureSharePostprocess::HandleEndUpdateFrameResources_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 44 · prototype

```
void FTextureSharePostprocess::HandleEndUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0914.md#sym-913949)

<a id="sym-913962"></a>

## FTextureSharePostprocess::IsPostProcessFrameAfterWarpBlendRequired

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 47 · function

```
bool FTextureSharePostprocess::IsPostProcessFrameAfterWarpBlendRequired() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-913963"></a>

## FTextureSharePostprocess::IsEnabled

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 53 · prototype

```
bool FTextureSharePostprocess::IsEnabled() const
```

[Разбор связанной реализации](symbols-0914.md#sym-913937)

<a id="sym-913964"></a>

## FTextureSharePostprocess::ReleaseDisplayClusterPostProcessTextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 55 · prototype

```
void FTextureSharePostprocess::ReleaseDisplayClusterPostProcessTextureShare()
```

[Разбор связанной реализации](symbols-0914.md#sym-913939)

<a id="sym-913965"></a>

## FTextureSharePostprocess::UpdateSupportedViews

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 57 · prototype

```
void FTextureSharePostprocess::UpdateSupportedViews(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913984)

<a id="sym-913966"></a>

## FTextureSharePostprocess::UpdateManualProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 58 · prototype

```
void FTextureSharePostprocess::UpdateManualProjectionPolicy(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913985)

<a id="sym-913967"></a>

## FTextureSharePostprocess::UpdateViews

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 59 · prototype

```
void FTextureSharePostprocess::UpdateViews(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0914.md#sym-913986)

<a id="sym-913968"></a>

## FTextureSharePostprocess::ShareViewport_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 62 · prototype

```
void FTextureSharePostprocess::ShareViewport_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy,const ETextureShareSyncStep InReceiveSyncStep,const EDisplayClusterViewportResourceType InResourceType,const FString & InTextureId,bool bAfterWarpBlend=false) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913989)

<a id="sym-913969"></a>

## FTextureSharePostprocess::ShareFrame_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess.h, строка 63 · prototype

```
void FTextureSharePostprocess::ShareFrame_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy,const ETextureShareSyncStep InReceiveSyncStep,const EDisplayClusterViewportResourceType InResourceType,const FString & TextureId) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913990)

<a id="sym-913970"></a>

## FTextureSharePostprocessBase::FTextureSharePostprocessBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.cpp, строка 13 · function

```
FTextureSharePostprocessBase::FTextureSharePostprocessBase(const FString & InProjectionPolicyId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

AST · строки 13–18

```
14 Инициализирует — : PostprocessId(InProjectionPolicyId)
16 Вызывает Parameters.Append(InConfigurationPostprocess->Parameters)
17 Записывает в Order значение InConfigurationPostprocess->Order
```

<a id="sym-913971"></a>

## FTextureSharePostprocessBase::~FTextureSharePostprocessBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.cpp, строка 20 · function

```
FTextureSharePostprocessBase::~FTextureSharePostprocessBase()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-913972"></a>

## FTextureSharePostprocessBase::IsConfigurationChanged

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.cpp, строка 25 · function

```
bool FTextureSharePostprocessBase::IsConfigurationChanged(const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess) const
```

AST · строки 25–47

```
27 Если (InConfigurationPostprocess->Type.Compare(GetType(), ESearchCase::IgnoreCase) != 0)
29   Возвращает true
32 Если (InConfigurationPostprocess->Parameters.Num() != Parameters.Num())
34   Возвращает true
37 Перебор — for (const TPair<FString, FString>& NewParamIt : InConfigurationPostprocess->Parameters)
39   Объявляет — const FString* CurrentValue = Parameters.Find(NewParamIt.Key);
40   Если (CurrentValue==nullptr || CurrentValue->Compare(NewParamIt.Value, ESearchCase::IgnoreCase) != 0)
41     Возвращает true
46 Возвращает false
```

<a id="sym-913973"></a>

## FTextureSharePostprocessBase::FTextureSharePostprocessBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 13 · prototype

```
FTextureSharePostprocessBase::FTextureSharePostprocessBase(const FString & PostprocessId,const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess)
```

[Разбор связанной реализации](symbols-0914.md#sym-913970)

<a id="sym-913974"></a>

## FTextureSharePostprocessBase::~FTextureSharePostprocessBase

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 14 · prototype

```
FTextureSharePostprocessBase::~FTextureSharePostprocessBase()
```

[Разбор связанной реализации](symbols-0914.md#sym-913971)

<a id="sym-913975"></a>

## FTextureSharePostprocessBase::GetId

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 16 · function

```
const FString & FTextureSharePostprocessBase::GetId() const
```

Границы Ctags · строки 16–19

```
18 Возвращает PostprocessId
```

<a id="sym-913976"></a>

## FTextureSharePostprocessBase::GetOrder

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 21 · function

```
int32 FTextureSharePostprocessBase::GetOrder() const
```

AST · строки 21–24

```
23 Возвращает Order
```

<a id="sym-913977"></a>

## FTextureSharePostprocessBase::GetParameters

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 26 · function

```
const TMap<FString,FString> & FTextureSharePostprocessBase::GetParameters() const
```

Границы Ctags · строки 26–29

```
28 Возвращает Parameters
```

<a id="sym-913978"></a>

## FTextureSharePostprocessBase::IsConfigurationChanged

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessBase.h, строка 31 · prototype

```
bool FTextureSharePostprocessBase::IsConfigurationChanged(const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913972)

<a id="sym-913979"></a>

## FTextureSharePostprocessContext::~FTextureSharePostprocessContext

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessContext.h, строка 14 · prototype

```
FTextureSharePostprocessContext::~FTextureSharePostprocessContext()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-913980"></a>

## FTextureSharePostprocessFactory::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessFactory.cpp, строка 12 · function

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> FTextureSharePostprocessFactory::Create(const FString & InPostProcessId,const FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess)
```

AST · строки 12–30

```
14 Вызывает check(InConfigurationPostProcess != nullptr)
16 Если (ExistsTextureSharePostprocess.IsValid())
18   Вызывает UE_LOGF(LogTextureShareDisplayClusterPostProcess, Error, "Can't Instantiating postprocess <%ls> id='%ls' : There can only be one TextureShare postprocess per application. ", *InConfigurationPostProcess->Type, *InPostProcessId)
20   Возвращает nullptr
23 Вызывает UE_LOGF(LogTextureShareDisplayClusterPostProcess, Verbose, "Instantiating postprocess <%ls> id='%ls'", *InConfigurationPostProcess->Type, *InPostProcessId)
24 Объявляет — TSharedPtr<IDisplayClusterPostProcess, ESPMode::ThreadSafe> Result = MakeShared<FTextureSharePostprocess, ESPMode::ThreadSafe>(InPostProcessId, InConfigurationPostProcess);
27 Записывает в ExistsTextureSharePostprocess значение Result
29 Возвращает Result
```

<a id="sym-913981"></a>

## FTextureSharePostprocessFactory::CanBeCreated

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessFactory.cpp, строка 32 · function

```
bool FTextureSharePostprocessFactory::CanBeCreated(const FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess) const
```

AST · строки 32–36

```
35 Возвращает !ExistsTextureSharePostprocess.IsValid()
```

<a id="sym-913982"></a>

## FTextureSharePostprocessFactory::Create

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessFactory.h, строка 15 · prototype

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> FTextureSharePostprocessFactory::Create(const FString & PostProcessId,const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess)
```

[Разбор связанной реализации](symbols-0914.md#sym-913980)

Комментарий исходника

```
Constructor for postprocess
```

<a id="sym-913983"></a>

## FTextureSharePostprocessFactory::CanBeCreated

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocessFactory.h, строка 17 · prototype

```
bool FTextureSharePostprocessFactory::CanBeCreated(const FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess) const
```

[Разбор связанной реализации](symbols-0914.md#sym-913981)

<a id="sym-913984"></a>

## FTextureSharePostprocess::UpdateSupportedViews

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_Frame.cpp, строка 23 · function

```
void FTextureSharePostprocess::UpdateSupportedViews(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 23–41

```
25 Если (InViewportManager)
28   Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InViewportManager->GetCurrentRenderFrameViewports())
30     Если (ViewportIt.IsValid())
32       Объявляет — const TArray<FDisplayClusterViewport_Context>& Contexts = ViewportIt->GetContexts();
33       Перебор — for (const FDisplayClusterViewport_Context& ViewportContextIt : Contexts)
35         Объявляет — const ETextureShareEyeType EyeType = (Contexts.Num() == 1) ? ETextureShareEyeType::Default : (ViewportContextIt.ContextNum == 0 ? ETextureShareEyeType::StereoLeft : ETextureShareEyeType::StereoRight);
36         Вызывает Object->GetCoreData().SupportedViews.Add(FTextureShareCoreViewDesc(ViewportIt->GetId(), EyeType))
```

<a id="sym-913985"></a>

## FTextureSharePostprocess::UpdateManualProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_Frame.cpp, строка 43 · function

```
void FTextureSharePostprocess::UpdateManualProjectionPolicy(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 43–76

```
45 Если (InViewportManager)
47   Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InViewportManager->GetCurrentRenderFrameViewports())
49     Если (ViewportIt.IsValid())
51       Объявляет — TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> PrjPolicy = ViewportIt->GetProjectionPolicy();
52       Если (PrjPolicy.IsValid() && PrjPolicy->GetType() == UE::TextureShare::DisplayClusterStrings::Projection::TextureShare)
55         Объявляет — TArray<FTextureShareCoreManualProjection> ManualProjections;
56         Перебор — for (const FTextureShareCoreObjectData& FrameDataIt : Object->GetReceivedCoreObjectData())
58           Если (FrameDataIt.Data.ManualProjections.GetValuesByEqualsFunc(ViewportIt->GetId(), ManualProjections))
61             Объявляет — static ITextureShareDisplayClusterAPI& TextureShareDisplayClusterAPI = ITextureShareDisplayCluster::Get().GetTextureShareDisplayClusterAPI();
62             Вызывает TextureShareDisplayClusterAPI.TextureSharePolicySetProjectionData(PrjPolicy, ManualProjections)
65             Перебор — for (const FTextureShareCoreManualProjection& It : ManualProjections)
67               Вызывает Object->GetCoreData().ManualProjectionsSources.Add(FTextureShareCoreManualProjectionSource(It.ViewDesc, FTextureShareCoreObjectFrameMarker(FrameDataIt.Desc, FrameDataIt.Data.FrameMarker)))
69             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-913986"></a>

## FTextureSharePostprocess::UpdateViews

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_Frame.cpp, строка 78 · function

```
void FTextureSharePostprocess::UpdateViews(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 78–102

```
80 Если (InViewportManager)
83   Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : InViewportManager->GetCurrentRenderFrameViewports())
85     Если (ViewportIt.IsValid())
87       Объявляет — const bool bMonoscopic = ViewportIt->GetContexts().Num() == 1;
88       Перебор — for (const FDisplayClusterViewport_Context& ContextIt : ViewportIt->GetContexts())
90         Объявляет — const ETextureShareEyeType EyeType = bMonoscopic ? ETextureShareEyeType::Default : ((ContextIt.ContextNum == 0) ? ETextureShareEyeType::StereoLeft : ETextureShareEyeType::StereoRight);
94         Объявляет — const FTextureShareCoreViewDesc InViewDesc(ViewportIt->GetId(), EyeType);
97         Вызывает Object->GetData().Views.Add(InViewDesc, ContextIt.StereoViewIndex, ContextIt.StereoscopicPass)
```

<a id="sym-913987"></a>

## UE::TextureShare::PostProcess_FrameProxy::ShouldApplyWarpBlend

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_FrameProxy.cpp, строка 19 · function

```
bool UE::TextureShare::PostProcess_FrameProxy::ShouldApplyWarpBlend(IDisplayClusterViewportProxy * ViewportProxy)
```

AST · строки 19–31

```
21 Если (ViewportProxy->GetPostRenderSettings_RenderThread().Replace.IsEnabled())
24   Возвращает false
27 Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& PrjPolicy = ViewportProxy->GetProjectionPolicy_RenderThread();
30 Возвращает PrjPolicy.IsValid() && PrjPolicy->IsWarpBlendSupported_RenderThread(ViewportProxy)
```

<a id="sym-913988"></a>

## UE::TextureShare::PostProcess_FrameProxy::GetFrameTargetsGamma

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_FrameProxy.cpp, строка 33 · function

```
float UE::TextureShare::PostProcess_FrameProxy::GetFrameTargetsGamma(const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 33–37

```
36 Возвращает 2.2f
```

<a id="sym-913989"></a>

## FTextureSharePostprocess::ShareViewport_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_FrameProxy.cpp, строка 44 · function

```
void FTextureSharePostprocess::ShareViewport_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy,const ETextureShareSyncStep InReceiveSyncStep,const EDisplayClusterViewportResourceType InResourceType,const FString & InTextureId,bool bAfterWarpBlend) const
```

AST · строки 44–107

```
46 Объявляет — using namespace UE::TextureShare::PostProcess_FrameProxy;
48 Если (InViewportManagerProxy)
50   Перебор — for (TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : InViewportManagerProxy->GetViewports_RenderThread())
52     Если (ViewportProxyIt.IsValid() && !ViewportProxyIt->GetContexts_RenderThread().IsEmpty())
55       Объявляет — EDisplayClusterViewportResourceType ResourceType = InResourceType;
56       Если (bAfterWarpBlend && ShouldApplyWarpBlend(ViewportProxyIt.Get()))
58         Объявляет — TArray<FRHITexture*> Resources;
59         Если (ViewportProxyIt->GetResources_RenderThread(EDisplayClusterViewportResourceType::AdditionalTargetableResource, Resources) && Resources.Num())
61           Записывает в ResourceType значение EDisplayClusterViewportResourceType::AdditionalTargetableResource
65       Объявляет — const bool bMonoscopic = ViewportProxyIt->GetContexts_RenderThread().Num() == 1;
67       Объявляет — TArray<FRHITexture*> ViewportResources;
68       Объявляет — TArray<FIntRect> ViewportResourceRects;
69       Если (ViewportProxyIt->GetResourcesWithRects_RenderThread(ResourceType, ViewportResources, ViewportResourceRects))
71         Цикл — for (int32 ContextIndex = 0; ContextIndex < ViewportResources.Num(); ContextIndex++)
73           Объявляет — const int32 InGPUIndex = ViewportProxyIt->GetContexts_RenderThread()[ContextIndex].RenderThreadData.GPUIndex;
74           Объявляет — const float EngineDisplayGamma = ViewportProxyIt->GetContexts_RenderThread()[ContextIndex].RenderThreadData.EngineDisplayGamma;
77           Объявляет — const FTextureShareColorDesc UEResourceColorDesc(EngineDisplayGamma);
79           Объявляет — const ETextureShareEyeType EyeType = bMonoscopic ? ETextureShareEyeType::Default : ((ContextIndex == 0) ? ETextureShareEyeType::StereoLeft : ETextureShareEyeType::StereoRight);
83           Объявляет — const FTextureShareCoreViewDesc InViewDesc(ViewportProxyIt->GetId(), EyeType);
86           Вызывает ObjectProxy->ShareResource_RenderThread( RHICmdList, FTextureShareCoreResourceDesc(InTextureId, InViewDesc, ETextureShareTextureOp::Read), ViewportResources[ContextIndex], UEResourceColorDesc, InGPUIndex, &ViewportResourceRects[ContextIndex])
95           Вызывает ObjectProxy->ShareResource_RenderThread( RHICmdList, FTextureShareCoreResourceDesc(InTextureId, InViewDesc, ETextureShareTextureOp::Write, InReceiveSyncStep), ViewportResources[ContextIndex], UEResourceColorDesc, InGPUIndex, &ViewportResourceRects[ContextIndex])
```

<a id="sym-913990"></a>

## FTextureSharePostprocess::ShareFrame_RenderThread

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/PostProcess/TextureSharePostprocess_FrameProxy.cpp, строка 109 · function

```
void FTextureSharePostprocess::ShareFrame_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy,const ETextureShareSyncStep InReceiveSyncStep,const EDisplayClusterViewportResourceType InResourceType,const FString & InTextureId) const
```

AST · строки 109–157

```
111 Объявляет — using namespace UE::TextureShare::PostProcess_FrameProxy;
113 Если (InViewportManagerProxy)
115   Объявляет — TArray<FRHITexture*> FrameResources;
116   Объявляет — TArray<FRHITexture*> AdditionalFrameResources;
117   Объявляет — TArray<FIntPoint> TargetOffsets;
118   Если (InViewportManagerProxy->GetFrameTargets_RenderThread(FrameResources, TargetOffsets, &AdditionalFrameResources))
120     Объявляет — TArray<FRHITexture*>& SharedResources = (InResourceType == EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource) ? AdditionalFrameResources : FrameResources;
123     Объявляет — const bool bMonoscopic = SharedResources.Num() == 1;
125     Объявляет — const int32 InGPUIndex = -1;
126     Объявляет — const float FrameTargetsGamma = GetFrameTargetsGamma(InViewportManagerProxy);
129     Объявляет — const FTextureShareColorDesc FrameTargetColorDesc(FrameTargetsGamma);
131     Цикл — for (int32 ContextIndex = 0; ContextIndex < SharedResources.Num(); ContextIndex++)
133       Объявляет — const ETextureShareEyeType EyeType = bMonoscopic ? ETextureShareEyeType::Default : ((ContextIndex == 0) ? ETextureShareEyeType::StereoLeft : ETextureShareEyeType::StereoRight);
137       Объявляет — const FTextureShareCoreViewDesc InViewDesc(EyeType);
140       Вызывает ObjectProxy->ShareResource_RenderThread( RHICmdList, FTextureShareCoreResourceDesc(InTextureId, InViewDesc, ETextureShareTextureOp::Read), SharedResources[ContextIndex], FrameTargetColorDesc, InGPUIndex)
148       Вызывает ObjectProxy->ShareResource_RenderThread( RHICmdList, FTextureShareCoreResourceDesc(InTextureId, InViewDesc, ETextureShareTextureOp::Write, InReceiveSyncStep), SharedResources[ContextIndex], FrameTargetColorDesc, InGPUIndex)
```

<a id="sym-913991"></a>

## FTextureShareProjectionPolicy::FTextureShareProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 17 · function

```
FTextureShareProjectionPolicy::FTextureShareProjectionPolicy(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 17–20

```
18 Инициализирует — : FTextureShareProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
19 Пустое тело функции.
```

<a id="sym-913992"></a>

## FTextureShareProjectionPolicy::~FTextureShareProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 22 · function

```
FTextureShareProjectionPolicy::~FTextureShareProjectionPolicy()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-913993"></a>

## FTextureShareProjectionPolicy::GetType

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 27 · function

```
const FString & FTextureShareProjectionPolicy::GetType() const
```

Границы Ctags · строки 27–32

```
29 Объявляет — static const FString Type(UE::TextureShare::DisplayClusterStrings::Projection::TextureShare);
31 Возвращает Type
```

<a id="sym-913994"></a>

## FTextureShareProjectionPolicy::SetCustomProjection

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 34 · function

```
bool FTextureShareProjectionPolicy::SetCustomProjection(const TArray<FTextureShareCoreManualProjection> & InProjectionData)
```

AST · строки 34–73

```
36 Вызывает check(IsInGameThread())
38 Если (InProjectionData.Num() > 2 || (InProjectionData.Num() == 0))
40   Возвращает false
44 Вызывает Projections.Empty()
45 Вызывает Projections.AddDefaulted(2)
47 Перебор — for (const FTextureShareCoreManualProjection& It : InProjectionData)
49   Выбор ветви — switch (It.ViewDesc.EyeType)
51     Ветка ETextureShareEyeType::StereoLeft
52       Записывает в Projections[0] значение It
53       Выходит из ближайшего цикла или switch — break;
55     Ветка ETextureShareEyeType::StereoRight
56       Записывает в Projections[1] значение It
57       Выходит из ближайшего цикла или switch — break;
59     Ветка ETextureShareEyeType::Default
60     Ветка default
61       Если (InProjectionData.Num() != 1)
64         Возвращает false
67       Записывает в Projections[0] значение Projections[1] = It
68       Выходит из ближайшего цикла или switch — break;
72 Возвращает true
```

<a id="sym-913995"></a>

## FTextureShareProjectionPolicy::HandleStartScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 76 · function

```
bool FTextureShareProjectionPolicy::HandleStartScene(class IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-913996"></a>

## FTextureShareProjectionPolicy::HandleEndScene

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 81 · function

```
void FTextureShareProjectionPolicy::HandleEndScene(class IDisplayClusterViewport * InViewport)
```

AST · строки 81–84

```
82 Пустое тело функции.
```

<a id="sym-913997"></a>

## FTextureShareProjectionPolicy::CalculateView

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 86 · function

```
bool FTextureShareProjectionPolicy::CalculateView(class IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float InNCP,const float InFCP)
```

AST · строки 86–142

```
88 Вызывает check(IsInGameThread())
90 Если (Projections.Num() == 0)
93   Возвращает false
96 Вызывает check((int32)InContextNum < Projections.Num())
98 Объявляет — const FTextureShareCoreManualProjection& Src = Projections[InContextNum];
101 Выбор ветви — switch (Src.ViewLocationType)
103   Ветка default
104   Ветка ETextureShareViewLocationDataType::Original
105     Выходит из ближайшего цикла или switch — break;
106   Ветка ETextureShareViewLocationDataType::Relative
107     Обновляет InOutViewLocation операцией += с Src.ViewLocation
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ETextureShareViewLocationDataType::Absolute
110     Записывает в InOutViewLocation значение Src.ViewLocation + ViewOffset
111     Выходит из ближайшего цикла или switch — break;
112   Ветка ETextureShareViewLocationDataType::Original_NoViewOffset
113     Обновляет InOutViewLocation операцией -= с ViewOffset
114     Выходит из ближайшего цикла или switch — break;
115   Ветка ETextureShareViewLocationDataType::Relative_NoViewOffset
116     Обновляет InOutViewLocation операцией -= с ViewOffset
117     Обновляет InOutViewLocation операцией += с Src.ViewLocation
118     Выходит из ближайшего цикла или switch — break;
119   Ветка ETextureShareViewLocationDataType::Absolute_NoViewOffset
120     Записывает в InOutViewLocation значение Src.ViewLocation
121     Выходит из ближайшего цикла или switch — break;
122 Операция — ;
124 Выбор ветви — switch (Src.ViewRotationType)
126   Ветка default
127   Ветка ETextureShareViewRotationDataType::Original
128     Выходит из ближайшего цикла или switch — break;
129   Ветка ETextureShareViewRotationDataType::Relative
130     Обновляет InOutViewRotation операцией += с Src.ViewRotation
131     Выходит из ближайшего цикла или switch — break;
132   Ветка ETextureShareViewRotationDataType::Absolute
133     Записывает в InOutViewRotation значение Src.ViewRotation
134     Выходит из ближайшего цикла или switch — break;
138 Записывает в NCP значение InNCP
139 Записывает в FCP значение InFCP
141 Возвращает true
```

<a id="sym-913998"></a>

## FTextureShareProjectionPolicy::GetProjectionMatrix

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.cpp, строка 144 · function

```
bool FTextureShareProjectionPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 144–174

```
146 Вызывает check(IsInGameThread())
148 Если (Projections.Num() == 0)
151   Возвращает false
154 Вызывает check((int32)InContextNum < Projections.Num())
156 Объявляет — const FTextureShareCoreManualProjection& Src = Projections[InContextNum];
158 Выбор ветви — switch (Src.ProjectionType)
160   Ветка ETextureShareCoreSceneViewManualProjectionType::Matrix
161     Записывает в OutPrjMatrix значение Src.ProjectionMatrix
162     Возвращает true
164   Ветка ETextureShareCoreSceneViewManualProjectionType::FrustumAngles
165     Вызывает InViewport->CalculateProjectionMatrix(InContextNum, Src.FrustumAngles.Left, Src.FrustumAngles.Right, Src.FrustumAngles.Top, Src.FrustumAngles.Bottom, NCP, FCP, true)
166     Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
167     Возвращает true
169   Ветка default
170     Выходит из ближайшего цикла или switch — break;
173 Возвращает false
```

<a id="sym-913999"></a>

## FTextureShareProjectionPolicy::FTextureShareProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 16 · prototype

```
FTextureShareProjectionPolicy::FTextureShareProjectionPolicy(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0914.md#sym-913991)

<a id="sym-914000"></a>

## FTextureShareProjectionPolicy::~FTextureShareProjectionPolicy

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/Private/Projection/TextureShareProjectionPolicy.h, строка 17 · prototype

```
FTextureShareProjectionPolicy::~FTextureShareProjectionPolicy()
```

[Разбор связанной реализации](symbols-0914.md#sym-913992)

