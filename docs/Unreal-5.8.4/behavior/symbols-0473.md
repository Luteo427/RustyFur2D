# Записи 472001–473000

[По модулям](README.md) · [Предыдущий том](symbols-0472.md) · [Следующий том](symbols-0474.md)

<a id="sym-472001"></a>

## UTmvMediaTranscodeList::ReorderItems

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 120 · prototype

```
UE_API bool UTmvMediaTranscodeList::ReorderItems(int32 InFromIndex,int32 InToIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471695)

Комментарий исходника

```
Reorder an item from the given source index to the destination index.
@remark This function will broadcast the FOnItemEvent.
@return true if the operation completed, false if the indices where not valid.
```

<a id="sym-472002"></a>

## UTmvMediaTranscodeList::ValidateJobItem

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 130 · prototype

```
UE_API bool UTmvMediaTranscodeList::ValidateJobItem(const FTmvMediaTranscodeListItem & InJobItem,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471693)

Комментарий исходника

```
Returns true if the given job item has the minimum configuration required to be executed.
Checks that the input/output paths are set and that bMakeOutputAsset is consistent with OutputAssetDirectory.

@param InJobItem Item to validate.
@param OutError  Optional. When the item is invalid, receives a newline-separated list of reasons.
@return true if the item is valid.
```

<a id="sym-472003"></a>

## UTmvMediaTranscodeList::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 133 · prototype

```
UTmvMediaTranscodeList::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnItemEvent,const UTmvMediaTranscodeList *,const FTmvMediaTranscodeListItemEventArgs &)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemEvent,const UTmvMediaTranscodeList *,const FTmvMediaTranscodeListItemEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-472004"></a>

## UTmvMediaTranscodeList::GetOnItemEvent

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 134 · function

```
FOnItemEvent & UTmvMediaTranscodeList::GetOnItemEvent()
```

Границы Ctags · строки 134–137

```
136 Возвращает OnItemEvent
```

<a id="sym-472005"></a>

## UTmvMediaTranscodeList::PostLoad

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 140 · prototype

```
UE_API void UTmvMediaTranscodeList::PostLoad()
```

[Разбор связанной реализации](symbols-0472.md#sym-471696)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-472006"></a>

## UTmvMediaTranscodeList::PostEditUndo

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 142 · prototype

```
UE_API void UTmvMediaTranscodeList::PostEditUndo()
```

[Разбор связанной реализации](symbols-0472.md#sym-471697)

<a id="sym-472007"></a>

## UTmvMediaTranscodeList::GenerateNewItemName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 148 · prototype

```
FString UTmvMediaTranscodeList::GenerateNewItemName() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471698)

Комментарий исходника

```
Generates a unique new item name of the form "JobItem_N".
```

<a id="sym-472008"></a>

## UTmvMediaTranscodeList::GenerateDuplicateName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 151 · prototype

```
FString UTmvMediaTranscodeList::GenerateDuplicateName(const FString & InSourceName) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471699)

Комментарий исходника

```
Generates a unique duplicate name for the given source name, e.g. "Foo_Dup", "Foo_Dup2".
```

<a id="sym-472009"></a>

## UTmvMediaTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeMuxer.h, строка 32 · prototype

```
int32 UTmvMediaTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FString & InExtension)
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-472010"></a>

## UTmvMediaTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeMuxer.h, строка 37 · prototype

```
void UTmvMediaTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob * InParentJob,int32 InStreamId,const FTmvMediaFrameTimeInfo & TimeInfo,TSharedPtr<TArray64<uint8>> && InAccessUnit)
```

Явное объявление · строки 37–37

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-472011"></a>

## UTmvMediaTranscodeMuxer::GetContainerOutputFilePath

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeMuxer.h, строка 49 · prototype

```
UE_API FString UTmvMediaTranscodeMuxer::GetContainerOutputFilePath(const UTmvMediaTranscodeJob * InParentJob,const TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> & InMuxerFactory=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471710)

Комментарий исходника

```
Utility function to get the absolute container path from job settings.
@param InParentJob Parent job to get settings from.
@param InMuxerFactory Optional muxer factory. If not specified, the factory is retrieve from job settings.
@return Absolute container path, including the extension.
```

<a id="sym-472012"></a>

## UTmvMediaTranscodeMuxer::FindMuxerFactoryByName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeMuxer.h, строка 56 · prototype

```
UE_API TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> UTmvMediaTranscodeMuxer::FindMuxerFactoryByName(FName InFactoryName)
```

[Разбор связанной реализации](symbols-0472.md#sym-471711)

Комментарий исходника

```
Muxer Utility function to find a muxer factory by name.
@param InFactoryName Name of the muxer factory to find.
@return muxer factory if found, nullptr otherwise.
```

<a id="sym-472013"></a>

## UTmvMediaTranscodeStage::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 41 · function

```
bool UTmvMediaTranscodeStage::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 41–46

```
44 Вызывает SetStageStatus(ETmvMediaTranscodeStageStatus::Started, InParentJob)
45 Возвращает true
```

<a id="sym-472014"></a>

## UTmvMediaTranscodeStage::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 54 · function

```
void UTmvMediaTranscodeStage::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

Передаёт управление SetStageStatus с аргументами ETmvMediaTranscodeStageStatus::Stopped, InParentJob. Сам вызов записан как отдельная инструкция.

AST · строки 54–58

```
57 Вызывает SetStageStatus(ETmvMediaTranscodeStageStatus::Stopped, InParentJob)
```

<a id="sym-472015"></a>

## UTmvMediaTranscodeStage::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 61 · function

```
void UTmvMediaTranscodeStage::Tick(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaTranscodeJobTime & InTime)
```

AST · строки 61–68

```
64 Если (!bHasAsyncQueue)
66   Вызывает UpdateStatusFromFrameProducer(InParentJob)
```

<a id="sym-472016"></a>

## UTmvMediaTranscodeStage::GetStageStatus

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 71 · function

```
ETmvMediaTranscodeStageStatus UTmvMediaTranscodeStage::GetStageStatus() const
```

Возвращает результат StageStatus.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает StageStatus.load()
```

<a id="sym-472017"></a>

## UTmvMediaTranscodeStage::SetStageStatus

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 74 · prototype

```
UE_API void UTmvMediaTranscodeStage::SetStageStatus(ETmvMediaTranscodeStageStatus InStatus,UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471720)

Комментарий исходника

```
Change the status of the stage. This will propagate job events.
```

<a id="sym-472018"></a>

## UTmvMediaTranscodeStage::UpdateStatusFromFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeStage.h, строка 84 · prototype

```
UE_API void UTmvMediaTranscodeStage::UpdateStatusFromFrameProducer(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471721)

Комментарий исходника

```
Updates the status of this stage to mirror that of the producer stage.
This is the default behavior unless a stage is implementing an async queue.
```

<a id="sym-472019"></a>

## TTmvMediaSharedObjectPool::FHandle::FHandle

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 22 · prototype

```
TTmvMediaSharedObjectPool::FHandle::FHandle()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472020"></a>

## TTmvMediaSharedObjectPool::FHandle::FHandle

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 25 · prototype

```
TTmvMediaSharedObjectPool::FHandle::FHandle(const FHandle &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-472021"></a>

## TTmvMediaSharedObjectPool::FHandle::operator =

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 26 · prototype

```
FHandle & TTmvMediaSharedObjectPool::FHandle::operator =(const FHandle &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-472022"></a>

## TTmvMediaSharedObjectPool::FHandle::FHandle

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 28 · function

```
TTmvMediaSharedObjectPool::FHandle::FHandle(FHandle && Other)
```

AST · строки 28–32

```
29 Инициализирует — : ReaderObject(MoveTemp(Other.ReaderObject)) , PoolWeak(MoveTemp(Other.PoolWeak))
31 Пустое тело функции.
```

<a id="sym-472023"></a>

## TTmvMediaSharedObjectPool::FHandle::operator =

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 34 · function

```
FHandle & TTmvMediaSharedObjectPool::FHandle::operator =(FHandle && Other)
```

Границы Ctags · строки 34–43

```
36 Если (this != &Other)
38   Вызывает Reset()
39   Записывает в ReaderObject значение MoveTemp(Other.ReaderObject)
40   Записывает в PoolWeak значение MoveTemp(Other.PoolWeak)
42 Возвращает *this
```

<a id="sym-472024"></a>

## TTmvMediaSharedObjectPool::FHandle::~FHandle

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 45 · function

```
TTmvMediaSharedObjectPool::FHandle::~FHandle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Reset()
```

<a id="sym-472025"></a>

## TTmvMediaSharedObjectPool::FHandle::Reset

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 50 · function

```
void TTmvMediaSharedObjectPool::FHandle::Reset()
```

AST · строки 50–60

```
52 Если (ReaderObject)
54   Если (TSharedPtr<TTmvMediaSharedObjectPool> Pool = PoolWeak.Pin())
56     Вызывает Pool->Release(ReaderObject)
58   Вызывает ReaderObject.Reset()
```

<a id="sym-472026"></a>

## TTmvMediaSharedObjectPool::FHandle::IsValid

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 62 · function

```
bool TTmvMediaSharedObjectPool::FHandle::IsValid() const
```

Возвращает результат ReaderObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает ReaderObject.IsValid()
```

<a id="sym-472027"></a>

## TTmvMediaSharedObjectPool::FHandle::operator ->

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 67 · function

```
ObjectType * TTmvMediaSharedObjectPool::FHandle::operator ->() const
```

Возвращает результат ReaderObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает ReaderObject.Get()
```

<a id="sym-472028"></a>

## TTmvMediaSharedObjectPool::Acquire

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 83 · function

```
FHandle TTmvMediaSharedObjectPool::Acquire(TFunction<TSharedPtr<ObjectType> ()> InAllocatorFunc)
```

AST · строки 83–101

```
85 Объявляет — UE::TUniqueLock<UE::FMutex> Lock(FreeObjectsMutex);
87 Объявляет — FHandle Handle;
88 Если (!FreeObjects.IsEmpty())
90   Записывает в Handle.ReaderObject значение FreeObjects.Top()
91   Вызывает FreeObjects.Pop()
94 Если (!Handle.ReaderObject)
96   Записывает в Handle.ReaderObject значение InAllocatorFunc()
99 Записывает в Handle.PoolWeak значение this->AsWeak()
100 Возвращает Handle
```

<a id="sym-472029"></a>

## TTmvMediaSharedObjectPool::Release

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TTmvMediaSharedObjectPool.h, строка 104 · function

```
void TTmvMediaSharedObjectPool::Release(const TSharedPtr<ObjectType> & InObject)
```

AST · строки 104–111

```
106 Если (InObject)
108   Объявляет — UE::TUniqueLock<UE::FMutex> Lock(FreeObjectsMutex);
109   Вызывает FreeObjects.Add(InObject)
```

<a id="sym-472030"></a>

## FTmvMediaMessageContext::Add

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaMessageContext.h, строка 19 · function

```
void FTmvMediaMessageContext::Add(const FText & InMessage)
```

Передаёт управление Messages.Add с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Messages.Add(InMessage)
```

<a id="sym-472031"></a>

## FTmvMediaMessageContext::Add

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaMessageContext.h, строка 25 · function

```
void FTmvMediaMessageContext::Add(FText && InMessage)
```

AST · строки 25–28

```
27 Вызывает Messages.Add(MoveTemp(InMessage))
```

<a id="sym-472032"></a>

## FTmvMediaMessageContext::ToText

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaMessageContext.h, строка 33 · prototype

```
UE_API FText FTmvMediaMessageContext::ToText() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471773)

Комментарий исходника

```
Compiles the set of errors in a formatted report with each error message on a different line.
```

<a id="sym-472033"></a>

## FTmvMediaUtils::GetMaxMipCountFromDimensions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaUtils.h, строка 23 · function

```
int32 FTmvMediaUtils::GetMaxMipCountFromDimensions(int32 InWidth,int32 InHeight)
```

AST · строки 23–34

```
25 Объявляет — const int32 MaxDimension = FMath::Max(InWidth, InHeight);
28 Если (MaxDimension < 0)
30   Возвращает 0
33 Возвращает 1 + FMath::FloorLog2(static_cast<uint32>(MaxDimension))
```

<a id="sym-472034"></a>

## UE::TmvMedia::Utils::StaticEnumToString

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaUtils.h, строка 47 · function

```
FString UE::TmvMedia::Utils::StaticEnumToString(InEnumType InValue)
```

AST · строки 47–54

```
49 Если (UEnum* Enum = StaticEnum<InEnumType>())
51   Возвращает Enum->GetNameStringByValue(static_cast<int64>(InValue))
53 Возвращает TEXT("<invalid-enum>")
```

<a id="sym-472035"></a>

## UE::TmvMedia::Utils::StaticEnumToText

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaUtils.h, строка 57 · function

```
FText UE::TmvMedia::Utils::StaticEnumToText(InEnumType InValue)
```

AST · строки 57–64

```
59 Если (UEnum* Enum = StaticEnum<InEnumType>())
61   Возвращает Enum->GetDisplayNameTextByValue(static_cast<int64>(InValue))
63 Возвращает NSLOCTEXT("TmvMediaUtils", "InvalidEnumText", "<invalid-enum>")
```

<a id="sym-472036"></a>

## UE::TmvMedia::Utils::MakeFourCC

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaUtils.h, строка 70 · function

```
uint32 UE::TmvMedia::Utils::MakeFourCC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 70–73

```
72 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-472037"></a>

## UE::TmvMedia::Utils::FourCCToString

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Utils/TmvMediaUtils.h, строка 78 · function

```
FString UE::TmvMedia::Utils::FourCCToString(uint32 InFourCC)
```

AST · строки 78–85

```
80 Возвращает FString::Printf(TEXT("%c%c%c%c"), static_cast<TCHAR>((InFourCC >> 24) & 0xFF), static_cast<TCHAR>((InFourCC >> 16) & 0xFF), static_cast<TCHAR>((InFourCC >> 8) & 0xFF), static_cast<TCHAR>(InFourCC & 0xFF))
```

<a id="sym-472038"></a>

## FTmvMediaDirectoryPathCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaDirectoryPathCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FTmvMediaDirectoryPathCustomization>()
```

<a id="sym-472039"></a>

## FTmvMediaDirectoryPathCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 25 · function

```
void FTmvMediaDirectoryPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 25–28

```
27 Пустое тело функции.
```

<a id="sym-472040"></a>

## FTmvMediaDirectoryPathCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 30 · function

```
void FTmvMediaDirectoryPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 30–73

```
33 Записывает в PathStringProperty значение InPropertyHandle->GetChildHandle("Path")
36 Записывает в bContentDir значение InPropertyHandle->HasMetaData( TEXT("ContentDir") ) || InPropertyHandle->HasMetaData(TEXT("LongPackageName"))
37 Объявляет — const bool bForceShowPluginContent = InPropertyHandle->HasMetaData(TEXT("ForceShowPluginContent"));
38 Объявляет — const bool bForceShowEngineContent = InPropertyHandle->HasMetaData(TEXT("ForceShowEngineContent"));
41 Операция — InChildBuilder.AddCustomRow(LOCTEXT("DirectoryPathLabel", "Path")) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SDropTarget) // Support drag and drop of external files. .OnAllowDrop(this, &FTmvMediaDirectoryPathCustomization::HandleVerifyDrag) .OnDropped(this, &FTmvMediaDirectoryPathCustomization::HandleDropEvent) [ SNew(STmvMediaDirectoryPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("DirectoryButtonToolTipText", "Choose a directory from this computer")) .BrowseDirectory_Lambda([this]() -> FString { const FString DirectoryPath = GetDirectoryPath(/*bReturnEmptyOnMultiSelect*/ true); return !DirectoryPath.IsEmpty() ? UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(DirectoryPath) : FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()); }) .BrowseTitle(LOCTEXT("BrowseTitle", "Directory picker...")) .DirectoryPath(this, &FTmvMediaDirectoryPathCustomization::GetDirectoryPath, /*bReturnEmptyOnMultiSelect*/ false) .OnDirectoryChanged(this, &FTmvMediaDirectoryPathCustomization::HandleDirectoryPickerDirectoryChanged) .IsEnabled(this, &FTmvMediaDirectoryPathCustomization::IsEnabled) .ContentDir(bContentDir) .ForceShowPluginContent(bForceShowPluginContent) .ForceShowEngineContent(bForceShowEngineContent) ] ]
```

<a id="sym-472041"></a>

## FTmvMediaDirectoryPathCustomization::CustomizeChildren::__anonb6c8af200102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 59 · function

```
FString FTmvMediaDirectoryPathCustomization::CustomizeChildren::__anonb6c8af200102()
```

Лямбда AST · строки 59–63

```
58 Захват лямбды — [this]
60 Объявляет — const FString DirectoryPath = GetDirectoryPath(/*bReturnEmptyOnMultiSelect*/ true);
61 Возвращает !DirectoryPath.IsEmpty() ? UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(DirectoryPath) : FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
```

<a id="sym-472042"></a>

## FTmvMediaDirectoryPathCustomization::GetDirectoryPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 75 · function

```
FString FTmvMediaDirectoryPathCustomization::GetDirectoryPath(bool bReturnEmptyOnMultiSelect) const
```

AST · строки 75–86

```
77 Объявляет — FString FilePath;
78 Если (PathStringProperty)
80   Если (PathStringProperty->GetValue(FilePath) == FPropertyAccess::Result::MultipleValues)
82     Возвращает !bReturnEmptyOnMultiSelect ? NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values").ToString() : FString()
85 Возвращает FilePath
```

<a id="sym-472043"></a>

## FTmvMediaDirectoryPathCustomization::HandleDirectoryPickerDirectoryChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 88 · function

```
void FTmvMediaDirectoryPathCustomization::HandleDirectoryPickerDirectoryChanged(const FString & InPickedDirectory,bool bInContentDir)
```

AST · строки 88–95

```
90 Если (PathStringProperty)
92   Объявляет — using namespace UE::TmvMedia::PathUtils;
93   Вызывает PathStringProperty->SetValue(bInContentDir ? InPickedDirectory : GetSanitizedPath(InPickedDirectory))
```

<a id="sym-472044"></a>

## FTmvMediaDirectoryPathCustomization::HandleVerifyDrag

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 97 · function

```
bool FTmvMediaDirectoryPathCustomization::HandleVerifyDrag(TSharedPtr<FDragDropOperation> InDragOperation)
```

AST · строки 97–118

```
99 Если (bContentDir)
101   Если (InDragOperation && InDragOperation->IsOfType<FContentBrowserDataDragDropOp>())
103     Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = StaticCastSharedPtr<FContentBrowserDataDragDropOp>(InDragOperation);
104     Возвращает ContentDragDropOp && (!ContentDragDropOp->GetDraggedFolders().IsEmpty() || !ContentDragDropOp->GetDraggedFiles().IsEmpty() || !ContentDragDropOp->GetDraggedItems().IsEmpty())
109   Возвращает false
112 Если (InDragOperation && InDragOperation->IsOfType<FExternalDragOperation>())
114   Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(InDragOperation);
115   Возвращает ExternalDragOperation && ExternalDragOperation->HasFiles()
117 Возвращает false
```

<a id="sym-472045"></a>

## FTmvMediaDirectoryPathCustomization::HandleDropEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 120 · function

```
FReply FTmvMediaDirectoryPathCustomization::HandleDropEvent(const FGeometry & InGeometry,const FDragDropEvent & InDropEvent)
```

AST · строки 120–169

```
122 Объявляет — const TSharedPtr<FDragDropOperation> DropOperation = InDropEvent.GetOperation();
124 Если (bContentDir)
126   Если (DropOperation && DropOperation->IsOfType<FContentBrowserDataDragDropOp>())
128     Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = StaticCastSharedPtr<FContentBrowserDataDragDropOp>(DropOperation);
129     Если (ContentDragDropOp)
131       Объявляет — FString ContentPath;
132       Если (!ContentDragDropOp->GetDraggedFolders().IsEmpty())
134         Записывает в ContentPath значение ContentDragDropOp->GetDraggedFolders()[0].GetInternalPath().ToString()
136       Иначе
136         Если (!ContentDragDropOp->GetDraggedFiles().IsEmpty())
138           Записывает в ContentPath значение FPaths::GetPath(ContentDragDropOp->GetDraggedFiles()[0].GetInternalPath().ToString())
140         Иначе
140           Если (!ContentDragDropOp->GetDraggedItems().IsEmpty())
142             Объявляет — const FContentBrowserItem& Item = ContentDragDropOp->GetDraggedItems()[0];
143             Записывает в ContentPath значение Item.IsFolder() ? Item.GetInternalPath().ToString() : FPaths::GetPath(Item.GetInternalPath().ToString())
148       Если (!ContentPath.IsEmpty())
150         Вызывает HandleDirectoryPickerDirectoryChanged(ContentPath, /*bInContentDir*/true)
151         Возвращает FReply::Handled()
155   Возвращает FReply::Unhandled()
158 Если (DropOperation && DropOperation->IsOfType<FExternalDragOperation>())
160   Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(DropOperation);
161   Если (ExternalDragOperation->HasFiles())
163     Объявляет — const FString SanitizedPath = UE::TmvMedia::PathUtils::GetSanitizedPath(ExternalDragOperation->GetFiles()[0]);
164     Вызывает HandleDirectoryPickerDirectoryChanged(UE::TmvMedia::PathUtils::GetDirectoryFullPath(SanitizedPath), /*bInContentDir*/false)
165     Возвращает FReply::Handled()
168 Возвращает FReply::Unhandled()
```

<a id="sym-472046"></a>

## FTmvMediaDirectoryPathCustomization::IsEnabled

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.cpp, строка 171 · function

```
bool FTmvMediaDirectoryPathCustomization::IsEnabled() const
```

AST · строки 171–174

```
173 Возвращает PathStringProperty ? PathStringProperty->IsEditable() : false
```

<a id="sym-472047"></a>

## FTmvMediaDirectoryPathCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaDirectoryPathCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0473.md#sym-472038)

Комментарий исходника

```
Make an instance of this property type customization.
```

<a id="sym-472048"></a>

## FTmvMediaDirectoryPathCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 25 · prototype

```
void FTmvMediaDirectoryPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472039)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-472049"></a>

## FTmvMediaDirectoryPathCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 27 · prototype

```
void FTmvMediaDirectoryPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472040)

<a id="sym-472050"></a>

## FTmvMediaDirectoryPathCustomization::GetDirectoryPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 35 · prototype

```
FString FTmvMediaDirectoryPathCustomization::GetDirectoryPath(bool bReturnEmptyOnMultiSelect) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472042)

Комментарий исходника

```
Gets the directory path from the property handle.
```

<a id="sym-472051"></a>

## FTmvMediaDirectoryPathCustomization::HandleDirectoryPickerDirectoryChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 40 · prototype

```
void FTmvMediaDirectoryPathCustomization::HandleDirectoryPickerDirectoryChanged(const FString & InPickedDirectory,bool bInContentDir)
```

[Разбор связанной реализации](symbols-0473.md#sym-472043)

Комментарий исходника

```
Called when a directory is selected.
```

<a id="sym-472052"></a>

## FTmvMediaDirectoryPathCustomization::HandleVerifyDrag

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 45 · prototype

```
bool FTmvMediaDirectoryPathCustomization::HandleVerifyDrag(TSharedPtr<FDragDropOperation> InDragOperation)
```

[Разбор связанной реализации](symbols-0473.md#sym-472044)

Комментарий исходника

```
Called when a drag operation enters the widget.
```

<a id="sym-472053"></a>

## FTmvMediaDirectoryPathCustomization::HandleDropEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 50 · prototype

```
FReply FTmvMediaDirectoryPathCustomization::HandleDropEvent(const FGeometry & InGeometry,const FDragDropEvent & InDropEvent)
```

[Разбор связанной реализации](symbols-0473.md#sym-472045)

Комментарий исходника

```
Called on a drag drop event.
```

<a id="sym-472054"></a>

## FTmvMediaDirectoryPathCustomization::IsEnabled

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaDirectoryPathCustomization.h, строка 53 · prototype

```
bool FTmvMediaDirectoryPathCustomization::IsEnabled() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472046)

Комментарий исходника

```
Returns true if the widget is enabled (editable).
```

<a id="sym-472055"></a>

## UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private::IsSupportedProperty

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 17 · function

```
bool UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private::IsSupportedProperty(const FProperty * InProperty)
```

AST · строки 17–29

```
19 Если (!InProperty)
21   Возвращает false
24 Объявляет — static const FName DestColorSpaceName = GET_MEMBER_NAME_CHECKED(FTmvMediaEncoderOptions, DestinationColorSpace);
25 Объявляет — static const FName DestEncodingName = GET_MEMBER_NAME_CHECKED(FTmvMediaEncoderOptions, DestinationEncoding);
27 Объявляет — const FName PropertyName = InProperty->GetFName();
28 Возвращает PropertyName == DestColorSpaceName || PropertyName == DestEncodingName
```

<a id="sym-472056"></a>

## UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private::GetEnumForProperty

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 32 · function

```
const UEnum * UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private::GetEnumForProperty(const FProperty * InProperty)
```

AST · строки 32–43

```
34 Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(InProperty))
36   Возвращает EnumProperty->GetEnum()
38 Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(InProperty))
40   Возвращает ByteProperty->GetIntPropertyEnum()
42 Возвращает nullptr
```

<a id="sym-472057"></a>

## FTmvMediaEncoderOptionsEnumIdentifier::IsPropertyTypeCustomized

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 46 · function

```
bool FTmvMediaEncoderOptionsEnumIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InHandle) const
```

AST · строки 46–49

```
48 Возвращает UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private::IsSupportedProperty(InHandle.GetProperty())
```

<a id="sym-472058"></a>

## FTmvMediaEncoderOptionsEnumCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 51 · function

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaEncoderOptionsEnumCustomization::MakeInstance()
```

AST · строки 51–54

```
53 Возвращает MakeShared<FTmvMediaEncoderOptionsEnumCustomization>()
```

<a id="sym-472059"></a>

## FTmvMediaEncoderOptionsEnumCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 56 · function

```
void FTmvMediaEncoderOptionsEnumCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 56–72

```
61 Вызывает ApplySupportedValuesRestriction(InPropertyHandle)
63 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyCustomizationHelpers::MakePropertyComboBox(InPropertyHandle) ]
```

<a id="sym-472060"></a>

## FTmvMediaEncoderOptionsEnumCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 74 · function

```
void FTmvMediaEncoderOptionsEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 74–80

```
78 Пустое тело функции.
```

<a id="sym-472061"></a>

## FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 82 · function

```
void FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 82–151

```
84 Объявляет — using namespace UE::TmvMediaEditor::EncoderOptionsEnumCustomization::Private;
86 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
87 Объявляет — const UEnum* Enum = GetEnumForProperty(Property);
88 Если (!Property || !Enum)
90   Завершает вызов без значения
93 Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle();
94 Если (!ParentHandle.IsValid())
96   Завершает вызов без значения
99 Объявляет — static const FName DestColorSpaceName = GET_MEMBER_NAME_CHECKED(FTmvMediaEncoderOptions, DestinationColorSpace);
100 Объявляет — const bool bIsColorSpace = (Property->GetFName() == DestColorSpaceName);
102 Объявляет — TArray<int32> SupportedValues;
103 Вызывает ParentHandle->EnumerateConstRawData([&SupportedValues, bIsColorSpace](const void* InRawData, const int32 /*InDataIndex*/, const int32 /*InNumDatas*/) -> bool { const FTmvMediaEncoderOptions* Options = static_cast<const FTmvMediaEncoderOptions*>(InRawData); if (!Options) { return true; } if (bIsColorSpace) { TArray<ETextureColorSpace> Supported; Options->GetSupportedDestinationColorSpaces(Supported); for (ETextureColorSpace Value : Supported) { SupportedValues.AddUnique(static_cast<int32>(Value)); } } else { TArray<ETmvMediaEncoderEncoding> Supported; Options->GetSupportedDestinationEncodings(Supported); for (ETmvMediaEncoderEncoding Value : Supported) { SupportedValues.AddUnique(static_cast<int32>(Value)); } } return false; // one encoder is enough — selected jobs share an encoder type })
132 Если (SupportedValues.IsEmpty())
134   Завершает вызов без значения
137 Объявляет — const TSharedRef<FPropertyRestriction> Restriction = MakeShared<FPropertyRestriction>( LOCTEXT("UnsupportedByEncoder", "Not supported by the selected encoder."));
141 Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
143   Объявляет — const int32 EnumValue = static_cast<int32>(Enum->GetValueByIndex(EnumIndex));
144   Если (!SupportedValues.Contains(EnumValue))
146     Вызывает Restriction->AddHiddenValue(Enum->GetNameStringByIndex(EnumIndex))
150 Вызывает InPropertyHandle->AddRestriction(Restriction)
```

<a id="sym-472062"></a>

## FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction::__anon1324901f0102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.cpp, строка 104 · function

```
bool FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction::__anon1324901f0102(const void* InRawData, const int32 , const int32 )
```

Лямбда AST · строки 104–130

```
103 Захват лямбды — [&SupportedValues, bIsColorSpace]
105 Объявляет — const FTmvMediaEncoderOptions* Options = static_cast<const FTmvMediaEncoderOptions*>(InRawData);
106 Если (!Options)
108   Возвращает true
111 Если (bIsColorSpace)
113   Объявляет — TArray<ETextureColorSpace> Supported;
114   Вызывает Options->GetSupportedDestinationColorSpaces(Supported)
115   Перебор — for (ETextureColorSpace Value : Supported)
117     Вызывает SupportedValues.AddUnique(static_cast<int32>(Value))
120 Иначе
122   Объявляет — TArray<ETmvMediaEncoderEncoding> Supported;
123   Вызывает Options->GetSupportedDestinationEncodings(Supported)
124   Перебор — for (ETmvMediaEncoderEncoding Value : Supported)
126     Вызывает SupportedValues.AddUnique(static_cast<int32>(Value))
129 Возвращает false
```

<a id="sym-472063"></a>

## FTmvMediaEncoderOptionsEnumIdentifier::IsPropertyTypeCustomized

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.h, строка 17 · prototype

```
bool FTmvMediaEncoderOptionsEnumIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472057)

<a id="sym-472064"></a>

## FTmvMediaEncoderOptionsEnumCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaEncoderOptionsEnumCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0473.md#sym-472058)

<a id="sym-472065"></a>

## FTmvMediaEncoderOptionsEnumCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.h, строка 32 · prototype

```
void FTmvMediaEncoderOptionsEnumCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472059)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-472066"></a>

## FTmvMediaEncoderOptionsEnumCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.h, строка 34 · prototype

```
void FTmvMediaEncoderOptionsEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472060)

<a id="sym-472067"></a>

## FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaEncoderOptionsEnumCustomization.h, строка 40 · prototype

```
void FTmvMediaEncoderOptionsEnumCustomization::ApplySupportedValuesRestriction(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0473.md#sym-472061)

Комментарий исходника

```
Adds an FPropertyRestriction hiding every enum value not in the encoder's supported subset.
```

<a id="sym-472068"></a>

## FTmvMediaFilePathCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaFilePathCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FTmvMediaFilePathCustomization>()
```

<a id="sym-472069"></a>

## FTmvMediaFilePathCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 24 · function

```
void FTmvMediaFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-472070"></a>

## FTmvMediaFilePathCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 29 · function

```
void FTmvMediaFilePathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 29–67

```
32 Записывает в PathStringProperty значение InPropertyHandle->GetChildHandle("FilePath")
35 Объявляет — FString FileTypeFilter = TEXT("All files (*.*)|*.*");
38 Операция — InChildBuilder.AddCustomRow(LOCTEXT("FilePathLabel", "Filepath")) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SDropTarget) // Support drag and drop of external files. .OnAllowDrop(this, &FTmvMediaFilePathCustomization::HandleVerifyDrag) .OnDropped(this, &FTmvMediaFilePathCustomization::HandleDropEvent) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory_Lambda([this]()->FString { const FString FilePath = HandleFilePathPickerFilePath(/*bReturnEmptyOnMultiSelect*/ true); return !FilePath.IsEmpty() ? UE::TmvMedia::PathUtils::GetDirectoryFullPath(FilePath) : FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()); }) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FTmvMediaFilePathCustomization::HandleFilePathPickerFilePath, /*bReturnEmptyOnMultiSelect*/ false) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &FTmvMediaFilePathCustomization::HandleFilePathPickerPathPicked) ] ]
```

<a id="sym-472071"></a>

## FTmvMediaFilePathCustomization::CustomizeChildren::__anon3dd30fcb0102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 56 · function

```
FString FTmvMediaFilePathCustomization::CustomizeChildren::__anon3dd30fcb0102()
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [this]
57 Объявляет — const FString FilePath = HandleFilePathPickerFilePath(/*bReturnEmptyOnMultiSelect*/ true);
58 Возвращает !FilePath.IsEmpty() ? UE::TmvMedia::PathUtils::GetDirectoryFullPath(FilePath) : FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
```

<a id="sym-472072"></a>

## FTmvMediaFilePathCustomization::HandleFilePathPickerFilePath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 69 · function

```
FString FTmvMediaFilePathCustomization::HandleFilePathPickerFilePath(bool bReturnEmptyOnMultiSelect) const
```

AST · строки 69–80

```
71 Объявляет — FString FilePath;
72 Если (PathStringProperty)
74   Если (PathStringProperty->GetValue(FilePath) == FPropertyAccess::Result::MultipleValues)
76     Возвращает !bReturnEmptyOnMultiSelect ? NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values").ToString() : FString()
79 Возвращает FilePath
```

<a id="sym-472073"></a>

## FTmvMediaFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 82 · function

```
void FTmvMediaFilePathCustomization::HandleFilePathPickerPathPicked(const FString & InPickedPath)
```

AST · строки 82–92

```
84 Объявляет — using namespace UE::TmvMedia::PathUtils;
86 Если (!PathStringProperty)
88   Завершает вызов без значения
91 Вызывает PathStringProperty->SetValue(GetSanitizedPath(InPickedPath))
```

<a id="sym-472074"></a>

## FTmvMediaFilePathCustomization::HandleVerifyDrag

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 94 · function

```
bool FTmvMediaFilePathCustomization::HandleVerifyDrag(TSharedPtr<FDragDropOperation> InDragOperation)
```

AST · строки 94–102

```
96 Если (InDragOperation && InDragOperation->IsOfType<FExternalDragOperation>())
98   Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(InDragOperation);
99   Возвращает ExternalDragOperation && ExternalDragOperation->HasFiles()
101 Возвращает false
```

<a id="sym-472075"></a>

## FTmvMediaFilePathCustomization::HandleDropEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.cpp, строка 104 · function

```
FReply FTmvMediaFilePathCustomization::HandleDropEvent(const FGeometry & InGeometry,const FDragDropEvent & InDropEvent)
```

AST · строки 104–117

```
106 Объявляет — const TSharedPtr<FDragDropOperation> DropOperation = InDropEvent.GetOperation();
107 Если (DropOperation && DropOperation->IsOfType<FExternalDragOperation>())
109   Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(DropOperation);
110   Если (ExternalDragOperation->HasFiles())
112     Вызывает HandleFilePathPickerPathPicked(ExternalDragOperation->GetFiles()[0])
113     Возвращает FReply::Handled()
116 Возвращает FReply::Unhandled()
```

<a id="sym-472076"></a>

## FTmvMediaFilePathCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaFilePathCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0473.md#sym-472068)

Комментарий исходника

```
Make an instance of this property type customization.
```

<a id="sym-472077"></a>

## FTmvMediaFilePathCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 25 · prototype

```
void FTmvMediaFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472069)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-472078"></a>

## FTmvMediaFilePathCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 27 · prototype

```
void FTmvMediaFilePathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472070)

<a id="sym-472079"></a>

## FTmvMediaFilePathCustomization::HandleFilePathPickerFilePath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 35 · prototype

```
FString FTmvMediaFilePathCustomization::HandleFilePathPickerFilePath(bool bReturnEmptyOnMultiSelect) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472072)

Комментарий исходника

```
Gets the file path.
```

<a id="sym-472080"></a>

## FTmvMediaFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 40 · prototype

```
void FTmvMediaFilePathCustomization::HandleFilePathPickerPathPicked(const FString & InPickedPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472073)

Комментарий исходника

```
Called when a path is selected.
```

<a id="sym-472081"></a>

## FTmvMediaFilePathCustomization::HandleVerifyDrag

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 45 · prototype

```
bool FTmvMediaFilePathCustomization::HandleVerifyDrag(TSharedPtr<FDragDropOperation> InDragOperation)
```

[Разбор связанной реализации](symbols-0473.md#sym-472074)

Комментарий исходника

```
Called when a drag operation enters the widget.
```

<a id="sym-472082"></a>

## FTmvMediaFilePathCustomization::HandleDropEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaFilePathCustomization.h, строка 50 · prototype

```
FReply FTmvMediaFilePathCustomization::HandleDropEvent(const FGeometry & InGeometry,const FDragDropEvent & InDropEvent)
```

[Разбор связанной реализации](symbols-0473.md#sym-472075)

Комментарий исходника

```
Called on a drag drop event.
```

<a id="sym-472083"></a>

## FTmvMediaMuxerSettingsCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaMuxerSettingsCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FTmvMediaMuxerSettingsCustomization())
```

<a id="sym-472084"></a>

## FTmvMediaMuxerSettingsCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 19 · function

```
void FTmvMediaMuxerSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 19–48

```
24 Записывает в NameProperty значение InPropertyHandle->GetChildHandle(TEXT("Name"))
26 Вызывает RefreshMuxerOptions()
28 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&MuxerDisplayNames) .OnSelectionChanged(this, &FTmvMediaMuxerSettingsCustomization::OnMuxerSelectionChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock).Text(FText::FromString(*InItem)); }) .Content() [ SNew(STextBlock).Text(this, &FTmvMediaMuxerSettingsCustomization::GetSelectedMuxerDisplayName) ] ]
```

<a id="sym-472085"></a>

## FTmvMediaMuxerSettingsCustomization::CustomizeHeader::__anon9016f5200102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 40 · function

```
FTmvMediaMuxerSettingsCustomization::CustomizeHeader::__anon9016f5200102(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-472086"></a>

## FTmvMediaMuxerSettingsCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 50 · function

```
void FTmvMediaMuxerSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 50–56

```
54 Пустое тело функции.
```

<a id="sym-472087"></a>

## FTmvMediaMuxerSettingsCustomization::RefreshMuxerOptions

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 58 · function

```
void FTmvMediaMuxerSettingsCustomization::RefreshMuxerOptions()
```

AST · строки 58–92

```
60 Вызывает MuxerDisplayNames.Empty()
61 Вызывает DisplayNameToFactoryName.Empty()
63 Объявляет — ITmvMediaModule* TmvModule = ITmvMediaModule::Get();
64 Если (!TmvModule)
66   Завершает вызов без значения
69 Объявляет — TArray<TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>> MuxerFactories;
70 Вызывает TmvModule->GetMuxerFactories(MuxerFactories)
72 Перебор — for (const TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>& FactoryWeak : MuxerFactories)
74   Если (TSharedPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe> Factory = FactoryWeak.Pin())
76     Объявляет — const FString DisplayName = Factory->GetDisplayName().ToString();
77     Вызывает MuxerDisplayNames.Add(MakeShared<FString>(DisplayName))
78     Вызывает DisplayNameToFactoryName.Add(DisplayName, Factory->GetName())
83 Если (NameProperty.IsValid() && MuxerDisplayNames.Num() > 0)
85   Объявляет — FName CurrentName;
86   Вызывает NameProperty->GetValue(CurrentName)
87   Если (CurrentName.IsNone())
89     Вызывает NameProperty->SetValue(DisplayNameToFactoryName[*MuxerDisplayNames[0]])
```

<a id="sym-472088"></a>

## FTmvMediaMuxerSettingsCustomization::OnMuxerSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 94 · function

```
void FTmvMediaMuxerSettingsCustomization::OnMuxerSelectionChanged(TSharedPtr<FString> InNewSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 94–103

```
96 Если (InNewSelection.IsValid() && NameProperty.IsValid())
98   Если (const FName* FactoryName = DisplayNameToFactoryName.Find(*InNewSelection))
100     Вызывает NameProperty->SetValue(*FactoryName)
```

<a id="sym-472089"></a>

## FTmvMediaMuxerSettingsCustomization::GetSelectedMuxerDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.cpp, строка 105 · function

```
FText FTmvMediaMuxerSettingsCustomization::GetSelectedMuxerDisplayName() const
```

AST · строки 105–126

```
107 Если (!NameProperty.IsValid())
109   Возвращает FText::GetEmpty()
112 Объявляет — FName CurrentName;
113 Вызывает NameProperty->GetValue(CurrentName)
116 Перебор — for (const auto& [DisplayName, FactoryName] : DisplayNameToFactoryName)
118   Если (FactoryName == CurrentName)
120     Возвращает FText::FromString(DisplayName)
125 Возвращает FText::FromName(CurrentName)
```

<a id="sym-472090"></a>

## FTmvMediaMuxerSettingsCustomization::MakeInstance

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTmvMediaMuxerSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0473.md#sym-472083)

Комментарий исходника

```
Make an instance of this property type customization.
```

<a id="sym-472091"></a>

## FTmvMediaMuxerSettingsCustomization::CustomizeHeader

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 20 · prototype

```
void FTmvMediaMuxerSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472084)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-472092"></a>

## FTmvMediaMuxerSettingsCustomization::CustomizeChildren

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 22 · prototype

```
void FTmvMediaMuxerSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0473.md#sym-472086)

<a id="sym-472093"></a>

## FTmvMediaMuxerSettingsCustomization::RefreshMuxerOptions

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 28 · prototype

```
void FTmvMediaMuxerSettingsCustomization::RefreshMuxerOptions()
```

[Разбор связанной реализации](symbols-0473.md#sym-472087)

Комментарий исходника

```
Refresh the list of available muxer factories.
```

<a id="sym-472094"></a>

## FTmvMediaMuxerSettingsCustomization::OnMuxerSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 31 · prototype

```
void FTmvMediaMuxerSettingsCustomization::OnMuxerSelectionChanged(TSharedPtr<FString> InNewSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0473.md#sym-472088)

Комментарий исходника

```
Called when the combo box selection changes.
```

<a id="sym-472095"></a>

## FTmvMediaMuxerSettingsCustomization::GetSelectedMuxerDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Customizations/TmvMediaMuxerSettingsCustomization.h, строка 34 · prototype

```
FText FTmvMediaMuxerSettingsCustomization::GetSelectedMuxerDisplayName() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472089)

Комментарий исходника

```
Returns the currently selected muxer display name.
```

<a id="sym-472096"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTmvMediaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-472097"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogTmvMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-472098"></a>

## FTmvMediaEditorModule::StartupModule

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 26 · function

```
void FTmvMediaEditorModule::StartupModule()
```

AST · строки 26–30

```
28 Вызывает RegisterTabSpawners()
29 Вызывает FTmvMediaTranscodeListCommands::Register()
```

<a id="sym-472099"></a>

## FTmvMediaEditorModule::ShutdownModule

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 32 · function

```
void FTmvMediaEditorModule::ShutdownModule()
```

AST · строки 32–36

```
34 Вызывает UnregisterTabSpawners()
35 Вызывает FTmvMediaTranscodeListCommands::Unregister()
```

<a id="sym-472100"></a>

## FTmvMediaEditorModule::RegisterTabSpawners

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 40 · function

```
void FTmvMediaEditorModule::RegisterTabSpawners()
```

AST · строки 40–56

```
43 Если (!FSlateApplication::IsInitialized())
45   Завершает вызов без значения
49 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
50 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TmvMediaTranscoderTabName, FOnSpawnTab::CreateStatic(&FTmvMediaEditorModule::SpawnTmvTranscoderTab)) .SetGroup(MenuStructure.GetLevelEditorMediaCategory()) .SetDisplayName(LOCTEXT("TmvMediaTranscoderTabTitle_v2", "TMV Transcoder")) .SetTooltipText(LOCTEXT("TmvMediaTranscoderTooltipText_v2", "Open the TMV Transcoder tab.")) .SetIcon(FSlateIcon(FTmvMediaEditorStyle::Get().GetStyleSetName(), "TmvMediaEditor.TranscoderTabIcon"))
```

<a id="sym-472101"></a>

## FTmvMediaEditorModule::UnregisterTabSpawners

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 58 · function

```
void FTmvMediaEditorModule::UnregisterTabSpawners()
```

AST · строки 58–64

```
60 Если (FSlateApplication::IsInitialized())
62   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TmvMediaTranscoderTabName)
```

<a id="sym-472102"></a>

## FTmvMediaEditorModule::SpawnTmvTranscoderTab

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 66 · function

```
TSharedRef<SDockTab> FTmvMediaEditorModule::SpawnTmvTranscoderTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 66–77

```
69 Объявляет — TSharedPtr< STmvMediaTranscoder> TmvTranscoder;
70 Объявляет — TSharedRef <SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SAssignNew(TmvTranscoder, STmvMediaTranscoder) ];
76 Возвращает Tab
```

<a id="sym-472103"></a>

## FTmvMediaEditorModule::OpenTmvTranscoderTab

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 82 · function

```
void FTmvMediaEditorModule::OpenTmvTranscoderTab()
```

AST · строки 82–86

```
84 Объявляет — FTabId TabID(TmvMediaTranscoderTabName);
85 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabID)
```

<a id="sym-472104"></a>

## IMPLEMENT_MODULE

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorModule.cpp, строка 95 · prototype

```
IMPLEMENT_MODULE(FTmvMediaEditorModule,TmvMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-472105"></a>

## FTmvMediaEditorStyle::Get

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorStyle.cpp, строка 9 · function

```
FTmvMediaEditorStyle & FTmvMediaEditorStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FTmvMediaEditorStyle Instance;
12 Возвращает Instance
```

<a id="sym-472106"></a>

## FTmvMediaEditorStyle::FTmvMediaEditorStyle

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorStyle.cpp, строка 15 · function

```
FTmvMediaEditorStyle::FTmvMediaEditorStyle()
```

AST · строки 15–28

```
16 Инициализирует — : FSlateStyleSet(TEXT("TmvMediaEditorStyle"))
18 Объявляет — const FVector2f Icon16(16.f);
20 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
21 Вызывает check(Plugin.IsValid())
23 Вызывает FSlateStyleSet::SetContentRoot(Plugin->GetContentDir() / TEXT("Editor"))
25 Вызывает Set("TmvMediaEditor.TranscoderTabIcon", new IMAGE_BRUSH_SVG("Icons/MediaTranscode_16", Icon16))
27 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-472107"></a>

## FTmvMediaEditorStyle::~FTmvMediaEditorStyle

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorStyle.cpp, строка 30 · function

```
FTmvMediaEditorStyle::~FTmvMediaEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-472108"></a>

## FTmvMediaEditorStyle::Get

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorStyle.h, строка 10 · prototype

```
FTmvMediaEditorStyle & FTmvMediaEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0473.md#sym-472105)

<a id="sym-472109"></a>

## FTmvMediaEditorStyle::FTmvMediaEditorStyle

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/TmvMediaEditorStyle.h, строка 12 · prototype

```
FTmvMediaEditorStyle::FTmvMediaEditorStyle()
```

[Разбор связанной реализации](symbols-0473.md#sym-472106)

<a id="sym-472110"></a>

## STmvMediaDirectoryPicker::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 15 · function

```
void STmvMediaDirectoryPicker::Construct(const FArguments & InArgs)
```

AST · строки 15–64

```
17 Записывает в BrowseTitle значение InArgs._BrowseTitle
18 Записывает в BrowseDirectory значение InArgs._BrowseDirectory
19 Записывает в DirectoryPath значение InArgs._DirectoryPath
20 Записывает в OnDirectoryChanged значение InArgs._OnDirectoryChanged
21 Записывает в bContentDir значение InArgs._ContentDir
22 Записывает в bForceShowPluginContent значение InArgs._ForceShowPluginContent
23 Записывает в bForceShowEngineContent значение InArgs._ForceShowEngineContent
25 Объявляет — TSharedPtr<SButton> OpenButton;
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(DirectoryTextBox, SEditableTextBox) .Text(this, &STmvMediaDirectoryPicker::GetDirectoryTextBoxText) .Font(InArgs._Font) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted(this, &STmvMediaDirectoryPicker::OnDirectoryTextCommited) .SelectAllTextOnCommit(false) .IsReadOnly(InArgs._IsReadOnly) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SAssignNew(OpenButton, SButton) .ButtonStyle(InArgs._BrowseButtonStyle) .ToolTipText(InArgs._BrowseButtonToolTip) .OnClicked(this, &STmvMediaDirectoryPicker::OnBrowseButtonClicked) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(InArgs._BrowseButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
63 Вызывает OpenButton->SetEnabled(InArgs._IsEnabled)
```

<a id="sym-472111"></a>

## STmvMediaDirectoryPicker::OnDirectoryTextCommited

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 66 · function

```
void STmvMediaDirectoryPicker::OnDirectoryTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 66–69

```
68 Вызывает OnDirectoryChanged.ExecuteIfBound(InText.ToString(), bContentDir)
```

<a id="sym-472112"></a>

## STmvMediaDirectoryPicker::GetDirectoryTextBoxText

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 71 · function

```
FText STmvMediaDirectoryPicker::GetDirectoryTextBoxText() const
```

AST · строки 71–74

```
73 Возвращает FText::FromString(DirectoryPath.Get())
```

<a id="sym-472113"></a>

## STmvMediaDirectoryPicker::OnBrowseButtonClicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 76 · function

```
FReply STmvMediaDirectoryPicker::OnBrowseButtonClicked()
```

AST · строки 76–93

```
78 Объявляет — const FString DefaultPath = BrowseDirectory.IsSet() ? BrowseDirectory.Get() : DirectoryPath.Get();
79 Если (bContentDir)
81   Вызывает OpenContentPathPicker(DefaultPath)
83 Иначе
85   Объявляет — FString OutDirectory;
86   Если ( OpenPlatformDirectoryPicker(OutDirectory, DefaultPath) )
88     Вызывает OnDirectoryChanged.ExecuteIfBound(OutDirectory, /*bInContentDir*/ false)
92 Возвращает FReply::Handled()
```

<a id="sym-472114"></a>

## STmvMediaDirectoryPicker::OpenPlatformDirectoryPicker

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 95 · function

```
bool STmvMediaDirectoryPicker::OpenPlatformDirectoryPicker(FString & OutDirectory,const FString & InDefaultPath) const
```

AST · строки 95–120

```
97 Объявляет — bool bFolderSelected = false;
98 Если ( IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get() )
100   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
101   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
105   Объявляет — FString OutFolderName;
106   Записывает в bFolderSelected значение DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, BrowseTitle.Get().ToString(), InDefaultPath, OutFolderName )
113   Если ( bFolderSelected )
115     Записывает в OutDirectory значение OutFolderName
119 Возвращает bFolderSelected
```

<a id="sym-472115"></a>

## STmvMediaDirectoryPicker::OpenContentPathPicker

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 122 · function

```
void STmvMediaDirectoryPicker::OpenContentPathPicker(const FString & InDefaultPath)
```

AST · строки 122–151

```
124 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
125 Объявляет — FPathPickerConfig PathPickerConfig;
127 Записывает в PathPickerConfig.bAllowContextMenu значение false
128 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &STmvMediaDirectoryPicker::OnContentPathPicked)
129 Записывает в PathPickerConfig.bForceShowEngineContent значение bForceShowEngineContent
130 Записывает в PathPickerConfig.bForceShowPluginContent значение bForceShowPluginContent
132 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
133 Вызывает MenuBuilder.AddWidget(SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ], FText())
140 Если (ContentPickerMenu.IsValid())
142   Вызывает ContentPickerMenu->Dismiss()
145 Записывает в ContentPickerMenu значение FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-472116"></a>

## STmvMediaDirectoryPicker::OnContentPathPicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.cpp, строка 153 · function

```
void STmvMediaDirectoryPicker::OnContentPathPicked(const FString & InPickedPath)
```

AST · строки 153–162

```
155 Если (ContentPickerMenu.IsValid())
157   Вызывает ContentPickerMenu->Dismiss()
158   Вызывает ContentPickerMenu.Reset()
161 Вызывает OnDirectoryChanged.ExecuteIfBound(InPickedPath, /*bInContentDir*/ true)
```

<a id="sym-472117"></a>

## STmvMediaDirectoryPicker::DECLARE_DELEGATE_TwoParams

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 27 · prototype

```
STmvMediaDirectoryPicker::DECLARE_DELEGATE_TwoParams(FOnDirectoryChanged,const FString &,bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDirectoryChanged,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-472118"></a>

## STmvMediaDirectoryPicker::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 29 · function

```
STmvMediaDirectoryPicker::SLATE_BEGIN_ARGS(STmvMediaDirectoryPicker)
```

AST · строки 29–36

```
30 Инициализирует — : _BrowseButtonToolTip(NSLOCTEXT("STmvMediaDirectoryPicker", "BrowseButtonToolTip", "Choose a directory from this computer")) , _Font() , _IsReadOnly(false) , _ContentDir(false) , _ForceShowPluginContent(false) , _ForceShowEngineContent(false)
36 Пустое тело функции.
```

<a id="sym-472119"></a>

## STmvMediaDirectoryPicker::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 78 · prototype

```
void STmvMediaDirectoryPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0473.md#sym-472110)

<a id="sym-472120"></a>

## STmvMediaDirectoryPicker::OnDirectoryTextCommited

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 82 · prototype

```
void STmvMediaDirectoryPicker::OnDirectoryTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0473.md#sym-472111)

Комментарий исходника

```
DirectoryTextBox - OnTextCommitted event handler.
```

<a id="sym-472121"></a>

## STmvMediaDirectoryPicker::GetDirectoryTextBoxText

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 85 · prototype

```
FText STmvMediaDirectoryPicker::GetDirectoryTextBoxText() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472112)

Комментарий исходника

```
DirectoryTextBox - Text attribute handler.
```

<a id="sym-472122"></a>

## STmvMediaDirectoryPicker::OnBrowseButtonClicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 88 · prototype

```
FReply STmvMediaDirectoryPicker::OnBrowseButtonClicked()
```

[Разбор связанной реализации](symbols-0473.md#sym-472113)

Комментарий исходника

```
Browse Button - OnClicked event handler.
```

<a id="sym-472123"></a>

## STmvMediaDirectoryPicker::OpenPlatformDirectoryPicker

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 91 · prototype

```
bool STmvMediaDirectoryPicker::OpenPlatformDirectoryPicker(FString & OutDirectory,const FString & InDefaultPath) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472114)

Комментарий исходника

```
Utility function to open a directory picker dialog.
```

<a id="sym-472124"></a>

## STmvMediaDirectoryPicker::OpenContentPathPicker

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 94 · prototype

```
void STmvMediaDirectoryPicker::OpenContentPathPicker(const FString & InDefaultPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472115)

Комментарий исходника

```
Utility function to open a content path picker drop down menu.
```

<a id="sym-472125"></a>

## STmvMediaDirectoryPicker::OnContentPathPicked

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaDirectoryPicker.h, строка 97 · prototype

```
void STmvMediaDirectoryPicker::OnContentPathPicked(const FString & InPickedPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472116)

Комментарий исходника

```
Content Picker Menu - Called when a content path is picked.
```

<a id="sym-472126"></a>

## FTmvMediaTranscodeJobMonitorItem::FTmvMediaTranscodeJobMonitorItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 29 · prototype

```
FTmvMediaTranscodeJobMonitorItem::FTmvMediaTranscodeJobMonitorItem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472127"></a>

## FTmvMediaTranscodeJobMonitorItem::FTmvMediaTranscodeJobMonitorItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 31 · function

```
FTmvMediaTranscodeJobMonitorItem::FTmvMediaTranscodeJobMonitorItem(UTmvMediaTranscodeJob * InJob)
```

Передаёт управление Refresh с аргументами InJob. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Refresh(InJob)
```

<a id="sym-472128"></a>

## FTmvMediaTranscodeJobMonitorItem::BuildListItems

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 37 · function

```
TArray<TSharedPtr<FTmvMediaTranscodeJobMonitorItem>> FTmvMediaTranscodeJobMonitorItem::BuildListItems()
```

AST · строки 37–60

```
39 Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobMonitorItem>> OutList;
41 Объявляет — ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get();
42 Если (!TranscodeJobManager)
44   Возвращает OutList
47 Объявляет — TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>> TranscodeJobs;
48 Вызывает TranscodeJobManager->GetTranscodeJobs(TranscodeJobs)
51 Перебор — for (TWeakObjectPtr<UTmvMediaTranscodeJob> TranscodeJobWeak : TranscodeJobs)
53   Если (TranscodeJobWeak.Get())
55     Вызывает OutList.Add(MakeShared<FTmvMediaTranscodeJobMonitorItem>(TranscodeJobWeak.Get()))
59 Возвращает OutList
```

<a id="sym-472129"></a>

## FTmvMediaTranscodeJobMonitorItem::RefreshList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 63 · function

```
void FTmvMediaTranscodeJobMonitorItem::RefreshList(TArray<TSharedPtr<FTmvMediaTranscodeJobMonitorItem>> & InOutItemList)
```

AST · строки 63–99

```
65 Объявляет — ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get();
66 Если (!TranscodeJobManager)
68   Завершает вызов без значения
71 Объявляет — TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>> TranscodeJobs;
72 Вызывает TranscodeJobManager->GetTranscodeJobs(TranscodeJobs)
74 Если (InOutItemList.Num() != TranscodeJobs.Num())
76   Объявляет — const int32 DiffNumItems = FMath::Abs(InOutItemList.Num() - TranscodeJobs.Num());
77   Если (InOutItemList.Num() > TranscodeJobs.Num())
79     Цикл — for (int32 Index = 0; Index < DiffNumItems; ++Index)
81       Вызывает InOutItemList.Pop()
84   Иначе
86     Цикл — for (int32 Index = 0; Index < DiffNumItems; ++Index)
88       Вызывает InOutItemList.Add(MakeShared<FTmvMediaTranscodeJobMonitorItem>())
94 Цикл — for (int32 ItemIndex = 0; ItemIndex < InOutItemList.Num(); ++ItemIndex)
97   Вызывает InOutItemList[ItemIndex]->Refresh(TranscodeJobs[ItemIndex].Get())
```

<a id="sym-472130"></a>

## FTmvMediaTranscodeJobMonitorItem::CanCancel

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 107 · function

```
bool FTmvMediaTranscodeJobMonitorItem::CanCancel() const
```

AST · строки 107–119

```
109 Если (UTmvMediaTranscodeJob* TranscodeJob = TranscodeJobWeak.Get())
111   Объявляет — const ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
112   Если (Runner && Runner->IsJobActiveOrPending(TranscodeJob->GetId()))
114     Возвращает true
116   Возвращает TranscodeJob->IsRunning()
118 Возвращает false
```

<a id="sym-472131"></a>

## FTmvMediaTranscodeJobMonitorItem::OnCancel

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 122 · function

```
FReply FTmvMediaTranscodeJobMonitorItem::OnCancel()
```

AST · строки 122–140

```
124 Если (UTmvMediaTranscodeJob* TranscodeJob = TranscodeJobWeak.Get())
126   Объявляет — const FGuid JobId = TranscodeJob->GetId();
127   Объявляет — ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
128   Если (Runner && Runner->IsJobActiveOrPending(JobId))
130     Вызывает Runner->CancelJob(JobId)
132   Иначе
132     Если (TranscodeJob->IsRunning())
135       Вызывает TranscodeJob->RequestStop(FApp::GetCurrentTime(), ETmvMediaTranscodeJobStopReason::Cancelled)
139 Возвращает FReply::Handled()
```

<a id="sym-472132"></a>

## FTmvMediaTranscodeJobMonitorItem::Refresh

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 143 · function

```
void FTmvMediaTranscodeJobMonitorItem::Refresh(UTmvMediaTranscodeJob * InJob)
```

AST · строки 143–206

```
145 Если (!InJob)
147   Записывает в InputUrl значение CurrentStatus = CurrentProgress = ElapsedTime = FText::GetEmpty()
148   Вызывает TranscodeJobWeak.Reset()
149   Завершает вызов без значения
152 Записывает в TranscodeJobWeak значение InJob
155 Записывает в InputUrl значение FText::Format(LOCTEXT("Url", "{0}"), FText::FromString(InJob->Settings.GetInputPath()))
157 Объявляет — FString StatusString;
158 Объявляет — const bool bIsRunning = InJob->IsRunning();
159 Объявляет — const bool bIsStopped = InJob->AreStagesStopped();
160 Объявляет — const bool bHasErrors = InJob->bIsError;
161 Если (bIsRunning)
163   Записывает в StatusString значение TEXT("Running")
165 Иначе
167   Если (bIsStopped)
169     Записывает в StatusString значение TEXT("Stopped")
171   Иначе
173     Записывает в StatusString значение TEXT("Stopping")
176 Если (bHasErrors)
178   Обновляет StatusString операцией += с TEXT(" - Errors")
180 Иначе
180   Если (InJob->IsCompleted())
182     Если (InJob->IsCompleted() && (InJob->StopReason == ETmvMediaTranscodeJobStopReason::None || InJob->StopReason == ETmvMediaTranscodeJobStopReason::Completed))
186       Обновляет StatusString операцией += с TEXT(" - Completed")
188     Иначе
190       Обновляет StatusString операцией += с TEXT(" - Cancelled")
194 Записывает в CurrentStatus значение FText::Format(LOCTEXT("JobStatus", "{0}"), FText::FromString(StatusString))
196 Объявляет — const FTmvMediaTranscodingJobStats Stats = InJob->GetJobStats();
198 Записывает в CurrentProgress значение FText::Format(LOCTEXT("TranscodeProgress", "{0}/{1}"), FText::AsNumber(Stats.ProcessedFrame), FText::AsNumber(Stats.TotalFramesToProcess))
201 Объявляет — double ElapsedTimeSec = bIsStopped ? Stats.StopTime - Stats.StartTime : FAppTime::GetCurrentTime() - Stats.StartTime;
203 Объявляет — FNumberFormattingOptions FormattingOptions;
204 Записывает в FormattingOptions.MaximumFractionalDigits значение 1
205 Записывает в ElapsedTime значение FText::Format(LOCTEXT("TranscodeTime", "{0} sec"), FText::AsNumber(ElapsedTimeSec, &FormattingOptions))
```

<a id="sym-472133"></a>

## FTmvMediaTranscodeJobMonitorItem::GetInputUrl

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 209 · function

```
FText FTmvMediaTranscodeJobMonitorItem::GetInputUrl() const
```

AST · строки 209–212

```
211 Возвращает InputUrl
```

<a id="sym-472134"></a>

## FTmvMediaTranscodeJobMonitorItem::GetCurrentStatus

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 215 · function

```
FText FTmvMediaTranscodeJobMonitorItem::GetCurrentStatus() const
```

AST · строки 215–218

```
217 Возвращает CurrentStatus
```

<a id="sym-472135"></a>

## FTmvMediaTranscodeJobMonitorItem::GetElapsedTime

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 221 · function

```
FText FTmvMediaTranscodeJobMonitorItem::GetElapsedTime() const
```

AST · строки 221–224

```
223 Возвращает ElapsedTime
```

<a id="sym-472136"></a>

## FTmvMediaTranscodeJobMonitorItem::GetCurrentProgress

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 227 · function

```
FText FTmvMediaTranscodeJobMonitorItem::GetCurrentProgress() const
```

AST · строки 227–230

```
229 Возвращает CurrentProgress
```

<a id="sym-472137"></a>

## STmvMediaTranscodeJobMonitorRow::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 249 · function

```
STmvMediaTranscodeJobMonitorRow::SLATE_BEGIN_ARGS(STmvMediaTranscodeJobMonitorRow)
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-472138"></a>

## STmvMediaTranscodeJobMonitorRow::SLATE_ARGUMENT

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 250 · prototype

```
STmvMediaTranscodeJobMonitorRow::SLATE_ARGUMENT(TSharedPtr<FTmvMediaTranscodeJobMonitorItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-472139"></a>

## STmvMediaTranscodeJobMonitorRow::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 261 · function

```
void STmvMediaTranscodeJobMonitorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 261–266

```
263 Записывает в Item значение InArgs._Item
264 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments();
265 Вызывает FSuperRowType::Construct(SuperArgs, InOwnerTable)
```

<a id="sym-472140"></a>

## STmvMediaTranscodeJobMonitorRow::GenerateWidgetForColumn

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 269 · function

```
TSharedRef<SWidget> STmvMediaTranscodeJobMonitorRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 269–319

```
271 Если (ColumnName == ColumnName_InputUrl)
273   Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::GetInputUrl) ]
280 Если (ColumnName == ColumnName_Status)
282   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::GetCurrentStatus) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::CanCancel) .OnClicked(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::OnCancel) .Text(LOCTEXT("CancelProcessImages", "Cancel")) .ToolTipText(LOCTEXT("CancelProcessImagesButtonToolTip", "Cancel processing images.")) ]
300 Если (ColumnName == ColumnName_ElapsedTime)
302   Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::GetElapsedTime) ]
309 Если (ColumnName == ColumnName_Progress)
311   Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobMonitorItem::GetCurrentProgress) ]
318 Возвращает SNullWidget::NullWidget
```

<a id="sym-472141"></a>

## STmvMediaTranscodeJobMonitor::~STmvMediaTranscodeJobMonitor

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 328 · function

```
STmvMediaTranscodeJobMonitor::~STmvMediaTranscodeJobMonitor()
```

AST · строки 328–335

```
330 Если (ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get())
332   Вызывает TranscodeJobManager->GetOnTranscodeJobAdded().RemoveAll(this)
333   Вызывает TranscodeJobManager->GetOnTranscodeJobRemoved().RemoveAll(this)
```

<a id="sym-472142"></a>

## STmvMediaTranscodeJobMonitor::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 338 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STmvMediaTranscodeJobMonitor::Construct(const FArguments & InArgs)
```

AST · строки 338–387

```
340 Записывает в JobList значение FTmvMediaTranscodeJobMonitorItem::BuildListItems()
342 Операция — ChildSlot [ SNew(SVerticalBox) // Job list label. + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("ActiveJobs", "Active Jobs")) ] // Job list + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(JobListView, SListView<TSharedPtr<FTmvMediaTranscodeJobMonitorItem>>) .ListItemsSource(&JobList) .OnGenerateRow(this, &STmvMediaTranscodeJobMonitor::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(STmvMediaTranscodeJobMonitorRow::ColumnName_InputUrl) .FillWidth(0.6f) .DefaultLabel(LOCTEXT("JobListHeader_Input", "Input")) +SHeaderRow::Column(STmvMediaTranscodeJobMonitorRow::ColumnName_ElapsedTime) .FillWidth(0.1f) .DefaultLabel(LOCTEXT("JobListHeader_Time", "Time")) +SHeaderRow::Column(STmvMediaTranscodeJobMonitorRow::ColumnName_Progress) .FillWidth(0.1f) .DefaultLabel(LOCTEXT("JobListHeader_Progress", "Progress")) + SHeaderRow::Column(STmvMediaTranscodeJobMonitorRow::ColumnName_Status) .FillWidth(0.2f) .DefaultLabel(LOCTEXT("JobListHeader_Status", "Status")) ) ] ]
382 Если (ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get())
384   Вызывает TranscodeJobManager->GetOnTranscodeJobAdded().AddSP(this, &STmvMediaTranscodeJobMonitor::OnTranscodeJobAdded)
385   Вызывает TranscodeJobManager->GetOnTranscodeJobRemoved().AddSP(this, &STmvMediaTranscodeJobMonitor::OnTranscodeJobRemoved)
```

<a id="sym-472143"></a>

## STmvMediaTranscodeJobMonitor::OnGenerateRow

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 390 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> STmvMediaTranscodeJobMonitor::OnGenerateRow(TSharedPtr<FTmvMediaTranscodeJobMonitorItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 390–394

```
392 Возвращает SNew(STmvMediaTranscodeJobMonitorRow, InOwnerTable) .Item(InItem)
```

<a id="sym-472144"></a>

## STmvMediaTranscodeJobMonitor::Tick

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 396 · function

```
void STmvMediaTranscodeJobMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 396–414

```
398 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
401 Если (InCurrentTime - LastJobListRefreshTime >= UE::TmvMediaEditor::JobMonitor::JobRefreshInterval)
403   Объявляет — const int32 PrevNumJobs = JobList.Num();
404   Вызывает FTmvMediaTranscodeJobMonitorItem::RefreshList(JobList)
407   Если (PrevNumJobs != JobList.Num() && JobListView)
409     Вызывает JobListView->RebuildList()
412   Записывает в LastJobListRefreshTime значение InCurrentTime
```

<a id="sym-472145"></a>

## STmvMediaTranscodeJobMonitor::RefreshTranscodeJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.cpp, строка 416 · function

```
void STmvMediaTranscodeJobMonitor::RefreshTranscodeJobList()
```

AST · строки 416–423

```
418 Вызывает FTmvMediaTranscodeJobMonitorItem::RefreshList(JobList)
419 Если (JobListView)
421   Вызывает JobListView->RebuildList()
```

<a id="sym-472146"></a>

## STmvMediaTranscodeJobMonitor::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 19 · function

```
STmvMediaTranscodeJobMonitor::SLATE_BEGIN_ARGS(STmvMediaTranscodeJobMonitor)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-472147"></a>

## STmvMediaTranscodeJobMonitor::SLATE_END_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 20 · prototype

```
STmvMediaTranscodeJobMonitor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-472148"></a>

## STmvMediaTranscodeJobMonitor::Tick

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 25 · prototype

```
void STmvMediaTranscodeJobMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0473.md#sym-472144)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-472149"></a>

## STmvMediaTranscodeJobMonitor::OnGenerateRow

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 31 · prototype

```
TSharedRef<ITableRow> STmvMediaTranscodeJobMonitor::OnGenerateRow(TSharedPtr<FTmvMediaTranscodeJobMonitorItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

Комментарий исходника

```
SListView row generation handler.
```

<a id="sym-472150"></a>

## STmvMediaTranscodeJobMonitor::RefreshTranscodeJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 34 · prototype

```
void STmvMediaTranscodeJobMonitor::RefreshTranscodeJobList()
```

[Разбор связанной реализации](symbols-0473.md#sym-472145)

Комментарий исходника

```
Refresh the list of transcode jobs from the job manager.
```

<a id="sym-472151"></a>

## STmvMediaTranscodeJobMonitor::OnTranscodeJobAdded

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 37 · function

```
void STmvMediaTranscodeJobMonitor::OnTranscodeJobAdded(UTmvMediaTranscodeJob * InJob)
```

Передаёт управление RefreshTranscodeJobList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RefreshTranscodeJobList()
```

<a id="sym-472152"></a>

## STmvMediaTranscodeJobMonitor::OnTranscodeJobRemoved

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeJobMonitor.h, строка 43 · function

```
void STmvMediaTranscodeJobMonitor::OnTranscodeJobRemoved(UTmvMediaTranscodeJob * InJob)
```

Передаёт управление RefreshTranscodeJobList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RefreshTranscodeJobList()
```

<a id="sym-472153"></a>

## FTmvMediaTranscodeJobListItem::FTmvMediaTranscodeJobListItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 30 · prototype

```
FTmvMediaTranscodeJobListItem::FTmvMediaTranscodeJobListItem()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472154"></a>

## FTmvMediaTranscodeJobListItem::FTmvMediaTranscodeJobListItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 32 · function

```
FTmvMediaTranscodeJobListItem::FTmvMediaTranscodeJobListItem(int32 InIndex,UTmvMediaTranscodeList * InList)
```

AST · строки 32–36

```
33 Инициализирует — : ItemIndex(InIndex)
35 Вызывает Refresh(InList)
```

<a id="sym-472155"></a>

## FTmvMediaTranscodeJobListItem::BuildListItems

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 39 · function

```
TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> FTmvMediaTranscodeJobListItem::BuildListItems(UTmvMediaTranscodeList * InList)
```

AST · строки 39–55

```
41 Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> Items;
42 Если (InList)
44   Вызывает Items.Reserve(InList->GetNumItems())
45   Цикл — for (int32 ItemIndex = 0; ItemIndex < InList->GetNumItems(); ++ItemIndex)
47     Вызывает Items.Add(MakeShared<FTmvMediaTranscodeJobListItem>(ItemIndex, InList))
50 Иначе
52   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Unable to build list items: invalid transcode list.")
54 Возвращает Items
```

<a id="sym-472156"></a>

## FTmvMediaTranscodeJobListItem::RefreshList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 58 · function

```
void FTmvMediaTranscodeJobListItem::RefreshList(TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> & InOutItemList,UTmvMediaTranscodeList * InList)
```

AST · строки 58–92

```
60 Если (!InList)
62   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Unable to refresh list items: invalid transcode list.")
63   Завершает вызов без значения
66 Если (InOutItemList.Num() != InList->GetNumItems())
68   Объявляет — const int32 DiffNumItems = FMath::Abs(InOutItemList.Num() - InList->GetNumItems());
69   Если (InOutItemList.Num() > InList->GetNumItems())
71     Цикл — for (int32 Index = 0; Index < DiffNumItems; ++Index)
73       Вызывает InOutItemList.Pop()
76   Иначе
78     Цикл — for (int32 Index = 0; Index < DiffNumItems; ++Index)
80       Вызывает InOutItemList.Add(MakeShared<FTmvMediaTranscodeJobListItem>())
86 Цикл — for (int32 ItemIndex = 0; ItemIndex < InOutItemList.Num(); ++ItemIndex)
88   Записывает в InOutItemList[ItemIndex]->ItemIndex значение ItemIndex
90   Вызывает InOutItemList[ItemIndex]->Refresh(InList)
```

<a id="sym-472157"></a>

## FTmvMediaTranscodeJobListItem::Refresh

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 95 · function

```
void FTmvMediaTranscodeJobListItem::Refresh(UTmvMediaTranscodeList * InList)
```

AST · строки 95–113

```
98 Записывает в TranscodeListWeak значение InList
100 Если (InList && InList->IsValidItemIndex(ItemIndex))
102   Объявляет — const FTmvMediaTranscodeListItem& Item = InList->GetItem(ItemIndex);
103   Записывает в ItemId значение Item.Id
104   Записывает в JobName значение FText::FromString(Item.Name)
105   Записывает в InputUrl значение FText::FromString(Item.Settings.GetInputPath())
106   Записывает в OutputPath значение FText::FromString(Item.Settings.OutputPath.Path)
108 Иначе
110   Вызывает ItemId.Invalidate()
111   Записывает в JobName значение InputUrl = OutputPath = FText::GetEmpty()
```

<a id="sym-472158"></a>

## FTmvMediaTranscodeJobListItem::GetJobName

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 116 · function

```
FText FTmvMediaTranscodeJobListItem::GetJobName() const
```

AST · строки 116–119

```
118 Возвращает JobName
```

<a id="sym-472159"></a>

## FTmvMediaTranscodeJobListItem::OnJobNameTextCommitted

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 122 · function

```
void FTmvMediaTranscodeJobListItem::OnJobNameTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 122–138

```
124 Записывает в JobName значение InText
127 Если (UTmvMediaTranscodeList* TranscodeList = TranscodeListWeak.Get())
129   Если (FTmvMediaTranscodeListItem* JobItem = TranscodeList->GetItemMutable(ItemIndex))
131     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameJobTransaction", "Rename Selected Job"));
132     Вызывает TranscodeList->Modify()
134     Записывает в JobItem->Name значение InText.ToString()
135     Вызывает TranscodeList->GetOnItemEvent().Broadcast(TranscodeList, {ETmvMediaTranscodeListItemEventType::ItemsModified, {ItemIndex}})
```

<a id="sym-472160"></a>

## FTmvMediaTranscodeJobListItem::OnVerifyJobNameTextChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 141 · function

```
bool FTmvMediaTranscodeJobListItem::OnVerifyJobNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-472161"></a>

## FTmvMediaTranscodeJobListItem::GetInputUrl

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 147 · function

```
FText FTmvMediaTranscodeJobListItem::GetInputUrl() const
```

AST · строки 147–150

```
149 Возвращает InputUrl
```

<a id="sym-472162"></a>

## FTmvMediaTranscodeJobListItem::GetOutputPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 153 · function

```
FText FTmvMediaTranscodeJobListItem::GetOutputPath() const
```

AST · строки 153–156

```
155 Возвращает OutputPath
```

<a id="sym-472163"></a>

## FTmvMediaTranscodeJobListItem::GetStatusIndex

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 159 · function

```
int32 FTmvMediaTranscodeJobListItem::GetStatusIndex() const
```

AST · строки 159–170

```
161 Если (const ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get())
163   Если (const UTmvMediaTranscodeJob* Job = TranscodeJobManager->GetTranscodeJob(ItemId))
165     Возвращает Job->IsRunning() ? 1 : 0
169 Возвращает 0
```

<a id="sym-472164"></a>

## FTmvMediaTranscodeJobListItem::GetStatusMessage

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 173 · function

```
FText FTmvMediaTranscodeJobListItem::GetStatusMessage() const
```

AST · строки 173–188

```
175 Объявляет — static const FText IdleStatus = LOCTEXT("JobListItem_StatusMessage_Idle", "Idle");
176 Объявляет — static const FText PendingStatus = LOCTEXT("JobListItem_StatusMessage_Pending", "Pending");
179 Если (const ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get())
181   Если (const UTmvMediaTranscodeJob* Job = TranscodeJobManager->GetTranscodeJob(ItemId))
183     Возвращает PendingStatus
187 Возвращает IdleStatus
```

<a id="sym-472165"></a>

## FTmvMediaTranscodeJobListItem::GetProgressPercent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 191 · function

```
TOptional<float> FTmvMediaTranscodeJobListItem::GetProgressPercent() const
```

AST · строки 191–207

```
193 Если (const ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get())
195   Если (const UTmvMediaTranscodeJob* Job = TranscodeJobManager->GetTranscodeJob(ItemId))
197     Объявляет — const FTmvMediaTranscodingJobStats JobStats = Job->GetJobStats();
199     Если (JobStats.TotalFramesToProcess > 0)
201       Возвращает static_cast<float>(JobStats.ProcessedFrame) / static_cast<float>(JobStats.TotalFramesToProcess)
206 Возвращает 0
```

<a id="sym-472166"></a>

## FTmvMediaTranscodeJobListItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 242 · prototype

```
FTmvMediaTranscodeJobListItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTmvMediaTranscodeJobListItemDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-472167"></a>

## FTmvMediaTranscodeJobListItemDragDropOp::New

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 248 · function

```
TSharedRef<FTmvMediaTranscodeJobListItemDragDropOp> FTmvMediaTranscodeJobListItemDragDropOp::New(const TSharedPtr<FTmvMediaTranscodeJobListItem> & InListItem,FText InDragText)
```

AST · строки 248–257

```
250 Объявляет — TSharedRef<FTmvMediaTranscodeJobListItemDragDropOp> Operation = MakeShared<FTmvMediaTranscodeJobListItemDragDropOp>();
251 Записывает в Operation->ListItem значение InListItem
252 Записывает в Operation->DefaultHoverText значение InDragText
253 Записывает в Operation->CurrentHoverText значение InDragText
254 Вызывает Operation->Construct()
256 Возвращает Operation
```

<a id="sym-472168"></a>

## STmvMediaTranscodeJobListRow::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 266 · function

```
STmvMediaTranscodeJobListRow::SLATE_BEGIN_ARGS(STmvMediaTranscodeJobListRow)
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-472169"></a>

## STmvMediaTranscodeJobListRow::SLATE_ARGUMENT

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 267 · prototype

```
STmvMediaTranscodeJobListRow::SLATE_ARGUMENT(TSharedPtr<FTmvMediaTranscodeJobListItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-472170"></a>

## STmvMediaTranscodeJobListRow::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 276 · function

```
void STmvMediaTranscodeJobListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 276–286

```
278 Записывает в Item значение InArgs._Item
280 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .OnDragDetected(this, &STmvMediaTranscodeJobListRow::OnDragDetected) .OnCanAcceptDrop(this, &STmvMediaTranscodeJobListRow::OnCanAcceptDrop) .OnAcceptDrop(this, &STmvMediaTranscodeJobListRow::OnAcceptDrop) , InOwnerTable)
```

<a id="sym-472171"></a>

## STmvMediaTranscodeJobListRow::OnDragDetected

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 288 · function

```
FReply STmvMediaTranscodeJobListRow::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 288–296

```
290 Если (Item.IsValid())
292   Объявляет — FText DefaultText = LOCTEXT("DefaultDragDropFormat", "Move 1 item(s)");
293   Возвращает FReply::Handled().BeginDragDrop(FTmvMediaTranscodeJobListItemDragDropOp::New(Item, DefaultText))
295 Возвращает FReply::Unhandled()
```

<a id="sym-472172"></a>

## STmvMediaTranscodeJobListRow::OnCanAcceptDrop

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 298 · function

```
TOptional<EItemDropZone> STmvMediaTranscodeJobListRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FTmvMediaTranscodeJobListItem> InItem)
```

AST · строки 298–314

```
300 Объявляет — TSharedPtr<FTmvMediaTranscodeJobListItemDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FTmvMediaTranscodeJobListItemDragDropOp>();
301 Если (DragDropOp.IsValid())
303   Если (InDropZone == EItemDropZone::OntoItem)
305     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
307   Иначе
309     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok"))
311   Возвращает InDropZone
313 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-472173"></a>

## STmvMediaTranscodeJobListRow::OnAcceptDrop

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 316 · function

```
FReply STmvMediaTranscodeJobListRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FTmvMediaTranscodeJobListItem> InItem)
```

AST · строки 316–337

```
318 Объявляет — TSharedPtr<FTmvMediaTranscodeJobListItemDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FTmvMediaTranscodeJobListItemDragDropOp>();
319 Если (!DragDropOp.IsValid() || !DragDropOp->ListItem.IsValid() || !Item.IsValid())
321   Возвращает FReply::Unhandled()
324 Объявляет — UTmvMediaTranscodeList* TranscodeList = Item->TranscodeListWeak.Get();
326 Если (!TranscodeList || TranscodeList != DragDropOp->ListItem->TranscodeListWeak.Get())
328   Возвращает FReply::Unhandled()
331 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderJob_Transaction", "Reorder Job"));
332 Вызывает TranscodeList->Modify()
334 Объявляет — const int32 IndexOffset = (InDropZone == EItemDropZone::BelowItem) ? 1 : 0;
335 Возвращает TranscodeList->ReorderItems(DragDropOp->ListItem->ItemIndex, Item->ItemIndex + IndexOffset) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-472174"></a>

## STmvMediaTranscodeJobListRow::GenerateWidgetForColumn

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 340 · function

```
TSharedRef<SWidget> STmvMediaTranscodeJobListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 340–396

```
342 Если (ColumnName == ColumnName_JobName)
344   Возвращает SNew(SBox) .Padding(2.0f) [ SAssignNew(Item->NameEditableBoxWeak, SInlineEditableTextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobListItem::GetJobName) .OnVerifyTextChanged(Item.Get(), &FTmvMediaTranscodeJobListItem::OnVerifyJobNameTextChanged) .OnTextCommitted(Item.Get(), &FTmvMediaTranscodeJobListItem::OnJobNameTextCommitted) .IsSelected(this, &STmvMediaTranscodeJobListRow::IsSelectedExclusively) .IsReadOnly(false) ]
355 Если (ColumnName == ColumnName_InputUrl)
357   Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobListItem::GetInputUrl) ]
364 Если (ColumnName == ColumnName_OutputPath)
366   Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobListItem::GetOutputPath) ]
373 Если (ColumnName == ColumnName_Status)
375   Возвращает SNew(SWidgetSwitcher) .WidgetIndex(Item.Get(), &FTmvMediaTranscodeJobListItem::GetStatusIndex) // Status Message Label + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(Item.Get(), &FTmvMediaTranscodeJobListItem::GetStatusMessage) ] // Progress Bar + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SProgressBar) .Percent(Item.Get(), &FTmvMediaTranscodeJobListItem::GetProgressPercent) ]
395 Возвращает SNullWidget::NullWidget
```

<a id="sym-472175"></a>

## STmvMediaTranscodeList::~STmvMediaTranscodeList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 409 · function

```
STmvMediaTranscodeList::~STmvMediaTranscodeList()
```

AST · строки 409–421

```
411 Если (ListHandle)
413   Если (UTmvMediaTranscodeList* List = ListHandle->Get())
415     Вызывает List->GetOnItemEvent().RemoveAll(this)
417   Вызывает ListHandle->OnGetCurrentSelectionDelegate.Unbind()
418   Вызывает ListHandle->OnGetNumSelectedDelegate.Unbind()
419   Вызывает ListHandle->GetOnTranscodeListChanged().RemoveAll(this)
```

<a id="sym-472176"></a>

## UE::TmvMediaEditor::TranscodeList::MakeCommandButton

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 426 · function

```
TSharedRef<SWidget> UE::TmvMediaEditor::TranscodeList::MakeCommandButton(const TSharedPtr<FUICommandInfo> & InCommand,const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 426–466

```
428 Если (!InCommand || !InCommandList)
430   Возвращает SNullWidget::NullWidget
433 Объявляет — TWeakPtr<FUICommandList> CommandListWeak = InCommandList;
434 Объявляет — TWeakPtr<FUICommandInfo> CommandWeak = InCommand;
436 Объявляет — auto IsEnabledFunction = [CommandWeak, CommandListWeak]() -> bool { const TSharedPtr<FUICommandInfo> Command = CommandWeak.Pin(); const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin(); if (Command && CommandList) { return CommandList->CanExecuteAction(Command.ToSharedRef()); } return false; };
448 Объявляет — auto ClickedFunction = [CommandWeak, CommandListWeak]() { const TSharedPtr<FUICommandInfo> Command = CommandWeak.Pin(); const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin(); if (Command && CommandList && CommandList->ExecuteAction(Command.ToSharedRef())) { return FReply::Handled(); } return FReply::Unhandled(); };
460 Возвращает SNew(SButton) .IsEnabled_Lambda(IsEnabledFunction) .OnClicked_Lambda(ClickedFunction) .ForegroundColor(FSlateColor::UseStyle()) .Text(InCommand->GetLabel()) .ToolTipText(InCommand->GetDescription())
```

<a id="sym-472177"></a>

## UE::TmvMediaEditor::TranscodeList::MakeCommandButton::__anon584191620102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 437 · function

```
bool UE::TmvMediaEditor::TranscodeList::MakeCommandButton::__anon584191620102()
```

Лямбда AST · строки 437–446

```
436 Захват лямбды — [CommandWeak, CommandListWeak]
438 Объявляет — const TSharedPtr<FUICommandInfo> Command = CommandWeak.Pin();
439 Объявляет — const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
441 Если (Command && CommandList)
443   Возвращает CommandList->CanExecuteAction(Command.ToSharedRef())
445 Возвращает false
```

<a id="sym-472178"></a>

## UE::TmvMediaEditor::TranscodeList::MakeCommandButton::__anon584191620202

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 449 · function

```
UE::TmvMediaEditor::TranscodeList::MakeCommandButton::__anon584191620202()
```

Лямбда AST · строки 449–458

```
448 Захват лямбды — [CommandWeak, CommandListWeak]
450 Объявляет — const TSharedPtr<FUICommandInfo> Command = CommandWeak.Pin();
451 Объявляет — const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
453 Если (Command && CommandList && CommandList->ExecuteAction(Command.ToSharedRef()))
455   Возвращает FReply::Handled()
457 Возвращает FReply::Unhandled()
```

<a id="sym-472179"></a>

## UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::FAddedItemsScopedSelectionModifier

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 479 · function

```
UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::FAddedItemsScopedSelectionModifier(const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle,const TSharedPtr<SListView<TSharedPtr<FTmvMediaTranscodeJobListItem>>> & InJobListView)
```

AST · строки 479–489

```
482 Инициализирует — : ListHandle(InListHandle) , JobListView(InJobListView)
485 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
487   Вызывает List->GetOnItemEvent().AddRaw(this, &FAddedItemsScopedSelectionModifier::OnTranscodeListItemEvent)
```

<a id="sym-472180"></a>

## UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::~FAddedItemsScopedSelectionModifier

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 491 · function

```
UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::~FAddedItemsScopedSelectionModifier()
```

AST · строки 491–555

```
493 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
495   Вызывает List->GetOnItemEvent().RemoveAll(this)
498 Если (!JobListView)
500   Завершает вызов без значения
503 Вызывает JobListView->ClearSelection()
505 Если (AddedItemIds.IsEmpty())
507   Завершает вызов без значения
510 Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> NewSelectedItems;
511 Вызывает NewSelectedItems.Reserve(AddedItemIds.Num())
513 Объявляет — const TArrayView<const TSharedPtr<FTmvMediaTranscodeJobListItem>>& Items = JobListView->GetItems();
515 Если (AddedItemIds.Num() > 1)
518   Объявляет — TMap<FGuid, const TSharedPtr<FTmvMediaTranscodeJobListItem>> ItemMapByIds;
520   Вызывает ItemMapByIds.Reserve(Items.Num())
521   Перебор — for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& Item : Items)
523     Вызывает ItemMapByIds.Add(Item->ItemId, Item)
526   Перебор — for (const FGuid& ItemId : AddedItemIds)
528     Если (const TSharedPtr<FTmvMediaTranscodeJobListItem>* FoundItem = ItemMapByIds.Find(ItemId))
530       Вызывает NewSelectedItems.Add(*FoundItem)
534 Иначе
536   Перебор — for (const FGuid& ItemId : AddedItemIds)
538     Объявляет — const TSharedPtr<FTmvMediaTranscodeJobListItem>* FoundItem = Items.FindByPredicate([ItemId](const TSharedPtr<FTmvMediaTranscodeJobListItem>& InItem) { return InItem->ItemId == ItemId; });
544     Если (FoundItem)
546       Вызывает NewSelectedItems.Add(*FoundItem)
551 Если (NewSelectedItems.Num())
553   Вызывает JobListView->SetItemSelection(NewSelectedItems, /*bSelected*/ true)
```

<a id="sym-472181"></a>

## UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::~FAddedItemsScopedSelectionModifier::__anon584191620302

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 540 · function

```
UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::~FAddedItemsScopedSelectionModifier::__anon584191620302(const TSharedPtr<FTmvMediaTranscodeJobListItem>& InItem)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [ItemId]
541 Возвращает InItem->ItemId == ItemId
```

<a id="sym-472182"></a>

## UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::OnTranscodeListItemEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 558 · function

```
void UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier::OnTranscodeListItemEvent(const UTmvMediaTranscodeList * InList,const FTmvMediaTranscodeListItemEventArgs & InArgs)
```

AST · строки 558–572

```
560 Если (InArgs.Type == ETmvMediaTranscodeListItemEventType::ItemsAdded && InList)
563   Перебор — for (int32 ItemIndex : InArgs.ItemIndices)
565     Объявляет — const FTmvMediaTranscodeListItem& Item = InList->GetItem(ItemIndex);
566     Если (Item.Id.IsValid())
568       Вызывает AddedItemIds.AddUnique(Item.Id)
```

<a id="sym-472183"></a>

## STmvMediaTranscodeList::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 586 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STmvMediaTranscodeList::Construct(const FArguments & InArgs)
```

AST · строки 586–723

```
588 Записывает в ListHandle значение InArgs._ListHandle
590 Если (ListHandle)
592   Записывает в JobList значение FTmvMediaTranscodeJobListItem::BuildListItems(ListHandle->Get())
594   Если (UTmvMediaTranscodeList* List = ListHandle->Get())
596     Вызывает List->GetOnItemEvent().AddSP(this, &STmvMediaTranscodeList::OnTranscodeListItemEvent)
599   Вызывает ListHandle->OnGetCurrentSelectionDelegate.BindSPLambda(this, [this]() { TArray<int32> SelectedIndices; if (JobListView) { TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems(); SelectedIndices.Reserve(SelectedItems.Num()); for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& SelectedItem : SelectedItems) { SelectedIndices.Add(SelectedItem->ItemIndex); } } return SelectedIndices; })
614   Вызывает ListHandle->OnGetNumSelectedDelegate.BindSPLambda(this, [this]() { return JobListView ? JobListView->GetNumItemsSelected() : 0; })
619   Вызывает ListHandle->GetOnTranscodeListChanged().AddSPLambda(this, [this](UTmvMediaTranscodeList* InPreviousList, UTmvMediaTranscodeList* InNewList) { if (InPreviousList) { InPreviousList->GetOnItemEvent().RemoveAll(this); } if (InNewList) { InNewList->GetOnItemEvent().AddSP(this, &STmvMediaTranscodeList::OnTranscodeListItemEvent); } FTmvMediaTranscodeJobListItem::RefreshList(JobList, InNewList); if (JobListView) { JobListView->RebuildList(); JobListView->ClearSelection(); } })
639 Объявляет — using namespace UE::TmvMediaEditor::TranscodeList;
642 Записывает в CommandList значение MakeShared<FUICommandList>()
643 Вызывает BindCommands(CommandList)
644 Если (InArgs._CommandList)
646   Вызывает CommandList->Append(InArgs._CommandList.ToSharedRef())
649 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &STmvMediaTranscodeList::CanAddJob) .OnClicked(this, &STmvMediaTranscodeList::OnAddJob) .ForegroundColor(FSlateColor::UseStyle()) .Text(LOCTEXT("AddJobButtonLabel", "Add Job")) .ToolTipText(LOCTEXT("AddJobButtonToolTip", "Add New Job in the list")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &STmvMediaTranscodeList::CanDuplicateSelectedJobs) .OnClicked(this, &STmvMediaTranscodeList::OnDuplicateSelectedJobs) .ForegroundColor(FSlateColor::UseStyle()) .Text(LOCTEXT("DuplicateJobButtonLabel", "Duplicate Job")) .ToolTipText(LOCTEXT("DuplicateJobButtonToolTip", "Duplicate selected Job")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &STmvMediaTranscodeList::CanRemoveSelectedJobs) .OnClicked(this, &STmvMediaTranscodeList::OnRemoveSelectedJobs) .ForegroundColor(FSlateColor::UseStyle()) .Text(LOCTEXT("RemoveJobButtonLabel", "Remove Job(s)")) .ToolTipText(LOCTEXT("RemoveJobButtonToolTip", "Remove selected job(s) from the list.")) ] + SHorizontalBox::Slot() .AutoWidth() [ MakeCommandButton(FTmvMediaTranscodeListCommands::Get().ImportJobItem, CommandList) ] + SHorizontalBox::Slot() .AutoWidth() [ MakeCommandButton(FTmvMediaTranscodeListCommands::Get().ExportJobItem, CommandList) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(JobListView, SListView<TSharedPtr<FTmvMediaTranscodeJobListItem>>) .ListItemsSource(&JobList) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &STmvMediaTranscodeList::OnSelectionChanged) .OnGenerateRow(this, &STmvMediaTranscodeList::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(STmvMediaTranscodeJobListRow::ColumnName_JobName) .FillWidth(0.15f) .DefaultLabel(LOCTEXT("JobListHeader_Job", "Job")) +SHeaderRow::Column(STmvMediaTranscodeJobListRow::ColumnName_InputUrl) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("JobListHeader_Input", "Input")) +SHeaderRow::Column(STmvMediaTranscodeJobListRow::ColumnName_OutputPath) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("JobListHeader_Output", "Output")) + SHeaderRow::Column(STmvMediaTranscodeJobListRow::ColumnName_Status) .FixedWidth(80) .DefaultLabel(LOCTEXT("JobListHeader_Status", "Status")) ) ] ]
```

<a id="sym-472184"></a>

## STmvMediaTranscodeList::Construct::__anon584191620402

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 600 · function

```
STmvMediaTranscodeList::Construct::__anon584191620402()
```

Лямбда AST · строки 600–612

```
599 Захват лямбды — [this]
601 Объявляет — TArray<int32> SelectedIndices;
602 Если (JobListView)
604   Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems();
605   Вызывает SelectedIndices.Reserve(SelectedItems.Num())
606   Перебор — for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& SelectedItem : SelectedItems)
608     Вызывает SelectedIndices.Add(SelectedItem->ItemIndex)
611 Возвращает SelectedIndices
```

<a id="sym-472185"></a>

## STmvMediaTranscodeList::Construct::__anon584191620502

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 615 · function

```
STmvMediaTranscodeList::Construct::__anon584191620502()
```

Лямбда AST · строки 615–617

```
614 Захват лямбды — [this]
616 Возвращает JobListView ? JobListView->GetNumItemsSelected() : 0
```

<a id="sym-472186"></a>

## STmvMediaTranscodeList::Construct::__anon584191620602

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 620 · function

```
STmvMediaTranscodeList::Construct::__anon584191620602(UTmvMediaTranscodeList* InPreviousList, UTmvMediaTranscodeList* InNewList)
```

Лямбда AST · строки 620–636

```
619 Захват лямбды — [this]
621 Если (InPreviousList)
623   Вызывает InPreviousList->GetOnItemEvent().RemoveAll(this)
625 Если (InNewList)
627   Вызывает InNewList->GetOnItemEvent().AddSP(this, &STmvMediaTranscodeList::OnTranscodeListItemEvent)
630 Вызывает FTmvMediaTranscodeJobListItem::RefreshList(JobList, InNewList)
631 Если (JobListView)
633   Вызывает JobListView->RebuildList()
634   Вызывает JobListView->ClearSelection()
```

<a id="sym-472187"></a>

## STmvMediaTranscodeList::OnKeyDown

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 726 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply STmvMediaTranscodeList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 726–733

```
728 Если (CommandList && CommandList->ProcessCommandBindings(InKeyEvent))
730   Возвращает FReply::Handled()
732 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-472188"></a>

## STmvMediaTranscodeList::BindCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 735 · function

```
void STmvMediaTranscodeList::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 735–762

```
737 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
739 Вызывает InCommandList->MapAction(GenericCommands.Rename, FExecuteAction::CreateSP(this, &STmvMediaTranscodeList::RenameSelectedJob), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanRenameSelectedJob))
743 Вызывает InCommandList->MapAction(GenericCommands.Delete, FExecuteAction::CreateSPLambda(this, [this](){ OnRemoveSelectedJobs(); }), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanRemoveSelectedJobs))
747 Вызывает InCommandList->MapAction(GenericCommands.Cut, FExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CutSelectedJobs), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanCutSelectedJobs))
751 Вызывает InCommandList->MapAction(GenericCommands.Copy, FExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CopySelectedJobs), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanCopySelectedJobs))
755 Вызывает InCommandList->MapAction(GenericCommands.Paste, FExecuteAction::CreateSP(this, &STmvMediaTranscodeList::Paste), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanPaste))
759 Вызывает InCommandList->MapAction(GenericCommands.Duplicate, FExecuteAction::CreateSPLambda(this, [this](){ OnDuplicateSelectedJobs(); }), FCanExecuteAction::CreateSP(this, &STmvMediaTranscodeList::CanDuplicateSelectedJobs))
```

<a id="sym-472189"></a>

## STmvMediaTranscodeList::BindCommands::__anon584191620702

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 744 · function

```
STmvMediaTranscodeList::BindCommands::__anon584191620702()
```

Лямбда AST · строки 744–744

```
744 Захват лямбды — [this]
744 Вызывает OnRemoveSelectedJobs()
```

<a id="sym-472190"></a>

## STmvMediaTranscodeList::BindCommands::__anon584191620802

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 760 · function

```
STmvMediaTranscodeList::BindCommands::__anon584191620802()
```

Лямбда AST · строки 760–760

```
760 Захват лямбды — [this]
760 Вызывает OnDuplicateSelectedJobs()
```

<a id="sym-472191"></a>

## STmvMediaTranscodeList::OnGenerateRow

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 764 · function

```
TSharedRef<ITableRow> STmvMediaTranscodeList::OnGenerateRow(TSharedPtr<FTmvMediaTranscodeJobListItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 764–768

```
766 Возвращает SNew(STmvMediaTranscodeJobListRow, InOwnerTable) .Item(InItem)
```

<a id="sym-472192"></a>

## STmvMediaTranscodeList::OnSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 770 · function

```
void STmvMediaTranscodeList::OnSelectionChanged(TSharedPtr<FTmvMediaTranscodeJobListItem> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 770–802

```
772 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
774   Объявляет — TArray<int32, TInlineAllocator<1>> SelectedItemIndices;
776   Если (JobListView.IsValid())
778     Объявляет — const TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedRows = JobListView->GetSelectedItems();
779     Вызывает SelectedItemIndices.Reserve(SelectedRows.Num())
781     Объявляет — int32 PriorityItemIndex = INDEX_NONE;
784     Если (InItem)
786       Вызывает SelectedItemIndices.Add(InItem->ItemIndex)
787       Записывает в PriorityItemIndex значение InItem->ItemIndex
791     Перебор — for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& Row : SelectedRows)
793       Если (Row.IsValid() && Row->ItemIndex != PriorityItemIndex)
795         Вызывает SelectedItemIndices.Add(Row->ItemIndex)
800   Вызывает ListHandle->GetOnSelectionChanged().Broadcast(List, SelectedItemIndices)
```

<a id="sym-472193"></a>

## STmvMediaTranscodeList::IsSelectionValid

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 804 · function

```
bool STmvMediaTranscodeList::IsSelectionValid() const
```

AST · строки 804–807

```
806 Возвращает JobListView && JobListView->GetNumItemsSelected() > 0
```

<a id="sym-472194"></a>

## STmvMediaTranscodeList::CanAddJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 809 · function

```
bool STmvMediaTranscodeList::CanAddJob() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 809–812

```
811 Возвращает true
```

<a id="sym-472195"></a>

## STmvMediaTranscodeList::OnAddJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 814 · function

```
FReply STmvMediaTranscodeList::OnAddJob()
```

AST · строки 814–825

```
816 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
818   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddJobTransaction", "Add Job"));
819   Вызывает List->Modify()
821   Объявляет — UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier SelectionModifier(ListHandle, JobListView);
822   Вызывает List->InsertItemAt(List->GetNumItems(), nullptr)
824 Возвращает FReply::Handled()
```

<a id="sym-472196"></a>

## STmvMediaTranscodeList::OnDuplicateSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 827 · function

```
FReply STmvMediaTranscodeList::OnDuplicateSelectedJobs()
```

AST · строки 827–843

```
829 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
831   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateSelectionTransaction", "Duplicate Selected Job(s)"));
832   Вызывает List->Modify()
834   Объявляет — UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier SelectionModifier(ListHandle, JobListView);
835   Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems();
836   Перебор — for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& SelectedItem : SelectedItems)
839     Вызывает List->InsertItemAt(List->GetNumItems(), &List->GetItem(SelectedItem->ItemIndex))
842 Возвращает FReply::Handled()
```

<a id="sym-472197"></a>

## STmvMediaTranscodeList::OnRemoveSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 845 · function

```
FReply STmvMediaTranscodeList::OnRemoveSelectedJobs()
```

AST · строки 845–863

```
847 Если (UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr)
849   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveJobsTransaction", "Remove Selected Job(s)"));
850   Вызывает List->Modify()
852   Объявляет — TArray<int32> ItemsToRemove;
853   Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems();
854   Вызывает ItemsToRemove.Reserve(SelectedItems.Num())
855   Перебор — for (const TSharedPtr<FTmvMediaTranscodeJobListItem>& SelectedItem : SelectedItems)
857     Вызывает ItemsToRemove.Add(SelectedItem->ItemIndex)
860   Вызывает List->RemoveItems(ItemsToRemove)
862 Возвращает FReply::Handled()
```

<a id="sym-472198"></a>

## STmvMediaTranscodeList::CanRenameSelectedJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 865 · function

```
bool STmvMediaTranscodeList::CanRenameSelectedJob() const
```

AST · строки 865–868

```
867 Возвращает JobListView && JobListView->GetNumItemsSelected() == 1
```

<a id="sym-472199"></a>

## STmvMediaTranscodeList::RenameSelectedJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 870 · function

```
void STmvMediaTranscodeList::RenameSelectedJob()
```

AST · строки 870–883

```
872 Если (JobListView)
874   Объявляет — const TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems();
875   Если (SelectedItems.Num() > 0)
877     Если (TSharedPtr<SInlineEditableTextBlock> NameEditableBox = SelectedItems[0]->NameEditableBoxWeak.Pin())
879       Вызывает NameEditableBox->EnterEditingMode()
```

<a id="sym-472200"></a>

## STmvMediaTranscodeList::CutSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 885 · function

```
void STmvMediaTranscodeList::CutSelectedJobs()
```

AST · строки 885–889

```
887 Вызывает CopySelectedJobs()
888 Вызывает OnRemoveSelectedJobs()
```

<a id="sym-472201"></a>

## STmvMediaTranscodeList::CopySelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 896 · function

```
void STmvMediaTranscodeList::CopySelectedJobs()
```

AST · строки 896–932

```
898 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
899 Если (!List || !JobListView)
901   Завершает вызов без значения
904 Объявляет — TArray<TSharedPtr<FTmvMediaTranscodeJobListItem>> SelectedItems = JobListView->GetSelectedItems();
905 Если (SelectedItems.IsEmpty())
907   Вызывает UE_LOGF(LogTmvMediaEditor, Warning, "No items selected.")
908   Завершает вызов без значения
911 Объявляет — TArray<FTmvMediaTranscodeListItem> Items;
912 Вызывает Items.Reserve(SelectedItems.Num())
913 Перебор — for(const TSharedPtr<FTmvMediaTranscodeJobListItem>& SelectedItem : SelectedItems)
915   Если (SelectedItem)
917     Вызывает Items.Add(List->GetItem(SelectedItem->ItemIndex))
921 Объявляет — TArray<uint8> Memory;
922 Объявляет — FMemoryWriter MemoryWriter(Memory);
923 Если (!UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListItemsToJson(MemoryWriter, Items))
925   Завершает вызов без значения
928 Объявляет — FString SerializedString = UE::TmvMedia::SerializationUtils::BytesToString(Memory);
930 Записывает в SerializedString значение *FString::Printf(TEXT("%s%s"), *UE::TmvMediaEditor::TranscodeList::JobClipboardPrefix, *SerializedString)
931 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SerializedString)
```

<a id="sym-472202"></a>

## STmvMediaTranscodeList::CanPaste

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 934 · function

```
bool STmvMediaTranscodeList::CanPaste() const
```

AST · строки 934–943

```
936 Если (CanAddJob())
938   Объявляет — FString PastedText;
939   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
940   Возвращает PastedText.StartsWith(UE::TmvMediaEditor::TranscodeList::JobClipboardPrefix)
942 Возвращает false
```

<a id="sym-472203"></a>

## STmvMediaTranscodeList::Paste

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 945 · function

```
void STmvMediaTranscodeList::Paste()
```

AST · строки 945–987

```
947 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
948 Если (!List)
950   Завершает вызов без значения
953 Объявляет — FString PastedText;
954 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
956 Если (!PastedText.StartsWith(UE::TmvMediaEditor::TranscodeList::JobClipboardPrefix))
958   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Paste Jobs: clipboard data is not the expected format.")
959   Завершает вызов без значения
962 Вызывает PastedText.RightChopInline(UE::TmvMediaEditor::TranscodeList::JobClipboardPrefix.Len())
964 Объявляет — TArray<FTmvMediaTranscodeListItem> Items;
965 Объявляет — FMemoryReaderView Reader(UE::TmvMedia::SerializationUtils::ValueToConstBytesView(PastedText));
967 Если (!UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListItemsFromJson(Reader, Items))
969   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Paste Jobs: Failed to parse clipboard data.")
970   Завершает вызов без значения
973 Если (Items.IsEmpty())
975   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Paste Jobs: Pasted item list is empty.")
976   Завершает вызов без значения
979 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteJobTransaction", "Paste Job"));
980 Вызывает List->Modify()
982 Объявляет — UE::TmvMediaEditor::TranscodeList::FAddedItemsScopedSelectionModifier SelectionModifier(ListHandle, JobListView);
983 Перебор — for (const FTmvMediaTranscodeListItem& Item : Items)
985   Вызывает List->InsertItemAt(List->GetNumItems(), &Item)
```

<a id="sym-472204"></a>

## STmvMediaTranscodeList::OnTranscodeListItemEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.cpp, строка 989 · function

```
void STmvMediaTranscodeList::OnTranscodeListItemEvent(const UTmvMediaTranscodeList * InList,const FTmvMediaTranscodeListItemEventArgs & InArgs)
```

AST · строки 989–1013

```
992 Объявляет — UTmvMediaTranscodeList* CurrentList = ListHandle ? ListHandle->Get() : nullptr;
993 Если (CurrentList && CurrentList == InList)
995   Вызывает FTmvMediaTranscodeJobListItem::RefreshList(JobList, CurrentList)
996   Если (JobListView)
1003     Если (InArgs.Type != ETmvMediaTranscodeListItemEventType::ItemsModified)
1005       Вызывает JobListView->RebuildList()
1007     Если (InArgs.Type == ETmvMediaTranscodeListItemEventType::ItemsRemoved || InArgs.Type == ETmvMediaTranscodeListItemEventType::ItemsReordered)
1009       Вызывает JobListView->ClearSelection()
```

<a id="sym-472205"></a>

## STmvMediaTranscodeList::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 23 · function

```
STmvMediaTranscodeList::SLATE_BEGIN_ARGS(STmvMediaTranscodeList)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-472206"></a>

## STmvMediaTranscodeList::SLATE_ARGUMENT

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 25 · prototype

```
STmvMediaTranscodeList::SLATE_ARGUMENT(TSharedPtr<FTmvMediaTranscodeListHandle>,ListHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Handle to the transcode list object.
```

<a id="sym-472207"></a>

## STmvMediaTranscodeList::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 32 · prototype

```
void STmvMediaTranscodeList::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-472208"></a>

## STmvMediaTranscodeList::OnKeyDown

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 35 · prototype

```
FReply STmvMediaTranscodeList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-472209"></a>

## STmvMediaTranscodeList::BindCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 40 · prototype

```
void STmvMediaTranscodeList::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0473.md#sym-472188)

Комментарий исходника

```
Bind this widget's commands to the command list.
```

<a id="sym-472210"></a>

## STmvMediaTranscodeList::OnGenerateRow

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 43 · prototype

```
TSharedRef<ITableRow> STmvMediaTranscodeList::OnGenerateRow(TSharedPtr<FTmvMediaTranscodeJobListItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472191)

Комментарий исходника

```
JobListView (SListView) row widget generation handler.
```

<a id="sym-472211"></a>

## STmvMediaTranscodeList::OnSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 46 · prototype

```
void STmvMediaTranscodeList::OnSelectionChanged(TSharedPtr<FTmvMediaTranscodeJobListItem> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0473.md#sym-472192)

Комментарий исходника

```
JobListView (SListView) selection change handler.
```

<a id="sym-472212"></a>

## STmvMediaTranscodeList::IsSelectionValid

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 49 · prototype

```
bool STmvMediaTranscodeList::IsSelectionValid() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472193)

Комментарий исходника

```
Returns true if the job view is valid and current item selection is not empty.
```

<a id="sym-472213"></a>

## STmvMediaTranscodeList::CanAddJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 52 · prototype

```
bool STmvMediaTranscodeList::CanAddJob() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472194)

Комментарий исходника

```
AddJob Button handlers
```

<a id="sym-472214"></a>

## STmvMediaTranscodeList::OnAddJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 53 · prototype

```
FReply STmvMediaTranscodeList::OnAddJob()
```

[Разбор связанной реализации](symbols-0473.md#sym-472195)

<a id="sym-472215"></a>

## STmvMediaTranscodeList::CanDuplicateSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 56 · function

```
bool STmvMediaTranscodeList::CanDuplicateSelectedJobs() const
```

Возвращает результат IsSelectionValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает IsSelectionValid()
```

<a id="sym-472216"></a>

## STmvMediaTranscodeList::OnDuplicateSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 57 · prototype

```
FReply STmvMediaTranscodeList::OnDuplicateSelectedJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472196)

<a id="sym-472217"></a>

## STmvMediaTranscodeList::CanRemoveSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 60 · function

```
bool STmvMediaTranscodeList::CanRemoveSelectedJobs() const
```

Возвращает результат IsSelectionValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает IsSelectionValid()
```

<a id="sym-472218"></a>

## STmvMediaTranscodeList::OnRemoveSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 61 · prototype

```
FReply STmvMediaTranscodeList::OnRemoveSelectedJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472197)

<a id="sym-472219"></a>

## STmvMediaTranscodeList::CanRenameSelectedJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 64 · prototype

```
bool STmvMediaTranscodeList::CanRenameSelectedJob() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472198)

Комментарий исходника

```
Rename Jobs Action handlers
```

<a id="sym-472220"></a>

## STmvMediaTranscodeList::RenameSelectedJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 65 · prototype

```
void STmvMediaTranscodeList::RenameSelectedJob()
```

[Разбор связанной реализации](symbols-0473.md#sym-472199)

<a id="sym-472221"></a>

## STmvMediaTranscodeList::CanCutSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 68 · function

```
bool STmvMediaTranscodeList::CanCutSelectedJobs() const
```

Возвращает результат IsSelectionValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает IsSelectionValid()
```

<a id="sym-472222"></a>

## STmvMediaTranscodeList::CutSelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 69 · prototype

```
void STmvMediaTranscodeList::CutSelectedJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472200)

<a id="sym-472223"></a>

## STmvMediaTranscodeList::CanCopySelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 72 · function

```
bool STmvMediaTranscodeList::CanCopySelectedJobs() const
```

Возвращает результат IsSelectionValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает IsSelectionValid()
```

<a id="sym-472224"></a>

## STmvMediaTranscodeList::CopySelectedJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 73 · prototype

```
void STmvMediaTranscodeList::CopySelectedJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472201)

<a id="sym-472225"></a>

## STmvMediaTranscodeList::CanPaste

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 76 · prototype

```
bool STmvMediaTranscodeList::CanPaste() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472202)

Комментарий исходника

```
Paste Jobs Action handlers
```

<a id="sym-472226"></a>

## STmvMediaTranscodeList::Paste

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 77 · prototype

```
void STmvMediaTranscodeList::Paste()
```

[Разбор связанной реализации](symbols-0473.md#sym-472203)

<a id="sym-472227"></a>

## STmvMediaTranscodeList::OnTranscodeListItemEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscodeList.h, строка 80 · prototype

```
void STmvMediaTranscodeList::OnTranscodeListItemEvent(const UTmvMediaTranscodeList * InList,const FTmvMediaTranscodeListItemEventArgs & InArgs)
```

[Разбор связанной реализации](symbols-0473.md#sym-472204)

Комментарий исходника

```
Transcode List Item Event Handler.
```

<a id="sym-472228"></a>

## UE::TmvMediaEditor::Transcoder::AddNotification

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 43 · function

```
void UE::TmvMediaEditor::Transcoder::AddNotification(const FText & InText,bool bSuccess)
```

AST · строки 43–54

```
45 Объявляет — FNotificationInfo Info(InText);
46 Записывает в Info.bFireAndForget значение true
47 Записывает в Info.FadeOutDuration значение 0.5f
48 Записывает в Info.ExpireDuration значение 2.0f
50 Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info))
52   Вызывает Notification->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-472229"></a>

## UE::TmvMediaEditor::Transcoder::CanOverwriteFile

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 56 · function

```
bool UE::TmvMediaEditor::Transcoder::CanOverwriteFile(const FString & InFilename)
```

AST · строки 56–66

```
58 Объявляет — FFormatNamedArguments Arguments;
59 Вызывает Arguments.Add(TEXT("Filename"), FText::FromString( InFilename ))
60 Объявляет — FText OverwriteMessageFormatting = LOCTEXT("OverwriteMessageFormatting", "Overwrite existing file {Filename}?");
61 Объявляет — FText DialogText = FText::Format( OverwriteMessageFormatting, Arguments );
62 Объявляет — FText DialogTitle = LOCTEXT("OverwriteDialogTitle", "Warning");
64 Объявляет — EAppReturnType::Type RetVal = FMessageDialog::Open( EAppMsgType::YesNo, DialogText, DialogTitle );
65 Возвращает RetVal == EAppReturnType::Yes
```

<a id="sym-472230"></a>

## STmvMediaTranscoder::~STmvMediaTranscoder

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 69 · prototype

```
STmvMediaTranscoder::~STmvMediaTranscoder()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472231"></a>

## STmvMediaTranscoder::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 72 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STmvMediaTranscoder::Construct(const FArguments & InArgs)
```

AST · строки 72–216

```
74 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
75 Объявляет — using namespace UE::TmvMedia::PathUtils;
77 Записывает в CommandList значение MakeShared<FUICommandList>()
78 Вызывает BindCommands(CommandList)
81 Вызывает GConfig->GetString(*TmvMediaConfigSection, *LastJobItemConfigKey, LastJobItemPath, GEditorPerProjectIni)
82 Вызывает GConfig->GetString(*TmvMediaConfigSection, *TranscodeListConfigKey, TranscodeListPath, GEditorPerProjectIni)
85 Вызывает TranscodeList.Reset(NewObject<UTmvMediaTranscodeList>(GetTransientPackage(), NAME_None))
86 Записывает в TranscodeListHandle значение MakeShared<FTmvMediaTranscodeListHandle>()
87 Вызывает TranscodeListHandle->SetTranscodeList(TranscodeList.Get())
90 Объявляет — const FString ResolvedTranscodeListPath = ConvertSanitizedPathToFull(TranscodeListPath);
91 Если (FPaths::FileExists(ResolvedTranscodeListPath))
93   Если (!LoadJobList(ResolvedTranscodeListPath))
96     Вызывает ResetJobListPath()
100 Объявляет — FToolBarBuilder Toolbar(CommandList, FMultiBoxCustomization::None);
102 Вызывает Toolbar.AddToolBarButton(FTmvMediaTranscodeListCommands::Get().CreateNewJobList)
103 Вызывает Toolbar.AddToolBarButton(FTmvMediaTranscodeListCommands::Get().SaveJobListAs)
104 Вызывает Toolbar.AddToolBarButton(FTmvMediaTranscodeListCommands::Get().SaveJobList)
105 Вызывает Toolbar.AddToolBarButton(FTmvMediaTranscodeListCommands::Get().OpenJobList)
106 Вызывает Toolbar.AddToolBarButton(FTmvMediaTranscodeListCommands::Get().LoadJobList)
109 Операция — ChildSlot [ SNew(SScrollBox) // Tool/menu bar + SScrollBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) // fill all available horizontal space [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .AutoWidth() [ Toolbar.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SBox) .VAlign(VAlign_Center) // have text block vertically aligned (to match toolbar buttons) .HAlign(HAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text_Lambda([this]() { const FString CurrentPath = GetJobListPath(); const FText CurrentPathText = !CurrentPath.IsEmpty() ? FText::FromString(CurrentPath) : UntitledDocumentName; // todo: add '*' if the edited asset is dirty. return FText::Format(LOCTEXT("JobListPathBox", "{0}"), CurrentPathText); }) ] ] ] ] // Add details view. + SScrollBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.7) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(STmvMediaTranscodeList) .ListHandle(TranscodeListHandle) .CommandList(CommandList) ] // Add Job Control buttons. + SVerticalBox::Slot() .Padding(8.0f) .AutoHeight() .VAlign(VAlign_Top) // Keep with the list above. .HAlign(HAlign_Right) [ SAssignNew(JobControls, STmvMediaTranscoderJobControls, TranscodeListHandle) ] + SVerticalBox::Slot() .Padding(8.0f) .AutoHeight() .VAlign(VAlign_Top) // Keep with the previous widget. .HAlign(HAlign_Fill) [ SNew(STmvMediaTranscodeJobMonitor) ] ] + SSplitter::Slot() .Value(0.3) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &STmvMediaTranscoder::GetDetailsViewWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(STmvMediaTranscoderJobDetails, TranscodeListHandle) ] + SWidgetSwitcher::Slot() .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Content() [ SNew(STextBlock) .Text(LOCTEXT("NoJobSelected", "Select a job to view details.")) ] ] ] ] ]
```

<a id="sym-472232"></a>

## STmvMediaTranscoder::Construct::__anondfd1c6380102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 148 · function

```
STmvMediaTranscoder::Construct::__anondfd1c6380102()
```

Лямбда AST · строки 148–153

```
147 Захват лямбды — [this]
149 Объявляет — const FString CurrentPath = GetJobListPath();
150 Объявляет — const FText CurrentPathText = !CurrentPath.IsEmpty() ? FText::FromString(CurrentPath) : UntitledDocumentName;
152 Возвращает FText::Format(LOCTEXT("JobListPathBox", "{0}"), CurrentPathText)
```

<a id="sym-472233"></a>

## STmvMediaTranscoder::OnKeyDown

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 219 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply STmvMediaTranscoder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 219–226

```
221 Если (CommandList && CommandList->ProcessCommandBindings(InKeyEvent))
223   Возвращает FReply::Handled()
225 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-472234"></a>

## STmvMediaTranscoder::GetDetailsViewWidgetIndex

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 228 · function

```
int32 STmvMediaTranscoder::GetDetailsViewWidgetIndex() const
```

AST · строки 228–235

```
230 Если (TranscodeListHandle && TranscodeListHandle->GetNumSelected() != 0)
232   Возвращает 0
234 Возвращает 1
```

<a id="sym-472235"></a>

## STmvMediaTranscoder::BindCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 237 · function

```
void STmvMediaTranscoder::BindCommands(const TSharedPtr<FUICommandList> & InCommandBindings)
```

AST · строки 237–266

```
239 Объявляет — const FTmvMediaTranscodeListCommands& ListCommands = FTmvMediaTranscodeListCommands::Get();
241 Вызывает InCommandBindings->MapAction(ListCommands.CreateNewJobList, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnCreateNewJobList), FCanExecuteAction::CreateSP(this, &STmvMediaTranscoder::CanCreateNewJobList))
245 Вызывает InCommandBindings->MapAction(ListCommands.OpenJobList, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnOpenJobList))
248 Вызывает InCommandBindings->MapAction(ListCommands.LoadJobList, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnLoadJobList), FCanExecuteAction::CreateSP(this, &STmvMediaTranscoder::CanLoadJobList))
252 Вызывает InCommandBindings->MapAction(ListCommands.SaveJobList, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnSaveJobList), FCanExecuteAction::CreateSP(this, &STmvMediaTranscoder::CanSaveJobList))
256 Вызывает InCommandBindings->MapAction(ListCommands.SaveJobListAs, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnSaveJobListAs))
259 Вызывает InCommandBindings->MapAction(ListCommands.ImportJobItem, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnImportJobItemFrom), FCanExecuteAction::CreateSP(this, &STmvMediaTranscoder::IsItemSelectionValid))
263 Вызывает InCommandBindings->MapAction(ListCommands.ExportJobItem, FExecuteAction::CreateSP(this, &STmvMediaTranscoder::OnExportJobItemAs), FCanExecuteAction::CreateSP(this, &STmvMediaTranscoder::IsItemSelectionValid))
```

<a id="sym-472236"></a>

## STmvMediaTranscoder::CanCreateNewJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 268 · function

```
bool STmvMediaTranscoder::CanCreateNewJobList() const
```

AST · строки 268–275

```
270 Если (JobControls)
272   Возвращает !JobControls->IsProcessing()
274 Возвращает false
```

<a id="sym-472237"></a>

## STmvMediaTranscoder::OnCreateNewJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 277 · function

```
void STmvMediaTranscoder::OnCreateNewJobList()
```

AST · строки 277–291

```
279 Если (JobControls && JobControls->IsProcessing())
281   Завершает вызов без значения
284 Если (ensureMsgf(TranscodeListHandle, TEXT("Invalid transcode list handle")))
287   Вызывает TranscodeList.Reset(NewObject<UTmvMediaTranscodeList>(GetTransientPackage(), NAME_None))
288   Вызывает TranscodeListHandle->SetTranscodeList(TranscodeList.Get())
289   Вызывает ResetJobListPath()
```

<a id="sym-472238"></a>

## STmvMediaTranscoder::OnOpenJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 293 · function

```
void STmvMediaTranscoder::OnOpenJobList()
```

AST · строки 293–319

```
295 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
298 Объявляет — TArray<FString> Filenames;
300 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
302   Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("OpenJobListDialogTitle", "Open").ToString(), GetJobListBrowseDirectory(), TEXT(""), JobFileTypeFilter, EFileDialogFlags::None, Filenames )
313 Если (Filenames.Num() > 0)
316   Вызывает SetJobListPath(Filenames[0])
317   Вызывает OnLoadJobList()
```

<a id="sym-472239"></a>

## STmvMediaTranscoder::CanLoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 321 · function

```
bool STmvMediaTranscoder::CanLoadJobList() const
```

AST · строки 321–324

```
323 Возвращает !TranscodeListPath.IsEmpty()
```

<a id="sym-472240"></a>

## STmvMediaTranscoder::OnLoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 326 · function

```
void STmvMediaTranscoder::OnLoadJobList()
```

AST · строки 326–335

```
328 Объявляет — static const FText LoadSuccess = LOCTEXT("LoadListNotificationOk", "Transcode List Loaded Successfully");
329 Объявляет — static const FText LoadFailure = LOCTEXT("LoadListNotificationFail", "Loading Transcode List Failed");
331 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
332 Объявляет — using namespace UE::TmvMedia::PathUtils;
333 Объявляет — bool bLoaded = LoadJobList(ConvertSanitizedPathToFull(TranscodeListPath));
334 Вызывает AddNotification(bLoaded ? LoadSuccess : LoadFailure, bLoaded)
```

<a id="sym-472241"></a>

## STmvMediaTranscoder::CanSaveJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 337 · function

```
bool STmvMediaTranscoder::CanSaveJobList() const
```

AST · строки 337–340

```
339 Возвращает !TranscodeListPath.IsEmpty()
```

<a id="sym-472242"></a>

## STmvMediaTranscoder::OnSaveJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 342 · function

```
void STmvMediaTranscoder::OnSaveJobList()
```

AST · строки 342–375

```
344 Объявляет — static const FText SaveSuccess = LOCTEXT("SaveListNotificationOk", "Transcode List Saved Successfully");
345 Объявляет — static const FText SaveFailure = LOCTEXT("SaveListNotificationFail", "Saving Transcode List Failed");
347 Объявляет — bool bSaved = false;
348 Если (TranscodeList.IsValid())
350   Если (TranscodeListPath.IsEmpty())
352     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Transcode list path is not specified.")
353     Завершает вызов без значения
356   Объявляет — const FString ResolvedTranscodeListPath = UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(TranscodeListPath);
357   Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(ResolvedTranscodeListPath), /*Tree*/ true)
358   Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*ResolvedTranscodeListPath));
359   Если (FileWriter)
361     Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
362     Записывает в bSaved значение SerializeTranscodeListToJson(*FileWriter, *TranscodeList.Get())
363     Если (!bSaved)
365       Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to serialize to json.")
368   Иначе
370     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to open \"%ls\" for writing.", *ResolvedTranscodeListPath)
374 Вызывает UE::TmvMediaEditor::Transcoder::AddNotification(bSaved ? SaveSuccess : SaveFailure, bSaved)
```

<a id="sym-472243"></a>

## STmvMediaTranscoder::OnSaveJobListAs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 377 · function

```
void STmvMediaTranscoder::OnSaveJobListAs()
```

AST · строки 377–411

```
379 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
382 Объявляет — TArray<FString> OutFilenames;
384 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
386   Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("JobListSaveAsDialogTitle", "Save As").ToString(), GetJobListBrowseDirectory(), TEXT(""), JobFileTypeFilter, EFileDialogFlags::None, OutFilenames )
397 Если (OutFilenames.Num() > 0)
399   Объявляет — FString OutFilename = OutFilenames[0];
402   Если (FPaths::FileExists(OutFilename) && !CanOverwriteFile(OutFilename))
404     Завершает вызов без значения
408   Вызывает SetJobListPath(OutFilename)
409   Вызывает OnSaveJobList()
```

<a id="sym-472244"></a>

## STmvMediaTranscoder::OnImportJobItemFrom

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 413 · function

```
void STmvMediaTranscoder::OnImportJobItemFrom()
```

AST · строки 413–449

```
415 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
417 Объявляет — int32 SelectedItem = GetFirstSelectedItem();
419 Если (SelectedItem == INDEX_NONE)
421   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Must select a job item.")
422   Вызывает AddNotification(LOCTEXT("ImportErrorNotification", "Must select a job item as target for importing."), /*Success*/false)
423   Завершает вызов без значения
427 Объявляет — TArray<FString> Filenames;
429 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
431   Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("ImportJobItemDialogTitle", "Import Job Item").ToString(), GetJobItemBrowseDirectory(), TEXT(""), JobFileTypeFilter, EFileDialogFlags::None, Filenames )
442 Если (Filenames.Num() > 0)
444   Если (LoadJobItem(SelectedItem, Filenames[0]))
446     Вызывает SetLastJobItemPath(Filenames[0])
```

<a id="sym-472245"></a>

## STmvMediaTranscoder::OnExportJobItemAs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 451 · function

```
void STmvMediaTranscoder::OnExportJobItemAs()
```

AST · строки 451–495

```
453 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
455 Объявляет — int32 SelectedItem = GetFirstSelectedItem();
457 Если (SelectedItem == INDEX_NONE)
459   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Must select a job item.")
460   Вызывает AddNotification(LOCTEXT("ExportErrorNotification", "Must select a job item to export."), /*Success*/false)
461   Завершает вызов без значения
465 Объявляет — TArray<FString> OutFilenames;
467 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
469   Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("ExportJobItemAsDialogTitle", "Export Job Item As").ToString(), GetJobItemBrowseDirectory(), TEXT(""), JobFileTypeFilter, EFileDialogFlags::None, OutFilenames )
480 Если (OutFilenames.Num() > 0)
482   Объявляет — FString OutFilename = OutFilenames[0];
485   Если (FPaths::FileExists(OutFilename) && !CanOverwriteFile(OutFilename))
487     Завершает вызов без значения
490   Если (SaveJobItem(SelectedItem, OutFilename))
492     Вызывает SetLastJobItemPath(OutFilename)
```

<a id="sym-472246"></a>

## STmvMediaTranscoder::GetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 497 · function

```
FString STmvMediaTranscoder::GetJobListPath() const
```

AST · строки 497–500

```
499 Возвращает TranscodeListPath
```

<a id="sym-472247"></a>

## STmvMediaTranscoder::SetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 502 · function

```
void STmvMediaTranscoder::SetJobListPath(const FString & InPath)
```

AST · строки 502–510

```
504 Записывает в TranscodeListPath значение UE::TmvMedia::PathUtils::GetSanitizedPath(InPath)
507 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
508 Вызывает GConfig->SetString(*TmvMediaConfigSection, *TranscodeListConfigKey, *TranscodeListPath, GEditorPerProjectIni)
509 Вызывает GConfig->Flush(/*bRemoveFromCache*/ false, GEditorPerProjectIni)
```

<a id="sym-472248"></a>

## STmvMediaTranscoder::ResetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 512 · function

```
void STmvMediaTranscoder::ResetJobListPath()
```

AST · строки 512–520

```
514 Вызывает TranscodeListPath.Reset()
517 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
518 Вызывает GConfig->SetString(*TmvMediaConfigSection, *TranscodeListConfigKey, *TranscodeListPath, GEditorPerProjectIni)
519 Вызывает GConfig->Flush(/*bRemoveFromCache*/ false, GEditorPerProjectIni)
```

<a id="sym-472249"></a>

## STmvMediaTranscoder::GetJobListBrowseDirectory

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 522 · function

```
FString STmvMediaTranscoder::GetJobListBrowseDirectory() const
```

AST · строки 522–531

```
524 Если (!TranscodeListPath.IsEmpty())
526   Объявляет — using namespace UE::TmvMedia::PathUtils;
527   Возвращает FPaths::GetPath(ConvertSanitizedPathToFull(TranscodeListPath))
530 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
```

<a id="sym-472250"></a>

## STmvMediaTranscoder::LoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 533 · function

```
bool STmvMediaTranscoder::LoadJobList(const FString & InPath)
```

AST · строки 533–558

```
535 Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InPath));
536 Если (FileReader)
538   Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
539   Объявляет — TStrongObjectPtr<UTmvMediaTranscodeList> NewTranscodeList;
540   Вызывает NewTranscodeList.Reset(NewObject<UTmvMediaTranscodeList>(GetTransientPackage(), NAME_None))
541   Вызывает NewTranscodeList->SetFlags(RF_Public | RF_Transactional)
543   Если (DeserializeTranscodeListFromJson(*FileReader, *NewTranscodeList))
545     Если (ensureMsgf(TranscodeListHandle, TEXT("Invalid transcode list handle")))
547       Вызывает TranscodeList.Reset(NewTranscodeList.Get())
548       Вызывает TranscodeListHandle->SetTranscodeList(TranscodeList.Get())
549       Возвращает true
553 Иначе
555   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to open files \"%ls\".", *InPath)
557 Возвращает false
```

<a id="sym-472251"></a>

## STmvMediaTranscoder::GetFirstSelectedItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 560 · function

```
int32 STmvMediaTranscoder::GetFirstSelectedItem() const
```

AST · строки 560–568

```
562 Если (TranscodeListHandle)
564   Объявляет — TArray<int32> Selection = TranscodeListHandle->GetCurrentSelection();
565   Возвращает !Selection.IsEmpty() ? Selection[0] : INDEX_NONE
567 Возвращает INDEX_NONE
```

<a id="sym-472252"></a>

## STmvMediaTranscoder::GetLastJobItemPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 570 · function

```
FString STmvMediaTranscoder::GetLastJobItemPath() const
```

AST · строки 570–573

```
572 Возвращает LastJobItemPath
```

<a id="sym-472253"></a>

## STmvMediaTranscoder::SetLastJobItemPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 575 · function

```
void STmvMediaTranscoder::SetLastJobItemPath(const FString & InPath)
```

AST · строки 575–583

```
577 Записывает в LastJobItemPath значение UE::TmvMedia::PathUtils::GetSanitizedPath(InPath)
580 Объявляет — using namespace UE::TmvMediaEditor::Transcoder;
581 Вызывает GConfig->SetString(*TmvMediaConfigSection, *LastJobItemConfigKey, *LastJobItemPath, GEditorPerProjectIni)
582 Вызывает GConfig->Flush(/*bRemoveFromCache*/ false, GEditorPerProjectIni)
```

<a id="sym-472254"></a>

## STmvMediaTranscoder::GetJobItemBrowseDirectory

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 585 · function

```
FString STmvMediaTranscoder::GetJobItemBrowseDirectory() const
```

AST · строки 585–594

```
587 Если (!LastJobItemPath.IsEmpty())
589   Объявляет — using namespace UE::TmvMedia::PathUtils;
590   Возвращает FPaths::GetPath(ConvertSanitizedPathToFull(LastJobItemPath))
593 Возвращает GetJobListBrowseDirectory()
```

<a id="sym-472255"></a>

## STmvMediaTranscoder::LoadJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 597 · function

```
bool STmvMediaTranscoder::LoadJobItem(int32 InItemIndex,const FString & InJobItemPath)
```

AST · строки 597–627

```
599 Объявляет — static const FText LoadSuccess = LOCTEXT("LoadNotificationOk", "Job Item Loaded Successfully");
600 Объявляет — static const FText LoadFailure = LOCTEXT("LoadNotificationFail", "Loading Job Item Failed");
602 Объявляет — bool bLoaded = false;
603 Если (TranscodeList && TranscodeList->IsValidItemIndex(InItemIndex))
605   Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InJobItemPath));
606   Если (FileReader)
608     Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
609     Объявляет — FTmvMediaTranscodeJobSettings NewJobSettings;
610     Объявляет — TInstancedStruct<FTmvMediaEncoderOptions> NewEncoderOptions;
612     Если (DeserializeTranscodeJobSettingsFromJson(*FileReader, &NewJobSettings, NewEncoderOptions))
614       Если (FTmvMediaTranscodeListItem* Item = TranscodeList->GetItemMutable(InItemIndex))
616         Записывает в Item->Settings значение NewJobSettings
617         Записывает в Item->EncoderOptions значение NewEncoderOptions
618         Записывает в bLoaded значение true
619         Вызывает TranscodeList->GetOnItemEvent().Broadcast(TranscodeList.Get(), {ETmvMediaTranscodeListItemEventType::ItemsModified, {InItemIndex}})
625 Вызывает UE::TmvMediaEditor::Transcoder::AddNotification(bLoaded ? LoadSuccess : LoadFailure, bLoaded)
626 Возвращает bLoaded
```

<a id="sym-472256"></a>

## STmvMediaTranscoder::SaveJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.cpp, строка 629 · function

```
bool STmvMediaTranscoder::SaveJobItem(int32 InItemIndex,const FString & InJobItemPath)
```

AST · строки 629–659

```
631 Объявляет — static const FText SaveSuccess = LOCTEXT("SaveNotificationOk", "Config Saved Successfully");
632 Объявляет — static const FText SaveFailure = LOCTEXT("SaveNotificationFail", "Saving Config Failed");
634 Объявляет — bool bSaved = false;
635 Если (TranscodeList && TranscodeList->IsValidItemIndex(InItemIndex))
637   Объявляет — const FString JobItemFullPath = UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(InJobItemPath);
638   Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(JobItemFullPath), /*Tree*/ true)
640   Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*JobItemFullPath));
641   Если (FileWriter)
643     Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
644     Объявляет — const FTmvMediaTranscodeListItem& JobItem = TranscodeList->GetItem(InItemIndex);
645     Записывает в bSaved значение SerializeTranscodeJobSettingsToJson(*FileWriter, &JobItem.Settings, JobItem.EncoderOptions)
646     Если (!bSaved)
648       Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to serialize to json.")
651   Иначе
653     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to open \"%ls\" for writing.", *JobItemFullPath)
657 Вызывает UE::TmvMediaEditor::Transcoder::AddNotification(bSaved ? SaveSuccess : SaveFailure, bSaved)
658 Возвращает bSaved
```

<a id="sym-472257"></a>

## STmvMediaTranscoder::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 20 · function

```
STmvMediaTranscoder::SLATE_BEGIN_ARGS(STmvMediaTranscoder)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-472258"></a>

## STmvMediaTranscoder::~STmvMediaTranscoder

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 23 · prototype

```
SLATE_END_ARGS () STmvMediaTranscoder::~STmvMediaTranscoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-472259"></a>

## STmvMediaTranscoder::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 25 · prototype

```
void STmvMediaTranscoder::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-472260"></a>

## STmvMediaTranscoder::OnKeyDown

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 28 · prototype

```
FReply STmvMediaTranscoder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-472261"></a>

## STmvMediaTranscoder::GetDetailsViewWidgetIndex

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 33 · prototype

```
int32 STmvMediaTranscoder::GetDetailsViewWidgetIndex() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472234)

Комментарий исходника

```
Details View Widget switcher handler. Returns which widget index to view.
```

<a id="sym-472262"></a>

## STmvMediaTranscoder::BindCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 40 · prototype

```
void STmvMediaTranscoder::BindCommands(const TSharedPtr<FUICommandList> & InCommandBindings)
```

[Разбор связанной реализации](symbols-0473.md#sym-472235)

Комментарий исходника

```
Allows the editors to bind commands.

@param InCommandBindings The existing command bindings to map to.
```

<a id="sym-472263"></a>

## STmvMediaTranscoder::CanCreateNewJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 43 · prototype

```
bool STmvMediaTranscoder::CanCreateNewJobList() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472236)

Комментарий исходника

```
Job List Command handlers
```

<a id="sym-472264"></a>

## STmvMediaTranscoder::OnCreateNewJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 44 · prototype

```
void STmvMediaTranscoder::OnCreateNewJobList()
```

[Разбор связанной реализации](symbols-0473.md#sym-472237)

<a id="sym-472265"></a>

## STmvMediaTranscoder::OnOpenJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 45 · prototype

```
void STmvMediaTranscoder::OnOpenJobList()
```

[Разбор связанной реализации](symbols-0473.md#sym-472238)

<a id="sym-472266"></a>

## STmvMediaTranscoder::CanLoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 46 · prototype

```
bool STmvMediaTranscoder::CanLoadJobList() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472239)

<a id="sym-472267"></a>

## STmvMediaTranscoder::OnLoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 47 · prototype

```
void STmvMediaTranscoder::OnLoadJobList()
```

[Разбор связанной реализации](symbols-0473.md#sym-472240)

<a id="sym-472268"></a>

## STmvMediaTranscoder::CanSaveJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 48 · prototype

```
bool STmvMediaTranscoder::CanSaveJobList() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472241)

<a id="sym-472269"></a>

## STmvMediaTranscoder::OnSaveJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 49 · prototype

```
void STmvMediaTranscoder::OnSaveJobList()
```

[Разбор связанной реализации](symbols-0473.md#sym-472242)

<a id="sym-472270"></a>

## STmvMediaTranscoder::OnSaveJobListAs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 50 · prototype

```
void STmvMediaTranscoder::OnSaveJobListAs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472243)

<a id="sym-472271"></a>

## STmvMediaTranscoder::OnImportJobItemFrom

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 51 · prototype

```
void STmvMediaTranscoder::OnImportJobItemFrom()
```

[Разбор связанной реализации](symbols-0473.md#sym-472244)

<a id="sym-472272"></a>

## STmvMediaTranscoder::OnExportJobItemAs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 52 · prototype

```
void STmvMediaTranscoder::OnExportJobItemAs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472245)

<a id="sym-472273"></a>

## STmvMediaTranscoder::GetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 55 · prototype

```
FString STmvMediaTranscoder::GetJobListPath() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472246)

Комментарий исходника

```
Returns the current job list file path.
```

<a id="sym-472274"></a>

## STmvMediaTranscoder::SetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 58 · prototype

```
void STmvMediaTranscoder::SetJobListPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472247)

Комментарий исходника

```
Sets the current job list file path. This will persist in the transcoder config settings.
```

<a id="sym-472275"></a>

## STmvMediaTranscoder::ResetJobListPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 61 · prototype

```
void STmvMediaTranscoder::ResetJobListPath()
```

[Разбор связанной реализации](symbols-0473.md#sym-472248)

Комментарий исходника

```
Reset the current job list file path. This will persist in the transcoder config settings.
```

<a id="sym-472276"></a>

## STmvMediaTranscoder::GetJobListBrowseDirectory

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 64 · prototype

```
FString STmvMediaTranscoder::GetJobListBrowseDirectory() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472249)

Комментарий исходника

```
Returns the default browse directory for the job list file dialog(s).
```

<a id="sym-472277"></a>

## STmvMediaTranscoder::LoadJobList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 67 · prototype

```
bool STmvMediaTranscoder::LoadJobList(const FString & InPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472250)

Комментарий исходника

```
Load a job list from the given file path. Only support json for now.
```

<a id="sym-472278"></a>

## STmvMediaTranscoder::GetFirstSelectedItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 70 · prototype

```
int32 STmvMediaTranscoder::GetFirstSelectedItem() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472251)

Комментарий исходника

```
Utility function to retrieve the first selected item.
```

<a id="sym-472279"></a>

## STmvMediaTranscoder::IsItemSelectionValid

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 73 · function

```
bool STmvMediaTranscoder::IsItemSelectionValid() const
```

AST · строки 73–76

```
75 Возвращает GetFirstSelectedItem() != INDEX_NONE
```

<a id="sym-472280"></a>

## STmvMediaTranscoder::GetLastJobItemPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 79 · prototype

```
FString STmvMediaTranscoder::GetLastJobItemPath() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472252)

Комментарий исходника

```
Returns the file path of the last exported job item.
```

<a id="sym-472281"></a>

## STmvMediaTranscoder::SetLastJobItemPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 82 · prototype

```
void STmvMediaTranscoder::SetLastJobItemPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472253)

Комментарий исходника

```
Set the file path of the last exported job item. This will persist in the transcoder config settings.
```

<a id="sym-472282"></a>

## STmvMediaTranscoder::GetJobItemBrowseDirectory

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 85 · prototype

```
FString STmvMediaTranscoder::GetJobItemBrowseDirectory() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472254)

Комментарий исходника

```
Returns the default browse directory for the job item file dialog(s).
```

<a id="sym-472283"></a>

## STmvMediaTranscoder::LoadJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 88 · prototype

```
bool STmvMediaTranscoder::LoadJobItem(int32 InItemIndex,const FString & InJobItemPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472255)

Комментарий исходника

```
Load (import) a job item in the current list from the given file path (support json format only for now).
```

<a id="sym-472284"></a>

## STmvMediaTranscoder::SaveJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoder.h, строка 91 · prototype

```
bool STmvMediaTranscoder::SaveJobItem(int32 InItemIndex,const FString & InJobItemPath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472256)

Комментарий исходника

```
Save (export) a job item from the current list to the given file path (support json format only for now).
```

<a id="sym-472285"></a>

## UE::TmvMediaEditor::Transcode::MakeJob

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 24 · function

```
UTmvMediaTranscodeJob * UE::TmvMediaEditor::Transcode::MakeJob(const FTmvMediaTranscodeListItem * InJobItem,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 24–30

```
27 Возвращает FTmvMediaTranscodeJobBuilder(*InJobItem) .OnPostBuild(FOnTranscodeJobBuilt::CreateStatic(&UE::TmvMediaEditor::TranscodeTask::AddMakeOrUpdateMediaSourceTask)) .Build(OutMessageContext)
```

<a id="sym-472286"></a>

## UE::TmvMediaEditor::Transcode::ShowBuildErrorNotification

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 33 · function

```
void UE::TmvMediaEditor::Transcode::ShowBuildErrorNotification(const FText & InErrorText)
```

AST · строки 33–44

```
35 Объявляет — FNotificationInfo Info(InErrorText);
36 Записывает в Info.bFireAndForget значение true
37 Записывает в Info.FadeOutDuration значение 0.5f
39 Записывает в Info.ExpireDuration значение 5.0f
40 Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info))
42   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-472287"></a>

## STmvMediaTranscoderJobControls::~STmvMediaTranscoderJobControls

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 47 · function

```
STmvMediaTranscoderJobControls::~STmvMediaTranscoderJobControls()
```

AST · строки 47–53

```
49 Если (ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get())
51   Вызывает Runner->GetOnJobFinished().RemoveAll(this)
```

<a id="sym-472288"></a>

## STmvMediaTranscoderJobControls::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 56 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STmvMediaTranscoderJobControls::Construct(const FArguments & InArgs,const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle)
```

AST · строки 56–91

```
58 Записывает в ListHandle значение InListHandle
60 Если (ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get())
62   Вызывает Runner->GetOnJobFinished().AddSP(this, &STmvMediaTranscoderJobControls::OnRunnerJobFinished)
65 Операция — ChildSlot [ // Add process images button. SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .IsEnabled(this, &STmvMediaTranscoderJobControls::CanStartJobs) .OnClicked(this, &STmvMediaTranscoderJobControls::OnStartJobs) .ForegroundColor(FSlateColor::UseStyle()) .Text(LOCTEXT("StartJobButtonLabel", "Start Selected Job(s)")) .ToolTipText(this, &STmvMediaTranscoderJobControls::GetStartJobsToolTip) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &STmvMediaTranscoderJobControls::CanCancelJobs) .OnClicked(this, &STmvMediaTranscoderJobControls::OnCancelJobs) .Text(LOCTEXT("CancelJobButtonLabel", "Cancel")) .ToolTipText(LOCTEXT("CancelJobButtonToolTip", "Cancel all transcoding jobs.")) ] ]
```

<a id="sym-472289"></a>

## STmvMediaTranscoderJobControls::IsProcessing

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 94 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool STmvMediaTranscoderJobControls::IsProcessing() const
```

AST · строки 94–110

```
96 Объявляет — const ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
97 Если (!Runner)
99   Возвращает false
102 Перебор — for (const FGuid& JobId : SubmittedJobIds)
104   Если (Runner->IsJobActiveOrPending(JobId))
106     Возвращает true
109 Возвращает false
```

<a id="sym-472290"></a>

## STmvMediaTranscoderJobControls::IsJobProcessingOrPending

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 112 · function

```
bool STmvMediaTranscoderJobControls::IsJobProcessingOrPending(const FGuid & InJobId) const
```

AST · строки 112–120

```
114 Если (!SubmittedJobIds.Contains(InJobId))
116   Возвращает false
118 Объявляет — const ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
119 Возвращает Runner && Runner->IsJobActiveOrPending(InJobId)
```

<a id="sym-472291"></a>

## STmvMediaTranscoderJobControls::GetStartJobsToolTip

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 122 · function

```
FText STmvMediaTranscoderJobControls::GetStartJobsToolTip() const
```

AST · строки 122–185

```
124 Если (CanStartJobs())
126   Возвращает LOCTEXT("StartJobButtonToolTip", "Start transcoding selected jobs.")
130 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
131 Если (!List)
133   Возвращает LOCTEXT("StartJobButtonToolTip_InvalidListHandle", "Error: Invalid List Handle.")
136 Объявляет — FTextBuilder Reasons;
137 Вызывает Reasons.Indent()
139 Объявляет — const TArray<int32> CurrentSelection = ListHandle->GetCurrentSelection();
142 Перебор — for (const int32 SelectedItem : CurrentSelection)
144   Если (List->IsValidItemIndex(SelectedItem))
146     Объявляет — const FTmvMediaTranscodeListItem& JobItem = List->GetItem(SelectedItem);
147     Если (!CanStartJobItem(JobItem))
149       Если (IsJobProcessingOrPending(JobItem.Id))
151         Вызывает Reasons.AppendLineFormat(LOCTEXT("JobFailReason_IsProcessing", "-Item \"{0}\": Is already processing or pending."), FText::FromString(JobItem.Name))
153       Иначе
155         Если (!JobItem.Settings.IsInputPathSet())
157           Вызывает Reasons.AppendLineFormat(LOCTEXT("JobFailReason_NoInputPath", "-Item \"{0}\": Input Path Not Set."), FText::FromString(JobItem.Name))
159         Если (!JobItem.Settings.IsOutputPathSet())
161           Вызывает Reasons.AppendLineFormat(LOCTEXT("JobFailReason_NoOutputPath", "-Item \"{0}\": Output Path Not Set."), FText::FromString(JobItem.Name))
163         Если (JobItem.Settings.bMakeOutputAsset && JobItem.Settings.OutputAssetDirectory.Path.IsEmpty())
165           Вызывает Reasons.AppendLineFormat(LOCTEXT("JobFailReason_NoOutputAssetDirectory", "-Item \"{0}\": Output Asset Directory Not Set."), FText::FromString(JobItem.Name))
170       Если (Reasons.GetNumLines() > 20)
172         Вызывает Reasons.AppendLine(LOCTEXT("JobFailReason_Ellipsis", "..."))
173         Выходит из ближайшего цикла или switch — break;
179 Если (CurrentSelection.IsEmpty() || Reasons.GetNumLines() == 0)
181   Вызывает Reasons.AppendLine(LOCTEXT("StartJobButtonToolTip_NoSelectedJobs", "-Job selection is empty."))
184 Возвращает FText::Format(LOCTEXT("StartJobButtonToolTip_JobFailReasons", "Cannot start transcoding selected jobs:\n{0}"), Reasons.ToText())
```

<a id="sym-472292"></a>

## STmvMediaTranscoderJobControls::CanStartJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 187 · function

```
bool STmvMediaTranscoderJobControls::CanStartJobItem(const FTmvMediaTranscodeListItem & InJobItem) const
```

AST · строки 187–191

```
189 Возвращает UTmvMediaTranscodeList::ValidateJobItem(InJobItem) && !IsJobProcessingOrPending(InJobItem.Id)
```

<a id="sym-472293"></a>

## STmvMediaTranscoderJobControls::CanStartJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 193 · function

```
bool STmvMediaTranscoderJobControls::CanStartJobs() const
```

AST · строки 193–218

```
195 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
196 Если (!List)
198   Возвращает false
201 Объявляет — bool bHasStartableJobs = false;
204 Перебор — for (const int32 SelectedItem : ListHandle->GetCurrentSelection())
206   Если (List->IsValidItemIndex(SelectedItem))
208     Если (!CanStartJobItem(List->GetItem(SelectedItem)))
210       Возвращает false
213     Записывает в bHasStartableJobs значение true
217 Возвращает bHasStartableJobs
```

<a id="sym-472294"></a>

## STmvMediaTranscoderJobControls::OnStartJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 220 · function

```
FReply STmvMediaTranscoderJobControls::OnStartJobs()
```

AST · строки 220–273

```
222 Объявляет — ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
223 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
224 Если (!Runner || !List)
226   Возвращает FReply::Handled()
231 Объявляет — FTmvMediaTranscodeJobRunOptions Options;
232 Записывает в Options.OnPreStart значение FOnTranscodeJobStarting::CreateLambda([](UTmvMediaTranscodeJob* InJob) { if (InJob) { InJob->SetNotificationHandler(MakeShared<FTmvMediaTranscodeNotificationSafe>()); } })
240 Объявляет — const TArray<int32> SelectedItems = ListHandle->GetCurrentSelection();
241 Перебор — for (int32 SelectedItem : SelectedItems)
243   Если (!List->IsValidItemIndex(SelectedItem))
245     Переходит к следующей итерации — continue;
248   Объявляет — const FTmvMediaTranscodeListItem& JobItem = List->GetItem(SelectedItem);
249   Если (!CanStartJobItem(JobItem))
251     Переходит к следующей итерации — continue;
254   Объявляет — FTmvMediaMessageContext BuildErrors;
255   Объявляет — UTmvMediaTranscodeJob* NewJob = UE::TmvMediaEditor::Transcode::MakeJob(&JobItem, &BuildErrors);
258   Если (!BuildErrors.Messages.IsEmpty())
260     Вызывает UE::TmvMediaEditor::Transcode::ShowBuildErrorNotification(BuildErrors.ToText())
263   Если (!NewJob)
265     Переходит к следующей итерации — continue;
268   Вызывает SubmittedJobIds.Add(NewJob->GetId())
269   Вызывает Runner->EnqueueJob(NewJob, Options)
272 Возвращает FReply::Handled()
```

<a id="sym-472295"></a>

## STmvMediaTranscoderJobControls::OnStartJobs::__anon4d9997c70102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 233 · function

```
STmvMediaTranscoderJobControls::OnStartJobs::__anon4d9997c70102(UTmvMediaTranscodeJob* InJob)
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — []
234 Если (InJob)
236   Вызывает InJob->SetNotificationHandler(MakeShared<FTmvMediaTranscodeNotificationSafe>())
```

<a id="sym-472296"></a>

## STmvMediaTranscoderJobControls::CanCancelJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 275 · function

```
bool STmvMediaTranscoderJobControls::CanCancelJobs() const
```

Возвращает результат IsProcessing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает IsProcessing()
```

<a id="sym-472297"></a>

## STmvMediaTranscoderJobControls::OnCancelJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 280 · function

```
FReply STmvMediaTranscoderJobControls::OnCancelJobs()
```

AST · строки 280–313

```
282 Объявляет — ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
283 Если (!Runner)
285   Возвращает FReply::Handled()
289 Объявляет — const TArray<FGuid> ToCancel = SubmittedJobIds.Array();
293 Объявляет — const ITmvMediaTranscodeJobManager* Manager = ITmvMediaTranscodeJobManager::Get();
294 Объявляет — FGuid ActiveId;
295 Перебор — for (const FGuid& JobId : ToCancel)
297   Объявляет — const UTmvMediaTranscodeJob* Job = Manager ? Manager->GetTranscodeJob(JobId) : nullptr;
298   Если (Job && Job->IsRunning())
300     Записывает в ActiveId значение JobId
302   Иначе
304     Вызывает Runner->CancelJob(JobId)
307 Если (ActiveId.IsValid())
309   Вызывает Runner->CancelJob(ActiveId)
312 Возвращает FReply::Handled()
```

<a id="sym-472298"></a>

## STmvMediaTranscoderJobControls::OnRunnerJobFinished

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.cpp, строка 315 · function

```
void STmvMediaTranscoderJobControls::OnRunnerJobFinished(UTmvMediaTranscodeJob * InJob)
```

AST · строки 315–321

```
317 Если (InJob)
319   Вызывает SubmittedJobIds.Remove(InJob->GetId())
```

<a id="sym-472299"></a>

## STmvMediaTranscoderJobControls::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 20 · function

```
STmvMediaTranscoderJobControls::SLATE_BEGIN_ARGS(STmvMediaTranscoderJobControls)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-472300"></a>

## STmvMediaTranscoderJobControls::~STmvMediaTranscoderJobControls

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 23 · prototype

```
SLATE_END_ARGS () STmvMediaTranscoderJobControls::~STmvMediaTranscoderJobControls()
```

Реализация для этой записи пока не установлена.

<a id="sym-472301"></a>

## STmvMediaTranscoderJobControls::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 25 · prototype

```
void STmvMediaTranscoderJobControls::Construct(const FArguments & InArgs,const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-472302"></a>

## STmvMediaTranscoderJobControls::IsProcessing

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 28 · prototype

```
bool STmvMediaTranscoderJobControls::IsProcessing() const
```

Комментарий исходника

```
Returns true if at least one job submitted by this widget is still active or pending.
```

<a id="sym-472303"></a>

## STmvMediaTranscoderJobControls::IsJobProcessingOrPending

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 32 · prototype

```
bool STmvMediaTranscoderJobControls::IsJobProcessingOrPending(const FGuid & InJobId) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472290)

Комментарий исходника

```
Returns true if the given job is one we submitted and the runner still has it active or pending.
```

<a id="sym-472304"></a>

## STmvMediaTranscoderJobControls::GetStartJobsToolTip

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 35 · prototype

```
FText STmvMediaTranscoderJobControls::GetStartJobsToolTip() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472291)

Комментарий исходника

```
Returns the Start Jobs button tool tip.
```

<a id="sym-472305"></a>

## STmvMediaTranscoderJobControls::CanStartJobItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 38 · prototype

```
bool STmvMediaTranscoderJobControls::CanStartJobItem(const FTmvMediaTranscodeListItem & InJobItem) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472292)

Комментарий исходника

```
Returns true if the given job item can be started.
```

<a id="sym-472306"></a>

## STmvMediaTranscoderJobControls::CanStartJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 41 · prototype

```
bool STmvMediaTranscoderJobControls::CanStartJobs() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472293)

Комментарий исходника

```
Returns true if the currently selected set of jobs can be started.
```

<a id="sym-472307"></a>

## STmvMediaTranscoderJobControls::OnStartJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 44 · prototype

```
FReply STmvMediaTranscoderJobControls::OnStartJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472294)

Комментарий исходника

```
Called when we click on the start jobs button.
```

<a id="sym-472308"></a>

## STmvMediaTranscoderJobControls::CanCancelJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 47 · prototype

```
bool STmvMediaTranscoderJobControls::CanCancelJobs() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472296)

Комментарий исходника

```
Returns true if the current set of running or pending jobs can be cancelled.
```

<a id="sym-472309"></a>

## STmvMediaTranscoderJobControls::OnCancelJobs

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 50 · prototype

```
FReply STmvMediaTranscoderJobControls::OnCancelJobs()
```

[Разбор связанной реализации](symbols-0473.md#sym-472297)

Комментарий исходника

```
Called when we click on the cancel button.
```

<a id="sym-472310"></a>

## STmvMediaTranscoderJobControls::OnRunnerJobFinished

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobControls.h, строка 52 · prototype

```
void STmvMediaTranscoderJobControls::OnRunnerJobFinished(UTmvMediaTranscodeJob * InJob)
```

[Разбор связанной реализации](symbols-0473.md#sym-472298)

<a id="sym-472311"></a>

## UE::TmvMediaEditor::TranscoderJobDetails::GatherStructOnScopes

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 36 · function

```
TArray<TSharedPtr<FStructOnScope>> UE::TmvMediaEditor::TranscoderJobDetails::GatherStructOnScopes(const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle,const TConstArrayView<int32> InSelectedItemIndices,TFunctionRef<TSharedPtr<FStructOnScope> (FTmvMediaTranscodeListItem *)> InMakeStructOnScopeForItemFunc)
```

AST · строки 36–60

```
41 Объявляет — TArray<TSharedPtr<FStructOnScope>> OutStructOnScopes;
43 Объявляет — UTmvMediaTranscodeList* List = InListHandle ? InListHandle->Get() : nullptr;
44 Если (!List)
46   Возвращает OutStructOnScopes
49 Перебор — for(const int32 JobItemIndex : InSelectedItemIndices)
51   Если (FTmvMediaTranscodeListItem* JobItem = List->GetItemMutable(JobItemIndex))
53     Если (TSharedPtr<FStructOnScope> StructOnScope = InMakeStructOnScopeForItemFunc(JobItem))
55       Вызывает OutStructOnScopes.Add(MoveTemp(StructOnScope))
59 Возвращает OutStructOnScopes
```

<a id="sym-472312"></a>

## STmvMediaTranscoderJobDetails::~STmvMediaTranscoderJobDetails

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 63 · function

```
STmvMediaTranscoderJobDetails::~STmvMediaTranscoderJobDetails()
```

AST · строки 63–74

```
65 Если (ListHandle)
67   Если (UTmvMediaTranscodeList* List = ListHandle->Get())
69     Вызывает List->GetOnItemEvent().RemoveAll(this)
71   Вызывает ListHandle->GetOnTranscodeListChanged().RemoveAll(this)
72   Вызывает ListHandle->GetOnSelectionChanged().RemoveAll(this)
```

<a id="sym-472313"></a>

## STmvMediaTranscoderJobDetails::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 77 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STmvMediaTranscoderJobDetails::Construct(const FArguments & InArgs,const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle)
```

AST · строки 77–157

```
79 Записывает в ListHandle значение InListHandle
80 Вызывает CurrentSelection.Reset()
82 Если (ListHandle)
84   Если (UTmvMediaTranscodeList* List = ListHandle->Get())
86     Вызывает List->GetOnItemEvent().AddSP(this, &STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent)
88   Вызывает ListHandle->GetOnSelectionChanged().AddSP(this, &STmvMediaTranscoderJobDetails::OnJobItemSelectionChanged)
89   Вызывает ListHandle->GetOnTranscodeListChanged().AddSP(this, &STmvMediaTranscoderJobDetails::OnTranscodeListChanged)
93 Объявляет — TSharedPtr<SBox> JobDetailsViewBox;
94 Объявляет — TSharedPtr<SBox> EncoderDetailsViewBox;
96 Вызывает SetupEncoderOptionsSelection()
98 Операция — ChildSlot [ SNew(SVerticalBox) .IsEnabled(this, &STmvMediaTranscoderJobDetails::IsDetailsEnabled) // Add details view. + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(JobDetailsViewBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() [ // Encoder selector SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("TmvMediaEncoderSelectionLabel", "Encoder")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(15.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(EncoderOptionsComboBox, SComboBox<const UScriptStruct*>) .OptionsSource(&EncoderOptionsStructs) .InitiallySelectedItem(GetEncoderOptionsItem()) .OnGenerateWidget(this, &STmvMediaTranscoderJobDetails::MakeEncoderOptionsItemWidget) .OnSelectionChanged(this, &STmvMediaTranscoderJobDetails::OnEncoderOptionsSelectionChanged) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &STmvMediaTranscoderJobDetails::GetEncoderOptionsContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EncoderDetailsViewBox, SBox) ] ]
146 Вызывает RefreshJobSettingsDetailsView()
147 Если (JobDetailsView && JobDetailsViewBox)
149   Вызывает JobDetailsViewBox->SetContent(JobDetailsView->GetWidget().ToSharedRef())
152 Вызывает RefreshEncoderOptionsDetailsView()
153 Если (EncoderDetailsView && EncoderDetailsViewBox)
155   Вызывает EncoderDetailsViewBox->SetContent(EncoderDetailsView->GetWidget().ToSharedRef())
```

<a id="sym-472314"></a>

## STmvMediaTranscoderJobDetails::IsDetailsEnabled

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 160 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool STmvMediaTranscoderJobDetails::IsDetailsEnabled() const
```

AST · строки 160–178

```
163 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
164 Объявляет — const ITmvMediaTranscodeJobManager* TranscodeJobManager = ITmvMediaTranscodeJobManager::Get();
165 Если (List && !CurrentSelection.IsEmpty() && TranscodeJobManager)
167   Перебор — for (const int32 SelectedJobItemIndex : CurrentSelection)
169     Объявляет — const FTmvMediaTranscodeListItem& Item = List->GetItem(SelectedJobItemIndex);
170     Если (TranscodeJobManager->GetTranscodeJob(Item.Id))
173       Возвращает false
177 Возвращает true
```

<a id="sym-472315"></a>

## STmvMediaTranscoderJobDetails::OnJobItemSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 180 · function

```
void STmvMediaTranscoderJobDetails::OnJobItemSelectionChanged(const UTmvMediaTranscodeList * InList,TConstArrayView<int32> InSelectedItems)
```

AST · строки 180–186

```
182 Записывает в CurrentSelection значение InSelectedItems
183 Вызывает RefreshJobSettingsDetailsView()
184 Вызывает RefreshEncoderOptionsDetailsView()
185 Вызывает RefreshEncoderOptionsCombo()
```

<a id="sym-472316"></a>

## STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 188 · function

```
void STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent(const UTmvMediaTranscodeList * InList,const FTmvMediaTranscodeListItemEventArgs & InArgs)
```

AST · строки 188–200

```
190 Если (InArgs.Type == ETmvMediaTranscodeListItemEventType::ItemsModified && bIgnoreModifiedItemEvents)
192   Завершает вызов без значения
197 Вызывает RefreshJobSettingsDetailsView()
198 Вызывает RefreshEncoderOptionsDetailsView()
199 Вызывает RefreshEncoderOptionsCombo()
```

<a id="sym-472317"></a>

## STmvMediaTranscoderJobDetails::OnTranscodeListChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 202 · function

```
void STmvMediaTranscoderJobDetails::OnTranscodeListChanged(UTmvMediaTranscodeList * InPreviousList,UTmvMediaTranscodeList * InNewList)
```

AST · строки 202–216

```
204 Если (InPreviousList)
206   Вызывает InPreviousList->GetOnItemEvent().RemoveAll(this)
208 Если (InNewList)
210   Вызывает InNewList->GetOnItemEvent().AddSP(this, &STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent)
213 Вызывает RefreshJobSettingsDetailsView()
214 Вызывает RefreshEncoderOptionsDetailsView()
215 Вызывает RefreshEncoderOptionsCombo()
```

<a id="sym-472318"></a>

## STmvMediaTranscoderJobDetails::OnFinishedChangingProperties

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 218 · function

```
void STmvMediaTranscoderJobDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InChangedEvent)
```

AST · строки 218–232

```
220 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
221 Если (List && !CurrentSelection.IsEmpty())
223   Объявляет — TGuardValue TickGuard(bIgnoreModifiedItemEvents, true);
224   Объявляет — FTmvMediaTranscodeListItemEventArgs Args;
225   Записывает в Args.Type значение ETmvMediaTranscodeListItemEventType::ItemsModified
226   Записывает в Args.ItemIndices значение CurrentSelection
227   Вызывает List->GetOnItemEvent().Broadcast(List, Args)
231 Вызывает CurrentTransaction.Reset()
```

<a id="sym-472319"></a>

## STmvMediaTranscoderJobDetails::NotifyPreChange

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 234 · function

```
void STmvMediaTranscoderJobDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

AST · строки 234–246

```
236 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
237 Если (List)
240   Если (!CurrentTransaction.IsValid())
242     Записывает в CurrentTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("EditTranscodeJobs", "Edit Transcode Jobs"))
244   Вызывает List->Modify()
```

<a id="sym-472320"></a>

## STmvMediaTranscoderJobDetails::NotifyPostChange

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 248 · function

```
void STmvMediaTranscoderJobDetails::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-472321"></a>

## STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 253 · function

```
void STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView()
```

AST · строки 253–287

```
255 Объявляет — using namespace UE::TmvMediaEditor::TranscoderJobDetails;
256 Объявляет — const TSharedRef<FStructOnScopeStructureDataProvider> StructProvider = MakeShared<FStructOnScopeStructureDataProvider>();
257 Вызывает StructProvider->SetStructData(GatherStructOnScopes(ListHandle, CurrentSelection, [](FTmvMediaTranscodeListItem* InJobItem) { return MakeShared<FStructOnScope>(FTmvMediaTranscodeJobSettings::StaticStruct(), reinterpret_cast<uint8*>(&InJobItem->Settings)); }))
262 Если (!JobDetailsView)
264   Записывает в JobDetailsView значение UE::TmvMediaEditor::Transcode::CreateStructureDetailView(StructProvider, this)
265   Если (JobDetailsView && JobDetailsView->GetDetailsView())
268     Вызывает JobDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(FName(TEXT("FilePath")), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FTmvMediaFilePathCustomization::MakeInstance))
270     Вызывает JobDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(FName(TEXT("DirectoryPath")), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FTmvMediaDirectoryPathCustomization::MakeInstance))
272     Вызывает JobDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(FName(TEXT("TmvMediaTranscodeMuxerSettings")), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FTmvMediaMuxerSettingsCustomization::MakeInstance))
275     Вызывает JobDetailsView->GetDetailsView()->OnFinishedChangingProperties().AddSP(this, &STmvMediaTranscoderJobDetails::OnFinishedChangingProperties)
278   Если (!JobDetailsView)
280     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to create job options detail view.")
283 Иначе
285   Вызывает JobDetailsView->SetStructureProvider(StructProvider)
```

<a id="sym-472322"></a>

## STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView::__anon901187990102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 258 · function

```
STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView::__anon901187990102(FTmvMediaTranscodeListItem* InJobItem)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — []
259 Возвращает MakeShared<FStructOnScope>(FTmvMediaTranscodeJobSettings::StaticStruct(), reinterpret_cast<uint8*>(&InJobItem->Settings))
```

<a id="sym-472323"></a>

## STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 289 · function

```
void STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView()
```

AST · строки 289–326

```
291 Объявляет — using namespace UE::TmvMediaEditor::TranscoderJobDetails;
292 Объявляет — const TSharedRef<FStructOnScopeStructureDataProvider> StructProvider = MakeShared<FStructOnScopeStructureDataProvider>();
293 Вызывает StructProvider->SetStructData(GatherStructOnScopes(ListHandle, CurrentSelection, [](FTmvMediaTranscodeListItem* InJobItem) { return (InJobItem && InJobItem->EncoderOptions.IsValid()) ? MakeShared<FStructOnScope>(InJobItem->EncoderOptions.GetScriptStruct(), InJobItem->EncoderOptions.GetMutableMemory()) : TSharedPtr<FStructOnScope>(); }))
299 Если (!EncoderDetailsView)
301   Записывает в EncoderDetailsView значение UE::TmvMediaEditor::Transcode::CreateStructureDetailView(StructProvider, this)
302   Если (EncoderDetailsView && EncoderDetailsView->GetDetailsView())
307     Объявляет — const TSharedRef<FTmvMediaEncoderOptionsEnumIdentifier> Identifier = MakeShared<FTmvMediaEncoderOptionsEnumIdentifier>();
308     Вызывает EncoderDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout( TEXT("ETextureColorSpace"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTmvMediaEncoderOptionsEnumCustomization::MakeInstance), Identifier)
312     Вызывает EncoderDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout( TEXT("ETmvMediaEncoderEncoding"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTmvMediaEncoderOptionsEnumCustomization::MakeInstance), Identifier)
317   Иначе
319     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to create encoder options detail view.")
322 Иначе
324   Вызывает EncoderDetailsView->SetStructureProvider(StructProvider)
```

<a id="sym-472324"></a>

## STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView::__anon901187990202

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 294 · function

```
STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView::__anon901187990202(FTmvMediaTranscodeListItem* InJobItem)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — []
295 Возвращает (InJobItem && InJobItem->EncoderOptions.IsValid()) ? MakeShared<FStructOnScope>(InJobItem->EncoderOptions.GetScriptStruct(), InJobItem->EncoderOptions.GetMutableMemory()) : TSharedPtr<FStructOnScope>()
```

<a id="sym-472325"></a>

## STmvMediaTranscoderJobDetails::RefreshEncoderOptionsCombo

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 328 · function

```
void STmvMediaTranscoderJobDetails::RefreshEncoderOptionsCombo()
```

AST · строки 328–337

```
330 Если (EncoderOptionsComboBox)
332   Если (const UScriptStruct* SelectedItem = GetEncoderOptionsItem())
334     Вызывает EncoderOptionsComboBox->SetSelectedItem(SelectedItem)
```

<a id="sym-472326"></a>

## STmvMediaTranscoderJobDetails::SetupEncoderOptionsSelection

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 339 · function

```
void STmvMediaTranscoderJobDetails::SetupEncoderOptionsSelection()
```

AST · строки 339–342

```
341 Записывает в EncoderOptionsStructs значение UE::TmvMediaEditor::Transcode::GetAllDerivedStruct(FTmvMediaEncoderOptions::StaticStruct())
```

<a id="sym-472327"></a>

## STmvMediaTranscoderJobDetails::GetEncoderOptionsItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 344 · function

```
const UScriptStruct * STmvMediaTranscoderJobDetails::GetEncoderOptionsItem() const
```

AST · строки 344–370

```
346 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
347 Если (!List)
349   Возвращает nullptr
352 Объявляет — const UScriptStruct* SelectedStruct = nullptr;
354 Перебор — for (int32 SelectedJobIndex : CurrentSelection)
356   Если (FTmvMediaTranscodeListItem* SelectedJobItem = List->GetItemMutable(SelectedJobIndex))
358     Если (!SelectedStruct)
360       Записывает в SelectedStruct значение SelectedJobItem->EncoderOptions.GetScriptStruct()
362     Иначе
362       Если (SelectedStruct != SelectedJobItem->EncoderOptions.GetScriptStruct())
364         Возвращает nullptr
369 Возвращает SelectedStruct
```

<a id="sym-472328"></a>

## STmvMediaTranscoderJobDetails::GetEncoderOptionsContent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 372 · function

```
FText STmvMediaTranscoderJobDetails::GetEncoderOptionsContent() const
```

AST · строки 372–376

```
374 Объявляет — const UScriptStruct* SelectedItem = GetEncoderOptionsItem();
375 Возвращает SelectedItem ? SelectedItem->GetDisplayNameText() : NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
```

<a id="sym-472329"></a>

## STmvMediaTranscoderJobDetails::MakeEncoderOptionsItemWidget

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 378 · function

```
TSharedRef<SWidget> STmvMediaTranscoderJobDetails::MakeEncoderOptionsItemWidget(const UScriptStruct * InItem)
```

AST · строки 378–383

```
380 Возвращает SNew(STextBlock) .Text(InItem ? InItem->GetDisplayNameText() : FText::GetEmpty()) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-472330"></a>

## STmvMediaTranscoderJobDetails::OnEncoderOptionsSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.cpp, строка 385 · function

```
void STmvMediaTranscoderJobDetails::OnEncoderOptionsSelectionChanged(const UScriptStruct * InNewSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 385–432

```
388 Если (!InNewSelection || GIsTransacting)
390   Завершает вызов без значения
393 Объявляет — UTmvMediaTranscodeList* List = ListHandle ? ListHandle->Get() : nullptr;
394 Если (!List)
396   Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Invalid Transcode Job List.")
397   Завершает вызов без значения
400 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEncoderOptions", "Set Encoder Options"));
401 Вызывает List->Modify()
403 Объявляет — int32 NumModifiedJobs = 0;
405 Перебор — for (int32 SelectedJobIndex : CurrentSelection)
407   Объявляет — FTmvMediaTranscodeListItem* SelectedJobItem = List->GetItemMutable(SelectedJobIndex);
408   Если (!SelectedJobItem)
410     Переходит к следующей итерации — continue;
413   Если (SelectedJobItem->EncoderOptions.GetScriptStruct() != InNewSelection)
415     Если (EncoderDetailsView && NumModifiedJobs == 0)
417       Вызывает EncoderDetailsView->SetStructureProvider(MakeShared<FStructOnScopeStructureDataProvider>())
419     Вызывает SelectedJobItem->EncoderOptions.InitializeAsScriptStruct(InNewSelection)
420     Операция — ++NumModifiedJobs
424 Если (NumModifiedJobs)
426   Вызывает RefreshEncoderOptionsDetailsView()
428 Иначе
430   Вызывает Transaction.Cancel()
```

<a id="sym-472331"></a>

## STmvMediaTranscoderJobDetails::SLATE_BEGIN_ARGS

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 21 · function

```
STmvMediaTranscoderJobDetails::SLATE_BEGIN_ARGS(STmvMediaTranscoderJobDetails)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-472332"></a>

## STmvMediaTranscoderJobDetails::~STmvMediaTranscoderJobDetails

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 24 · prototype

```
SLATE_END_ARGS () STmvMediaTranscoderJobDetails::~STmvMediaTranscoderJobDetails()
```

Реализация для этой записи пока не установлена.

<a id="sym-472333"></a>

## STmvMediaTranscoderJobDetails::Construct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 26 · prototype

```
void STmvMediaTranscoderJobDetails::Construct(const FArguments & InArgs,const TSharedPtr<FTmvMediaTranscodeListHandle> & InListHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-472334"></a>

## STmvMediaTranscoderJobDetails::IsDetailsEnabled

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 30 · prototype

```
bool STmvMediaTranscoderJobDetails::IsDetailsEnabled() const
```

Комментарий исходника

```
Returns true if the detail panel should be enabled for editing.
```

<a id="sym-472335"></a>

## STmvMediaTranscoderJobDetails::OnJobItemSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 33 · prototype

```
void STmvMediaTranscoderJobDetails::OnJobItemSelectionChanged(const UTmvMediaTranscodeList * InList,TConstArrayView<int32> InSelectedItems)
```

[Разбор связанной реализации](symbols-0473.md#sym-472315)

Комментарий исходника

```
Handles transcode list selection changed to update the details view.
```

<a id="sym-472336"></a>

## STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 36 · prototype

```
void STmvMediaTranscoderJobDetails::OnTranscodeListItemEvent(const UTmvMediaTranscodeList * InList,const FTmvMediaTranscodeListItemEventArgs & InArgs)
```

[Разбор связанной реализации](symbols-0473.md#sym-472316)

Комментарий исходника

```
Handles transcode list event (add, remove, modified, etc) to update the details view.
```

<a id="sym-472337"></a>

## STmvMediaTranscoderJobDetails::OnTranscodeListChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 39 · prototype

```
void STmvMediaTranscoderJobDetails::OnTranscodeListChanged(UTmvMediaTranscodeList * InPreviousList,UTmvMediaTranscodeList * InNewList)
```

[Разбор связанной реализации](symbols-0473.md#sym-472317)

Комментарий исходника

```
Handles transcode list changed (i.e. a new list is loaded) to update the details view.
```

<a id="sym-472338"></a>

## STmvMediaTranscoderJobDetails::OnFinishedChangingProperties

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 42 · prototype

```
void STmvMediaTranscoderJobDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InChangedEvent)
```

[Разбор связанной реализации](symbols-0473.md#sym-472318)

Комментарий исходника

```
Details View event handling. Propagates the detail view event.
```

<a id="sym-472339"></a>

## STmvMediaTranscoderJobDetails::NotifyPreChange

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 45 · prototype

```
void STmvMediaTranscoderJobDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0473.md#sym-472319)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-472340"></a>

## STmvMediaTranscoderJobDetails::NotifyPostChange

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 46 · prototype

```
void STmvMediaTranscoderJobDetails::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0473.md#sym-472320)

<a id="sym-472341"></a>

## STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 50 · prototype

```
void STmvMediaTranscoderJobDetails::RefreshJobSettingsDetailsView()
```

[Разбор связанной реализации](symbols-0473.md#sym-472321)

Комментарий исходника

```
Refresh (create or update) the Job Setting Details View.
```

<a id="sym-472342"></a>

## STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 53 · prototype

```
void STmvMediaTranscoderJobDetails::RefreshEncoderOptionsDetailsView()
```

[Разбор связанной реализации](symbols-0473.md#sym-472323)

Комментарий исходника

```
Refresh (create or update) the Encoder Options Details View.
```

<a id="sym-472343"></a>

## STmvMediaTranscoderJobDetails::RefreshEncoderOptionsCombo

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 56 · prototype

```
void STmvMediaTranscoderJobDetails::RefreshEncoderOptionsCombo()
```

[Разбор связанной реализации](symbols-0473.md#sym-472325)

Комментарий исходника

```
Encoder Options Combo Box - Make sure the encoder option combo box is reflecting the current job item.
```

<a id="sym-472344"></a>

## STmvMediaTranscoderJobDetails::SetupEncoderOptionsSelection

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 59 · prototype

```
void STmvMediaTranscoderJobDetails::SetupEncoderOptionsSelection()
```

[Разбор связанной реализации](symbols-0473.md#sym-472326)

Комментарий исходника

```
Encoder Options Combo Box - Populate Encoder Options Structs list for Combo Box.
```

<a id="sym-472345"></a>

## STmvMediaTranscoderJobDetails::GetEncoderOptionsItem

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 65 · prototype

```
const UScriptStruct * STmvMediaTranscoderJobDetails::GetEncoderOptionsItem() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472327)

Комментарий исходника

```
Encoder Options Combo Box - Returns the selected "item" from the backing list.
@return the currently selected struct or null if multiple different values.
```

<a id="sym-472346"></a>

## STmvMediaTranscoderJobDetails::GetEncoderOptionsContent

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 68 · prototype

```
FText STmvMediaTranscoderJobDetails::GetEncoderOptionsContent() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472328)

Комментарий исходника

```
Encoder Options Combo Box - Returns the text to display in the combo box content.
```

<a id="sym-472347"></a>

## STmvMediaTranscoderJobDetails::MakeEncoderOptionsItemWidget

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 71 · prototype

```
TSharedRef<SWidget> STmvMediaTranscoderJobDetails::MakeEncoderOptionsItemWidget(const UScriptStruct * InItem)
```

[Разбор связанной реализации](symbols-0473.md#sym-472329)

Комментарий исходника

```
Encoder Options Combo Box - Returns the widget (a text box) for the given item.
```

<a id="sym-472348"></a>

## STmvMediaTranscoderJobDetails::OnEncoderOptionsSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/STmvMediaTranscoderJobDetails.h, строка 74 · prototype

```
void STmvMediaTranscoderJobDetails::OnEncoderOptionsSelectionChanged(const UScriptStruct * InNewSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0473.md#sym-472330)

Комментарий исходника

```
Encoder Options Combo Box - Handles updating the job item and details view when selection change.
```

<a id="sym-472349"></a>

## UE::TmvMediaEditor::Transcode::GetAllDerivedStruct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaEditorTranscodeUtils.cpp, строка 12 · function

```
TArray<const UScriptStruct * > UE::TmvMediaEditor::Transcode::GetAllDerivedStruct(const UScriptStruct * InBaseStruct)
```

AST · строки 12–31

```
14 Объявляет — TArray<const UScriptStruct*> OutStructs;
16 Если (InBaseStruct == nullptr)
18   Возвращает OutStructs
21 Вызывает OutStructs.Reserve(2)
23 Перебор — for (const UScriptStruct* CurrentStruct : TObjectRange<UScriptStruct>())
25   Если (CurrentStruct != InBaseStruct && CurrentStruct->IsChildOf(InBaseStruct))
27     Вызывает OutStructs.Add(CurrentStruct)
30 Возвращает OutStructs
```

<a id="sym-472350"></a>

## UE::TmvMediaEditor::Transcode::CreateStructureDetailView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaEditorTranscodeUtils.cpp, строка 33 · function

```
TSharedPtr<IStructureDetailsView> UE::TmvMediaEditor::Transcode::CreateStructureDetailView(const TSharedPtr<IStructureDataProvider> & InStructProvider,FNotifyHook * InNotifyHook)
```

AST · строки 33–50

```
35 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
36 Записывает в StructureViewArgs.bShowObjects значение true
37 Записывает в StructureViewArgs.bShowAssets значение true
38 Записывает в StructureViewArgs.bShowClasses значение true
39 Записывает в StructureViewArgs.bShowInterfaces значение true
41 Объявляет — FDetailsViewArgs ViewArgs;
42 Записывает в ViewArgs.bAllowSearch значение false
43 Записывает в ViewArgs.bHideSelectionTip значение false
44 Записывает в ViewArgs.bShowObjectLabel значение false
45 Записывает в ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
46 Записывает в ViewArgs.NotifyHook значение InNotifyHook
48 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
49 Возвращает PropertyEditor.CreateStructureProviderDetailView(ViewArgs, StructureViewArgs, InStructProvider)
```

<a id="sym-472351"></a>

## UE::TmvMediaEditor::Transcode::GetAllDerivedStruct

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaEditorTranscodeUtils.h, строка 16 · prototype

```
TArray<const UScriptStruct * > UE::TmvMediaEditor::Transcode::GetAllDerivedStruct(const UScriptStruct * InBaseStruct)
```

[Разбор связанной реализации](symbols-0473.md#sym-472349)

Комментарий исходника

```
Enumerate all the derived struct.
```

<a id="sym-472352"></a>

## UE::TmvMediaEditor::Transcode::CreateStructureDetailView

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaEditorTranscodeUtils.h, строка 19 · prototype

```
TSharedPtr<IStructureDetailsView> UE::TmvMediaEditor::Transcode::CreateStructureDetailView(const TSharedPtr<IStructureDataProvider> & InStructProvider,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-0473.md#sym-472350)

Комментарий исходника

```
Helper function to create a struct detail view for transcode job details panel.
```

<a id="sym-472353"></a>

## FTmvMediaTranscodeListCommands::FTmvMediaTranscodeListCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListCommands.cpp, строка 9 · function

```
FTmvMediaTranscodeListCommands::FTmvMediaTranscodeListCommands()
```

AST · строки 9–16

```
10 Инициализирует — : TCommands<FTmvMediaTranscodeListCommands>(TEXT("TmvMediaTranscodeList") , LOCTEXT("TmvMediaTranscodeListCommands", "Tmv Media Transcode List") , NAME_None , FAppStyle::GetAppStyleSetName())
14 Пустое тело функции.
```

<a id="sym-472354"></a>

## FTmvMediaTranscodeListCommands::RegisterCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListCommands.cpp, строка 18 · function

```
void FTmvMediaTranscodeListCommands::RegisterCommands()
```

AST · строки 18–61

```
20 Вызывает UI_COMMAND(CreateNewJobList , "New" , "Create a new job list" , EUserInterfaceActionType::Button , FInputChord())
26 Вызывает UI_COMMAND(OpenJobList , "Open..." , "Open Job list from file" , EUserInterfaceActionType::Button , FInputChord())
32 Вызывает UI_COMMAND(LoadJobList , "Reload" , "Load Job list from current file" , EUserInterfaceActionType::Button , FInputChord())
38 Вызывает UI_COMMAND(SaveJobList , "Save" , "Save Job list to file" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::S))
44 Вызывает UI_COMMAND(SaveJobListAs , "Save As..." , "Save Job List to a new file" , EUserInterfaceActionType::Button , FInputChord())
50 Вызывает UI_COMMAND(ImportJobItem , "Import Item..." , "Load the selected item from file" , EUserInterfaceActionType::Button , FInputChord())
56 Вызывает UI_COMMAND(ExportJobItem , "Export Item..." , "Save the selected item to file" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-472355"></a>

## FTmvMediaTranscodeListCommands::FTmvMediaTranscodeListCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListCommands.h, строка 13 · prototype

```
FTmvMediaTranscodeListCommands::FTmvMediaTranscodeListCommands()
```

[Разбор связанной реализации](symbols-0473.md#sym-472353)

<a id="sym-472356"></a>

## FTmvMediaTranscodeListCommands::RegisterCommands

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListCommands.h, строка 16 · prototype

```
void FTmvMediaTranscodeListCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0473.md#sym-472354)

Комментарий исходника

```
Initialize commands
```

<a id="sym-472357"></a>

## FTmvMediaTranscodeListHandle::SetTranscodeList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.cpp, строка 5 · function

```
void FTmvMediaTranscodeListHandle::SetTranscodeList(UTmvMediaTranscodeList * InTranscodeList)
```

AST · строки 5–10

```
7 Объявляет — UTmvMediaTranscodeList* PreviousList = TranscodeListWeak.Get();
8 Записывает в TranscodeListWeak значение InTranscodeList
9 Вызывает OnListChanged.Broadcast(PreviousList, InTranscodeList)
```

<a id="sym-472358"></a>

## FTmvMediaTranscodeListHandle::IsValid

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 20 · function

```
bool FTmvMediaTranscodeListHandle::IsValid() const
```

Возвращает результат TranscodeListWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TranscodeListWeak.IsValid()
```

<a id="sym-472359"></a>

## FTmvMediaTranscodeListHandle::Get

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 26 · function

```
UTmvMediaTranscodeList * FTmvMediaTranscodeListHandle::Get() const
```

Возвращает результат TranscodeListWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TranscodeListWeak.Get()
```

<a id="sym-472360"></a>

## FTmvMediaTranscodeListHandle::Pin

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 32 · function

```
TStrongObjectPtr<UTmvMediaTranscodeList> FTmvMediaTranscodeListHandle::Pin() const
```

Возвращает результат TranscodeListWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TranscodeListWeak.Pin()
```

<a id="sym-472361"></a>

## FTmvMediaTranscodeListHandle::SetTranscodeList

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 38 · prototype

```
void FTmvMediaTranscodeListHandle::SetTranscodeList(UTmvMediaTranscodeList * InTranscodeList)
```

[Разбор связанной реализации](symbols-0473.md#sym-472357)

Комментарий исходника

```
Assigned a new transcode list object to this handle. This will broadcast OnListChanged event for widgets to update.
```

<a id="sym-472362"></a>

## FTmvMediaTranscodeListHandle::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 41 · prototype

```
FTmvMediaTranscodeListHandle::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnListChanged,UTmvMediaTranscodeList *,UTmvMediaTranscodeList *)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListChanged,UTmvMediaTranscodeList *,UTmvMediaTranscodeList *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-472363"></a>

## FTmvMediaTranscodeListHandle::GetOnTranscodeListChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 42 · function

```
FOnListChanged & FTmvMediaTranscodeListHandle::GetOnTranscodeListChanged()
```

Границы Ctags · строки 42–45

```
44 Возвращает OnListChanged
```

<a id="sym-472364"></a>

## FTmvMediaTranscodeListHandle::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 48 · prototype

```
FTmvMediaTranscodeListHandle::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChanged,const UTmvMediaTranscodeList *,TConstArrayView<int32>)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,const UTmvMediaTranscodeList *,TConstArrayView<int32>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-472365"></a>

## FTmvMediaTranscodeListHandle::GetOnSelectionChanged

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 49 · function

```
FOnSelectionChanged & FTmvMediaTranscodeListHandle::GetOnSelectionChanged()
```

Границы Ctags · строки 49–52

```
51 Возвращает OnSelectionChanged
```

<a id="sym-472366"></a>

## FTmvMediaTranscodeListHandle::DECLARE_DELEGATE_RetVal

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 55 · prototype

```
FTmvMediaTranscodeListHandle::DECLARE_DELEGATE_RetVal(TArray<int32>,FOnGetCurrentSelection)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<int32>,FOnGetCurrentSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-472367"></a>

## FTmvMediaTranscodeListHandle::GetCurrentSelection

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 59 · function

```
TArray<int32> FTmvMediaTranscodeListHandle::GetCurrentSelection() const
```

AST · строки 59–62

```
61 Возвращает OnGetCurrentSelectionDelegate.IsBound() ? OnGetCurrentSelectionDelegate.Execute() : TArray<int32>()
```

<a id="sym-472368"></a>

## FTmvMediaTranscodeListHandle::DECLARE_DELEGATE_RetVal

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 65 · prototype

```
FTmvMediaTranscodeListHandle::DECLARE_DELEGATE_RetVal(int32,FOnGetNumSelected)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnGetNumSelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-472369"></a>

## FTmvMediaTranscodeListHandle::GetNumSelected

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeListHandle.h, строка 69 · function

```
int32 FTmvMediaTranscodeListHandle::GetNumSelected() const
```

AST · строки 69–72

```
71 Возвращает OnGetNumSelectedDelegate.IsBound() ? OnGetNumSelectedDelegate.Execute() : 0
```

<a id="sym-472370"></a>

## FTmvMediaTranscodeNotification::FTmvMediaTranscodeNotification

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 19 · function

```
FTmvMediaTranscodeNotification::FTmvMediaTranscodeNotification()
```

AST · строки 19–25

```
21 Объявляет — FNotificationInfo Info(FText::GetEmpty());
22 Записывает в Info.bFireAndForget значение false
24 Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-472371"></a>

## FTmvMediaTranscodeNotification::~FTmvMediaTranscodeNotification

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 27 · function

```
FTmvMediaTranscodeNotification::~FTmvMediaTranscodeNotification()
```

AST · строки 27–34

```
30 Если (FSlateApplication::IsInitialized())
32   Вызывает CloseImpl(/*bInSuccess*/ false)
```

<a id="sym-472372"></a>

## FTmvMediaTranscodeNotification::SetText

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 37 · function

```
void FTmvMediaTranscodeNotification::SetText(const FText & InText)
```

AST · строки 37–43

```
39 Если (NotificationItem)
41   Вызывает NotificationItem->SetText(InText)
```

<a id="sym-472373"></a>

## FTmvMediaTranscodeNotification::Close

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 45 · function

```
void FTmvMediaTranscodeNotification::Close(bool bInSuccess)
```

Передаёт управление CloseImpl с аргументами bInSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CloseImpl(bInSuccess)
```

<a id="sym-472374"></a>

## FTmvMediaTranscodeNotification::CloseImpl

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 53 · function

```
void FTmvMediaTranscodeNotification::CloseImpl(bool bInSuccess)
```

AST · строки 53–67

```
55 Если (NotificationItem)
57   Вызывает NotificationItem->SetEnabled(false)
58   Вызывает NotificationItem->SetCompletionState(bInSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
59   Если (!bInSuccess)
62     Вызывает NotificationItem->SetExpireDuration(2.5f)
64   Вызывает NotificationItem->ExpireAndFadeout()
65   Вызывает NotificationItem.Reset()
```

<a id="sym-472375"></a>

## FTmvMediaTranscodeNotificationWrapper::FTmvMediaTranscodeNotificationWrapper

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 79 · function

```
FTmvMediaTranscodeNotificationWrapper::FTmvMediaTranscodeNotificationWrapper(const TSharedPtr<ITmvMediaTranscodeNotification> & InInternal)
```

AST · строки 79–81

```
80 Инициализирует — : Internal(InInternal)
81 Пустое тело функции.
```

<a id="sym-472376"></a>

## FTmvMediaTranscodeNotificationWrapper::~FTmvMediaTranscodeNotificationWrapper

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 83 · function

```
FTmvMediaTranscodeNotificationWrapper::~FTmvMediaTranscodeNotificationWrapper()
```

AST · строки 83–93

```
86 Если (!IsInGameThread() && Internal)
88   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [ObjetToRelease = MoveTemp(Internal)] () mutable { ObjetToRelease.Reset(); })
```

<a id="sym-472377"></a>

## FTmvMediaTranscodeNotificationWrapper::~FTmvMediaTranscodeNotificationWrapper::__anon29cff07f0102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 89 · function

```
FTmvMediaTranscodeNotificationWrapper::~FTmvMediaTranscodeNotificationWrapper::__anon29cff07f0102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [ObjetToRelease = MoveTemp(Internal)]
90 Вызывает ObjetToRelease.Reset()
```

<a id="sym-472378"></a>

## FTmvMediaTranscodeNotificationWrapper::SetText

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 96 · function

```
void FTmvMediaTranscodeNotificationWrapper::SetText(const FText & InText)
```

AST · строки 96–108

```
98 Если (Internal)
100   Вызывает ExecuteOnGameThread([InternalWeak = Internal.ToWeakPtr(), InText]() { if (const TSharedPtr<ITmvMediaTranscodeNotification> Internal = InternalWeak.Pin()) { Internal->SetText(InText); } })
```

<a id="sym-472379"></a>

## FTmvMediaTranscodeNotificationWrapper::SetText::__anon29cff07f0202

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 101 · function

```
FTmvMediaTranscodeNotificationWrapper::SetText::__anon29cff07f0202()
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [InternalWeak = Internal.ToWeakPtr(), InText]
102 Если (const TSharedPtr<ITmvMediaTranscodeNotification> Internal = InternalWeak.Pin())
104   Вызывает Internal->SetText(InText)
```

<a id="sym-472380"></a>

## FTmvMediaTranscodeNotificationWrapper::Close

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 110 · function

```
void FTmvMediaTranscodeNotificationWrapper::Close(bool bInSuccess)
```

AST · строки 110–122

```
112 Если (Internal)
114   Вызывает ExecuteOnGameThread([InternalWeak = Internal.ToWeakPtr(), bInSuccess]() { if (const TSharedPtr<ITmvMediaTranscodeNotification> Internal = InternalWeak.Pin()) { Internal->Close(bInSuccess); } })
```

<a id="sym-472381"></a>

## FTmvMediaTranscodeNotificationWrapper::Close::__anon29cff07f0302

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 115 · function

```
FTmvMediaTranscodeNotificationWrapper::Close::__anon29cff07f0302()
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [InternalWeak = Internal.ToWeakPtr(), bInSuccess]
116 Если (const TSharedPtr<ITmvMediaTranscodeNotification> Internal = InternalWeak.Pin())
118   Вызывает Internal->Close(bInSuccess)
```

<a id="sym-472382"></a>

## FTmvMediaTranscodeNotificationWrapper::ExecuteOnGameThread

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 128 · function

```
void FTmvMediaTranscodeNotificationWrapper::ExecuteOnGameThread(CallableType && Callable)
```

AST · строки 128–138

```
130 Если (IsInGameThread())
132   Вызывает Callable()
134 Иначе
136   Вызывает Async(EAsyncExecution::TaskGraphMainThread, Forward<CallableType>(Callable))
```

<a id="sym-472383"></a>

## FTmvMediaTranscodeNotificationSafe::FTmvMediaTranscodeNotificationSafe

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeNotification.h, строка 147 · function

```
FTmvMediaTranscodeNotificationSafe::FTmvMediaTranscodeNotificationSafe()
```

AST · строки 147–149

```
148 Инициализирует — : FTmvMediaTranscodeNotificationWrapper(MakeShared<FTmvMediaTranscodeNotification>())
149 Пустое тело функции.
```

<a id="sym-472384"></a>

## UE::TmvMediaEditor::TranscodeTask::CreateMediaSourceAsset

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 29 · function

```
UMediaSource * UE::TmvMediaEditor::TranscodeTask::CreateMediaSourceAsset(const FString & InFullAssetPath,const FString & InMediaPath,const FString & InFileExtension,UPackage * InPackage)
```

AST · строки 29–80

```
31 Объявляет — FString ResolvedFilePath = InMediaPath;
33 Если (FPaths::DirectoryExists(InMediaPath))
36   Объявляет — TArray<FString> FoundFiles;
38   Вызывает IFileManager::Get().FindFiles(FoundFiles, *InMediaPath, !InFileExtension.IsEmpty() ? *InFileExtension : nullptr)
41   Вызывает FoundFiles.RemoveAll([](const FString& InFileName) { return InFileName.StartsWith(TEXT(".")); })
42   Вызывает FoundFiles.Sort()
44   Если (FoundFiles.IsEmpty())
46     Вызывает UE_LOGF(LogTmvMediaEditor, Warning, "MakeOrUpdateMediaSourceAsset: No output files found in '%ls'; skipping media source creation.", *InMediaPath)
49     Возвращает nullptr
52   Записывает в ResolvedFilePath значение InMediaPath / FoundFiles[0]
56 Если (!FPaths::FileExists(ResolvedFilePath))
58   Вызывает UE_LOGF(LogTmvMediaEditor, Warning, "MakeOrUpdateMediaSourceAsset: '%ls' does not exist; skipping media source creation.", *ResolvedFilePath)
61   Возвращает nullptr
64 Объявляет — UMediaSource* MediaSource = UMediaSource::SpawnMediaSourceForString(ResolvedFilePath, InPackage);
65 Если (!MediaSource)
67   Вызывает UE_LOGF(LogTmvMediaEditor, Warning, "MakeOrUpdateMediaSourceAsset: SpawnMediaSourceForString returned null for '%ls'.", *ResolvedFilePath)
70   Возвращает nullptr
73 Объявляет — const FString AssetName = FPackageName::GetShortName(InFullAssetPath);
74 Вызывает MediaSource->Rename(*AssetName, InPackage)
75 Вызывает MediaSource->SetFlags(RF_Public | RF_Standalone)
76 Вызывает MediaSource->MarkPackageDirty()
77 Вызывает FAssetRegistryModule::AssetCreated(MediaSource)
79 Возвращает MediaSource
```

<a id="sym-472385"></a>

## UE::TmvMediaEditor::TranscodeTask::CreateMediaSourceAsset::__anon143a90350102

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 41 · function

```
UE::TmvMediaEditor::TranscodeTask::CreateMediaSourceAsset::__anon143a90350102(const FString& InFileName)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает InFileName.StartsWith(TEXT("."))
```

<a id="sym-472386"></a>

## UE::TmvMediaEditor::TranscodeTask::SetMediaSourceMediaPath

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 100 · function

```
EPropertyResult UE::TmvMediaEditor::TranscodeTask::SetMediaSourceMediaPath(UMediaSource * InMediaSource,const FString & InPath)
```

AST · строки 100–156

```
103 Объявляет — UFunction* Func = InMediaSource->FindFunction(TEXT("SetSequencePath"));
106 Если (!Func)
108   Записывает в Func значение InMediaSource->FindFunction(TEXT("SetFilePath"))
111 Если (!Func)
113   Возвращает EPropertyResult::Failed
118 Объявляет — TArray<uint8> ParamBuffer;
119 Вызывает ParamBuffer.AddZeroed(Func->ParmsSize)
122 Объявляет — bool bFoundPath = false;
123 Цикл — for (TFieldIterator<FProperty> It(Func); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
125   Вызывает It->InitializeValue_InContainer(ParamBuffer.GetData())
127   Если (!bFoundPath && It->GetFName() == TEXT("Path"))
129     Если (FStrProperty* StrProp = CastField<FStrProperty>(*It))
131       Вызывает StrProp->SetPropertyValue_InContainer(ParamBuffer.GetData(), InPath)
132       Записывает в bFoundPath значение true
137 Если (!bFoundPath)
139   Вызывает UE_LOGF(LogTmvMediaEditor, Warning, "SetMediaSourceSequencePath: \"%ls\" signature has changed; \"Path\" param not found on \"%ls\".", *Func->GetName(), *InMediaSource->GetClass()->GetName())
143 Иначе
145   Вызывает InMediaSource->ProcessEvent(Func, ParamBuffer.GetData())
146   Вызывает InMediaSource->MarkPackageDirty()
150 Цикл — for (TFieldIterator<FProperty> It(Func); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
152   Вызывает It->DestroyValue_InContainer(ParamBuffer.GetData())
155 Возвращает bFoundPath ? EPropertyResult::Done : EPropertyResult::Failed
```

<a id="sym-472387"></a>

## UE::TmvMediaEditor::TranscodeTask::SetMediaSourceFrameRate

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 166 · function

```
EPropertyResult UE::TmvMediaEditor::TranscodeTask::SetMediaSourceFrameRate(UMediaSource * InMediaSource,const FFrameRate & InFrameRate)
```

AST · строки 166–192

```
169 Если (FStructProperty* const FrameRateProperty = FindFProperty<FStructProperty>(InMediaSource->GetClass(), TEXT("FrameRateOverride")))
171   Если (void* PropertyValuePtr = FrameRateProperty->ContainerPtrToValuePtr<FFrameRate>(InMediaSource, 0))
174     Объявляет — FFrameRate PropertyValue;
175     Вызывает FrameRateProperty->CopyCompleteValue(&PropertyValue, PropertyValuePtr)
177     Если (PropertyValue != InFrameRate)
179       Вызывает FrameRateProperty->CopyCompleteValue(PropertyValuePtr, &InFrameRate)
182       Объявляет — FPropertyChangedEvent ChangeEvent(FrameRateProperty);
183       Вызывает InMediaSource->PostEditChangeProperty(ChangeEvent)
185       Вызывает InMediaSource->MarkPackageDirty()
186       Возвращает EPropertyResult::Done
188     Возвращает EPropertyResult::UpToDate
191 Возвращает EPropertyResult::Failed
```

<a id="sym-472388"></a>

## UE::TmvMediaEditor::TranscodeTask::SaveMediaSourceAsset

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 195 · function

```
bool UE::TmvMediaEditor::TranscodeTask::SaveMediaSourceAsset(UPackage * InPackage,UMediaSource * InMediaSource,const FString & InFullAssetPath)
```

AST · строки 195–201

```
197 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InFullAssetPath, FPackageName::GetAssetPackageExtension());
198 Объявляет — FSavePackageArgs SaveArgs;
199 Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
200 Возвращает UPackage::SavePackage(InPackage, InMediaSource, *PackageFilename, SaveArgs)
```

<a id="sym-472389"></a>

## UE::TmvMediaEditor::TranscodeTask::GetValidString

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 203 · function

```
const FString & UE::TmvMediaEditor::TranscodeTask::GetValidString(const FString & InString,const FString & InDefault)
```

Границы Ctags · строки 203–206

```
205 Возвращает InString.IsEmpty() ? InDefault : InString
```

<a id="sym-472390"></a>

## UE::TmvMediaEditor::TranscodeTask::MakeMediaSourceFullAssetName

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 209 · function

```
FString UE::TmvMediaEditor::TranscodeTask::MakeMediaSourceFullAssetName(const UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 209–215

```
212 Объявляет — const FString MediaSourceName = GetValidString(InTranscodeJob->JobName, TEXT("TranscodeOutput"));
213 Объявляет — const FString MediaSourcePath = GetValidString(InTranscodeJob->Settings.OutputAssetDirectory.Path, TEXT("/Game"));
214 Возвращает MediaSourcePath / MediaSourceName
```

<a id="sym-472391"></a>

## UE::TmvMediaEditor::TranscodeTask::MakeOrUpdateMediaSourceAsset

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 220 · function

```
void UE::TmvMediaEditor::TranscodeTask::MakeOrUpdateMediaSourceAsset(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 220–352

```
223 Объявляет — const bool bJobSucceeded = !InTranscodeJob->bIsError && InTranscodeJob->StopReason == ETmvMediaTranscodeJobStopReason::Completed;
225 Если (bJobSucceeded && InTranscodeJob->Settings.bMakeOutputAsset && !InTranscodeJob->Settings.OutputAssetDirectory.Path.IsEmpty())
228   Объявляет — FFrameRate FrameRate = InTranscodeJob->Settings.GetInputFramerate();
231   Если (UTmvMediaFrameProducer* FrameProducer = InTranscodeJob->GetStage<UTmvMediaFrameProducer>())
233     Объявляет — const FTmvMediaFrameProducerTrackInfo VideoTrackInfo = FrameProducer->GetVideoTrackInfo();
234     Записывает в FrameRate значение VideoTrackInfo.FrameRate
238   Объявляет — const FString FullMediaSourcePath = MakeMediaSourceFullAssetName(InTranscodeJob);
239   Объявляет — const FString MediaSourceName = FPackageName::GetShortName(FullMediaSourcePath);
240   Объявляет — const bool bIsContainerOutput = InTranscodeJob->Settings.OutputFormat == ETmvMediaTranscodeOutputFormat::Container;
244   Объявляет — FString FullMediaPath;
245   Если (bIsContainerOutput)
247     Записывает в FullMediaPath значение UTmvMediaTranscodeMuxer::GetContainerOutputFilePath(InTranscodeJob)
249   Иначе
251     Записывает в FullMediaPath значение InTranscodeJob->Settings.GetAbsoluteOutputPath()
254   Объявляет — UPackage* MediaSourcePackage = CreatePackage(*FullMediaSourcePath);
256   Если (!MediaSourcePackage)
258     Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Unable to create media source \"%ls\" ... ", *FullMediaSourcePath)
259     Завершает вызов без значения
263   Вызывает MediaSourcePackage->FullyLoad()
266   Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(FindObject<UObject>(MediaSourcePackage, *MediaSourceName));
269   Объявляет — TArray<UObject*> DiscardedMediaSourcesToConsolidate;
271   Объявляет — bool bNeedSaveMediaSource = false;
274   Если (MediaSource)
276     Объявляет — using namespace UE::TmvMedia::PathUtils;
278     Объявляет — FString ExistingMediaPath = GetMediaSourceMediaFullPath(MediaSource);
281     Если (!FPaths::IsSamePath(ExistingMediaPath, FullMediaPath))
283       Записывает в bNeedSaveMediaSource значение true
286       Объявляет — const EPropertyResult SetPathResult = SetMediaSourceMediaPath(MediaSource, FullMediaPath);
289       Если (SetPathResult == EPropertyResult::Failed || !FPaths::IsSamePath(GetMediaSourceMediaFullPath(MediaSource), FullMediaPath))
294         Вызывает MediaSource->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
295         Вызывает DiscardedMediaSourcesToConsolidate.Add(MediaSource)
296         Записывает в MediaSource значение nullptr
302   Если (!MediaSource)
307     Объявляет — FString FileExtension;
308     Если (bIsContainerOutput)
310       Записывает в FileExtension значение FPaths::GetExtension(FullMediaPath)
312     Иначе
312       Если (const UTmvMediaFrameEncoder* EncoderStage = InTranscodeJob->GetStage<UTmvMediaFrameEncoder>())
314         Если (const FTmvMediaEncoderOptions* EncoderOptions = EncoderStage->GetEncoderOptions())
316           Записывает в FileExtension значение EncoderOptions->GetFileSequenceExtension()
320     Записывает в MediaSource значение CreateMediaSourceAsset(FullMediaSourcePath, FullMediaPath, FileExtension, MediaSourcePackage)
321     Если (!MediaSource)
323       Завершает вызов без значения
325     Записывает в bNeedSaveMediaSource значение true
328     Если (!DiscardedMediaSourcesToConsolidate.IsEmpty())
330       Вызывает UE_LOGF(LogTmvMediaEditor, Log, "Consolidating references to new media source \"%ls\" ... ", *FullMediaSourcePath)
331       Вызывает ObjectTools::ConsolidateObjects(MediaSource, DiscardedMediaSourcesToConsolidate, /*bShowDeleteConfirmation*/ false)
335   Если (MediaSource)
337     Если (SetMediaSourceFrameRate(MediaSource, FrameRate) == EPropertyResult::Done)
339       Записывает в bNeedSaveMediaSource значение true
343     Если (bNeedSaveMediaSource)
345       Если (!SaveMediaSourceAsset(MediaSourcePackage, MediaSource, FullMediaSourcePath))
347         Вызывает UE_LOGF(LogTmvMediaEditor, Error, "Failed to save media source \"%ls\"", *FullMediaSourcePath)
```

<a id="sym-472392"></a>

## UE::TmvMediaEditor::TranscodeTask::AddMakeOrUpdateMediaSourceTask

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.cpp, строка 354 · function

```
void UE::TmvMediaEditor::TranscodeTask::AddMakeOrUpdateMediaSourceTask(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 354–357

```
356 Вызывает InTranscodeJob->GetOnTranscodeJobFinished().AddStatic(&MakeOrUpdateMediaSourceAsset)
```

<a id="sym-472393"></a>

## UE::TmvMediaEditor::TranscodeTask::AddMakeOrUpdateMediaSourceTask

Plugins/Media/TmvMedia/Source/TmvMediaEditor/Private/Widgets/TmvMediaTranscodeTaskMakeMediaSource.h, строка 15 · prototype

```
void UE::TmvMediaEditor::TranscodeTask::AddMakeOrUpdateMediaSourceTask(UTmvMediaTranscodeJob * InTranscodeJob)
```

[Разбор связанной реализации](symbols-0473.md#sym-472392)

Комментарий исходника

```
Adds a task that will create/update a MediaSource asset for the output sequence when the job is finished.
@param InTranscodeJob Transcode job to add the task to.
```

<a id="sym-472394"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::~FTmvMediaMp4Demuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 12 · function

```
UE::TmvMedia::FTmvMediaMp4Demuxer::~FTmvMediaMp4Demuxer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Close()
```

<a id="sym-472395"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::OpenFile

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 17 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::OpenFile(const FString & InFilePath)
```

AST · строки 17–60

```
19 Вызывает Close()
21 Объявляет — TSharedPtr<MP4Utilities::FMP4FileDataReader, ESPMode::ThreadSafe> FileReader = MP4Utilities::FMP4FileDataReader::Create();
22 Если (!FileReader.IsValid())
24   Записывает в LastError значение TEXT("Failed to create MP4 file data reader.")
25   Возвращает ETmvMediaContainerResult::Fail
28 Если (!FileReader->Open(InFilePath))
30   Записывает в LastError значение FString::Printf(TEXT("Failed to open file: %s"), *InFilePath)
31   Возвращает ETmvMediaContainerResult::Fail
34 Записывает в DataReader значение FileReader
37 Объявляет — MP4Utilities::FMP4BoxLocator Locator;
39 Объявляет — const TArray<uint32> ReadBoxes = { MP4Utilities::MakeBoxAtom('f','t','y','p'), MP4Utilities::MakeBoxAtom('m','o','o','v'), MP4Utilities::MakeBoxAtom('m','o','o','f'), MP4Utilities::MakeBoxAtom('s','i','d','x'), };
46 Если (!Locator.LocateAndReadRootBoxes( RootBoxes, DataReader, TArray<uint32>(), // InFirstBoxes (no order constraint) TArray<uint32>(), // InStopAfterBoxes false, // bStopWithMDAT ReadBoxes, // InReadDataOfBoxes MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate()))
55   Записывает в LastError значение FString::Printf(TEXT("Failed to locate root boxes: %s"), *Locator.GetLastError())
56   Возвращает ETmvMediaContainerResult::Fail
59 Возвращает ParseContainer()
```

<a id="sym-472396"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::OpenBuffer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 62 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::OpenBuffer(TConstArrayView<uint8> InData)
```

AST · строки 62–76

```
64 Вызывает Close()
66 Если (!MP4Utilities::FMP4BoxLocator::LocateAndReadRootBoxesFromBuffer(RootBoxes, InData))
68   Записывает в LastError значение TEXT("Failed to parse root boxes from buffer.")
69   Возвращает ETmvMediaContainerResult::Fail
73 Записывает в DataReader значение MP4Utilities::FMP4BufferDataReader::Create(InData)
75 Возвращает ParseContainer()
```

<a id="sym-472397"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ParseContainer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 78 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ParseContainer()
```

AST · строки 78–299

```
81 Объявляет — TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe> MoovBoxData;
82 Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> MoofBoxDatas;
84 Перебор — for (const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& Box : RootBoxes)
86   Если (Box->Type == MP4Utilities::MakeBoxAtom('m','o','o','v'))
88     Записывает в MoovBoxData значение Box
90   Иначе
90     Если (Box->Type == MP4Utilities::MakeBoxAtom('m','o','o','f'))
92       Вызывает MoofBoxDatas.Add(Box)
96 Если (!MoovBoxData.IsValid())
98   Записывает в LastError значение TEXT("No 'moov' box found in container.")
99   Возвращает ETmvMediaContainerResult::Fail
103 Объявляет — MP4Boxes::FMP4BoxTreeParser MoovParser;
104 Если (!MoovParser.ParseBoxTree(MoovBoxData))
106   Записывает в LastError значение TEXT("Failed to parse 'moov' box tree.")
107   Возвращает ETmvMediaContainerResult::Fail
110 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe> MoovTree = MoovParser.GetBoxTree();
111 Если (!MoovTree.IsValid())
113   Записывает в LastError значение TEXT("Empty 'moov' box tree.")
114   Возвращает ETmvMediaContainerResult::Fail
118 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMVHD, ESPMode::ThreadSafe> MvhdBox = MoovTree->FindBoxRecursive<MP4Boxes::FMP4BoxMVHD>(MP4Utilities::MakeBoxAtom('m','v','h','d'));
120 Если (MvhdBox.IsValid())
122   Записывает в MovieDuration значение MvhdBox->GetDuration()
126 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxBase>> AllRootBoxes;
127 Вызывает AllRootBoxes.Add(MoovTree)
128 Перебор — for (const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& MoofData : MoofBoxDatas)
130   Объявляет — MP4Boxes::FMP4BoxTreeParser MoofParser;
131   Если (MoofParser.ParseBoxTree(MoofData))
133     Вызывает AllRootBoxes.Add(MoofParser.GetBoxTree())
138 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMVEX, ESPMode::ThreadSafe> MvexBox = MoovTree->FindBoxRecursive<MP4Boxes::FMP4BoxMVEX>(MP4Utilities::MakeBoxAtom('m','v','e','x'));
142 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> TrakBoxes;
143 Вызывает MoovTree->GetAllBoxInstances<MP4Boxes::FMP4BoxTRAK>(TrakBoxes, MP4Utilities::MakeBoxAtom('t','r','a','k'))
145 Объявляет — int32 TrackIndex = 0;
146 Перебор — for (const TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>& TrakBox : TrakBoxes)
149   Объявляет — TSharedPtr<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe> FragmentInfo;
150   Если (MvexBox.IsValid())
152     Записывает в FragmentInfo значение MakeShared<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe>()
153     Вызывает FragmentInfo->Prepare(TrakBox, MvexBox, AllRootBoxes)
157   Объявляет — TSharedPtr<MP4Boxes::FMP4Track, ESPMode::ThreadSafe> Track = MP4Boxes::FMP4Track::Create(TrakBox, FragmentInfo);
160   Если (!Track->Prepare(MovieDuration, MovieDuration))
162     Вызывает UE_LOGF(LogTmvMediaMp4Utils, Warning, "FTmvMediaMp4Demuxer: Failed to prepare track %d: %ls", TrackIndex, *Track->GetLastError())
163     Операция — ++TrackIndex
164     Переходит к следующей итерации — continue;
167   Объявляет — FTrackState State;
168   Записывает в State.Track значение Track
169   Записывает в State.Iterator значение Track->CreateIterator()
172   Объявляет — FTmvMediaDemuxerTrackInfo& Info = State.CachedInfo;
173   Записывает в Info.TrackIndex значение TrackStates.Num()
177   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxHDLR, ESPMode::ThreadSafe> HdlrBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'));
179   Если (HdlrBox.IsValid())
181     Объявляет — uint32 HandlerType = HdlrBox->GetHandlerType();
182     Если (HandlerType == MP4Utilities::MakeBoxAtom('t','m','c','d'))
184       Операция — ++TrackIndex
185       Переходит к следующей итерации — continue;
187     Иначе
187       Если (HandlerType == MP4Utilities::MakeBoxAtom('v','i','d','e'))
189         Записывает в Info.TrackType значение ETmvMediaTrackType::Video
191       Иначе
191         Если (HandlerType == MP4Utilities::MakeBoxAtom('s','o','u','n'))
193           Записывает в Info.TrackType значение ETmvMediaTrackType::Audio
198   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxMDHD, ESPMode::ThreadSafe> MdhdBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'));
200   Если (MdhdBox.IsValid())
202     Записывает в Info.Timescale значение MdhdBox->GetTimescale()
203     Объявляет — MP4Utilities::FFractionalTime Duration = MdhdBox->GetDuration();
204     Записывает в Info.Duration значение Duration.GetNumerator()
205     Записывает в Info.LanguageCode значение MdhdBox->GetLanguageCode639_2T()
208   Записывает в Info.NumSamples значение Track->GetNumberOfSamples()
211   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSTTS, ESPMode::ThreadSafe> SttsBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxSTTS>(MP4Utilities::MakeBoxAtom('s','t','t','s'));
213   Если (SttsBox.IsValid())
215     Объявляет — const auto& Entries = SttsBox->GetEntries();
216     Если (Entries.Num() == 1)
218       Записывает в Info.ConstantSampleDuration значение Entries[0].sample_delta
223   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSTSD, ESPMode::ThreadSafe> StsdBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxSTSD>(MP4Utilities::MakeBoxAtom('s','t','s','d'));
225   Если (StsdBox.IsValid())
229     Объявляет — MP4Boxes::FMP4BoxSampleEntry::ESampleType SampleType = StsdBox->GetSampleType();
231     Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Video)
233       Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxVisualSampleEntry, ESPMode::ThreadSafe>> VisualEntries;
234       Вызывает StsdBox->GetSampleDescriptions(VisualEntries)
235       Если (VisualEntries.Num() > 0)
237         Записывает в Info.SampleEntryFormat значение VisualEntries[0]->GetType()
238         Записывает в Info.DisplayWidth значение VisualEntries[0]->GetWidth()
239         Записывает в Info.DisplayHeight значение VisualEntries[0]->GetHeight()
241         Перебор — for (const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& ChildBox : VisualEntries[0]->GetChildren())
243           Вызывает Info.CodecSpecificBoxes.Add(ChildBox->GetBoxDataRAW())
247     Иначе
247       Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Audio)
249         Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxAudioSampleEntry, ESPMode::ThreadSafe>> AudioEntries;
250         Вызывает StsdBox->GetSampleDescriptions(AudioEntries)
251         Если (AudioEntries.Num() > 0)
253           Записывает в Info.SampleEntryFormat значение AudioEntries[0]->GetType()
254           Записывает в Info.SamplingRate значение AudioEntries[0]->GetSampleRate()
255           Записывает в Info.NumberOfChannels значение static_cast<uint16>(AudioEntries[0]->GetChannelCount())
257           Перебор — for (const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& ChildBox : AudioEntries[0]->GetChildren())
259             Вызывает Info.CodecSpecificBoxes.Add(ChildBox->GetBoxDataRAW())
266   Объявляет — const MP4Boxes::FMP4TrackMetadataCommon& Metadata = Track->GetCommonMetadata();
267   Записывает в Info.TrackName значение Metadata.Name
268   Если (!Metadata.LanguageTag.IsEmpty())
270     Записывает в Info.LanguageCode значение Metadata.LanguageTag
274   Если (Info.TrackType == ETmvMediaTrackType::Video && (Info.DisplayWidth == 0 || Info.DisplayHeight == 0))
276     Объявляет — TSharedPtr<MP4Boxes::FMP4BoxTKHD, ESPMode::ThreadSafe> TkhdBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'));
278     Если (TkhdBox.IsValid())
280       Записывает в Info.DisplayWidth значение TkhdBox->GetWidth()
281       Записывает в Info.DisplayHeight значение TkhdBox->GetHeight()
285   Вызывает TrackStates.Add(MoveTemp(State))
286   Операция — ++TrackIndex
289 Если (TrackStates.IsEmpty())
291   Записывает в LastError значение TEXT("No valid tracks found in container.")
292   Возвращает ETmvMediaContainerResult::Fail
296 Вызывает ParseStartTimecode(MoovTree)
298 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472398"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackCount

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 301 · function

```
int32 UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackCount() const
```

Возвращает результат TrackStates.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает TrackStates.Num()
```

<a id="sym-472399"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackInfo

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 306 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackInfo(int32 InTrackIndex,FTmvMediaDemuxerTrackInfo & OutTrackInfo) const
```

AST · строки 306–315

```
308 Если (InTrackIndex < 0 || InTrackIndex >= TrackStates.Num())
310   Возвращает ETmvMediaContainerResult::Fail
313 Записывает в OutTrackInfo значение TrackStates[InTrackIndex].CachedInfo
314 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472400"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 317 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSample(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

AST · строки 317–341

```
319 Если (InTrackIndex < 0 || InTrackIndex >= TrackStates.Num())
321   Возвращает ETmvMediaContainerResult::Fail
324 Объявляет — FTrackState& State = TrackStates[InTrackIndex];
325 Если (!State.Iterator.IsValid() || !State.Iterator->IsValid())
327   Возвращает ETmvMediaContainerResult::EndOfStream
330 Объявляет — ETmvMediaContainerResult Result = PopulateSampleFromIterator(State.Iterator, OutSample, /*bReadData=*/ true);
335 Если (!State.Iterator->Next())
340 Возвращает Result
```

<a id="sym-472401"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSampleInfo

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 343 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSampleInfo(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

AST · строки 343–365

```
345 Если (InTrackIndex < 0 || InTrackIndex >= TrackStates.Num())
347   Возвращает ETmvMediaContainerResult::Fail
350 Объявляет — FTrackState& State = TrackStates[InTrackIndex];
351 Если (!State.Iterator.IsValid() || !State.Iterator->IsValid())
353   Возвращает ETmvMediaContainerResult::EndOfStream
356 Объявляет — ETmvMediaContainerResult Result = PopulateSampleFromIterator(State.Iterator, OutSample, /*bReadData=*/ false);
359 Если (!State.Iterator->Next())
364 Возвращает Result
```

<a id="sym-472402"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::PopulateSampleFromIterator

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 367 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::PopulateSampleFromIterator(const TSharedPtr<MP4Boxes::FMP4Track::FIterator,ESPMode::ThreadSafe> & InIterator,FTmvMediaDemuxerSample & OutSample,bool bReadData)
```

AST · строки 367–411

```
372 Записывает в OutSample.SampleNumber значение InIterator->GetSampleNumber()
373 Записывает в OutSample.DTS значение InIterator->GetDTS().GetNumerator()
374 Записывает в OutSample.PTS значение InIterator->GetPTS().GetNumerator()
375 Записывает в OutSample.Duration значение static_cast<uint32>(InIterator->GetDuration().GetNumerator())
376 Записывает в OutSample.bIsKeyframe значение InIterator->IsSyncOrRAPSample()
377 Записывает в OutSample.FileOffset значение InIterator->GetSampleFileOffset()
378 Записывает в OutSample.SampleSize значение InIterator->GetSampleSize()
380 Если (bReadData && DataReader.IsValid() && OutSample.SampleSize > 0)
382   Вызывает OutSample.Data.SetNumUninitialized(OutSample.SampleSize)
383   Объявляет — int64 BytesRead = DataReader->ReadData( OutSample.Data.GetData(), OutSample.SampleSize, OutSample.FileOffset, MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate());
389   Если (BytesRead < 0)
391     Записывает в LastError значение FString::Printf(TEXT("Failed to read sample data at offset %lld, size %lld: %s"), OutSample.FileOffset, OutSample.SampleSize, *DataReader->GetLastError())
393     Вызывает OutSample.Data.Empty()
394     Возвращает ETmvMediaContainerResult::Fail
397   Если (BytesRead < OutSample.SampleSize)
399     Записывает в LastError значение FString::Printf(TEXT("Partial read at offset %lld: expected %lld bytes, got %lld"), OutSample.FileOffset, OutSample.SampleSize, BytesRead)
401     Вызывает OutSample.Data.Empty()
402     Возвращает ETmvMediaContainerResult::Fail
405 Иначе
407   Вызывает OutSample.Data.Empty()
410 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472403"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::Seek

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 413 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::Seek(int32 InTrackIndex,FTimespan InTime,FTimespan InLaterTimeThreshold)
```

AST · строки 413–434

```
415 Если (InTrackIndex < 0 || InTrackIndex >= TrackStates.Num())
417   Возвращает ETmvMediaContainerResult::Fail
420 Объявляет — FTrackState& State = TrackStates[InTrackIndex];
421 Если (!State.Track.IsValid())
423   Возвращает ETmvMediaContainerResult::Fail
426 Записывает в State.Iterator значение State.Track->CreateIteratorAtKeyframe(InTime, InLaterTimeThreshold)
427 Если (!State.Iterator.IsValid() || !State.Iterator->IsValid())
429   Записывает в LastError значение TEXT("Failed to seek to keyframe.")
430   Возвращает ETmvMediaContainerResult::Fail
433 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472404"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::SeekToSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 436 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::SeekToSample(int32 InTrackIndex,uint32 InSampleNumber)
```

AST · строки 436–457

```
438 Если (InTrackIndex < 0 || InTrackIndex >= TrackStates.Num())
440   Возвращает ETmvMediaContainerResult::Fail
443 Объявляет — FTrackState& State = TrackStates[InTrackIndex];
444 Если (!State.Track.IsValid())
446   Возвращает ETmvMediaContainerResult::Fail
449 Записывает в State.Iterator значение State.Track->CreateIterator(InSampleNumber)
450 Если (!State.Iterator.IsValid() || !State.Iterator->IsValid())
452   Записывает в LastError значение FString::Printf(TEXT("Failed to seek to sample %u."), InSampleNumber)
453   Возвращает ETmvMediaContainerResult::Fail
456 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472405"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::Close

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 459 · function

```
void UE::TmvMedia::FTmvMediaMp4Demuxer::Close()
```

AST · строки 459–468

```
461 Вызывает TrackStates.Empty()
462 Вызывает RootBoxes.Empty()
463 Вызывает DataReader.Reset()
464 Записывает в MovieDuration значение MP4Utilities::FFractionalTime()
465 Вызывает StartTimecodeString.Reset()
466 Вызывает StartTimecodeRateString.Reset()
467 Вызывает LastError.Empty()
```

<a id="sym-472406"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 470 · function

```
TOptional<FString> UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecode() const
```

AST · строки 470–473

```
472 Возвращает StartTimecodeString
```

<a id="sym-472407"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 475 · function

```
TOptional<FString> UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecodeRate() const
```

AST · строки 475–478

```
477 Возвращает StartTimecodeRateString
```

<a id="sym-472408"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 480 · function

```
void UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode(const TSharedPtr<MP4Boxes::FMP4BoxBase,ESPMode::ThreadSafe> & InMoovTree)
```

AST · строки 480–616

```
482 Если (!InMoovTree.IsValid() || !DataReader.IsValid())
484   Завершает вызов без значения
488 Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>> TrakBoxes;
489 Вызывает InMoovTree->GetAllBoxInstances<MP4Boxes::FMP4BoxTRAK>(TrakBoxes, MP4Utilities::MakeBoxAtom('t','r','a','k'))
491 Перебор — for (const TSharedPtr<MP4Boxes::FMP4BoxTRAK, ESPMode::ThreadSafe>& TrakBox : TrakBoxes)
493   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxHDLR, ESPMode::ThreadSafe> HdlrBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'));
495   Если (!HdlrBox.IsValid() || HdlrBox->GetHandlerType() != MP4Utilities::MakeBoxAtom('t','m','c','d'))
497     Переходит к следующей итерации — continue;
501   Объявляет — TSharedPtr<MP4Boxes::FMP4BoxSTSD, ESPMode::ThreadSafe> StsdBox = TrakBox->FindBoxRecursive<MP4Boxes::FMP4BoxSTSD>(MP4Utilities::MakeBoxAtom('s','t','s','d'));
503   Если (!StsdBox.IsValid() || StsdBox->GetSampleType() != MP4Boxes::FMP4BoxSampleEntry::ESampleType::QTFFTimecode)
505     Переходит к следующей итерации — continue;
508   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry, ESPMode::ThreadSafe>> TcEntries;
509   Вызывает StsdBox->GetSampleDescriptions(TcEntries)
510   Если (TcEntries.IsEmpty())
512     Переходит к следующей итерации — continue;
515   Объявляет — const TSharedPtr<MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry, ESPMode::ThreadSafe>& TcEntry = TcEntries[0];
516   Объявляет — const uint32 TcFlags = TcEntry->GetFlags();
517   Объявляет — const uint32 TcTimescale = TcEntry->GetTimescale();
518   Объявляет — const uint32 TcFrameDuration = TcEntry->GetFrameDuration();
519   Объявляет — const uint32 TcNumFrames = TcEntry->GetNumberOfFrames();
520   Объявляет — const bool bDropFrame = (TcFlags & MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::EFlags::DropFrame) != 0;
521   Объявляет — const bool bMax24Hour = (TcFlags & MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::EFlags::Max24Hour) != 0;
524   Объявляет — const FFrameRate FrameRate(TcTimescale, TcFrameDuration);
527   Объявляет — MP4Boxes::FMP4Track::FFragmentInfo* NoFragments = nullptr;
528   Объявляет — TSharedPtr<MP4Boxes::FMP4Track, ESPMode::ThreadSafe> TcTrack = MP4Boxes::FMP4Track::Create(TrakBox, TSharedPtr<MP4Boxes::FMP4Track::FFragmentInfo, ESPMode::ThreadSafe>());
530   Если (!TcTrack.IsValid() || !TcTrack->Prepare(MovieDuration, MovieDuration))
532     Переходит к следующей итерации — continue;
535   Объявляет — TSharedPtr<MP4Boxes::FMP4Track::FIterator, ESPMode::ThreadSafe> It = TcTrack->CreateIterator();
536   Если (!It.IsValid() || !It->IsValid())
538     Переходит к следующей итерации — continue;
541   Объявляет — const int64 SampleSize = It->GetSampleSize();
542   Объявляет — const int64 SampleFileOffset = It->GetSampleFileOffset();
543   Если (SampleSize != 4)
545     Переходит к следующей итерации — continue;
548   Объявляет — uint32 TimecodeBuffer = 0;
549   Объявляет — const int64 NumRead = DataReader->ReadData(&TimecodeBuffer, SampleSize, SampleFileOffset, MP4Utilities::IMP4DataReaderBase::FCancellationCheckDelegate());
551   Если (NumRead != SampleSize)
553     Переходит к следующей итерации — continue;
556   Объявляет — const uint32 FrameCounter = MP4Utilities::GetFromBigEndian(TimecodeBuffer);
559   Объявляет — const double SecondsPerFrame = FrameRate.AsInterval();
560   Объявляет — const FTimecode Timecode = FTimecode::FromFrameNumber(FFrameNumber(static_cast<int32>(FrameCounter)), FrameRate, bDropFrame);
562   Вызывает StartTimecodeString.Emplace(Timecode.ToString())
563   Вызывает StartTimecodeRateString.Emplace(FString::Printf(TEXT("%u/%u"), TcTimescale, TcFrameDuration))
564   Завершает вызов без значения
568 Объявляет — TSharedPtr<MP4Boxes::FMP4BoxUDTA, ESPMode::ThreadSafe> UdtaBox = InMoovTree->FindBoxRecursive<MP4Boxes::FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 0);
570 Если (!UdtaBox.IsValid())
572   Завершает вызов без значения
575 Объявляет — auto CTIMBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xA9U, 'T', 'I', 'M'), 0);
576 Объявляет — auto CTSCBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xA9U, 'T', 'S', 'C'), 0);
577 Объявляет — auto CTSZBox = UdtaBox->FindBoxRecursive<MP4Boxes::FMP4BoxBase>(MP4Utilities::MakeBoxAtom(0xA9U, 'T', 'S', 'Z'), 0);
578 Если (!CTIMBox.IsValid() || !CTSCBox.IsValid() || !CTSZBox.IsValid())
580   Завершает вызов без значения
584 Объявляет — auto GetAppleTextValue = [](const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox) -> FString { MP4Utilities::FMP4AtomReader Reader(InBox->GetBoxData()); FString Result; uint16 TextLength = 0; uint16 Language = 0; if (Reader.Read(TextLength) && Reader.Read(Language)) { int32 BytesToRead = FMath::Min(static_cast<int32>(TextLength), static_cast<int32>(Reader.GetNumBytesRemaining())); if (BytesToRead > 0) { TArray<uint8> TextData; TextData.SetNumUninitialized(BytesToRead); if (Reader.ReadBytes(TextData.GetData(), BytesToRead)) { FUTF8ToTCHAR Converter(reinterpret_cast<const ANSICHAR*>(TextData.GetData()), BytesToRead); Result = FString(Converter.Length(), Converter.Get()); } } } return Result; };
607 Объявляет — const FString TimecodeStr = GetAppleTextValue(CTIMBox);
608 Объявляет — const FString TimescaleStr = GetAppleTextValue(CTSCBox);
609 Объявляет — const FString FrameDurStr = GetAppleTextValue(CTSZBox);
611 Если (!TimecodeStr.IsEmpty() && !TimescaleStr.IsEmpty() && !FrameDurStr.IsEmpty())
613   Вызывает StartTimecodeString.Emplace(TimecodeStr)
614   Вызывает StartTimecodeRateString.Emplace(FString::Printf(TEXT("%s/%s"), *TimescaleStr, *FrameDurStr))
```

<a id="sym-472409"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode::__anonf79fde700102

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 585 · function

```
FString UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode::__anonf79fde700102(const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InBox)
```

Лямбда AST · строки 585–605

```
584 Захват лямбды — []
586 Объявляет — MP4Utilities::FMP4AtomReader Reader(InBox->GetBoxData());
587 Объявляет — FString Result;
588 Объявляет — uint16 TextLength = 0;
589 Объявляет — uint16 Language = 0;
590 Если (Reader.Read(TextLength) && Reader.Read(Language))
592   Объявляет — int32 BytesToRead = FMath::Min(static_cast<int32>(TextLength), static_cast<int32>(Reader.GetNumBytesRemaining()));
593   Если (BytesToRead > 0)
595     Объявляет — TArray<uint8> TextData;
596     Вызывает TextData.SetNumUninitialized(BytesToRead)
597     Если (Reader.ReadBytes(TextData.GetData(), BytesToRead))
599       Объявляет — FUTF8ToTCHAR Converter(reinterpret_cast<const ANSICHAR*>(TextData.GetData()), BytesToRead);
600       Записывает в Result значение FString(Converter.Length(), Converter.Get())
604 Возвращает Result
```

<a id="sym-472410"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.cpp, строка 618 · function

```
FString UE::TmvMedia::FTmvMediaMp4Demuxer::GetLastError() const
```

AST · строки 618–621

```
620 Возвращает LastError
```

<a id="sym-472411"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::FTmvMediaMp4Demuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 21 · prototype

```
UE::TmvMedia::FTmvMediaMp4Demuxer::FTmvMediaMp4Demuxer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472412"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::OpenFile

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 25 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::OpenFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0473.md#sym-472395)

Комментарий исходника

```
ITmvMediaDemuxer interface
```

<a id="sym-472413"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::OpenBuffer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 26 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::OpenBuffer(TConstArrayView<uint8> InData)
```

[Разбор связанной реализации](symbols-0473.md#sym-472396)

<a id="sym-472414"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackCount

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 27 · prototype

```
int32 UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackCount() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472398)

<a id="sym-472415"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackInfo

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 28 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::GetTrackInfo(int32 InTrackIndex,FTmvMediaDemuxerTrackInfo & OutTrackInfo) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472399)

<a id="sym-472416"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 29 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSample(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

[Разбор связанной реализации](symbols-0473.md#sym-472400)

<a id="sym-472417"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSampleInfo

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 30 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ReadSampleInfo(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

[Разбор связанной реализации](symbols-0473.md#sym-472401)

<a id="sym-472418"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::Seek

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 31 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::Seek(int32 InTrackIndex,FTimespan InTime,FTimespan InLaterTimeThreshold)
```

[Разбор связанной реализации](symbols-0473.md#sym-472403)

<a id="sym-472419"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::SeekToSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 32 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::SeekToSample(int32 InTrackIndex,uint32 InSampleNumber)
```

[Разбор связанной реализации](symbols-0473.md#sym-472404)

<a id="sym-472420"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::Close

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 33 · prototype

```
void UE::TmvMedia::FTmvMediaMp4Demuxer::Close()
```

[Разбор связанной реализации](symbols-0473.md#sym-472405)

<a id="sym-472421"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 34 · prototype

```
FString UE::TmvMedia::FTmvMediaMp4Demuxer::GetLastError() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472410)

<a id="sym-472422"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 35 · prototype

```
TOptional<FString> UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecode() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472406)

<a id="sym-472423"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 36 · prototype

```
TOptional<FString> UE::TmvMedia::FTmvMediaMp4Demuxer::GetStartTimecodeRate() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472407)

<a id="sym-472424"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ParseContainer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 40 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::ParseContainer()
```

[Разбор связанной реализации](symbols-0473.md#sym-472397)

Комментарий исходника

```
Parse the box tree from loaded root boxes and build tracks.
```

<a id="sym-472425"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 43 · prototype

```
void UE::TmvMedia::FTmvMediaMp4Demuxer::ParseStartTimecode(const TSharedPtr<MP4Boxes::FMP4BoxBase,ESPMode::ThreadSafe> & InMoovTree)
```

[Разбор связанной реализации](symbols-0473.md#sym-472408)

Комментарий исходника

```
Extract start timecode from tmcd tracks or udta metadata.
```

<a id="sym-472426"></a>

## UE::TmvMedia::FTmvMediaMp4Demuxer::PopulateSampleFromIterator

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Demuxer.h, строка 46 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Demuxer::PopulateSampleFromIterator(const TSharedPtr<MP4Boxes::FMP4Track::FIterator,ESPMode::ThreadSafe> & InIterator,FTmvMediaDemuxerSample & OutSample,bool bReadData)
```

[Разбор связанной реализации](symbols-0473.md#sym-472402)

Комментарий исходника

```
Populate an FTmvMediaDemuxerSample from the current iterator position. Optionally reads sample data.
```

<a id="sym-472427"></a>

## FTmvMediaMp4DemuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.cpp, строка 8 · function

```
FName FTmvMediaMp4DemuxerFactory::GetName() const
```

AST · строки 8–12

```
10 Объявляет — static const FName Name(TEXT("Tmv"));
11 Возвращает Name
```

<a id="sym-472428"></a>

## FTmvMediaMp4DemuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.cpp, строка 14 · function

```
FText FTmvMediaMp4DemuxerFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "TmvMediaMp4Utils", "DemuxerDisplayName", "Tiled-Mipmap Video". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("TmvMediaMp4Utils", "DemuxerDisplayName", "Tiled-Mipmap Video")
```

<a id="sym-472429"></a>

## FTmvMediaMp4DemuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.cpp, строка 19 · function

```
TArray<FString> FTmvMediaMp4DemuxerFactory::GetSupportedContainerFormats() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("tmv") }
```

<a id="sym-472430"></a>

## FTmvMediaMp4DemuxerFactory::CreateDemuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.cpp, строка 24 · function

```
TSharedPtr<ITmvMediaDemuxer,ESPMode::ThreadSafe> FTmvMediaMp4DemuxerFactory::CreateDemuxer()
```

AST · строки 24–27

```
26 Возвращает MakeShared<UE::TmvMedia::FTmvMediaMp4Demuxer, ESPMode::ThreadSafe>()
```

<a id="sym-472431"></a>

## FTmvMediaMp4DemuxerFactory::~FTmvMediaMp4DemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.h, строка 10 · prototype

```
FTmvMediaMp4DemuxerFactory::~FTmvMediaMp4DemuxerFactory()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472432"></a>

## FTmvMediaMp4DemuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.h, строка 13 · prototype

```
FName FTmvMediaMp4DemuxerFactory::GetName() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472427)

Комментарий исходника

```
ITmvMediaDemuxerFactory interface
```

<a id="sym-472433"></a>

## FTmvMediaMp4DemuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.h, строка 14 · prototype

```
FText FTmvMediaMp4DemuxerFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472428)

<a id="sym-472434"></a>

## FTmvMediaMp4DemuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.h, строка 15 · prototype

```
TArray<FString> FTmvMediaMp4DemuxerFactory::GetSupportedContainerFormats() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472429)

<a id="sym-472435"></a>

## FTmvMediaMp4DemuxerFactory::CreateDemuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4DemuxerFactory.h, строка 16 · prototype

```
TSharedPtr<ITmvMediaDemuxer,ESPMode::ThreadSafe> FTmvMediaMp4DemuxerFactory::CreateDemuxer()
```

[Разбор связанной реализации](symbols-0473.md#sym-472430)

<a id="sym-472436"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::~FTmvMediaMp4Muxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 10 · function

```
UE::TmvMedia::FTmvMediaMp4Muxer::~FTmvMediaMp4Muxer()
```

AST · строки 10–17

```
12 Если (Mp4Muxer.IsValid())
14   Вызывает Mp4Muxer->StopAndClose()
15   Вызывает Mp4Muxer.Reset()
```

<a id="sym-472437"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Configure

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 19 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Configure(const FTmvMediaMuxerConfig & InConfig)
```

AST · строки 19–57

```
21 Записывает в Mp4Muxer значение IMP4RawMuxer::Create()
22 Если (!Mp4Muxer.IsValid())
24   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::Configure Failed to create Mp4RawMuxer")
25   Возвращает ETmvMediaContainerResult::Fail
28 Объявляет — IMP4RawMuxer::FConfiguration Mp4Config;
29 Записывает в Mp4Config.OutputFilename значение InConfig.OutputFilename
30 Записывает в Mp4Config.TemporaryFilename значение InConfig.TemporaryFilename
31 Записывает в Mp4Config.InterleaveDuration значение InConfig.InterleaveDuration
33 Выбор ветви — switch (InConfig.OutputMode)
35   Ветка FTmvMediaMuxerConfig::EOutputMode::Standard
36     Записывает в Mp4Config.MuxMode значение IMP4RawMuxer::FConfiguration::EMuxMode::Standard
37     Выходит из ближайшего цикла или switch — break;
38   Ветка FTmvMediaMuxerConfig::EOutputMode::WebOptimized
39     Записывает в Mp4Config.MuxMode значение IMP4RawMuxer::FConfiguration::EMuxMode::WebOptimized
40     Выходит из ближайшего цикла или switch — break;
41   Ветка FTmvMediaMuxerConfig::EOutputMode::Fragmented
42     Записывает в Mp4Config.MuxMode значение IMP4RawMuxer::FConfiguration::EMuxMode::Fragmented
43     Выходит из ближайшего цикла или switch — break;
44   Ветка default
45     Записывает в Mp4Config.MuxMode значение IMP4RawMuxer::FConfiguration::EMuxMode::Standard
46     Выходит из ближайшего цикла или switch — break;
49 Если (!Mp4Muxer->Configure(Mp4Config))
51   Записывает в LastError значение Mp4Muxer->GetLastError()
52   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::Configure failed: %ls", *LastError)
53   Возвращает ETmvMediaContainerResult::Fail
56 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472438"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::AddTrack

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 59 · function

```
int32 UE::TmvMedia::FTmvMediaMp4Muxer::AddTrack(const FTmvMediaMuxerTrackConfig & InTrackConfig)
```

AST · строки 59–114

```
61 Если (!Mp4Muxer.IsValid())
63   Записывает в LastError значение TEXT("Muxer not configured. Call Configure() first.")
64   Возвращает -1
67 Объявляет — IMP4RawMuxer::FTrackSpec TrackSpec;
70 Выбор ветви — switch (InTrackConfig.TrackType)
72   Ветка ETmvMediaTrackType::Video
74     Объявляет — IMP4RawMuxer::FTrackSpec::FVideo Video;
75     Записывает в Video.DisplayWidth значение InTrackConfig.DisplayWidth
76     Записывает в Video.DisplayHeight значение InTrackConfig.DisplayHeight
77     Записывает в Video.CompressorName значение InTrackConfig.CompressorName
78     Вызывает TrackSpec.Properties.Emplace<IMP4RawMuxer::FTrackSpec::FVideo>(MoveTemp(Video))
79     Выходит из ближайшего цикла или switch — break;
81   Ветка ETmvMediaTrackType::Audio
83     Объявляет — IMP4RawMuxer::FTrackSpec::FAudio Audio;
84     Записывает в Audio.SamplingRate значение InTrackConfig.SamplingRate
85     Записывает в Audio.NumberOfChannels значение InTrackConfig.NumberOfChannels
86     Вызывает TrackSpec.Properties.Emplace<IMP4RawMuxer::FTrackSpec::FAudio>(MoveTemp(Audio))
87     Выходит из ближайшего цикла или switch — break;
89   Ветка ETmvMediaTrackType::Unspecified
90     Записывает в LastError значение TEXT("\"Unspecified\" track type")
91     Возвращает -1
94 Записывает в TrackSpec.SampleEntryFormat значение InTrackConfig.SampleEntryFormat
95 Записывает в TrackSpec.bIsAllKeyframes значение InTrackConfig.bIsAllKeyframes
96 Записывает в TrackSpec.Timescale значение InTrackConfig.Timescale
97 Записывает в TrackSpec.ConstantSampleDuration значение InTrackConfig.ConstantSampleDuration
98 Записывает в TrackSpec.SampleEntryBoxes значение InTrackConfig.CodecSpecificBoxes
99 Записывает в TrackSpec.SubSampleFlags значение InTrackConfig.SubSampleFlags
100 Записывает в TrackSpec.Name значение InTrackConfig.TrackName
102 Объявляет — int32 TrackIndex = Mp4Muxer->AddTrack(TrackSpec);
103 Если (TrackIndex < 0)
105   Записывает в LastError значение Mp4Muxer->GetLastError()
106   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::AddTrack failed: %ls", *LastError)
108 Иначе
108   Если (InTrackConfig.TrackType == ETmvMediaTrackType::Video)
110     Вызывает VideoTrackIndices.Add(TrackIndex)
113 Возвращает TrackIndex
```

<a id="sym-472439"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::SupportsStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 116 · function

```
bool UE::TmvMedia::FTmvMediaMp4Muxer::SupportsStartTimecode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-472440"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::SetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 121 · function

```
bool UE::TmvMedia::FTmvMediaMp4Muxer::SetStartTimecode(const FTimecode & InTimecode,const FFrameRate & InFrameRate)
```

AST · строки 121–133

```
123 Если (bStarted)
125   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::SetStartTimecode: Cannot set timecode after Start() has been called.")
126   Возвращает false
129 Записывает в StoredTimecode значение InTimecode
130 Записывает в StoredFrameRate значение InFrameRate
131 Записывает в bHasTimecode значение true
132 Возвращает true
```

<a id="sym-472441"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Start

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 135 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Start(FSampleRequestDelegate InSampleRequestDelegate,FStatusDelegate InStatusDelegate)
```

AST · строки 135–243

```
137 Если (!Mp4Muxer.IsValid())
139   Записывает в LastError значение TEXT("Muxer not configured. Call Configure() first.")
140   Возвращает ETmvMediaContainerResult::Fail
144 Если (bHasTimecode)
146   Объявляет — IMP4RawMuxer::FTrackSpec TcSpec;
147   Записывает в TcSpec.SampleEntryFormat значение MP4Utilities::MakeBoxAtom('t','m','c','d')
148   Записывает в TcSpec.bIsAllKeyframes значение true
149   Записывает в TcSpec.Timescale значение static_cast<uint32>(StoredFrameRate.Numerator)
150   Записывает в TcSpec.ConstantSampleDuration значение static_cast<uint32>(StoredFrameRate.Denominator)
152   Объявляет — IMP4RawMuxer::FTrackSpec::FTimecode TcProps;
153   Записывает в TcProps.bDropFrame значение StoredTimecode.bDropFrameFormat
154   Записывает в TcProps.bMax24Hours значение true
155   Записывает в TcProps.Timescale значение StoredFrameRate.Numerator
156   Записывает в TcProps.FrameDuration значение StoredFrameRate.Denominator
157   Записывает в TcProps.FramesPerSecond значение static_cast<int8>(FMath::CeilToInt(static_cast<float>(StoredFrameRate.AsDecimal())))
158   Вызывает TcSpec.Properties.Emplace<IMP4RawMuxer::FTrackSpec::FTimecode>(MoveTemp(TcProps))
160   Записывает в InternalTimecodeTrackIndex значение Mp4Muxer->AddTrack(TcSpec)
161   Если (InternalTimecodeTrackIndex >= 0)
164     Перебор — for (int32 VideoIdx : VideoTrackIndices)
166       Вызывает Mp4Muxer->AddTrackReference(VideoIdx, InternalTimecodeTrackIndex, MP4Utilities::MakeBoxAtom('t','m','c','d'))
170     Объявляет — const uint32 FrameCounter = static_cast<uint32>(StoredTimecode.ToFrameNumber(StoredFrameRate).Value);
171     Вызывает TimecodeSampleData.SetNumUninitialized(4)
172     Записывает в TimecodeSampleData[0] значение static_cast<uint8>((FrameCounter >> 24) & 0xFF)
173     Записывает в TimecodeSampleData[1] значение static_cast<uint8>((FrameCounter >> 16) & 0xFF)
174     Записывает в TimecodeSampleData[2] значение static_cast<uint8>((FrameCounter >> 8) & 0xFF)
175     Записывает в TimecodeSampleData[3] значение static_cast<uint8>(FrameCounter & 0xFF)
182 Объявляет — IMP4RawMuxer::FRequestTrackDataDelegate Mp4RequestDelegate;
183 Вызывает Mp4RequestDelegate.BindSPLambda(this, [this, InSampleRequestDelegate](const TArray<IMP4RawMuxer::FSampleRequest>& InMp4Requests) { // Handle internal timecode track requests. if (InternalTimecodeTrackIndex >= 0 && !bTimecodeSampleDelivered) { for (const IMP4RawMuxer::FSampleRequest& Req : InMp4Requests) { if (Req.TrackIndex == InternalTimecodeTrackIndex) { IMP4RawMuxer::FTrackSample TcSample; TcSample.Data = MakeArrayView(TimecodeSampleData.GetData(), static_cast<int64>(TimecodeSampleData.Num())); TcSample.SampleNumber = 0; TcSample.bIsKeyframe = true; TcSample.bIsFinalSample = true; if (Mp4Muxer->AddTrackSample(InternalTimecodeTrackIndex, TcSample)) { bTimecodeSampleDelivered = true; } break; } } } // Forward non-timecode requests to the caller. TArray<ITmvMediaMuxer::FSampleRequest> TmvRequests; TmvRequests.Reserve(InMp4Requests.Num()); for (const IMP4RawMuxer::FSampleRequest& Mp4Req : InMp4Requests) { if (Mp4Req.TrackIndex != InternalTimecodeTrackIndex) { ITmvMediaMuxer::FSampleRequest TmvReq; TmvReq.TrackIndex = Mp4Req.TrackIndex; TmvReq.SampleNumber = Mp4Req.SampleNumber; TmvRequests.Add(TmvReq); } } if (TmvRequests.Num() > 0) { InSampleRequestDelegate.ExecuteIfBound(TmvRequests); } })
225 Объявляет — IMP4RawMuxer::FStatusDelegate Mp4StatusDelegate;
226 Вызывает Mp4StatusDelegate.BindLambda([InStatusDelegate](IMP4RawMuxer::EStatus InMp4Status) { ITmvMediaMuxer::EStatus TmvStatus = (InMp4Status == IMP4RawMuxer::EStatus::Finished) ? ITmvMediaMuxer::EStatus::Finished : ITmvMediaMuxer::EStatus::Failed; InStatusDelegate.ExecuteIfBound(TmvStatus); })
234 Если (!Mp4Muxer->Start(Mp4RequestDelegate, Mp4StatusDelegate))
236   Записывает в LastError значение Mp4Muxer->GetLastError()
237   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::Start failed: %ls", *LastError)
238   Возвращает ETmvMediaContainerResult::Fail
241 Записывает в bStarted значение true
242 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472442"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Start::__anon10a711c70102

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 184 · function

```
UE::TmvMedia::FTmvMediaMp4Muxer::Start::__anon10a711c70102(const TArray<IMP4RawMuxer::FSampleRequest>& InMp4Requests)
```

Лямбда AST · строки 184–223

```
183 Захват лямбды — [this, InSampleRequestDelegate]
186 Если (InternalTimecodeTrackIndex >= 0 && !bTimecodeSampleDelivered)
188   Перебор — for (const IMP4RawMuxer::FSampleRequest& Req : InMp4Requests)
190     Если (Req.TrackIndex == InternalTimecodeTrackIndex)
192       Объявляет — IMP4RawMuxer::FTrackSample TcSample;
193       Записывает в TcSample.Data значение MakeArrayView(TimecodeSampleData.GetData(), static_cast<int64>(TimecodeSampleData.Num()))
194       Записывает в TcSample.SampleNumber значение 0
195       Записывает в TcSample.bIsKeyframe значение true
196       Записывает в TcSample.bIsFinalSample значение true
197       Если (Mp4Muxer->AddTrackSample(InternalTimecodeTrackIndex, TcSample))
199         Записывает в bTimecodeSampleDelivered значение true
201       Выходит из ближайшего цикла или switch — break;
207 Объявляет — TArray<ITmvMediaMuxer::FSampleRequest> TmvRequests;
208 Вызывает TmvRequests.Reserve(InMp4Requests.Num())
209 Перебор — for (const IMP4RawMuxer::FSampleRequest& Mp4Req : InMp4Requests)
211   Если (Mp4Req.TrackIndex != InternalTimecodeTrackIndex)
213     Объявляет — ITmvMediaMuxer::FSampleRequest TmvReq;
214     Записывает в TmvReq.TrackIndex значение Mp4Req.TrackIndex
215     Записывает в TmvReq.SampleNumber значение Mp4Req.SampleNumber
216     Вызывает TmvRequests.Add(TmvReq)
219 Если (TmvRequests.Num() > 0)
221   Вызывает InSampleRequestDelegate.ExecuteIfBound(TmvRequests)
```

<a id="sym-472443"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Start::__anon10a711c70202

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 227 · function

```
UE::TmvMedia::FTmvMediaMp4Muxer::Start::__anon10a711c70202(IMP4RawMuxer::EStatus InMp4Status)
```

Лямбда AST · строки 227–232

```
226 Захват лямбды — [InStatusDelegate]
228 Объявляет — ITmvMediaMuxer::EStatus TmvStatus = (InMp4Status == IMP4RawMuxer::EStatus::Finished) ? ITmvMediaMuxer::EStatus::Finished : ITmvMediaMuxer::EStatus::Failed;
231 Вызывает InStatusDelegate.ExecuteIfBound(TmvStatus)
```

<a id="sym-472444"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::AddSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 245 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::AddSample(int32 InTrackIndex,const FTmvMediaMuxerSample & InSample)
```

AST · строки 245–282

```
247 Если (!Mp4Muxer.IsValid())
249   Записывает в LastError значение TEXT("Muxer not configured.")
250   Возвращает ETmvMediaContainerResult::Fail
253 Объявляет — IMP4RawMuxer::FTrackSample Mp4Sample;
254 Записывает в Mp4Sample.Data значение InSample.Data
255 Записывает в Mp4Sample.Duration значение InSample.Duration
256 Записывает в Mp4Sample.DTS значение InSample.DTS
257 Записывает в Mp4Sample.PTS значение InSample.PTS
258 Записывает в Mp4Sample.SampleNumber значение InSample.SampleNumber
259 Записывает в Mp4Sample.bIsKeyframe значение InSample.bIsKeyframe
260 Записывает в Mp4Sample.bIsFinalSample значение InSample.bIsFinalSample
263 Вызывает Mp4Sample.SubSamples.Reserve(InSample.SubSamples.Num())
264 Перебор — for (const FTmvMediaMuxerSample::FSubSampleInfo& SubSample : InSample.SubSamples)
266   Объявляет — IMP4RawMuxer::FTrackSample::FSubSampleInfo Mp4Sub;
267   Записывает в Mp4Sub.codec_specific_parameters значение SubSample.CodecSpecificParameters
268   Записывает в Mp4Sub.subsample_size значение SubSample.SubSampleSize
269   Записывает в Mp4Sub.subsample_priority значение SubSample.SubSamplePriority
270   Записывает в Mp4Sub.discardable значение SubSample.Discardable
271   Вызывает Mp4Sample.SubSamples.Add(Mp4Sub)
274 Если (!Mp4Muxer->AddTrackSample(InTrackIndex, Mp4Sample))
276   Записывает в LastError значение Mp4Muxer->GetLastError()
277   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::AddSample failed for track %d, sample %u: %ls", InTrackIndex, InSample.SampleNumber, *LastError)
278   Возвращает ETmvMediaContainerResult::Fail
281 Возвращает ETmvMediaContainerResult::Success
```

<a id="sym-472445"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Finalize

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 284 · function

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Finalize()
```

AST · строки 284–303

```
286 Если (!Mp4Muxer.IsValid())
288   Записывает в LastError значение TEXT("Muxer not configured.")
289   Возвращает ETmvMediaContainerResult::Fail
292 Объявляет — ETmvMediaContainerResult Result = ETmvMediaContainerResult::Success;
294 Если (!Mp4Muxer->StopAndClose())
296   Записывает в LastError значение Mp4Muxer->GetLastError()
297   Вызывает UE_LOGF(LogTmvMediaMp4Utils, Error, "FTmvMediaMp4Muxer::Finalize failed: %ls", *LastError)
298   Записывает в Result значение ETmvMediaContainerResult::Fail
301 Вызывает Mp4Muxer.Reset()
302 Возвращает Result
```

<a id="sym-472446"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.cpp, строка 305 · function

```
FString UE::TmvMedia::FTmvMediaMp4Muxer::GetLastError() const
```

AST · строки 305–308

```
307 Возвращает LastError
```

<a id="sym-472447"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::FTmvMediaMp4Muxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 18 · prototype

```
UE::TmvMedia::FTmvMediaMp4Muxer::FTmvMediaMp4Muxer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472448"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Configure

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 22 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Configure(const FTmvMediaMuxerConfig & InConfig)
```

[Разбор связанной реализации](symbols-0473.md#sym-472437)

Комментарий исходника

```
ITmvMediaMuxer interface
```

<a id="sym-472449"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::AddTrack

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 23 · prototype

```
int32 UE::TmvMedia::FTmvMediaMp4Muxer::AddTrack(const FTmvMediaMuxerTrackConfig & InTrackConfig)
```

[Разбор связанной реализации](symbols-0473.md#sym-472438)

<a id="sym-472450"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::SupportsStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 24 · prototype

```
bool UE::TmvMedia::FTmvMediaMp4Muxer::SupportsStartTimecode() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472439)

<a id="sym-472451"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::SetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 25 · prototype

```
bool UE::TmvMedia::FTmvMediaMp4Muxer::SetStartTimecode(const FTimecode & InTimecode,const FFrameRate & InFrameRate)
```

[Разбор связанной реализации](symbols-0473.md#sym-472440)

<a id="sym-472452"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Start

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 26 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Start(FSampleRequestDelegate InSampleRequestDelegate,FStatusDelegate InStatusDelegate)
```

[Разбор связанной реализации](symbols-0473.md#sym-472441)

<a id="sym-472453"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::AddSample

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 27 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::AddSample(int32 InTrackIndex,const FTmvMediaMuxerSample & InSample)
```

[Разбор связанной реализации](symbols-0473.md#sym-472444)

<a id="sym-472454"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::Finalize

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 28 · prototype

```
ETmvMediaContainerResult UE::TmvMedia::FTmvMediaMp4Muxer::Finalize()
```

[Разбор связанной реализации](symbols-0473.md#sym-472445)

<a id="sym-472455"></a>

## UE::TmvMedia::FTmvMediaMp4Muxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4Muxer.h, строка 29 · prototype

```
FString UE::TmvMedia::FTmvMediaMp4Muxer::GetLastError() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472446)

<a id="sym-472456"></a>

## FTmvMediaMp4MuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.cpp, строка 8 · function

```
FName FTmvMediaMp4MuxerFactory::GetName() const
```

AST · строки 8–12

```
10 Объявляет — static const FName Name(TEXT("Tmv"));
11 Возвращает Name
```

<a id="sym-472457"></a>

## FTmvMediaMp4MuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.cpp, строка 14 · function

```
FText FTmvMediaMp4MuxerFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "TmvMediaMp4Utils", "MuxerDisplayName", "Tiled-Mipmap Video". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("TmvMediaMp4Utils", "MuxerDisplayName", "Tiled-Mipmap Video")
```

<a id="sym-472458"></a>

## FTmvMediaMp4MuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.cpp, строка 19 · function

```
TArray<FString> FTmvMediaMp4MuxerFactory::GetSupportedContainerFormats() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("tmv") }
```

<a id="sym-472459"></a>

## FTmvMediaMp4MuxerFactory::GetFileExtension

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.cpp, строка 24 · function

```
FString FTmvMediaMp4MuxerFactory::GetFileExtension() const
```

Возвращает результат TEXT с аргументами "tmv". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("tmv")
```

<a id="sym-472460"></a>

## FTmvMediaMp4MuxerFactory::CreateMuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.cpp, строка 29 · function

```
TSharedPtr<ITmvMediaMuxer,ESPMode::ThreadSafe> FTmvMediaMp4MuxerFactory::CreateMuxer()
```

AST · строки 29–32

```
31 Возвращает MakeShared<UE::TmvMedia::FTmvMediaMp4Muxer, ESPMode::ThreadSafe>()
```

<a id="sym-472461"></a>

## FTmvMediaMp4MuxerFactory::~FTmvMediaMp4MuxerFactory

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 10 · prototype

```
FTmvMediaMp4MuxerFactory::~FTmvMediaMp4MuxerFactory()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472462"></a>

## FTmvMediaMp4MuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 13 · prototype

```
FName FTmvMediaMp4MuxerFactory::GetName() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472456)

Комментарий исходника

```
ITmvMediaMuxerFactory interface
```

<a id="sym-472463"></a>

## FTmvMediaMp4MuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 14 · prototype

```
FText FTmvMediaMp4MuxerFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472457)

<a id="sym-472464"></a>

## FTmvMediaMp4MuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 15 · prototype

```
TArray<FString> FTmvMediaMp4MuxerFactory::GetSupportedContainerFormats() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472458)

<a id="sym-472465"></a>

## FTmvMediaMp4MuxerFactory::GetFileExtension

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 16 · prototype

```
FString FTmvMediaMp4MuxerFactory::GetFileExtension() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472459)

<a id="sym-472466"></a>

## FTmvMediaMp4MuxerFactory::CreateMuxer

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4MuxerFactory.h, строка 17 · prototype

```
TSharedPtr<ITmvMediaMuxer,ESPMode::ThreadSafe> FTmvMediaMp4MuxerFactory::CreateMuxer()
```

[Разбор связанной реализации](symbols-0473.md#sym-472460)

<a id="sym-472467"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4UtilsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTmvMediaMp4Utils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-472468"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4UtilsModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogTmvMediaMp4Utils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-472469"></a>

## FTmvMediaMp4UtilsModule::StartupModule

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4UtilsModule.cpp, строка 17 · function

```
void FTmvMediaMp4UtilsModule::StartupModule()
```

AST · строки 17–24

```
19 Записывает в MuxerFactory значение MakeShared<FTmvMediaMp4MuxerFactory>()
20 Вызывает ITmvMediaModule::GetOrLoad().RegisterMuxerFactory(MuxerFactory)
22 Записывает в DemuxerFactory значение MakeShared<FTmvMediaMp4DemuxerFactory>()
23 Вызывает ITmvMediaModule::GetOrLoad().RegisterDemuxerFactory(DemuxerFactory)
```

<a id="sym-472470"></a>

## FTmvMediaMp4UtilsModule::ShutdownModule

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4UtilsModule.cpp, строка 26 · function

```
void FTmvMediaMp4UtilsModule::ShutdownModule()
```

AST · строки 26–35

```
28 Если (ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get())
30   Вызывает TmvMediaModule->UnregisterMuxerFactory(MuxerFactory)
31   Вызывает TmvMediaModule->UnregisterDemuxerFactory(DemuxerFactory)
33 Вызывает MuxerFactory.Reset()
34 Вызывает DemuxerFactory.Reset()
```

<a id="sym-472471"></a>

## IMPLEMENT_MODULE

Plugins/Media/TmvMedia/Source/TmvMediaMp4Utils/Private/TmvMediaMp4UtilsModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FTmvMediaMp4UtilsModule,TmvMediaMp4Utils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-472472"></a>

## FTmvSwizzleVS::FTmvSwizzleVS

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Internal/TmvStructuredBufferSwizzlingShader.h, строка 17 · prototype

```
FTmvSwizzleVS::FTmvSwizzleVS()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472473"></a>

## FTmvSwizzleVS::FTmvSwizzleVS

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Internal/TmvStructuredBufferSwizzlingShader.h, строка 18 · function

```
FTmvSwizzleVS::FTmvSwizzleVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 18–20

```
19 Инициализирует — : FGlobalShader(Initializer)
20 Пустое тело функции.
```

<a id="sym-472474"></a>

## FTmvStructuredBufferSwizzlePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Internal/TmvStructuredBufferSwizzlingShader.h, строка 42 · prototype

```
FTmvStructuredBufferSwizzlePS::SHADER_USE_PARAMETER_STRUCT(FTmvStructuredBufferSwizzlePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-472475"></a>

## FTmvTextureBufferSwizzlePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Internal/TmvTextureBufferSwizzlingShader.h, строка 16 · prototype

```
FTmvTextureBufferSwizzlePS::SHADER_USE_PARAMETER_STRUCT(FTmvTextureBufferSwizzlePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-472476"></a>

## FTmvTextureYuvConverterPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Internal/TmvTextureYuvConvertShader.h, строка 16 · prototype

```
FTmvTextureYuvConverterPS::SHADER_USE_PARAMETER_STRUCT(FTmvTextureYuvConverterPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-472477"></a>

## FTmvMediaShadersModule::StartupModule

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Private/TmvMediaShadersModule.cpp, строка 10 · function

```
void FTmvMediaShadersModule::StartupModule()
```

AST · строки 10–18

```
12 Объявляет — const TSharedPtr<IPlugin> TmvMediaPlugin = IPluginManager::Get().FindPlugin(TEXT("TmvMedia"));
13 Если (ensure(TmvMediaPlugin))
15   Объявляет — const FString PluginShaderDir = FPaths::Combine(TmvMediaPlugin->GetBaseDir(), TEXT("Shaders"));
16   Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/TmvMedia"), PluginShaderDir)
```

<a id="sym-472478"></a>

## IMPLEMENT_MODULE

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Private/TmvMediaShadersModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FTmvMediaShadersModule,TmvMediaShaders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-472479"></a>

## FTmvMediaShadersModule::StartupModule

Plugins/Media/TmvMedia/Source/TmvMediaShaders/Private/TmvMediaShadersModule.h, строка 14 · prototype

```
void FTmvMediaShadersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0473.md#sym-472477)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-472480"></a>

## UE::TmvMediaUtils::Encoder::GetTranscodeOutputFormat

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 31 · function

```
ETmvMediaTranscodeOutputFormat UE::TmvMediaUtils::Encoder::GetTranscodeOutputFormat(ETmvEncoderNodeOutputType InNodeOutputFormat)
```

AST · строки 31–41

```
33 Выбор ветви — switch (InNodeOutputFormat)
35   Ветка ETmvEncoderNodeOutputType::Apv1ImageSequence
36     Возвращает ETmvMediaTranscodeOutputFormat::FileSequence
37   Ветка ETmvEncoderNodeOutputType::TmvVideoFile
38   Ветка default
39     Возвращает ETmvMediaTranscodeOutputFormat::Container
```

<a id="sym-472481"></a>

## UE::TmvMediaUtils::Encoder::InitFrameMips

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 43 · function

```
bool UE::TmvMediaUtils::Encoder::InitFrameMips(FTmvMediaFrameMips & InFrameMips,TUniquePtr<FImagePixelData> && InMip0,bool bInGenerateMips)
```

AST · строки 43–86

```
45 Если (!InMip0.IsValid())
47   Возвращает false
50 Объявляет — FImageView Mip0View = InMip0->GetImageView();
52 Вызывает InFrameMips.MipBuffers.Reset()
53 Вызывает InFrameMips.MipBuffers.Add(MakeShared<FTmvMediaFrameMipPixelDataBuffer>(MoveTemp(InMip0), 0))
56 Если (bInGenerateMips && (Mip0View.SizeX > 1 || Mip0View.SizeY > 1))
58   Объявляет — FImageView PreviousMipView = Mip0View;
61   Объявляет — constexpr int32 MaxMips = 32;
63   Цикл с условием — while (InFrameMips.MipBuffers.Num() < MaxMips)
65     Объявляет — int32 MipSizeX = FMath::Max(PreviousMipView.SizeX/2, 1);
66     Объявляет — int32 MipSizeY = FMath::Max(PreviousMipView.SizeY/2, 1);
68     Объявляет — TSharedPtr<FImage> NewMip = MakeShared<FImage>(MipSizeX, MipSizeY, 1, Mip0View.Format, Mip0View.GammaSpace);
70     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TmvMediaTranscode::GenerateMip)
71     Вызывает FImageCore::ResizeImage(PreviousMipView, *NewMip)
73     Объявляет — int32 MipLevel = InFrameMips.MipBuffers.Num();
74     Вызывает InFrameMips.MipBuffers.Add(MakeShared<FTmvMediaFrameMipImageBuffer>(NewMip, MipLevel))
76     Записывает в PreviousMipView значение *NewMip
78     Если (MipSizeX == 1 && MipSizeY == 1)
80       Выходит из ближайшего цикла или switch — break;
85 Возвращает true
```

<a id="sym-472482"></a>

## UE::TmvMediaUtils::Encoder::GetStartTimeCode

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 89 · function

```
FTimecode UE::TmvMediaUtils::Encoder::GetStartTimeCode(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphGlobalOutputSettingNode * InOutputSetting)
```

AST · строки 89–100

```
93 Если (InOutputSetting->bOverride_CustomTimecodeStart)
95   Возвращает InOutputSetting->CustomTimecodeStart
99 Возвращает InTraversalContext->Time.RootTimeCode
```

<a id="sym-472483"></a>

## UMovieGraphTmvEncoderNode::UMovieGraphTmvEncoderNode

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 103 · function

```
UMovieGraphTmvEncoderNode::UMovieGraphTmvEncoderNode()
```

AST · строки 103–106

```
105 Записывает в FileNameFormat значение TEXT("{sequence_name}.{layer_name}")
```

<a id="sym-472484"></a>

## UMovieGraphTmvEncoderNode::GetNodeTitle

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 109 · function

```
FText UMovieGraphTmvEncoderNode::GetNodeTitle(const bool bGetDescriptive) const
```

AST · строки 109–113

```
111 Объявляет — static const FText NodeName = NSLOCTEXT("MovieGraphNodes", "NodeName_ApvTmv", "APV TMV");
112 Возвращает NodeName
```

<a id="sym-472485"></a>

## UMovieGraphTmvEncoderNode::GetMenuCategory

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 115 · function

```
FText UMovieGraphTmvEncoderNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "TmvEncoderNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает NSLOCTEXT("MovieGraphNodes", "TmvEncoderNode_Category", "Output Type")
```

<a id="sym-472486"></a>

## UMovieGraphTmvEncoderNode::GetKeywords

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 120 · function

```
FText UMovieGraphTmvEncoderNode::GetKeywords() const
```

AST · строки 120–124

```
122 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraphNodes", "TmvEncoderNode_Keywords", "tmv encoder apv exr movie video");
123 Возвращает Keywords
```

<a id="sym-472487"></a>

## UMovieGraphTmvEncoderNode::GetNodeTitleColor

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 126 · function

```
FLinearColor UMovieGraphTmvEncoderNode::GetNodeTitleColor() const
```

AST · строки 126–130

```
128 Объявляет — static const FLinearColor NodeColor = FLinearColor(0.047f, 0.654f, 0.537f);
129 Возвращает NodeColor
```

<a id="sym-472488"></a>

## UMovieGraphTmvEncoderNode::GetIconAndTint

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 132 · function

```
FSlateIcon UMovieGraphTmvEncoderNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 132–138

```
134 Объявляет — static const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Cinematics");
136 Записывает в OutColor значение FLinearColor::White
137 Возвращает Icon
```

<a id="sym-472489"></a>

## UMovieGraphTmvEncoderNode::CanEditChange

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 140 · function

```
bool UMovieGraphTmvEncoderNode::CanEditChange(const FProperty * InProperty) const
```

AST · строки 140–157

```
142 Если (!Super::CanEditChange(InProperty))
144   Возвращает false
148 Объявляет — const FName PropertyName = InProperty ? InProperty->GetFName() : NAME_None;
149 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMovieGraphTmvEncoderNode, DestinationColorSpace) || PropertyName == GET_MEMBER_NAME_CHECKED(UMovieGraphTmvEncoderNode, DestinationEncoding) || PropertyName == GET_MEMBER_NAME_CHECKED(UMovieGraphTmvEncoderNode, ReferenceWhite))
153   Возвращает !IsOcioEnabledEditor()
156 Возвращает true
```

<a id="sym-472490"></a>

## UMovieGraphTmvEncoderNode::PostEditChangeProperty

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 159 · function

```
void UMovieGraphTmvEncoderNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 159–197

```
161 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
163 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMovieGraphTmvEncoderNode, OutputType))
165   Объявляет — static const FString FrameNumberToken = TEXT("{frame_number}");
167   Если (OutputType == ETmvEncoderNodeOutputType::TmvVideoFile)
170     Объявляет — const int32 TokenIndex = FileNameFormat.Find(FrameNumberToken);
171     Если (TokenIndex != INDEX_NONE)
173       Объявляет — int32 RemoveStart = TokenIndex;
175       Если (RemoveStart > 0)
177         Объявляет — const TCHAR PrecedingChar = FileNameFormat[RemoveStart - 1];
178         Если (PrecedingChar == TEXT('.') || PrecedingChar == TEXT('-') || PrecedingChar == TEXT('_'))
180           Операция — RemoveStart--
183       Вызывает FileNameFormat.RemoveAt(RemoveStart, TokenIndex - RemoveStart + FrameNumberToken.Len())
186   Иначе
189     Если (!FileNameFormat.Contains(FrameNumberToken))
191       Обновляет FileNameFormat операцией += с TEXT(".{frame_number}")
195   Вызывает OnNodeChangedDelegate.Broadcast(this)
```

<a id="sym-472491"></a>

## UMovieGraphTmvEncoderNode::Initialize_GameThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 200 · function

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphTmvEncoderNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

AST · строки 200–309

```
202 Объявляет — bool bIncludeCDOs = true;
203 Объявляет — constexpr bool bExactMatch = true;
204 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSetting = InInitializationContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
207 Записывает в bIncludeCDOs значение false
208 Объявляет — const UMovieGraphTmvEncoderNode* EvaluatedNode = Cast<UMovieGraphTmvEncoderNode>( InInitializationContext.EvaluatedConfig->GetSettingForBranch(GetClass(), FName(InInitializationContext.PassData->Key.RootBranchName), bIncludeCDOs, bExactMatch));
210 Вызывает checkf(EvaluatedNode, TEXT("TMV Encoder node could not be found in the graph in branch [%s]."), *InInitializationContext.PassData->Key.RootBranchName.ToString())
212 Объявляет — const FFrameRate SourceFrameRate = InInitializationContext.Pipeline->GetDataSourceInstance()->GetDisplayRate();
213 Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, SourceFrameRate);
215 Объявляет — TUniquePtr<FTmvCodecWriter> NewWriter = MakeUnique<FTmvCodecWriter>();
217 Объявляет — FTmvMediaTranscodeJobSettings JobSettings;
219 Записывает в JobSettings.OutputPath.Path значение FPaths::GetPath(InInitializationContext.FileName)
221 Если (EvaluatedNode->OutputType == ETmvEncoderNodeOutputType::Apv1ImageSequence)
226   Объявляет — const TMap<FString, FString> FormatOverrides = { {TEXT("camera_name"), InInitializationContext.PassData->Key.CameraName}, {TEXT("render_pass"), InInitializationContext.PassData->Key.RendererName}, {TEXT("frame_number"), TEXT("{frame_number}")}, {TEXT("frame_number_rel"), TEXT("{frame_number}")}, {TEXT("frame_number_shot"), TEXT("{frame_number}")}, {TEXT("frame_number_shot_rel"), TEXT("{frame_number}")}, };
235   Объявляет — FMovieGraphFilenameResolveParams ResolveParams = FMovieGraphFilenameResolveParams::MakeResolveParams( InInitializationContext.PassData->Key, InInitializationContext.Pipeline, InInitializationContext.EvaluatedConfig, *InInitializationContext.TraversalContext, FormatOverrides);
238   Записывает в ResolveParams.FileNameOverride значение EvaluatedNode->FileNameFormat
240   Объявляет — FMovieGraphResolveArgs ResolveArgs;
241   Записывает в JobSettings.OutputBaseName значение UMovieGraphBlueprintLibrary::ResolveFormatArguments(EvaluatedNode->FileNameFormat, ResolveParams, ResolveArgs)
243 Иначе
245   Записывает в JobSettings.OutputBaseName значение FPaths::GetBaseFilename(InInitializationContext.FileName)
248 Записывает в JobSettings.ZeroPadFrameNumbers значение OutputSetting->ZeroPadFrameNumbers
249 Записывает в JobSettings.FrameRate значение EffectiveFrameRate
250 Записывает в JobSettings.bEnableMipMapping значение EvaluatedNode->bEnableMipMapping
251 Записывает в JobSettings.OutputFormat значение UE::TmvMediaUtils::Encoder::GetTranscodeOutputFormat(EvaluatedNode->OutputType)
253 Если (EvaluatedNode->OutputType == ETmvEncoderNodeOutputType::TmvVideoFile)
255   Записывает в JobSettings.Muxer.Name значение TEXT("Tmv")
256   Объявляет — static const FTimecode TimeCodeZero = FTimecode();
257   Объявляет — const FTimecode StartTimeCode = UE::TmvMediaUtils::Encoder::GetStartTimeCode(InInitializationContext.TraversalContext, OutputSetting);
258   Если (StartTimeCode != TimeCodeZero)
260     Записывает в JobSettings.bEnableStartTimecodeOverride значение true
261     Записывает в JobSettings.StartTimecodeOverride значение StartTimeCode
266 Объявляет — TInstancedStruct<FTmvMediaEncoderOptions> ApvOptions;
267 Вызывает ApvOptions.InitializeAs<FApvMediaTmvEncoderOptions>()
268 Объявляет — FApvMediaTmvEncoderOptions& Options = ApvOptions.GetMutable<FApvMediaTmvEncoderOptions>();
269 Записывает в Options.TileSize значение EvaluatedNode->TileSize
270 Записывает в Options.Profile значение EvaluatedNode->Profile
271 Записывает в Options.Band значение EvaluatedNode->Band
272 Записывает в Options.Preset значение EvaluatedNode->Preset
273 Записывает в Options.NumThreads значение EvaluatedNode->NumThreads
275 Записывает в Options.bEnableColorManagement значение true
277 Записывает в Options.DestinationColorSpace значение !EvaluatedNode->IsOcioEnabledRuntime() ? EvaluatedNode->DestinationColorSpace : ETextureColorSpace::TCS_None
278 Записывает в Options.DestinationEncoding значение !EvaluatedNode->IsOcioEnabledRuntime() ? EvaluatedNode->DestinationEncoding : ETmvMediaEncoderEncoding::None
279 Записывает в Options.ReferenceWhite значение !EvaluatedNode->IsOcioEnabledRuntime() ? EvaluatedNode->ReferenceWhite : ETmvMediaEncoderReferenceWhite::None
280 Записывает в Options.YuvMatrix значение EvaluatedNode->YuvMatrix
281 Записывает в Options.YuvMatrixRange значение EvaluatedNode->YuvMatrixRange
285 Объявляет — FTmvMediaTranscodeListItem JobItem;
286 Записывает в JobItem.Name значение TEXT("MovieGraphTmvEncoder")
287 Записывает в JobItem.Settings значение MoveTemp(JobSettings)
288 Записывает в JobItem.EncoderOptions значение MoveTemp(ApvOptions)
290 Вызывает NewWriter->TranscodeJob.Reset( FTmvMediaTranscodeJobBuilder(JobItem) .WithFrameProducerClass(UTmvMediaFrameProducer::StaticClass()) .OnPostBuild(FOnTranscodeJobBuilt::CreateLambda([EffectiveFrameRate](UTmvMediaTranscodeJob* InJob) { if (UTmvMediaFrameProducer* FrameProducer = InJob->GetStage<UTmvMediaFrameProducer>()) { FTmvMediaFrameProducerTrackInfo TrackInfo; TrackInfo.FrameRate = EffectiveFrameRate; FrameProducer->SetVideoTrackInfo(TrackInfo); } })) .Build())
304 Вызывает NewWriter->TranscodeJob->Start(FApp::GetCurrentTime())
306 Записывает в CachedPipeline значение InInitializationContext.Pipeline
308 Возвращает NewWriter
```

<a id="sym-472492"></a>

## UMovieGraphTmvEncoderNode::Initialize_GameThread::__anon01e72e430102

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 294 · function

```
UMovieGraphTmvEncoderNode::Initialize_GameThread::__anon01e72e430102(UTmvMediaTranscodeJob* InJob)
```

Лямбда AST · строки 294–301

```
293 Захват лямбды — [EffectiveFrameRate]
295 Если (UTmvMediaFrameProducer* FrameProducer = InJob->GetStage<UTmvMediaFrameProducer>())
297   Объявляет — FTmvMediaFrameProducerTrackInfo TrackInfo;
298   Записывает в TrackInfo.FrameRate значение EffectiveFrameRate
299   Вызывает FrameProducer->SetVideoTrackInfo(TrackInfo)
```

<a id="sym-472493"></a>

## UMovieGraphTmvEncoderNode::Initialize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 311 · function

```
bool UMovieGraphTmvEncoderNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 311–314

```
313 Возвращает true
```

<a id="sym-472494"></a>

## UMovieGraphTmvEncoderNode::WriteFrame_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 316 · function

```
void UMovieGraphTmvEncoderNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

AST · строки 316–397

```
318 Объявляет — FTmvCodecWriter* CodecWriter = static_cast<FTmvCodecWriter*>(InWriter);
319 Если (!CodecWriter->TranscodeJob)
321   Завершает вызов без значения
324 Объявляет — bool bIncludeCDOs = false;
325 Объявляет — constexpr bool bExactMatch = true;
326 Объявляет — const UMovieGraphTmvEncoderNode* EvaluatedNode = Cast<UMovieGraphTmvEncoderNode>( InEvaluatedConfig->GetSettingForBranch(GetClass(), FName(InBranchName), bIncludeCDOs, bExactMatch));
328 Вызывает checkf(EvaluatedNode, TEXT("TMV Encoder node could not be found in the graph in branch [%s]."), *InBranchName)
330 Записывает в bIncludeCDOs значение true
331 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
334 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* GraphPayload = InPixelData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
336 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
339 Ветка препроцессора — #if WITH_OCIO
340   Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(GraphPayload, CachedPipeline.Get(), InEvaluatedConfig, EvaluatedNode->OCIOConfiguration, EvaluatedNode->OCIOContext, PixelPreProcessors))
342     Вызывает PixelPreProcessors.Pop()(InPixelData)
347 Объявляет — constexpr int32 TargetBitDepth = 16;
348 Объявляет — constexpr bool bConvertToSrgb = false;
349 Объявляет — TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, TargetBitDepth, nullptr, bConvertToSrgb);
352 Перебор — for (const FMovieGraphPassData& CompositePass : InCompositePasses)
356   Выбор ветви — switch (QuantizedPixelData->GetType())
358     Ветка EImagePixelType::Color
359       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.Value->MoveImageDataToNew()))
360       Выходит из ближайшего цикла или switch — break;
361     Ветка EImagePixelType::Float16
362       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.Value->MoveImageDataToNew()))
363       Выходит из ближайшего цикла или switch — break;
364     Ветка EImagePixelType::Float32
365       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.Value->MoveImageDataToNew()))
366       Выходит из ближайшего цикла или switch — break;
371 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
372 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
375   Вызывает PreProcessor(PixelData)
378 Если (UTmvMediaFrameConverter* FrameConverter = CodecWriter->TranscodeJob->GetStage<UTmvMediaFrameConverter>())
380   Объявляет — TUniquePtr<FTmvMediaFrameMips> FrameMips = MakeUnique<FTmvMediaFrameMips>();
382   Записывает в FrameMips->TimeInfo.FrameIndex значение 0
383   Записывает в FrameMips->TimeInfo.FrameIndexNoOffset значение 0
385   Если (const UE::MovieGraph::FMovieGraphSampleState* Payload = InPixelData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>())
387     Записывает в FrameMips->TimeInfo.FrameIndex значение Payload->TraversalContext.Time.RootFrameNumber.Value
388     Записывает в FrameMips->TimeInfo.FrameIndexNoOffset значение Payload->TraversalContext.Time.OutputFrameNumber
391   Записывает в FrameMips->TimeInfo.FrameDuration значение FTimespan::FromSeconds(CodecWriter->TranscodeJob->Settings.FrameRate.AsInterval())
392   Записывает в FrameMips->TimeInfo.FrameTime значение FrameMips->TimeInfo.FrameDuration * FrameMips->TimeInfo.FrameIndex
394   Вызывает UE::TmvMediaUtils::Encoder::InitFrameMips(*FrameMips, MoveTemp(QuantizedPixelData), CodecWriter->TranscodeJob->Settings.bEnableMipMapping)
395   Вызывает FrameConverter->ReceiveMips(CodecWriter->TranscodeJob.Get(), MoveTemp(FrameMips))
```

<a id="sym-472495"></a>

## UMovieGraphTmvEncoderNode::BeginFinalize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 399 · function

```
void UMovieGraphTmvEncoderNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 399–406

```
401 Объявляет — const FTmvCodecWriter* CodecWriter = static_cast<FTmvCodecWriter*>(InWriter);
402 Если (CodecWriter && CodecWriter->TranscodeJob)
404   Вызывает CodecWriter->TranscodeJob->RequestStop(FApp::GetCurrentTime(), ETmvMediaTranscodeJobStopReason::Completed)
```

<a id="sym-472496"></a>

## UMovieGraphTmvEncoderNode::Finalize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 408 · function

```
void UMovieGraphTmvEncoderNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 408–416

```
410 Объявляет — FTmvCodecWriter* CodecWriter = static_cast<FTmvCodecWriter*>(InWriter);
411 Если (CodecWriter && CodecWriter->TranscodeJob)
413   Вызывает CodecWriter->TranscodeJob->Discard(FApp::GetCurrentTime())
414   Вызывает CodecWriter->TranscodeJob.Reset()
```

<a id="sym-472497"></a>

## UMovieGraphTmvEncoderNode::GetFilenameExtension

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 418 · function

```
const TCHAR * UMovieGraphTmvEncoderNode::GetFilenameExtension() const
```

AST · строки 418–425

```
420 Если (OutputType == ETmvEncoderNodeOutputType::TmvVideoFile)
422   Возвращает TEXT("tmv")
424 Возвращает TEXT("apv1")
```

<a id="sym-472498"></a>

## UMovieGraphTmvEncoderNode::IsAudioSupported

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 427 · function

```
bool UMovieGraphTmvEncoderNode::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 427–431

```
430 Возвращает false
```

<a id="sym-472499"></a>

## UMovieGraphTmvEncoderNode::UpdateTelemetry

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 433 · function

```
void UMovieGraphTmvEncoderNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 433–438

```
435 Объявляет — const ETmvMediaTranscodeOutputFormat TranscodeOutputFormat = UE::TmvMediaUtils::Encoder::GetTranscodeOutputFormat(OutputType);
436 Обновляет InTelemetry->bUsesTmvMovie операцией |= с (TranscodeOutputFormat == ETmvMediaTranscodeOutputFormat::Container)
437 Обновляет InTelemetry->bUsesTmvImageSequence операцией |= с (TranscodeOutputFormat == ETmvMediaTranscodeOutputFormat::FileSequence)
```

<a id="sym-472500"></a>

## UMovieGraphTmvEncoderNode::InjectNodesPostEvaluation

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 440 · function

```
void UMovieGraphTmvEncoderNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

AST · строки 440–460

```
442 Если (bEnableBurnIn)
444   Объявляет — UMovieGraphOutputBurnInNode* BurnInNode = NewObject<UMovieGraphOutputBurnInNode>(InEvaluatedConfig);
445   Записывает в BurnInNode->bOverride_OutputName значение true
446   Записывает в BurnInNode->bOverride_FileNameFormat значение true
447   Записывает в BurnInNode->bOverride_OutputRestriction значение true
448   Записывает в BurnInNode->bOverride_LayerNameFormat значение true
449   Записывает в BurnInNode->bOverride_BurnInClass значение true
450   Записывает в BurnInNode->bOverride_bCompositeOntoFinalImage значение true
451   Записывает в BurnInNode->OutputName значение TEXT("TMV")
452   Записывает в BurnInNode->FileNameFormat значение BurnInFileNameFormat
453   Записывает в BurnInNode->OutputRestriction значение FSoftClassPath(GetClass())
454   Записывает в BurnInNode->LayerNameFormat значение TEXT("")
455   Записывает в BurnInNode->BurnInClass значение BurnInClass
456   Записывает в BurnInNode->bCompositeOntoFinalImage значение bCompositeOntoFinalImage
458   Вызывает OutInjectedNodes.Add(BurnInNode)
```

<a id="sym-472501"></a>

## UMovieGraphTmvEncoderNode::IsOcioEnabledRuntime

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 462 · function

```
bool UMovieGraphTmvEncoderNode::IsOcioEnabledRuntime() const
```

AST · строки 462–465

```
464 Возвращает OCIOConfiguration.bIsEnabled
```

<a id="sym-472502"></a>

## UMovieGraphTmvEncoderNode::IsOcioEnabledEditor

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.cpp, строка 468 · function

```
bool UMovieGraphTmvEncoderNode::IsOcioEnabledEditor() const
```

AST · строки 468–486

```
472 Если (const UMovieGraphPin* Pin = GetInputPin(GET_MEMBER_NAME_CHECKED(UMovieGraphTmvEncoderNode, OCIOConfiguration)))
474   Если (Pin->IsConnected())
476     Возвращает false
480 Если (bOverride_OCIOConfiguration)
482   Возвращает OCIOConfiguration.bIsEnabled
485 Возвращает false
```

<a id="sym-472503"></a>

## UMovieGraphTmvEncoderNode::UMovieGraphTmvEncoderNode

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 36 · prototype

```
UMovieGraphTmvEncoderNode::UMovieGraphTmvEncoderNode()
```

[Разбор связанной реализации](symbols-0473.md#sym-472483)

<a id="sym-472504"></a>

## UMovieGraphTmvEncoderNode::GetNodeTitle

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 39 · prototype

```
FText UMovieGraphTmvEncoderNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472484)

<a id="sym-472505"></a>

## UMovieGraphTmvEncoderNode::GetMenuCategory

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 40 · prototype

```
FText UMovieGraphTmvEncoderNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472485)

<a id="sym-472506"></a>

## UMovieGraphTmvEncoderNode::GetKeywords

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 41 · prototype

```
FText UMovieGraphTmvEncoderNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472486)

<a id="sym-472507"></a>

## UMovieGraphTmvEncoderNode::GetNodeTitleColor

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 42 · prototype

```
FLinearColor UMovieGraphTmvEncoderNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472487)

<a id="sym-472508"></a>

## UMovieGraphTmvEncoderNode::GetIconAndTint

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 43 · prototype

```
FSlateIcon UMovieGraphTmvEncoderNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472488)

<a id="sym-472509"></a>

## UMovieGraphTmvEncoderNode::CanEditChange

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 46 · prototype

```
bool UMovieGraphTmvEncoderNode::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472489)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-472510"></a>

## UMovieGraphTmvEncoderNode::PostEditChangeProperty

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 47 · prototype

```
void UMovieGraphTmvEncoderNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0473.md#sym-472490)

<a id="sym-472511"></a>

## UMovieGraphTmvEncoderNode::Initialize_GameThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 53 · prototype

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphTmvEncoderNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

[Разбор связанной реализации](symbols-0473.md#sym-472491)

Комментарий исходника

```
~ Begin UMovieGraphVideoOutputNode
```

<a id="sym-472512"></a>

## UMovieGraphTmvEncoderNode::Initialize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 54 · prototype

```
bool UMovieGraphTmvEncoderNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0473.md#sym-472493)

<a id="sym-472513"></a>

## UMovieGraphTmvEncoderNode::WriteFrame_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 55 · prototype

```
void UMovieGraphTmvEncoderNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0473.md#sym-472494)

<a id="sym-472514"></a>

## UMovieGraphTmvEncoderNode::BeginFinalize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 56 · prototype

```
void UMovieGraphTmvEncoderNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0473.md#sym-472495)

<a id="sym-472515"></a>

## UMovieGraphTmvEncoderNode::Finalize_EncodeThread

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 57 · prototype

```
void UMovieGraphTmvEncoderNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0473.md#sym-472496)

<a id="sym-472516"></a>

## UMovieGraphTmvEncoderNode::GetFilenameExtension

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 58 · prototype

```
const TCHAR * UMovieGraphTmvEncoderNode::GetFilenameExtension() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472497)

<a id="sym-472517"></a>

## UMovieGraphTmvEncoderNode::IsAudioSupported

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 59 · prototype

```
bool UMovieGraphTmvEncoderNode::IsAudioSupported() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472498)

<a id="sym-472518"></a>

## UMovieGraphTmvEncoderNode::UpdateTelemetry

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 64 · prototype

```
void UMovieGraphTmvEncoderNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472499)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode
```

<a id="sym-472519"></a>

## UMovieGraphTmvEncoderNode::InjectNodesPostEvaluation

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 68 · prototype

```
void UMovieGraphTmvEncoderNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0473.md#sym-472500)

Комментарий исходника

```
~ Begin IMovieGraphEvaluationNodeInjector
```

<a id="sym-472520"></a>

## UMovieGraphTmvEncoderNode::IsOcioEnabledRuntime

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 75 · prototype

```
bool UMovieGraphTmvEncoderNode::IsOcioEnabledRuntime() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472501)

Комментарий исходника

```
Returns true if the OCIO configuration is enabled in the runtime (evaluated) context.
```

<a id="sym-472521"></a>

## UMovieGraphTmvEncoderNode::IsOcioEnabledEditor

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/Graph/MovieGraphTmvEncoderNode.h, строка 81 · prototype

```
bool UMovieGraphTmvEncoderNode::IsOcioEnabledEditor() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472502)

Комментарий исходника

```
Returns true if the OCIO configuration is enabled in the editor context (i.e. called on the edited node, not evaluated).
```

<a id="sym-472522"></a>

## FMovieRenderPipelineTmvEncoderModule::StartupModule

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/MovieRenderPipelineTmvEncoderModule.cpp, строка 9 · prototype

```
void FMovieRenderPipelineTmvEncoderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0473.md#sym-472524)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-472523"></a>

## FMovieRenderPipelineTmvEncoderModule::ShutdownModule

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/MovieRenderPipelineTmvEncoderModule.cpp, строка 10 · prototype

```
void FMovieRenderPipelineTmvEncoderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0473.md#sym-472525)

<a id="sym-472524"></a>

## FMovieRenderPipelineTmvEncoderModule::StartupModule

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/MovieRenderPipelineTmvEncoderModule.cpp, строка 14 · function

```
void FMovieRenderPipelineTmvEncoderModule::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-472525"></a>

## FMovieRenderPipelineTmvEncoderModule::ShutdownModule

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/MovieRenderPipelineTmvEncoderModule.cpp, строка 18 · function

```
void FMovieRenderPipelineTmvEncoderModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-472526"></a>

## UE::TmvMediaUtils::GetPixelDataPointer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 12 · function

```
void * UE::TmvMediaUtils::GetPixelDataPointer(const FImagePixelData & InImage)
```

AST · строки 12–21

```
14 Объявляет — const void* Data = nullptr;
15 Объявляет — int64 DataSize;
16 Если (InImage.GetRawData(Data, DataSize))
18   Возвращает const_cast<void*>(Data)
20 Возвращает nullptr
```

<a id="sym-472527"></a>

## FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 24 · prototype

```
FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472528"></a>

## FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 26 · function

```
FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer(TUniquePtr<FImagePixelData> && InImage,int32 InMipLevel)
```

AST · строки 26–35

```
28 Если (InImage)
30   Объявляет — FImageView ImageView = InImage->GetImageView();
31   Записывает в AllocatedBufferSize значение ImageView.GetImageSizeBytes()
32   Вызывает UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo(InMipLevel, ImageView, MipInfo)
33   Вызывает PlaneImages.Add(MoveTemp(InImage))
```

<a id="sym-472529"></a>

## FTmvMediaFrameMipPixelDataBuffer::~FTmvMediaFrameMipPixelDataBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 37 · prototype

```
FTmvMediaFrameMipPixelDataBuffer::~FTmvMediaFrameMipPixelDataBuffer()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-472530"></a>

## FTmvMediaFrameMipPixelDataBuffer::RequestAllocation

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 39 · function

```
bool FTmvMediaFrameMipPixelDataBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 39–44

```
42 Вызывает ensureMsgf(false, TEXT("FTmvMediaFrameMipPixelDataBuffer::RequestAllocation is not implemented."))
43 Возвращает false
```

<a id="sym-472531"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetMappedBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 46 · function

```
void * FTmvMediaFrameMipPixelDataBuffer::GetMappedBuffer()
```

AST · строки 46–55

```
50 Если (PlaneImages.Num() == 1 && PlaneImages.IsValidIndex(0) && PlaneImages[0])
52   Возвращает UE::TmvMediaUtils::GetPixelDataPointer(*PlaneImages[0])
54 Возвращает nullptr
```

<a id="sym-472532"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 57 · function

```
void * FTmvMediaFrameMipPixelDataBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

AST · строки 57–66

```
60 Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
61 Если (PlaneImages.IsValidIndex(PlaneIndex) && PlaneImages[PlaneIndex])
63   Возвращает UE::TmvMediaUtils::GetPixelDataPointer(*PlaneImages[PlaneIndex])
65 Возвращает nullptr
```

<a id="sym-472533"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetShaderResourceView

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.cpp, строка 68 · function

```
FShaderResourceViewRHIRef FTmvMediaFrameMipPixelDataBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–71

```
70 Возвращает nullptr
```

<a id="sym-472534"></a>

## FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 17 · prototype

```
FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer()
```

[Разбор связанной реализации](symbols-0473.md#sym-472527)

Комментарий исходника

```
Constructor
```

<a id="sym-472535"></a>

## FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 20 · prototype

```
FTmvMediaFrameMipPixelDataBuffer::FTmvMediaFrameMipPixelDataBuffer(TUniquePtr<FImagePixelData> && InImage,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-0473.md#sym-472528)

Комментарий исходника

```
Construct from an existing image, using the image as backing buffer.
```

<a id="sym-472536"></a>

## FTmvMediaFrameMipPixelDataBuffer::RequestAllocation

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 26 · prototype

```
bool FTmvMediaFrameMipPixelDataBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0473.md#sym-472530)

Комментарий исходника

```
~ Begin FTmvMediaFrameMipBuffer
```

<a id="sym-472537"></a>

## FTmvMediaFrameMipPixelDataBuffer::WaitAllocation

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 27 · function

```
void FTmvMediaFrameMipPixelDataBuffer::WaitAllocation()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-472538"></a>

## FTmvMediaFrameMipPixelDataBuffer::TryUpdateMipInfo

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 28 · function

```
bool FTmvMediaFrameMipPixelDataBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-472539"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetMappedBuffer

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 29 · prototype

```
void * FTmvMediaFrameMipPixelDataBuffer::GetMappedBuffer()
```

[Разбор связанной реализации](symbols-0473.md#sym-472531)

<a id="sym-472540"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 30 · prototype

```
void * FTmvMediaFrameMipPixelDataBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0473.md#sym-472532)

<a id="sym-472541"></a>

## FTmvMediaFrameMipPixelDataBuffer::GetShaderResourceView

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 31 · prototype

```
FShaderResourceViewRHIRef FTmvMediaFrameMipPixelDataBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472533)

<a id="sym-472542"></a>

## FTmvMediaFrameMipPixelDataBuffer::CopyTileRegions

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 32 · function

```
void FTmvMediaFrameMipPixelDataBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-472543"></a>

## FTmvMediaFrameMipPixelDataBuffer::IsValidForRendering

Plugins/Media/TmvMediaUtils/Source/MovieRenderPipelineTmvEncoder/Private/SampleConverter/TmvMediaFrameMipPixelDataBuffer.h, строка 33 · function

```
bool FTmvMediaFrameMipPixelDataBuffer::IsValidForRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-472544"></a>

## FVideoDecoderOutputVPxElectra::~FVideoDecoderOutputVPxElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 66 · function

```
FVideoDecoderOutputVPxElectra::~FVideoDecoderOutputVPxElectra()
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-472545"></a>

## FVideoDecoderOutputVPxElectra::GetPTS

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 69 · function

```
FTimespan FVideoDecoderOutputVPxElectra::GetPTS() const
```

AST · строки 69–70

```
70 Возвращает PTS
```

<a id="sym-472546"></a>

## FVideoDecoderOutputVPxElectra::GetUserValue

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 71 · function

```
uint64 FVideoDecoderOutputVPxElectra::GetUserValue() const
```

AST · строки 71–72

```
72 Возвращает UserValue
```

<a id="sym-472547"></a>

## FVideoDecoderOutputVPxElectra::GetOutputType

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 74 · function

```
EOutputType FVideoDecoderOutputVPxElectra::GetOutputType() const
```

AST · строки 74–75

```
75 Возвращает EOutputType::Output
```

<a id="sym-472548"></a>

## FVideoDecoderOutputVPxElectra::GetWidth

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 76 · function

```
int32 FVideoDecoderOutputVPxElectra::GetWidth() const
```

AST · строки 76–77

```
77 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-472549"></a>

## FVideoDecoderOutputVPxElectra::GetHeight

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 78 · function

```
int32 FVideoDecoderOutputVPxElectra::GetHeight() const
```

AST · строки 78–79

```
79 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-472550"></a>

## FVideoDecoderOutputVPxElectra::GetDecodedWidth

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 80 · function

```
int32 FVideoDecoderOutputVPxElectra::GetDecodedWidth() const
```

AST · строки 80–81

```
81 Возвращает DecodedWidth
```

<a id="sym-472551"></a>

## FVideoDecoderOutputVPxElectra::GetDecodedHeight

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 82 · function

```
int32 FVideoDecoderOutputVPxElectra::GetDecodedHeight() const
```

AST · строки 82–83

```
83 Возвращает DecodedHeight
```

<a id="sym-472552"></a>

## FVideoDecoderOutputVPxElectra::GetCropValues

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 84 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputVPxElectra::GetCropValues() const
```

AST · строки 84–85

```
85 Возвращает Crop
```

<a id="sym-472553"></a>

## FVideoDecoderOutputVPxElectra::GetAspectRatioW

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 86 · function

```
int32 FVideoDecoderOutputVPxElectra::GetAspectRatioW() const
```

AST · строки 86–87

```
87 Возвращает AspectW
```

<a id="sym-472554"></a>

## FVideoDecoderOutputVPxElectra::GetAspectRatioH

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 88 · function

```
int32 FVideoDecoderOutputVPxElectra::GetAspectRatioH() const
```

AST · строки 88–89

```
89 Возвращает AspectH
```

<a id="sym-472555"></a>

## FVideoDecoderOutputVPxElectra::GetFrameRateNumerator

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 90 · function

```
int32 FVideoDecoderOutputVPxElectra::GetFrameRateNumerator() const
```

AST · строки 90–91

```
91 Возвращает FrameRateN
```

<a id="sym-472556"></a>

## FVideoDecoderOutputVPxElectra::GetFrameRateDenominator

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 92 · function

```
int32 FVideoDecoderOutputVPxElectra::GetFrameRateDenominator() const
```

AST · строки 92–93

```
93 Возвращает FrameRateD
```

<a id="sym-472557"></a>

## FVideoDecoderOutputVPxElectra::GetNumberOfBits

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 94 · function

```
int32 FVideoDecoderOutputVPxElectra::GetNumberOfBits() const
```

AST · строки 94–95

```
95 Возвращает NumBits
```

<a id="sym-472558"></a>

## FVideoDecoderOutputVPxElectra::GetExtraValues

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 96 · function

```
void FVideoDecoderOutputVPxElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–97

```
97 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-472559"></a>

## FVideoDecoderOutputVPxElectra::GetPlatformOutputHandle

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 98 · function

```
void * FVideoDecoderOutputVPxElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 98–105

```
100 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
102   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputVPxElectra*>(this))
104 Возвращает nullptr
```

<a id="sym-472560"></a>

## FVideoDecoderOutputVPxElectra::CopyPlatformImage

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 106 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputVPxElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 106–107

```
107 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-472561"></a>

## FVideoDecoderOutputVPxElectra::GetCodec4CC

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 110 · function

```
uint32 FVideoDecoderOutputVPxElectra::GetCodec4CC() const
```

AST · строки 110–111

```
111 Возвращает Codec4CC
```

<a id="sym-472562"></a>

## FVideoDecoderOutputVPxElectra::GetNumberOfBuffers

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 112 · function

```
int32 FVideoDecoderOutputVPxElectra::GetNumberOfBuffers() const
```

AST · строки 112–115

```
114 Возвращает NumBuffers
```

<a id="sym-472563"></a>

## FVideoDecoderOutputVPxElectra::GetBufferDataByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 116 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputVPxElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 116–123

```
118 Если (InBufferIndex == 0)
120   Возвращает ColorBuffer
122 Возвращает nullptr
```

<a id="sym-472564"></a>

## FVideoDecoderOutputVPxElectra::GetBufferTextureByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 124 · function

```
void * FVideoDecoderOutputVPxElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 124–133

```
126 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
127   Если (InBufferIndex == 0)
129     Возвращает GPUBuffer.Resource.GetReference()
132 Возвращает nullptr
```

<a id="sym-472565"></a>

## FVideoDecoderOutputVPxElectra::GetBufferTextureSyncByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 134 · function

```
bool FVideoDecoderOutputVPxElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 134–144

```
136 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
137   Если (InBufferIndex == 0)
139     Записывает в SyncObject значение { GPUBuffer.Fence.GetReference(), GPUBuffer.FenceValue }
140     Возвращает true
143 Возвращает false
```

<a id="sym-472566"></a>

## FVideoDecoderOutputVPxElectra::GetBufferFormatByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 145 · function

```
EPixelFormat FVideoDecoderOutputVPxElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 145–152

```
147 Если (InBufferIndex == 0)
149   Возвращает ColorBufferFormat
151 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-472567"></a>

## FVideoDecoderOutputVPxElectra::GetBufferEncodingByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 153 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputVPxElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 153–160

```
155 Если (InBufferIndex == 0)
157   Возвращает ColorBufferEncoding
159 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-472568"></a>

## FVideoDecoderOutputVPxElectra::GetBufferPitchByIndex

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 161 · function

```
int32 FVideoDecoderOutputVPxElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 161–168

```
163 Если (InBufferIndex == 0)
165   Возвращает ColorPitch
167 Возвращает 0
```

<a id="sym-472569"></a>

## FVideoDecoderVPxElectra::GetConfigurationOptions

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 201 · function

```
void FVideoDecoderVPxElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 201–205

```
203 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
204 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
```

<a id="sym-472570"></a>

## FVideoDecoderVPxElectra::FVideoDecoderVPxElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 207 · prototype

```
FVideoDecoderVPxElectra::FVideoDecoderVPxElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472610)

<a id="sym-472571"></a>

## FVideoDecoderVPxElectra::~FVideoDecoderVPxElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 208 · prototype

```
FVideoDecoderVPxElectra::~FVideoDecoderVPxElectra()
```

[Разбор связанной реализации](symbols-0473.md#sym-472611)

<a id="sym-472572"></a>

## FVideoDecoderVPxElectra::GetType

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 210 · function

```
IElectraDecoder::EType FVideoDecoderVPxElectra::GetType() const
```

AST · строки 210–211

```
211 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-472573"></a>

## FVideoDecoderVPxElectra::GetFeatures

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 213 · prototype

```
void FVideoDecoderVPxElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472612)

<a id="sym-472574"></a>

## FVideoDecoderVPxElectra::GetError

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 215 · prototype

```
FError FVideoDecoderVPxElectra::GetError() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472613)

<a id="sym-472575"></a>

## FVideoDecoderVPxElectra::Close

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 217 · prototype

```
void FVideoDecoderVPxElectra::Close()
```

[Разбор связанной реализации](symbols-0473.md#sym-472615)

<a id="sym-472576"></a>

## FVideoDecoderVPxElectra::IsCompatibleWith

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 218 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderVPxElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472616)

<a id="sym-472577"></a>

## FVideoDecoderVPxElectra::ResetToCleanStart

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 219 · prototype

```
bool FVideoDecoderVPxElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0473.md#sym-472617)

<a id="sym-472578"></a>

## FVideoDecoderVPxElectra::DecodeAccessUnit

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 221 · prototype

```
EDecoderError FVideoDecoderVPxElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472618)

<a id="sym-472579"></a>

## FVideoDecoderVPxElectra::SendEndOfData

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 222 · prototype

```
EDecoderError FVideoDecoderVPxElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0473.md#sym-472623)

<a id="sym-472580"></a>

## FVideoDecoderVPxElectra::Flush

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 223 · prototype

```
EDecoderError FVideoDecoderVPxElectra::Flush()
```

[Разбор связанной реализации](symbols-0473.md#sym-472624)

<a id="sym-472581"></a>

## FVideoDecoderVPxElectra::HaveOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 224 · prototype

```
EOutputStatus FVideoDecoderVPxElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0473.md#sym-472625)

<a id="sym-472582"></a>

## FVideoDecoderVPxElectra::GetOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 225 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderVPxElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0473.md#sym-472626)

<a id="sym-472583"></a>

## FVideoDecoderVPxElectra::CreateBitstreamProcessor

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 227 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderVPxElectra::CreateBitstreamProcessor()
```

AST · строки 227–232

```
229 Объявляет — TMap<FString, FVariant> DecoderFeatures;
230 Вызывает GetFeatures(DecoderFeatures)
231 Возвращает FElectraDecoderBitstreamProcessorVPx::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-472584"></a>

## FVideoDecoderVPxElectra::Suspend

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 234 · function

```
void FVideoDecoderVPxElectra::Suspend()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-472585"></a>

## FVideoDecoderVPxElectra::Resume

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 236 · function

```
void FVideoDecoderVPxElectra::Resume()
```

AST · строки 236–237

```
237 Пустое тело функции.
```

<a id="sym-472586"></a>

## FVideoDecoderVPxElectra::FDecoderInput::~FDecoderInput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 242 · function

```
FVideoDecoderVPxElectra::FDecoderInput::~FDecoderInput()
```

AST · строки 242–252

```
244 Если (InputDataCopy)
246   Вызывает FMemory::Free(InputDataCopy)
248 Если (InputAlphaDataCopy)
250   Вызывает FMemory::Free(InputAlphaDataCopy)
```

<a id="sym-472587"></a>

## FVideoDecoderVPxElectra::Make4CC

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 268 · function

```
uint32 FVideoDecoderVPxElectra::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 268–271

```
270 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-472588"></a>

## FVideoDecoderVPxElectra::PostError

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 273 · prototype

```
bool FVideoDecoderVPxElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0473.md#sym-472614)

<a id="sym-472589"></a>

## FVideoDecoderVPxElectra::InternalDecoderCreate

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 275 · prototype

```
bool FVideoDecoderVPxElectra::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472627)

<a id="sym-472590"></a>

## FVideoDecoderVPxElectra::InternalDecoderDestroy

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 276 · prototype

```
void FVideoDecoderVPxElectra::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0473.md#sym-472628)

<a id="sym-472591"></a>

## FVideoDecoderVPxElectra::DecomposeSuperFrame

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 278 · prototype

```
bool FVideoDecoderVPxElectra::DecomposeSuperFrame(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472622)

<a id="sym-472592"></a>

## FVideoDecoderVPxElectra::PrepareSingleFrame

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 279 · prototype

```
bool FVideoDecoderVPxElectra::PrepareSingleFrame(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0473.md#sym-472621)

<a id="sym-472593"></a>

## FVideoDecoderVPxElectra::DecodeNextPending

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 280 · prototype

```
IElectraDecoder::EDecoderError FVideoDecoderVPxElectra::DecodeNextPending()
```

[Разбор связанной реализации](symbols-0473.md#sym-472619)

<a id="sym-472594"></a>

## FVideoDecoderVPxElectra::ConvertDecoderOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 288 · prototype

```
EConvertResult FVideoDecoderVPxElectra::ConvertDecoderOutput(vpx_image_t * InDecodedImage,vpx_image_t * InDecodedAlphaImage)
```

[Разбор связанной реализации](symbols-0473.md#sym-472629)

<a id="sym-472595"></a>

## FVideoDecoderVPxElectra::ConvertDecodedImageToNV12orP010

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 290 · prototype

```
bool FVideoDecoderVPxElectra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputVPxElectra * InNewOutput,const vpx_image_t * InDecodedImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472631)

<a id="sym-472596"></a>

## FVideoDecoderVPxElectra::ConvertDecodedImageWithAlpha

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 291 · prototype

```
bool FVideoDecoderVPxElectra::ConvertDecodedImageWithAlpha(FVideoDecoderOutputVPxElectra * InNewOutput,const vpx_image_t * InDecodedImage,const vpx_image_t * InDecodedAlphaImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472632)

<a id="sym-472597"></a>

## FVPxVideoDecoderElectraFactory::~FVPxVideoDecoderElectraFactory

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 331 · function

```
FVPxVideoDecoderElectraFactory::~FVPxVideoDecoderElectraFactory()
```

AST · строки 331–332

```
332 Пустое тело функции.
```

<a id="sym-472598"></a>

## FVPxVideoDecoderElectraFactory::FVPxVideoDecoderElectraFactory

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 334 · function

```
FVPxVideoDecoderElectraFactory::FVPxVideoDecoderElectraFactory()
```

AST · строки 334–337

```
336 Записывает в LibVersion значение ANSI_TO_TCHAR(vpx_codec_version_str())
```

<a id="sym-472599"></a>

## FVPxVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 339 · function

```
void FVPxVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 339–342

```
341 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-472600"></a>

## FVPxVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 344 · function

```
void FVPxVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderVPxElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает FVideoDecoderVPxElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-472601"></a>

## FVPxVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 349 · function

```
int32 FVPxVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 349–373

```
351 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
353   Возвращает 0
355 Объявляет — const Electra::FCodecTypeFormat::FVideo& vi = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
356 Если (InCodecFormat.RFC6381.StartsWith(TEXT("vp08"), ESearchCase::IgnoreCase))
358   Возвращает 1
360 Иначе
360   Если (InCodecFormat.RFC6381.StartsWith(TEXT("vp09"), ESearchCase::IgnoreCase))
362     Если (vi.BitDepth > 8)
364       Ветка препроцессора — #if defined(VPX_CODEC_CAP_HIGHBITDEPTH)
365         Возвращает !!(vpx_codec_get_caps(vpx_codec_vp9_dx()) & VPX_CODEC_CAP_HIGHBITDEPTH)
366         Ветка препроцессора — #else
367           Возвращает 0
370     Возвращает 1
372 Возвращает 0
```

<a id="sym-472602"></a>

## FVPxVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 375 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FVPxVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 375–378

```
377 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderVPxElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-472603"></a>

## FVPxVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 381 · function

```
const IProviderInformation & FVPxVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 381–382

```
382 Возвращает *this
```

<a id="sym-472604"></a>

## FVPxVideoDecoderElectraFactory::GetName

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 383 · function

```
FString FVPxVideoDecoderElectraFactory::GetName() const
```

AST · строки 383–384

```
384 Возвращает FString(TEXT("libvpx"))
```

<a id="sym-472605"></a>

## FVPxVideoDecoderElectraFactory::GetVersion

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 385 · function

```
FString FVPxVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 385–386

```
386 Возвращает LibVersion
```

<a id="sym-472606"></a>

## FVPxVideoDecoderElectraFactory::GetImplementation

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 387 · function

```
FString FVPxVideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 387–388

```
388 Возвращает (FString())
```

<a id="sym-472607"></a>

## FVPxVideoDecoderElectraFactory::GetVendor

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 389 · function

```
FString FVPxVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 389–390

```
390 Возвращает (FString())
```

<a id="sym-472608"></a>

## FElectraMediaVPxDecoder::Startup

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 401 · function

```
void FElectraMediaVPxDecoder::Startup()
```

AST · строки 401–411

```
404 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
407 Вызывает check(!FVPxVideoDecoderElectraFactory::Self.IsValid())
408 Записывает в FVPxVideoDecoderElectraFactory::Self значение MakeShared<FVPxVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
410 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FVPxVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-472609"></a>

## FElectraMediaVPxDecoder::Shutdown

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 413 · function

```
void FElectraMediaVPxDecoder::Shutdown()
```

AST · строки 413–417

```
415 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FVPxVideoDecoderElectraFactory::Self.Get())
416 Вызывает FVPxVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-472610"></a>

## FVideoDecoderVPxElectra::FVideoDecoderVPxElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 423 · function

```
FVideoDecoderVPxElectra::FVideoDecoderVPxElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 423–434

```
424 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
427 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
428 Записывает в MaxWidth значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_width"), 1920), 2)
429 Записывает в MaxHeight значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_height"), 1080), 2)
430 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
431 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
432   Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-472611"></a>

## FVideoDecoderVPxElectra::~FVideoDecoderVPxElectra

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 436 · function

```
FVideoDecoderVPxElectra::~FVideoDecoderVPxElectra()
```

AST · строки 436–442

```
439 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
441 Вызывает Close()
```

<a id="sym-472612"></a>

## FVideoDecoderVPxElectra::GetFeatures

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 444 · function

```
void FVideoDecoderVPxElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-472613"></a>

## FVideoDecoderVPxElectra::GetError

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 449 · function

```
IElectraDecoder::FError FVideoDecoderVPxElectra::GetError() const
```

AST · строки 449–452

```
451 Возвращает LastError
```

<a id="sym-472614"></a>

## FVideoDecoderVPxElectra::PostError

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 454 · function

```
bool FVideoDecoderVPxElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 454–460

```
456 Записывает в LastError.Code значение Code
457 Записывает в LastError.SdkCode значение ApiReturnValue
458 Записывает в LastError.Message значение MoveTemp(Message)
459 Возвращает false
```

<a id="sym-472615"></a>

## FVideoDecoderVPxElectra::Close

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 462 · function

```
void FVideoDecoderVPxElectra::Close()
```

AST · строки 462–467

```
464 Вызывает ResetToCleanStart()
466 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-472616"></a>

## FVideoDecoderVPxElectra::IsCompatibleWith

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 469 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderVPxElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 469–476

```
471 Если (!Decoders[EDecoderType::Color].Handle)
473   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
475 Возвращает IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-472617"></a>

## FVideoDecoderVPxElectra::ResetToCleanStart

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 478 · function

```
bool FVideoDecoderVPxElectra::ResetToCleanStart()
```

AST · строки 478–488

```
480 Вызывает InternalDecoderDestroy()
482 Вызывает PendingDecoderInput.Empty()
483 Вызывает InDecoderInput.Empty()
484 Вызывает CurrentOutput.Reset()
485 Записывает в DecodeState значение EDecodeState::Decoding
487 Возвращает !LastError.IsSet()
```

<a id="sym-472618"></a>

## FVideoDecoderVPxElectra::DecodeAccessUnit

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 490 · function

```
IElectraDecoder::EDecoderError FVideoDecoderVPxElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 490–564

```
493 Если (LastError.IsSet())
495   Возвращает IElectraDecoder::EDecoderError::Error
499 Если (DecodeState == EDecodeState::Draining)
501   Возвращает IElectraDecoder::EDecoderError::EndOfData
505 Если (!PendingDecoderInput.IsEmpty())
507   Возвращает IElectraDecoder::EDecoderError::NoBuffer
512 Если (CurrentOutput.IsValid())
514   Возвращает IElectraDecoder::EDecoderError::NoBuffer
517 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
519   Если (D3D12ResourcePool.IsValid() && !D3D12ResourcePool->BufferAvailable())
521     Возвращает IElectraDecoder::EDecoderError::NoBuffer
526 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
529 Если (!Decoders[EDecoderType::Color].Handle && !InternalDecoderCreate(InAdditionalOptions))
531   Возвращает IElectraDecoder::EDecoderError::Error
535 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
537   Выбор ветви — switch(InitialCodecFormat.FourCC)
539     Ветка Make4CC('v','p','0','8')
541       Если (!PrepareSingleFrame(InInputAccessUnit, InAdditionalOptions))
543         Возвращает IElectraDecoder::EDecoderError::Error
545       Возвращает DecodeNextPending()
547     Ветка Make4CC('v','p','0','9')
550       Если (!DecomposeSuperFrame(InInputAccessUnit, InAdditionalOptions))
552         Возвращает IElectraDecoder::EDecoderError::Error
554       Возвращает DecodeNextPending()
556     Ветка default
558       Вызывает PostError(0, TEXT("Unsupported format"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
559       Возвращает IElectraDecoder::EDecoderError::Error
563 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-472619"></a>

## FVideoDecoderVPxElectra::DecodeNextPending

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 566 · function

```
IElectraDecoder::EDecoderError FVideoDecoderVPxElectra::DecodeNextPending()
```

AST · строки 566–642

```
568 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
569 Если (!PendingDecoderInput.Dequeue(In))
571   Возвращает IElectraDecoder::EDecoderError::None
573 Выбор ветви — switch(InitialCodecFormat.FourCC)
575   Ветка Make4CC('v','p','0','8')
577     Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader Header;
578     Если (!ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(Header, In->InputDataCopy, In->InputDataSize))
580       Вызывает PostError(0, TEXT("Failed to validate VP8 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
581       Возвращает IElectraDecoder::EDecoderError::Error
583     Выходит из ближайшего цикла или switch — break;
585   Ветка Make4CC('v','p','0','9')
587     Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader Header;
588     Если (!ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Header, In->InputDataCopy, In->InputDataSize))
590       Вызывает PostError(0, TEXT("Failed to validate VP9 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
591       Возвращает IElectraDecoder::EDecoderError::Error
593     Если (In->InputAlphaDataCopy && !ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Header, In->InputAlphaDataCopy, In->InputAlphaDataSize))
595       Вызывает PostError(0, TEXT("Failed to validate VP9 alpha channel bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
596       Возвращает IElectraDecoder::EDecoderError::Error
598     Выходит из ближайшего цикла или switch — break;
600   Ветка default
602     Возвращает IElectraDecoder::EDecoderError::Error
607 Объявляет — vpx_codec_err_t Result = vpx_codec_decode(Decoders[EDecoderType::Color].Handle, reinterpret_cast<const uint8*>(In->InputDataCopy), (unsigned int) In->InputDataSize, In.Get(), 0);
608 Если (Result != VPX_CODEC_OK)
610   Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
611   Возвращает IElectraDecoder::EDecoderError::Error
614 Если (In->InputAlphaDataCopy)
616   Вызывает check(Decoders[EDecoderType::Alpha].Handle)
617   Записывает в Result значение vpx_codec_decode(Decoders[EDecoderType::Alpha].Handle, reinterpret_cast<const uint8*>(In->InputAlphaDataCopy), (unsigned int) In->InputAlphaDataSize, In.Get(), 0)
618   Если (Result != VPX_CODEC_OK)
620     Вызывает PostError(Result, TEXT("Failed to decode video decoder alpha channel input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
621     Возвращает IElectraDecoder::EDecoderError::Error
626 Вызывает InDecoderInput.Emplace(MoveTemp(In))
627 Вызывает InDecoderInput.StableSort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& b) { return a->AccessUnit.PTS < b->AccessUnit.PTS; })
633 Записывает в Decoders[EDecoderType::Color].OutputIterator значение nullptr
634 Записывает в Decoders[EDecoderType::Alpha].OutputIterator значение nullptr
635 Объявляет — EConvertResult ConvResult = ConvertDecoderOutput(vpx_codec_get_frame(Decoders[EDecoderType::Color].Handle, &Decoders[EDecoderType::Color].OutputIterator) , Decoders[EDecoderType::Alpha].Handle ? vpx_codec_get_frame(Decoders[EDecoderType::Alpha].Handle, &Decoders[EDecoderType::Alpha].OutputIterator) : nullptr);
637 Если (ConvResult == EConvertResult::Failure)
639   Возвращает IElectraDecoder::EDecoderError::Error
641 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-472620"></a>

## FVideoDecoderVPxElectra::DecodeNextPending::__anon6e3de67d0102

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 628 · function

```
FVideoDecoderVPxElectra::DecodeNextPending::__anon6e3de67d0102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& b)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — []
629 Возвращает a->AccessUnit.PTS < b->AccessUnit.PTS
```

<a id="sym-472621"></a>

## FVideoDecoderVPxElectra::PrepareSingleFrame

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 645 · function

```
bool FVideoDecoderVPxElectra::PrepareSingleFrame(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 645–660

```
647 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
648 Записывает в In->SuperFrameIndexPlusOne значение 0
649 Записывает в In->AdditionalOptions значение InAdditionalOptions
650 Записывает в In->AccessUnit значение InInputAccessUnit
651 Записывает в In->InputDataSize значение InInputAccessUnit.DataSize
652 Записывает в In->InputDataCopy значение FMemory::Malloc(InInputAccessUnit.DataSize)
653 Вызывает FMemory::Memcpy(In->InputDataCopy, InInputAccessUnit.Data, InInputAccessUnit.DataSize)
656 Записывает в In->AccessUnit.Data значение nullptr
657 Записывает в In->AccessUnit.DataSize значение 0
658 Вызывает PendingDecoderInput.Enqueue(MoveTemp(In))
659 Возвращает true
```

<a id="sym-472622"></a>

## FVideoDecoderVPxElectra::DecomposeSuperFrame

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 662 · function

```
bool FVideoDecoderVPxElectra::DecomposeSuperFrame(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 662–706

```
664 Объявляет — TArray<uint8> AlphaFrameData = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, DynamicSidebandData::VPxAlpha.ToString());
666 Объявляет — TArray<uint32> FrameSizes, AlphaFrameSizes;
667 Если (!ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes(FrameSizes, InInputAccessUnit.Data, InInputAccessUnit.DataSize) || (AlphaFrameData.Num() && !ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes(AlphaFrameSizes, AlphaFrameData.GetData(), AlphaFrameData.Num())))
670   Возвращает false
673 Если (AlphaFrameData.Num() && FrameSizes.Num() != AlphaFrameSizes.Num())
675   Возвращает false
679 Объявляет — const uint8* Data = reinterpret_cast<const uint8*>(InInputAccessUnit.Data);
680 Объявляет — const uint8* AlphaData = AlphaFrameData.Num() ? AlphaFrameData.GetData() : nullptr;
681 Цикл — for(int32 i=0; i<FrameSizes.Num(); ++i)
684   Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
685   Записывает в In->SuperFrameIndexPlusOne значение FrameSizes.Num()>1 ? i+1 : 0
686   Записывает в In->AdditionalOptions значение InAdditionalOptions
687   Записывает в In->AccessUnit значение InInputAccessUnit
688   Записывает в In->InputDataSize значение FrameSizes[i]
689   Записывает в In->InputDataCopy значение FMemory::Malloc(FrameSizes[i])
690   Если (AlphaData)
692     Записывает в In->InputAlphaDataSize значение AlphaFrameSizes[i]
693     Записывает в In->InputAlphaDataCopy значение FMemory::Malloc(AlphaFrameSizes[i])
694     Вызывает FMemory::Memcpy(In->InputAlphaDataCopy, AlphaData, AlphaFrameSizes[i])
695     Обновляет AlphaData операцией += с AlphaFrameSizes[i]
697   Вызывает FMemory::Memcpy(In->InputDataCopy, Data, FrameSizes[i])
698   Обновляет Data операцией += с FrameSizes[i]
701   Записывает в In->AccessUnit.Data значение nullptr
702   Записывает в In->AccessUnit.DataSize значение 0
703   Вызывает PendingDecoderInput.Enqueue(MoveTemp(In))
705 Возвращает true
```

<a id="sym-472623"></a>

## FVideoDecoderVPxElectra::SendEndOfData

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 708 · function

```
IElectraDecoder::EDecoderError FVideoDecoderVPxElectra::SendEndOfData()
```

AST · строки 708–728

```
711 Если (LastError.IsSet())
713   Возвращает IElectraDecoder::EDecoderError::Error
717 Если (DecodeState == EDecodeState::Draining)
719   Возвращает IElectraDecoder::EDecoderError::EndOfData
723 Если (Decoders[EDecoderType::Color].Handle)
725   Записывает в DecodeState значение EDecodeState::Draining
727 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-472624"></a>

## FVideoDecoderVPxElectra::Flush

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 730 · function

```
IElectraDecoder::EDecoderError FVideoDecoderVPxElectra::Flush()
```

AST · строки 730–746

```
733 Если (LastError.IsSet())
735   Возвращает IElectraDecoder::EDecoderError::Error
737 Если (Decoders[EDecoderType::Color].Handle)
739   Вызывает InternalDecoderDestroy()
740   Записывает в DecodeState значение EDecodeState::Decoding
741   Вызывает PendingDecoderInput.Empty()
742   Вызывает InDecoderInput.Empty()
743   Вызывает CurrentOutput.Reset()
745 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-472625"></a>

## FVideoDecoderVPxElectra::HaveOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 748 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderVPxElectra::HaveOutput()
```

AST · строки 748–830

```
751 Если (LastError.IsSet())
753   Возвращает IElectraDecoder::EOutputStatus::Error
756 Если (CurrentOutput.IsValid())
758   Возвращает IElectraDecoder::EOutputStatus::Available
762 Если (Decoders[EDecoderType::Color].Handle && Decoders[EDecoderType::Color].OutputIterator)
764   Объявляет — EConvertResult ConvResult = ConvertDecoderOutput(vpx_codec_get_frame(Decoders[EDecoderType::Color].Handle, &Decoders[EDecoderType::Color].OutputIterator) , Decoders[EDecoderType::Alpha].Handle ? vpx_codec_get_frame(Decoders[EDecoderType::Alpha].Handle, &Decoders[EDecoderType::Alpha].OutputIterator) : nullptr);
766   Если (ConvResult == EConvertResult::Failure)
768     Возвращает IElectraDecoder::EOutputStatus::Error
770   Иначе
770     Если (ConvResult == EConvertResult::Success && CurrentOutput.IsValid())
772       Возвращает IElectraDecoder::EOutputStatus::Available
777 Если (Decoders[EDecoderType::Color].Handle && !PendingDecoderInput.IsEmpty())
779   Выбор ветви — switch(DecodeNextPending())
781     Ветка IElectraDecoder::EDecoderError::NoBuffer
783       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
785     Ветка IElectraDecoder::EDecoderError::None
787       Если (CurrentOutput.IsValid())
789         Возвращает IElectraDecoder::EOutputStatus::Available
791       Выходит из ближайшего цикла или switch — break;
793     Ветка IElectraDecoder::EDecoderError::Error
795       Возвращает IElectraDecoder::EOutputStatus::Error
797     Ветка default
799       Выходит из ближайшего цикла или switch — break;
803 Если (DecodeState == EDecodeState::Draining && Decoders[EDecoderType::Color].Handle)
805   Объявляет — vpx_codec_err_t Result = vpx_codec_decode(Decoders[EDecoderType::Color].Handle, nullptr, 0, nullptr, 0);
806   Если (Decoders[EDecoderType::Alpha].Handle)
808     Записывает в Result значение vpx_codec_decode(Decoders[EDecoderType::Alpha].Handle, nullptr, 0, nullptr, 0)
811   Объявляет — EConvertResult ConvResult = ConvertDecoderOutput(vpx_codec_get_frame(Decoders[EDecoderType::Color].Handle, &Decoders[EDecoderType::Color].OutputIterator) , Decoders[EDecoderType::Alpha].Handle ? vpx_codec_get_frame(Decoders[EDecoderType::Alpha].Handle, &Decoders[EDecoderType::Alpha].OutputIterator) : nullptr);
813   Если (ConvResult == EConvertResult::Failure)
815     Возвращает IElectraDecoder::EOutputStatus::Error
817   Иначе
817     Если (ConvResult == EConvertResult::GotEOS)
819       Записывает в DecodeState значение EDecodeState::Decoding
820       Вызывает PendingDecoderInput.Empty()
821       Вызывает InDecoderInput.Empty()
822       Возвращает IElectraDecoder::EOutputStatus::EndOfData
824     Иначе
826       Возвращает CurrentOutput.IsValid() ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::EndOfData
829 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-472626"></a>

## FVideoDecoderVPxElectra::GetOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 832 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderVPxElectra::GetOutput()
```

AST · строки 832–837

```
834 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
835 Вызывает CurrentOutput.Reset()
836 Возвращает Out
```

<a id="sym-472627"></a>

## FVideoDecoderVPxElectra::InternalDecoderCreate

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 839 · function

```
bool FVideoDecoderVPxElectra::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 839–888

```
841 Вызывает FMemory::Memzero(Decoders[EDecoderType::Color].Context)
842 Вызывает FMemory::Memzero(Decoders[EDecoderType::Alpha].Context)
843 Объявляет — vpx_codec_err_t Result = VPX_CODEC_INCAPABLE;
844 Выбор ветви — switch(InitialCodecFormat.FourCC)
846   Ветка Make4CC('v','p','0','8')
848     Объявляет — vpx_codec_caps_t Capabilities = vpx_codec_get_caps(vpx_codec_vp8_dx());
849     Вызывает check((Capabilities & (VPX_CODEC_CAP_PUT_SLICE | VPX_CODEC_CAP_PUT_FRAME)) == 0)
851     Объявляет — vpx_codec_flags_t Flags = 0;
852     Объявляет — const int32 NumOfThreads = 1;
853     Объявляет — const vpx_codec_dec_cfg_t CodecConfig = { NumOfThreads, 0, 0 };
854     Записывает в Result значение vpx_codec_dec_init(&Decoders[EDecoderType::Color].Context, vpx_codec_vp8_dx(), &CodecConfig, Flags)
855     Выходит из ближайшего цикла или switch — break;
857   Ветка Make4CC('v','p','0','9')
859     Объявляет — vpx_codec_caps_t Capabilities = vpx_codec_get_caps(vpx_codec_vp9_dx());
860     Вызывает check((Capabilities & (VPX_CODEC_CAP_PUT_SLICE | VPX_CODEC_CAP_PUT_FRAME)) == 0)
863     Объявляет — vpx_codec_flags_t Flags = 0;
864     Объявляет — const int32 NumOfThreads = 1;
865     Объявляет — const vpx_codec_dec_cfg_t CodecConfig = { NumOfThreads, 0, 0 };
866     Записывает в Result значение vpx_codec_dec_init(&Decoders[EDecoderType::Color].Context, vpx_codec_vp9_dx(), &CodecConfig, Flags)
869     Если (InAdditionalOptions.Contains(DynamicSidebandData::VPxAlpha.ToString()) && Result == VPX_CODEC_OK)
871       Записывает в Result значение vpx_codec_dec_init(&Decoders[EDecoderType::Alpha].Context, vpx_codec_vp9_dx(), &CodecConfig, Flags)
872       Если (Result == VPX_CODEC_OK)
874         Записывает в Decoders[EDecoderType::Alpha].Handle значение &Decoders[EDecoderType::Alpha].Context
875         Записывает в Decoders[EDecoderType::Alpha].OutputIterator значение nullptr
878     Выходит из ближайшего цикла или switch — break;
881 Если (Result != VPX_CODEC_OK)
883   Возвращает PostError(Result, TEXT("Failed to create decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
885 Записывает в Decoders[EDecoderType::Color].Handle значение &Decoders[EDecoderType::Color].Context
886 Записывает в Decoders[EDecoderType::Color].OutputIterator значение nullptr
887 Возвращает true
```

<a id="sym-472628"></a>

## FVideoDecoderVPxElectra::InternalDecoderDestroy

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 890 · function

```
void FVideoDecoderVPxElectra::InternalDecoderDestroy()
```

AST · строки 890–906

```
892 Если (Decoders[EDecoderType::Alpha].Handle)
894   Вызывает vpx_codec_destroy(Decoders[EDecoderType::Alpha].Handle)
895   Записывает в Decoders[EDecoderType::Alpha].Handle значение nullptr
896   Вызывает FMemory::Memzero(Decoders[EDecoderType::Alpha].Context)
897   Записывает в Decoders[EDecoderType::Alpha].OutputIterator значение nullptr
899 Если (Decoders[EDecoderType::Color].Handle)
901   Вызывает vpx_codec_destroy(Decoders[EDecoderType::Color].Handle)
902   Записывает в Decoders[EDecoderType::Color].Handle значение nullptr
903   Вызывает FMemory::Memzero(Decoders[EDecoderType::Color].Context)
904   Записывает в Decoders[EDecoderType::Color].OutputIterator значение nullptr
```

<a id="sym-472629"></a>

## FVideoDecoderVPxElectra::ConvertDecoderOutput

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 910 · function

```
FVideoDecoderVPxElectra::EConvertResult FVideoDecoderVPxElectra::ConvertDecoderOutput(vpx_image_t * InDecodedImage,vpx_image_t * InDecodedAlphaImage)
```

AST · строки 910–1032

```
912 Если (!InDecodedImage)
914   Вызывает check(InDecodedAlphaImage == nullptr)
915   Записывает в Decoders[EDecoderType::Color].OutputIterator значение nullptr
916   Записывает в Decoders[EDecoderType::Alpha].OutputIterator значение nullptr
917   Возвращает EConvertResult::GotEOS
920 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraDecoder_ConvertOutputVpx)
923 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
924 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
926   Если (InDecoderInput[nInDec].Get() == reinterpret_cast<FDecoderInput*>(InDecodedImage->user_priv))
928     Записывает в In значение InDecoderInput[nInDec]
929     Вызывает InDecoderInput.RemoveAt(nInDec)
930     Выходит из ближайшего цикла или switch — break;
933 Если (!In.IsValid())
935   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
936   Возвращает EConvertResult::Failure
939 Вызывает InDecoderInput.RemoveAll([FramePTS=In->AccessUnit.PTS](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e) { return e->AccessUnit.PTS < FramePTS; })
945 Объявляет — TSharedPtr<FVideoDecoderOutputVPxElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputVPxElectra>();
946 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
947 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
949 Записывает в NewOutput->Width значение InDecodedImage->d_w
950 Записывает в NewOutput->Height значение InDecodedImage->d_h
951 Записывает в NewOutput->NumBits значение InDecodedImage->bit_depth
952 Записывает в NewOutput->AspectW значение 1
953 Записывает в NewOutput->AspectH значение 1
955 Объявляет — void* PlatformDevice = nullptr;
956 Объявляет — int32 PlatformDeviceVersion = 0;
957 Объявляет — bool bUseGPUBuffers = false;
958 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
959   Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
960   Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
963 Если (InDecodedImage->fmt == VPX_IMG_FMT_I420)
965   Если (InDecodedAlphaImage == nullptr)
967     Записывает в NewOutput->NumBuffers значение 1
968     Записывает в NewOutput->ColorBufferFormat значение EPixelFormat::PF_NV12
969     Записывает в NewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::Native
970     Записывает в NewOutput->DecodedWidth значение NewOutput->Width
971     Записывает в NewOutput->DecodedHeight значение bUseGPUBuffers ? NewOutput->Height : (NewOutput->Height * 3 / 2)
972     Если (!ConvertDecodedImageToNV12orP010(NewOutput.Get(), InDecodedImage, PlatformDevice, PlatformDeviceVersion))
974       Вызывает PostError(0, FString::Printf(TEXT("Failed to convert decoded image")), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
975       Возвращает EConvertResult::Failure
978   Иначе
980     Записывает в NewOutput->NumBuffers значение 1
981     Записывает в NewOutput->ColorBufferFormat значение EPixelFormat::PF_B8G8R8A8
982     Записывает в NewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
983     Записывает в NewOutput->DecodedWidth значение NewOutput->Width
984     Записывает в NewOutput->DecodedHeight значение NewOutput->Height
985     Если (!ConvertDecodedImageWithAlpha(NewOutput.Get(), InDecodedImage, InDecodedAlphaImage, PlatformDevice, PlatformDeviceVersion))
987       Вызывает PostError(0, FString::Printf(TEXT("Failed to convert decoded image")), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
988       Возвращает EConvertResult::Failure
992 Иначе
992   Если (InDecodedImage->fmt == VPX_IMG_FMT_I42016)
994     Вызывает check(NewOutput->NumBits == 10)
995     Если (!ConvertDecodedImageToNV12orP010(NewOutput.Get(), InDecodedImage, PlatformDevice, PlatformDeviceVersion))
997       Вызывает PostError(0, FString::Printf(TEXT("Failed to convert decoded image")), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
998       Возвращает EConvertResult::Failure
1000     Записывает в NewOutput->NumBuffers значение 1
1001     Записывает в NewOutput->ColorBufferFormat значение EPixelFormat::PF_P010
1002     Записывает в NewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::Native
1003     Записывает в NewOutput->DecodedWidth значение NewOutput->Width
1004     Записывает в NewOutput->DecodedHeight значение bUseGPUBuffers ? NewOutput->Height : (NewOutput->Height * 3 / 2)
1007     Вызывает NewOutput->ExtraValues.Emplace(TEXT("pix_datascale"), FVariant(64.0))
1009   Иначе
1011     Вызывает PostError(0, FString::Printf(TEXT("Unsupported decoded image format (%d)"), InDecodedImage->fmt), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1012     Возвращает EConvertResult::Failure
1015 Выбор ветви — switch(InitialCodecFormat.FourCC)
1017   Ветка Make4CC('v','p','0','8')
1019     Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("vp8")))
1020     Выходит из ближайшего цикла или switch — break;
1022   Ветка Make4CC('v','p','0','9')
1024     Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("vp9")))
1025     Выходит из ближайшего цикла или switch — break;
1028 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("generic")))
1030 Записывает в CurrentOutput значение MoveTemp(NewOutput)
1031 Возвращает EConvertResult::Success
```

<a id="sym-472630"></a>

## FVideoDecoderVPxElectra::ConvertDecoderOutput::__anon6e3de67d0202

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 940 · function

```
FVideoDecoderVPxElectra::ConvertDecoderOutput::__anon6e3de67d0202(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e)
```

Лямбда AST · строки 940–942

```
939 Захват лямбды — [FramePTS=In->AccessUnit.PTS]
941 Возвращает e->AccessUnit.PTS < FramePTS
```

<a id="sym-472631"></a>

## FVideoDecoderVPxElectra::ConvertDecodedImageToNV12orP010

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 1034 · function

```
bool FVideoDecoderVPxElectra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputVPxElectra * InNewOutput,const vpx_image_t * InDecodedImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

AST с фрагментами · строки 1034–1176

```
1036 Объявляет — const bool bIsNV12 = (InDecodedImage->fmt == VPX_IMG_FMT_I420);
1038 Объявляет — const int32 w = InDecodedImage->d_w;
1039 Объявляет — const int32 h = InDecodedImage->d_h;
1040 Объявляет — const int32 aw = Align(w, 2);
1041 Объявляет — const int32 ah = Align(h, 2);
1043 Объявляет — const uint8* SrcY = (const uint8*)InDecodedImage->planes[0];
1044 Объявляет — const uint8* SrcU = (const uint8*)InDecodedImage->planes[1];
1045 Объявляет — const uint8* SrcV = (const uint8*)InDecodedImage->planes[2];
1046 Объявляет — const int32 PitchY = InDecodedImage->stride[0];
1047 Объявляет — const int32 PitchU = InDecodedImage->stride[1];
1048 Объявляет — const int32 PitchV = InDecodedImage->stride[2];
1049 Если (!SrcY || !SrcU || !SrcV)
1051   Возвращает false
1054 Объявляет — uint8* DstY = nullptr;
1055 Объявляет — uint8* DstUV = nullptr;
1056 Объявляет — uint32 DstPitch = 0;
1058 Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe>& OutNV12Buffer = InNewOutput->ColorBuffer;
1059 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1060   Если (!PlatformDevice || PlatformDeviceVersion < 12000)
1063     Объявляет — uint32 Pitch = bIsNV12 ? aw : (aw * 2);
1064     Объявляет — int32 AllocSize = Pitch * (ah * 3 / 2);
1066     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1067       Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1068       Записывает в InNewOutput->GPUBuffer.Fence значение nullptr
1071     Записывает в OutNV12Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1072     Вызывает OutNV12Buffer->AddUninitialized(AllocSize)
1073     Записывает в DstY значение OutNV12Buffer->GetData()
1074     Записывает в DstUV значение DstY + Pitch * ah
1075     Записывает в DstPitch значение Pitch
1077   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1078     Операция — else { TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice))
1081     Объявляет — HRESULT Result;
1082     Объявляет — FString ResultMsg;
1084     Вызывает OutNV12Buffer.Reset()
1085     Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1088     Если (!D3D12ResourcePool)
1090       Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, bIsNV12 ? 1 : 2)
1094     Объявляет — uint32 BufferPitch;
1095     Если (D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, InNewOutput->GPUBuffer, BufferPitch))
1098       Записывает в InNewOutput->ColorPitch значение BufferPitch
1101       Записывает в Result значение InNewOutput->GPUBuffer.Resource->Map(0, nullptr, (void**)&DstY)
1102       Если (FAILED(Result))
1104         Возвращает false
1106       Записывает в DstUV значение DstY + BufferPitch * ah
1107       Записывает в DstPitch значение BufferPitch
1109     Иначе
1111       Возвращает false
1113     Фрагмент с неоднозначным синтаксисом — }
1116   Записывает в InNewOutput->ColorPitch значение DstPitch
1118   Если (bIsNV12)
1120     Цикл — for (int32 y = 0; y < h; ++y)
1122       Вызывает FMemory::Memcpy(DstY, SrcY, w)
1123       Обновляет SrcY операцией += с PitchY
1124       Обновляет DstY операцией += с DstPitch
1126     Цикл — for (int32 v = 0; v < h / 2; ++v)
1128       Объявляет — uint8* DstUVLine = DstUV;
1129       Цикл — for (int32 u = 0; u < w / 2; ++u)
1131         Записывает в *DstUVLine++ значение SrcU[u]
1132         Записывает в *DstUVLine++ значение SrcV[u]
1134       Обновляет SrcU операцией += с PitchU
1135       Обновляет SrcV операцией += с PitchV
1136       Обновляет DstUV операцией += с DstPitch
1139   Иначе
1143     Цикл — for (int32 y = 0; y < h; ++y)
1145       Вызывает FMemory::Memcpy(DstY, SrcY, int64(w) << 1)
1146       Обновляет SrcY операцией += с PitchY
1147       Обновляет DstY операцией += с DstPitch
1149     Цикл — for (int32 v = 0; v < h / 2; ++v)
1151       Объявляет — uint16* DstUVLine = (uint16*)DstUV;
1152       Объявляет — const uint16* SrcU16 = (const uint16*)SrcU;
1153       Объявляет — const uint16* SrcV16 = (const uint16*)SrcV;
1154       Цикл — for (int32 u = 0; u < w / 2; ++u)
1156         Записывает в *DstUVLine++ значение SrcU16[u]
1157         Записывает в *DstUVLine++ значение SrcV16[u]
1159       Обновляет SrcU операцией += с PitchU
1160       Обновляет SrcV операцией += с PitchV
1161       Обновляет DstUV операцией += с DstPitch
1165   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1166     Если (InNewOutput->GPUBuffer.Resource.IsValid())
1168       Вызывает InNewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
1171       Вызывает InNewOutput->GPUBuffer.Fence->Signal(InNewOutput->GPUBuffer.FenceValue)
1175   Возвращает true
```

<a id="sym-472632"></a>

## FVideoDecoderVPxElectra::ConvertDecodedImageWithAlpha

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.cpp, строка 1178 · function

```
bool FVideoDecoderVPxElectra::ConvertDecodedImageWithAlpha(FVideoDecoderOutputVPxElectra * InNewOutput,const vpx_image_t * InDecodedImage,const vpx_image_t * InDecodedAlphaImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

AST с фрагментами · строки 1178–1319

```
1182 Если (InDecodedImage->fmt != VPX_IMG_FMT_I420)
1184   Возвращает false
1187 Объявляет — const int32 w = InDecodedImage->d_w;
1188 Объявляет — const int32 h = InDecodedImage->d_h;
1189 Объявляет — const int32 aw = Align(w, 2);
1190 Объявляет — const int32 ah = Align(h, 2);
1192 Объявляет — const uint8* S0Y = (const uint8*)InDecodedImage->planes[0];
1193 Объявляет — const uint8* S0A = (const uint8*)InDecodedAlphaImage->planes[0];
1194 Объявляет — const uint8* SrcU = (const uint8*)InDecodedImage->planes[1];
1195 Объявляет — const uint8* SrcV = (const uint8*)InDecodedImage->planes[2];
1196 Объявляет — const int32 PitchY = InDecodedImage->stride[0];
1197 Объявляет — const int32 PitchA = InDecodedAlphaImage->stride[0];
1198 Объявляет — const int32 PitchU = InDecodedImage->stride[1];
1199 Объявляет — const int32 PitchV = InDecodedImage->stride[2];
1200 Если (!S0Y || !SrcU || !SrcV || !S0A || PitchY != PitchA)
1202   Возвращает false
1206 Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe>& OutPixelBuffer = InNewOutput->ColorBuffer;
1207 Объявляет — uint16* Dst0 = nullptr;
1208 Объявляет — uint16* Dst1 = nullptr;
1209 Объявляет — int32 DstPitch = 0;
1210 Объявляет — int32 LineSkipDst = 0;
1212 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1213   Если (!PlatformDevice || PlatformDeviceVersion < 12000)
1216     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1217       Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1218       Записывает в InNewOutput->GPUBuffer.Fence значение nullptr
1221     Объявляет — int32 AllocSize = aw * ah * sizeof(uint16) * 4;
1222     Записывает в OutPixelBuffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1223     Вызывает OutPixelBuffer->AddUninitialized(AllocSize)
1224     Записывает в Dst0 значение (uint16*) OutPixelBuffer->GetData()
1225     Записывает в InNewOutput->ColorPitch значение aw * sizeof(uint16) * 4
1226     Записывает в DstPitch значение aw * 4
1227     Записывает в Dst1 значение Dst0 + DstPitch
1229   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1230     Операция — else { TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice))
1233     Объявляет — HRESULT Result;
1234     Объявляет — FString ResultMsg;
1236     Вызывает OutPixelBuffer.Reset()
1237     Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
1240     Если (!D3D12ResourcePool)
1242       Объявляет — const uint32 BytesPerPixel = 8;
1243       Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, MaxWidth, MaxHeight, BytesPerPixel)
1247     Объявляет — uint32 BufferPitch;
1248     Если (D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, InNewOutput->GPUBuffer, BufferPitch))
1251       Записывает в Result значение InNewOutput->GPUBuffer.Resource->Map(0, nullptr, (void**)&Dst0)
1252       Если (FAILED(Result))
1254         Возвращает false
1256       Записывает в InNewOutput->ColorPitch значение BufferPitch
1257       Записывает в DstPitch значение BufferPitch / sizeof(uint16)
1258       Записывает в LineSkipDst значение ((DstPitch / 4) - aw) * 4
1259       Записывает в Dst1 значение Dst0 + DstPitch
1261     Иначе
1263       Возвращает false
1265     Фрагмент с неоднозначным синтаксисом — }
1267   Записывает в InNewOutput->NumBits значение 16
1268   Записывает в InNewOutput->ColorBufferFormat значение EPixelFormat::PF_A16B16G16R16
1269   Записывает в InNewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
1271   Объявляет — const int32 LineSkipY = PitchY - w;
1272   Объявляет — const int32 LineSkipUV = PitchU - w/2;
1273   Объявляет — const uint8* S1Y = S0Y + PitchY;
1274   Объявляет — const uint8* S1A = S0A + PitchA;
1275   Операция — #define EXPAND16(v) (((uint16)v << 8) | (uint16)v)
1276   Цикл — for(int32 y=0; y<h/2; ++y)
1278     Цикл — for(int32 x=0; x<w/2; ++x)
1280       Записывает в Dst0[0] значение EXPAND16(S0A[0])
1281       Записывает в Dst0[1] значение EXPAND16(S0Y[0])
1282       Записывает в Dst0[4] значение EXPAND16(S0A[1])
1283       Записывает в Dst0[5] значение EXPAND16(S0Y[1])
1284       Записывает в Dst1[0] значение EXPAND16(S1A[0])
1285       Записывает в Dst1[1] значение EXPAND16(S1Y[0])
1286       Записывает в Dst1[4] значение EXPAND16(S1A[1])
1287       Записывает в Dst1[5] значение EXPAND16(S1Y[1])
1288       Записывает в Dst0[2] значение Dst0[6] = Dst1[2] = Dst1[6] = EXPAND16(*SrcU)
1289       Записывает в Dst0[3] значение Dst0[7] = Dst1[3] = Dst1[7] = EXPAND16(*SrcV)
1290       Обновляет S0A операцией += с 2
1291       Обновляет S0Y операцией += с 2
1292       Обновляет S1A операцией += с 2
1293       Обновляет S1Y операцией += с 2
1294       Операция — ++SrcU
1295       Операция — ++SrcV
1296       Обновляет Dst0 операцией += с 8
1297       Обновляет Dst1 операцией += с 8
1299     Обновляет S0Y операцией += с LineSkipY + PitchY
1300     Обновляет S1Y операцией += с LineSkipY + PitchY
1301     Обновляет S0A операцией += с LineSkipY + PitchA
1302     Обновляет S1A операцией += с LineSkipY + PitchA
1303     Обновляет SrcU операцией += с LineSkipUV
1304     Обновляет SrcV операцией += с LineSkipUV
1305     Обновляет Dst0 операцией += с LineSkipDst + DstPitch
1306     Обновляет Dst1 операцией += с LineSkipDst + DstPitch
1309   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
1310     Если (InNewOutput->GPUBuffer.Resource.IsValid())
1312       Вызывает InNewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
1315       Вызывает InNewOutput->GPUBuffer.Fence->Signal(InNewOutput->GPUBuffer.FenceValue)
1318   Возвращает true
```

<a id="sym-472633"></a>

## FElectraMediaVPxDecoder::Startup

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.h, строка 11 · prototype

```
void FElectraMediaVPxDecoder::Startup()
```

[Разбор связанной реализации](symbols-0473.md#sym-472608)

<a id="sym-472634"></a>

## FElectraMediaVPxDecoder::Shutdown

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.h, строка 12 · prototype

```
void FElectraMediaVPxDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0473.md#sym-472609)

<a id="sym-472635"></a>

## FElectraMediaVPxDecoder::CreateFactory

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoder/ElectraMediaVPxDecoder.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaVPxDecoder::CreateFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-472636"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogVPxElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-472637"></a>

## FVPxElectraDecoderModule::StartupModule

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.cpp, строка 14 · function

```
void FVPxElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaVPxDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaVPxDecoder::Startup()
```

<a id="sym-472638"></a>

## FVPxElectraDecoderModule::ShutdownModule

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.cpp, строка 19 · function

```
void FVPxElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaVPxDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaVPxDecoder::Shutdown()
```

<a id="sym-472639"></a>

## FVPxElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.cpp, строка 24 · function

```
bool FVPxElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-472640"></a>

## IMPLEMENT_MODULE

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FVPxElectraDecoderModule,VPxDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-472641"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/VPxDecoderElectra/Source/VPxDecoderElectra/Private/VPxDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPxElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-472642"></a>

## main

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/dumpvtt.cc, строка 14 · function

```
int main(int argc,const char * argv[])
```

AST · строки 14–91

```
15 Если (argc != 2)
16   Вызывает fprintf(stdout, "usage: dumpvtt <vtt file>\n")
17   Возвращает EXIT_SUCCESS
20 Объявляет — libwebvtt::VttReader reader;
21 Объявляет — const char* const filename = argv[1];
23 Если (int e = reader.Open(filename))
24   Операция — (void)e
25   Вызывает fprintf(stderr, "open failed\n")
26   Возвращает EXIT_FAILURE
29 Объявляет — libwebvtt::Parser parser(&reader);
31 Если (int e = parser.Init())
32   Операция — (void)e
33   Вызывает fprintf(stderr, "parser init failed\n")
34   Возвращает EXIT_FAILURE
37 Цикл — for (libwebvtt::Cue cue;;)
38   Объявляет — const int e = parser.Parse(&cue);
40   Если (e < 0)
41     Вызывает fprintf(stderr, "error parsing cue\n")
42     Возвращает EXIT_FAILURE
45   Если (e > 0)
46     Возвращает EXIT_SUCCESS
48   Вызывает fprintf(stdout, "cue identifier: \"%s\"\n", cue.identifier.c_str())
50   Объявляет — const libwebvtt::Time& st = cue.start_time;
51   Вызывает fprintf(stdout, "cue start time: \"HH=%i MM=%i SS=%i SSS=%i\"\n", st.hours, st.minutes, st.seconds, st.milliseconds)
54   Объявляет — const libwebvtt::Time& sp = cue.stop_time;
55   Вызывает fprintf(stdout, "cue stop time: \"HH=%i MM=%i SS=%i SSS=%i\"\n", sp.hours, sp.minutes, sp.seconds, sp.milliseconds)
59   Операция — typedef libwebvtt::Cue::settings_t::const_iterator iter_t;
60   Объявляет — iter_t i = cue.settings.begin();
61   Объявляет — const iter_t j = cue.settings.end();
63   Если (i == j)
64     Вызывает fprintf(stdout, "cue setting: <no settings present>\n")
65   Иначе
66     Цикл с условием — while (i != j)
67       Объявляет — const libwebvtt::Setting& setting = *i++;
68       Вызывает fprintf(stdout, "cue setting: name=%s value=%s\n", setting.name.c_str(), setting.value.c_str())
75   Операция — typedef libwebvtt::Cue::payload_t::const_iterator iter_t;
76   Объявляет — iter_t i = cue.payload.begin();
77   Объявляет — const iter_t j = cue.payload.end();
79   Объявляет — int idx = 1;
80   Цикл с условием — while (i != j)
81     Объявляет — const std::string& payload = *i++;
82     Объявляет — const char* const payload_str = payload.c_str();
83     Вызывает fprintf(stdout, "cue payload[%i]: \"%s\"\n", idx, payload_str)
84     Операция — ++idx
88   Вызывает fprintf(stdout, "\n")
89   Вызывает fflush(stdout)
```

<a id="sym-472643"></a>

## mkvmuxer::__anon30a566160111::StrCpy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 37 · function

```
bool mkvmuxer::__anon30a566160111::StrCpy(const char * src,char ** dst_ptr)
```

AST · строки 37–57

```
38 Если (dst_ptr == NULL)
39   Возвращает false
41 Объявляет — char*& dst = *dst_ptr;
43 Операция — delete[] dst
44 Записывает в dst значение NULL
46 Если (src == NULL)
47   Возвращает true
49 Объявляет — const size_t size = strlen(src) + 1;
51 Записывает в dst значение new (std::nothrow) char[size]
52 Если (dst == NULL)
53   Возвращает false
55 Вызывает strcpy(dst, src)
56 Возвращает true
```

<a id="sym-472644"></a>

## mkvmuxer::IMkvWriter::IMkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 64 · function

```
mkvmuxer::IMkvWriter::IMkvWriter()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-472645"></a>

## mkvmuxer::IMkvWriter::~IMkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 66 · function

```
mkvmuxer::IMkvWriter::~IMkvWriter()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-472646"></a>

## mkvmuxer::WriteEbmlHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 68 · function

```
bool mkvmuxer::WriteEbmlHeader(IMkvWriter * writer,uint64 doc_type_version)
```

AST · строки 68–96

```
70 Объявляет — uint64 size = EbmlElementSize(kMkvEBMLVersion, 1ULL);
71 Обновляет size операцией += с EbmlElementSize(kMkvEBMLReadVersion, 1ULL)
72 Обновляет size операцией += с EbmlElementSize(kMkvEBMLMaxIDLength, 4ULL)
73 Обновляет size операцией += с EbmlElementSize(kMkvEBMLMaxSizeLength, 8ULL)
74 Обновляет size операцией += с EbmlElementSize(kMkvDocType, "webm")
75 Обновляет size операцией += с EbmlElementSize(kMkvDocTypeVersion, doc_type_version)
76 Обновляет size операцией += с EbmlElementSize(kMkvDocTypeReadVersion, 2ULL)
78 Если (!WriteEbmlMasterElement(writer, kMkvEBML, size))
79   Возвращает false
80 Если (!WriteEbmlElement(writer, kMkvEBMLVersion, 1ULL))
81   Возвращает false
82 Если (!WriteEbmlElement(writer, kMkvEBMLReadVersion, 1ULL))
83   Возвращает false
84 Если (!WriteEbmlElement(writer, kMkvEBMLMaxIDLength, 4ULL))
85   Возвращает false
86 Если (!WriteEbmlElement(writer, kMkvEBMLMaxSizeLength, 8ULL))
87   Возвращает false
88 Если (!WriteEbmlElement(writer, kMkvDocType, "webm"))
89   Возвращает false
90 Если (!WriteEbmlElement(writer, kMkvDocTypeVersion, doc_type_version))
91   Возвращает false
92 Если (!WriteEbmlElement(writer, kMkvDocTypeReadVersion, 2ULL))
93   Возвращает false
95 Возвращает true
```

<a id="sym-472647"></a>

## mkvmuxer::WriteEbmlHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 98 · function

```
bool mkvmuxer::WriteEbmlHeader(IMkvWriter * writer)
```

Возвращает результат WriteEbmlHeader с аргументами writer, mkvmuxer::Segment::kDefaultDocTypeVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает WriteEbmlHeader(writer, mkvmuxer::Segment::kDefaultDocTypeVersion)
```

<a id="sym-472648"></a>

## mkvmuxer::ChunkedCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 102 · function

```
bool mkvmuxer::ChunkedCopy(mkvparser::IMkvReader * source,mkvmuxer::IMkvWriter * dst,mkvmuxer::int64 start,int64 size)
```

AST · строки 102–118

```
105 Объявляет — const uint32 kBufSize = 2048;
106 Объявляет — uint8* buf = new uint8[kBufSize];
107 Объявляет — int64 offset = start;
108 Цикл с условием — while (size > 0)
109   Объявляет — const int64 read_len = (size > kBufSize) ? kBufSize : size;
110   Если (source->Read(offset, static_cast<long>(read_len), buf))
111     Возвращает false
112   Вызывает dst->Write(buf, static_cast<uint32>(read_len))
113   Обновляет offset операцией += с read_len
114   Обновляет size операцией -= с read_len
116 Операция — delete[] buf
117 Возвращает true
```

<a id="sym-472649"></a>

## mkvmuxer::Frame::Frame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 124 · function

```
mkvmuxer::Frame::Frame()
```

AST · строки 124–136

```
125 Инициализирует — : add_id_(0), additional_(NULL), additional_length_(0), duration_(0), frame_(NULL), is_key_(false), length_(0), track_number_(0), timestamp_(0), discard_padding_(0), reference_block_timestamp_(0), reference_block_timestamp_set_(false)
136 Пустое тело функции.
```

<a id="sym-472650"></a>

## mkvmuxer::Frame::~Frame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 138 · function

```
mkvmuxer::Frame::~Frame()
```

AST · строки 138–141

```
139 Операция — delete[] frame_
140 Операция — delete[] additional_
```

<a id="sym-472651"></a>

## mkvmuxer::Frame::CopyFrom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 143 · function

```
bool mkvmuxer::Frame::CopyFrom(const Frame & frame)
```

AST · строки 143–166

```
144 Операция — delete[] frame_
145 Записывает в frame_ значение NULL
146 Записывает в length_ значение 0
147 Если (frame.length() > 0 && frame.frame() != NULL && !Init(frame.frame(), frame.length()))
149   Возвращает false
151 Записывает в add_id_ значение 0
152 Операция — delete[] additional_
153 Записывает в additional_ значение NULL
154 Записывает в additional_length_ значение 0
155 Если (frame.additional_length() > 0 && frame.additional() != NULL && !AddAdditionalData(frame.additional(), frame.additional_length(), frame.add_id()))
158   Возвращает false
160 Записывает в duration_ значение frame.duration()
161 Записывает в is_key_ значение frame.is_key()
162 Записывает в track_number_ значение frame.track_number()
163 Записывает в timestamp_ значение frame.timestamp()
164 Записывает в discard_padding_ значение frame.discard_padding()
165 Возвращает true
```

<a id="sym-472652"></a>

## mkvmuxer::Frame::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 168 · function

```
bool mkvmuxer::Frame::Init(const uint8 * frame,uint64 length)
```

AST · строки 168–180

```
169 Объявляет — uint8* const data = new (std::nothrow) uint8[static_cast<size_t>(length)];
171 Если (!data)
172   Возвращает false
174 Операция — delete[] frame_
175 Записывает в frame_ значение data
176 Записывает в length_ значение length
178 Вызывает memcpy(frame_, frame, static_cast<size_t>(length_))
179 Возвращает true
```

<a id="sym-472653"></a>

## mkvmuxer::Frame::AddAdditionalData

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 182 · function

```
bool mkvmuxer::Frame::AddAdditionalData(const uint8 * additional,uint64 length,uint64 add_id)
```

AST · строки 182–196

```
184 Объявляет — uint8* const data = new (std::nothrow) uint8[static_cast<size_t>(length)];
186 Если (!data)
187   Возвращает false
189 Операция — delete[] additional_
190 Записывает в additional_ значение data
191 Записывает в additional_length_ значение length
192 Записывает в add_id_ значение add_id
194 Вызывает memcpy(additional_, additional, static_cast<size_t>(additional_length_))
195 Возвращает true
```

<a id="sym-472654"></a>

## mkvmuxer::Frame::IsValid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 198 · function

```
bool mkvmuxer::Frame::IsValid() const
```

AST · строки 198–213

```
199 Если (length_ == 0 || !frame_)
200   Возвращает false
202 Если ((additional_length_ != 0 && !additional_) || (additional_ != NULL && additional_length_ == 0))
204   Возвращает false
206 Если (track_number_ == 0 || track_number_ > kMaxTrackNumber)
207   Возвращает false
209 Если (!CanBeSimpleBlock() && !is_key_ && !reference_block_timestamp_set_)
210   Возвращает false
212 Возвращает true
```

<a id="sym-472655"></a>

## mkvmuxer::Frame::CanBeSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 215 · function

```
bool mkvmuxer::Frame::CanBeSimpleBlock() const
```

AST · строки 215–217

```
216 Возвращает additional_ == NULL && discard_padding_ == 0 && duration_ == 0
```

<a id="sym-472656"></a>

## mkvmuxer::Frame::set_reference_block_timestamp

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 219 · function

```
void mkvmuxer::Frame::set_reference_block_timestamp(int64 reference_block_timestamp)
```

AST · строки 219–222

```
220 Записывает в reference_block_timestamp_ значение reference_block_timestamp
221 Записывает в reference_block_timestamp_set_ значение true
```

<a id="sym-472657"></a>

## mkvmuxer::CuePoint::CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 228 · function

```
mkvmuxer::CuePoint::CuePoint()
```

AST · строки 228–233

```
229 Инициализирует — : time_(0), track_(0), cluster_pos_(0), block_number_(1), output_block_number_(true)
233 Пустое тело функции.
```

<a id="sym-472658"></a>

## mkvmuxer::CuePoint::~CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 235 · function

```
mkvmuxer::CuePoint::~CuePoint()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-472659"></a>

## mkvmuxer::CuePoint::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 237 · function

```
bool mkvmuxer::CuePoint::Write(IMkvWriter * writer) const
```

AST · строки 237–278

```
238 Если (!writer || track_ < 1 || cluster_pos_ < 1)
239   Возвращает false
241 Объявляет — uint64 size = EbmlElementSize(kMkvCueClusterPosition, cluster_pos_);
242 Обновляет size операцией += с EbmlElementSize(kMkvCueTrack, track_)
243 Если (output_block_number_ && block_number_ > 1)
244   Обновляет size операцией += с EbmlElementSize(kMkvCueBlockNumber, block_number_)
245 Объявляет — const uint64 track_pos_size = EbmlMasterElementSize(kMkvCueTrackPositions, size) + size;
247 Объявляет — const uint64 payload_size = EbmlElementSize(kMkvCueTime, time_) + track_pos_size;
250 Если (!WriteEbmlMasterElement(writer, kMkvCuePoint, payload_size))
251   Возвращает false
253 Объявляет — const int64 payload_position = writer->Position();
254 Если (payload_position < 0)
255   Возвращает false
257 Если (!WriteEbmlElement(writer, kMkvCueTime, time_))
258   Возвращает false
260 Если (!WriteEbmlMasterElement(writer, kMkvCueTrackPositions, size))
261   Возвращает false
262 Если (!WriteEbmlElement(writer, kMkvCueTrack, track_))
263   Возвращает false
264 Если (!WriteEbmlElement(writer, kMkvCueClusterPosition, cluster_pos_))
265   Возвращает false
266 Если (output_block_number_ && block_number_ > 1)
267   Если (!WriteEbmlElement(writer, kMkvCueBlockNumber, block_number_))
268     Возвращает false
270 Объявляет — const int64 stop_position = writer->Position();
271 Если (stop_position < 0)
272   Возвращает false
274 Если (stop_position - payload_position != static_cast<int64>(payload_size))
275   Возвращает false
277 Возвращает true
```

<a id="sym-472660"></a>

## mkvmuxer::CuePoint::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 280 · function

```
uint64 mkvmuxer::CuePoint::PayloadSize() const
```

AST · строки 280–291

```
281 Объявляет — uint64 size = EbmlElementSize(kMkvCueClusterPosition, cluster_pos_);
282 Обновляет size операцией += с EbmlElementSize(kMkvCueTrack, track_)
283 Если (output_block_number_ && block_number_ > 1)
284   Обновляет size операцией += с EbmlElementSize(kMkvCueBlockNumber, block_number_)
285 Объявляет — const uint64 track_pos_size = EbmlMasterElementSize(kMkvCueTrackPositions, size) + size;
287 Объявляет — const uint64 payload_size = EbmlElementSize(kMkvCueTime, time_) + track_pos_size;
290 Возвращает payload_size
```

<a id="sym-472661"></a>

## mkvmuxer::CuePoint::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 293 · function

```
uint64 mkvmuxer::CuePoint::Size() const
```

AST · строки 293–296

```
294 Объявляет — const uint64 payload_size = PayloadSize();
295 Возвращает EbmlMasterElementSize(kMkvCuePoint, payload_size) + payload_size
```

<a id="sym-472662"></a>

## mkvmuxer::Cues::Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 302 · function

```
mkvmuxer::Cues::Cues()
```

AST · строки 302–306

```
303 Инициализирует — : cue_entries_capacity_(0), cue_entries_size_(0), cue_entries_(NULL), output_block_number_(true)
306 Пустое тело функции.
```

<a id="sym-472663"></a>

## mkvmuxer::Cues::~Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 308 · function

```
mkvmuxer::Cues::~Cues()
```

AST · строки 308–316

```
309 Если (cue_entries_)
310   Цикл — for (int32 i = 0; i < cue_entries_size_; ++i)
311     Объявляет — CuePoint* const cue = cue_entries_[i];
312     Операция — delete cue
314   Операция — delete[] cue_entries_
```

<a id="sym-472664"></a>

## mkvmuxer::Cues::AddCue

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 318 · function

```
bool mkvmuxer::Cues::AddCue(CuePoint * cue)
```

AST с фрагментами · строки 318–348

```
319 Если (!cue)
320   Возвращает false
322 Если ((cue_entries_size_ + 1) > cue_entries_capacity_)
324   Объявляет — const int32 new_capacity = (!cue_entries_capacity_) ? 2 : cue_entries_capacity_ * 2;
327   Если (new_capacity < 1)
328     Возвращает false
330   Объявляет — CuePoint** const cues = new (std::nothrow) CuePoint*[new_capacity];
332   Если (!cues)
333     Возвращает false
335   Цикл — for (int32 i = 0; i < cue_entries_size_; ++i)
336     Записывает в cues[i] значение cue_entries_[i]
339   Операция — delete[] cue_entries_
341   Записывает в cue_entries_ значение cues
342   Записывает в cue_entries_capacity_ значение new_capacity
345 Вызывает cue->set_output_block_number(output_block_number_)
346 Записывает в cue_entries_[cue_entries_size_++] значение cue
347 Возвращает true
```

<a id="sym-472665"></a>

## mkvmuxer::Cues::GetCueByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 350 · function

```
CuePoint * mkvmuxer::Cues::GetCueByIndex(int32 index) const
```

AST · строки 350–358

```
351 Если (cue_entries_ == NULL)
352   Возвращает NULL
354 Если (index >= cue_entries_size_)
355   Возвращает NULL
357 Возвращает cue_entries_[index]
```

<a id="sym-472666"></a>

## mkvmuxer::Cues::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 360 · function

```
uint64 mkvmuxer::Cues::Size()
```

AST · строки 360–366

```
361 Объявляет — uint64 size = 0;
362 Цикл — for (int32 i = 0; i < cue_entries_size_; ++i)
363   Обновляет size операцией += с GetCueByIndex(i)->Size()
364 Обновляет size операцией += с EbmlMasterElementSize(kMkvCues, size)
365 Возвращает size
```

<a id="sym-472667"></a>

## mkvmuxer::Cues::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 368 · function

```
bool mkvmuxer::Cues::Write(IMkvWriter * writer) const
```

AST · строки 368–404

```
369 Если (!writer)
370   Возвращает false
372 Объявляет — uint64 size = 0;
373 Цикл — for (int32 i = 0; i < cue_entries_size_; ++i)
374   Объявляет — const CuePoint* const cue = GetCueByIndex(i);
376   Если (!cue)
377     Возвращает false
379   Обновляет size операцией += с cue->Size()
382 Если (!WriteEbmlMasterElement(writer, kMkvCues, size))
383   Возвращает false
385 Объявляет — const int64 payload_position = writer->Position();
386 Если (payload_position < 0)
387   Возвращает false
389 Цикл — for (int32 i = 0; i < cue_entries_size_; ++i)
390   Объявляет — const CuePoint* const cue = GetCueByIndex(i);
392   Если (!cue->Write(writer))
393     Возвращает false
396 Объявляет — const int64 stop_position = writer->Position();
397 Если (stop_position < 0)
398   Возвращает false
400 Если (stop_position - payload_position != static_cast<int64>(size))
401   Возвращает false
403 Возвращает true
```

<a id="sym-472668"></a>

## mkvmuxer::ContentEncAESSettings::ContentEncAESSettings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 410 · function

```
mkvmuxer::ContentEncAESSettings::ContentEncAESSettings()
```

AST · строки 410–410

```
410 Инициализирует — : cipher_mode_(kCTR)
410 Пустое тело функции.
```

<a id="sym-472669"></a>

## mkvmuxer::ContentEncAESSettings::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 412 · function

```
uint64 mkvmuxer::ContentEncAESSettings::Size() const
```

AST · строки 412–417

```
413 Объявляет — const uint64 payload = PayloadSize();
414 Объявляет — const uint64 size = EbmlMasterElementSize(kMkvContentEncAESSettings, payload) + payload;
416 Возвращает size
```

<a id="sym-472670"></a>

## mkvmuxer::ContentEncAESSettings::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 419 · function

```
bool mkvmuxer::ContentEncAESSettings::Write(IMkvWriter * writer) const
```

AST · строки 419–438

```
420 Объявляет — const uint64 payload = PayloadSize();
422 Если (!WriteEbmlMasterElement(writer, kMkvContentEncAESSettings, payload))
423   Возвращает false
425 Объявляет — const int64 payload_position = writer->Position();
426 Если (payload_position < 0)
427   Возвращает false
429 Если (!WriteEbmlElement(writer, kMkvAESSettingsCipherMode, cipher_mode_))
430   Возвращает false
432 Объявляет — const int64 stop_position = writer->Position();
433 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(payload))
435   Возвращает false
437 Возвращает true
```

<a id="sym-472671"></a>

## mkvmuxer::ContentEncAESSettings::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 440 · function

```
uint64 mkvmuxer::ContentEncAESSettings::PayloadSize() const
```

AST · строки 440–443

```
441 Объявляет — uint64 size = EbmlElementSize(kMkvAESSettingsCipherMode, cipher_mode_);
442 Возвращает size
```

<a id="sym-472672"></a>

## mkvmuxer::ContentEncoding::ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 449 · function

```
mkvmuxer::ContentEncoding::ContentEncoding()
```

AST · строки 449–455

```
450 Инициализирует — : enc_algo_(5), enc_key_id_(NULL), encoding_order_(0), encoding_scope_(1), encoding_type_(1), enc_key_id_length_(0)
455 Пустое тело функции.
```

<a id="sym-472673"></a>

## mkvmuxer::ContentEncoding::~ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 457 · function

```
mkvmuxer::ContentEncoding::~ContentEncoding()
```

AST · строки 457–457

```
457 Операция — delete[] enc_key_id_
```

<a id="sym-472674"></a>

## mkvmuxer::ContentEncoding::SetEncryptionID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 459 · function

```
bool mkvmuxer::ContentEncoding::SetEncryptionID(const uint8 * id,uint64 length)
```

AST · строки 459–474

```
460 Если (!id || length < 1)
461   Возвращает false
463 Операция — delete[] enc_key_id_
465 Записывает в enc_key_id_ значение new (std::nothrow) uint8[static_cast<size_t>(length)]
467 Если (!enc_key_id_)
468   Возвращает false
470 Вызывает memcpy(enc_key_id_, id, static_cast<size_t>(length))
471 Записывает в enc_key_id_length_ значение length
473 Возвращает true
```

<a id="sym-472675"></a>

## mkvmuxer::ContentEncoding::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 476 · function

```
uint64 mkvmuxer::ContentEncoding::Size() const
```

AST · строки 476–483

```
477 Объявляет — const uint64 encryption_size = EncryptionSize();
478 Объявляет — const uint64 encoding_size = EncodingSize(0, encryption_size);
479 Объявляет — const uint64 encodings_size = EbmlMasterElementSize(kMkvContentEncoding, encoding_size) + encoding_size;
482 Возвращает encodings_size
```

<a id="sym-472676"></a>

## mkvmuxer::ContentEncoding::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 485 · function

```
bool mkvmuxer::ContentEncoding::Write(IMkvWriter * writer) const
```

AST · строки 485–521

```
486 Объявляет — const uint64 encryption_size = EncryptionSize();
487 Объявляет — const uint64 encoding_size = EncodingSize(0, encryption_size);
488 Объявляет — const uint64 size = EbmlMasterElementSize(kMkvContentEncoding, encoding_size) + encoding_size;
491 Объявляет — const int64 payload_position = writer->Position();
492 Если (payload_position < 0)
493   Возвращает false
495 Если (!WriteEbmlMasterElement(writer, kMkvContentEncoding, encoding_size))
496   Возвращает false
497 Если (!WriteEbmlElement(writer, kMkvContentEncodingOrder, encoding_order_))
498   Возвращает false
499 Если (!WriteEbmlElement(writer, kMkvContentEncodingScope, encoding_scope_))
500   Возвращает false
501 Если (!WriteEbmlElement(writer, kMkvContentEncodingType, encoding_type_))
502   Возвращает false
504 Если (!WriteEbmlMasterElement(writer, kMkvContentEncryption, encryption_size))
505   Возвращает false
506 Если (!WriteEbmlElement(writer, kMkvContentEncAlgo, enc_algo_))
507   Возвращает false
508 Если (!WriteEbmlElement(writer, kMkvContentEncKeyID, enc_key_id_, enc_key_id_length_))
510   Возвращает false
512 Если (!enc_aes_settings_.Write(writer))
513   Возвращает false
515 Объявляет — const int64 stop_position = writer->Position();
516 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
518   Возвращает false
520 Возвращает true
```

<a id="sym-472677"></a>

## mkvmuxer::ContentEncoding::EncodingSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 523 · function

```
uint64 mkvmuxer::ContentEncoding::EncodingSize(uint64 compresion_size,uint64 encryption_size) const
```

AST · строки 523–541

```
526 Если (compresion_size != 0)
527   Возвращает 0
529 Объявляет — uint64 encoding_size = 0;
531 Если (encryption_size > 0)
532   Обновляет encoding_size операцией += с EbmlMasterElementSize(kMkvContentEncryption, encryption_size) + encryption_size
536 Обновляет encoding_size операцией += с EbmlElementSize(kMkvContentEncodingType, encoding_type_)
537 Обновляет encoding_size операцией += с EbmlElementSize(kMkvContentEncodingScope, encoding_scope_)
538 Обновляет encoding_size операцией += с EbmlElementSize(kMkvContentEncodingOrder, encoding_order_)
540 Возвращает encoding_size
```

<a id="sym-472678"></a>

## mkvmuxer::ContentEncoding::EncryptionSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 543 · function

```
uint64 mkvmuxer::ContentEncoding::EncryptionSize() const
```

AST · строки 543–551

```
544 Объявляет — const uint64 aes_size = enc_aes_settings_.Size();
546 Объявляет — uint64 encryption_size = EbmlElementSize(kMkvContentEncKeyID, enc_key_id_, enc_key_id_length_);
548 Обновляет encryption_size операцией += с EbmlElementSize(kMkvContentEncAlgo, enc_algo_)
550 Возвращает encryption_size + aes_size
```

<a id="sym-472679"></a>

## mkvmuxer::Track::Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 557 · function

```
mkvmuxer::Track::Track(unsigned int * seed)
```

AST · строки 557–571

```
558 Инициализирует — : codec_id_(NULL), codec_private_(NULL), language_(NULL), max_block_additional_id_(0), name_(NULL), number_(0), type_(0), uid_(MakeUID(seed)), codec_delay_(0), seek_pre_roll_(0), default_duration_(0), codec_private_length_(0), content_encoding_entries_(NULL), content_encoding_entries_size_(0)
571 Пустое тело функции.
```

<a id="sym-472680"></a>

## mkvmuxer::Track::~Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 573 · function

```
mkvmuxer::Track::~Track()
```

AST · строки 573–586

```
574 Операция — delete[] codec_id_
575 Операция — delete[] codec_private_
576 Операция — delete[] language_
577 Операция — delete[] name_
579 Если (content_encoding_entries_)
580   Цикл — for (uint32 i = 0; i < content_encoding_entries_size_; ++i)
581     Объявляет — ContentEncoding* const encoding = content_encoding_entries_[i];
582     Операция — delete encoding
584   Операция — delete[] content_encoding_entries_
```

<a id="sym-472681"></a>

## mkvmuxer::Track::AddContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 588 · function

```
bool mkvmuxer::Track::AddContentEncoding()
```

AST с фрагментами · строки 588–613

```
589 Объявляет — const uint32 count = content_encoding_entries_size_ + 1;
591 Объявляет — ContentEncoding** const content_encoding_entries = new (std::nothrow) ContentEncoding*[count];
593 Если (!content_encoding_entries)
594   Возвращает false
596 Объявляет — ContentEncoding* const content_encoding = new (std::nothrow) ContentEncoding();
598 Если (!content_encoding)
599   Операция — delete[] content_encoding_entries
600   Возвращает false
603 Цикл — for (uint32 i = 0; i < content_encoding_entries_size_; ++i)
604   Записывает в content_encoding_entries[i] значение content_encoding_entries_[i]
607 Операция — delete[] content_encoding_entries_
609 Записывает в content_encoding_entries_ значение content_encoding_entries
610 Записывает в content_encoding_entries_[content_encoding_entries_size_] значение content_encoding
611 Записывает в content_encoding_entries_size_ значение count
612 Возвращает true
```

<a id="sym-472682"></a>

## mkvmuxer::Track::GetContentEncodingByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 615 · function

```
ContentEncoding * mkvmuxer::Track::GetContentEncodingByIndex(uint32 index) const
```

AST · строки 615–623

```
616 Если (content_encoding_entries_ == NULL)
617   Возвращает NULL
619 Если (index >= content_encoding_entries_size_)
620   Возвращает NULL
622 Возвращает content_encoding_entries_[index]
```

<a id="sym-472683"></a>

## mkvmuxer::Track::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 625 · function

```
uint64 mkvmuxer::Track::PayloadSize() const
```

AST · строки 625–660

```
626 Объявляет — uint64 size = EbmlElementSize(kMkvTrackNumber, number_);
627 Обновляет size операцией += с EbmlElementSize(kMkvTrackUID, uid_)
628 Обновляет size операцией += с EbmlElementSize(kMkvTrackType, type_)
629 Если (codec_id_)
630   Обновляет size операцией += с EbmlElementSize(kMkvCodecID, codec_id_)
631 Если (codec_private_)
632   Обновляет size операцией += с EbmlElementSize(kMkvCodecPrivate, codec_private_, codec_private_length_)
634 Если (language_)
635   Обновляет size операцией += с EbmlElementSize(kMkvLanguage, language_)
636 Если (name_)
637   Обновляет size операцией += с EbmlElementSize(kMkvName, name_)
638 Если (max_block_additional_id_)
639   Обновляет size операцией += с EbmlElementSize(kMkvMaxBlockAdditionID, max_block_additional_id_)
640 Если (codec_delay_)
641   Обновляет size операцией += с EbmlElementSize(kMkvCodecDelay, codec_delay_)
642 Если (seek_pre_roll_)
643   Обновляет size операцией += с EbmlElementSize(kMkvSeekPreRoll, seek_pre_roll_)
644 Если (default_duration_)
645   Обновляет size операцией += с EbmlElementSize(kMkvDefaultDuration, default_duration_)
647 Если (content_encoding_entries_size_ > 0)
648   Объявляет — uint64 content_encodings_size = 0;
649   Цикл — for (uint32 i = 0; i < content_encoding_entries_size_; ++i)
650     Объявляет — ContentEncoding* const encoding = content_encoding_entries_[i];
651     Обновляет content_encodings_size операцией += с encoding->Size()
654   Обновляет size операцией += с EbmlMasterElementSize(kMkvContentEncodings, content_encodings_size) + content_encodings_size
659 Возвращает size
```

<a id="sym-472684"></a>

## mkvmuxer::Track::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 662 · function

```
uint64 mkvmuxer::Track::Size() const
```

AST · строки 662–666

```
663 Объявляет — uint64 size = PayloadSize();
664 Обновляет size операцией += с EbmlMasterElementSize(kMkvTrackEntry, size)
665 Возвращает size
```

<a id="sym-472685"></a>

## mkvmuxer::Track::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 668 · function

```
bool mkvmuxer::Track::Write(IMkvWriter * writer) const
```

AST · строки 668–777

```
669 Если (!writer)
670   Возвращает false
673 Если (!type_ || !codec_id_)
674   Возвращает false
678 Объявляет — const uint64 payload_size = PayloadSize();
680 Если (!WriteEbmlMasterElement(writer, kMkvTrackEntry, payload_size))
681   Возвращает false
683 Объявляет — uint64 size = EbmlElementSize(kMkvTrackNumber, number_);
684 Обновляет size операцией += с EbmlElementSize(kMkvTrackUID, uid_)
685 Обновляет size операцией += с EbmlElementSize(kMkvTrackType, type_)
686 Если (codec_id_)
687   Обновляет size операцией += с EbmlElementSize(kMkvCodecID, codec_id_)
688 Если (codec_private_)
689   Обновляет size операцией += с EbmlElementSize(kMkvCodecPrivate, codec_private_, codec_private_length_)
691 Если (language_)
692   Обновляет size операцией += с EbmlElementSize(kMkvLanguage, language_)
693 Если (name_)
694   Обновляет size операцией += с EbmlElementSize(kMkvName, name_)
695 Если (max_block_additional_id_)
696   Обновляет size операцией += с EbmlElementSize(kMkvMaxBlockAdditionID, max_block_additional_id_)
697 Если (codec_delay_)
698   Обновляет size операцией += с EbmlElementSize(kMkvCodecDelay, codec_delay_)
699 Если (seek_pre_roll_)
700   Обновляет size операцией += с EbmlElementSize(kMkvSeekPreRoll, seek_pre_roll_)
701 Если (default_duration_)
702   Обновляет size операцией += с EbmlElementSize(kMkvDefaultDuration, default_duration_)
704 Объявляет — const int64 payload_position = writer->Position();
705 Если (payload_position < 0)
706   Возвращает false
708 Если (!WriteEbmlElement(writer, kMkvTrackNumber, number_))
709   Возвращает false
710 Если (!WriteEbmlElement(writer, kMkvTrackUID, uid_))
711   Возвращает false
712 Если (!WriteEbmlElement(writer, kMkvTrackType, type_))
713   Возвращает false
714 Если (max_block_additional_id_)
715   Если (!WriteEbmlElement(writer, kMkvMaxBlockAdditionID, max_block_additional_id_))
717     Возвращает false
720 Если (codec_delay_)
721   Если (!WriteEbmlElement(writer, kMkvCodecDelay, codec_delay_))
722     Возвращает false
724 Если (seek_pre_roll_)
725   Если (!WriteEbmlElement(writer, kMkvSeekPreRoll, seek_pre_roll_))
726     Возвращает false
728 Если (default_duration_)
729   Если (!WriteEbmlElement(writer, kMkvDefaultDuration, default_duration_))
730     Возвращает false
732 Если (codec_id_)
733   Если (!WriteEbmlElement(writer, kMkvCodecID, codec_id_))
734     Возвращает false
736 Если (codec_private_)
737   Если (!WriteEbmlElement(writer, kMkvCodecPrivate, codec_private_, codec_private_length_))
739     Возвращает false
741 Если (language_)
742   Если (!WriteEbmlElement(writer, kMkvLanguage, language_))
743     Возвращает false
745 Если (name_)
746   Если (!WriteEbmlElement(writer, kMkvName, name_))
747     Возвращает false
750 Объявляет — int64 stop_position = writer->Position();
751 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
753   Возвращает false
755 Если (content_encoding_entries_size_ > 0)
756   Объявляет — uint64 content_encodings_size = 0;
757   Цикл — for (uint32 i = 0; i < content_encoding_entries_size_; ++i)
758     Объявляет — ContentEncoding* const encoding = content_encoding_entries_[i];
759     Обновляет content_encodings_size операцией += с encoding->Size()
762   Если (!WriteEbmlMasterElement(writer, kMkvContentEncodings, content_encodings_size))
764     Возвращает false
766   Цикл — for (uint32 i = 0; i < content_encoding_entries_size_; ++i)
767     Объявляет — ContentEncoding* const encoding = content_encoding_entries_[i];
768     Если (!encoding->Write(writer))
769       Возвращает false
773 Записывает в stop_position значение writer->Position()
774 Если (stop_position < 0)
775   Возвращает false
776 Возвращает true
```

<a id="sym-472686"></a>

## mkvmuxer::Track::SetCodecPrivate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 779 · function

```
bool mkvmuxer::Track::SetCodecPrivate(const uint8 * codec_private,uint64 length)
```

AST · строки 779–794

```
780 Если (!codec_private || length < 1)
781   Возвращает false
783 Операция — delete[] codec_private_
785 Записывает в codec_private_ значение new (std::nothrow) uint8[static_cast<size_t>(length)]
787 Если (!codec_private_)
788   Возвращает false
790 Вызывает memcpy(codec_private_, codec_private, static_cast<size_t>(length))
791 Записывает в codec_private_length_ значение length
793 Возвращает true
```

<a id="sym-472687"></a>

## mkvmuxer::Track::set_codec_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 796 · function

```
void mkvmuxer::Track::set_codec_id(const char * codec_id)
```

AST · строки 796–810

```
797 Если (codec_id)
798   Операция — delete[] codec_id_
800   Объявляет — const size_t length = strlen(codec_id) + 1;
801   Записывает в codec_id_ значение new (std::nothrow) char[length]
802   Если (codec_id_)
803     Ветка препроцессора — #ifdef _MSC_VER
804       Вызывает strcpy_s(codec_id_, length, codec_id)
805       Ветка препроцессора — #else
806         Вызывает strcpy(codec_id_, codec_id)
```

<a id="sym-472688"></a>

## mkvmuxer::Track::set_language

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 813 · function

```
void mkvmuxer::Track::set_language(const char * language)
```

AST · строки 813–827

```
814 Если (language)
815   Операция — delete[] language_
817   Объявляет — const size_t length = strlen(language) + 1;
818   Записывает в language_ значение new (std::nothrow) char[length]
819   Если (language_)
820     Ветка препроцессора — #ifdef _MSC_VER
821       Вызывает strcpy_s(language_, length, language)
822       Ветка препроцессора — #else
823         Вызывает strcpy(language_, language)
```

<a id="sym-472689"></a>

## mkvmuxer::Track::set_name

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 829 · function

```
void mkvmuxer::Track::set_name(const char * name)
```

AST · строки 829–843

```
830 Если (name)
831   Операция — delete[] name_
833   Объявляет — const size_t length = strlen(name) + 1;
834   Записывает в name_ значение new (std::nothrow) char[length]
835   Если (name_)
836     Ветка препроцессора — #ifdef _MSC_VER
837       Вызывает strcpy_s(name_, length, name)
838       Ветка препроцессора — #else
839         Вызывает strcpy(name_, name)
```

<a id="sym-472690"></a>

## mkvmuxer::VideoTrack::VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 849 · function

```
mkvmuxer::VideoTrack::VideoTrack(unsigned int * seed)
```

AST · строки 849–861

```
850 Инициализирует — : Track(seed), display_height_(0), display_width_(0), crop_left_(0), crop_right_(0), crop_top_(0), crop_bottom_(0), frame_rate_(0.0), height_(0), stereo_mode_(0), alpha_mode_(0), width_(0)
861 Пустое тело функции.
```

<a id="sym-472691"></a>

## mkvmuxer::VideoTrack::~VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 863 · function

```
mkvmuxer::VideoTrack::~VideoTrack()
```

AST · строки 863–863

```
863 Пустое тело функции.
```

<a id="sym-472692"></a>

## mkvmuxer::VideoTrack::SetStereoMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 865 · function

```
bool mkvmuxer::VideoTrack::SetStereoMode(uint64 stereo_mode)
```

AST · строки 865–874

```
866 Если (stereo_mode != kMono && stereo_mode != kSideBySideLeftIsFirst && stereo_mode != kTopBottomRightIsFirst && stereo_mode != kTopBottomLeftIsFirst && stereo_mode != kSideBySideRightIsFirst)
870   Возвращает false
872 Записывает в stereo_mode_ значение stereo_mode
873 Возвращает true
```

<a id="sym-472693"></a>

## mkvmuxer::VideoTrack::SetAlphaMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 876 · function

```
bool mkvmuxer::VideoTrack::SetAlphaMode(uint64 alpha_mode)
```

AST · строки 876–882

```
877 Если (alpha_mode != kNoAlpha && alpha_mode != kAlpha)
878   Возвращает false
880 Записывает в alpha_mode_ значение alpha_mode
881 Возвращает true
```

<a id="sym-472694"></a>

## mkvmuxer::VideoTrack::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 884 · function

```
uint64 mkvmuxer::VideoTrack::PayloadSize() const
```

AST · строки 884–891

```
885 Объявляет — const uint64 parent_size = Track::PayloadSize();
887 Объявляет — uint64 size = VideoPayloadSize();
888 Обновляет size операцией += с EbmlMasterElementSize(kMkvVideo, size)
890 Возвращает parent_size + size
```

<a id="sym-472695"></a>

## mkvmuxer::VideoTrack::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 893 · function

```
bool mkvmuxer::VideoTrack::Write(IMkvWriter * writer) const
```

AST · строки 893–956

```
894 Если (!Track::Write(writer))
895   Возвращает false
897 Объявляет — const uint64 size = VideoPayloadSize();
899 Если (!WriteEbmlMasterElement(writer, kMkvVideo, size))
900   Возвращает false
902 Объявляет — const int64 payload_position = writer->Position();
903 Если (payload_position < 0)
904   Возвращает false
906 Если (!WriteEbmlElement(writer, kMkvPixelWidth, width_))
907   Возвращает false
908 Если (!WriteEbmlElement(writer, kMkvPixelHeight, height_))
909   Возвращает false
910 Если (display_width_ > 0)
911   Если (!WriteEbmlElement(writer, kMkvDisplayWidth, display_width_))
912     Возвращает false
914 Если (display_height_ > 0)
915   Если (!WriteEbmlElement(writer, kMkvDisplayHeight, display_height_))
916     Возвращает false
918 Если (crop_left_ > 0)
919   Если (!WriteEbmlElement(writer, kMkvPixelCropLeft, crop_left_))
920     Возвращает false
922 Если (crop_right_ > 0)
923   Если (!WriteEbmlElement(writer, kMkvPixelCropRight, crop_right_))
924     Возвращает false
926 Если (crop_top_ > 0)
927   Если (!WriteEbmlElement(writer, kMkvPixelCropTop, crop_top_))
928     Возвращает false
930 Если (crop_bottom_ > 0)
931   Если (!WriteEbmlElement(writer, kMkvPixelCropBottom, crop_bottom_))
932     Возвращает false
934 Если (stereo_mode_ > kMono)
935   Если (!WriteEbmlElement(writer, kMkvStereoMode, stereo_mode_))
936     Возвращает false
938 Если (alpha_mode_ > kNoAlpha)
939   Если (!WriteEbmlElement(writer, kMkvAlphaMode, alpha_mode_))
940     Возвращает false
942 Если (frame_rate_ > 0.0)
943   Если (!WriteEbmlElement(writer, kMkvFrameRate, static_cast<float>(frame_rate_)))
945     Возвращает false
949 Объявляет — const int64 stop_position = writer->Position();
950 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
952   Возвращает false
955 Возвращает true
```

<a id="sym-472696"></a>

## mkvmuxer::VideoTrack::VideoPayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 958 · function

```
uint64 mkvmuxer::VideoTrack::VideoPayloadSize() const
```

AST · строки 958–981

```
959 Объявляет — uint64 size = EbmlElementSize(kMkvPixelWidth, width_);
960 Обновляет size операцией += с EbmlElementSize(kMkvPixelHeight, height_)
961 Если (display_width_ > 0)
962   Обновляет size операцией += с EbmlElementSize(kMkvDisplayWidth, display_width_)
963 Если (display_height_ > 0)
964   Обновляет size операцией += с EbmlElementSize(kMkvDisplayHeight, display_height_)
965 Если (crop_left_ > 0)
966   Обновляет size операцией += с EbmlElementSize(kMkvPixelCropLeft, crop_left_)
967 Если (crop_right_ > 0)
968   Обновляет size операцией += с EbmlElementSize(kMkvPixelCropRight, crop_right_)
969 Если (crop_top_ > 0)
970   Обновляет size операцией += с EbmlElementSize(kMkvPixelCropTop, crop_top_)
971 Если (crop_bottom_ > 0)
972   Обновляет size операцией += с EbmlElementSize(kMkvPixelCropBottom, crop_bottom_)
973 Если (stereo_mode_ > kMono)
974   Обновляет size операцией += с EbmlElementSize(kMkvStereoMode, stereo_mode_)
975 Если (alpha_mode_ > kNoAlpha)
976   Обновляет size операцией += с EbmlElementSize(kMkvAlphaMode, alpha_mode_)
977 Если (frame_rate_ > 0.0)
978   Обновляет size операцией += с EbmlElementSize(kMkvFrameRate, static_cast<float>(frame_rate_))
980 Возвращает size
```

<a id="sym-472697"></a>

## mkvmuxer::AudioTrack::AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 987 · function

```
mkvmuxer::AudioTrack::AudioTrack(unsigned int * seed)
```

AST · строки 987–988

```
988 Инициализирует — : Track(seed), bit_depth_(0), channels_(1), sample_rate_(0.0)
988 Пустое тело функции.
```

<a id="sym-472698"></a>

## mkvmuxer::AudioTrack::~AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 990 · function

```
mkvmuxer::AudioTrack::~AudioTrack()
```

AST · строки 990–990

```
990 Пустое тело функции.
```

<a id="sym-472699"></a>

## mkvmuxer::AudioTrack::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 992 · function

```
uint64 mkvmuxer::AudioTrack::PayloadSize() const
```

AST · строки 992–1003

```
993 Объявляет — const uint64 parent_size = Track::PayloadSize();
995 Объявляет — uint64 size = EbmlElementSize(kMkvSamplingFrequency, static_cast<float>(sample_rate_));
997 Обновляет size операцией += с EbmlElementSize(kMkvChannels, channels_)
998 Если (bit_depth_ > 0)
999   Обновляет size операцией += с EbmlElementSize(kMkvBitDepth, bit_depth_)
1000 Обновляет size операцией += с EbmlMasterElementSize(kMkvAudio, size)
1002 Возвращает parent_size + size
```

<a id="sym-472700"></a>

## mkvmuxer::AudioTrack::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1005 · function

```
bool mkvmuxer::AudioTrack::Write(IMkvWriter * writer) const
```

AST · строки 1005–1038

```
1006 Если (!Track::Write(writer))
1007   Возвращает false
1010 Объявляет — uint64 size = EbmlElementSize(kMkvSamplingFrequency, static_cast<float>(sample_rate_));
1012 Обновляет size операцией += с EbmlElementSize(kMkvChannels, channels_)
1013 Если (bit_depth_ > 0)
1014   Обновляет size операцией += с EbmlElementSize(kMkvBitDepth, bit_depth_)
1016 Если (!WriteEbmlMasterElement(writer, kMkvAudio, size))
1017   Возвращает false
1019 Объявляет — const int64 payload_position = writer->Position();
1020 Если (payload_position < 0)
1021   Возвращает false
1023 Если (!WriteEbmlElement(writer, kMkvSamplingFrequency, static_cast<float>(sample_rate_)))
1025   Возвращает false
1026 Если (!WriteEbmlElement(writer, kMkvChannels, channels_))
1027   Возвращает false
1028 Если (bit_depth_ > 0)
1029   Если (!WriteEbmlElement(writer, kMkvBitDepth, bit_depth_))
1030     Возвращает false
1032 Объявляет — const int64 stop_position = writer->Position();
1033 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
1035   Возвращает false
1037 Возвращает true
```

<a id="sym-472701"></a>

## mkvmuxer::Tracks::Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1050 · function

```
mkvmuxer::Tracks::Tracks()
```

AST · строки 1050–1053

```
1051 Инициализирует — : track_entries_(NULL), track_entries_size_(0), wrote_tracks_(false)
1053 Пустое тело функции.
```

<a id="sym-472702"></a>

## mkvmuxer::Tracks::~Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1055 · function

```
mkvmuxer::Tracks::~Tracks()
```

AST · строки 1055–1063

```
1056 Если (track_entries_)
1057   Цикл — for (uint32 i = 0; i < track_entries_size_; ++i)
1058     Объявляет — Track* const track = track_entries_[i];
1059     Операция — delete track
1061   Операция — delete[] track_entries_
```

<a id="sym-472703"></a>

## mkvmuxer::Tracks::AddTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1065 · function

```
bool mkvmuxer::Tracks::AddTrack(Track * track,int32 number)
```

AST с фрагментами · строки 1065–1122

```
1066 Если (number < 0 || wrote_tracks_)
1067   Возвращает false
1074 Если (number > 0x7E)
1075   Возвращает false
1077 Объявляет — uint32 track_num = number;
1079 Если (track_num > 0)
1081   Цикл — for (uint32 i = 0; i < track_entries_size_; ++i)
1082     Если (track_entries_[i]->number() == track_num)
1083       Возвращает false
1087 Объявляет — const uint32 count = track_entries_size_ + 1;
1089 Объявляет — Track** const track_entries = new (std::nothrow) Track*[count];
1090 Если (!track_entries)
1091   Возвращает false
1093 Цикл — for (uint32 i = 0; i < track_entries_size_; ++i)
1094   Записывает в track_entries[i] значение track_entries_[i]
1097 Операция — delete[] track_entries_
1100 Если (track_num == 0)
1101   Записывает в track_num значение count
1104   Объявляет — bool exit = false;
1105   Тело цикла — do
1106     Записывает в exit значение true
1107     Цикл — for (uint32 i = 0; i < track_entries_size_; ++i)
1108       Если (track_entries[i]->number() == track_num)
1109         Операция — track_num++
1110         Записывает в exit значение false
1111         Выходит из ближайшего цикла или switch — break;
1105   Условие продолжения — (!exit)
1116 Вызывает track->set_number(track_num)
1118 Записывает в track_entries_ значение track_entries
1119 Записывает в track_entries_[track_entries_size_] значение track
1120 Записывает в track_entries_size_ значение count
1121 Возвращает true
```

<a id="sym-472704"></a>

## mkvmuxer::Tracks::GetTrackByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1124 · function

```
const Track * mkvmuxer::Tracks::GetTrackByIndex(uint32 index) const
```

AST · строки 1124–1132

```
1125 Если (track_entries_ == NULL)
1126   Возвращает NULL
1128 Если (index >= track_entries_size_)
1129   Возвращает NULL
1131 Возвращает track_entries_[index]
```

<a id="sym-472705"></a>

## mkvmuxer::Tracks::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1134 · function

```
Track * mkvmuxer::Tracks::GetTrackByNumber(uint64 track_number) const
```

AST · строки 1134–1142

```
1135 Объявляет — const int32 count = track_entries_size();
1136 Цикл — for (int32 i = 0; i < count; ++i)
1137   Если (track_entries_[i]->number() == track_number)
1138     Возвращает track_entries_[i]
1141 Возвращает NULL
```

<a id="sym-472706"></a>

## mkvmuxer::Tracks::TrackIsAudio

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1144 · function

```
bool mkvmuxer::Tracks::TrackIsAudio(uint64 track_number) const
```

AST · строки 1144–1151

```
1145 Объявляет — const Track* const track = GetTrackByNumber(track_number);
1147 Если (track->type() == kAudio)
1148   Возвращает true
1150 Возвращает false
```

<a id="sym-472707"></a>

## mkvmuxer::Tracks::TrackIsVideo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1153 · function

```
bool mkvmuxer::Tracks::TrackIsVideo(uint64 track_number) const
```

AST · строки 1153–1160

```
1154 Объявляет — const Track* const track = GetTrackByNumber(track_number);
1156 Если (track->type() == kVideo)
1157   Возвращает true
1159 Возвращает false
```

<a id="sym-472708"></a>

## mkvmuxer::Tracks::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1162 · function

```
bool mkvmuxer::Tracks::Write(IMkvWriter * writer) const
```

AST · строки 1162–1194

```
1163 Объявляет — uint64 size = 0;
1164 Объявляет — const int32 count = track_entries_size();
1165 Цикл — for (int32 i = 0; i < count; ++i)
1166   Объявляет — const Track* const track = GetTrackByIndex(i);
1168   Если (!track)
1169     Возвращает false
1171   Обновляет size операцией += с track->Size()
1174 Если (!WriteEbmlMasterElement(writer, kMkvTracks, size))
1175   Возвращает false
1177 Объявляет — const int64 payload_position = writer->Position();
1178 Если (payload_position < 0)
1179   Возвращает false
1181 Цикл — for (int32 i = 0; i < count; ++i)
1182   Объявляет — const Track* const track = GetTrackByIndex(i);
1183   Если (!track->Write(writer))
1184     Возвращает false
1187 Объявляет — const int64 stop_position = writer->Position();
1188 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
1190   Возвращает false
1192 Записывает в wrote_tracks_ значение true
1193 Возвращает true
```

<a id="sym-472709"></a>

## mkvmuxer::Chapter::set_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1200 · function

```
bool mkvmuxer::Chapter::set_id(const char * id)
```

Возвращает результат StrCpy с аргументами id, &id_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1200–1200

```
1200 Возвращает StrCpy(id, &id_)
```

<a id="sym-472710"></a>

## mkvmuxer::Chapter::set_time

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1202 · function

```
void mkvmuxer::Chapter::set_time(const Segment & segment,uint64 start_ns,uint64 end_ns)
```

AST · строки 1202–1207

```
1203 Объявляет — const SegmentInfo* const info = segment.GetSegmentInfo();
1204 Объявляет — const uint64 timecode_scale = info->timecode_scale();
1205 Записывает в start_timecode_ значение start_ns / timecode_scale
1206 Записывает в end_timecode_ значение end_ns / timecode_scale
```

<a id="sym-472711"></a>

## mkvmuxer::Chapter::add_string

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1209 · function

```
bool mkvmuxer::Chapter::add_string(const char * title,const char * language,const char * country)
```

AST · строки 1209–1227

```
1211 Если (!ExpandDisplaysArray())
1212   Возвращает false
1214 Объявляет — Display& d = displays_[displays_count_++];
1215 Вызывает d.Init()
1217 Если (!d.set_title(title))
1218   Возвращает false
1220 Если (!d.set_language(language))
1221   Возвращает false
1223 Если (!d.set_country(country))
1224   Возвращает false
1226 Возвращает true
```

<a id="sym-472712"></a>

## mkvmuxer::Chapter::Chapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1229 · function

```
mkvmuxer::Chapter::Chapter()
```

AST · строки 1229–1239

```
1229 Пустое тело функции.
```

<a id="sym-472713"></a>

## mkvmuxer::Chapter::~Chapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1241 · function

```
mkvmuxer::Chapter::~Chapter()
```

AST · строки 1241–1241

```
1241 Пустое тело функции.
```

<a id="sym-472714"></a>

## mkvmuxer::Chapter::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1243 · function

```
void mkvmuxer::Chapter::Init(unsigned int * seed)
```

AST · строки 1243–1251

```
1244 Записывает в id_ значение NULL
1245 Записывает в start_timecode_ значение 0
1246 Записывает в end_timecode_ значение 0
1247 Записывает в displays_ значение NULL
1248 Записывает в displays_size_ значение 0
1249 Записывает в displays_count_ значение 0
1250 Записывает в uid_ значение MakeUID(seed)
```

<a id="sym-472715"></a>

## mkvmuxer::Chapter::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1253 · function

```
void mkvmuxer::Chapter::ShallowCopy(Chapter * dst) const
```

AST · строки 1253–1261

```
1254 Записывает в dst->id_ значение id_
1255 Записывает в dst->start_timecode_ значение start_timecode_
1256 Записывает в dst->end_timecode_ значение end_timecode_
1257 Записывает в dst->uid_ значение uid_
1258 Записывает в dst->displays_ значение displays_
1259 Записывает в dst->displays_size_ значение displays_size_
1260 Записывает в dst->displays_count_ значение displays_count_
```

<a id="sym-472716"></a>

## mkvmuxer::Chapter::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1263 · function

```
void mkvmuxer::Chapter::Clear()
```

AST · строки 1263–1275

```
1264 Вызывает StrCpy(NULL, &id_)
1266 Цикл с условием — while (displays_count_ > 0)
1267   Объявляет — Display& d = displays_[--displays_count_];
1268   Вызывает d.Clear()
1271 Операция — delete[] displays_
1272 Записывает в displays_ значение NULL
1274 Записывает в displays_size_ значение 0
```

<a id="sym-472717"></a>

## mkvmuxer::Chapter::ExpandDisplaysArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1277 · function

```
bool mkvmuxer::Chapter::ExpandDisplaysArray()
```

AST · строки 1277–1297

```
1278 Если (displays_size_ > displays_count_)
1279   Возвращает true
1281 Объявляет — const int size = (displays_size_ == 0) ? 1 : 2 * displays_size_;
1283 Объявляет — Display* const displays = new (std::nothrow) Display[size];
1284 Если (displays == NULL)
1285   Возвращает false
1287 Цикл — for (int idx = 0; idx < displays_count_; ++idx)
1288   Записывает в displays[idx] значение displays_[idx]
1291 Операция — delete[] displays_
1293 Записывает в displays_ значение displays
1294 Записывает в displays_size_ значение size
1296 Возвращает true
```

<a id="sym-472718"></a>

## mkvmuxer::Chapter::WriteAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1299 · function

```
uint64 mkvmuxer::Chapter::WriteAtom(IMkvWriter * writer) const
```

AST · строки 1299–1346

```
1300 Объявляет — uint64 payload_size = EbmlElementSize(kMkvChapterStringUID, id_) + EbmlElementSize(kMkvChapterUID, uid_) + EbmlElementSize(kMkvChapterTimeStart, start_timecode_) + EbmlElementSize(kMkvChapterTimeEnd, end_timecode_);
1305 Цикл — for (int idx = 0; idx < displays_count_; ++idx)
1306   Объявляет — const Display& d = displays_[idx];
1307   Обновляет payload_size операцией += с d.WriteDisplay(NULL)
1310 Объявляет — const uint64 atom_size = EbmlMasterElementSize(kMkvChapterAtom, payload_size) + payload_size;
1313 Если (writer == NULL)
1314   Возвращает atom_size
1316 Объявляет — const int64 start = writer->Position();
1318 Если (!WriteEbmlMasterElement(writer, kMkvChapterAtom, payload_size))
1319   Возвращает 0
1321 Если (!WriteEbmlElement(writer, kMkvChapterStringUID, id_))
1322   Возвращает 0
1324 Если (!WriteEbmlElement(writer, kMkvChapterUID, uid_))
1325   Возвращает 0
1327 Если (!WriteEbmlElement(writer, kMkvChapterTimeStart, start_timecode_))
1328   Возвращает 0
1330 Если (!WriteEbmlElement(writer, kMkvChapterTimeEnd, end_timecode_))
1331   Возвращает 0
1333 Цикл — for (int idx = 0; idx < displays_count_; ++idx)
1334   Объявляет — const Display& d = displays_[idx];
1336   Если (!d.WriteDisplay(writer))
1337     Возвращает 0
1340 Объявляет — const int64 stop = writer->Position();
1342 Если (stop >= start && uint64(stop - start) != atom_size)
1343   Возвращает 0
1345 Возвращает atom_size
```

<a id="sym-472719"></a>

## mkvmuxer::Chapter::Display::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1348 · function

```
void mkvmuxer::Chapter::Display::Init()
```

Границы Ctags · строки 1348–1352

```
1349 Записывает в title_ значение NULL
1350 Записывает в language_ значение NULL
1351 Записывает в country_ значение NULL
```

<a id="sym-472720"></a>

## mkvmuxer::Chapter::Display::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1354 · function

```
void mkvmuxer::Chapter::Display::Clear()
```

Границы Ctags · строки 1354–1358

```
1355 Вызывает StrCpy(NULL, &title_)
1356 Вызывает StrCpy(NULL, &language_)
1357 Вызывает StrCpy(NULL, &country_)
```

<a id="sym-472721"></a>

## mkvmuxer::Chapter::Display::set_title

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1360 · function

```
bool mkvmuxer::Chapter::Display::set_title(const char * title)
```

Возвращает результат StrCpy с аргументами title, &title_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1360–1362

```
1361 Возвращает StrCpy(title, &title_)
```

<a id="sym-472722"></a>

## mkvmuxer::Chapter::Display::set_language

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1364 · function

```
bool mkvmuxer::Chapter::Display::set_language(const char * language)
```

Возвращает результат StrCpy с аргументами language, &language_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1364–1366

```
1365 Возвращает StrCpy(language, &language_)
```

<a id="sym-472723"></a>

## mkvmuxer::Chapter::Display::set_country

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1368 · function

```
bool mkvmuxer::Chapter::Display::set_country(const char * country)
```

Возвращает результат StrCpy с аргументами country, &country_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1368–1370

```
1369 Возвращает StrCpy(country, &country_)
```

<a id="sym-472724"></a>

## mkvmuxer::Chapter::Display::WriteDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1372 · function

```
uint64 mkvmuxer::Chapter::Display::WriteDisplay(IMkvWriter * writer) const
```

Границы Ctags · строки 1372–1411

```
1373 Объявляет — uint64 payload_size = EbmlElementSize(kMkvChapString, title_);
1375 Если (language_)
1376   Обновляет payload_size операцией += с EbmlElementSize(kMkvChapLanguage, language_)
1378 Если (country_)
1379   Обновляет payload_size операцией += с EbmlElementSize(kMkvChapCountry, country_)
1381 Объявляет — const uint64 display_size = EbmlMasterElementSize(kMkvChapterDisplay, payload_size) + payload_size;
1384 Если (writer == NULL)
1385   Возвращает display_size
1387 Объявляет — const int64 start = writer->Position();
1389 Если (!WriteEbmlMasterElement(writer, kMkvChapterDisplay, payload_size))
1390   Возвращает 0
1392 Если (!WriteEbmlElement(writer, kMkvChapString, title_))
1393   Возвращает 0
1395 Если (language_)
1396   Если (!WriteEbmlElement(writer, kMkvChapLanguage, language_))
1397     Возвращает 0
1400 Если (country_)
1401   Если (!WriteEbmlElement(writer, kMkvChapCountry, country_))
1402     Возвращает 0
1405 Объявляет — const int64 stop = writer->Position();
1407 Если (stop >= start && uint64(stop - start) != display_size)
1408   Возвращает 0
1410 Возвращает display_size
```

<a id="sym-472725"></a>

## mkvmuxer::Chapters::Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1417 · function

```
mkvmuxer::Chapters::Chapters()
```

AST · строки 1417–1417

```
1417 Инициализирует — : chapters_size_(0), chapters_count_(0), chapters_(NULL)
1417 Пустое тело функции.
```

<a id="sym-472726"></a>

## mkvmuxer::Chapters::~Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1419 · function

```
mkvmuxer::Chapters::~Chapters()
```

AST · строки 1419–1427

```
1420 Цикл с условием — while (chapters_count_ > 0)
1421   Объявляет — Chapter& chapter = chapters_[--chapters_count_];
1422   Вызывает chapter.Clear()
1425 Операция — delete[] chapters_
1426 Записывает в chapters_ значение NULL
```

<a id="sym-472727"></a>

## mkvmuxer::Chapters::Count

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1429 · function

```
int mkvmuxer::Chapters::Count() const
```

AST · строки 1429–1429

```
1429 Возвращает chapters_count_
```

<a id="sym-472728"></a>

## mkvmuxer::Chapters::AddChapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1431 · function

```
Chapter * mkvmuxer::Chapters::AddChapter(unsigned int * seed)
```

AST · строки 1431–1439

```
1432 Если (!ExpandChaptersArray())
1433   Возвращает NULL
1435 Объявляет — Chapter& chapter = chapters_[chapters_count_++];
1436 Вызывает chapter.Init(seed)
1438 Возвращает &chapter
```

<a id="sym-472729"></a>

## mkvmuxer::Chapters::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1441 · function

```
bool mkvmuxer::Chapters::Write(IMkvWriter * writer) const
```

AST · строки 1441–1461

```
1442 Если (writer == NULL)
1443   Возвращает false
1445 Объявляет — const uint64 payload_size = WriteEdition(NULL);
1447 Если (!WriteEbmlMasterElement(writer, kMkvChapters, payload_size))
1448   Возвращает false
1450 Объявляет — const int64 start = writer->Position();
1452 Если (WriteEdition(writer) == 0)
1453   Возвращает false
1455 Объявляет — const int64 stop = writer->Position();
1457 Если (stop >= start && uint64(stop - start) != payload_size)
1458   Возвращает false
1460 Возвращает true
```

<a id="sym-472730"></a>

## mkvmuxer::Chapters::ExpandChaptersArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1463 · function

```
bool mkvmuxer::Chapters::ExpandChaptersArray()
```

AST · строки 1463–1485

```
1464 Если (chapters_size_ > chapters_count_)
1465   Возвращает true
1467 Объявляет — const int size = (chapters_size_ == 0) ? 1 : 2 * chapters_size_;
1469 Объявляет — Chapter* const chapters = new (std::nothrow) Chapter[size];
1470 Если (chapters == NULL)
1471   Возвращает false
1473 Цикл — for (int idx = 0; idx < chapters_count_; ++idx)
1474   Объявляет — const Chapter& src = chapters_[idx];
1475   Объявляет — Chapter* const dst = chapters + idx;
1476   Вызывает src.ShallowCopy(dst)
1479 Операция — delete[] chapters_
1481 Записывает в chapters_ значение chapters
1482 Записывает в chapters_size_ значение size
1484 Возвращает true
```

<a id="sym-472731"></a>

## mkvmuxer::Chapters::WriteEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1487 · function

```
uint64 mkvmuxer::Chapters::WriteEdition(IMkvWriter * writer) const
```

AST · строки 1487–1520

```
1488 Объявляет — uint64 payload_size = 0;
1490 Цикл — for (int idx = 0; idx < chapters_count_; ++idx)
1491   Объявляет — const Chapter& chapter = chapters_[idx];
1492   Обновляет payload_size операцией += с chapter.WriteAtom(NULL)
1495 Объявляет — const uint64 edition_size = EbmlMasterElementSize(kMkvEditionEntry, payload_size) + payload_size;
1498 Если (writer == NULL)
1499   Возвращает edition_size
1501 Объявляет — const int64 start = writer->Position();
1503 Если (!WriteEbmlMasterElement(writer, kMkvEditionEntry, payload_size))
1504   Возвращает 0
1506 Цикл — for (int idx = 0; idx < chapters_count_; ++idx)
1507   Объявляет — const Chapter& chapter = chapters_[idx];
1509   Объявляет — const uint64 chapter_size = chapter.WriteAtom(writer);
1510   Если (chapter_size == 0)
1511     Возвращает 0
1514 Объявляет — const int64 stop = writer->Position();
1516 Если (stop >= start && uint64(stop - start) != edition_size)
1517   Возвращает 0
1519 Возвращает edition_size
```

<a id="sym-472732"></a>

## mkvmuxer::Tag::add_simple_tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1524 · function

```
bool mkvmuxer::Tag::add_simple_tag(const char * tag_name,const char * tag_string)
```

AST · строки 1524–1538

```
1525 Если (!ExpandSimpleTagsArray())
1526   Возвращает false
1528 Объявляет — SimpleTag& st = simple_tags_[simple_tags_count_++];
1529 Вызывает st.Init()
1531 Если (!st.set_tag_name(tag_name))
1532   Возвращает false
1534 Если (!st.set_tag_string(tag_string))
1535   Возвращает false
1537 Возвращает true
```

<a id="sym-472733"></a>

## mkvmuxer::Tag::Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1540 · function

```
mkvmuxer::Tag::Tag()
```

AST · строки 1540–1544

```
1541 Записывает в simple_tags_ значение NULL
1542 Записывает в simple_tags_size_ значение 0
1543 Записывает в simple_tags_count_ значение 0
```

<a id="sym-472734"></a>

## mkvmuxer::Tag::~Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1546 · function

```
mkvmuxer::Tag::~Tag()
```

AST · строки 1546–1546

```
1546 Пустое тело функции.
```

<a id="sym-472735"></a>

## mkvmuxer::Tag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1548 · function

```
void mkvmuxer::Tag::ShallowCopy(Tag * dst) const
```

AST · строки 1548–1552

```
1549 Записывает в dst->simple_tags_ значение simple_tags_
1550 Записывает в dst->simple_tags_size_ значение simple_tags_size_
1551 Записывает в dst->simple_tags_count_ значение simple_tags_count_
```

<a id="sym-472736"></a>

## mkvmuxer::Tag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1554 · function

```
void mkvmuxer::Tag::Clear()
```

AST · строки 1554–1564

```
1555 Цикл с условием — while (simple_tags_count_ > 0)
1556   Объявляет — SimpleTag& st = simple_tags_[--simple_tags_count_];
1557   Вызывает st.Clear()
1560 Операция — delete[] simple_tags_
1561 Записывает в simple_tags_ значение NULL
1563 Записывает в simple_tags_size_ значение 0
```

<a id="sym-472737"></a>

## mkvmuxer::Tag::ExpandSimpleTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1566 · function

```
bool mkvmuxer::Tag::ExpandSimpleTagsArray()
```

AST · строки 1566–1586

```
1567 Если (simple_tags_size_ > simple_tags_count_)
1568   Возвращает true
1570 Объявляет — const int size = (simple_tags_size_ == 0) ? 1 : 2 * simple_tags_size_;
1572 Объявляет — SimpleTag* const simple_tags = new (std::nothrow) SimpleTag[size];
1573 Если (simple_tags == NULL)
1574   Возвращает false
1576 Цикл — for (int idx = 0; idx < simple_tags_count_; ++idx)
1577   Записывает в simple_tags[idx] значение simple_tags_[idx]
1580 Операция — delete[] simple_tags_
1582 Записывает в simple_tags_ значение simple_tags
1583 Записывает в simple_tags_size_ значение size
1585 Возвращает true
```

<a id="sym-472738"></a>

## mkvmuxer::Tag::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1588 · function

```
uint64 mkvmuxer::Tag::Write(IMkvWriter * writer) const
```

AST · строки 1588–1620

```
1589 Объявляет — uint64 payload_size = 0;
1591 Цикл — for (int idx = 0; idx < simple_tags_count_; ++idx)
1592   Объявляет — const SimpleTag& st = simple_tags_[idx];
1593   Обновляет payload_size операцией += с st.Write(NULL)
1596 Объявляет — const uint64 tag_size = EbmlMasterElementSize(kMkvTag, payload_size) + payload_size;
1599 Если (writer == NULL)
1600   Возвращает tag_size
1602 Объявляет — const int64 start = writer->Position();
1604 Если (!WriteEbmlMasterElement(writer, kMkvTag, payload_size))
1605   Возвращает 0
1607 Цикл — for (int idx = 0; idx < simple_tags_count_; ++idx)
1608   Объявляет — const SimpleTag& st = simple_tags_[idx];
1610   Если (!st.Write(writer))
1611     Возвращает 0
1614 Объявляет — const int64 stop = writer->Position();
1616 Если (stop >= start && uint64(stop - start) != tag_size)
1617   Возвращает 0
1619 Возвращает tag_size
```

<a id="sym-472739"></a>

## mkvmuxer::Tag::SimpleTag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1624 · function

```
void mkvmuxer::Tag::SimpleTag::Init()
```

Границы Ctags · строки 1624–1627

```
1625 Записывает в tag_name_ значение NULL
1626 Записывает в tag_string_ значение NULL
```

<a id="sym-472740"></a>

## mkvmuxer::Tag::SimpleTag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1629 · function

```
void mkvmuxer::Tag::SimpleTag::Clear()
```

Границы Ctags · строки 1629–1632

```
1630 Вызывает StrCpy(NULL, &tag_name_)
1631 Вызывает StrCpy(NULL, &tag_string_)
```

<a id="sym-472741"></a>

## mkvmuxer::Tag::SimpleTag::set_tag_name

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1634 · function

```
bool mkvmuxer::Tag::SimpleTag::set_tag_name(const char * tag_name)
```

Возвращает результат StrCpy с аргументами tag_name, &tag_name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1634–1636

```
1635 Возвращает StrCpy(tag_name, &tag_name_)
```

<a id="sym-472742"></a>

## mkvmuxer::Tag::SimpleTag::set_tag_string

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1638 · function

```
bool mkvmuxer::Tag::SimpleTag::set_tag_string(const char * tag_string)
```

Возвращает результат StrCpy с аргументами tag_string, &tag_string_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1638–1640

```
1639 Возвращает StrCpy(tag_string, &tag_string_)
```

<a id="sym-472743"></a>

## mkvmuxer::Tag::SimpleTag::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1642 · function

```
uint64 mkvmuxer::Tag::SimpleTag::Write(IMkvWriter * writer) const
```

Границы Ctags · строки 1642–1670

```
1643 Объявляет — uint64 payload_size = EbmlElementSize(kMkvTagName, tag_name_);
1645 Обновляет payload_size операцией += с EbmlElementSize(kMkvTagString, tag_string_)
1647 Объявляет — const uint64 simple_tag_size = EbmlMasterElementSize(kMkvSimpleTag, payload_size) + payload_size;
1650 Если (writer == NULL)
1651   Возвращает simple_tag_size
1653 Объявляет — const int64 start = writer->Position();
1655 Если (!WriteEbmlMasterElement(writer, kMkvSimpleTag, payload_size))
1656   Возвращает 0
1658 Если (!WriteEbmlElement(writer, kMkvTagName, tag_name_))
1659   Возвращает 0
1661 Если (!WriteEbmlElement(writer, kMkvTagString, tag_string_))
1662   Возвращает 0
1664 Объявляет — const int64 stop = writer->Position();
1666 Если (stop >= start && uint64(stop - start) != simple_tag_size)
1667   Возвращает 0
1669 Возвращает simple_tag_size
```

<a id="sym-472744"></a>

## mkvmuxer::Tags::Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1674 · function

```
mkvmuxer::Tags::Tags()
```

AST · строки 1674–1674

```
1674 Инициализирует — : tags_size_(0), tags_count_(0), tags_(NULL)
1674 Пустое тело функции.
```

<a id="sym-472745"></a>

## mkvmuxer::Tags::~Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1676 · function

```
mkvmuxer::Tags::~Tags()
```

AST · строки 1676–1684

```
1677 Цикл с условием — while (tags_count_ > 0)
1678   Объявляет — Tag& tag = tags_[--tags_count_];
1679   Вызывает tag.Clear()
1682 Операция — delete[] tags_
1683 Записывает в tags_ значение NULL
```

<a id="sym-472746"></a>

## mkvmuxer::Tags::Count

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1686 · function

```
int mkvmuxer::Tags::Count() const
```

AST · строки 1686–1686

```
1686 Возвращает tags_count_
```

<a id="sym-472747"></a>

## mkvmuxer::Tags::AddTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1688 · function

```
Tag * mkvmuxer::Tags::AddTag()
```

AST · строки 1688–1695

```
1689 Если (!ExpandTagsArray())
1690   Возвращает NULL
1692 Объявляет — Tag& tag = tags_[tags_count_++];
1694 Возвращает &tag
```

<a id="sym-472748"></a>

## mkvmuxer::Tags::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1697 · function

```
bool mkvmuxer::Tags::Write(IMkvWriter * writer) const
```

AST · строки 1697–1727

```
1698 Если (writer == NULL)
1699   Возвращает false
1701 Объявляет — uint64 payload_size = 0;
1703 Цикл — for (int idx = 0; idx < tags_count_; ++idx)
1704   Объявляет — const Tag& tag = tags_[idx];
1705   Обновляет payload_size операцией += с tag.Write(NULL)
1708 Если (!WriteEbmlMasterElement(writer, kMkvTags, payload_size))
1709   Возвращает false
1711 Объявляет — const int64 start = writer->Position();
1713 Цикл — for (int idx = 0; idx < tags_count_; ++idx)
1714   Объявляет — const Tag& tag = tags_[idx];
1716   Объявляет — const uint64 tag_size = tag.Write(writer);
1717   Если (tag_size == 0)
1718     Возвращает 0
1721 Объявляет — const int64 stop = writer->Position();
1723 Если (stop >= start && uint64(stop - start) != payload_size)
1724   Возвращает false
1726 Возвращает true
```

<a id="sym-472749"></a>

## mkvmuxer::Tags::ExpandTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1729 · function

```
bool mkvmuxer::Tags::ExpandTagsArray()
```

AST · строки 1729–1751

```
1730 Если (tags_size_ > tags_count_)
1731   Возвращает true
1733 Объявляет — const int size = (tags_size_ == 0) ? 1 : 2 * tags_size_;
1735 Объявляет — Tag* const tags = new (std::nothrow) Tag[size];
1736 Если (tags == NULL)
1737   Возвращает false
1739 Цикл — for (int idx = 0; idx < tags_count_; ++idx)
1740   Объявляет — const Tag& src = tags_[idx];
1741   Объявляет — Tag* const dst = tags + idx;
1742   Вызывает src.ShallowCopy(dst)
1745 Операция — delete[] tags_
1747 Записывает в tags_ значение tags
1748 Записывает в tags_size_ значение size
1750 Возвращает true
```

<a id="sym-472750"></a>

## mkvmuxer::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1757 · function

```
mkvmuxer::Cluster::Cluster(uint64 timecode,int64 cues_pos,uint64 timecode_scale)
```

AST · строки 1757–1766

```
1758 Инициализирует — : blocks_added_(0), finalized_(false), header_written_(false), payload_size_(0), position_for_cues_(cues_pos), size_position_(-1), timecode_(timecode), timecode_scale_(timecode_scale), writer_(NULL)
1766 Пустое тело функции.
```

<a id="sym-472751"></a>

## mkvmuxer::Cluster::~Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1768 · function

```
mkvmuxer::Cluster::~Cluster()
```

AST · строки 1768–1768

```
1768 Пустое тело функции.
```

<a id="sym-472752"></a>

## mkvmuxer::Cluster::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1770 · function

```
bool mkvmuxer::Cluster::Init(IMkvWriter * ptr_writer)
```

AST · строки 1770–1776

```
1771 Если (!ptr_writer)
1772   Возвращает false
1774 Записывает в writer_ значение ptr_writer
1775 Возвращает true
```

<a id="sym-472753"></a>

## mkvmuxer::Cluster::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1778 · function

```
bool mkvmuxer::Cluster::AddFrame(const Frame * const frame)
```

Возвращает результат DoWriteFrame с аргументами frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1778

```
1778 Возвращает DoWriteFrame(frame)
```

<a id="sym-472754"></a>

## mkvmuxer::Cluster::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1780 · function

```
bool mkvmuxer::Cluster::AddFrame(const uint8 * data,uint64 length,uint64 track_number,uint64 abs_timecode,bool is_key)
```

AST · строки 1780–1789

```
1782 Объявляет — Frame frame;
1783 Если (!frame.Init(data, length))
1784   Возвращает false
1785 Вызывает frame.set_track_number(track_number)
1786 Вызывает frame.set_timestamp(abs_timecode)
1787 Вызывает frame.set_is_key(is_key)
1788 Возвращает DoWriteFrame(&frame)
```

<a id="sym-472755"></a>

## mkvmuxer::Cluster::AddFrameWithAdditional

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1791 · function

```
bool mkvmuxer::Cluster::AddFrameWithAdditional(const uint8 * data,uint64 length,const uint8 * additional,uint64 additional_length,uint64 add_id,uint64 track_number,uint64 abs_timecode,bool is_key)
```

AST · строки 1791–1808

```
1796 Если (!additional || additional_length == 0)
1797   Возвращает false
1799 Объявляет — Frame frame;
1800 Если (!frame.Init(data, length) || !frame.AddAdditionalData(additional, additional_length, add_id))
1802   Возвращает false
1804 Вызывает frame.set_track_number(track_number)
1805 Вызывает frame.set_timestamp(abs_timecode)
1806 Вызывает frame.set_is_key(is_key)
1807 Возвращает DoWriteFrame(&frame)
```

<a id="sym-472756"></a>

## mkvmuxer::Cluster::AddFrameWithDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1810 · function

```
bool mkvmuxer::Cluster::AddFrameWithDiscardPadding(const uint8 * data,uint64 length,int64 discard_padding,uint64 track_number,uint64 abs_timecode,bool is_key)
```

AST · строки 1810–1822

```
1814 Объявляет — Frame frame;
1815 Если (!frame.Init(data, length))
1816   Возвращает false
1817 Вызывает frame.set_discard_padding(discard_padding)
1818 Вызывает frame.set_track_number(track_number)
1819 Вызывает frame.set_timestamp(abs_timecode)
1820 Вызывает frame.set_is_key(is_key)
1821 Возвращает DoWriteFrame(&frame)
```

<a id="sym-472757"></a>

## mkvmuxer::Cluster::AddMetadata

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1824 · function

```
bool mkvmuxer::Cluster::AddMetadata(const uint8 * data,uint64 length,uint64 track_number,uint64 abs_timecode,uint64 duration_timecode)
```

AST · строки 1824–1834

```
1826 Объявляет — Frame frame;
1827 Если (!frame.Init(data, length))
1828   Возвращает false
1829 Вызывает frame.set_track_number(track_number)
1830 Вызывает frame.set_timestamp(abs_timecode)
1831 Вызывает frame.set_duration(duration_timecode)
1832 Вызывает frame.set_is_key(true)
1833 Возвращает DoWriteFrame(&frame)
```

<a id="sym-472758"></a>

## mkvmuxer::Cluster::AddPayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1836 · function

```
void mkvmuxer::Cluster::AddPayloadSize(uint64 size)
```

AST · строки 1836–1836

```
1836 Обновляет payload_size_ операцией += с size
```

<a id="sym-472759"></a>

## mkvmuxer::Cluster::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1838 · function

```
bool mkvmuxer::Cluster::Finalize()
```

AST · строки 1838–1858

```
1839 Если (!writer_ || finalized_ || size_position_ == -1)
1840   Возвращает false
1842 Если (writer_->Seekable())
1843   Объявляет — const int64 pos = writer_->Position();
1845   Если (writer_->Position(size_position_))
1846     Возвращает false
1848   Если (WriteUIntSize(writer_, payload_size(), 8))
1849     Возвращает false
1851   Если (writer_->Position(pos))
1852     Возвращает false
1855 Записывает в finalized_ значение true
1857 Возвращает true
```

<a id="sym-472760"></a>

## mkvmuxer::Cluster::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1860 · function

```
uint64 mkvmuxer::Cluster::Size() const
```

AST · строки 1860–1864

```
1861 Объявляет — const uint64 element_size = EbmlMasterElementSize(kMkvCluster, 0xFFFFFFFFFFFFFFFFULL) + payload_size_;
1863 Возвращает element_size
```

<a id="sym-472761"></a>

## mkvmuxer::Cluster::PreWriteBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1866 · function

```
bool mkvmuxer::Cluster::PreWriteBlock()
```

AST · строки 1866–1876

```
1867 Если (finalized_)
1868   Возвращает false
1870 Если (!header_written_)
1871   Если (!WriteClusterHeader())
1872     Возвращает false
1875 Возвращает true
```

<a id="sym-472762"></a>

## mkvmuxer::Cluster::PostWriteBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1878 · function

```
void mkvmuxer::Cluster::PostWriteBlock(uint64 element_size)
```

AST · строки 1878–1881

```
1879 Вызывает AddPayloadSize(element_size)
1880 Операция — ++blocks_added_
```

<a id="sym-472763"></a>

## mkvmuxer::Cluster::GetRelativeTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1883 · function

```
int64 mkvmuxer::Cluster::GetRelativeTimecode(int64 abs_timecode) const
```

AST · строки 1883–1892

```
1884 Объявляет — const int64 cluster_timecode = this->Cluster::timecode();
1885 Объявляет — const int64 rel_timecode = static_cast<int64>(abs_timecode) - cluster_timecode;
1888 Если (rel_timecode < 0 || rel_timecode > kMaxBlockTimecode)
1889   Возвращает -1
1891 Возвращает rel_timecode
```

<a id="sym-472764"></a>

## mkvmuxer::Cluster::DoWriteFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1894 · function

```
bool mkvmuxer::Cluster::DoWriteFrame(const Frame * const frame)
```

AST · строки 1894–1907

```
1895 Если (!frame || !frame->IsValid())
1896   Возвращает false
1898 Если (!PreWriteBlock())
1899   Возвращает false
1901 Объявляет — const uint64 element_size = WriteFrame(writer_, frame, this);
1902 Если (element_size == 0)
1903   Возвращает false
1905 Вызывает PostWriteBlock(element_size)
1906 Возвращает true
```

<a id="sym-472765"></a>

## mkvmuxer::Cluster::WriteClusterHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1909 · function

```
bool mkvmuxer::Cluster::WriteClusterHeader()
```

AST · строки 1909–1930

```
1910 Если (finalized_)
1911   Возвращает false
1913 Если (WriteID(writer_, kMkvCluster))
1914   Возвращает false
1917 Записывает в size_position_ значение writer_->Position()
1921 Если (SerializeInt(writer_, kEbmlUnknownValue, 8))
1922   Возвращает false
1924 Если (!WriteEbmlElement(writer_, kMkvTimecode, timecode()))
1925   Возвращает false
1926 Вызывает AddPayloadSize(EbmlElementSize(kMkvTimecode, timecode()))
1927 Записывает в header_written_ значение true
1929 Возвращает true
```

<a id="sym-472766"></a>

## mkvmuxer::SeekHead::SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1936 · function

```
mkvmuxer::SeekHead::SeekHead()
```

AST · строки 1936–1941

```
1936 Инициализирует — : start_pos_(0ULL)
1937 Цикл — for (int32 i = 0; i < kSeekEntryCount; ++i)
1938   Записывает в seek_entry_id_[i] значение 0
1939   Записывает в seek_entry_pos_[i] значение 0
```

<a id="sym-472767"></a>

## mkvmuxer::SeekHead::~SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1943 · function

```
mkvmuxer::SeekHead::~SeekHead()
```

AST · строки 1943–1943

```
1943 Пустое тело функции.
```

<a id="sym-472768"></a>

## mkvmuxer::SeekHead::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 1945 · function

```
bool mkvmuxer::SeekHead::Finalize(IMkvWriter * writer) const
```

AST · строки 1945–2004

```
1946 Если (writer->Seekable())
1947   Если (start_pos_ == -1)
1948     Возвращает false
1950   Объявляет — uint64 payload_size = 0;
1951   Объявляет — uint64 entry_size[kSeekEntryCount];
1953   Цикл — for (int32 i = 0; i < kSeekEntryCount; ++i)
1954     Если (seek_entry_id_[i] != 0)
1955       Записывает в entry_size[i] значение EbmlElementSize(kMkvSeekID, static_cast<uint64>(seek_entry_id_[i]))
1957       Обновляет entry_size[i] операцией += с EbmlElementSize(kMkvSeekPosition, seek_entry_pos_[i])
1959       Обновляет payload_size операцией += с EbmlMasterElementSize(kMkvSeek, entry_size[i]) + entry_size[i]
1965   Если (payload_size == 0)
1966     Возвращает true
1968   Объявляет — const int64 pos = writer->Position();
1969   Если (writer->Position(start_pos_))
1970     Возвращает false
1972   Если (!WriteEbmlMasterElement(writer, kMkvSeekHead, payload_size))
1973     Возвращает false
1975   Цикл — for (int32 i = 0; i < kSeekEntryCount; ++i)
1976     Если (seek_entry_id_[i] != 0)
1977       Если (!WriteEbmlMasterElement(writer, kMkvSeek, entry_size[i]))
1978         Возвращает false
1980       Если (!WriteEbmlElement(writer, kMkvSeekID, static_cast<uint64>(seek_entry_id_[i])))
1982         Возвращает false
1984       Если (!WriteEbmlElement(writer, kMkvSeekPosition, seek_entry_pos_[i]))
1985         Возвращает false
1989   Объявляет — const uint64 total_entry_size = kSeekEntryCount * MaxEntrySize();
1990   Объявляет — const uint64 total_size = EbmlMasterElementSize(kMkvSeekHead, total_entry_size) + total_entry_size;
1993   Объявляет — const int64 size_left = total_size - (writer->Position() - start_pos_);
1995   Объявляет — const uint64 bytes_written = WriteVoidElement(writer, size_left);
1996   Если (!bytes_written)
1997     Возвращает false
1999   Если (writer->Position(pos))
2000     Возвращает false
2003 Возвращает true
```

<a id="sym-472769"></a>

## mkvmuxer::SeekHead::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2006 · function

```
bool mkvmuxer::SeekHead::Write(IMkvWriter * writer)
```

AST · строки 2006–2017

```
2007 Объявляет — const uint64 entry_size = kSeekEntryCount * MaxEntrySize();
2008 Объявляет — const uint64 size = EbmlMasterElementSize(kMkvSeekHead, entry_size);
2010 Записывает в start_pos_ значение writer->Position()
2012 Объявляет — const uint64 bytes_written = WriteVoidElement(writer, size + entry_size);
2013 Если (!bytes_written)
2014   Возвращает false
2016 Возвращает true
```

<a id="sym-472770"></a>

## mkvmuxer::SeekHead::AddSeekEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2019 · function

```
bool mkvmuxer::SeekHead::AddSeekEntry(uint32 id,uint64 pos)
```

AST · строки 2019–2028

```
2020 Цикл — for (int32 i = 0; i < kSeekEntryCount; ++i)
2021   Если (seek_entry_id_[i] == 0)
2022     Записывает в seek_entry_id_[i] значение id
2023     Записывает в seek_entry_pos_[i] значение pos
2024     Возвращает true
2027 Возвращает false
```

<a id="sym-472771"></a>

## mkvmuxer::SeekHead::GetId

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2030 · function

```
uint32 mkvmuxer::SeekHead::GetId(int index) const
```

AST · строки 2030–2034

```
2031 Если (index < 0 || index >= kSeekEntryCount)
2032   Возвращает UINT_MAX
2033 Возвращает seek_entry_id_[index]
```

<a id="sym-472772"></a>

## mkvmuxer::SeekHead::GetPosition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2036 · function

```
uint64 mkvmuxer::SeekHead::GetPosition(int index) const
```

AST · строки 2036–2040

```
2037 Если (index < 0 || index >= kSeekEntryCount)
2038   Возвращает ULLONG_MAX
2039 Возвращает seek_entry_pos_[index]
```

<a id="sym-472773"></a>

## mkvmuxer::SeekHead::SetSeekEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2042 · function

```
bool mkvmuxer::SeekHead::SetSeekEntry(int index,uint32 id,uint64 position)
```

AST · строки 2042–2048

```
2043 Если (index < 0 || index >= kSeekEntryCount)
2044   Возвращает false
2045 Записывает в seek_entry_id_[index] значение id
2046 Записывает в seek_entry_pos_[index] значение position
2047 Возвращает true
```

<a id="sym-472774"></a>

## mkvmuxer::SeekHead::MaxEntrySize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2050 · function

```
uint64 mkvmuxer::SeekHead::MaxEntrySize() const
```

AST · строки 2050–2059

```
2051 Объявляет — const uint64 max_entry_payload_size = EbmlElementSize(kMkvSeekID, 0xffffffffULL) + EbmlElementSize(kMkvSeekPosition, 0xffffffffffffffffULL);
2054 Объявляет — const uint64 max_entry_size = EbmlMasterElementSize(kMkvSeek, max_entry_payload_size) + max_entry_payload_size;
2058 Возвращает max_entry_size
```

<a id="sym-472775"></a>

## mkvmuxer::SegmentInfo::SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2065 · function

```
mkvmuxer::SegmentInfo::SegmentInfo()
```

AST · строки 2065–2071

```
2066 Инициализирует — : duration_(-1.0), muxing_app_(NULL), timecode_scale_(1000000ULL), writing_app_(NULL), date_utc_(LLONG_MIN), duration_pos_(-1)
2071 Пустое тело функции.
```

<a id="sym-472776"></a>

## mkvmuxer::SegmentInfo::~SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2073 · function

```
mkvmuxer::SegmentInfo::~SegmentInfo()
```

AST · строки 2073–2076

```
2074 Операция — delete[] muxing_app_
2075 Операция — delete[] writing_app_
```

<a id="sym-472777"></a>

## mkvmuxer::SegmentInfo::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2078 · function

```
bool mkvmuxer::SegmentInfo::Init()
```

AST · строки 2078–2111

```
2079 Объявляет — int32 major;
2080 Объявляет — int32 minor;
2081 Объявляет — int32 build;
2082 Объявляет — int32 revision;
2083 Вызывает GetVersion(&major, &minor, &build, &revision)
2084 Объявляет — char temp[256];
2085 Ветка препроцессора — #ifdef _MSC_VER
2086   Вызывает sprintf_s(temp, sizeof(temp) / sizeof(temp[0]), "libwebm-%d.%d.%d.%d", major, minor, build, revision)
2088   Ветка препроцессора — #else
2089     Вызывает snprintf(temp, sizeof(temp) / sizeof(temp[0]), "libwebm-%d.%d.%d.%d", major, minor, build, revision)
2093 Объявляет — const size_t app_len = strlen(temp) + 1;
2095 Операция — delete[] muxing_app_
2097 Записывает в muxing_app_ значение new (std::nothrow) char[app_len]
2098 Если (!muxing_app_)
2099   Возвращает false
2101 Ветка препроцессора — #ifdef _MSC_VER
2102   Вызывает strcpy_s(muxing_app_, app_len, temp)
2103   Ветка препроцессора — #else
2104     Вызывает strcpy(muxing_app_, temp)
2107 Вызывает set_writing_app(temp)
2108 Если (!writing_app_)
2109   Возвращает false
2110 Возвращает true
```

<a id="sym-472778"></a>

## mkvmuxer::SegmentInfo::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2113 · function

```
bool mkvmuxer::SegmentInfo::Finalize(IMkvWriter * writer) const
```

AST · строки 2113–2137

```
2114 Если (!writer)
2115   Возвращает false
2117 Если (duration_ > 0.0)
2118   Если (writer->Seekable())
2119     Если (duration_pos_ == -1)
2120       Возвращает false
2122     Объявляет — const int64 pos = writer->Position();
2124     Если (writer->Position(duration_pos_))
2125       Возвращает false
2127     Если (!WriteEbmlElement(writer, kMkvDuration, static_cast<float>(duration_)))
2129       Возвращает false
2131     Если (writer->Position(pos))
2132       Возвращает false
2136 Возвращает true
```

<a id="sym-472779"></a>

## mkvmuxer::SegmentInfo::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2139 · function

```
bool mkvmuxer::SegmentInfo::Write(IMkvWriter * writer)
```

AST · строки 2139–2183

```
2140 Если (!writer || !muxing_app_ || !writing_app_)
2141   Возвращает false
2143 Объявляет — uint64 size = EbmlElementSize(kMkvTimecodeScale, timecode_scale_);
2144 Если (duration_ > 0.0)
2145   Обновляет size операцией += с EbmlElementSize(kMkvDuration, static_cast<float>(duration_))
2146 Если (date_utc_ != LLONG_MIN)
2147   Обновляет size операцией += с EbmlDateElementSize(kMkvDateUTC)
2148 Обновляет size операцией += с EbmlElementSize(kMkvMuxingApp, muxing_app_)
2149 Обновляет size операцией += с EbmlElementSize(kMkvWritingApp, writing_app_)
2151 Если (!WriteEbmlMasterElement(writer, kMkvInfo, size))
2152   Возвращает false
2154 Объявляет — const int64 payload_position = writer->Position();
2155 Если (payload_position < 0)
2156   Возвращает false
2158 Если (!WriteEbmlElement(writer, kMkvTimecodeScale, timecode_scale_))
2159   Возвращает false
2161 Если (duration_ > 0.0)
2163   Записывает в duration_pos_ значение writer->Position()
2165   Если (!WriteEbmlElement(writer, kMkvDuration, static_cast<float>(duration_)))
2166     Возвращает false
2169 Если (date_utc_ != LLONG_MIN)
2170   Вызывает WriteEbmlDateElement(writer, kMkvDateUTC, date_utc_)
2172 Если (!WriteEbmlElement(writer, kMkvMuxingApp, muxing_app_))
2173   Возвращает false
2174 Если (!WriteEbmlElement(writer, kMkvWritingApp, writing_app_))
2175   Возвращает false
2177 Объявляет — const int64 stop_position = writer->Position();
2178 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(size))
2180   Возвращает false
2182 Возвращает true
```

<a id="sym-472780"></a>

## mkvmuxer::SegmentInfo::set_muxing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2185 · function

```
void mkvmuxer::SegmentInfo::set_muxing_app(const char * app)
```

AST · строки 2185–2201

```
2186 Если (app)
2187   Объявляет — const size_t length = strlen(app) + 1;
2188   Объявляет — char* temp_str = new (std::nothrow) char[length];
2189   Если (!temp_str)
2190     Завершает вызов без значения
2192   Ветка препроцессора — #ifdef _MSC_VER
2193     Вызывает strcpy_s(temp_str, length, app)
2194     Ветка препроцессора — #else
2195       Вызывает strcpy(temp_str, app)
2198   Операция — delete[] muxing_app_
2199   Записывает в muxing_app_ значение temp_str
```

<a id="sym-472781"></a>

## mkvmuxer::SegmentInfo::set_writing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2203 · function

```
void mkvmuxer::SegmentInfo::set_writing_app(const char * app)
```

AST · строки 2203–2219

```
2204 Если (app)
2205   Объявляет — const size_t length = strlen(app) + 1;
2206   Объявляет — char* temp_str = new (std::nothrow) char[length];
2207   Если (!temp_str)
2208     Завершает вызов без значения
2210   Ветка препроцессора — #ifdef _MSC_VER
2211     Вызывает strcpy_s(temp_str, length, app)
2212     Ветка препроцессора — #else
2213       Вызывает strcpy(temp_str, app)
2216   Операция — delete[] writing_app_
2217   Записывает в writing_app_ значение temp_str
```

<a id="sym-472782"></a>

## mkvmuxer::Segment::Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2225 · function

```
mkvmuxer::Segment::Segment()
```

AST · строки 2225–2263

```
2226 Инициализирует — : chunk_count_(0), chunk_name_(NULL), chunk_writer_cluster_(NULL), chunk_writer_cues_(NULL), chunk_writer_header_(NULL), chunking_(false), chunking_base_name_(NULL), cluster_list_(NULL), cluster_list_capacity_(0), cluster_list_size_(0), cues_position_(kAfterClusters), cues_track_(0), force_new_cluster_(false), frames_(NULL), frames_capacity_(0), frames_size_(0), has_video_(false), header_written_(false), last_block_duration_(0), last_timestamp_(0), max_cluster_duration_(kDefaultMaxClusterDuration), max_cluster_size_(0), mode_(kFile), new_cuepoint_(false), output_cues_(true), payload_pos_(0), size_position_(0), doc_type_version_(kDefaultDocTypeVersion), doc_type_version_written_(0), writer_cluster_(NULL), writer_cues_(NULL), writer_header_(NULL)
2258 Объявляет — const time_t curr_time = time(NULL);
2259 Записывает в seed_ значение static_cast<unsigned int>(curr_time)
2260 Ветка препроцессора — #ifdef _WIN32
2261   Вызывает srand(seed_)
```

<a id="sym-472783"></a>

## mkvmuxer::Segment::~Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2265 · function

```
mkvmuxer::Segment::~Segment()
```

AST · строки 2265–2297

```
2266 Если (cluster_list_)
2267   Цикл — for (int32 i = 0; i < cluster_list_size_; ++i)
2268     Объявляет — Cluster* const cluster = cluster_list_[i];
2269     Операция — delete cluster
2271   Операция — delete[] cluster_list_
2274 Если (frames_)
2275   Цикл — for (int32 i = 0; i < frames_size_; ++i)
2276     Объявляет — Frame* const frame = frames_[i];
2277     Операция — delete frame
2279   Операция — delete[] frames_
2282 Операция — delete[] chunk_name_
2283 Операция — delete[] chunking_base_name_
2285 Если (chunk_writer_cluster_)
2286   Вызывает chunk_writer_cluster_->Close()
2287   Операция — delete chunk_writer_cluster_
2289 Если (chunk_writer_cues_)
2290   Вызывает chunk_writer_cues_->Close()
2291   Операция — delete chunk_writer_cues_
2293 Если (chunk_writer_header_)
2294   Вызывает chunk_writer_header_->Close()
2295   Операция — delete chunk_writer_header_
```

<a id="sym-472784"></a>

## mkvmuxer::Segment::MoveCuesBeforeClustersHelper

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2299 · function

```
void mkvmuxer::Segment::MoveCuesBeforeClustersHelper(uint64 diff,int32 index,uint64 * cues_size)
```

AST · строки 2299–2326

```
2301 Объявляет — CuePoint* const cue_point = cues_.GetCueByIndex(index);
2302 Если (cue_point == NULL)
2303   Завершает вызов без значения
2304 Объявляет — const uint64 old_cue_point_size = cue_point->Size();
2305 Объявляет — const uint64 cluster_pos = cue_point->cluster_pos() + diff;
2306 Вызывает cue_point->set_cluster_pos(cluster_pos)
2315 Объявляет — const uint64 cue_point_size_diff = cue_point->Size() - old_cue_point_size;
2316 Объявляет — const uint64 cue_size_diff = GetCodedUIntSize(*cues_size + cue_point_size_diff) - GetCodedUIntSize(*cues_size);
2319 Обновляет *cues_size операцией += с cue_point_size_diff
2320 Записывает в diff значение cue_size_diff + cue_point_size_diff
2321 Если (diff > 0)
2322   Цикл — for (int32 i = 0; i < cues_.cue_entries_size(); ++i)
2323     Вызывает MoveCuesBeforeClustersHelper(diff, i, cues_size)
```

<a id="sym-472785"></a>

## mkvmuxer::Segment::MoveCuesBeforeClusters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2328 · function

```
void mkvmuxer::Segment::MoveCuesBeforeClusters()
```

AST · строки 2328–2350

```
2329 Объявляет — const uint64 current_cue_size = cues_.Size();
2330 Объявляет — uint64 cue_size = 0;
2331 Цикл — for (int32 i = 0; i < cues_.cue_entries_size(); ++i)
2332   Обновляет cue_size операцией += с cues_.GetCueByIndex(i)->Size()
2333 Цикл — for (int32 i = 0; i < cues_.cue_entries_size(); ++i)
2334   Вызывает MoveCuesBeforeClustersHelper(current_cue_size, i, &cue_size)
2338 Объявляет — int32 cluster_index = 0;
2339 Объявляет — int32 cues_index = 0;
2340 Цикл — for (int32 i = 0; i < SeekHead::kSeekEntryCount; ++i)
2341   Если (seek_head_.GetId(i) == kMkvCluster)
2342     Записывает в cluster_index значение i
2343   Если (seek_head_.GetId(i) == kMkvCues)
2344     Записывает в cues_index значение i
2346 Вызывает seek_head_.SetSeekEntry(cues_index, kMkvCues, seek_head_.GetPosition(cluster_index))
2348 Вызывает seek_head_.SetSeekEntry(cluster_index, kMkvCluster, cues_.Size() + seek_head_.GetPosition(cues_index))
```

<a id="sym-472786"></a>

## mkvmuxer::Segment::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2352 · function

```
bool mkvmuxer::Segment::Init(IMkvWriter * ptr_writer)
```

AST · строки 2352–2360

```
2353 Если (!ptr_writer)
2354   Возвращает false
2356 Записывает в writer_cluster_ значение ptr_writer
2357 Записывает в writer_cues_ значение ptr_writer
2358 Записывает в writer_header_ значение ptr_writer
2359 Возвращает segment_info_.Init()
```

<a id="sym-472787"></a>

## mkvmuxer::Segment::CopyAndMoveCuesBeforeClusters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2362 · function

```
bool mkvmuxer::Segment::CopyAndMoveCuesBeforeClusters(mkvparser::IMkvReader * reader,IMkvWriter * writer)
```

AST · строки 2362–2396

```
2364 Если (!writer->Seekable() || chunking_)
2365   Возвращает false
2366 Объявляет — const int64 cluster_offset = cluster_list_[0]->size_position() - GetUIntSize(kMkvCluster);
2370 Если (!ChunkedCopy(reader, writer, 0, cluster_offset))
2371   Возвращает false
2374 Вызывает MoveCuesBeforeClusters()
2381 Если (!cues_.Write(writer) || !seek_head_.Finalize(writer))
2382   Возвращает false
2385 Если (!ChunkedCopy(reader, writer, cluster_offset, cluster_end_offset_ - cluster_offset))
2387   Возвращает false
2390 Объявляет — const int64 pos = writer->Position();
2391 Объявляет — const int64 segment_size = writer->Position() - payload_pos_;
2392 Если (writer->Position(size_position_) || WriteUIntSize(writer, segment_size, 8) || writer->Position(pos))
2394   Возвращает false
2395 Возвращает true
```

<a id="sym-472788"></a>

## mkvmuxer::Segment::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2398 · function

```
bool mkvmuxer::Segment::Finalize()
```

AST · строки 2398–2495

```
2399 Если (WriteFramesAll() < 0)
2400   Возвращает false
2402 Если (mode_ == kFile)
2403   Если (cluster_list_size_ > 0)
2405     Объявляет — Cluster* const old_cluster = cluster_list_[cluster_list_size_ - 1];
2407     Если (!old_cluster || !old_cluster->Finalize())
2408       Возвращает false
2411   Если (chunking_ && chunk_writer_cluster_)
2412     Вызывает chunk_writer_cluster_->Close()
2413     Операция — chunk_count_++
2416   Объявляет — const double duration = (static_cast<double>(last_timestamp_) + last_block_duration_) / segment_info_.timecode_scale();
2419   Вызывает segment_info_.set_duration(duration)
2420   Если (!segment_info_.Finalize(writer_header_))
2421     Возвращает false
2423   Если (output_cues_)
2424     Если (!seek_head_.AddSeekEntry(kMkvCues, MaxOffset()))
2425       Возвращает false
2427   Если (chunking_)
2428     Если (!chunk_writer_cues_)
2429       Возвращает false
2431     Объявляет — char* name = NULL;
2432     Если (!UpdateChunkName("cues", &name))
2433       Возвращает false
2435     Объявляет — const bool cues_open = chunk_writer_cues_->Open(name);
2436     Операция — delete[] name
2437     Если (!cues_open)
2438       Возвращает false
2441   Записывает в cluster_end_offset_ значение writer_cluster_->Position()
2444   Если (output_cues_)
2445     Если (!cues_.Write(writer_cues_))
2446       Возвращает false
2448   Если (!seek_head_.Finalize(writer_header_))
2449     Возвращает false
2451   Если (writer_header_->Seekable())
2452     Если (size_position_ == -1)
2453       Возвращает false
2455     Объявляет — const int64 segment_size = MaxOffset();
2456     Если (segment_size < 1)
2457       Возвращает false
2459     Объявляет — const int64 pos = writer_header_->Position();
2460     Вызывает UpdateDocTypeVersion()
2461     Если (doc_type_version_ != doc_type_version_written_)
2462       Если (writer_header_->Position(0))
2463         Возвращает false
2465       Если (!WriteEbmlHeader(writer_header_, doc_type_version_))
2466         Возвращает false
2467       Если (writer_header_->Position() != ebml_header_size_)
2468         Возвращает false
2470       Записывает в doc_type_version_written_ значение doc_type_version_
2473     Если (writer_header_->Position(size_position_))
2474       Возвращает false
2476     Если (WriteUIntSize(writer_header_, segment_size, 8))
2477       Возвращает false
2479     Если (writer_header_->Position(pos))
2480       Возвращает false
2483   Если (chunking_)
2486     Если (!chunk_writer_cues_ || !chunk_writer_header_)
2487       Возвращает false
2489     Вызывает chunk_writer_cues_->Close()
2490     Вызывает chunk_writer_header_->Close()
2494 Возвращает true
```

<a id="sym-472789"></a>

## mkvmuxer::Segment::AddTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2497 · function

```
Track * mkvmuxer::Segment::AddTrack(int32 number)
```

AST · строки 2497–2509

```
2498 Объявляет — Track* const track = new (std::nothrow) Track(&seed_);
2500 Если (!track)
2501   Возвращает NULL
2503 Если (!tracks_.AddTrack(track, number))
2504   Операция — delete track
2505   Возвращает NULL
2508 Возвращает track
```

<a id="sym-472790"></a>

## mkvmuxer::Segment::AddChapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2511 · function

```
Chapter * mkvmuxer::Segment::AddChapter()
```

Возвращает результат chapters_.AddChapter с аргументами &seed_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2511–2511

```
2511 Возвращает chapters_.AddChapter(&seed_)
```

<a id="sym-472791"></a>

## mkvmuxer::Segment::AddTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2513 · function

```
Tag * mkvmuxer::Segment::AddTag()
```

Возвращает результат tags_.AddTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2513–2513

```
2513 Возвращает tags_.AddTag()
```

<a id="sym-472792"></a>

## mkvmuxer::Segment::AddVideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2515 · function

```
uint64 mkvmuxer::Segment::AddVideoTrack(int32 width,int32 height,int32 number)
```

AST · строки 2515–2529

```
2516 Объявляет — VideoTrack* const track = new (std::nothrow) VideoTrack(&seed_);
2517 Если (!track)
2518   Возвращает 0
2520 Вызывает track->set_type(Tracks::kVideo)
2521 Вызывает track->set_codec_id(Tracks::kVp8CodecId)
2522 Вызывает track->set_width(width)
2523 Вызывает track->set_height(height)
2525 Вызывает tracks_.AddTrack(track, number)
2526 Записывает в has_video_ значение true
2528 Возвращает track->number()
```

<a id="sym-472793"></a>

## mkvmuxer::Segment::AddCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2531 · function

```
bool mkvmuxer::Segment::AddCuePoint(uint64 timestamp,uint64 track)
```

AST · строки 2531–2552

```
2532 Если (cluster_list_size_ < 1)
2533   Возвращает false
2535 Объявляет — const Cluster* const cluster = cluster_list_[cluster_list_size_ - 1];
2536 Если (!cluster)
2537   Возвращает false
2539 Объявляет — CuePoint* const cue = new (std::nothrow) CuePoint();
2540 Если (!cue)
2541   Возвращает false
2543 Вызывает cue->set_time(timestamp / segment_info_.timecode_scale())
2544 Вызывает cue->set_block_number(cluster->blocks_added())
2545 Вызывает cue->set_cluster_pos(cluster->position_for_cues())
2546 Вызывает cue->set_track(track)
2547 Если (!cues_.AddCue(cue))
2548   Возвращает false
2550 Записывает в new_cuepoint_ значение false
2551 Возвращает true
```

<a id="sym-472794"></a>

## mkvmuxer::Segment::AddAudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2554 · function

```
uint64 mkvmuxer::Segment::AddAudioTrack(int32 sample_rate,int32 channels,int32 number)
```

AST · строки 2554–2567

```
2555 Объявляет — AudioTrack* const track = new (std::nothrow) AudioTrack(&seed_);
2556 Если (!track)
2557   Возвращает 0
2559 Вызывает track->set_type(Tracks::kAudio)
2560 Вызывает track->set_codec_id(Tracks::kVorbisCodecId)
2561 Вызывает track->set_sample_rate(sample_rate)
2562 Вызывает track->set_channels(channels)
2564 Вызывает tracks_.AddTrack(track, number)
2566 Возвращает track->number()
```

<a id="sym-472795"></a>

## mkvmuxer::Segment::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2569 · function

```
bool mkvmuxer::Segment::AddFrame(const uint8 * data,uint64 length,uint64 track_number,uint64 timestamp,bool is_key)
```

AST · строки 2569–2581

```
2571 Если (!data)
2572   Возвращает false
2574 Объявляет — Frame frame;
2575 Если (!frame.Init(data, length))
2576   Возвращает false
2577 Вызывает frame.set_track_number(track_number)
2578 Вызывает frame.set_timestamp(timestamp)
2579 Вызывает frame.set_is_key(is_key)
2580 Возвращает AddGenericFrame(&frame)
```

<a id="sym-472796"></a>

## mkvmuxer::Segment::AddFrameWithAdditional

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2583 · function

```
bool mkvmuxer::Segment::AddFrameWithAdditional(const uint8 * data,uint64 length,const uint8 * additional,uint64 additional_length,uint64 add_id,uint64 track_number,uint64 timestamp,bool is_key)
```

AST · строки 2583–2600

```
2588 Если (!data || !additional)
2589   Возвращает false
2591 Объявляет — Frame frame;
2592 Если (!frame.Init(data, length) || !frame.AddAdditionalData(additional, additional_length, add_id))
2594   Возвращает false
2596 Вызывает frame.set_track_number(track_number)
2597 Вызывает frame.set_timestamp(timestamp)
2598 Вызывает frame.set_is_key(is_key)
2599 Возвращает AddGenericFrame(&frame)
```

<a id="sym-472797"></a>

## mkvmuxer::Segment::AddFrameWithDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2602 · function

```
bool mkvmuxer::Segment::AddFrameWithDiscardPadding(const uint8 * data,uint64 length,int64 discard_padding,uint64 track_number,uint64 timestamp,bool is_key)
```

AST · строки 2602–2617

```
2606 Если (!data)
2607   Возвращает false
2609 Объявляет — Frame frame;
2610 Если (!frame.Init(data, length))
2611   Возвращает false
2612 Вызывает frame.set_discard_padding(discard_padding)
2613 Вызывает frame.set_track_number(track_number)
2614 Вызывает frame.set_timestamp(timestamp)
2615 Вызывает frame.set_is_key(is_key)
2616 Возвращает AddGenericFrame(&frame)
```

<a id="sym-472798"></a>

## mkvmuxer::Segment::AddMetadata

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2619 · function

```
bool mkvmuxer::Segment::AddMetadata(const uint8 * data,uint64 length,uint64 track_number,uint64 timestamp_ns,uint64 duration_ns)
```

AST · строки 2619–2632

```
2621 Если (!data)
2622   Возвращает false
2624 Объявляет — Frame frame;
2625 Если (!frame.Init(data, length))
2626   Возвращает false
2627 Вызывает frame.set_track_number(track_number)
2628 Вызывает frame.set_timestamp(timestamp_ns)
2629 Вызывает frame.set_duration(duration_ns)
2630 Вызывает frame.set_is_key(true)
2631 Возвращает AddGenericFrame(&frame)
```

<a id="sym-472799"></a>

## mkvmuxer::Segment::AddGenericFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2634 · function

```
bool mkvmuxer::Segment::AddGenericFrame(const Frame * frame)
```

AST · строки 2634–2705

```
2635 Если (!frame)
2636   Возвращает false
2638 Если (!CheckHeaderInfo())
2639   Возвращает false
2642 Если (frame->timestamp() < last_timestamp_)
2643   Возвращает false
2646 Если (!tracks_.GetTrackByNumber(frame->track_number()))
2647   Возвращает false
2649 Если (frame->discard_padding() != 0)
2650   Записывает в doc_type_version_ значение 4
2655 Если (has_video_ && tracks_.TrackIsAudio(frame->track_number()) && !force_new_cluster_)
2657   Объявляет — Frame* const new_frame = new (std::nothrow) Frame();
2658   Если (!new_frame || !new_frame->CopyFrom(*frame))
2659     Возвращает false
2660   Возвращает QueueFrame(new_frame)
2663 Если (!DoNewClusterProcessing(frame->track_number(), frame->timestamp(), frame->is_key()))
2665   Возвращает false
2668 Если (cluster_list_size_ < 1)
2669   Возвращает false
2671 Объявляет — Cluster* const cluster = cluster_list_[cluster_list_size_ - 1];
2672 Если (!cluster)
2673   Возвращает false
2677 Объявляет — bool frame_created = false;
2678 Если (!frame->CanBeSimpleBlock() && !frame->is_key() && !frame->reference_block_timestamp_set())
2680   Объявляет — Frame* const new_frame = new (std::nothrow) Frame();
2681   Если (!new_frame->CopyFrom(*frame))
2682     Возвращает false
2683   Вызывает new_frame->set_reference_block_timestamp( last_track_timestamp_[frame->track_number() - 1])
2685   Записывает в frame значение new_frame
2686   Записывает в frame_created значение true
2689 Если (!cluster->AddFrame(frame))
2690   Возвращает false
2692 Если (new_cuepoint_ && cues_track_ == frame->track_number())
2693   Если (!AddCuePoint(frame->timestamp(), cues_track_))
2694     Возвращает false
2697 Записывает в last_timestamp_ значение frame->timestamp()
2698 Записывает в last_track_timestamp_[frame->track_number() - 1] значение frame->timestamp()
2699 Записывает в last_block_duration_ значение frame->duration()
2701 Если (frame_created)
2702   Операция — delete frame
2704 Возвращает true
```

<a id="sym-472800"></a>

## mkvmuxer::Segment::OutputCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2707 · function

```
void mkvmuxer::Segment::OutputCues(bool output_cues)
```

Выполняет присваивание output_cues_ из output_cues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2707–2707

```
2707 Записывает в output_cues_ значение output_cues
```

<a id="sym-472801"></a>

## mkvmuxer::Segment::SetChunking

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2709 · function

```
bool mkvmuxer::Segment::SetChunking(bool chunking,const char * filename)
```

AST · строки 2709–2786

```
2710 Если (chunk_count_ > 0)
2711   Возвращает false
2713 Если (chunking)
2714   Если (!filename)
2715     Возвращает false
2718   Если (chunking_ && !strcmp(filename, chunking_base_name_))
2719     Возвращает true
2721   Объявляет — const size_t name_length = strlen(filename) + 1;
2722   Объявляет — char* const temp = new (std::nothrow) char[name_length];
2723   Если (!temp)
2724     Возвращает false
2726   Ветка препроцессора — #ifdef _MSC_VER
2727     Вызывает strcpy_s(temp, name_length, filename)
2728     Ветка препроцессора — #else
2729       Вызывает strcpy(temp, filename)
2732   Операция — delete[] chunking_base_name_
2733   Записывает в chunking_base_name_ значение temp
2735   Если (!UpdateChunkName("chk", &chunk_name_))
2736     Возвращает false
2738   Если (!chunk_writer_cluster_)
2739     Записывает в chunk_writer_cluster_ значение new (std::nothrow) MkvWriter()
2740     Если (!chunk_writer_cluster_)
2741       Возвращает false
2744   Если (!chunk_writer_cues_)
2745     Записывает в chunk_writer_cues_ значение new (std::nothrow) MkvWriter()
2746     Если (!chunk_writer_cues_)
2747       Возвращает false
2750   Если (!chunk_writer_header_)
2751     Записывает в chunk_writer_header_ значение new (std::nothrow) MkvWriter()
2752     Если (!chunk_writer_header_)
2753       Возвращает false
2756   Если (!chunk_writer_cluster_->Open(chunk_name_))
2757     Возвращает false
2759   Объявляет — const size_t header_length = strlen(filename) + strlen(".hdr") + 1;
2760   Объявляет — char* const header = new (std::nothrow) char[header_length];
2761   Если (!header)
2762     Возвращает false
2764   Ветка препроцессора — #ifdef _MSC_VER
2765     Вызывает strcpy_s(header, header_length - strlen(".hdr"), chunking_base_name_)
2766     Вызывает strcat_s(header, header_length, ".hdr")
2767     Ветка препроцессора — #else
2768       Вызывает strcpy(header, chunking_base_name_)
2769       Вызывает strcat(header, ".hdr")
2771   Если (!chunk_writer_header_->Open(header))
2772     Операция — delete[] header
2773     Возвращает false
2776   Записывает в writer_cluster_ значение chunk_writer_cluster_
2777   Записывает в writer_cues_ значение chunk_writer_cues_
2778   Записывает в writer_header_ значение chunk_writer_header_
2780   Операция — delete[] header
2783 Записывает в chunking_ значение chunking
2785 Возвращает true
```

<a id="sym-472802"></a>

## mkvmuxer::Segment::CuesTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2788 · function

```
bool mkvmuxer::Segment::CuesTrack(uint64 track_number)
```

AST · строки 2788–2795

```
2789 Объявляет — const Track* const track = GetTrackByNumber(track_number);
2790 Если (!track)
2791   Возвращает false
2793 Записывает в cues_track_ значение track_number
2794 Возвращает true
```

<a id="sym-472803"></a>

## mkvmuxer::Segment::ForceNewClusterOnNextFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2797 · function

```
void mkvmuxer::Segment::ForceNewClusterOnNextFrame()
```

Выполняет присваивание force_new_cluster_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2797–2797

```
2797 Записывает в force_new_cluster_ значение true
```

<a id="sym-472804"></a>

## mkvmuxer::Segment::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2799 · function

```
Track * mkvmuxer::Segment::GetTrackByNumber(uint64 track_number) const
```

Возвращает результат tracks_.GetTrackByNumber с аргументами track_number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2799–2801

```
2800 Возвращает tracks_.GetTrackByNumber(track_number)
```

<a id="sym-472805"></a>

## mkvmuxer::Segment::WriteSegmentHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2803 · function

```
bool mkvmuxer::Segment::WriteSegmentHeader()
```

AST · строки 2803–2872

```
2804 Вызывает UpdateDocTypeVersion()
2807 Если (!WriteEbmlHeader(writer_header_, doc_type_version_))
2808   Возвращает false
2809 Записывает в doc_type_version_written_ значение doc_type_version_
2810 Записывает в ebml_header_size_ значение static_cast<int32>(writer_header_->Position())
2814 Если (WriteID(writer_header_, kMkvSegment))
2815   Возвращает false
2818 Записывает в size_position_ значение writer_header_->Position()
2823 Если (SerializeInt(writer_header_, kEbmlUnknownValue, 8))
2824   Возвращает false
2826 Записывает в payload_pos_ значение writer_header_->Position()
2828 Если (mode_ == kFile && writer_header_->Seekable())
2832   Вызывает segment_info_.set_duration(1.0)
2834   Если (!seek_head_.Write(writer_header_))
2835     Возвращает false
2838 Если (!seek_head_.AddSeekEntry(kMkvInfo, MaxOffset()))
2839   Возвращает false
2840 Если (!segment_info_.Write(writer_header_))
2841   Возвращает false
2843 Если (!seek_head_.AddSeekEntry(kMkvTracks, MaxOffset()))
2844   Возвращает false
2845 Если (!tracks_.Write(writer_header_))
2846   Возвращает false
2848 Если (chapters_.Count() > 0)
2849   Если (!seek_head_.AddSeekEntry(kMkvChapters, MaxOffset()))
2850     Возвращает false
2851   Если (!chapters_.Write(writer_header_))
2852     Возвращает false
2855 Если (tags_.Count() > 0)
2856   Если (!seek_head_.AddSeekEntry(kMkvTags, MaxOffset()))
2857     Возвращает false
2858   Если (!tags_.Write(writer_header_))
2859     Возвращает false
2862 Если (chunking_ && (mode_ == kLive || !writer_header_->Seekable()))
2863   Если (!chunk_writer_header_)
2864     Возвращает false
2866   Вызывает chunk_writer_header_->Close()
2869 Записывает в header_written_ значение true
2871 Возвращает true
```

<a id="sym-472806"></a>

## mkvmuxer::Segment::TestFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2877 · function

```
int mkvmuxer::Segment::TestFrame(uint64 track_number,uint64 frame_timestamp_ns,bool is_key) const
```

AST · строки 2877–2947

```
2879 Если (force_new_cluster_)
2880   Возвращает 1
2887 Если (cluster_list_size_ <= 0)
2888   Возвращает 1
2895 Объявляет — const uint64 timecode_scale = segment_info_.timecode_scale();
2896 Объявляет — const uint64 frame_timecode = frame_timestamp_ns / timecode_scale;
2898 Объявляет — const Cluster* const last_cluster = cluster_list_[cluster_list_size_ - 1];
2899 Объявляет — const uint64 last_cluster_timecode = last_cluster->timecode();
2906 Если (frame_timecode < last_cluster_timecode)
2907   Возвращает -1
2914 Объявляет — const int64 delta_timecode = frame_timecode - last_cluster_timecode;
2916 Если (delta_timecode > kMaxBlockTimecode)
2917   Возвращает 2
2923 Если (is_key && tracks_.TrackIsVideo(track_number))
2924   Возвращает 1
2930 Объявляет — const uint64 delta_ns = delta_timecode * timecode_scale;
2932 Если (max_cluster_duration_ > 0 && delta_ns >= max_cluster_duration_)
2933   Возвращает 1
2939 Объявляет — const uint64 cluster_size = last_cluster->payload_size();
2941 Если (max_cluster_size_ > 0 && cluster_size >= max_cluster_size_)
2942   Возвращает 1
2946 Возвращает 0
```

<a id="sym-472807"></a>

## mkvmuxer::Segment::MakeNewCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 2949 · function

```
bool mkvmuxer::Segment::MakeNewCluster(uint64 frame_timestamp_ns)
```

AST с фрагментами · строки 2949–3023

```
2950 Объявляет — const int32 new_size = cluster_list_size_ + 1;
2952 Если (new_size > cluster_list_capacity_)
2954   Объявляет — const int32 new_capacity = (cluster_list_capacity_ <= 0) ? 1 : cluster_list_capacity_ * 2;
2956   Объявляет — Cluster** const clusters = new (std::nothrow) Cluster*[new_capacity];
2958   Если (!clusters)
2959     Возвращает false
2961   Цикл — for (int32 i = 0; i < cluster_list_size_; ++i)
2962     Записывает в clusters[i] значение cluster_list_[i]
2965   Операция — delete[] cluster_list_
2967   Записывает в cluster_list_ значение clusters
2968   Записывает в cluster_list_capacity_ значение new_capacity
2971 Если (!WriteFramesLessThan(frame_timestamp_ns))
2972   Возвращает false
2974 Если (mode_ == kFile)
2975   Если (cluster_list_size_ > 0)
2977     Объявляет — Cluster* const old_cluster = cluster_list_[cluster_list_size_ - 1];
2979     Если (!old_cluster || !old_cluster->Finalize())
2980       Возвращает false
2983   Если (output_cues_)
2984     Записывает в new_cuepoint_ значение true
2987 Если (chunking_ && cluster_list_size_ > 0)
2988   Вызывает chunk_writer_cluster_->Close()
2989   Операция — chunk_count_++
2991   Если (!UpdateChunkName("chk", &chunk_name_))
2992     Возвращает false
2993   Если (!chunk_writer_cluster_->Open(chunk_name_))
2994     Возвращает false
2997 Объявляет — const uint64 timecode_scale = segment_info_.timecode_scale();
2998 Объявляет — const uint64 frame_timecode = frame_timestamp_ns / timecode_scale;
3000 Объявляет — uint64 cluster_timecode = frame_timecode;
3002 Если (frames_size_ > 0)
3003   Объявляет — const Frame* const f = frames_[0];
3004   Объявляет — const uint64 ns = f->timestamp();
3005   Объявляет — const uint64 tc = ns / timecode_scale;
3007   Если (tc < cluster_timecode)
3008     Записывает в cluster_timecode значение tc
3011 Объявляет — Cluster*& cluster = cluster_list_[cluster_list_size_];
3012 Объявляет — const int64 offset = MaxOffset();
3013 Записывает в cluster значение new (std::nothrow) Cluster(cluster_timecode, // NOLINT offset, segment_info_.timecode_scale())
3015 Если (!cluster)
3016   Возвращает false
3018 Если (!cluster->Init(writer_cluster_))
3019   Возвращает false
3021 Записывает в cluster_list_size_ значение new_size
3022 Возвращает true
```

<a id="sym-472808"></a>

## mkvmuxer::Segment::DoNewClusterProcessing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3025 · function

```
bool mkvmuxer::Segment::DoNewClusterProcessing(uint64 track_number,uint64 frame_timestamp_ns,bool is_key)
```

AST · строки 3025–3055

```
3027 Цикл — for (;;)
3030   Объявляет — const int result = TestFrame(track_number, frame_timestamp_ns, is_key);
3031   Если (result < 0)
3032     Возвращает false
3035   Записывает в force_new_cluster_ значение false
3038   Если (result > 0 && !MakeNewCluster(frame_timestamp_ns))
3039     Возвращает false
3042   Объявляет — const int frame_count = WriteFramesAll();
3043   Если (frame_count < 0)
3044     Возвращает false
3048   Если (result <= 1)
3049     Возвращает true
```

<a id="sym-472809"></a>

## mkvmuxer::Segment::CheckHeaderInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3057 · function

```
bool mkvmuxer::Segment::CheckHeaderInfo()
```

AST · строки 3057–3089

```
3058 Если (!header_written_)
3059   Если (!WriteSegmentHeader())
3060     Возвращает false
3062   Если (!seek_head_.AddSeekEntry(kMkvCluster, MaxOffset()))
3063     Возвращает false
3065   Если (output_cues_ && cues_track_ == 0)
3067     Цикл — for (uint32 i = 0; i < tracks_.track_entries_size(); ++i)
3068       Объявляет — const Track* const track = tracks_.GetTrackByIndex(i);
3069       Если (!track)
3070         Возвращает false
3072       Если (tracks_.TrackIsVideo(track->number()))
3073         Записывает в cues_track_ значение track->number()
3074         Выходит из ближайшего цикла или switch — break;
3079     Если (cues_track_ == 0)
3080       Объявляет — const Track* const track = tracks_.GetTrackByIndex(0);
3081       Если (!track)
3082         Возвращает false
3084       Записывает в cues_track_ значение track->number()
3088 Возвращает true
```

<a id="sym-472810"></a>

## mkvmuxer::Segment::UpdateDocTypeVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3091 · function

```
void mkvmuxer::Segment::UpdateDocTypeVersion()
```

AST · строки 3091–3102

```
3092 Цикл — for (uint32 index = 0; index < tracks_.track_entries_size(); ++index)
3093   Объявляет — const Track* track = tracks_.GetTrackByIndex(index);
3094   Если (track == NULL)
3095     Выходит из ближайшего цикла или switch — break;
3096   Если ((track->codec_delay() || track->seek_pre_roll()) && doc_type_version_ < 4)
3098     Записывает в doc_type_version_ значение 4
3099     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-472811"></a>

## mkvmuxer::Segment::UpdateChunkName

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3104 · function

```
bool mkvmuxer::Segment::UpdateChunkName(const char * ext,char ** name) const
```

AST с фрагментами · строки 3104–3132

```
3105 Если (!name || !ext)
3106   Возвращает false
3108 Объявляет — char ext_chk[64];
3109 Ветка препроцессора — #ifdef _MSC_VER
3110   Вызывает sprintf_s(ext_chk, sizeof(ext_chk), "_%06d.%s", chunk_count_, ext)
3111   Ветка препроцессора — #else
3112     Вызывает snprintf(ext_chk, sizeof(ext_chk), "_%06d.%s", chunk_count_, ext)
3115 Объявляет — const size_t length = strlen(chunking_base_name_) + strlen(ext_chk) + 1;
3116 Объявляет — char* const str = new (std::nothrow) char[length];
3117 Если (!str)
3118   Возвращает false
3120 Ветка препроцессора — #ifdef _MSC_VER
3121   Вызывает strcpy_s(str, length - strlen(ext_chk), chunking_base_name_)
3122   Вызывает strcat_s(str, length, ext_chk)
3123   Ветка препроцессора — #else
3124     Вызывает strcpy(str, chunking_base_name_)
3125     Вызывает strcat(str, ext_chk)
3128 Операция — delete[] * name
3129 Записывает в *name значение str
3131 Возвращает true
```

<a id="sym-472812"></a>

## mkvmuxer::Segment::MaxOffset

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3134 · function

```
int64 mkvmuxer::Segment::MaxOffset()
```

AST · строки 3134–3151

```
3135 Если (!writer_header_)
3136   Возвращает -1
3138 Объявляет — int64 offset = writer_header_->Position() - payload_pos_;
3140 Если (chunking_)
3141   Цикл — for (int32 i = 0; i < cluster_list_size_; ++i)
3142     Объявляет — Cluster* const cluster = cluster_list_[i];
3143     Обновляет offset операцией += с cluster->Size()
3146   Если (writer_cues_)
3147     Обновляет offset операцией += с writer_cues_->Position()
3150 Возвращает offset
```

<a id="sym-472813"></a>

## mkvmuxer::Segment::QueueFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3153 · function

```
bool mkvmuxer::Segment::QueueFrame(Frame * frame)
```

AST с фрагментами · строки 3153–3179

```
3154 Объявляет — const int32 new_size = frames_size_ + 1;
3156 Если (new_size > frames_capacity_)
3158   Объявляет — const int32 new_capacity = (!frames_capacity_) ? 2 : frames_capacity_ * 2;
3160   Если (new_capacity < 1)
3161     Возвращает false
3163   Объявляет — Frame** const frames = new (std::nothrow) Frame*[new_capacity];
3164   Если (!frames)
3165     Возвращает false
3167   Цикл — for (int32 i = 0; i < frames_size_; ++i)
3168     Записывает в frames[i] значение frames_[i]
3171   Операция — delete[] frames_
3172   Записывает в frames_ значение frames
3173   Записывает в frames_capacity_ значение new_capacity
3176 Записывает в frames_[frames_size_++] значение frame
3178 Возвращает true
```

<a id="sym-472814"></a>

## mkvmuxer::Segment::WriteFramesAll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3181 · function

```
int mkvmuxer::Segment::WriteFramesAll()
```

AST · строки 3181–3220

```
3182 Если (frames_ == NULL)
3183   Возвращает 0
3185 Если (cluster_list_size_ < 1)
3186   Возвращает -1
3188 Объявляет — Cluster* const cluster = cluster_list_[cluster_list_size_ - 1];
3190 Если (!cluster)
3191   Возвращает -1
3193 Цикл — for (int32 i = 0; i < frames_size_; ++i)
3194   Объявляет — Frame*& frame = frames_[i];
3197   Если (frame->discard_padding() != 0)
3198     Записывает в doc_type_version_ значение 4
3199   Если (!cluster->AddFrame(frame))
3200     Возвращает -1
3202   Если (new_cuepoint_ && cues_track_ == frame->track_number())
3203     Если (!AddCuePoint(frame->timestamp(), cues_track_))
3204       Возвращает -1
3207   Если (frame->timestamp() > last_timestamp_)
3208     Записывает в last_timestamp_ значение frame->timestamp()
3209     Записывает в last_track_timestamp_[frame->track_number() - 1] значение frame->timestamp()
3212   Операция — delete frame
3213   Записывает в frame значение NULL
3216 Объявляет — const int result = frames_size_;
3217 Записывает в frames_size_ значение 0
3219 Возвращает result
```

<a id="sym-472815"></a>

## mkvmuxer::Segment::WriteFramesLessThan

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.cpp, строка 3222 · function

```
bool mkvmuxer::Segment::WriteFramesLessThan(uint64 timestamp)
```

AST · строки 3222–3279

```
3226 Если (frames_size_ > 0 && cluster_list_size_ > 0)
3227   Если (!frames_)
3228     Возвращает false
3230   Объявляет — Cluster* const cluster = cluster_list_[cluster_list_size_ - 1];
3231   Если (!cluster)
3232     Возвращает false
3234   Объявляет — int32 shift_left = 0;
3238   Цикл — for (int32 i = 1; i < frames_size_; ++i)
3239     Объявляет — const Frame* const frame_curr = frames_[i];
3241     Если (frame_curr->timestamp() > timestamp)
3242       Выходит из ближайшего цикла или switch — break;
3244     Объявляет — const Frame* const frame_prev = frames_[i - 1];
3245     Если (frame_prev->discard_padding() != 0)
3246       Записывает в doc_type_version_ значение 4
3247     Если (!cluster->AddFrame(frame_prev))
3248       Возвращает false
3250     Если (new_cuepoint_ && cues_track_ == frame_prev->track_number())
3251       Если (!AddCuePoint(frame_prev->timestamp(), cues_track_))
3252         Возвращает false
3255     Операция — ++shift_left
3256     Если (frame_prev->timestamp() > last_timestamp_)
3257       Записывает в last_timestamp_ значение frame_prev->timestamp()
3258       Записывает в last_track_timestamp_[frame_prev->track_number() - 1] значение frame_prev->timestamp()
3262     Операция — delete frame_prev
3265   Если (shift_left > 0)
3266     Если (shift_left >= frames_size_)
3267       Возвращает false
3269     Объявляет — const int32 new_frames_size = frames_size_ - shift_left;
3270     Цикл — for (int32 i = 0; i < new_frames_size; ++i)
3271       Записывает в frames_[i] значение frames_[i + shift_left]
3274     Записывает в frames_size_ значение new_frames_size
3278 Возвращает true
```

<a id="sym-472816"></a>

## mkvmuxer::IMkvWriter::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 33 · prototype

```
int32 mkvmuxer::IMkvWriter::Write(const void * buf,uint32 len)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-472817"></a>

## mkvmuxer::IMkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 37 · prototype

```
int64 mkvmuxer::IMkvWriter::Position() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-472818"></a>

## mkvmuxer::IMkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 40 · prototype

```
int32 mkvmuxer::IMkvWriter::Position(int64 position)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-472819"></a>

## mkvmuxer::IMkvWriter::Seekable

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 43 · prototype

```
bool mkvmuxer::IMkvWriter::Seekable() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-472820"></a>

## mkvmuxer::IMkvWriter::ElementStartNotify

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 50 · prototype

```
void mkvmuxer::IMkvWriter::ElementStartNotify(uint64 element_id,int64 position)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-472821"></a>

## mkvmuxer::IMkvWriter::IMkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 53 · prototype

```
mkvmuxer::IMkvWriter::IMkvWriter()
```

[Разбор связанной реализации](symbols-0473.md#sym-472644)

<a id="sym-472822"></a>

## mkvmuxer::IMkvWriter::~IMkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 54 · prototype

```
mkvmuxer::IMkvWriter::~IMkvWriter()
```

[Разбор связанной реализации](symbols-0473.md#sym-472645)

<a id="sym-472823"></a>

## mkvmuxer::IMkvWriter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 57 · prototype

```
mkvmuxer::IMkvWriter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(IMkvWriter)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472824"></a>

## mkvmuxer::WriteEbmlHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 62 · prototype

```
bool mkvmuxer::WriteEbmlHeader(IMkvWriter * writer,uint64 doc_type_version)
```

[Разбор связанной реализации](symbols-0473.md#sym-472646)

Комментарий исходника

```
Writes out the EBML header for a WebM file. This function must be called
before any other libwebm writing functions are called.
```

<a id="sym-472825"></a>

## mkvmuxer::WriteEbmlHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 66 · prototype

```
bool mkvmuxer::WriteEbmlHeader(IMkvWriter * writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472647)

Комментарий исходника

```
Deprecated. Writes out EBML header with doc_type_version as
kDefaultDocTypeVersion. Exists for backward compatibility.
```

<a id="sym-472826"></a>

## mkvmuxer::ChunkedCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 69 · prototype

```
bool mkvmuxer::ChunkedCopy(mkvparser::IMkvReader * source,IMkvWriter * dst,int64 start,int64 size)
```

Комментарий исходника

```
Copies in Chunk from source to destination between the given byte positions
```

<a id="sym-472827"></a>

## mkvmuxer::Frame::Frame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 76 · prototype

```
mkvmuxer::Frame::Frame()
```

[Разбор связанной реализации](symbols-0473.md#sym-472649)

<a id="sym-472828"></a>

## mkvmuxer::Frame::~Frame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 77 · prototype

```
mkvmuxer::Frame::~Frame()
```

[Разбор связанной реализации](symbols-0473.md#sym-472650)

<a id="sym-472829"></a>

## mkvmuxer::Frame::CopyFrom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 81 · prototype

```
bool mkvmuxer::Frame::CopyFrom(const Frame & frame)
```

[Разбор связанной реализации](symbols-0473.md#sym-472651)

Комментарий исходника

```
Sets this frame's contents based on |frame|. Returns true on success. On
failure, this frame's existing contents may be lost.
```

<a id="sym-472830"></a>

## mkvmuxer::Frame::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 84 · prototype

```
bool mkvmuxer::Frame::Init(const uint8 * frame,uint64 length)
```

[Разбор связанной реализации](symbols-0473.md#sym-472652)

Комментарий исходника

```
Copies |frame| data into |frame_|. Returns true on success.
```

<a id="sym-472831"></a>

## mkvmuxer::Frame::AddAdditionalData

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 87 · prototype

```
bool mkvmuxer::Frame::AddAdditionalData(const uint8 * additional,uint64 length,uint64 add_id)
```

[Разбор связанной реализации](symbols-0473.md#sym-472653)

Комментарий исходника

```
Copies |additional| data into |additional_|. Returns true on success.
```

<a id="sym-472832"></a>

## mkvmuxer::Frame::IsValid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 90 · prototype

```
bool mkvmuxer::Frame::IsValid() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472654)

Комментарий исходника

```
Returns true if the frame has valid parameters.
```

<a id="sym-472833"></a>

## mkvmuxer::Frame::CanBeSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 94 · prototype

```
bool mkvmuxer::Frame::CanBeSimpleBlock() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472655)

Комментарий исходника

```
Returns true if the frame can be written as a SimpleBlock based on current
parameters.
```

<a id="sym-472834"></a>

## mkvmuxer::Frame::add_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 96 · function

```
uint64 mkvmuxer::Frame::add_id() const
```

AST · строки 96–96

```
96 Возвращает add_id_
```

<a id="sym-472835"></a>

## mkvmuxer::Frame::additional

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 97 · function

```
const uint8 * mkvmuxer::Frame::additional() const
```

AST · строки 97–97

```
97 Возвращает additional_
```

<a id="sym-472836"></a>

## mkvmuxer::Frame::additional_length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 98 · function

```
uint64 mkvmuxer::Frame::additional_length() const
```

AST · строки 98–98

```
98 Возвращает additional_length_
```

<a id="sym-472837"></a>

## mkvmuxer::Frame::set_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 99 · function

```
void mkvmuxer::Frame::set_duration(uint64 duration)
```

Выполняет присваивание duration_ из duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в duration_ значение duration
```

<a id="sym-472838"></a>

## mkvmuxer::Frame::duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 100 · function

```
uint64 mkvmuxer::Frame::duration() const
```

AST · строки 100–100

```
100 Возвращает duration_
```

<a id="sym-472839"></a>

## mkvmuxer::Frame::frame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 101 · function

```
const uint8 * mkvmuxer::Frame::frame() const
```

AST · строки 101–101

```
101 Возвращает frame_
```

<a id="sym-472840"></a>

## mkvmuxer::Frame::set_is_key

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 102 · function

```
void mkvmuxer::Frame::set_is_key(bool key)
```

Выполняет присваивание is_key_ из key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в is_key_ значение key
```

<a id="sym-472841"></a>

## mkvmuxer::Frame::is_key

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 103 · function

```
bool mkvmuxer::Frame::is_key() const
```

AST · строки 103–103

```
103 Возвращает is_key_
```

<a id="sym-472842"></a>

## mkvmuxer::Frame::length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 104 · function

```
uint64 mkvmuxer::Frame::length() const
```

AST · строки 104–104

```
104 Возвращает length_
```

<a id="sym-472843"></a>

## mkvmuxer::Frame::set_track_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 105 · function

```
void mkvmuxer::Frame::set_track_number(uint64 track_number)
```

Выполняет присваивание track_number_ из track_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в track_number_ значение track_number
```

<a id="sym-472844"></a>

## mkvmuxer::Frame::track_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 106 · function

```
uint64 mkvmuxer::Frame::track_number() const
```

AST · строки 106–106

```
106 Возвращает track_number_
```

<a id="sym-472845"></a>

## mkvmuxer::Frame::set_timestamp

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 107 · function

```
void mkvmuxer::Frame::set_timestamp(uint64 timestamp)
```

Выполняет присваивание timestamp_ из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в timestamp_ значение timestamp
```

<a id="sym-472846"></a>

## mkvmuxer::Frame::timestamp

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 108 · function

```
uint64 mkvmuxer::Frame::timestamp() const
```

AST · строки 108–108

```
108 Возвращает timestamp_
```

<a id="sym-472847"></a>

## mkvmuxer::Frame::set_discard_padding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 109 · function

```
void mkvmuxer::Frame::set_discard_padding(int64 discard_padding)
```

Выполняет присваивание discard_padding_ из discard_padding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–111

```
110 Записывает в discard_padding_ значение discard_padding
```

<a id="sym-472848"></a>

## mkvmuxer::Frame::discard_padding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 112 · function

```
int64 mkvmuxer::Frame::discard_padding() const
```

AST · строки 112–112

```
112 Возвращает discard_padding_
```

<a id="sym-472849"></a>

## mkvmuxer::Frame::set_reference_block_timestamp

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 113 · prototype

```
void mkvmuxer::Frame::set_reference_block_timestamp(int64 reference_block_timestamp)
```

[Разбор связанной реализации](symbols-0473.md#sym-472656)

<a id="sym-472850"></a>

## mkvmuxer::Frame::reference_block_timestamp

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 114 · function

```
int64 mkvmuxer::Frame::reference_block_timestamp() const
```

AST · строки 114–114

```
114 Возвращает reference_block_timestamp_
```

<a id="sym-472851"></a>

## mkvmuxer::Frame::reference_block_timestamp_set

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 115 · function

```
bool mkvmuxer::Frame::reference_block_timestamp_set() const
```

AST · строки 115–117

```
116 Возвращает reference_block_timestamp_set_
```

<a id="sym-472852"></a>

## mkvmuxer::Frame::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 156 · prototype

```
mkvmuxer::Frame::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Frame)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472853"></a>

## mkvmuxer::CuePoint::CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 163 · prototype

```
mkvmuxer::CuePoint::CuePoint()
```

[Разбор связанной реализации](symbols-0473.md#sym-472657)

<a id="sym-472854"></a>

## mkvmuxer::CuePoint::~CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 164 · prototype

```
mkvmuxer::CuePoint::~CuePoint()
```

[Разбор связанной реализации](symbols-0473.md#sym-472658)

<a id="sym-472855"></a>

## mkvmuxer::CuePoint::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 167 · prototype

```
uint64 mkvmuxer::CuePoint::Size() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472661)

Комментарий исходника

```
Returns the size in bytes for the entire CuePoint element.
```

<a id="sym-472856"></a>

## mkvmuxer::CuePoint::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 170 · prototype

```
bool mkvmuxer::CuePoint::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472659)

Комментарий исходника

```
Output the CuePoint element to the writer. Returns true on success.
```

<a id="sym-472857"></a>

## mkvmuxer::CuePoint::set_time

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 172 · function

```
void mkvmuxer::CuePoint::set_time(uint64 time)
```

Выполняет присваивание time_ из time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в time_ значение time
```

<a id="sym-472858"></a>

## mkvmuxer::CuePoint::time

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 173 · function

```
uint64 mkvmuxer::CuePoint::time() const
```

AST · строки 173–173

```
173 Возвращает time_
```

<a id="sym-472859"></a>

## mkvmuxer::CuePoint::set_track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 174 · function

```
void mkvmuxer::CuePoint::set_track(uint64 track)
```

Выполняет присваивание track_ из track. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в track_ значение track
```

<a id="sym-472860"></a>

## mkvmuxer::CuePoint::track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 175 · function

```
uint64 mkvmuxer::CuePoint::track() const
```

AST · строки 175–175

```
175 Возвращает track_
```

<a id="sym-472861"></a>

## mkvmuxer::CuePoint::set_cluster_pos

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 176 · function

```
void mkvmuxer::CuePoint::set_cluster_pos(uint64 cluster_pos)
```

Выполняет присваивание cluster_pos_ из cluster_pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в cluster_pos_ значение cluster_pos
```

<a id="sym-472862"></a>

## mkvmuxer::CuePoint::cluster_pos

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 177 · function

```
uint64 mkvmuxer::CuePoint::cluster_pos() const
```

AST · строки 177–177

```
177 Возвращает cluster_pos_
```

<a id="sym-472863"></a>

## mkvmuxer::CuePoint::set_block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 178 · function

```
void mkvmuxer::CuePoint::set_block_number(uint64 block_number)
```

Выполняет присваивание block_number_ из block_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в block_number_ значение block_number
```

<a id="sym-472864"></a>

## mkvmuxer::CuePoint::block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 179 · function

```
uint64 mkvmuxer::CuePoint::block_number() const
```

AST · строки 179–179

```
179 Возвращает block_number_
```

<a id="sym-472865"></a>

## mkvmuxer::CuePoint::set_output_block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 180 · function

```
void mkvmuxer::CuePoint::set_output_block_number(bool output_block_number)
```

Выполняет присваивание output_block_number_ из output_block_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–182

```
181 Записывает в output_block_number_ значение output_block_number
```

<a id="sym-472866"></a>

## mkvmuxer::CuePoint::output_block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 183 · function

```
bool mkvmuxer::CuePoint::output_block_number() const
```

AST · строки 183–183

```
183 Возвращает output_block_number_
```

<a id="sym-472867"></a>

## mkvmuxer::CuePoint::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 187 · prototype

```
uint64 mkvmuxer::CuePoint::PayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472660)

Комментарий исходника

```
Returns the size in bytes for the payload of the CuePoint element.
```

<a id="sym-472868"></a>

## mkvmuxer::CuePoint::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 205 · prototype

```
mkvmuxer::CuePoint::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(CuePoint)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472869"></a>

## mkvmuxer::Cues::Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 212 · prototype

```
mkvmuxer::Cues::Cues()
```

[Разбор связанной реализации](symbols-0473.md#sym-472662)

<a id="sym-472870"></a>

## mkvmuxer::Cues::~Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 213 · prototype

```
mkvmuxer::Cues::~Cues()
```

[Разбор связанной реализации](symbols-0473.md#sym-472663)

<a id="sym-472871"></a>

## mkvmuxer::Cues::AddCue

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 216 · prototype

```
bool mkvmuxer::Cues::AddCue(CuePoint * cue)
```

[Разбор связанной реализации](symbols-0473.md#sym-472664)

Комментарий исходника

```
Adds a cue point to the Cues element. Returns true on success.
```

<a id="sym-472872"></a>

## mkvmuxer::Cues::GetCueByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 220 · prototype

```
CuePoint * mkvmuxer::Cues::GetCueByIndex(int32 index) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472665)

Комментарий исходника

```
Returns the cue point by index. Returns NULL if there is no cue point
match.
```

<a id="sym-472873"></a>

## mkvmuxer::Cues::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 223 · prototype

```
uint64 mkvmuxer::Cues::Size()
```

[Разбор связанной реализации](symbols-0473.md#sym-472666)

Комментарий исходника

```
Returns the total size of the Cues element
```

<a id="sym-472874"></a>

## mkvmuxer::Cues::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 226 · prototype

```
bool mkvmuxer::Cues::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472667)

Комментарий исходника

```
Output the Cues element to the writer. Returns true on success.
```

<a id="sym-472875"></a>

## mkvmuxer::Cues::cue_entries_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 228 · function

```
int32 mkvmuxer::Cues::cue_entries_size() const
```

AST · строки 228–228

```
228 Возвращает cue_entries_size_
```

<a id="sym-472876"></a>

## mkvmuxer::Cues::set_output_block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 229 · function

```
void mkvmuxer::Cues::set_output_block_number(bool output_block_number)
```

Выполняет присваивание output_block_number_ из output_block_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–231

```
230 Записывает в output_block_number_ значение output_block_number
```

<a id="sym-472877"></a>

## mkvmuxer::Cues::output_block_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 232 · function

```
bool mkvmuxer::Cues::output_block_number() const
```

AST · строки 232–232

```
232 Возвращает output_block_number_
```

<a id="sym-472878"></a>

## mkvmuxer::Cues::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 248 · prototype

```
mkvmuxer::Cues::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Cues)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472879"></a>

## mkvmuxer::ContentEncAESSettings::ContentEncAESSettings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 257 · prototype

```
mkvmuxer::ContentEncAESSettings::ContentEncAESSettings()
```

[Разбор связанной реализации](symbols-0473.md#sym-472668)

<a id="sym-472880"></a>

## mkvmuxer::ContentEncAESSettings::~ContentEncAESSettings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 258 · function

```
mkvmuxer::ContentEncAESSettings::~ContentEncAESSettings()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-472881"></a>

## mkvmuxer::ContentEncAESSettings::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 261 · prototype

```
uint64 mkvmuxer::ContentEncAESSettings::Size() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472669)

Комментарий исходника

```
Returns the size in bytes for the ContentEncAESSettings element.
```

<a id="sym-472882"></a>

## mkvmuxer::ContentEncAESSettings::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 265 · prototype

```
bool mkvmuxer::ContentEncAESSettings::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472670)

Комментарий исходника

```
Writes out the ContentEncAESSettings element to |writer|. Returns true on
success.
```

<a id="sym-472883"></a>

## mkvmuxer::ContentEncAESSettings::cipher_mode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 267 · function

```
uint64 mkvmuxer::ContentEncAESSettings::cipher_mode() const
```

AST · строки 267–267

```
267 Возвращает cipher_mode_
```

<a id="sym-472884"></a>

## mkvmuxer::ContentEncAESSettings::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 272 · prototype

```
uint64 mkvmuxer::ContentEncAESSettings::PayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472671)

Комментарий исходника

```
Returns the size in bytes for the payload of the ContentEncAESSettings
element.
```

<a id="sym-472885"></a>

## mkvmuxer::ContentEncAESSettings::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 277 · prototype

```
mkvmuxer::ContentEncAESSettings::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(ContentEncAESSettings)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472886"></a>

## mkvmuxer::ContentEncoding::ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 289 · prototype

```
mkvmuxer::ContentEncoding::ContentEncoding()
```

[Разбор связанной реализации](symbols-0473.md#sym-472672)

<a id="sym-472887"></a>

## mkvmuxer::ContentEncoding::~ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 290 · prototype

```
mkvmuxer::ContentEncoding::~ContentEncoding()
```

[Разбор связанной реализации](symbols-0473.md#sym-472673)

<a id="sym-472888"></a>

## mkvmuxer::ContentEncoding::SetEncryptionID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 294 · prototype

```
bool mkvmuxer::ContentEncoding::SetEncryptionID(const uint8 * id,uint64 length)
```

[Разбор связанной реализации](symbols-0473.md#sym-472674)

Комментарий исходника

```
Sets the content encryption id. Copies |length| bytes from |id| to
|enc_key_id_|. Returns true on success.
```

<a id="sym-472889"></a>

## mkvmuxer::ContentEncoding::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 297 · prototype

```
uint64 mkvmuxer::ContentEncoding::Size() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472675)

Комментарий исходника

```
Returns the size in bytes for the ContentEncoding element.
```

<a id="sym-472890"></a>

## mkvmuxer::ContentEncoding::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 301 · prototype

```
bool mkvmuxer::ContentEncoding::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472676)

Комментарий исходника

```
Writes out the ContentEncoding element to |writer|. Returns true on
success.
```

<a id="sym-472891"></a>

## mkvmuxer::ContentEncoding::enc_algo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 303 · function

```
uint64 mkvmuxer::ContentEncoding::enc_algo() const
```

AST · строки 303–303

```
303 Возвращает enc_algo_
```

<a id="sym-472892"></a>

## mkvmuxer::ContentEncoding::encoding_order

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 304 · function

```
uint64 mkvmuxer::ContentEncoding::encoding_order() const
```

AST · строки 304–304

```
304 Возвращает encoding_order_
```

<a id="sym-472893"></a>

## mkvmuxer::ContentEncoding::encoding_scope

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 305 · function

```
uint64 mkvmuxer::ContentEncoding::encoding_scope() const
```

AST · строки 305–305

```
305 Возвращает encoding_scope_
```

<a id="sym-472894"></a>

## mkvmuxer::ContentEncoding::encoding_type

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 306 · function

```
uint64 mkvmuxer::ContentEncoding::encoding_type() const
```

AST · строки 306–306

```
306 Возвращает encoding_type_
```

<a id="sym-472895"></a>

## mkvmuxer::ContentEncoding::enc_aes_settings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 307 · function

```
ContentEncAESSettings * mkvmuxer::ContentEncoding::enc_aes_settings()
```

Применяет унарный оператор & к enc_aes_settings_ и возвращает результат.

AST · строки 307–307

```
307 Возвращает &enc_aes_settings_
```

<a id="sym-472896"></a>

## mkvmuxer::ContentEncoding::EncodingSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 311 · prototype

```
uint64 mkvmuxer::ContentEncoding::EncodingSize(uint64 compresion_size,uint64 encryption_size) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472677)

Комментарий исходника

```
Returns the size in bytes for the encoding elements.
```

<a id="sym-472897"></a>

## mkvmuxer::ContentEncoding::EncryptionSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 314 · prototype

```
uint64 mkvmuxer::ContentEncoding::EncryptionSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472678)

Комментарий исходника

```
Returns the size in bytes for the encryption elements.
```

<a id="sym-472898"></a>

## mkvmuxer::ContentEncoding::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 329 · prototype

```
mkvmuxer::ContentEncoding::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(ContentEncoding)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472899"></a>

## mkvmuxer::Track::Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 337 · prototype

```
mkvmuxer::Track::Track(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0473.md#sym-472679)

Комментарий исходника

```
The |seed| parameter is used to synthesize a UID for the track.
```

<a id="sym-472900"></a>

## mkvmuxer::Track::~Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 338 · prototype

```
mkvmuxer::Track::~Track()
```

[Разбор связанной реализации](symbols-0473.md#sym-472680)

<a id="sym-472901"></a>

## mkvmuxer::Track::AddContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 341 · prototype

```
bool mkvmuxer::Track::AddContentEncoding()
```

[Разбор связанной реализации](symbols-0473.md#sym-472681)

Комментарий исходника

```
Adds a ContentEncoding element to the Track. Returns true on success.
```

<a id="sym-472902"></a>

## mkvmuxer::Track::GetContentEncodingByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 345 · prototype

```
ContentEncoding * mkvmuxer::Track::GetContentEncodingByIndex(uint32 index) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472682)

Комментарий исходника

```
Returns the ContentEncoding by index. Returns NULL if there is no
ContentEncoding match.
```

<a id="sym-472903"></a>

## mkvmuxer::Track::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 348 · prototype

```
uint64 mkvmuxer::Track::PayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472683)

Комментарий исходника

```
Returns the size in bytes for the payload of the Track element.
```

<a id="sym-472904"></a>

## mkvmuxer::Track::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 351 · prototype

```
uint64 mkvmuxer::Track::Size() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472684)

Комментарий исходника

```
Returns the size in bytes of the Track element.
```

<a id="sym-472905"></a>

## mkvmuxer::Track::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 354 · prototype

```
bool mkvmuxer::Track::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472685)

Комментарий исходника

```
Output the Track element to the writer. Returns true on success.
```

<a id="sym-472906"></a>

## mkvmuxer::Track::SetCodecPrivate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 358 · prototype

```
bool mkvmuxer::Track::SetCodecPrivate(const uint8 * codec_private,uint64 length)
```

[Разбор связанной реализации](symbols-0473.md#sym-472686)

Комментарий исходника

```
Sets the CodecPrivate element of the Track element. Copies |length|
bytes from |codec_private| to |codec_private_|. Returns true on success.
```

<a id="sym-472907"></a>

## mkvmuxer::Track::set_codec_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 360 · prototype

```
void mkvmuxer::Track::set_codec_id(const char * codec_id)
```

[Разбор связанной реализации](symbols-0473.md#sym-472687)

<a id="sym-472908"></a>

## mkvmuxer::Track::codec_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 361 · function

```
const char * mkvmuxer::Track::codec_id() const
```

AST · строки 361–361

```
361 Возвращает codec_id_
```

<a id="sym-472909"></a>

## mkvmuxer::Track::codec_private

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 362 · function

```
const uint8 * mkvmuxer::Track::codec_private() const
```

AST · строки 362–362

```
362 Возвращает codec_private_
```

<a id="sym-472910"></a>

## mkvmuxer::Track::set_language

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 363 · prototype

```
void mkvmuxer::Track::set_language(const char * language)
```

[Разбор связанной реализации](symbols-0473.md#sym-472688)

<a id="sym-472911"></a>

## mkvmuxer::Track::language

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 364 · function

```
const char * mkvmuxer::Track::language() const
```

AST · строки 364–364

```
364 Возвращает language_
```

<a id="sym-472912"></a>

## mkvmuxer::Track::set_max_block_additional_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 365 · function

```
void mkvmuxer::Track::set_max_block_additional_id(uint64 max_block_additional_id)
```

Выполняет присваивание max_block_additional_id_ из max_block_additional_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–367

```
366 Записывает в max_block_additional_id_ значение max_block_additional_id
```

<a id="sym-472913"></a>

## mkvmuxer::Track::max_block_additional_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 368 · function

```
uint64 mkvmuxer::Track::max_block_additional_id() const
```

AST · строки 368–368

```
368 Возвращает max_block_additional_id_
```

<a id="sym-472914"></a>

## mkvmuxer::Track::set_name

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 369 · prototype

```
void mkvmuxer::Track::set_name(const char * name)
```

[Разбор связанной реализации](symbols-0473.md#sym-472689)

<a id="sym-472915"></a>

## mkvmuxer::Track::name

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 370 · function

```
const char * mkvmuxer::Track::name() const
```

AST · строки 370–370

```
370 Возвращает name_
```

<a id="sym-472916"></a>

## mkvmuxer::Track::set_number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 371 · function

```
void mkvmuxer::Track::set_number(uint64 number)
```

Выполняет присваивание number_ из number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–371

```
371 Записывает в number_ значение number
```

<a id="sym-472917"></a>

## mkvmuxer::Track::number

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 372 · function

```
uint64 mkvmuxer::Track::number() const
```

AST · строки 372–372

```
372 Возвращает number_
```

<a id="sym-472918"></a>

## mkvmuxer::Track::set_type

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 373 · function

```
void mkvmuxer::Track::set_type(uint64 type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 373–373

```
373 Записывает в type_ значение type
```

<a id="sym-472919"></a>

## mkvmuxer::Track::type

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 374 · function

```
uint64 mkvmuxer::Track::type() const
```

AST · строки 374–374

```
374 Возвращает type_
```

<a id="sym-472920"></a>

## mkvmuxer::Track::set_uid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 375 · function

```
void mkvmuxer::Track::set_uid(uint64 uid)
```

Выполняет присваивание uid_ из uid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в uid_ значение uid
```

<a id="sym-472921"></a>

## mkvmuxer::Track::uid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 376 · function

```
uint64 mkvmuxer::Track::uid() const
```

AST · строки 376–376

```
376 Возвращает uid_
```

<a id="sym-472922"></a>

## mkvmuxer::Track::set_codec_delay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 377 · function

```
void mkvmuxer::Track::set_codec_delay(uint64 codec_delay)
```

Выполняет присваивание codec_delay_ из codec_delay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–377

```
377 Записывает в codec_delay_ значение codec_delay
```

<a id="sym-472923"></a>

## mkvmuxer::Track::codec_delay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 378 · function

```
uint64 mkvmuxer::Track::codec_delay() const
```

AST · строки 378–378

```
378 Возвращает codec_delay_
```

<a id="sym-472924"></a>

## mkvmuxer::Track::set_seek_pre_roll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 379 · function

```
void mkvmuxer::Track::set_seek_pre_roll(uint64 seek_pre_roll)
```

Выполняет присваивание seek_pre_roll_ из seek_pre_roll. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 379–381

```
380 Записывает в seek_pre_roll_ значение seek_pre_roll
```

<a id="sym-472925"></a>

## mkvmuxer::Track::seek_pre_roll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 382 · function

```
uint64 mkvmuxer::Track::seek_pre_roll() const
```

AST · строки 382–382

```
382 Возвращает seek_pre_roll_
```

<a id="sym-472926"></a>

## mkvmuxer::Track::set_default_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 383 · function

```
void mkvmuxer::Track::set_default_duration(uint64 default_duration)
```

Выполняет присваивание default_duration_ из default_duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–385

```
384 Записывает в default_duration_ значение default_duration
```

<a id="sym-472927"></a>

## mkvmuxer::Track::default_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 386 · function

```
uint64 mkvmuxer::Track::default_duration() const
```

AST · строки 386–386

```
386 Возвращает default_duration_
```

<a id="sym-472928"></a>

## mkvmuxer::Track::codec_private_length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 388 · function

```
uint64 mkvmuxer::Track::codec_private_length() const
```

AST · строки 388–388

```
388 Возвращает codec_private_length_
```

<a id="sym-472929"></a>

## mkvmuxer::Track::content_encoding_entries_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 389 · function

```
uint32 mkvmuxer::Track::content_encoding_entries_size() const
```

AST · строки 389–391

```
390 Возвращает content_encoding_entries_size_
```

<a id="sym-472930"></a>

## mkvmuxer::Track::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 416 · prototype

```
mkvmuxer::Track::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Track)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472931"></a>

## mkvmuxer::VideoTrack::VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 435 · prototype

```
mkvmuxer::VideoTrack::VideoTrack(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0473.md#sym-472690)

Комментарий исходника

```
The |seed| parameter is used to synthesize a UID for the track.
```

<a id="sym-472932"></a>

## mkvmuxer::VideoTrack::~VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 436 · prototype

```
mkvmuxer::VideoTrack::~VideoTrack()
```

[Разбор связанной реализации](symbols-0473.md#sym-472691)

<a id="sym-472933"></a>

## mkvmuxer::VideoTrack::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 440 · prototype

```
uint64 mkvmuxer::VideoTrack::PayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472694)

Комментарий исходника

```
Returns the size in bytes for the payload of the Track element plus the
video specific elements.
```

<a id="sym-472934"></a>

## mkvmuxer::VideoTrack::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 443 · prototype

```
bool mkvmuxer::VideoTrack::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472695)

Комментарий исходника

```
Output the VideoTrack element to the writer. Returns true on success.
```

<a id="sym-472935"></a>

## mkvmuxer::VideoTrack::SetStereoMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 446 · prototype

```
bool mkvmuxer::VideoTrack::SetStereoMode(uint64 stereo_mode)
```

[Разбор связанной реализации](symbols-0473.md#sym-472692)

Комментарий исходника

```
Sets the video's stereo mode. Returns true on success.
```

<a id="sym-472936"></a>

## mkvmuxer::VideoTrack::SetAlphaMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 449 · prototype

```
bool mkvmuxer::VideoTrack::SetAlphaMode(uint64 alpha_mode)
```

[Разбор связанной реализации](symbols-0473.md#sym-472693)

Комментарий исходника

```
Sets the video's alpha mode. Returns true on success.
```

<a id="sym-472937"></a>

## mkvmuxer::VideoTrack::set_display_height

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 451 · function

```
void mkvmuxer::VideoTrack::set_display_height(uint64 height)
```

Выполняет присваивание display_height_ из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–451

```
451 Записывает в display_height_ значение height
```

<a id="sym-472938"></a>

## mkvmuxer::VideoTrack::display_height

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 452 · function

```
uint64 mkvmuxer::VideoTrack::display_height() const
```

AST · строки 452–452

```
452 Возвращает display_height_
```

<a id="sym-472939"></a>

## mkvmuxer::VideoTrack::set_display_width

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 453 · function

```
void mkvmuxer::VideoTrack::set_display_width(uint64 width)
```

Выполняет присваивание display_width_ из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–453

```
453 Записывает в display_width_ значение width
```

<a id="sym-472940"></a>

## mkvmuxer::VideoTrack::display_width

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 454 · function

```
uint64 mkvmuxer::VideoTrack::display_width() const
```

AST · строки 454–454

```
454 Возвращает display_width_
```

<a id="sym-472941"></a>

## mkvmuxer::VideoTrack::set_crop_left

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 456 · function

```
void mkvmuxer::VideoTrack::set_crop_left(uint64 crop_left)
```

Выполняет присваивание crop_left_ из crop_left. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 456–456

```
456 Записывает в crop_left_ значение crop_left
```

<a id="sym-472942"></a>

## mkvmuxer::VideoTrack::crop_left

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 457 · function

```
uint64 mkvmuxer::VideoTrack::crop_left() const
```

AST · строки 457–457

```
457 Возвращает crop_left_
```

<a id="sym-472943"></a>

## mkvmuxer::VideoTrack::set_crop_right

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 458 · function

```
void mkvmuxer::VideoTrack::set_crop_right(uint64 crop_right)
```

Выполняет присваивание crop_right_ из crop_right. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 458–458

```
458 Записывает в crop_right_ значение crop_right
```

<a id="sym-472944"></a>

## mkvmuxer::VideoTrack::crop_right

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 459 · function

```
uint64 mkvmuxer::VideoTrack::crop_right() const
```

AST · строки 459–459

```
459 Возвращает crop_right_
```

<a id="sym-472945"></a>

## mkvmuxer::VideoTrack::set_crop_top

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 460 · function

```
void mkvmuxer::VideoTrack::set_crop_top(uint64 crop_top)
```

Выполняет присваивание crop_top_ из crop_top. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–460

```
460 Записывает в crop_top_ значение crop_top
```

<a id="sym-472946"></a>

## mkvmuxer::VideoTrack::crop_top

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 461 · function

```
uint64 mkvmuxer::VideoTrack::crop_top() const
```

AST · строки 461–461

```
461 Возвращает crop_top_
```

<a id="sym-472947"></a>

## mkvmuxer::VideoTrack::set_crop_bottom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 462 · function

```
void mkvmuxer::VideoTrack::set_crop_bottom(uint64 crop_bottom)
```

Выполняет присваивание crop_bottom_ из crop_bottom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–462

```
462 Записывает в crop_bottom_ значение crop_bottom
```

<a id="sym-472948"></a>

## mkvmuxer::VideoTrack::crop_bottom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 463 · function

```
uint64 mkvmuxer::VideoTrack::crop_bottom() const
```

AST · строки 463–463

```
463 Возвращает crop_bottom_
```

<a id="sym-472949"></a>

## mkvmuxer::VideoTrack::set_frame_rate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 465 · function

```
void mkvmuxer::VideoTrack::set_frame_rate(double frame_rate)
```

Выполняет присваивание frame_rate_ из frame_rate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в frame_rate_ значение frame_rate
```

<a id="sym-472950"></a>

## mkvmuxer::VideoTrack::frame_rate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 466 · function

```
double mkvmuxer::VideoTrack::frame_rate() const
```

AST · строки 466–466

```
466 Возвращает frame_rate_
```

<a id="sym-472951"></a>

## mkvmuxer::VideoTrack::set_height

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 467 · function

```
void mkvmuxer::VideoTrack::set_height(uint64 height)
```

Выполняет присваивание height_ из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–467

```
467 Записывает в height_ значение height
```

<a id="sym-472952"></a>

## mkvmuxer::VideoTrack::height

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 468 · function

```
uint64 mkvmuxer::VideoTrack::height() const
```

AST · строки 468–468

```
468 Возвращает height_
```

<a id="sym-472953"></a>

## mkvmuxer::VideoTrack::stereo_mode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 469 · function

```
uint64 mkvmuxer::VideoTrack::stereo_mode()
```

AST · строки 469–469

```
469 Возвращает stereo_mode_
```

<a id="sym-472954"></a>

## mkvmuxer::VideoTrack::alpha_mode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 470 · function

```
uint64 mkvmuxer::VideoTrack::alpha_mode()
```

AST · строки 470–470

```
470 Возвращает alpha_mode_
```

<a id="sym-472955"></a>

## mkvmuxer::VideoTrack::set_width

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 471 · function

```
void mkvmuxer::VideoTrack::set_width(uint64 width)
```

Выполняет присваивание width_ из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 471–471

```
471 Записывает в width_ значение width
```

<a id="sym-472956"></a>

## mkvmuxer::VideoTrack::width

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 472 · function

```
uint64 mkvmuxer::VideoTrack::width() const
```

AST · строки 472–472

```
472 Возвращает width_
```

<a id="sym-472957"></a>

## mkvmuxer::VideoTrack::VideoPayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 476 · prototype

```
uint64 mkvmuxer::VideoTrack::VideoPayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472696)

Комментарий исходника

```
Returns the size in bytes of the Video element.
```

<a id="sym-472958"></a>

## mkvmuxer::VideoTrack::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 491 · prototype

```
mkvmuxer::VideoTrack::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(VideoTrack)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472959"></a>

## mkvmuxer::AudioTrack::AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 499 · prototype

```
mkvmuxer::AudioTrack::AudioTrack(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0473.md#sym-472697)

Комментарий исходника

```
The |seed| parameter is used to synthesize a UID for the track.
```

<a id="sym-472960"></a>

## mkvmuxer::AudioTrack::~AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 500 · prototype

```
mkvmuxer::AudioTrack::~AudioTrack()
```

[Разбор связанной реализации](symbols-0473.md#sym-472698)

<a id="sym-472961"></a>

## mkvmuxer::AudioTrack::PayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 504 · prototype

```
uint64 mkvmuxer::AudioTrack::PayloadSize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472699)

Комментарий исходника

```
Returns the size in bytes for the payload of the Track element plus the
audio specific elements.
```

<a id="sym-472962"></a>

## mkvmuxer::AudioTrack::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 507 · prototype

```
bool mkvmuxer::AudioTrack::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472700)

Комментарий исходника

```
Output the AudioTrack element to the writer. Returns true on success.
```

<a id="sym-472963"></a>

## mkvmuxer::AudioTrack::set_bit_depth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 509 · function

```
void mkvmuxer::AudioTrack::set_bit_depth(uint64 bit_depth)
```

Выполняет присваивание bit_depth_ из bit_depth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–509

```
509 Записывает в bit_depth_ значение bit_depth
```

<a id="sym-472964"></a>

## mkvmuxer::AudioTrack::bit_depth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 510 · function

```
uint64 mkvmuxer::AudioTrack::bit_depth() const
```

AST · строки 510–510

```
510 Возвращает bit_depth_
```

<a id="sym-472965"></a>

## mkvmuxer::AudioTrack::set_channels

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 511 · function

```
void mkvmuxer::AudioTrack::set_channels(uint64 channels)
```

Выполняет присваивание channels_ из channels. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–511

```
511 Записывает в channels_ значение channels
```

<a id="sym-472966"></a>

## mkvmuxer::AudioTrack::channels

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 512 · function

```
uint64 mkvmuxer::AudioTrack::channels() const
```

AST · строки 512–512

```
512 Возвращает channels_
```

<a id="sym-472967"></a>

## mkvmuxer::AudioTrack::set_sample_rate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 513 · function

```
void mkvmuxer::AudioTrack::set_sample_rate(double sample_rate)
```

Выполняет присваивание sample_rate_ из sample_rate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–513

```
513 Записывает в sample_rate_ значение sample_rate
```

<a id="sym-472968"></a>

## mkvmuxer::AudioTrack::sample_rate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 514 · function

```
double mkvmuxer::AudioTrack::sample_rate() const
```

AST · строки 514–514

```
514 Возвращает sample_rate_
```

<a id="sym-472969"></a>

## mkvmuxer::AudioTrack::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 522 · prototype

```
mkvmuxer::AudioTrack::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(AudioTrack)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472970"></a>

## mkvmuxer::Tracks::Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 538 · prototype

```
mkvmuxer::Tracks::Tracks()
```

[Разбор связанной реализации](symbols-0473.md#sym-472701)

<a id="sym-472971"></a>

## mkvmuxer::Tracks::~Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 539 · prototype

```
mkvmuxer::Tracks::~Tracks()
```

[Разбор связанной реализации](symbols-0473.md#sym-472702)

<a id="sym-472972"></a>

## mkvmuxer::Tracks::AddTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 545 · prototype

```
bool mkvmuxer::Tracks::AddTrack(Track * track,int32 number)
```

[Разбор связанной реализации](symbols-0473.md#sym-472703)

Комментарий исходника

```
Adds a Track element to the Tracks object. |track| will be owned and
deleted by the Tracks object. Returns true on success. |number| is the
number to use for the track. |number| must be >= 0. If |number| == 0
then the muxer will decide on the track number.
```

<a id="sym-472973"></a>

## mkvmuxer::Tracks::GetTrackByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 548 · prototype

```
const Track * mkvmuxer::Tracks::GetTrackByIndex(uint32 idx) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472704)

Комментарий исходника

```
Returns the track by index. Returns NULL if there is no track match.
```

<a id="sym-472974"></a>

## mkvmuxer::Tracks::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 552 · prototype

```
Track * mkvmuxer::Tracks::GetTrackByNumber(uint64 track_number) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472705)

Комментарий исходника

```
Search the Tracks and return the track that matches |tn|. Returns NULL
if there is no track match.
```

<a id="sym-472975"></a>

## mkvmuxer::Tracks::TrackIsAudio

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 555 · prototype

```
bool mkvmuxer::Tracks::TrackIsAudio(uint64 track_number) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472706)

Комментарий исходника

```
Returns true if the track number is an audio track.
```

<a id="sym-472976"></a>

## mkvmuxer::Tracks::TrackIsVideo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 558 · prototype

```
bool mkvmuxer::Tracks::TrackIsVideo(uint64 track_number) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472707)

Комментарий исходника

```
Returns true if the track number is a video track.
```

<a id="sym-472977"></a>

## mkvmuxer::Tracks::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 561 · prototype

```
bool mkvmuxer::Tracks::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472708)

Комментарий исходника

```
Output the Tracks element to the writer. Returns true on success.
```

<a id="sym-472978"></a>

## mkvmuxer::Tracks::track_entries_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 563 · function

```
uint32 mkvmuxer::Tracks::track_entries_size() const
```

AST · строки 563–563

```
563 Возвращает track_entries_size_
```

<a id="sym-472979"></a>

## mkvmuxer::Tracks::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 575 · prototype

```
mkvmuxer::Tracks::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Tracks)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472980"></a>

## mkvmuxer::Chapter::set_id

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 587 · prototype

```
bool mkvmuxer::Chapter::set_id(const char * id)
```

[Разбор связанной реализации](symbols-0473.md#sym-472709)

Комментарий исходника

```
Set the identifier for this chapter.  (This corresponds to the
Cue Identifier line in WebVTT.)
TODO(matthewjheaney): the actual serialization of this item in
MKV is pending.
```

<a id="sym-472981"></a>

## mkvmuxer::Chapter::set_time

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 591 · prototype

```
void mkvmuxer::Chapter::set_time(const Segment & segment,uint64 start_time_ns,uint64 end_time_ns)
```

[Разбор связанной реализации](symbols-0473.md#sym-472710)

Комментарий исходника

```
Converts the nanosecond start and stop times of this chapter to
their corresponding timecode values, and stores them that way.
```

<a id="sym-472982"></a>

## mkvmuxer::Chapter::set_uid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 596 · function

```
void mkvmuxer::Chapter::set_uid(const uint64 uid)
```

Выполняет присваивание uid_ из uid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 596–596

```
596 Записывает в uid_ значение uid
```

<a id="sym-472983"></a>

## mkvmuxer::Chapter::add_string

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 614 · prototype

```
bool mkvmuxer::Chapter::add_string(const char * title,const char * language,const char * country)
```

[Разбор связанной реализации](symbols-0473.md#sym-472711)

Комментарий исходника

```
Add a title string to this chapter, per the semantics described
here:
http://www.matroska.org/technical/specs/index.html

The title ("chapter string") is a UTF-8 string.

The language has ISO 639-2 representation, described here:
http://www.loc.gov/standards/iso639-2/englangn.html
http://www.loc.gov/standards/iso639-2/php/English_list.php
If you specify NULL as the language value, this implies
English ("eng").

The country value corresponds to the codes listed here:
http://www.iana.org/domains/root/db/

The function returns false if the string could not be allocated.
```

<a id="sym-472984"></a>

## mkvmuxer::Chapter::Display::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 623 · prototype

```
void mkvmuxer::Chapter::Display::Init()
```

[Разбор связанной реализации](symbols-0473.md#sym-472719)

Комментарий исходника

```
Establish representation invariant for new Display object.
```

<a id="sym-472985"></a>

## mkvmuxer::Chapter::Display::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 626 · prototype

```
void mkvmuxer::Chapter::Display::Clear()
```

[Разбор связанной реализации](symbols-0473.md#sym-472720)

Комментарий исходника

```
Reclaim resources, in anticipation of destruction.
```

<a id="sym-472986"></a>

## mkvmuxer::Chapter::Display::set_title

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 630 · prototype

```
bool mkvmuxer::Chapter::Display::set_title(const char * title)
```

[Разбор связанной реализации](symbols-0473.md#sym-472721)

Комментарий исходника

```
Copies the title to the |title_| member.  Returns false on
error.
```

<a id="sym-472987"></a>

## mkvmuxer::Chapter::Display::set_language

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 634 · prototype

```
bool mkvmuxer::Chapter::Display::set_language(const char * language)
```

[Разбор связанной реализации](symbols-0473.md#sym-472722)

Комментарий исходника

```
Copies the language to the |language_| member.  Returns false
on error.
```

<a id="sym-472988"></a>

## mkvmuxer::Chapter::Display::set_country

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 638 · prototype

```
bool mkvmuxer::Chapter::Display::set_country(const char * country)
```

[Разбор связанной реализации](symbols-0473.md#sym-472723)

Комментарий исходника

```
Copies the country to the |country_| member.  Returns false on
error.
```

<a id="sym-472989"></a>

## mkvmuxer::Chapter::Display::WriteDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 643 · prototype

```
uint64 mkvmuxer::Chapter::Display::WriteDisplay(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472724)

Комментарий исходника

```
If |writer| is non-NULL, serialize the Display sub-element of
the Atom into the stream.  Returns the Display element size on
success, 0 if error.
```

<a id="sym-472990"></a>

## mkvmuxer::Chapter::Chapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 651 · prototype

```
mkvmuxer::Chapter::Chapter()
```

[Разбор связанной реализации](symbols-0473.md#sym-472712)

<a id="sym-472991"></a>

## mkvmuxer::Chapter::~Chapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 652 · prototype

```
mkvmuxer::Chapter::~Chapter()
```

[Разбор связанной реализации](symbols-0473.md#sym-472713)

<a id="sym-472992"></a>

## mkvmuxer::Chapter::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 657 · prototype

```
void mkvmuxer::Chapter::Init(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0473.md#sym-472714)

Комментарий исходника

```
Establish the representation invariant for a newly-created
Chapter object.  The |seed| parameter is used to create the UID
for this chapter atom.
```

<a id="sym-472993"></a>

## mkvmuxer::Chapter::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 661 · prototype

```
void mkvmuxer::Chapter::ShallowCopy(Chapter * dst) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472715)

Комментарий исходника

```
Copies this Chapter object to a different one.  This is used when
expanding a plain array of Chapter objects (see Chapters).
```

<a id="sym-472994"></a>

## mkvmuxer::Chapter::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 665 · prototype

```
void mkvmuxer::Chapter::Clear()
```

[Разбор связанной реализации](symbols-0473.md#sym-472716)

Комментарий исходника

```
Reclaim resources used by this Chapter object, pending its
destruction.
```

<a id="sym-472995"></a>

## mkvmuxer::Chapter::ExpandDisplaysArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 671 · prototype

```
bool mkvmuxer::Chapter::ExpandDisplaysArray()
```

[Разбор связанной реализации](symbols-0473.md#sym-472717)

Комментарий исходника

```
If there is no storage remaining on the |displays_| array for a
new display object, creates a new, longer array and copies the
existing Display objects to the new array.  Returns false if the
array cannot be expanded.
```

<a id="sym-472996"></a>

## mkvmuxer::Chapter::WriteAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 676 · prototype

```
uint64 mkvmuxer::Chapter::WriteAtom(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472718)

Комментарий исходника

```
If |writer| is non-NULL, serialize the Atom sub-element into the
stream.  Returns the total size of the element on success, 0 if
error.
```

<a id="sym-472997"></a>

## mkvmuxer::Chapter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 702 · prototype

```
mkvmuxer::Chapter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Chapter)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-472998"></a>

## mkvmuxer::Chapters::Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 710 · prototype

```
mkvmuxer::Chapters::Chapters()
```

[Разбор связанной реализации](symbols-0473.md#sym-472725)

<a id="sym-472999"></a>

## mkvmuxer::Chapters::~Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 711 · prototype

```
mkvmuxer::Chapters::~Chapters()
```

[Разбор связанной реализации](symbols-0473.md#sym-472726)

<a id="sym-473000"></a>

## mkvmuxer::Chapters::AddChapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 713 · prototype

```
Chapter * mkvmuxer::Chapters::AddChapter(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0473.md#sym-472728)

