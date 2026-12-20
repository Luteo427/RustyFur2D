# Записи 1193001–1194000

[По модулям](README.md) · [Предыдущий том](symbols-1193.md) · [Следующий том](symbols-1195.md)

<a id="sym-1193001"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterProjectTagInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 614 · prototype

```
void UE::LLMPrivate::FLLMGlobals::RegisterProjectTagInner(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag=-1)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192533)

<a id="sym-1193002"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 615 · prototype

```
TArray<const FTagData * > UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner(ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192546)

<a id="sym-1193003"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 616 · prototype

```
TArray<const FTagData * > UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner(ELLMTracker Tracker,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192548)

<a id="sym-1193004"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 617 · prototype

```
void UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountInner(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192549)

<a id="sym-1193005"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountFilteredInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 618 · prototype

```
void UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountFilteredInner(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192550)

<a id="sym-1193006"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagByNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 619 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::FindTagByNameInner(const TCHAR * Name,uint64 & OutTag,ELLMTagSet InTagSet=ELLMTagSet::None) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192551)

<a id="sym-1193007"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 620 · prototype

```
FName UE::LLMPrivate::FLLMGlobals::FindTagDisplayNameInner(uint64 Tag) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192552)

<a id="sym-1193008"></a>

## UE::LLMPrivate::FLLMGlobals::FindPtrDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 621 · prototype

```
FName UE::LLMPrivate::FLLMGlobals::FindPtrDisplayNameInner(void * Ptr) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192553)

<a id="sym-1193009"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 622 · prototype

```
FName UE::LLMPrivate::FLLMGlobals::GetTagDisplayNameInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192554)

<a id="sym-1193010"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 623 · prototype

```
FString UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192555)

<a id="sym-1193011"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 624 · prototype

```
void UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner(const FTagData * TagData,FStringBuilderBase & OutPathName,int32 MaxLen=-1) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192556)

<a id="sym-1193012"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagUniqueNameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 626 · prototype

```
FName UE::LLMPrivate::FLLMGlobals::GetTagUniqueNameInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192557)

<a id="sym-1193013"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagParentInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 627 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::GetTagParentInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192558)

<a id="sym-1193014"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagIsEnumTagInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 628 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::GetTagIsEnumTagInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192559)

<a id="sym-1193015"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagClosestEnumTagInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 629 · prototype

```
ELLMTag UE::LLMPrivate::FLLMGlobals::GetTagClosestEnumTagInner(const FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192560)

<a id="sym-1193016"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 630 · prototype

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,ELLMTag Tag,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192563)

<a id="sym-1193017"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 631 · prototype

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,const FTagData * TagData,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192561)

<a id="sym-1193018"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 632 · prototype

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192562)

<a id="sym-1193019"></a>

## UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 633 · prototype

```
void UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner(ELLMTracker Tracker,ELLMTag Tag,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192564)

<a id="sym-1193020"></a>

## UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 634 · prototype

```
void UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192565)

<a id="sym-1193021"></a>

## UE::LLMPrivate::FLLMGlobals::DumpTagInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 635 · prototype

```
uint64 UE::LLMPrivate::FLLMGlobals::DumpTagInner(ELLMTracker Tracker,const char * FileName,int LineNumber)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192567)

<a id="sym-1193022"></a>

## UE::LLMPrivate::FLLMGlobals::PublishDataSingleFrameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 636 · prototype

```
void UE::LLMPrivate::FLLMGlobals::PublishDataSingleFrameInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192568)

<a id="sym-1193023"></a>

## UE::LLMPrivate::FLLMGlobals::DumpToLogInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 637 · prototype

```
void UE::LLMPrivate::FLLMGlobals::DumpToLogInner(EDumpFormat DumpFormat=EDumpFormat::PlainText,FOutputDevice * OutputDevice=nullptr,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192420)

<a id="sym-1193024"></a>

## UE::LLMPrivate::FLLMGlobals::OnPreForkInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 638 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnPreForkInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192504)

<a id="sym-1193025"></a>

## UE::LLMPrivate::FLLMGlobals::IsInitializedInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 639 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsInitializedInner() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193067)

<a id="sym-1193026"></a>

## UE::LLMPrivate::FLLMGlobals::IsConfiguredInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 640 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsConfiguredInner() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193068)

<a id="sym-1193027"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapInitializeInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 641 · prototype

```
void UE::LLMPrivate::FLLMGlobals::BootstrapInitializeInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192502)

<a id="sym-1193028"></a>

## UE::LLMPrivate::FLLMGlobals::FinishInitializeInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 642 · prototype

```
void UE::LLMPrivate::FLLMGlobals::FinishInitializeInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192536)

<a id="sym-1193029"></a>

## UE::LLMPrivate::FLLMGlobals::GetInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 646 · prototype

```
FLLMGlobals & UE::LLMPrivate::FLLMGlobals::GetInner()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193070)

Комментарий исходника

```
Accessor for the singleton FLLMGlobals for LLM code that does not already have a reference to it.
```

<a id="sym-1193030"></a>

## UE::LLMPrivate::FLLMGlobals::GetIndexInFActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 648 · prototype

```
int32 UE::LLMPrivate::FLLMGlobals::GetIndexInFActiveTags(ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192749)

Комментарий исходника

```
Return the index in FActiveTags structures that corresponds to TagSet, or -1 if TagSet is not enabled.
```

<a id="sym-1193031"></a>

## UE::LLMPrivate::FLLMGlobals::FLLMGlobals

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 651 · prototype

```
UE::LLMPrivate::FLLMGlobals::FLLMGlobals()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192500)

<a id="sym-1193032"></a>

## UE::LLMPrivate::FLLMGlobals::~FLLMGlobals

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 652 · prototype

```
UE::LLMPrivate::FLLMGlobals::~FLLMGlobals()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192501)

<a id="sym-1193033"></a>

## UE::LLMPrivate::FLLMGlobals::IsBootstrapping

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 654 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsBootstrapping() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193069)

<a id="sym-1193034"></a>

## UE::LLMPrivate::FLLMGlobals::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 657 · prototype

```
void UE::LLMPrivate::FLLMGlobals::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192503)

Комментарий исходника

```
Free all memory. This will put the tracker into a permanently disabled state.
```

<a id="sym-1193035"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeProgramSize

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 658 · prototype

```
void UE::LLMPrivate::FLLMGlobals::InitializeProgramSize()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192512)

<a id="sym-1193036"></a>

## UE::LLMPrivate::FLLMGlobals::GetTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 660 · prototype

```
class:FLLMTracker * UE::LLMPrivate::FLLMGlobals::GetTracker(ELLMTracker Tracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192524)

<a id="sym-1193037"></a>

## UE::LLMPrivate::FLLMGlobals::GetTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 661 · prototype

```
const class FLLMTracker * UE::LLMPrivate::FLLMGlobals::GetTracker(ELLMTracker Tracker) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192525)

<a id="sym-1193038"></a>

## UE::LLMPrivate::FLLMGlobals::TickInnerNoLock

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 663 · prototype

```
void UE::LLMPrivate::FLLMGlobals::TickInnerNoLock()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192507)

<a id="sym-1193039"></a>

## UE::LLMPrivate::FLLMGlobals::UpdateTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 664 · prototype

```
void UE::LLMPrivate::FLLMGlobals::UpdateTags()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192508)

<a id="sym-1193040"></a>

## UE::LLMPrivate::FLLMGlobals::SortTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 665 · prototype

```
void UE::LLMPrivate::FLLMGlobals::SortTags(FTagDataArray * & OutOldTagDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192509)

<a id="sym-1193041"></a>

## UE::LLMPrivate::FLLMGlobals::PublishDataPerFrame

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 666 · prototype

```
void UE::LLMPrivate::FLLMGlobals::PublishDataPerFrame(const TCHAR * LogName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192511)

<a id="sym-1193042"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterCustomTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 668 · prototype

```
void UE::LLMPrivate::FLLMGlobals::RegisterCustomTag(int32 Tag,ELLMTagSet TagSet,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag=-1)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192531)

<a id="sym-1193043"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 673 · prototype

```
void UE::LLMPrivate::FLLMGlobals::BootstrapTagDatas()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192534)

Комментарий исходника

```
Called during C++ global static initialization when GMalloc is available (and hence FNames are unavailable)
Creates the subset of tags necessary to record allocations during GMalloc and FName construction
```

<a id="sym-1193044"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapAllocationGroups

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 674 · prototype

```
void UE::LLMPrivate::FLLMGlobals::BootstrapAllocationGroups()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192535)

<a id="sym-1193045"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_SetLLMTagNames

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 675 · prototype

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_SetLLMTagNames()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192537)

<a id="sym-1193046"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_FinishRegister

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 676 · prototype

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_FinishRegister()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192538)

<a id="sym-1193047"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 677 · prototype

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192539)

<a id="sym-1193048"></a>

## UE::LLMPrivate::FLLMGlobals::ClearTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 678 · prototype

```
void UE::LLMPrivate::FLLMGlobals::ClearTagDatas()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192540)

<a id="sym-1193049"></a>

## UE::LLMPrivate::FLLMGlobals::ClearAllocationGroups

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 679 · prototype

```
void UE::LLMPrivate::FLLMGlobals::ClearAllocationGroups()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192541)

<a id="sym-1193050"></a>

## UE::LLMPrivate::FLLMGlobals::OnActiveSetsInitialized

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 680 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnActiveSetsInitialized(const FTagData * DefaultTags[static_cast<uint8> (ELLMTagSet::Max)])
```

[Разбор связанной реализации](symbols-1193.md#sym-1192516)

<a id="sym-1193051"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 681 · prototype

```
void UE::LLMPrivate::FLLMGlobals::RegisterTagDeclaration(FLLMTagDeclaration & TagDeclaration)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192542)

<a id="sym-1193052"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 682 · prototype

```
FTagData & UE::LLMPrivate::FLLMGlobals::RegisterTagData(FName Name,FName DisplayName,FName ParentName,FName StatName,FName SummaryStatName,bool bHasEnumTag,ELLMTag EnumTag,bool bIsStatTag,ETagReferenceSource ReferenceSource,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192543)

<a id="sym-1193053"></a>

## UE::LLMPrivate::FLLMGlobals::FinishConstruct

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 686 · prototype

```
void UE::LLMPrivate::FLLMGlobals::FinishConstruct(FTagData * TagData,ETagReferenceSource ReferenceSource)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192545)

Комментарий исходника

```
Construct if not yet done the data on the given FTagData that relies on the presence of other TagDatas
```

<a id="sym-1193054"></a>

## UE::LLMPrivate::FLLMGlobals::ReportDuplicateTagName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 687 · prototype

```
void UE::LLMPrivate::FLLMGlobals::ReportDuplicateTagName(FTagData * TagData,ETagReferenceSource ReferenceSource)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192544)

<a id="sym-1193055"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 689 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(ELLMTag EnumTag,ETagReferenceSource ReferenceSource=ETagReferenceSource::FunctionAPI)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192569)

<a id="sym-1193056"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 691 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(FName Name,ELLMTagSet TagSet,bool bIsStatData=false,ETagReferenceSource ReferenceSource=ETagReferenceSource::FunctionAPI)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192570)

<a id="sym-1193057"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 693 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(FName Name,ELLMTagSet TagSet,FName StatName,ETagReferenceSource ReferenceSource=ETagReferenceSource::FunctionAPI)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192571)

<a id="sym-1193058"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 695 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindTagData(ELLMTag EnumTag,ETagReferenceSource ReferenceSource=ETagReferenceSource::FunctionAPI)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192572)

<a id="sym-1193059"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 697 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindTagData(FName Name,ELLMTagSet TagSet,ETagReferenceSource ReferenceSource=ETagReferenceSource::FunctionAPI)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192573)

<a id="sym-1193060"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddDefaultTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 699 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddDefaultTagData(ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192574)

<a id="sym-1193061"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentCodeTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 700 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentCodeTagData()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192575)

<a id="sym-1193062"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentContentTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 701 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentContentTagData()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192576)

<a id="sym-1193063"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddAllocationGroup

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 702 · prototype

```
FAllocationGroup * UE::LLMPrivate::FLLMGlobals::FindOrAddAllocationGroup(const UE::LLMPrivate::FActiveTags & ActiveTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1193064"></a>

## UE::LLMPrivate::FLLMGlobals::FindAllocationGroupForCompressedAllocInfo

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 703 · prototype

```
FAllocationGroup * UE::LLMPrivate::FLLMGlobals::FindAllocationGroupForCompressedAllocInfo(ELLMTag Tag)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192578)

<a id="sym-1193065"></a>

## FLowLevelMemTracker::GetGlobals

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 778 · function

```
UE::LLMPrivate::FLLMGlobals * FLowLevelMemTracker::GetGlobals()
```

AST · строки 778–781

```
780 Возвращает static_cast<UE::LLMPrivate::FLLMGlobals*>(this)
```

<a id="sym-1193066"></a>

## FLowLevelMemTracker::GetGlobals

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 783 · function

```
const UE::LLMPrivate::FLLMGlobals * FLowLevelMemTracker::GetGlobals() const
```

AST · строки 783–786

```
785 Возвращает static_cast<const UE::LLMPrivate::FLLMGlobals*>(this)
```

<a id="sym-1193067"></a>

## UE::LLMPrivate::FLLMGlobals::IsInitializedInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 791 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsInitializedInner() const
```

AST · строки 791–794

```
793 Возвращает bFullyInitialized
```

<a id="sym-1193068"></a>

## UE::LLMPrivate::FLLMGlobals::IsConfiguredInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 796 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsConfiguredInner() const
```

AST · строки 796–799

```
798 Возвращает bConfigurationComplete
```

<a id="sym-1193069"></a>

## UE::LLMPrivate::FLLMGlobals::IsBootstrapping

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 801 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsBootstrapping() const
```

AST · строки 801–804

```
803 Возвращает bIsBootstrapping
```

<a id="sym-1193070"></a>

## UE::LLMPrivate::FLLMGlobals::GetInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 806 · function

```
FLLMGlobals & UE::LLMPrivate::FLLMGlobals::GetInner()
```

Границы Ctags · строки 806–809

```
808 Возвращает *FLowLevelMemTracker::Get().GetGlobals()
```

<a id="sym-1193071"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 12 · prototype

```
LLM_DEFINE_TAG(LLMTestParentTag,NAME_None,NAME_None)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1193072"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 14 · prototype

```
LLM_DEFINE_TAG(LLMTestParentTag_LLMTestChildTag3)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1193073"></a>

## FLLMScopeTest::RunTest

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 20 · function

```
bool FLLMScopeTest::RunTest(const FString & Parameters)
```

AST · строки 20–70

```
22 Объявляет — int* AllocationByNameExisting = nullptr;
23 Объявляет — int* AllocationByNameNew = nullptr;
24 Объявляет — int* AllocationByTag = nullptr;
25 Объявляет — int* AllocationByTag3 = nullptr;
26 Объявляет — FLowLevelMemTracker& LocalLLM = FLowLevelMemTracker::Get();
27 Объявляет — bool bIsEnabled = FLowLevelMemTracker::IsEnabled();
29 Вызывает LLM_SCOPE_BYNAME(TEXT("LLMTestParentTag/LLMTestChildTag1"))
30 Записывает в AllocationByNameExisting значение new int[10]
31 Если (bIsEnabled)
33   Вызывает TestEqual(TEXT("NameExisting has proper name"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetName(), FName("LLMTestParentTag_LLMTestChildTag1"))
34   Вызывает TestEqual(TEXT("NameExisting has proper parent"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetParent()->GetName(), FName("LLMTestParentTag"))
38 Вызывает LLM_SCOPE_BYNAME(TEXT("LLMTestParentTag/LLMTestChildTag4"))
39 Записывает в AllocationByNameNew значение new int[10]
40 Если (bIsEnabled)
42   Вызывает TestEqual(TEXT("NameNew has proper name"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetName(), FName("LLMTestParentTag_LLMTestChildTag4"))
43   Вызывает TestEqual(TEXT("NameNew has proper parent"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetParent()->GetName(), FName("LLMTestParentTag"))
47 Вызывает LLM_SCOPE_BYTAG(LLMTestParentTag_LLMTestChildTag2)
48 Записывает в AllocationByTag значение new int[10]
49 Если (bIsEnabled)
51   Вызывает TestEqual(TEXT("ByTag has proper name"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetName(), FName("LLMTestParentTag_LLMTestChildTag2"))
52   Вызывает TestEqual(TEXT("ByTag has proper parent"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetParent()->GetName(), FName("LLMTestParentTag"))
56 Вызывает LLM_SCOPE_BYTAG(LLMTestParentTag_LLMTestChildTag3)
57 Записывает в AllocationByTag3 значение new int[10]
58 Если (bIsEnabled)
60   Вызывает TestEqual(TEXT("Parsed parent tag has proper name"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetName(), FName("LLMTestParentTag_LLMTestChildTag3"))
61   Вызывает TestEqual(TEXT("Parsed parent tag has proper parent"), LocalLLM.GetActiveTagData(ELLMTracker::Default)->GetParent()->GetName(), FName("LLMTestParentTag"))
64 Операция — delete[] AllocationByNameExisting
65 Операция — delete[] AllocationByNameNew
66 Операция — delete[] AllocationByTag
67 Операция — delete[] AllocationByTag3
69 Возвращает true
```

<a id="sym-1193074"></a>

## FLLMMiscTest::RunTest

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 74 · function

```
bool FLLMMiscTest::RunTest(const FString & Parameters)
```

AST · строки 74–93

```
77 Объявляет — TSet<FName> UniqueNames;
78 Цикл — for (int32 Tag = 0; Tag < static_cast<int32>(LLM_TAG_COUNT); ++Tag)
80   Объявляет — FName Name = LLMGetTagUniqueName(static_cast<ELLMTag>(Tag));
81   Если ((0 <= Tag && Tag < static_cast<int32>(ELLMTag::GenericTagCount)) || (LLM_CUSTOM_TAG_START <= Tag && Tag <= LLM_CUSTOM_TAG_END))
83     Объявляет — bool bAlreadySet;
84     Вызывает UniqueNames.Add(Name, &bAlreadySet)
85     Вызывает TestTrue(TEXT("LLMGetTagUniqueNames are unique"), !Name.IsNone() && !bAlreadySet)
87   Иначе
89     Вызывает TestTrue(TEXT("LLMGetTagUniqueName returns None for invalid tags"), Name.IsNone())
92 Возвращает true
```

<a id="sym-1193075"></a>

## FTopologicalSortTest::RunTest

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 97 · function

```
bool FTopologicalSortTest::RunTest(const FString & Parameters)
```

AST · строки 97–174

```
99 Объявляет — TArray<TArray<int32>> Edges;
100 Объявляет — auto AppendEdges = [&Edges](int32 InVertex, int32* OutEdges, int32& OutNumEdges) { TArray<int32>& VertexEdges = Edges[InVertex]; OutNumEdges = VertexEdges.Num(); if (OutNumEdges) { FMemory::Memcpy(OutEdges, VertexEdges.GetData(), OutNumEdges*sizeof(VertexEdges[0])); } };
116 Объявляет — TArray<TArray<int32>> RootToLeafEdges;
117 Вызывает RootToLeafEdges.Add(TArray<int32>{ 1, 2})
118 Вызывает RootToLeafEdges.Add(TArray<int32>{ 2 })
119 Вызывает RootToLeafEdges.AddDefaulted()
121 Записывает в Edges значение RootToLeafEdges
122 Вызывает LLMAlgo::TopologicalSortRootToLeaf(Edges, AppendEdges)
123 Вызывает TestTrue(TEXT("SimpleCase pre-sorted RootToLeaf remains stable sorted"), Edges == RootToLeafEdges)
125 Объявляет — TArray<TArray<int32>> ReverseEdges;
126 Цикл — for (int n = RootToLeafEdges.Num() - 1; n >= 0; --n)
128   Вызывает ReverseEdges.Add(RootToLeafEdges[n])
130 Вызывает LLMAlgo::TopologicalSortLeafToRoot(Edges, AppendEdges)
131 Вызывает TestTrue(TEXT("SimpleCase reverse-sorted RootToLeaf sorts into reverse order"), Edges == ReverseEdges)
133 Объявляет — TArray<TArray<int32>> LeafToRootEdges;
134 Вызывает LeafToRootEdges.AddDefaulted()
135 Вызывает LeafToRootEdges.Add(TArray<int32>{ 0})
136 Вызывает LeafToRootEdges.Add(TArray<int32>{ 1,0 })
137 Записывает в Edges значение LeafToRootEdges
138 Вызывает LLMAlgo::TopologicalSortLeafToRoot(Edges, AppendEdges)
139 Вызывает TestTrue(TEXT("SimpleCase pre-sorted LeafToRoof remains stable sorted"), Edges == LeafToRootEdges)
141 Вызывает ReverseEdges.Reset()
142 Цикл — for (int n = LeafToRootEdges.Num() - 1; n >= 0; --n)
144   Вызывает ReverseEdges.Add(LeafToRootEdges[n])
146 Вызывает LLMAlgo::TopologicalSortRootToLeaf(Edges, AppendEdges)
147 Вызывает TestTrue(TEXT("SimpleCase reverse-sorted LeafToRoof sorts into reverse order"), Edges == ReverseEdges)
159 Объявляет — TArray<TArray<int32>> CycleEdges;
160 Вызывает CycleEdges.Add(TArray<int32>{ 1, 2})
161 Вызывает CycleEdges.Add(TArray<int32>{ 2 })
162 Вызывает CycleEdges.Add(TArray<int32>{ 1,3 })
163 Вызывает CycleEdges.AddDefaulted()
165 Записывает в Edges значение CycleEdges
166 Вызывает LLMAlgo::TopologicalSortLeafToRoot(Edges, AppendEdges)
167 Вызывает TestTrue(TEXT("Cycle correctly sorts target of cycle first in LeafToRoot order"), Edges[0] == CycleEdges[3])
168 Вызывает TestTrue(TEXT("Cycle correctly sorts referencer of cycle last in LeafToRoot order"), Edges[3] == CycleEdges[0])
169 Вызывает TestTrue(TEXT("Cycle correctly sorts vertex1 of cycle at an unspecified location into the middle"), Edges[1] == CycleEdges[1] || Edges[1] == CycleEdges[2])
170 Вызывает TestTrue(TEXT("Cycle correctly sorts vertex2 of cycle at an unspecified location into the middle"), (Edges[2] == CycleEdges[1] || Edges[2] == CycleEdges[2]) && Edges[2] != Edges[1])
173 Возвращает !HasAnyErrors()
```

<a id="sym-1193076"></a>

## FTopologicalSortTest::RunTest::__anon124377480102

Source/Runtime/Core/Private/HAL/LLM/LLMTest.cpp, строка 101 · function

```
FTopologicalSortTest::RunTest::__anon124377480102(int32 InVertex, int32* OutEdges, int32& OutNumEdges)
```

Лямбда AST · строки 101–108

```
100 Захват лямбды — [&Edges]
102 Объявляет — TArray<int32>& VertexEdges = Edges[InVertex];
103 Записывает в OutNumEdges значение VertexEdges.Num()
104 Если (OutNumEdges)
106   Вызывает FMemory::Memcpy(OutEdges, VertexEdges.GetData(), OutNumEdges*sizeof(VertexEdges[0]))
```

<a id="sym-1193077"></a>

## UE::Core::Private::OnInvalidLLMAllocatorNum

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.cpp, строка 9 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidLLMAllocatorNum(int32 IndexSize,int64 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 9–13

```
11 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TSizedLLMAllocator<%d> to an invalid size of % " INT64_FMT " with element size %" SIZE_T_FMT), IndexSize, NewNum, NumBytesPerElement)
12 Цикл — for (;;)
12   Операция — ;
```

<a id="sym-1193078"></a>

## TSizedLLMAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.cpp, строка 15 · prototype

```
void TSizedLLMAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193146)

<a id="sym-1193079"></a>

## TSizedLLMAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.cpp, строка 16 · prototype

```
void TSizedLLMAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193146)

<a id="sym-1193080"></a>

## FLLMArray::FLLMArray

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 38 · function

```
FLLMArray::FLLMArray()
```

AST · строки 38–44

```
39 Инициализирует — : Array(StaticArray) , Count(0) , Capacity(StaticArrayCapacity) , Allocator(nullptr)
43 Пустое тело функции.
```

<a id="sym-1193081"></a>

## FLLMArray::~FLLMArray

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 46 · function

```
FLLMArray::~FLLMArray()
```

Передаёт управление Clear с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Clear(true)
```

<a id="sym-1193082"></a>

## FLLMArray::SetAllocator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 51 · function

```
void FLLMArray::SetAllocator(UE::LLMPrivate::FLLMAllocator * InAllocator)
```

Выполняет присваивание Allocator из InAllocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в Allocator значение InAllocator
```

<a id="sym-1193083"></a>

## FLLMArray::Num

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 56 · function

```
SizeType FLLMArray::Num() const
```

AST · строки 56–59

```
58 Возвращает Count
```

<a id="sym-1193084"></a>

## FLLMArray::Clear

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 61 · function

```
void FLLMArray::Clear(bool ReleaseMemory=false)
```

AST · строки 61–73

```
63 Если (ReleaseMemory)
65   Если (Array != StaticArray)
67     Вызывает Allocator->Free(Array, Capacity * sizeof(T))
68     Записывает в Array значение StaticArray
70   Записывает в Capacity значение StaticArrayCapacity
72 Записывает в Count значение 0
```

<a id="sym-1193085"></a>

## FLLMArray::Add

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 75 · function

```
void FLLMArray::Add(const T & Item)
```

AST · строки 75–90

```
77 Если (Count == Capacity)
79   Объявляет — SizeType NewCapacity = DefaultCapacity;
80   Если (Capacity)
82     Записывает в NewCapacity значение Capacity + (Capacity / 2)
83     Вызывает ensureMsgf(NewCapacity > Capacity, TEXT("Unsigned integer overflow."))
85   Вызывает Reserve(NewCapacity)
88 Записывает в Array[Count] значение Item
89 Операция — ++Count
```

<a id="sym-1193086"></a>

## FLLMArray::RemoveLast

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 92 · function

```
T FLLMArray::RemoveLast()
```

AST · строки 92–99

```
94 Вызывает LLMCheck(Count > 0)
95 Операция — --Count
96 Объявляет — T Last = Array[Count];
98 Возвращает Last
```

<a id="sym-1193087"></a>

## FLLMArray::operator []

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 101 · function

```
T & FLLMArray::operator [](SizeType Index)
```

Границы Ctags · строки 101–105

```
103 Вызывает LLMCheck(Index >= 0 && Index < Count)
104 Возвращает Array[Index]
```

<a id="sym-1193088"></a>

## FLLMArray::operator []

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 107 · function

```
const T & FLLMArray::operator [](SizeType Index) const
```

Границы Ctags · строки 107–111

```
109 Вызывает LLMCheck(Index >= 0 && Index < Count)
110 Возвращает Array[Index]
```

<a id="sym-1193089"></a>

## FLLMArray::GetData

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 113 · function

```
const T * FLLMArray::GetData() const
```

AST · строки 113–115

```
114 Возвращает Array
```

<a id="sym-1193090"></a>

## FLLMArray::GetLast

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 117 · function

```
T & FLLMArray::GetLast()
```

Границы Ctags · строки 117–121

```
119 Вызывает LLMCheck(Count > 0)
120 Возвращает Array[Count - 1]
```

<a id="sym-1193091"></a>

## FLLMArray::Reserve

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 123 · function

```
void FLLMArray::Reserve(SizeType NewCapacity)
```

AST · строки 123–162

```
125 Если (NewCapacity == Capacity)
127   Завершает вызов без значения
130 Если (NewCapacity <= StaticArrayCapacity)
132   Если (Array != StaticArray)
134     Если (Count)
136       Вызывает memcpy(StaticArray, Array, Count * sizeof(T))
138     Вызывает Allocator->Free(Array, Capacity * sizeof(T))
140     Записывает в Array значение StaticArray
141     Записывает в Capacity значение StaticArrayCapacity
144 Иначе
146   Записывает в NewCapacity значение AlignArbitrary(NewCapacity, ItemsPerPage)
148   Объявляет — T* NewArray = (T*)Allocator->Alloc(NewCapacity * sizeof(T));
150   Если (Count)
152     Вызывает memcpy(NewArray, Array, Count * sizeof(T))
154   Если (Array != StaticArray)
156     Вызывает Allocator->Free(Array, Capacity * sizeof(T))
159   Записывает в Array значение NewArray
160   Записывает в Capacity значение NewCapacity
```

<a id="sym-1193092"></a>

## FLLMArray::operator =

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 164 · function

```
void FLLMArray::operator =(const FLLMArray<T> & Other)
```

AST · строки 164–170

```
166 Вызывает Clear()
167 Вызывает Reserve(Other.Count)
168 Вызывает memcpy(Array, Other.Array, Other.Count * sizeof(T))
169 Записывает в Count значение Other.Count
```

<a id="sym-1193093"></a>

## FLLMArray::Trim

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 172 · function

```
void FLLMArray::Trim()
```

AST · строки 172–179

```
175 Если (Array != StaticArray && Count < (Capacity - (Capacity / 4)))
177   Вызывает Reserve(Count)
```

<a id="sym-1193094"></a>

## LLMMap::LLMMap

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 211 · function

```
LLMMap::LLMMap()
```

AST · строки 211–214

```
212 Инициализирует — : bAllStripesLocked(false)
213 Пустое тело функции.
```

<a id="sym-1193095"></a>

## LLMMap::~LLMMap

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 216 · function

```
LLMMap::~LLMMap()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Clear()
```

<a id="sym-1193096"></a>

## LLMMap::SetAllocator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 221 · function

```
void LLMMap::SetAllocator(UE::LLMPrivate::FLLMAllocator * InAllocator,SizeType InDefaultCapacity=DefaultCapacity)
```

AST · строки 221–235

```
223 Перебор — for (StripeData& Stripe : MapStripes)
225   Записывает в Stripe.Allocator значение InAllocator
227   Вызывает Stripe.Keys.SetAllocator(InAllocator)
228   Вызывает Stripe.KeyHashes.SetAllocator(InAllocator)
229   Вызывает Stripe.Values1.SetAllocator(InAllocator)
230   Вызывает Stripe.Values2.SetAllocator(InAllocator)
231   Вызывает Stripe.FreeKeyIndices.SetAllocator(InAllocator)
233   Вызывает Stripe.Reserve(InDefaultCapacity / StripeCount)
```

<a id="sym-1193097"></a>

## LLMMap::Clear

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 237 · function

```
void LLMMap::Clear()
```

AST · строки 237–254

```
239 Перебор — for (StripeData& Stripe : MapStripes)
241   Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
243   Вызывает Stripe.Keys.Clear(true)
244   Вызывает Stripe.KeyHashes.Clear(true)
245   Вызывает Stripe.Values1.Clear(true)
246   Вызывает Stripe.Values2.Clear(true)
247   Вызывает Stripe.FreeKeyIndices.Clear(true)
249   Вызывает Stripe.Allocator->Free(Stripe.Map, Stripe.Capacity * sizeof(SizeType))
250   Записывает в Stripe.Map значение NULL
251   Записывает в Stripe.Count значение 0
252   Записывает в Stripe.Capacity значение 0
```

<a id="sym-1193098"></a>

## LLMMap::Add

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 258 · function

```
void LLMMap::Add(const TKey & Key,const TValue1 & Value1,const TValue2 & Value2)
```

AST · строки 258–327

```
260 Объявляет — SizeType KeyHash = Key.GetHashCode();
261 Объявляет — StripeData& Stripe = MapStripes[GetStripeIndex(KeyHash)];
263 Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
265 Вызывает LLMCheck(Stripe.Map)
267 Объявляет — SizeType MapIndex = Stripe.GetMapIndex(Key, KeyHash);
268 Объявляет — SizeType KeyIndex = Stripe.Map[MapIndex];
270 Если (KeyIndex != InvalidIndex)
272   Объявляет — static bool ShownWarning = false;
273   Если (!ShownWarning)
275     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("LLM WARNING: Replacing allocation in tracking map. Alloc/Free Mismatch.\n"))
276     Записывает в ShownWarning значение true
279   Записывает в Stripe.Values1[KeyIndex] значение Value1
280   Записывает в Stripe.Values2[KeyIndex] значение Value2
282 Иначе
287   Объявляет — SizeType MaxCount = (Stripe.Capacity >= 256U * 256U ? (Stripe.Capacity / 256U) * Margin : (Margin * Stripe.Capacity) / 256U);
288   Если (Stripe.Count >= MaxCount)
290     Если (Stripe.Capacity * 2 < Stripe.Capacity)
293       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("LLM Error: Integer overflow in LLMap::Add, Capacity has reached its maximum size.\n"))
294       Вызывает PLATFORM_BREAK()
296     Если (Stripe.Count > MaxCount)
300       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("LLM Assertion failure: Count > MaxCount.\n"))
301       Вызывает PLATFORM_BREAK()
303     Вызывает Stripe.Grow()
304     Записывает в MapIndex значение Stripe.GetMapIndex(Key, KeyHash)
307   Если (Stripe.FreeKeyIndices.Num())
309     Объявляет — SizeType FreeIndex = Stripe.FreeKeyIndices.RemoveLast();
310     Записывает в Stripe.Map[MapIndex] значение FreeIndex
311     Записывает в Stripe.Keys[FreeIndex] значение Key
312     Записывает в Stripe.KeyHashes[FreeIndex] значение KeyHash
313     Записывает в Stripe.Values1[FreeIndex] значение Value1
314     Записывает в Stripe.Values2[FreeIndex] значение Value2
316   Иначе
318     Записывает в Stripe.Map[MapIndex] значение Stripe.Keys.Num()
319     Вызывает Stripe.Keys.Add(Key)
320     Вызывает Stripe.KeyHashes.Add(KeyHash)
321     Вызывает Stripe.Values1.Add(Value1)
322     Вызывает Stripe.Values2.Add(Value2)
325   Операция — ++Stripe.Count
```

<a id="sym-1193099"></a>

## LLMMap::GetValue

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 329 · function

```
Values LLMMap::GetValue(const TKey & Key)
```

AST · строки 329–335

```
331 Объявляет — Values RetValues;
332 Записывает в RetValues.Key значение Find(Key, RetValues.Value1, RetValues.Value2)
333 Вызывает LLMEnsure(RetValues.Key)
334 Возвращает RetValues
```

<a id="sym-1193100"></a>

## LLMMap::Find

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 337 · function

```
TKey LLMMap::Find(const TKey & Key,TValue1 & OutValue1,TValue2 & OutValue2) const
```

AST · строки 337–356

```
339 Объявляет — SizeType KeyHash = Key.GetHashCode();
340 Объявляет — const StripeData& Stripe = MapStripes[GetStripeIndex(KeyHash)];
342 Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
344 Объявляет — SizeType MapIndex = Stripe.GetMapIndex(Key, KeyHash);
346 Объявляет — SizeType KeyIndex = Stripe.Map[MapIndex];
347 Если (KeyIndex == InvalidIndex)
349   Возвращает TKey()
352 Записывает в OutValue1 значение Stripe.Values1[KeyIndex]
353 Записывает в OutValue2 значение Stripe.Values2[KeyIndex]
355 Возвращает Stripe.Keys[KeyIndex]
```

<a id="sym-1193101"></a>

## LLMMap::Remove

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 358 · function

```
bool LLMMap::Remove(const TKey & Key,Values & OutValues)
```

AST · строки 358–450

```
360 Объявляет — SizeType KeyHash = Key.GetHashCode();
361 Объявляет — StripeData& Stripe = MapStripes[GetStripeIndex(KeyHash)];
363 Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
365 Вызывает LLMCheck(Stripe.Map)
367 Объявляет — SizeType MapIndex = Stripe.GetMapIndex(Key, KeyHash);
368 Если (!Stripe.IsItemInUse(MapIndex))
370   Возвращает false
373 Объявляет — SizeType KeyIndex = Stripe.Map[MapIndex];
375 Записывает в OutValues.Key значение Stripe.Keys[KeyIndex]
376 Записывает в OutValues.Value1 значение Stripe.Values1[KeyIndex]
377 Записывает в OutValues.Value2 значение Stripe.Values2[KeyIndex]
379 Если (KeyIndex == Stripe.Keys.Num() - 1)
381   Вызывает Stripe.Keys.RemoveLast()
382   Вызывает Stripe.KeyHashes.RemoveLast()
383   Вызывает Stripe.Values1.RemoveLast()
384   Вызывает Stripe.Values2.RemoveLast()
386 Иначе
388   Вызывает Stripe.FreeKeyIndices.Add(KeyIndex)
392 Объявляет — SizeType IndexIter = MapIndex;
393 Объявляет — SizeType FirstIndex = MapIndex;
394 Если (!IndexIter)
396   Записывает в IndexIter значение Stripe.Capacity
398 Операция — --IndexIter
399 Цикл с условием — while (Stripe.IsItemInUse(IndexIter))
401   Записывает в FirstIndex значение IndexIter
402   Если (!IndexIter)
404     Записывает в IndexIter значение Stripe.Capacity
406   Операция — --IndexIter
409 Объявляет — bool Found = false;
410 Цикл — for (;;)
413   Объявляет — SizeType IndexIter2 = (MapIndex + 1) & (Stripe.Capacity - 1);
415   Объявляет — SizeType SwapIndex = InvalidIndex;
416   Цикл с условием — while (Stripe.IsItemInUse(IndexIter2))
418     Объявляет — SizeType SearchKeyIndex = Stripe.Map[IndexIter2];
419     Объявляет — const SizeType SearchHashCode = Stripe.KeyHashes[SearchKeyIndex];
420     Объявляет — const SizeType SearchInsertIndex = SearchHashCode & (Stripe.Capacity - 1);
422     Если (Stripe.InRange(SearchInsertIndex, FirstIndex, MapIndex))
424       Записывает в SwapIndex значение IndexIter2
425       Записывает в Found значение true
428     Записывает в IndexIter2 значение (IndexIter2 + 1) & (Stripe.Capacity - 1)
432   Если (Found)
434     Записывает в Stripe.Map[MapIndex] значение Stripe.Map[SwapIndex]
435     Записывает в MapIndex значение SwapIndex
436     Записывает в Found значение false
438   Иначе
440     Выходит из ближайшего цикла или switch — break;
445 Записывает в Stripe.Map[MapIndex] значение InvalidIndex
447 Операция — --Stripe.Count
449 Возвращает true
```

<a id="sym-1193102"></a>

## LLMMap::Num

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 452 · function

```
SizeType LLMMap::Num() const
```

AST · строки 452–461

```
454 Объявляет — SizeType TotalCount = 0;
455 Перебор — for (StripeData& Stripe : MapStripes)
457   Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
458   Обновляет TotalCount операцией += с Stripe.Count
460 Возвращает TotalCount
```

<a id="sym-1193103"></a>

## LLMMap::HasKey

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 463 · function

```
bool LLMMap::HasKey(const TKey & Key)
```

AST · строки 463–472

```
465 Объявляет — SizeType KeyHash = Key.GetHashCode();
466 Объявляет — StripeData& Stripe = MapStripes[GetStripeIndex(KeyHash)];
468 Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
470 Объявляет — SizeType MapIndex = Stripe.GetMapIndex(Key, KeyHash);
471 Возвращает Stripe.IsItemInUse(MapIndex)
```

<a id="sym-1193104"></a>

## LLMMap::Trim

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 474 · function

```
void LLMMap::Trim()
```

AST · строки 474–486

```
476 Перебор — for (StripeData& Stripe : MapStripes)
478   Объявляет — UE::TUniqueLock AllocationScopeLock(Stripe.Mutex);
480   Вызывает Stripe.Keys.Trim()
481   Вызывает Stripe.KeyHashes.Trim()
482   Вызывает Stripe.Values1.Trim()
483   Вызывает Stripe.Values2.Trim()
484   Вызывает Stripe.FreeKeyIndices.Trim()
```

<a id="sym-1193105"></a>

## LLMMap::FBaseIterator::operator ++

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 491 · function

```
FBaseIterator & LLMMap::FBaseIterator::operator ++()
```

Границы Ctags · строки 491–511

```
493 Операция — ++MapIndex
494 Цикл с условием — while (StripeIndex < StripeCount)
496   Объявляет — StripeData& Stripe = MapRef.MapStripes[StripeIndex];
497   Цикл с условием — while (MapIndex < Stripe.Capacity)
499     Если (Stripe.IsItemInUse(MapIndex))
501       Возвращает *this
503     Операция — MapIndex++
506   Операция — ++StripeIndex
507   Записывает в MapIndex значение 0
510 Возвращает *this
```

<a id="sym-1193106"></a>

## LLMMap::FBaseIterator::FBaseIterator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 515 · function

```
LLMMap::FBaseIterator::FBaseIterator(ThisType & InMap,bool bEnd)
```

AST · строки 515–529

```
516 Инициализирует — : MapRef(InMap), MapIndex(0)
518 Если (bEnd)
520   Записывает в StripeIndex значение StripeCount
521   Записывает в MapIndex значение 0
523 Иначе
525   Записывает в StripeIndex значение 0
526   Записывает в MapIndex значение -1
527   Операция — ++(*this)
```

<a id="sym-1193107"></a>

## LLMMap::FTuple::FTuple

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 544 · function

```
LLMMap::FTuple::FTuple(const TKey & InKey,TValue1 & InValue1,TValue2 & InValue2)
```

AST · строки 544–547

```
545 Инициализирует — :Key(InKey), Value1(InValue1), Value2(InValue2)
546 Пустое тело функции.
```

<a id="sym-1193108"></a>

## LLMMap::FIterator::FIterator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 554 · function

```
LLMMap::FIterator::FIterator(ThisType & InMap,bool bEnd)
```

AST · строки 554–557

```
555 Инициализирует — : FBaseIterator(InMap, bEnd)
556 Пустое тело функции.
```

<a id="sym-1193109"></a>

## LLMMap::FIterator::operator !=

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 559 · function

```
bool LLMMap::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 559–563

```
561 Возвращает FBaseIterator::StripeIndex != Other.FBaseIterator::StripeIndex || FBaseIterator::MapIndex != Other.FBaseIterator::MapIndex
```

<a id="sym-1193110"></a>

## LLMMap::FIterator::operator *

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 565 · function

```
FTuple LLMMap::FIterator::operator *() const
```

AST · строки 565–571

```
567 Объявляет — ThisType& LocalMap = FBaseIterator::MapRef;
568 Объявляет — StripeData& Stripe = LocalMap.MapStripes[FBaseIterator::StripeIndex];
569 Объявляет — SizeType KeyIndex = Stripe.Map[FBaseIterator::MapIndex];
570 Возвращает FTuple(Stripe.Keys[KeyIndex], Stripe.Values1[KeyIndex], Stripe.Values2[KeyIndex])
```

<a id="sym-1193111"></a>

## LLMMap::FConstTuple::FConstTuple

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 582 · function

```
LLMMap::FConstTuple::FConstTuple(const TKey & InKey,const TValue1 & InValue1,const TValue2 & InValue2)
```

AST · строки 582–585

```
583 Инициализирует — :Key(InKey), Value1(InValue1), Value2(InValue2)
584 Пустое тело функции.
```

<a id="sym-1193112"></a>

## LLMMap::FConstIterator::FConstIterator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 592 · function

```
LLMMap::FConstIterator::FConstIterator(const ThisType & InMap,bool bEnd)
```

AST · строки 592–595

```
593 Инициализирует — : FBaseIterator(const_cast<ThisType&>(InMap), bEnd)
594 Пустое тело функции.
```

<a id="sym-1193113"></a>

## LLMMap::FConstIterator::operator !=

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 597 · function

```
bool LLMMap::FConstIterator::operator !=(const FConstIterator & Other) const
```

AST · строки 597–601

```
599 Возвращает FBaseIterator::StripeIndex != Other.FBaseIterator::StripeIndex || FBaseIterator::MapIndex != Other.FBaseIterator::MapIndex
```

<a id="sym-1193114"></a>

## LLMMap::FConstIterator::operator *

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 603 · function

```
FConstTuple LLMMap::FConstIterator::operator *() const
```

AST · строки 603–609

```
605 Объявляет — ThisType& LocalMap = FBaseIterator::MapRef;
606 Объявляет — StripeData& Stripe = LocalMap.MapStripes[FBaseIterator::StripeIndex];
607 Объявляет — SizeType KeyIndex = Stripe.Map[FBaseIterator::MapIndex];
608 Возвращает FConstTuple(Stripe.Keys[KeyIndex], Stripe.Values1[KeyIndex], Stripe.Values2[KeyIndex])
```

<a id="sym-1193115"></a>

## LLMMap::begin

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 612 · function

```
FIterator LLMMap::begin()
```

AST · строки 612–616

```
614 Вызывает LLMCheck(bAllStripesLocked)
615 Возвращает FIterator(*this, false)
```

<a id="sym-1193116"></a>

## LLMMap::end

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 618 · function

```
FIterator LLMMap::end()
```

Возвращает результат FIterator с аргументами *this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FIterator(*this, true)
```

<a id="sym-1193117"></a>

## LLMMap::begin

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 623 · function

```
FConstIterator LLMMap::begin() const
```

AST · строки 623–627

```
625 Вызывает LLMCheck(bAllStripesLocked)
626 Возвращает FConstIterator(*this, false)
```

<a id="sym-1193118"></a>

## LLMMap::end

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 629 · function

```
FConstIterator LLMMap::end() const
```

Возвращает результат FConstIterator с аргументами *this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает FConstIterator(*this, true)
```

<a id="sym-1193119"></a>

## LLMMap::LockAll

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 634 · function

```
void LLMMap::LockAll()
```

AST · строки 634–645

```
637 Вызывает AllStripesMutex.Lock()
638 Вызывает LLMCheck(bAllStripesLocked == false)
639 Записывает в bAllStripesLocked значение true
641 Перебор — for (StripeData& Stripe : MapStripes)
643   Вызывает Stripe.Mutex.Lock()
```

<a id="sym-1193120"></a>

## LLMMap::UnlockAll

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 647 · function

```
void LLMMap::UnlockAll()
```

AST · строки 647–657

```
649 Перебор — for (StripeData& Stripe : MapStripes)
651   Вызывает Stripe.Mutex.Unlock()
654 Вызывает LLMCheck(bAllStripesLocked == true)
655 Записывает в bAllStripesLocked значение false
656 Вызывает AllStripesMutex.Unlock()
```

<a id="sym-1193121"></a>

## LLMMap::GetStripeIndex

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 667 · function

```
uint32 LLMMap::GetStripeIndex(uint32 KeyHash)
```

AST · строки 667–671

```
670 Возвращает (StripeCount == 1) ? 0 : KeyHash >> (32 - FMath::Max(StripeCountLog2, 1))
```

<a id="sym-1193122"></a>

## LLMMap::GetStripeIndex

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 673 · function

```
uint32 LLMMap::GetStripeIndex(uint64 KeyHash)
```

AST · строки 673–677

```
676 Возвращает static_cast<uint32>((StripeCount == 1) ? 0 : KeyHash >> (64 - FMath::Max(StripeCountLog2, 1)))
```

<a id="sym-1193123"></a>

## LLMMap::StripeData::StripeData

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 681 · function

```
LLMMap::StripeData::StripeData()
```

AST · строки 681–690

```
682 Инициализирует — : Allocator(nullptr) , Map(nullptr) , Count(0) , Capacity(0) #ifdef PROFILE_LLMMAP , IterAcc(0) , IterCount(0)
690 Пустое тело функции.
```

<a id="sym-1193124"></a>

## LLMMap::StripeData::Reserve

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 692 · function

```
void LLMMap::StripeData::Reserve(SizeType NewCapacity)
```

AST · строки 692–724

```
694 Записывает в NewCapacity значение FMath::Max(NewCapacity, (SizeType)1)
695 Записывает в NewCapacity значение static_cast<SizeType>(FPlatformMath::RoundUpToPowerOfTwo64(static_cast<uint64>(NewCapacity)))
698 Объявляет — SizeType* OldMap = Map;
699 Объявляет — SizeType OldCapacity = Capacity;
701 Вызывает LLMCheck(NewCapacity > OldCapacity)
704 Записывает в Capacity значение NewCapacity
705 Записывает в Map значение (SizeType*)Allocator->Alloc(NewCapacity * sizeof(SizeType))
707 Цикл — for (SizeType Index = 0; Index < NewCapacity; ++Index)
708   Записывает в Map[Index] значение InvalidIndex
711 Объявляет — SizeType* OldItem = OldMap;
712 Цикл — for (SizeType Index = 0; Index < OldCapacity; ++Index, ++OldItem)
714   Объявляет — SizeType KeyIndex = *OldItem;
716   Если (KeyIndex != InvalidIndex)
718     Объявляет — SizeType MapIndex = GetMapIndex(Keys[KeyIndex], KeyHashes[KeyIndex]);
719     Записывает в Map[MapIndex] значение KeyIndex
723 Вызывает Allocator->Free(OldMap, OldCapacity * sizeof(SizeType))
```

<a id="sym-1193125"></a>

## LLMMap::StripeData::IsItemInUse

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 726 · function

```
bool LLMMap::StripeData::IsItemInUse(SizeType MapIndex) const
```

AST · строки 726–729

```
728 Возвращает Map[MapIndex] != InvalidIndex
```

<a id="sym-1193126"></a>

## LLMMap::StripeData::GetMapIndex

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 731 · function

```
SizeType LLMMap::StripeData::GetMapIndex(const TKey & Key,SizeType Hash) const
```

AST · строки 731–761

```
733 Объявляет — SizeType Mask = Capacity - 1;
734 Объявляет — SizeType MapIndex = Hash & Mask;
735 Объявляет — SizeType KeyIndex = Map[MapIndex];
737 Цикл с условием — while (KeyIndex != InvalidIndex && !(Keys[KeyIndex] == Key))
739   Записывает в MapIndex значение (MapIndex + 1) & Mask
740   Записывает в KeyIndex значение Map[MapIndex]
741   Ветка препроцессора — #ifdef PROFILE_LLMMAP
742     Операция — ++IterAcc
746 Ветка препроцессора — #ifdef PROFILE_LLMMAP
747   Операция — ++IterCount
748   Объявляет — double Average = IterAcc / (double)IterCount;
749   Если (Average > 2.0)
751     Объявляет — static double LastWriteTime = 0.0;
752     Объявляет — double Now = FPlatformTime::Seconds();
753     Если (Now - LastWriteTime > 5)
755       Записывает в LastWriteTime значение Now
756       Вызывает UE_LOGF(LogStats, Log, "WARNING: LLMMap average: %f\n", (float)Average)
760 Возвращает MapIndex
```

<a id="sym-1193127"></a>

## LLMMap::StripeData::Grow

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 764 · function

```
void LLMMap::StripeData::Grow()
```

AST · строки 764–768

```
766 Объявляет — SizeType NewCapacity = Capacity ? 2 * Capacity : DefaultCapacity / StripeCount;
767 Вызывает Reserve(NewCapacity)
```

<a id="sym-1193128"></a>

## LLMMap::StripeData::InRange

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 770 · function

```
bool LLMMap::StripeData::InRange(const SizeType Index,const SizeType StartIndex,const SizeType EndIndex)
```

AST · строки 770–778

```
775 Возвращает (StartIndex <= EndIndex) ? Index >= StartIndex && Index <= EndIndex : Index >= StartIndex || Index <= EndIndex
```

<a id="sym-1193129"></a>

## PointerKey::PointerKey

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 814 · prototype

```
PointerKey::PointerKey()
```

Явное объявление · строки 814–814

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1193130"></a>

## PointerKey::PointerKey

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 815 · function

```
PointerKey::PointerKey(const void * InPointer,uint16 ExtraData=0)
```

AST · строки 815–820

```
816 Инициализирует — : Pointer((UPTRINT(InPointer) << 16) | UPTRINT(ExtraData))
818 Операция — static_assert(sizeof(InPointer) == 8, "LLM only supports 64 bit platforms");
819 Вызывает LLMEnsure(UPTRINT(InPointer) && UPTRINT(InPointer) <= 0x0000'ffff'ffff'ffff)
```

<a id="sym-1193131"></a>

## PointerKey::GetHashCode

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 821 · function

```
LLMNumAllocsType PointerKey::GetHashCode() const
```

AST · строки 821–824

```
823 Возвращает GetHashCodeImpl<sizeof(LLMNumAllocsType), sizeof(void*)>()
```

<a id="sym-1193132"></a>

## PointerKey::operator ==

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 825 · function

```
bool PointerKey::operator ==(const PointerKey & other) const
```

AST · строки 825–825

```
825 Возвращает GetPointer() == other.GetPointer()
```

<a id="sym-1193133"></a>

## PointerKey::operator bool

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 826 · function

```
PointerKey::operator bool() const
```

Границы Ctags · строки 826–826

```
826 Возвращает !!Pointer
```

<a id="sym-1193134"></a>

## PointerKey::GetPointer

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 827 · function

```
void * PointerKey::GetPointer() const
```

AST · строки 827–827

```
827 Возвращает (void*)(Pointer >> 16)
```

<a id="sym-1193135"></a>

## PointerKey::GetExtraData

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 828 · function

```
uint64 PointerKey::GetExtraData() const
```

Возвращает результат uint64 с аргументами Pointer & 0xffff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает uint64(Pointer & 0xffff)
```

<a id="sym-1193136"></a>

## PointerKey::GetHashCodeImpl

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 834 · function

```
LLMNumAllocsType PointerKey::GetHashCodeImpl() const
```

AST · строки 834–838

```
836 Операция — static_assert(HashSize == 0 && PointerSize == 0, "Converting void* to a LLMNumAllocsType - sized hashkey is not implemented for the current sizes.");
837 Возвращает (LLMNumAllocsType)(UPTRINT)GetPointer()
```

<a id="sym-1193137"></a>

## PointerKey::GetHashCodeImpl

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 841 · function

```
LLMNumAllocsType PointerKey::GetHashCodeImpl() const
```

AST · строки 841–853

```
844 Объявляет — uint64 Key = (uint64)GetPointer();
845 Записывает в Key значение (~Key) + (Key << 21)
846 Записывает в Key значение Key ^ (Key >> 24)
847 Записывает в Key значение Key * 265
848 Записывает в Key значение Key ^ (Key >> 14)
849 Записывает в Key значение Key * 21
850 Записывает в Key значение Key ^ (Key >> 28)
851 Записывает в Key значение Key + (Key << 31)
852 Возвращает (LLMNumAllocsType)Key
```

<a id="sym-1193138"></a>

## PointerKey::GetHashCodeImpl

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 856 · function

```
LLMNumAllocsType PointerKey::GetHashCodeImpl() const
```

AST · строки 856–868

```
859 Объявляет — uint64 Key = (uint64)GetPointer();
860 Записывает в Key значение (~Key) + (Key << 21)
861 Записывает в Key значение Key ^ (Key >> 24)
862 Записывает в Key значение Key * 265
863 Записывает в Key значение Key ^ (Key >> 14)
864 Записывает в Key значение Key * 21
865 Записывает в Key значение Key ^ (Key >> 28)
866 Записывает в Key значение Key + (Key << 31)
867 Возвращает (LLMNumAllocsType)Key
```

<a id="sym-1193139"></a>

## PointerKey::GetHashCodeImpl

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 871 · function

```
LLMNumAllocsType PointerKey::GetHashCodeImpl() const
```

AST · строки 871–882

```
874 Объявляет — uint64 Key = (uint64)GetPointer();
875 Записывает в Key значение (~Key) + (Key << 18)
876 Записывает в Key значение Key ^ (Key >> 31)
877 Записывает в Key значение Key * 21
878 Записывает в Key значение Key ^ (Key >> 11)
879 Записывает в Key значение Key + (Key << 6)
880 Записывает в Key значение Key ^ (Key >> 22)
881 Возвращает (LLMNumAllocsType)Key
```

<a id="sym-1193140"></a>

## UE::Core::Private::OnInvalidLLMAllocatorNum

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 887 · prototype

```
void UE::Core::Private::OnInvalidLLMAllocatorNum(int32 IndexSize,int64 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 982](symbols-1194.md#sym-1193146)

<a id="sym-1193141"></a>

## TSizedLLMAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 914 · function

```
TSizedLLMAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 914–917

```
915 Инициализирует — : Data(nullptr) , Size(0)
917 Пустое тело функции.
```

<a id="sym-1193142"></a>

## TSizedLLMAllocator::ForAnyElementType::MoveToEmptyFromOtherAllocator

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 926 · function

```
void TSizedLLMAllocator::ForAnyElementType::MoveToEmptyFromOtherAllocator(typename OtherAllocator::ForAnyElementType & Other)
```

AST · строки 926–939

```
928 Вызывает checkSlow((void*)this != (void*)&Other)
930 Если (Data)
932   Вызывает UE::LLMPrivate::FLLMAllocator::Get()->Free(Data, Size)
935 Записывает в Data значение Other.Data
936 Записывает в Size значение Other.Size
937 Записывает в Other.Data значение nullptr
938 Записывает в Other.Size значение 0
```

<a id="sym-1193143"></a>

## TSizedLLMAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 948 · function

```
void TSizedLLMAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 948–951

```
950 Вызывает this->MoveToEmptyFromOtherAllocator<TSizedLLMAllocator>(Other)
```

<a id="sym-1193144"></a>

## TSizedLLMAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 954 · function

```
TSizedLLMAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 954–960

```
956 Если (Data)
958   Вызывает UE::LLMPrivate::FLLMAllocator::Get()->Free(Data, Size)
```

<a id="sym-1193145"></a>

## TSizedLLMAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 962 · function

```
void * TSizedLLMAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 962–965

```
964 Возвращает Data
```

<a id="sym-1193146"></a>

## TSizedLLMAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 967 · function

```
void TSizedLLMAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 967–990

```
970 Если (Data || NewMax)
972   Операция — static_assert(sizeof(SizeType) <= sizeof(SIZE_T), "SIZE_T is expected to handle all possible sizes");
975   Объявляет — bool bInvalidResize = NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32;
976   Если (sizeof(SizeType) == sizeof(SIZE_T))
978     Записывает в bInvalidResize значение bInvalidResize || (SIZE_T)(USizeType)NewMax > (SIZE_T)TNumericLimits<SizeType>::Max() / NumBytesPerElement
980   Если (UNLIKELY(bInvalidResize))
982     Вызывает UE::Core::Private::OnInvalidLLMAllocatorNum(IndexSize, NewMax, NumBytesPerElement)
986   Объявляет — size_t NewSize = NewMax * NumBytesPerElement;
987   Записывает в Data значение UE::LLMPrivate::FLLMAllocator::Get()->Realloc(Data, Size, NewSize)
988   Записывает в Size значение NewSize
```

<a id="sym-1193147"></a>

## TSizedLLMAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 991 · function

```
SizeType TSizedLLMAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–994

```
993 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true)
```

<a id="sym-1193148"></a>

## TSizedLLMAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 995 · function

```
SizeType TSizedLLMAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1193149"></a>

## TSizedLLMAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 999 · function

```
SizeType TSizedLLMAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1002

```
1001 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1193150"></a>

## TSizedLLMAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1004 · function

```
SIZE_T TSizedLLMAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1004–1007

```
1006 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1193151"></a>

## TSizedLLMAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1009 · function

```
bool TSizedLLMAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 1009–1012

```
1011 Возвращает !!Data
```

<a id="sym-1193152"></a>

## TSizedLLMAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1014 · function

```
SizeType TSizedLLMAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 1014–1017

```
1016 Возвращает 0
```

<a id="sym-1193153"></a>

## TSizedLLMAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1020 · prototype

```
TSizedLLMAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1193154"></a>

## TSizedLLMAllocator::ForAnyElementType::operator =

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1021 · prototype

```
ForAnyElementType & TSizedLLMAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1193155"></a>

## TSizedLLMAllocator::ForElementType::ForElementType

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1035 · function

```
TSizedLLMAllocator::ForElementType::ForElementType()
```

AST · строки 1035–1036

```
1036 Пустое тело функции.
```

<a id="sym-1193156"></a>

## TSizedLLMAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1038 · function

```
ElementType * TSizedLLMAllocator::ForElementType::GetAllocation() const
```

AST · строки 1038–1041

```
1040 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1193157"></a>

## TSizedLLMAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1046 · prototype

```
FORCENOINLINE void TSizedLLMAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Комментарий исходника

```
Define the ResizeAllocation functions with the regular allocators as exported to avoid bloat
```

<a id="sym-1193158"></a>

## TSizedLLMAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1047 · prototype

```
FORCENOINLINE void TSizedLLMAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1193159"></a>

## LLMAlgoImpl::TopologicalSort

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1079 · prototype

```
void LLMAlgoImpl::TopologicalSort(T * VertexData,SizeType NumVertices,GetEdgesType GetEdges,ETopologicalSortOrder SortOrder)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193162)

<a id="sym-1193160"></a>

## LLMAlgo::TopologicalSortRootToLeaf

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1096 · function

```
void LLMAlgo::TopologicalSortRootToLeaf(RangeType && Range,GetEdgesType GetEdges)
```

AST · строки 1096–1099

```
1098 Вызывает TopologicalSort(GetData(Range), GetNum(Range), GetEdges, LLMAlgoImpl::ETopologicalSortOrder::RootToLeaf)
```

<a id="sym-1193161"></a>

## LLMAlgo::TopologicalSortLeafToRoot

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1113 · function

```
void LLMAlgo::TopologicalSortLeafToRoot(RangeType && Range,GetEdgesType GetEdges)
```

AST · строки 1113–1117

```
1115 Объявляет — using namespace LLMAlgoImpl;
1116 Вызывает TopologicalSort(GetData(Range), GetNum(Range), GetEdges, ETopologicalSortOrder::LeafToRoot)
```

<a id="sym-1193162"></a>

## LLMAlgoImpl::TopologicalSort

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1137 · function

```
void LLMAlgoImpl::TopologicalSort(T * VertexData,SizeType NumVertices,GetEdgesType GetEdges,ETopologicalSortOrder SortOrder)
```

AST · строки 1137–1243

```
1139 Если (NumVertices == 0)
1141   Завершает вызов без значения
1143 Вызывает LLMCheckf(NumVertices > 0, TEXT("Invalid number of vertices"))
1146 Объявляет — SizeType TraversalStart, TraversalEnd, TraversalDir;
1147 Если (SortOrder == ETopologicalSortOrder::RootToLeaf)
1149   Записывает в TraversalStart значение NumVertices - 1
1150   Записывает в TraversalEnd значение -1
1151   Записывает в TraversalDir значение -1
1153 Иначе
1155   Записывает в TraversalStart значение 0
1156   Записывает в TraversalEnd значение NumVertices
1157   Записывает в TraversalDir значение 1
1160 Объявляет — TArray<SizeType, FDefaultLLMAllocator> LeafToRootOrder;
1161 Вызывает LeafToRootOrder.Reserve(NumVertices)
1164 Объявляет — constexpr SizeType ExpectedMaxNumEdges = 16;
1165 Операция — struct FVisitData { SizeType Vertex; SizeType NextEdge; SizeType EdgeStart; }
1172 Объявляет — TArray<FVisitData, FDefaultLLMAllocator> Stack;
1173 Вызывает Stack.Reserve(NumVertices)
1175 Объявляет — TArray<SizeType, FDefaultLLMAllocator> EdgeBuffer;
1176 Вызывает EdgeBuffer.AddUninitialized(NumVertices)
1177 Объявляет — SizeType* EdgeBufferData = EdgeBuffer.GetData();
1179 Объявляет — TArray<SizeType, FDefaultLLMAllocator> EdgesOnStack;
1180 Вызывает EdgesOnStack.Reserve(NumVertices * ExpectedMaxNumEdges)
1182 Объявляет — TArray<bool, FDefaultLLMAllocator> Visited;
1183 Вызывает Visited.AddDefaulted(NumVertices)
1185 Объявляет — auto PushVertex = [&EdgesOnStack, &Stack, &GetEdges, &Visited, EdgeBufferData, NumVertices](SizeType Vertex) { Visited[Vertex] = true; Stack.Add(FVisitData{ Vertex, EdgesOnStack.Num(), EdgesOnStack.Num() }); SizeType NumEdges = static_cast<SizeType>(-1); GetEdges(Vertex, EdgeBufferData, NumEdges); LLMCheckf(0 <= NumEdges && NumEdges <= NumVertices, TEXT("GetEdges function passed into TopologicalSort did not write OutNumEdges, or wrote an invalid value")); EdgesOnStack.Append(EdgeBufferData, NumEdges); };
1195 Цикл — for (SizeType RootVertex = TraversalStart; RootVertex != TraversalEnd; RootVertex += TraversalDir)
1197   Если (Visited[RootVertex])
1199     Переходит к следующей итерации — continue;
1202   Вызывает PushVertex(RootVertex)
1203   Цикл с условием — while (Stack.Num() > 0)
1205     Объявляет — FVisitData& VisitData = Stack.Last();
1206     Объявляет — bool bPushed = false;
1207     Объявляет — SizeType NumEdgesOnStack = EdgesOnStack.Num();
1208     Цикл — for (; VisitData.NextEdge < NumEdgesOnStack; ++VisitData.NextEdge)
1210       Объявляет — SizeType TargetVertex = EdgesOnStack[VisitData.NextEdge];
1211       Если (!Visited[TargetVertex])
1213         Операция — ++VisitData.NextEdge
1214         Вызывает PushVertex(TargetVertex)
1215         Записывает в bPushed значение true
1216         Выходит из ближайшего цикла или switch — break;
1219     Если (!bPushed)
1221       Вызывает LeafToRootOrder.Add(VisitData.Vertex)
1222       Вызывает EdgesOnStack.SetNum(VisitData.EdgeStart, EAllowShrinking::No)
1223       Вызывает Stack.Pop(EAllowShrinking::No)
1228 Вызывает LLMCheck(LeafToRootOrder.Num() == NumVertices)
1230 Объявляет — TArray<T, FDefaultLLMAllocator> Original;
1231 Вызывает Original.Reserve(NumVertices)
1232 Цикл — for (SizeType n = 0; n < NumVertices; ++n)
1234   Вызывает Original.Add(MoveTemp(VertexData[n]))
1237 Цикл — for (SizeType LeafToRootIndex = 0; LeafToRootIndex < NumVertices; ++LeafToRootIndex)
1239   Объявляет — SizeType WriteIndex = TraversalStart + TraversalDir * LeafToRootIndex;
1240   Объявляет — SizeType ReadIndex = LeafToRootOrder[LeafToRootIndex];
1241   Записывает в VertexData[WriteIndex] значение MoveTemp(Original[ReadIndex])
```

<a id="sym-1193163"></a>

## LLMAlgoImpl::TopologicalSort::__anona61877720602

Source/Runtime/Core/Private/HAL/LLM/MemoryUtils.h, строка 1186 · function

```
LLMAlgoImpl::TopologicalSort::__anona61877720602(SizeType Vertex)
```

Лямбда AST · строки 1186–1193

```
1185 Захват лямбды — [&EdgesOnStack, &Stack, &GetEdges, &Visited, EdgeBufferData, NumVertices]
1187 Записывает в Visited[Vertex] значение true
1188 Вызывает Stack.Add(FVisitData{ Vertex, EdgesOnStack.Num(), EdgesOnStack.Num() })
1189 Объявляет — SizeType NumEdges = static_cast<SizeType>(-1);
1190 Вызывает GetEdges(Vertex, EdgeBufferData, NumEdges)
1191 Вызывает LLMCheckf(0 <= NumEdges && NumEdges <= NumVertices, TEXT("GetEdges function passed into TopologicalSort did not write OutNumEdges, or wrote an invalid value"))
1192 Вызывает EdgesOnStack.Append(EdgeBufferData, NumEdges)
```

<a id="sym-1193164"></a>

## AnsiMallocInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 30 · prototype

```
void * AnsiMallocInternal(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193174)

<a id="sym-1193165"></a>

## AnsiFreeInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 31 · prototype

```
void AnsiFreeInternal(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193176)

<a id="sym-1193166"></a>

## AnsiReallocInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 32 · prototype

```
void * AnsiReallocInternal(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193175)

<a id="sym-1193167"></a>

## AnsiGetAllocationSize

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 34 · function

```
SIZE_T AnsiGetAllocationSize(void * Original)
```

AST · строки 34–43

```
36 Ветка препроцессора — #if MALLOC_ANSI_USES__ALIGNED_MALLOC
37   Возвращает _aligned_msize(Original, 16, 0)
38   Ветка препроцессора — #elif PLATFORM_USE_ANSI_POSIX_MALLOC || PLATFORM_USE_ANSI_MEMALIGN
39     Возвращает malloc_usable_size(Original)
40     Ветка препроцессора — #else
41       Возвращает *((SIZE_T*)((uint8*)Original - sizeof(void*) - sizeof(SIZE_T)))
```

<a id="sym-1193168"></a>

## AnsiMalloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 45 · function

```
void * AnsiMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 45–57

```
47 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
49 Объявляет — void* Result = AnsiMallocInternal(Size, Alignment);
51 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Result, Size, ELLMTag::Untagged, ELLMAllocType::FMalloc))
53 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Result, Size))
54 Вызывает MemoryTrace_Alloc(uint64(Result), Size, Alignment, EMemoryTraceRootHeap::SystemMemory)
56 Возвращает Result
```

<a id="sym-1193169"></a>

## AnsiRealloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 59 · function

```
void * AnsiRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 59–75

```
61 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
62 Вызывает LLM_REALLOC_SCOPE(Ptr)
63 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Ptr, ELLMAllocType::FMalloc))
64 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
65 Вызывает MemoryTrace_ReallocFree(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
67 Объявляет — void* Result = AnsiReallocInternal(Ptr, NewSize, Alignment);
69 Вызывает MemoryTrace_ReallocAlloc(uint64(Result), NewSize, Alignment, EMemoryTraceRootHeap::SystemMemory)
70 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Result, NewSize))
71 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Result, NewSize, ELLMTag::Untagged, ELLMAllocType::FMalloc))
74 Возвращает Result
```

<a id="sym-1193170"></a>

## AnsiFree

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 77 · function

```
void AnsiFree(void * Ptr)
```

AST · строки 77–84

```
79 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Ptr, ELLMAllocType::FMalloc))
80 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
81 Вызывает MemoryTrace_Free(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
83 Вызывает AnsiFreeInternal(Ptr)
```

<a id="sym-1193171"></a>

## AnsiMallocUntracked

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 86 · function

```
void * AnsiMallocUntracked(SIZE_T Size,uint32 Alignment)
```

AST · строки 86–96

```
88 Объявляет — void* Result = AnsiMallocInternal(Size, Alignment);
93 Вызывает MemoryTrace_Alloc(uint64(Result), Size, Alignment, EMemoryTraceRootHeap::SystemMemory)
95 Возвращает Result
```

<a id="sym-1193172"></a>

## AnsiReallocUntracked

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 98 · function

```
void * AnsiReallocUntracked(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 98–110

```
103 Вызывает MemoryTrace_ReallocFree(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
105 Объявляет — void* Result = AnsiReallocInternal(Ptr, NewSize, Alignment);
107 Вызывает MemoryTrace_ReallocAlloc(uint64(Result), NewSize, Alignment, EMemoryTraceRootHeap::SystemMemory)
109 Возвращает Result
```

<a id="sym-1193173"></a>

## AnsiFreeUntracked

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 112 · function

```
void AnsiFreeUntracked(void * Ptr)
```

AST · строки 112–120

```
117 Вызывает MemoryTrace_Free(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
119 Вызывает AnsiFreeInternal(Ptr)
```

<a id="sym-1193174"></a>

## AnsiMallocInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 122 · function

```
void * AnsiMallocInternal(SIZE_T Size,uint32 Alignment)
```

AST · строки 122–146

```
124 Ветка препроцессора — #if MALLOC_ANSI_USES__ALIGNED_MALLOC
125   Объявляет — void* Result = _aligned_malloc(Size, Alignment);
126   Ветка препроцессора — #elif PLATFORM_USE_ANSI_POSIX_MALLOC
127     Объявляет — void* Result;
128     Если (UNLIKELY(posix_memalign(&Result, Alignment, Size) != 0))
130       Записывает в Result значение nullptr
132     Ветка препроцессора — #elif PLATFORM_USE_ANSI_MEMALIGN
133       Объявляет — void* Result = memalign(Alignment, Size);
134       Ветка препроцессора — #else
135         Объявляет — void* Ptr = malloc(Size + Alignment + sizeof(void*) + sizeof(SIZE_T));
136         Объявляет — void* Result = nullptr;
137         Если (Ptr)
139           Записывает в Result значение Align((uint8*)Ptr + sizeof(void*) + sizeof(SIZE_T), Alignment)
140           Записывает в *((void**)((uint8*)Result - sizeof(void*))) значение Ptr
141           Записывает в *((SIZE_T*)((uint8*)Result - sizeof(void*) - sizeof(SIZE_T))) значение Size
145 Возвращает Result
```

<a id="sym-1193175"></a>

## AnsiReallocInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 148 · function

```
void * AnsiReallocInternal(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 148–215

```
150 Объявляет — void* Result;
152 Ветка препроцессора — #if MALLOC_ANSI_USES__ALIGNED_MALLOC
153   Если (Ptr && NewSize)
155     Записывает в Result значение _aligned_realloc(Ptr, NewSize, Alignment)
157   Иначе
157     Если (Ptr == nullptr)
159       Записывает в Result значение _aligned_malloc(NewSize, Alignment)
161     Иначе
163       Вызывает _aligned_free(Ptr)
164       Записывает в Result значение nullptr
166   Ветка препроцессора — #elif PLATFORM_USE_ANSI_POSIX_MALLOC
167     Если (Ptr && NewSize)
169       Объявляет — SIZE_T UsableSize = malloc_usable_size(Ptr);
170       Если (UNLIKELY(posix_memalign(&Result, Alignment, NewSize) != 0))
172         Записывает в Result значение nullptr
174       Иначе
174         Если (LIKELY(UsableSize))
176           Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, UsableSize))
178       Вызывает free(Ptr)
180     Иначе
180       Если (Ptr == nullptr)
182         Если (UNLIKELY(posix_memalign(&Result, Alignment, NewSize) != 0))
184           Записывает в Result значение nullptr
187       Иначе
189         Вызывает free(Ptr)
190         Записывает в Result значение nullptr
192     Ветка препроцессора — #elif PLATFORM_USE_ANSI_MEMALIGN
193       Записывает в Result значение reallocalign(Ptr, NewSize, Alignment)
194       Ветка препроцессора — #else
195         Если (Ptr && NewSize)
198           Записывает в Result значение AnsiMallocInternal(NewSize, Alignment)
199           Объявляет — SIZE_T PtrSize = AnsiGetAllocationSize(Ptr);
200           Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, PtrSize))
201           Вызывает AnsiFreeInternal(Ptr)
203         Иначе
203           Если (Ptr == nullptr)
205             Записывает в Result значение AnsiMallocInternal(NewSize, Alignment)
207           Иначе
209             Записывает в Result значение nullptr
210             Вызывает AnsiFreeInternal(Ptr)
214 Возвращает Result
```

<a id="sym-1193176"></a>

## AnsiFreeInternal

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 217 · function

```
void AnsiFreeInternal(void * Ptr)
```

AST · строки 217–229

```
219 Ветка препроцессора — #if MALLOC_ANSI_USES__ALIGNED_MALLOC
220   Вызывает _aligned_free(Ptr)
221   Ветка препроцессора — #elif PLATFORM_USE_ANSI_POSIX_MALLOC || PLATFORM_USE_ANSI_MEMALIGN
222     Вызывает free(Ptr)
223     Ветка препроцессора — #else
224       Если (Ptr)
226         Вызывает free(*((void**)((uint8*)Ptr - sizeof(void*))))
```

<a id="sym-1193177"></a>

## FMallocAnsi::FMallocAnsi

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 231 · function

```
FMallocAnsi::FMallocAnsi()
```

AST · строки 231–239

```
233 Ветка препроцессора — #if PLATFORM_WINDOWS
235   Объявляет — intptr_t CrtHeapHandle = _get_heap_handle();
236   Объявляет — ULONG EnableLFH = 2;
237   Вызывает HeapSetInformation((void*)CrtHeapHandle, HeapCompatibilityInformation, &EnableLFH, sizeof(EnableLFH))
```

<a id="sym-1193178"></a>

## FMallocAnsi::TryMalloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 241 · function

```
void * FMallocAnsi::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 241–266

```
243 Ветка препроцессора — #if !UE_BUILD_SHIPPING
244   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
245   Если (LocalMaxSingleAlloc != 0 && Size > LocalMaxSingleAlloc)
247     Возвращает nullptr
251 Записывает в Alignment значение FMath::Max(Size >= 16 ? (uint32)16 : (uint32)8, Alignment)
253 Объявляет — void* Result;
255 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
257 Записывает в Result значение AnsiMallocInternal(Size, Alignment)
261 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Result, Size))
262 Вызывает MemoryTrace_Alloc(uint64(Result), Size, Alignment, EMemoryTraceRootHeap::SystemMemory)
265 Возвращает Result
```

<a id="sym-1193179"></a>

## FMallocAnsi::Malloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 268 · function

```
void * FMallocAnsi::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 268–278

```
270 Объявляет — void* Result = TryMalloc(Size, Alignment);
272 Если (Result == nullptr && Size)
274   Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
277 Возвращает Result
```

<a id="sym-1193180"></a>

## FMallocAnsi::TryRealloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 280 · function

```
void * FMallocAnsi::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 280–307

```
282 Ветка препроцессора — #if !UE_BUILD_SHIPPING
283   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
284   Если (LocalMaxSingleAlloc != 0 && NewSize > LocalMaxSingleAlloc)
286     Возвращает nullptr
290 Записывает в Alignment значение FMath::Max(NewSize >= 16 ? (uint32)16 : (uint32)8, Alignment)
292 Объявляет — void* Result;
296 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
297 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
298 Вызывает MemoryTrace_ReallocFree(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
300 Записывает в Result значение AnsiReallocInternal(Ptr, NewSize, Alignment)
302 Вызывает MemoryTrace_ReallocAlloc(uint64(Result), NewSize, Alignment, EMemoryTraceRootHeap::SystemMemory)
303 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Result, NewSize))
306 Возвращает Result
```

<a id="sym-1193181"></a>

## FMallocAnsi::Realloc

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 309 · function

```
void * FMallocAnsi::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 309–319

```
311 Объявляет — void* Result = TryRealloc(Ptr, NewSize, Alignment);
313 Если (Result == nullptr && NewSize != 0)
315   Вызывает FPlatformMemory::OnOutOfMemory(NewSize, Alignment)
318 Возвращает Result
```

<a id="sym-1193182"></a>

## FMallocAnsi::Free

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 321 · function

```
void FMallocAnsi::Free(void * Ptr)
```

AST · строки 321–329

```
325 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
326 Вызывает MemoryTrace_Free(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
328 Вызывает AnsiFreeInternal(Ptr)
```

<a id="sym-1193183"></a>

## FMallocAnsi::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 331 · function

```
bool FMallocAnsi::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 331–344

```
333 Если (!Original)
335   Возвращает false
338 Ветка препроцессора — #if MALLOC_ANSI_USES__ALIGNED_MALLOC
339   Возвращает false
340   Ветка препроцессора — #else
341     Записывает в SizeOut значение AnsiGetAllocationSize(Original)
342     Возвращает true
```

<a id="sym-1193184"></a>

## FMallocAnsi::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 346 · function

```
bool FMallocAnsi::IsInternallyThreadSafe() const
```

AST · строки 346–353

```
348 Ветка препроцессора — #if PLATFORM_IS_ANSI_MALLOC_THREADSAFE
349   Возвращает true
350   Ветка препроцессора — #else
351     Возвращает false
```

<a id="sym-1193185"></a>

## FMallocAnsi::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocAnsi.cpp, строка 355 · function

```
bool FMallocAnsi::ValidateHeap()
```

AST · строки 355–366

```
357 Ветка препроцессора — #if PLATFORM_WINDOWS
358   Объявляет — int32 Result = _heapchk();
359   Вызывает check(Result != _HEAPBADBEGIN)
360   Вызывает check(Result != _HEAPBADNODE)
361   Вызывает check(Result != _HEAPBADPTR)
362   Вызывает check(Result != _HEAPEMPTY)
363   Вызывает check(Result == _HEAPOK)
365 Возвращает true
```

<a id="sym-1193186"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 18 · prototype

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS DEFINE_STAT(STAT_Binned_OsCurrent)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Malloc binned allocator specific stats.
```

<a id="sym-1193187"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_Binned_OsPeak)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193188"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_Binned_WasteCurrent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193189"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_Binned_WastePeak)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193190"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 22 · prototype

```
DEFINE_STAT(STAT_Binned_UsedCurrent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193191"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_Binned_UsedPeak)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193192"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_Binned_CurrentAllocs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193193"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_Binned_TotalAllocs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193194"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_Binned_SlackCurrent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193195"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_Binned_NanoMallocPages_Current)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193196"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_Binned_NanoMallocPages_Peak)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193197"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_Binned_NanoMallocPages_WasteCurrent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193198"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_Binned_NanoMallocPages_WastePeak)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193199"></a>

## FMallocBinned::FPoolInfo::SetAllocationSizes

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 70 · function

```
void FMallocBinned::FPoolInfo::SetAllocationSizes(uint32 InBytes,UPTRINT InOsBytes,uint32 InTableIndex,uint32 SmallAllocLimt)
```

AST · строки 70–78

```
72 Записывает в TableIndex значение InTableIndex
73 Записывает в AllocSize значение InBytes
74 Если (TableIndex == SmallAllocLimt)
76   Записывает в FirstMem значение (FFreeMem*)InOsBytes
```

<a id="sym-1193200"></a>

## FMallocBinned::FPoolInfo::GetBytes

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 80 · function

```
uint32 FMallocBinned::FPoolInfo::GetBytes() const
```

AST · строки 80–83

```
82 Возвращает AllocSize
```

<a id="sym-1193201"></a>

## FMallocBinned::FPoolInfo::GetOsBytes

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 85 · function

```
UPTRINT FMallocBinned::FPoolInfo::GetOsBytes(uint32 InPageSize,uint32 SmallAllocLimt) const
```

AST · строки 85–95

```
87 Если (TableIndex == SmallAllocLimt)
89   Возвращает (UPTRINT)FirstMem
91 Иначе
93   Возвращает Align(AllocSize, InPageSize)
```

<a id="sym-1193202"></a>

## FMallocBinned::FPoolInfo::Link

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 97 · function

```
void FMallocBinned::FPoolInfo::Link(FPoolInfo * & Before)
```

AST · строки 97–106

```
99 Если ( Before )
101   Записывает в Before->PrevLink значение &Next
103 Записывает в Next значение Before
104 Записывает в PrevLink значение &Before
105 Записывает в Before значение this
```

<a id="sym-1193203"></a>

## FMallocBinned::FPoolInfo::Unlink

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 108 · function

```
void FMallocBinned::FPoolInfo::Unlink()
```

AST · строки 108–115

```
110 Если ( Next )
112   Записывает в Next->PrevLink значение PrevLink
114 Записывает в *PrevLink значение Next
```

<a id="sym-1193204"></a>

## FMallocBinned::PoolHashBucket::PoolHashBucket

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 126 · function

```
FMallocBinned::PoolHashBucket::PoolHashBucket()
```

AST · строки 126–132

```
128 Записывает в Key значение 0
129 Записывает в FirstPool значение nullptr
130 Записывает в Prev значение this
131 Записывает в Next значение this
```

<a id="sym-1193205"></a>

## FMallocBinned::PoolHashBucket::Link

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 134 · function

```
void FMallocBinned::PoolHashBucket::Link(PoolHashBucket * After)
```

Передаёт управление Link с аргументами After, Prev, this. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Link(After, Prev, this)
```

<a id="sym-1193206"></a>

## FMallocBinned::PoolHashBucket::Link

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 139 · function

```
void FMallocBinned::PoolHashBucket::Link(PoolHashBucket * Node,PoolHashBucket * Before,PoolHashBucket * After)
```

AST · строки 139–145

```
141 Записывает в Node->Prev значение Before
142 Записывает в Node->Next значение After
143 Записывает в Before->Next значение Node
144 Записывает в After->Prev значение Node
```

<a id="sym-1193207"></a>

## FMallocBinned::PoolHashBucket::Unlink

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 147 · function

```
void FMallocBinned::PoolHashBucket::Unlink()
```

AST · строки 147–153

```
149 Записывает в Next->Prev значение Prev
150 Записывает в Prev->Next значение Next
151 Записывает в Prev значение this
152 Записывает в Next значение this
```

<a id="sym-1193208"></a>

## FMallocBinned::Private::IsSmallBlockGrabAllocation

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 197 · function

```
bool FMallocBinned::Private::IsSmallBlockGrabAllocation(void * ptr)
```

AST · строки 197–201

```
199 Возвращает ( (((uint64)ptr) >= Private::SmallBlockStartPtr) && (((uint64)ptr) < Private::SmallBlockEndPtr) )
```

<a id="sym-1193209"></a>

## FMallocBinned::Private::IsNanoMallocPageAligned

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 203 · function

```
bool FMallocBinned::Private::IsNanoMallocPageAligned(void * ptr)
```

AST · строки 203–207

```
205 Объявляет — uint64 AddressOffset = ((uint64)ptr) - SmallBlockStartPtr;
206 Возвращает ((AddressOffset % PAGE_SIZE_LIMIT) == 0)
```

<a id="sym-1193210"></a>

## FMallocBinned::Private::GetAllocFromSmallBlockGrab

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 211 · function

```
FFreeMem * FMallocBinned::Private::GetAllocFromSmallBlockGrab(FMallocBinned & Allocator,UPTRINT OsBytes)
```

AST · строки 211–238

```
214 Если (OsBytes > Private::BLOCK_GRAB_TARGET_BIN_SIZE)
217   Возвращает nullptr
220 Объявляет — UE::TUniqueLock ScopedLock(SmallLock);
221 Если (Private::NumFreeSmallBlockGrabAllocations == 0)
224   Возвращает nullptr
227 Объявляет — int GrabIndex = --NumFreeSmallBlockGrabAllocations;
228 Вызывает check(GrabIndex >= 0)
229 Объявляет — void* FreeMemory = (void*)SmallBlockGrab_FreeStartPointers[GrabIndex];
232 Записывает в SmallBlockGrab_FreeStartPointers[GrabIndex] значение 0xBADF00D
234 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.NanoMallocPagesPeak, BINNED_ADD_STATCOUNTER(Allocator.NanoMallocPagesCurrent, BLOCK_GRAB_TARGET_BIN_SIZE))
235 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.NanoMallocWastePagesPeak, BINNED_ADD_STATCOUNTER(Allocator.NanoMallocPagesWaste, BLOCK_GRAB_TARGET_BIN_SIZE - OsBytes))
237 Возвращает (FFreeMem*)FreeMemory
```

<a id="sym-1193211"></a>

## FMallocBinned::Private::FreeSmallBlockGrab

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 240 · function

```
void FMallocBinned::Private::FreeSmallBlockGrab(void * ptr,FMallocBinned & Allocator,SIZE_T Size)
```

AST · строки 240–255

```
242 Объявляет — UE::TUniqueLock ScopedLock(SmallLock);
244 Вызывает check(IsSmallBlockGrabAllocation(ptr))
245 Вызывает check(!SMALL_BLOCK_GRAB_ENSURE_PAGE_ALIGNMENT || IsNanoMallocPageAligned(ptr))
247 Объявляет — int NewIndex = NumFreeSmallBlockGrabAllocations;
248 Операция — ++NumFreeSmallBlockGrabAllocations
249 Вызывает check(NewIndex < MAX_NUM_BLOCK_START_ADDRESSES)
251 Записывает в SmallBlockGrab_FreeStartPointers[NewIndex] значение (uint64) ptr
253 Вызывает BINNED_ADD_STATCOUNTER(Allocator.NanoMallocPagesCurrent, -(int64)BLOCK_GRAB_TARGET_BIN_SIZE)
254 Вызывает BINNED_ADD_STATCOUNTER(Allocator.NanoMallocPagesWaste, -(int64)(BLOCK_GRAB_TARGET_BIN_SIZE - Size))
```

<a id="sym-1193212"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::FMemoryAllocationGrabberHelper

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 263 · function

```
FMallocBinned::Private::FMemoryAllocationGrabberHelper::FMemoryAllocationGrabberHelper()
```

AST · строки 263–267

```
264 Инициализирует — : NumFoundCombinedBlocks(0)
266 Вызывает ResetArrays()
```

<a id="sym-1193213"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::AddGrabbedMemory

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 269 · function

```
void FMallocBinned::Private::FMemoryAllocationGrabberHelper::AddGrabbedMemory(uint64 AddressAddedAt,uint32 AllocatedSize)
```

AST · строки 269–284

```
271 Вызывает assert((AddressAddedAt > 0) && (AllocatedSize > 0) && (SmallBlockStartPtr > 0))
273 Объявляет — uint32 IndexToAddAt = 0;
274 Записывает в IndexToAddAt значение (AddressAddedAt - SmallBlockStartPtr) / SMALL_BLOCK_GRAB_MIN_ALLOC_SIZE
276 Вызывает assert((IndexToAddAt > 0) && (IndexToAddAt < SMALL_BLOCK_GRAB_TEMP_MEM_ARRAY_SIZE))
278 Вызывает assert(GrabbedMemoryBlocks[IndexToAddAt] == 0)
280 Записывает в GrabbedMemoryBlocks[IndexToAddAt] значение AllocatedSize
```

<a id="sym-1193214"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::ValidateMemoryBlocks

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 286 · function

```
void FMallocBinned::Private::FMemoryAllocationGrabberHelper::ValidateMemoryBlocks()
```

AST · строки 286–312

```
288 Цикл — for (int Index = 0; Index < SMALL_BLOCK_GRAB_TEMP_MEM_ARRAY_SIZE;)
290   Если (GrabbedMemoryBlocks[Index] > 0)
292     Объявляет — uint32 IndicesToParse = (GrabbedMemoryBlocks[Index] / SMALL_BLOCK_GRAB_MIN_ALLOC_SIZE);
296     Цикл — for (int SizeVerifyIndex = (Index + 1); SizeVerifyIndex < IndicesToParse; ++SizeVerifyIndex)
298       Вызывает assert(GrabbedMemoryBlocks[Index + SizeVerifyIndex] == 0)
302     Объявляет — const uint64 MemoryAddress = GetAddressForIndex(Index);
303     Операция — new ((void*)MemoryAddress) int(5)
305     Обновляет Index операцией += с IndicesToParse
307   Иначе
309     Операция — ++Index
```

<a id="sym-1193215"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::GetAddressForIndex

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 314 · function

```
uint64 FMallocBinned::Private::FMemoryAllocationGrabberHelper::GetAddressForIndex(uint32 Index)
```

AST · строки 314–317

```
316 Возвращает (Index * SMALL_BLOCK_GRAB_MIN_ALLOC_SIZE) + SmallBlockStartPtr
```

<a id="sym-1193216"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::FindGrabbedBlockSequentials

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 319 · function

```
void FMallocBinned::Private::FMemoryAllocationGrabberHelper::FindGrabbedBlockSequentials(uint64 OutArrayCombinedAddressStartPtrs[MAX_NUM_BLOCK_START_ADDRESSES])
```

AST · строки 319–376

```
322 Операция — static_assert((!Private::SMALL_BLOCK_GRAB_ENSURE_PAGE_ALIGNMENT || ((Private::BLOCK_GRAB_TARGET_BIN_SIZE % PAGE_SIZE_LIMIT) == 0)), "If SMALL_BLOCK_GRAB_ENSURE_PAGE_ALIGNMENT is true, then BLOCK_GRAB_TARGET_BIN_SIZE must be a multiple of PAGE_SIZE_LIMIT.");
325 Объявляет — static uint64 CurrentSequentialBlockFoundCount = 0;
326 Объявляет — static uint64 CurrentBlockStartIndex = 0;
327 Объявляет — static bool CurrentBlockMeetsPageAlignmentRequirements = IsGrabbedBlockIndexPageAligned(0);
329 Цикл — for (int Index = 0; Index < SMALL_BLOCK_GRAB_TEMP_MEM_ARRAY_SIZE;)
331   Объявляет — bool bDidEndSequentialChain = false;
332   Если (CurrentBlockMeetsPageAlignmentRequirements && (GrabbedMemoryBlocks[Index] > 0))
334     Обновляет CurrentSequentialBlockFoundCount операцией += с GrabbedMemoryBlocks[Index]
337     Записывает в bDidEndSequentialChain значение (CurrentSequentialBlockFoundCount >= BLOCK_GRAB_TARGET_BIN_SIZE)
339     Объявляет — uint32 IndicesToAdvance = (GrabbedMemoryBlocks[Index] / SMALL_BLOCK_GRAB_MIN_ALLOC_SIZE);
340     Обновляет Index операцией += с IndicesToAdvance
342   Иначе
344     Записывает в bDidEndSequentialChain значение true
345     Операция — ++Index
348   Если (bDidEndSequentialChain)
351     Если ((CurrentSequentialBlockFoundCount >= BLOCK_GRAB_TARGET_BIN_SIZE) && (NumFoundCombinedBlocks < MAX_NUM_BLOCK_START_ADDRESSES))
353       Записывает в OutArrayCombinedAddressStartPtrs[NumFoundCombinedBlocks] значение GetAddressForIndex(CurrentBlockStartIndex)
354       Операция — ++NumFoundCombinedBlocks
358     Иначе
360       Цикл — for (int FreeIndex = CurrentBlockStartIndex; FreeIndex < Index;++FreeIndex)
363         Если (GrabbedMemoryBlocks[FreeIndex] > 0)
365           Объявляет — uint64 PointerToFree = GetAddressForIndex(FreeIndex);
366           Вызывает ::free((void*)PointerToFree)
371     Записывает в CurrentSequentialBlockFoundCount значение 0
372     Записывает в CurrentBlockStartIndex значение Index
373     Записывает в CurrentBlockMeetsPageAlignmentRequirements значение IsGrabbedBlockIndexPageAligned(CurrentBlockStartIndex)
```

<a id="sym-1193217"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::IsGrabbedBlockIndexPageAligned

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 379 · function

```
bool FMallocBinned::Private::FMemoryAllocationGrabberHelper::IsGrabbedBlockIndexPageAligned(int Index)
```

AST · строки 379–390

```
381 Если (!Private::SMALL_BLOCK_GRAB_ENSURE_PAGE_ALIGNMENT)
383   Возвращает true
386 Объявляет — const uint64 MemLoc = GetAddressForIndex(Index);
387 Объявляет — const uint64 MemoryOffsetFromStart = MemLoc - SmallBlockStartPtr;
389 Возвращает ((MemoryOffsetFromStart % PAGE_SIZE_LIMIT) == 0)
```

<a id="sym-1193218"></a>

## FMallocBinned::Private::FMemoryAllocationGrabberHelper::ResetArrays

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 397 · function

```
void FMallocBinned::Private::FMemoryAllocationGrabberHelper::ResetArrays()
```

AST · строки 397–400

```
399 Вызывает memset(&GrabbedMemoryBlocks, 0, sizeof(GrabbedMemoryBlocks))
```

<a id="sym-1193219"></a>

## FMallocBinned::Private::OutOfMemory

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 406 · function

```
CA_NO_RETURN void FMallocBinned::Private::OutOfMemory(uint64 Size,uint32 Alignment=0)
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами Size, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 406–410

```
409 Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
```

<a id="sym-1193220"></a>

## FMallocBinned::Private::TrackStats

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 412 · function

```
void FMallocBinned::Private::TrackStats(FPoolTable * Table,uint32 Size)
```

AST · строки 412–423

```
414 Ветка препроцессора — #if STATS
416   Обновляет Table->TotalWaste операцией += с Table->BlockSize - Size
417   Операция — Table->TotalRequests++
418   Операция — Table->ActiveRequests++
419   Записывает в Table->MaxActiveRequests значение FMath::Max(Table->MaxActiveRequests, Table->ActiveRequests)
420   Записывает в Table->MaxRequest значение Size > Table->MaxRequest ? Size : Table->MaxRequest
421   Записывает в Table->MinRequest значение Size < Table->MinRequest ? Size : Table->MinRequest
```

<a id="sym-1193221"></a>

## FMallocBinned::Private::CreateIndirect

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 428 · function

```
FPoolInfo * FMallocBinned::Private::CreateIndirect(FMallocBinned & Allocator)
```

AST · строки 428–445

```
430 Объявляет — uint64 IndirectPoolBlockSizeBytes = Allocator.IndirectPoolBlockSize * sizeof(FPoolInfo);
432 Вызывает checkSlow(IndirectPoolBlockSizeBytes <= Allocator.PageSize)
433 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
434 Объявляет — FPoolInfo* Indirect = (FPoolInfo*)FPlatformMemory::BinnedAllocFromOS(IndirectPoolBlockSizeBytes);
435 Если ( !Indirect )
437   Вызывает OutOfMemory(IndirectPoolBlockSizeBytes)
439 Вызывает FMemory::Memset(Indirect, 0, IndirectPoolBlockSizeBytes)
441 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.OsPeak, BINNED_ADD_STATCOUNTER(Allocator.OsCurrent, (int64)(Align(IndirectPoolBlockSizeBytes, Allocator.PageSize))))
442 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.WastePeak, BINNED_ADD_STATCOUNTER(Allocator.WasteCurrent, (int64)(Align(IndirectPoolBlockSizeBytes, Allocator.PageSize))))
444 Возвращает Indirect
```

<a id="sym-1193222"></a>

## FMallocBinned::Private::CreateHashBuckets

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 450 · function

```
PoolHashBucket * FMallocBinned::Private::CreateHashBuckets(const FMallocBinned & Allocator)
```

Границы Ctags · строки 450–462

```
453 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
454 Объявляет — PoolHashBucket* Result = (PoolHashBucket*)FPlatformMemory::BinnedAllocFromOS(Align(Allocator.MaxHashBuckets * sizeof(PoolHashBucket), Allocator.PageSize));
456 Цикл — for (uint32 i = 0; i < Allocator.MaxHashBuckets; ++i)
458   Операция — new (Result + i) PoolHashBucket()
461 Возвращает Result
```

<a id="sym-1193223"></a>

## FMallocBinned::Private::GetPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 469 · function

```
FPoolInfo * FMallocBinned::Private::GetPoolInfo(FMallocBinned & Allocator,UPTRINT Ptr)
```

AST · строки 469–504

```
471 Если (!Allocator.HashBuckets)
473   Записывает в Allocator.HashBuckets значение CreateHashBuckets(Allocator)
475 Вызывает checkSlow(Allocator.HashBuckets)
477 Объявляет — UPTRINT Key = Ptr >> Allocator.HashKeyShift;
478 Объявляет — UPTRINT Hash = Key & (Allocator.MaxHashBuckets - 1);
479 Объявляет — UPTRINT PoolIndex = ((UPTRINT)Ptr >> Allocator.PoolBitShift) & Allocator.PoolMask;
481 Объявляет — PoolHashBucket* Collision = &Allocator.HashBuckets[Hash];
482 Тело цикла — do
484   Если (Collision->Key == Key || !Collision->FirstPool)
486     Если (!Collision->FirstPool)
488       Записывает в Collision->Key значение Key
489       Вызывает InitializeHashBucket(Allocator, Collision)
490       Вызывает CA_ASSUME(Collision->FirstPool)
492     Возвращает &Collision->FirstPool[PoolIndex]
495   Записывает в Collision значение Collision->Next
482 Условие продолжения — (Collision != &Allocator.HashBuckets[Hash])
499 Объявляет — PoolHashBucket* NewBucket = CreateHashBucket(Allocator);
500 Записывает в NewBucket->Key значение Key
501 Вызывает Allocator.HashBuckets[Hash].Link(NewBucket)
503 Возвращает &NewBucket->FirstPool[PoolIndex]
```

<a id="sym-1193224"></a>

## FMallocBinned::Private::FindPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 506 · function

```
FPoolInfo * FMallocBinned::Private::FindPoolInfo(FMallocBinned & Allocator,UPTRINT Ptr1,UPTRINT & AllocationBase)
```

AST · строки 506–523

```
508 Объявляет — uint16 NextStep = 0;
509 Объявляет — UPTRINT Ptr = Ptr1 &~ ((UPTRINT)Allocator.PageSize - 1);
510 Цикл — for (uint32 i = 0, n = (BINNED_ALLOC_POOL_SIZE / Allocator.PageSize) + 1; i < n; ++i)
512   Объявляет — FPoolInfo* Pool = FindPoolInfoInternal(Allocator, Ptr, NextStep);
513   Если (Pool)
515     Записывает в AllocationBase значение Ptr
517     Возвращает Pool
519   Записывает в Ptr значение ((Ptr - (Allocator.PageSize * NextStep)) - 1) &~ ((UPTRINT)Allocator.PageSize - 1)
521 Записывает в AllocationBase значение 0
522 Возвращает nullptr
```

<a id="sym-1193225"></a>

## FMallocBinned::Private::FindPoolInfoInternal

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 525 · function

```
FPoolInfo * FMallocBinned::Private::FindPoolInfoInternal(FMallocBinned & Allocator,UPTRINT Ptr,uint16 & JumpOffset)
```

AST · строки 525–551

```
527 Вызывает checkSlow(Allocator.HashBuckets)
529 Объявляет — uint32 Key = (uint32)(Ptr >> Allocator.HashKeyShift);
530 Объявляет — uint32 Hash = Key & (Allocator.MaxHashBuckets - 1);
531 Объявляет — uint32 PoolIndex = (uint32)(((UPTRINT)Ptr >> Allocator.PoolBitShift) & Allocator.PoolMask);
533 Записывает в JumpOffset значение 0
535 Объявляет — PoolHashBucket* Collision = &Allocator.HashBuckets[Hash];
536 Тело цикла — do
538   Если (Collision->Key==Key)
540     Если (!Collision->FirstPool[PoolIndex].AllocSize)
542       Записывает в JumpOffset значение Collision->FirstPool[PoolIndex].TableIndex
543       Возвращает nullptr
545     Возвращает &Collision->FirstPool[PoolIndex]
547   Записывает в Collision значение Collision->Next
536 Условие продолжения — (Collision != &Allocator.HashBuckets[Hash])
550 Возвращает nullptr
```

<a id="sym-1193226"></a>

## FMallocBinned::Private::CreateHashBucket

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 556 · function

```
PoolHashBucket * FMallocBinned::Private::CreateHashBucket(FMallocBinned & Allocator)
```

Границы Ctags · строки 556–561

```
558 Объявляет — PoolHashBucket* Bucket = AllocateHashBucket(Allocator);
559 Вызывает InitializeHashBucket(Allocator, Bucket)
560 Возвращает Bucket
```

<a id="sym-1193227"></a>

## FMallocBinned::Private::InitializeHashBucket

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 567 · function

```
void FMallocBinned::Private::InitializeHashBucket(FMallocBinned & Allocator,PoolHashBucket * Bucket)
```

AST · строки 567–573

```
569 Если (!Bucket->FirstPool)
571   Записывает в Bucket->FirstPool значение CreateIndirect(Allocator)
```

<a id="sym-1193228"></a>

## FMallocBinned::Private::AllocateHashBucket

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 578 · function

```
PoolHashBucket * FMallocBinned::Private::AllocateHashBucket(FMallocBinned & Allocator)
```

AST · строки 578–606

```
580 Если (!Allocator.HashBucketFreeList)
582   Объявляет — const uint32 PageSize = Allocator.PageSize;
584   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
585   Записывает в Allocator.HashBucketFreeList значение (PoolHashBucket*)FPlatformMemory::BinnedAllocFromOS(PageSize)
586   Вызывает BINNED_PEAK_STATCOUNTER(Allocator.OsPeak, BINNED_ADD_STATCOUNTER(Allocator.OsCurrent, PageSize))
587   Вызывает BINNED_PEAK_STATCOUNTER(Allocator.WastePeak, BINNED_ADD_STATCOUNTER(Allocator.WasteCurrent, PageSize))
589   Цикл — for (UPTRINT i = 0, n = PageSize / sizeof(PoolHashBucket); i < n; ++i)
591     Вызывает Allocator.HashBucketFreeList->Link(new (Allocator.HashBucketFreeList + i) PoolHashBucket())
595 Объявляет — PoolHashBucket* NextFree = Allocator.HashBucketFreeList->Next;
596 Объявляет — PoolHashBucket* Free = Allocator.HashBucketFreeList;
598 Вызывает Free->Unlink()
599 Если (NextFree == Free)
601   Записывает в NextFree значение nullptr
603 Записывает в Allocator.HashBucketFreeList значение NextFree
605 Возвращает Free
```

<a id="sym-1193229"></a>

## FMallocBinned::Private::AllocatePoolMemory

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 608 · function

```
FPoolInfo * FMallocBinned::Private::AllocatePoolMemory(FMallocBinned & Allocator,FPoolTable * Table,uint32 PoolSize,uint16 TableIndex)
```

AST · строки 608–675

```
610 Объявляет — const uint32 PageSize = Allocator.PageSize;
613 Объявляет — uint32 Blocks = PoolSize / Table->BlockSize;
614 Объявляет — uint32 Bytes = Blocks * Table->BlockSize;
615 Объявляет — UPTRINT OsBytes = Align(Bytes, PageSize);
617 Вызывает checkSlow(Blocks >= 1)
618 Вызывает checkSlow(PoolSize >= Bytes)
620 Объявляет — FFreeMem* Free = nullptr;
621 Объявляет — SIZE_T ActualPoolSize;
623 Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
624   Записывает в Free значение GetAllocFromSmallBlockGrab(Allocator, OsBytes)
628 Если (Free == nullptr)
630   Записывает в Free значение (FFreeMem*)OSAlloc(Allocator, OsBytes, ActualPoolSize)
633 Вызывает checkSlow(IsAligned(Free, PageSize))
634 Если ( !Free )
636   Вызывает OutOfMemory(OsBytes)
640 Объявляет — FPoolInfo* Pool;
642 Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
643   Объявляет — UE::TUniqueLock PoolInfoLock(Allocator.AccessGuard);
645 Записывает в Pool значение GetPoolInfo(Allocator, (UPTRINT)Free)
646 Цикл — for (UPTRINT i = (UPTRINT)PageSize, Offset = 0; i < OsBytes; i += PageSize, ++Offset)
648   Объявляет — FPoolInfo* TrailingPool = GetPoolInfo(Allocator, ((UPTRINT)Free) + i);
649   Вызывает check(TrailingPool)
652   Вызывает TrailingPool->SetAllocationSizes(0, 0, (uint32)Offset, (uint32)Allocator.BinnedOSTableIndex)
656 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.OsPeak, BINNED_ADD_STATCOUNTER(Allocator.OsCurrent, OsBytes))
657 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.WastePeak, BINNED_ADD_STATCOUNTER(Allocator.WasteCurrent, (OsBytes - Bytes)))
661 Вызывает Pool->Link( Table->FirstPool )
662 Вызывает Pool->SetAllocationSizes(Bytes, OsBytes, TableIndex, Allocator.BinnedOSTableIndex)
663 Записывает в Pool->Taken значение 0
664 Записывает в Pool->FirstMem значение Free
666 Ветка препроцессора — #if STATS
667   Операция — Table->NumActivePools++
668   Записывает в Table->MaxActivePools значение FMath::Max(Table->MaxActivePools, Table->NumActivePools)
671 Записывает в Free->NumFreeBlocks значение Blocks
672 Записывает в Free->Next значение nullptr
674 Возвращает Pool
```

<a id="sym-1193230"></a>

## FMallocBinned::Private::AllocateBlockFromPool

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 677 · function

```
FFreeMem * FMallocBinned::Private::AllocateBlockFromPool(FMallocBinned & Allocator,FPoolTable * Table,FPoolInfo * Pool,uint32 Alignment)
```

AST · строки 677–698

```
680 Операция — Pool->Taken++
681 Вызывает checkSlow(Pool->TableIndex < Allocator.BinnedOSTableIndex)
682 Вызывает checkSlow(Pool->FirstMem)
683 Вызывает checkSlow(Pool->FirstMem->NumFreeBlocks > 0)
684 Вызывает checkSlow(Pool->FirstMem->NumFreeBlocks < PAGE_SIZE_LIMIT)
685 Объявляет — FFreeMem* Free = (FFreeMem*)((uint8*)Pool->FirstMem + --Pool->FirstMem->NumFreeBlocks * Table->BlockSize);
686 Если ( !Pool->FirstMem->NumFreeBlocks )
688   Записывает в Pool->FirstMem значение Pool->FirstMem->Next
689   Если ( !Pool->FirstMem )
692     Вызывает Pool->Unlink()
693     Вызывает Pool->Link( Table->ExhaustedPool )
696 Вызывает BINNED_PEAK_STATCOUNTER(Allocator.UsedPeak, BINNED_ADD_STATCOUNTER(Allocator.UsedCurrent, Table->BlockSize))
697 Возвращает Align(Free, Alignment)
```

<a id="sym-1193231"></a>

## FMallocBinned::Private::FreeInternal

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 704 · function

```
void FMallocBinned::Private::FreeInternal(FMallocBinned & Allocator,void * Ptr)
```

AST · строки 704–781

```
706 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
707 Вызывает BINNED_DECREMENT_STATCOUNTER(Allocator.CurrentAllocs)
709 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_MAC
710   Если (FPlatformMemory::PtrIsOSMalloc(Ptr))
712     Вызывает SmallOSFree(Allocator, Ptr, Private::SMALL_BLOCK_POOL_SIZE)
713     Завершает вызов без значения
716 Объявляет — UPTRINT BasePtr;
717 Объявляет — FPoolInfo* Pool = FindPoolInfo(Allocator, (UPTRINT)Ptr, BasePtr);
718 Вызывает checkSlow(Pool)
719 Вызывает checkSlow(Pool->GetBytes() != 0)
720 Если (Pool->TableIndex < Allocator.BinnedOSTableIndex)
722   Объявляет — FPoolTable* Table = Allocator.MemSizeToPoolTable[Pool->TableIndex];
723   Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
724     Объявляет — UE::TUniqueLock TableLock(Table->CriticalSection);
726   Ветка препроцессора — #if STATS
727     Операция — Table->ActiveRequests--
730   Если ( !Pool->FirstMem )
732     Вызывает Pool->Unlink()
733     Вызывает Pool->Link( Table->FirstPool )
736   Объявляет — void* BaseAddress = (void*)BasePtr;
737   Объявляет — uint32 BlockSize = Table->BlockSize;
738   Объявляет — PTRINT OffsetFromBase = (PTRINT)Ptr - (PTRINT)BaseAddress;
739   Вызывает check(OffsetFromBase >= 0)
740   Объявляет — uint32 AlignOffset = OffsetFromBase % BlockSize;
743   Записывает в Ptr значение (void*)((PTRINT)Ptr - (PTRINT)AlignOffset)
746   Объявляет — FFreeMem* Free = (FFreeMem*)Ptr;
747   Записывает в Free->NumFreeBlocks значение 1
748   Записывает в Free->Next значение Pool->FirstMem
749   Записывает в Pool->FirstMem значение Free
750   Вызывает BINNED_ADD_STATCOUNTER(Allocator.UsedCurrent, -(int64)(Table->BlockSize))
753   Вызывает checkSlow(Pool->Taken >= 1)
754   Если ( --Pool->Taken == 0 )
756     Ветка препроцессора — #if STATS
757       Операция — Table->NumActivePools--
760     Объявляет — SIZE_T OsBytes = Pool->GetOsBytes(Allocator.PageSize, Allocator.BinnedOSTableIndex);
761     Вызывает BINNED_ADD_STATCOUNTER(Allocator.OsCurrent, -(int64)OsBytes)
762     Вызывает BINNED_ADD_STATCOUNTER(Allocator.WasteCurrent, -(int64)(OsBytes - Pool->GetBytes()))
763     Вызывает Pool->Unlink()
764     Вызывает Pool->SetAllocationSizes(0, 0, 0, Allocator.BinnedOSTableIndex)
765     Вызывает OSFree(Allocator, (void*)BasePtr, OsBytes)
768 Иначе
771   Вызывает checkSlow(IsAligned(Ptr, Allocator.PageSize))
772   Объявляет — SIZE_T OsBytes = Pool->GetOsBytes(Allocator.PageSize, Allocator.BinnedOSTableIndex);
774   Вызывает BINNED_ADD_STATCOUNTER(Allocator.UsedCurrent, -(int64)Pool->GetBytes())
775   Вызывает BINNED_ADD_STATCOUNTER(Allocator.OsCurrent, -(int64)OsBytes)
776   Вызывает BINNED_ADD_STATCOUNTER(Allocator.WasteCurrent, -(int64)(OsBytes - Pool->GetBytes()))
777   Вызывает OSFree(Allocator, (void*)BasePtr, OsBytes)
780 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
```

<a id="sym-1193232"></a>

## FMallocBinned::Private::PushFreeLockless

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 783 · function

```
void FMallocBinned::Private::PushFreeLockless(FMallocBinned & Allocator,void * Ptr)
```

AST · строки 783–793

```
785 Ветка препроцессора — #ifdef USE_LOCKFREE_DELETE
786   Вызывает Allocator.PendingFreeList->Push(Ptr)
787   Ветка препроцессора — #else
788     Ветка препроцессора — #ifdef USE_COARSE_GRAIN_LOCKS
789       Объявляет — UE::TUniqueLock ScopedLock(Allocator.AccessGuard);
791     Вызывает FreeInternal(Allocator, Ptr)
```

<a id="sym-1193233"></a>

## FMallocBinned::Private::FlushPendingFrees

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 799 · function

```
void FMallocBinned::Private::FlushPendingFrees(FMallocBinned & Allocator)
```

AST · строки 799–822

```
801 Ветка препроцессора — #ifdef USE_LOCKFREE_DELETE
802   Если (!Allocator.PendingFreeList && !Allocator.bDoneFreeListInit)
804     Записывает в Allocator.bDoneFreeListInit значение true
805     Записывает в Allocator.PendingFreeList значение new ((void*)Allocator.PendingFreeListMemory) TLockFreePointerList<void>()
809   Если (Allocator.bFlushingFrees || !Allocator.PendingFreeList)
811     Завершает вызов без значения
813   Записывает в Allocator.bFlushingFrees значение true
814   Вызывает Allocator.PendingFreeList->PopAll(Allocator.FlushedFrees)
815   Цикл — for (uint32 i = 0, n = Allocator.FlushedFrees.Num(); i < n; ++i)
817     Вызывает FreeInternal(Allocator, Allocator.FlushedFrees[i])
819   Вызывает Allocator.FlushedFrees.Reset()
820   Записывает в Allocator.bFlushingFrees значение false
```

<a id="sym-1193234"></a>

## FMallocBinned::Private::OSFree

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 824 · function

```
void FMallocBinned::Private::OSFree(FMallocBinned & Allocator,void * Ptr,SIZE_T Size)
```

AST с фрагментами · строки 824–884

```
826 Ветка препроцессора — #ifdef CACHE_FREED_OS_ALLOCS
827   Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
828     Объявляет — UE::TUniqueLock MainLock(Allocator.AccessGuard);
830   Если (Size > MAX_CACHED_OS_FREES_BYTE_LIMIT / 4)
832     Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
833       Если (IsSmallBlockGrabAllocation(ptr))
835         Вызывает FreeSmallBlockGrab(ptr, Allocator, Size)
837       Фрагмент с неоднозначным синтаксисом — else
840     Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
842     Завершает вызов без значения
845   Цикл с условием — while (Allocator.FreedPageBlocksNum && (Allocator.FreedPageBlocksNum >= MAX_CACHED_OS_FREES || Allocator.CachedTotal + Size > MAX_CACHED_OS_FREES_BYTE_LIMIT))
848     Объявляет — void* FreePtr = Allocator.FreedPageBlocks[0].Ptr;
849     Объявляет — SIZE_T FreeSize = Allocator.FreedPageBlocks[0].ByteSize;
850     Обновляет Allocator.CachedTotal операцией -= с FreeSize
851     Операция — Allocator.FreedPageBlocksNum--
852     Если (Allocator.FreedPageBlocksNum)
854       Вызывает FMemory::Memmove(&Allocator.FreedPageBlocks[0], &Allocator.FreedPageBlocks[1], sizeof(FFreePageBlock) * Allocator.FreedPageBlocksNum)
857     Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
858       Если (IsSmallBlockGrabAllocation(FreePtr))
860         Вызывает FreeSmallBlockGrab(FreePtr, Allocator, Size)
862       Фрагмент с неоднозначным синтаксисом — else
865     Вызывает FPlatformMemory::BinnedFreeToOS(FreePtr, FreeSize)
868   Записывает в Allocator.FreedPageBlocks[Allocator.FreedPageBlocksNum].Ptr значение Ptr
869   Записывает в Allocator.FreedPageBlocks[Allocator.FreedPageBlocksNum].ByteSize значение Size
870   Обновляет Allocator.CachedTotal операцией += с Size
871   Операция — ++Allocator.FreedPageBlocksNum
872   Ветка препроцессора — #else
873     Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
874       Если (Private::IsSmallBlockGrabAllocation(Ptr))
876         Вызывает FreeSmallBlockGrab(Ptr, Allocator, Size)
878       Фрагмент с неоднозначным синтаксисом — else
881     Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
```

<a id="sym-1193235"></a>

## FMallocBinned::Private::SmallOSFree

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 886 · function

```
void FMallocBinned::Private::SmallOSFree(FMallocBinned & Allocator,void * Ptr,SIZE_T Size)
```

AST · строки 886–895

```
888 Ветка препроцессора — #if PLATFORM_IOS
889   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
890   Вызывает ::free(Ptr)
891   Записывает в Allocator.bNanoMallocAvailable значение true
892   Ветка препроцессора — #else
893     Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
```

<a id="sym-1193236"></a>

## FMallocBinned::Private::OSAlloc

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 897 · function

```
void * FMallocBinned::Private::OSAlloc(FMallocBinned & Allocator,SIZE_T NewSize,SIZE_T & OutActualSize)
```

AST · строки 897–958

```
899 Ветка препроцессора — #ifdef CACHE_FREED_OS_ALLOCS
901   Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
904     Объявляет — UE::TUniqueLock MainLock(Allocator.AccessGuard);
906   Цикл — for (uint32 i=0; i < Allocator.FreedPageBlocksNum; ++i)
909     Если (Allocator.FreedPageBlocks[i].ByteSize == NewSize)
911       Объявляет — void* Ret = Allocator.FreedPageBlocks[i].Ptr;
912       Вызывает UE_CLOGF(!Ret, LogMemory, Fatal, "OS memory allocation cache has been corrupted!")
913       Записывает в OutActualSize значение Allocator.FreedPageBlocks[i].ByteSize
914       Обновляет Allocator.CachedTotal операцией -= с Allocator.FreedPageBlocks[i].ByteSize
915       Если (i < Allocator.FreedPageBlocksNum - 1)
917         Вызывает FMemory::Memmove(&Allocator.FreedPageBlocks[i], &Allocator.FreedPageBlocks[i + 1], sizeof(FFreePageBlock) * (Allocator.FreedPageBlocksNum - i - 1))
919       Операция — Allocator.FreedPageBlocksNum--
920       Возвращает Ret
922   Операция — ;
942   Записывает в OutActualSize значение NewSize
943   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::SmallBinnedAllocation)
944   Объявляет — void* Ptr = FPlatformMemory::BinnedAllocFromOS(NewSize);
945   Если (!Ptr)
948     Вызывает FlushAllocCache(Allocator)
949     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::SmallBinnedAllocation)
950     Записывает в Ptr значение FPlatformMemory::BinnedAllocFromOS(NewSize)
952   Возвращает Ptr
953   Ветка препроцессора — #else
954     Операция — (void)OutActualSize
955     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
956     Возвращает FPlatformMemory::BinnedAllocFromOS(NewSize)
```

<a id="sym-1193237"></a>

## FMallocBinned::Private::SmallOSAlloc

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 960 · function

```
void * FMallocBinned::Private::SmallOSAlloc(FMallocBinned & Allocator,SIZE_T NewSize,SIZE_T & OutActualSize)
```

AST · строки 960–977

```
962 Ветка препроцессора — #if PLATFORM_IOS
963   Операция — (void)OutActualSize
964   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
965   Объявляет — void* Ptr = ::malloc(NewSize);
966   Если (Ptr == nullptr)
968     Вызывает UE_LOGF(LogTemp, Warning, "malloc failure allocating %zu, error code: %d", NewSize, errno)
970   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, NewSize))
971   Возвращает Ptr
972   Ветка препроцессора — #else
973     Операция — (void)OutActualSize
974     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
975     Возвращает FPlatformMemory::BinnedAllocFromOS(NewSize)
```

<a id="sym-1193238"></a>

## FMallocBinned::Private::FlushAllocCache

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 980 · function

```
void FMallocBinned::Private::FlushAllocCache(FMallocBinned & Allocator)
```

AST · строки 980–994

```
982 Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
983   Объявляет — UE::TUniqueLock MainLock(Allocator.AccessGuard);
985 Цикл — for (int i = 0, n = Allocator.FreedPageBlocksNum; i<n; ++i)
988   Вызывает FPlatformMemory::BinnedFreeToOS(Allocator.FreedPageBlocks[i].Ptr, Allocator.FreedPageBlocks[i].ByteSize)
989   Записывает в Allocator.FreedPageBlocks[i].Ptr значение nullptr
990   Записывает в Allocator.FreedPageBlocks[i].ByteSize значение 0
992 Записывает в Allocator.FreedPageBlocksNum значение 0
993 Записывает в Allocator.CachedTotal значение 0
```

<a id="sym-1193239"></a>

## FMallocBinned::Private::UpdateSlackStat

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 997 · function

```
void FMallocBinned::Private::UpdateSlackStat(FMallocBinned & Allocator)
```

AST · строки 997–1012

```
999 Ветка препроцессора — #if STATS
1000   Объявляет — SIZE_T LocalWaste = Allocator.WasteCurrent;
1001   Объявляет — double Waste = 0.0;
1002   Цикл — for( int32 PoolIndex = 0; PoolIndex < POOL_COUNT; PoolIndex++ )
1004     Объявляет — FPoolTable& Table = Allocator.PoolTable[PoolIndex];
1006     Обновляет Waste операцией += с ( ( double )Table.TotalWaste / ( double )Table.TotalRequests ) * ( double )Table.ActiveRequests
1007     Обновляет Waste операцией += с Table.NumActivePools * ( BINNED_ALLOC_POOL_SIZE - ( ( BINNED_ALLOC_POOL_SIZE / Table.BlockSize ) * Table.BlockSize ) )
1009   Обновляет LocalWaste операцией += с ( uint32 )Waste
1010   Записывает в Allocator.SlackCurrent значение Allocator.OsCurrent - LocalWaste - Allocator.UsedCurrent
```

<a id="sym-1193240"></a>

## FMallocBinned::GetAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1022 · function

```
void FMallocBinned::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

AST · строки 1022–1094

```
1024 Вызывает FMalloc::GetAllocatorStats( out_Stats )
1026 Если (!Private::bHasInitializedStatsMetadata)
1028   Вызывает InitializeStatsMetadata()
1031 Ветка препроцессора — #if STATS
1032   Объявляет — SIZE_T LocalOsCurrent = 0;
1033   Объявляет — SIZE_T LocalOsPeak = 0;
1034   Объявляет — SIZE_T LocalWasteCurrent = 0;
1035   Объявляет — SIZE_T LocalWastePeak = 0;
1036   Объявляет — SIZE_T LocalUsedCurrent = 0;
1037   Объявляет — SIZE_T LocalUsedPeak = 0;
1038   Объявляет — SIZE_T LocalCurrentAllocs = 0;
1039   Объявляет — SIZE_T LocalTotalAllocs = 0;
1040   Объявляет — SIZE_T LocalSlackCurrent = 0;
1042   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1043     Объявляет — SIZE_T LocalNanoMallocPagesCurrent;
1044     Объявляет — SIZE_T LocalNanoMallocPagesPeak;
1045     Объявляет — SIZE_T LocalNanoMallocPagesWaste;
1046     Объявляет — SIZE_T LocalNanoMallocWastePagesPeak;
1050   Ветка препроцессора — #ifdef USE_INTERNAL_LOCKS
1051     Объявляет — UE::TUniqueLock ScopedLock(AccessGuard);
1054   Вызывает Private::UpdateSlackStat(*this)
1057   Записывает в LocalOsCurrent значение OsCurrent
1058   Записывает в LocalOsPeak значение OsPeak
1059   Записывает в LocalWasteCurrent значение WasteCurrent
1060   Записывает в LocalWastePeak значение WastePeak
1061   Записывает в LocalUsedCurrent значение UsedCurrent
1062   Записывает в LocalUsedPeak значение UsedPeak
1063   Записывает в LocalCurrentAllocs значение CurrentAllocs
1064   Записывает в LocalTotalAllocs значение TotalAllocs
1065   Записывает в LocalSlackCurrent значение SlackCurrent
1067   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1068     Записывает в LocalNanoMallocPagesCurrent значение NanoMallocPagesCurrent
1069     Записывает в LocalNanoMallocPagesPeak значение NanoMallocPagesPeak
1070     Записывает в LocalNanoMallocPagesWaste значение NanoMallocPagesWaste
1071     Записывает в LocalNanoMallocWastePagesPeak значение NanoMallocWastePagesPeak
1076   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_OsCurrent ), LocalOsCurrent )
1077   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_OsPeak ), LocalOsPeak )
1078   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_WasteCurrent ), LocalWasteCurrent )
1079   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_WastePeak ), LocalWastePeak )
1080   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_UsedCurrent ), LocalUsedCurrent )
1081   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_UsedPeak ), LocalUsedPeak )
1082   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_CurrentAllocs ), LocalCurrentAllocs )
1083   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_TotalAllocs ), LocalTotalAllocs )
1084   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_SlackCurrent ), LocalSlackCurrent )
1086   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS && ENABLE_LOW_LEVEL_MEM_TRACKER
1087     Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_NanoMallocPages_Current ), LocalNanoMallocPagesCurrent )
1088     Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_NanoMallocPages_Peak ), LocalNanoMallocPagesPeak )
1089     Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_NanoMallocPages_WasteCurrent ), LocalNanoMallocPagesWaste )
1090     Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_Binned_NanoMallocPages_WastePeak ), LocalNanoMallocWastePagesPeak )
```

<a id="sym-1193241"></a>

## FMallocBinned::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1096 · function

```
void FMallocBinned::InitializeStatsMetadata()
```

AST · строки 1096–1120

```
1098 Записывает в Private::bHasInitializedStatsMetadata значение true
1100 Вызывает FMalloc::InitializeStatsMetadata()
1104 Вызывает GET_STATFNAME(STAT_Binned_OsCurrent)
1105 Вызывает GET_STATFNAME(STAT_Binned_OsPeak)
1106 Вызывает GET_STATFNAME(STAT_Binned_WasteCurrent)
1107 Вызывает GET_STATFNAME(STAT_Binned_WastePeak)
1108 Вызывает GET_STATFNAME(STAT_Binned_UsedCurrent)
1109 Вызывает GET_STATFNAME(STAT_Binned_UsedPeak)
1110 Вызывает GET_STATFNAME(STAT_Binned_CurrentAllocs)
1111 Вызывает GET_STATFNAME(STAT_Binned_TotalAllocs)
1112 Вызывает GET_STATFNAME(STAT_Binned_SlackCurrent)
1114 Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS && ENABLE_LOW_LEVEL_MEM_TRACKER
1115   Вызывает GET_STATFNAME(STAT_Binned_NanoMallocPages_Current)
1116   Вызывает GET_STATFNAME(STAT_Binned_NanoMallocPages_Peak)
1117   Вызывает GET_STATFNAME(STAT_Binned_NanoMallocPages_WasteCurrent)
1118   Вызывает GET_STATFNAME(STAT_Binned_NanoMallocPages_WastePeak)
```

<a id="sym-1193242"></a>

## FMallocBinned::FMallocBinned

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1122 · function

```
FMallocBinned::FMallocBinned(uint32 InPageSize,uint64 AddressLimit)
```

AST · строки 1122–1273

```
1123 Инициализирует — : TableAddressLimit(AddressLimit) #ifdef USE_LOCKFREE_DELETE , PendingFreeList(nullptr) , bFlushingFrees(false) , bDoneFreeListInit(false) #endif , HashBuckets(nullptr) , HashBucketFreeList(nullptr) , PageSize (InPageSize) #ifdef CACHE_FREED_OS_ALLOCS , FreedPageBlocksNum(0) , CachedTotal(0) #endif #if STATS , OsCurrent ( 0 ) , OsPeak ( 0 ) , WasteCurrent ( 0 ) , WastePeak ( 0 ) , UsedCurrent ( 0 ) , UsedPeak ( 0 ) , CurrentAllocs ( 0 ) , TotalAllocs ( 0 ) , SlackCurrent ( 0 ) , MemTime ( 0.0 ) #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS , NanoMallocPagesCurrent ( 0 ) , NanoMallocPagesPeak ( 0 ) , NanoMallocPagesWaste ( 0 ) , NanoMallocWastePagesPeak ( 0 )
1155 Вызывает check(!(PageSize & (PageSize - 1)))
1156 Вызывает check(!(AddressLimit & (AddressLimit - 1)))
1157 Вызывает check(PageSize <= 65536)
1158 Вызывает check(AddressLimit > PageSize)
1160 Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC
1162   Вызывает FPlatformMemory::NanoMallocInit()
1163   Записывает в bNanoMallocAvailable значение FPlatformMemory::IsNanoMallocAvailable()
1165   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1167     Объявляет — void* GrabberHelperLoc = ::malloc(sizeof(Private::FMemoryAllocationGrabberHelper));
1168     Объявляет — Private::FMemoryAllocationGrabberHelper* GrabberHelper = new (GrabberHelperLoc) Private::FMemoryAllocationGrabberHelper();
1171     Объявляет — int CurrentAllocationSize = Private::SMALL_BLOCK_GRAB_MAX_ALLOC_SIZE;
1172     Объявляет — int CurrentGrabIndex = 0;
1173     Цикл с условием — while ((CurrentAllocationSize >= Private::SMALL_BLOCK_GRAB_MIN_ALLOC_SIZE))
1175       Объявляет — void* NewData = ::malloc(CurrentAllocationSize);
1176       Если (((uint64)NewData) >= Private::SmallBlockStartPtr && ((uint64)NewData) < Private::SmallBlockEndPtr)
1178         Вызывает GrabberHelper->AddGrabbedMemory((uint64)NewData, CurrentAllocationSize)
1180       Иначе
1183         Вызывает ::free(NewData)
1186         Обновляет CurrentAllocationSize операцией -= с Private::SMALL_BLOCK_GRAB_ALLOC_ALIGN
1190     Вызывает GrabberHelper->ValidateMemoryBlocks()
1192     Вызывает GrabberHelper->FindGrabbedBlockSequentials(Private::SmallBlockGrab_FreeStartPointers)
1193     Записывает в Private::NumFreeSmallBlockGrabAllocations значение GrabberHelper->NumFoundCombinedBlocks
1196     Вызывает ::free(GrabberHelperLoc)
1202 Записывает в PoolBitShift значение FPlatformMath::CeilLogTwo(PageSize)
1203 Записывает в IndirectPoolBitShift значение FPlatformMath::CeilLogTwo(PageSize/sizeof(FPoolInfo))
1204 Записывает в IndirectPoolBlockSize значение PageSize/sizeof(FPoolInfo)
1206 Записывает в MaxHashBuckets значение AddressLimit >> (IndirectPoolBitShift+PoolBitShift)
1207 Записывает в MaxHashBucketBits значение FPlatformMath::CeilLogTwo(MaxHashBuckets)
1208 Записывает в MaxHashBucketWaste значение (MaxHashBuckets*sizeof(PoolHashBucket))/1024
1209 Записывает в MaxBookKeepingOverhead значение ((AddressLimit/PageSize)*sizeof(PoolHashBucket))/(1024*1024)
1213 Записывает в HashKeyShift значение PoolBitShift+IndirectPoolBitShift
1215 Записывает в PoolMask значение ( ( 1ull << ( HashKeyShift - PoolBitShift ) ) - 1 )
1216 Записывает в BinnedSizeLimit значение Private::PAGE_SIZE_LIMIT/2
1217 Записывает в BinnedOSTableIndex значение BinnedSizeLimit+EXTENDED_PAGE_POOL_ALLOCATION_COUNT
1219 Вызывает check((BinnedSizeLimit & (BinnedSizeLimit-1)) == 0)
1223 Записывает в OsTable.FirstPool значение nullptr
1224 Записывает в OsTable.ExhaustedPool значение nullptr
1225 Записывает в OsTable.BlockSize значение 0
1228 Записывает в PagePoolTable[0].FirstPool значение nullptr
1229 Записывает в PagePoolTable[0].ExhaustedPool значение nullptr
1230 Записывает в PagePoolTable[0].BlockSize значение PageSize == Private::PAGE_SIZE_LIMIT ? BinnedSizeLimit+(BinnedSizeLimit/2) : 0
1232 Записывает в PagePoolTable[1].FirstPool значение nullptr
1233 Записывает в PagePoolTable[1].ExhaustedPool значение nullptr
1234 Записывает в PagePoolTable[1].BlockSize значение PageSize == Private::PAGE_SIZE_LIMIT ? PageSize+BinnedSizeLimit : 0
1238 Объявляет — static const uint32 BlockSizes[POOL_COUNT] = { 16, 32, 48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 288, 320, 384, 448, 512, 576, 640, 704, 768, 896, 1024, 1168, 1360, 1632, 2048, 2336, 2720, 3264, 4096, 4672, 5456, 6544, 8192, 9360, 10912, 13104, 16384, 21840, 32768 };
1247 Цикл — for( uint32 i = 0; i < POOL_COUNT; i++ )
1249   Записывает в PoolTable[i].FirstPool значение nullptr
1250   Записывает в PoolTable[i].ExhaustedPool значение nullptr
1251   Записывает в PoolTable[i].BlockSize значение BlockSizes[i]
1252   Вызывает check(IsAligned(BlockSizes[i], Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT))
1253   Ветка препроцессора — #if STATS
1254     Записывает в PoolTable[i].MinRequest значение PoolTable[i].BlockSize
1258 Цикл — for( uint32 i=0; i<MAX_POOLED_ALLOCATION_SIZE; i++ )
1260   Объявляет — uint32 Index = 0;
1261   Цикл с условием — while( PoolTable[Index].BlockSize < i )
1263     Операция — ++Index
1265   Вызывает checkSlow(Index < POOL_COUNT)
1266   Записывает в MemSizeToPoolTable[i] значение &PoolTable[Index]
1269 Записывает в MemSizeToPoolTable[BinnedSizeLimit] значение &PagePoolTable[0]
1270 Записывает в MemSizeToPoolTable[BinnedSizeLimit+1] значение &PagePoolTable[1]
1272 Вызывает check(MAX_POOLED_ALLOCATION_SIZE - 1 == PoolTable[POOL_COUNT - 1].BlockSize)
```

<a id="sym-1193243"></a>

## FMallocBinned::~FMallocBinned

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1275 · function

```
FMallocBinned::~FMallocBinned()
```

AST · строки 1275–1277

```
1276 Пустое тело функции.
```

<a id="sym-1193244"></a>

## FMallocBinned::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1279 · function

```
bool FMallocBinned::IsInternallyThreadSafe() const
```

AST · строки 1279–1286

```
1281 Ветка препроцессора — #ifdef USE_INTERNAL_LOCKS
1282   Возвращает true
1283   Ветка препроцессора — #else
1284     Возвращает false
```

<a id="sym-1193245"></a>

## FMallocBinned::Malloc

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1288 · function

```
void * FMallocBinned::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 1288–1421

```
1290 Ветка препроцессора — #ifdef USE_COARSE_GRAIN_LOCKS
1291   Объявляет — UE::TUniqueLock ScopedLock(AccessGuard);
1294 Вызывает ensure(Alignment <= PageSize)
1296 Вызывает Private::FlushPendingFrees(*this)
1298 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
1300 Вызывает BINNED_INCREMENT_STATCOUNTER(CurrentAllocs)
1301 Вызывает BINNED_INCREMENT_STATCOUNTER(TotalAllocs)
1303 Записывает в Size значение FMath::Max(Size, (SIZE_T)1)
1304 Объявляет — FFreeMem* Free = nullptr;
1305 Объявляет — bool bUsePools = true;
1306 Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC && !USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1307   Если (bNanoMallocAvailable && (Size <= Private::SMALL_BLOCK_POOL_SIZE) && (Alignment <= Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT))
1311     Если (!HashBuckets)
1313       Записывает в HashBuckets значение Private::CreateHashBuckets(*this)
1316     Записывает в bUsePools значение false
1317     Объявляет — SIZE_T ActualPoolSize;
1318     Записывает в Free значение (FFreeMem*)Private::SmallOSAlloc(*this, Size, ActualPoolSize)
1319     Вызывает check(FPlatformMemory::PtrIsOSMalloc(Free))
1321     Если (!FPlatformMemory::PtrIsFromNanoMalloc(Free))
1325       Вызывает Private::SmallOSFree(*this, Free, Size)
1326       Записывает в bUsePools значение true
1327       Записывает в Free значение nullptr
1328       Записывает в bNanoMallocAvailable значение false
1332 Если (bUsePools)
1334   Записывает в Alignment значение FMath::Max<uint32>(Alignment, Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT)
1335   Объявляет — const uint32 PAGE_ALIGNMENT = 4096;
1337   Если ( (Size < BinnedSizeLimit) && (Alignment == Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT) )
1340     Объявляет — FPoolTable* Table = MemSizeToPoolTable[Size];
1341     Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1342       Объявляет — UE::TUniqueLock TableLock(Table->CriticalSection);
1344     Вызывает Private::TrackStats(Table, (uint32)Size)
1346     Объявляет — FPoolInfo* Pool = Table->FirstPool;
1347     Если ( !Pool )
1349       Записывает в Pool значение Private::AllocatePoolMemory(*this, Table, Private::BINNED_ALLOC_POOL_SIZE/*PageSize*/, Size)
1352     Записывает в Free значение Private::AllocateBlockFromPool(*this, Table, Pool, Alignment)
1354   Иначе
1354     Если ( ((Size >= BinnedSizeLimit && Size <= PagePoolTable[0].BlockSize) || (Size > PageSize && Size <= PagePoolTable[1].BlockSize)) && (Alignment <= PAGE_ALIGNMENT))
1358       Объявляет — uint32 BinType = Size < PageSize ? 0 : 1;
1359       Объявляет — uint32 PageCount = 3*BinType + 3;
1360       Объявляет — FPoolTable* Table = &PagePoolTable[BinType];
1361       Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1362         Объявляет — UE::TUniqueLock TableLock(Table->CriticalSection);
1364       Вызывает Private::TrackStats(Table, (uint32)Size)
1366       Объявляет — FPoolInfo* Pool = Table->FirstPool;
1367       Если ( !Pool )
1369         Записывает в Pool значение Private::AllocatePoolMemory(*this, Table, PageCount*PageSize, BinnedSizeLimit+BinType)
1372       Записывает в Free значение Private::AllocateBlockFromPool(*this, Table, Pool, Alignment)
1374     Иначе
1377       Объявляет — UPTRINT AlignedSize = Align(Size, PageSize);
1378       Объявляет — SIZE_T ActualPoolSize;
1379       Записывает в Free значение (FFreeMem*)Private::OSAlloc(*this, AlignedSize, ActualPoolSize)
1380       Если (!Free)
1382         Вызывает Private::OutOfMemory(AlignedSize)
1385       Объявляет — void* AlignedFree = Align(Free, Alignment);
1388       Объявляет — FPoolInfo* Pool;
1390       Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1391         Объявляет — UE::TUniqueLock PoolInfoLock(AccessGuard);
1393       Записывает в Pool значение Private::GetPoolInfo(*this, (UPTRINT)Free)
1395       Если ((UPTRINT)Free != ((UPTRINT)AlignedFree & ~((UPTRINT)PageSize - 1)))
1398         Цикл — for (UPTRINT i = (UPTRINT)PageSize, Offset = 0; i < AlignedSize; i += PageSize, ++Offset)
1400           Объявляет — FPoolInfo* TrailingPool = Private::GetPoolInfo(*this, ((UPTRINT)Free) + i);
1401           Вызывает check(TrailingPool)
1403           Вызывает TrailingPool->SetAllocationSizes(0, 0, Offset, BinnedOSTableIndex)
1407       Записывает в Free значение (FFreeMem*)AlignedFree
1408       Вызывает Pool->SetAllocationSizes(Size, AlignedSize, BinnedOSTableIndex, BinnedOSTableIndex)
1409       Вызывает BINNED_PEAK_STATCOUNTER(OsPeak, BINNED_ADD_STATCOUNTER(OsCurrent, AlignedSize))
1410       Вызывает BINNED_PEAK_STATCOUNTER(UsedPeak, BINNED_ADD_STATCOUNTER(UsedCurrent, Size))
1411       Вызывает BINNED_PEAK_STATCOUNTER(WastePeak, BINNED_ADD_STATCOUNTER(WasteCurrent, (int64)(AlignedSize - Size)))
1414   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC
1415     Вызывает check(!FPlatformMemory::PtrIsOSMalloc(Free))
1419 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
1420 Возвращает Free
```

<a id="sym-1193246"></a>

## FMallocBinned::Realloc

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1423 · function

```
void * FMallocBinned::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST с фрагментами · строки 1423–1512

```
1425 Записывает в Alignment значение FMath::Max<uint32>(Alignment, Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT)
1426 Вызывает ensure(Alignment <= PageSize)
1427 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
1428 Объявляет — UPTRINT BasePtr;
1429 Объявляет — void* NewPtr = Ptr;
1430 Если ( Ptr && NewSize )
1432   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC && !USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1433     Если (FPlatformMemory::PtrIsOSMalloc(Ptr))
1435       Объявляет — bool bFallback = true;
1436       Объявляет — const SIZE_T OldSize = malloc_size(Ptr);
1437       Если ((NewSize <= Private::SMALL_BLOCK_POOL_SIZE) && (Alignment <= Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT))
1439         Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
1440         Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
1441         Записывает в NewPtr значение ::realloc(Ptr, NewSize)
1442         Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, NewPtr, NewSize))
1443         Записывает в bFallback значение !FPlatformMemory::PtrIsFromNanoMalloc(NewPtr)
1446       Если (bFallback)
1450         Записывает в Ptr значение NewPtr
1451         Записывает в NewPtr значение Malloc(NewSize, Alignment)
1452         Вызывает FMemory::Memcpy(NewPtr, Ptr, FMath::Min(OldSize, NewSize))
1453         Вызывает Private::SmallOSFree(*this, Ptr, OldSize)
1456     Фрагмент с неоднозначным синтаксисом — else
1459   Объявляет — FPoolInfo* Pool = Private::FindPoolInfo(*this, (UPTRINT)Ptr, BasePtr);
1461   Если ( Pool->TableIndex < BinnedOSTableIndex )
1464     Вызывает check(Pool->TableIndex > 0)
1465     Если (NewSize > MemSizeToPoolTable[Pool->TableIndex]->BlockSize || NewSize <= MemSizeToPoolTable[Pool->TableIndex - 1]->BlockSize || !IsAligned(Ptr, Alignment))
1468       Записывает в NewPtr значение Malloc(NewSize, Alignment)
1469       Вызывает FMemory::Memcpy(NewPtr, Ptr, FMath::Min<SIZE_T>(NewSize, MemSizeToPoolTable[Pool->TableIndex]->BlockSize))
1470       Вызывает Free( Ptr )
1473   Иначе
1476     Если ( NewSize > Pool->GetOsBytes(PageSize, BinnedOSTableIndex) || NewSize * 3 < Pool->GetOsBytes(PageSize, BinnedOSTableIndex) * 2 )
1479       Записывает в NewPtr значение Malloc(NewSize, Alignment)
1480       Вызывает FMemory::Memcpy(NewPtr, Ptr, FMath::Min<SIZE_T>(NewSize, Pool->GetBytes()))
1481       Вызывает Free( Ptr )
1483     Иначе
1486       Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1487         Объявляет — UE::TUniqueLock PoolInfoLock(AccessGuard);
1489       Объявляет — int32 UsedChange = (NewSize - Pool->GetBytes());
1492       Вызывает BINNED_ADD_STATCOUNTER(UsedCurrent, UsedChange)
1493       Вызывает BINNED_PEAK_STATCOUNTER(UsedPeak, UsedCurrent)
1494       Вызывает BINNED_ADD_STATCOUNTER(WasteCurrent, (Pool->GetBytes() - NewSize))
1495       Вызывает Pool->SetAllocationSizes(NewSize, Pool->GetOsBytes(PageSize, BinnedOSTableIndex), BinnedOSTableIndex, BinnedOSTableIndex)
1500 Иначе
1500   Если ( Ptr == nullptr )
1502     Записывает в NewPtr значение Malloc(NewSize, Alignment)
1504   Иначе
1506     Вызывает Free( Ptr )
1507     Записывает в NewPtr значение nullptr
1510 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
1511 Возвращает NewPtr
```

<a id="sym-1193247"></a>

## FMallocBinned::Free

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1514 · function

```
void FMallocBinned::Free(void * Ptr)
```

AST · строки 1514–1522

```
1516 Если ( !Ptr )
1518   Завершает вызов без значения
1521 Вызывает Private::PushFreeLockless(*this, Ptr)
```

<a id="sym-1193248"></a>

## FMallocBinned::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1524 · function

```
bool FMallocBinned::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 1524–1564

```
1526 Если (!Original)
1528   Возвращает false
1533 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_MAC
1534   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC && !USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1535     Если (FPlatformMemory::PtrIsOSMalloc(Original))
1537       Записывает в SizeOut значение malloc_size(Original)
1538       Возвращает true
1543 Объявляет — UPTRINT BasePtr;
1544 Объявляет — FPoolInfo* Pool = Private::FindPoolInfo(*this, (UPTRINT)Original, BasePtr);
1545 Объявляет — PTRINT OffsetFromBase = (PTRINT)Original - (PTRINT)BasePtr;
1546 Вызывает check(OffsetFromBase >= 0)
1548 Если (Pool->TableIndex < BinnedOSTableIndex)
1550   Объявляет — FPoolTable* Table = MemSizeToPoolTable[Pool->TableIndex];
1552   Объявляет — uint32 AlignOffset = OffsetFromBase % Table->BlockSize;
1554   Записывает в SizeOut значение Table->BlockSize - AlignOffset
1556 Иначе
1561   Записывает в SizeOut значение Pool->GetOsBytes(PageSize, BinnedOSTableIndex) - OffsetFromBase
1563 Возвращает true
```

<a id="sym-1193249"></a>

## FMallocBinned::QuantizeSize

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1566 · function

```
SIZE_T FMallocBinned::QuantizeSize(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 1566–1602

```
1568 Записывает в Alignment значение FMath::Max<uint32>(Alignment, Private::DEFAULT_BINNED_ALLOCATOR_ALIGNMENT)
1569 Вызывает ensure(Alignment <= PageSize)
1571 Объявляет — SIZE_T Result;
1572 Ветка препроцессора — #if USE_OS_SMALL_BLOCK_ALLOC && !USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1573   Если (Size <= Private::SMALL_BLOCK_POOL_SIZE)
1575     Объявляет — UPTRINT AlignedSize = Align(Size, Alignment);
1576     Записывает в Result значение SIZE_T(AlignedSize)
1578   Фрагмент с неоднозначным синтаксисом — else
1580 Если (Size < BinnedSizeLimit)
1583   Объявляет — FPoolTable* Table = MemSizeToPoolTable[Size];
1584   Записывает в Result значение SIZE_T(Table->BlockSize)
1586 Иначе
1586   Если (((Size >= BinnedSizeLimit && Size <= PagePoolTable[0].BlockSize) || (Size > PageSize && Size <= PagePoolTable[1].BlockSize)))
1590     Объявляет — uint32 BinType = Size < PageSize ? 0 : 1;
1591     Объявляет — FPoolTable* Table = &PagePoolTable[BinType];
1592     Записывает в Result значение SIZE_T(Table->BlockSize)
1594   Иначе
1597     Объявляет — UPTRINT AlignedSize = Align(Size, PageSize);
1598     Записывает в Result значение SIZE_T(AlignedSize)
1600 Вызывает check(Result >= Size)
1601 Возвращает Result
```

<a id="sym-1193250"></a>

## FMallocBinned::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1605 · function

```
bool FMallocBinned::ValidateHeap()
```

AST · строки 1605–1635

```
1607 Ветка препроцессора — #ifdef USE_COARSE_GRAIN_LOCKS
1608   Объявляет — UE::TUniqueLock ScopedLock(AccessGuard);
1610 Цикл — for( int32 i = 0; i < POOL_COUNT; i++ )
1612   Объявляет — FPoolTable* Table = &PoolTable[i];
1613   Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1614     Объявляет — UE::TUniqueLock TableLock(Table->CriticalSection);
1616   Цикл — for( FPoolInfo** PoolPtr = &Table->FirstPool; *PoolPtr; PoolPtr = &(*PoolPtr)->Next )
1618     Объявляет — FPoolInfo* Pool = *PoolPtr;
1619     Вызывает check(Pool->PrevLink == PoolPtr)
1620     Вызывает check(Pool->FirstMem)
1621     Цикл — for( FFreeMem* Free = Pool->FirstMem; Free; Free = Free->Next )
1623       Вызывает check(Free->NumFreeBlocks > 0)
1626   Цикл — for( FPoolInfo** PoolPtr = &Table->ExhaustedPool; *PoolPtr; PoolPtr = &(*PoolPtr)->Next )
1628     Объявляет — FPoolInfo* Pool = *PoolPtr;
1629     Вызывает check(Pool->PrevLink == PoolPtr)
1630     Вызывает check(!Pool->FirstMem)
1634 Возвращает ( true )
```

<a id="sym-1193251"></a>

## FMallocBinned::UpdateStats

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1637 · function

```
void FMallocBinned::UpdateStats()
```

AST · строки 1637–1700

```
1639 Вызывает FMalloc::UpdateStats()
1640 Ветка препроцессора — #if STATS
1641   Объявляет — SIZE_T LocalOsCurrent = 0;
1642   Объявляет — SIZE_T LocalOsPeak = 0;
1643   Объявляет — SIZE_T LocalWasteCurrent = 0;
1644   Объявляет — SIZE_T LocalWastePeak = 0;
1645   Объявляет — SIZE_T LocalUsedCurrent = 0;
1646   Объявляет — SIZE_T LocalUsedPeak = 0;
1647   Объявляет — SIZE_T LocalCurrentAllocs = 0;
1648   Объявляет — SIZE_T LocalTotalAllocs = 0;
1649   Объявляет — SIZE_T LocalSlackCurrent = 0;
1651   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS && ENABLE_LOW_LEVEL_MEM_TRACKER
1652     Объявляет — SIZE_T LocalNanoMallocPagesCurrent = 0;
1653     Объявляет — SIZE_T LocalNanoMallocPagesPeak = 0;
1654     Объявляет — SIZE_T LocalNanoMallocPagesWaste = 0;
1655     Объявляет — SIZE_T LocalNanoMallocWastePagesPeak = 0;
1659   Ветка препроцессора — #ifdef USE_INTERNAL_LOCKS
1660     Объявляет — UE::TUniqueLock ScopedLock(AccessGuard);
1662   Вызывает Private::UpdateSlackStat(*this)
1665   Записывает в LocalOsCurrent значение OsCurrent
1666   Записывает в LocalOsPeak значение OsPeak
1667   Записывает в LocalWasteCurrent значение WasteCurrent
1668   Записывает в LocalWastePeak значение WastePeak
1669   Записывает в LocalUsedCurrent значение UsedCurrent
1670   Записывает в LocalUsedPeak значение UsedPeak
1671   Записывает в LocalCurrentAllocs значение CurrentAllocs
1672   Записывает в LocalTotalAllocs значение TotalAllocs
1673   Записывает в LocalSlackCurrent значение SlackCurrent
1675   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS && ENABLE_LOW_LEVEL_MEM_TRACKER
1676     Записывает в LocalNanoMallocPagesCurrent значение NanoMallocPagesCurrent
1677     Записывает в LocalNanoMallocPagesPeak значение NanoMallocPagesPeak
1678     Записывает в LocalNanoMallocPagesWaste значение NanoMallocPagesWaste
1679     Записывает в LocalNanoMallocWastePagesPeak значение NanoMallocWastePagesPeak
1683   Вызывает SET_MEMORY_STAT( STAT_Binned_OsCurrent, LocalOsCurrent )
1684   Вызывает SET_MEMORY_STAT( STAT_Binned_OsPeak, LocalOsPeak )
1685   Вызывает SET_MEMORY_STAT( STAT_Binned_WasteCurrent, LocalWasteCurrent )
1686   Вызывает SET_MEMORY_STAT( STAT_Binned_WastePeak, LocalWastePeak )
1687   Вызывает SET_MEMORY_STAT( STAT_Binned_UsedCurrent, LocalUsedCurrent )
1688   Вызывает SET_MEMORY_STAT( STAT_Binned_UsedPeak, LocalUsedPeak )
1689   Вызывает SET_DWORD_STAT( STAT_Binned_CurrentAllocs, LocalCurrentAllocs )
1690   Вызывает SET_DWORD_STAT( STAT_Binned_TotalAllocs, LocalTotalAllocs )
1691   Вызывает SET_MEMORY_STAT( STAT_Binned_SlackCurrent, LocalSlackCurrent )
1693   Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS && ENABLE_LOW_LEVEL_MEM_TRACKER
1694     Вызывает SET_MEMORY_STAT( STAT_Binned_NanoMallocPages_Current, LocalNanoMallocPagesCurrent )
1695     Вызывает SET_MEMORY_STAT( STAT_Binned_NanoMallocPages_Peak, LocalNanoMallocPagesPeak )
1696     Вызывает SET_MEMORY_STAT( STAT_Binned_NanoMallocPages_WasteCurrent, LocalNanoMallocPagesWaste )
1697     Вызывает SET_MEMORY_STAT( STAT_Binned_NanoMallocPages_WastePeak, LocalNanoMallocWastePagesPeak )
```

<a id="sym-1193252"></a>

## FMallocBinned::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1702 · function

```
void FMallocBinned::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 1702–1812

```
1704 Объявляет — FBufferedOutputDevice BufferedOutput;
1706 Ветка препроцессора — #ifdef USE_COARSE_GRAIN_LOCKS
1707   Объявляет — UE::TUniqueLock ScopedLock(AccessGuard);
1709 Вызывает ValidateHeap()
1710 Ветка препроцессора — #if STATS
1711   Вызывает Private::UpdateSlackStat(*this)
1712   Ветка препроцессора — #if !NO_LOGGING
1714     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Allocator Stats for %s:" ), GetDescriptiveName() )
1716     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current Memory %.2f MB used, plus %.2f MB waste" ), UsedCurrent / (1024.0f * 1024.0f), (OsCurrent - UsedCurrent) / (1024.0f * 1024.0f) )
1717     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Peak Memory %.2f MB used, plus %.2f MB waste" ), UsedPeak / (1024.0f * 1024.0f), (OsPeak - UsedPeak) / (1024.0f * 1024.0f) )
1719     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current OS Memory %.2f MB, peak %.2f MB" ), OsCurrent / (1024.0f * 1024.0f), OsPeak / (1024.0f * 1024.0f) )
1720     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current Waste %.2f MB, peak %.2f MB" ), WasteCurrent / (1024.0f * 1024.0f), WastePeak / (1024.0f * 1024.0f) )
1721     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current Used %.2f MB, peak %.2f MB" ), UsedCurrent / (1024.0f * 1024.0f), UsedPeak / (1024.0f * 1024.0f) )
1722     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current Slack %.2f MB" ), SlackCurrent / (1024.0f * 1024.0f) )
1724     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Allocs      % 6i Current / % 6i Total" ), CurrentAllocs, TotalAllocs )
1725     Вызывает MEM_TIME( BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Seconds     % 5.3f" ), MemTime ) )
1726     Вызывает MEM_TIME( BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "MSec/Allc   % 5.5f" ), 1000.0 * MemTime / MemAllocs ) )
1728     Ветка препроцессора — #if USE_OS_SMALL_BLOCK_GRAB_MEMORY_FROM_OS
1729       Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "NanoMallocPage Stats:" ) )
1730       Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current %.2f MB, peak %.2f MB" ), NanoMallocPagesCurrent / (1024.0f * 1024.0f), NanoMallocPagesPeak / (1024.0f * 1024.0f) )
1731       Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Current Waste %.2f MB, peak %.2f MB" ), NanoMallocPagesWaste / (1024.0f * 1024.0f), NanoMallocWastePagesPeak / (1024.0f * 1024.0f) )
1735     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "" ) )
1736     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Block Size Num Pools Max Pools Cur Allocs Total Allocs Min Req Max Req Mem Used Mem Slack Mem Waste Efficiency" ) )
1737     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "---------- --------- --------- ---------- ------------ ------- ------- -------- --------- --------- ----------" ) )
1739     Объявляет — uint32 TotalMemory = 0;
1740     Объявляет — uint32 TotalWaste = 0;
1741     Объявляет — uint32 TotalActiveRequests = 0;
1742     Объявляет — uint32 TotalTotalRequests = 0;
1743     Объявляет — uint32 TotalPools = 0;
1744     Объявляет — uint32 TotalSlack = 0;
1746     Объявляет — FPoolTable* Table = nullptr;
1747     Цикл — for( int32 i = 0; i < BinnedSizeLimit + EXTENDED_PAGE_POOL_ALLOCATION_COUNT; i++ )
1749       Если ( Table == MemSizeToPoolTable[i] || MemSizeToPoolTable[i]->BlockSize == 0 )
1750         Переходит к следующей итерации — continue;
1752       Записывает в Table значение MemSizeToPoolTable[i]
1754       Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1755         Вызывает Table->CriticalSection.Lock()
1758       Объявляет — uint32 TableAllocSize = (Table->BlockSize > BinnedSizeLimit ? (((3 * (i - BinnedSizeLimit)) + 3)*Private::BINNED_ALLOC_POOL_SIZE) : Private::BINNED_ALLOC_POOL_SIZE);
1760       Объявляет — uint32 MemAllocated = (Table->NumActivePools * TableAllocSize) / 1024;
1762       Объявляет — uint32 MemUsed = (Table->BlockSize * Table->ActiveRequests) / 1024;
1764       Объявляет — uint32 PoolMemWaste = Table->NumActivePools * (TableAllocSize - ((TableAllocSize / Table->BlockSize) * Table->BlockSize)) / 1024;
1766       Объявляет — uint32 MemWaste = (uint32)(((double)Table->TotalWaste / (double)Table->TotalRequests) * (double)Table->ActiveRequests) / 1024 + PoolMemWaste;
1768       Объявляет — uint32 MemSlack = MemAllocated - MemUsed - PoolMemWaste;
1770       Объявляет — uint32 TableBlockSize = Table->BlockSize;
1771       Объявляет — uint32 TableNumActivePools = Table->NumActivePools;
1772       Объявляет — uint32 TableMaxActivePools = Table->MaxActivePools;
1773       Объявляет — uint32 TableActiveRequests = Table->ActiveRequests;
1774       Объявляет — uint32 TableTotalRequests = (uint32)Table->TotalRequests;
1775       Объявляет — uint32 TableMinRequest = Table->MinRequest;
1776       Объявляет — uint32 TableMaxRequest = Table->MaxRequest;
1778       Ветка препроцессора — #ifdef USE_FINE_GRAIN_LOCKS
1779         Вызывает Table->CriticalSection.Unlock()
1782       Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "% 10i % 9i % 9i % 10i % 12i % 7i % 7i % 7iK % 8iK % 8iK % 9.2f%%" ), TableBlockSize, TableNumActivePools, TableMaxActivePools, TableActiveRequests, TableTotalRequests, TableMinRequest, TableMaxRequest, MemUsed, MemSlack, MemWaste, MemAllocated ? 100.0f * (MemAllocated - MemWaste) / MemAllocated : 100.0f )
1795       Обновляет TotalMemory операцией += с MemAllocated
1796       Обновляет TotalWaste операцией += с MemWaste
1797       Обновляет TotalSlack операцией += с MemSlack
1798       Обновляет TotalActiveRequests операцией += с TableActiveRequests
1799       Обновляет TotalTotalRequests операцией += с TableTotalRequests
1800       Обновляет TotalPools операцией += с TableNumActivePools
1803     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "" ) )
1804     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "%iK allocated in pools (with %iK slack and %iK waste). Efficiency %.2f%%" ), TotalMemory, TotalSlack, TotalWaste, TotalMemory ? 100.0f * (TotalMemory - TotalWaste) / TotalMemory : 100.0f )
1805     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "Allocations %i Current / %i Total (in %i pools)" ), TotalActiveRequests, TotalTotalRequests, TotalPools )
1806     Вызывает BufferedOutput.CategorizedLogf( LogMemory.GetCategoryName(), ELogVerbosity::Log, TEXT( "" ) )
1811 Вызывает BufferedOutput.RedirectTo( Ar )
```

<a id="sym-1193253"></a>

## FMallocBinned::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocBinned.cpp, строка 1814 · function

```
const TCHAR * FMallocBinned::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "binned". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1814–1817

```
1816 Возвращает TEXT("binned")
```

<a id="sym-1193254"></a>

## IsSupportedSize

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 107 · function

```
bool IsSupportedSize(SIZE_T Size)
```

AST · строки 107–112

```
109 Объявляет — bool bResult = IsAligned(Size, UE_MBC_MIN_SMALL_POOL_ALIGNMENT);
110 Записывает в bResult значение bResult && (Size >> UE_MBC_BIN_SIZE_SHIFT) <= SIZE_T(MAX_uint32)
111 Возвращает bResult
```

<a id="sym-1193255"></a>

## FMallocBinned2::SetAndValidateDoubleFreeCanary

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 118 · function

```
void FMallocBinned2::SetAndValidateDoubleFreeCanary(void * Ptr)
```

AST · строки 118–131

```
120 Если (GMallocBinned2EnableSmallDoubleFreeDetection)
122   Объявляет — static constexpr uintptr_t DoubleFreeCanaryMagic = 0xFE2DF3EEDEADF3EE;
123   Объявляет — const uintptr_t FreedMarker = (uintptr_t)Ptr ^ DoubleFreeCanaryMagic;
124   Объявляет — uintptr_t* CanarySlot = (uintptr_t*)((uint8*)Ptr + sizeof(FFreeBlock));
125   Если (UNLIKELY(*CanarySlot == FreedMarker))
127     Вызывает ReportSmallDoubleFree(Ptr)
129   Записывает в *CanarySlot значение FreedMarker
```

<a id="sym-1193256"></a>

## FMallocBinned2::ClearDoubleFreeCanary

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 133 · function

```
void FMallocBinned2::ClearDoubleFreeCanary(void * Ptr)
```

AST · строки 133–140

```
135 Если (GMallocBinned2EnableSmallDoubleFreeDetection)
137   Объявляет — uintptr_t* CanarySlot = (uintptr_t*)((uint8*)Ptr + sizeof(FFreeBlock));
138   Записывает в *CanarySlot значение 0
```

<a id="sym-1193257"></a>

## FMallocBinned2::ReportSmallDoubleFree

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 142 · function

```
FORCENOINLINE void FMallocBinned2::ReportSmallDoubleFree(void * Ptr)
```

AST · строки 142–150

```
144 Ветка препроцессора — #if DO_ENSURE
145   Вызывает ensureAlwaysMsgf(false, TEXT("FMallocBinned2 Suspected double-free when freeing pointer: %p"), Ptr)
146   Ветка препроцессора — #else
147     Вызывает UE_LOGF(LogMemory, Warning, "FMallocBinned2 Suspected double-free when freeing pointer: %p", Ptr)
148     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
```

<a id="sym-1193258"></a>

## FMallocBinned2::FPoolInfo::FPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 154 · function

```
FMallocBinned2::FPoolInfo::FPoolInfo()
```

Границы Ctags · строки 154–162

```
161 Пустое тело функции.
```

<a id="sym-1193259"></a>

## FMallocBinned2::FPoolInfo::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 164 · function

```
void FMallocBinned2::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

Границы Ctags · строки 164–170

```
166 Если (Canary != ShouldBe)
168   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193260"></a>

## FMallocBinned2::FPoolInfo::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 172 · function

```
void FMallocBinned2::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuaranteedToBeNew)
```

Границы Ctags · строки 172–207

```
174 Если (bPreexisting)
176   Если (bGuaranteedToBeNew)
178     Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, should be 0x%x. This block is both preexisting and guaranteed to be new; which makes no sense.", int32(Canary), int32(ShouldBe))
180   Если (ShouldBe == ECanary::Unassigned)
182     Если (Canary != ECanary::FirstFreeBlockIsOSAllocSize && Canary != ECanary::FirstFreeBlockIsPtr)
184       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, will be 0x%x because this block should be preexisting and in use.", int32(Canary), int32(ShouldBe))
187   Иначе
187     Если (Canary != ShouldBe)
189       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, should be 0x%x because this block should be preexisting.", int32(Canary), int32(ShouldBe))
192 Иначе
194   Если (bGuaranteedToBeNew)
196     Если (Canary != ECanary::Unassigned)
198       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, will be 0x%x. This block is guaranteed to be new yet is it already assigned.", int32(Canary), int32(ShouldBe))
201   Иначе
201     Если (Canary != ShouldBe && Canary != ECanary::Unassigned)
203       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned2 Corruption Canary was 0x%x, will be 0x%x does not have an expected value.", int32(Canary), int32(ShouldBe))
206 Записывает в Canary значение ShouldBe
```

<a id="sym-1193261"></a>

## FMallocBinned2::FPoolInfo::HasFreeBin

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 209 · function

```
bool FMallocBinned2::FPoolInfo::HasFreeBin() const
```

Границы Ctags · строки 209–213

```
211 Вызывает CheckCanary(ECanary::FirstFreeBlockIsPtr)
212 Возвращает FirstFreeBlock && FirstFreeBlock->GetNumFreeBins() != 0
```

<a id="sym-1193262"></a>

## FMallocBinned2::FPoolInfo::AllocateBin

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 215 · function

```
void * FMallocBinned2::FPoolInfo::AllocateBin(uint32 BinSize)
```

Границы Ctags · строки 215–222

```
217 Вызывает check(HasFreeBin())
218 Операция — ++Taken
219 Объявляет — void* Result = FirstFreeBlock->AllocateBin(BinSize);
220 Вызывает ExhaustPoolIfNecessary()
221 Возвращает Result
```

<a id="sym-1193263"></a>

## FMallocBinned2::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 224 · function

```
SIZE_T FMallocBinned2::FPoolInfo::GetOSRequestedBytes() const
```

Границы Ctags · строки 224–227

```
226 Возвращает SIZE_T(AllocSize) << UE_MBC_BIN_SIZE_SHIFT
```

<a id="sym-1193264"></a>

## FMallocBinned2::FPoolInfo::GetOsAllocatedBytes

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 229 · function

```
SIZE_T FMallocBinned2::FPoolInfo::GetOsAllocatedBytes() const
```

Границы Ctags · строки 229–233

```
231 Вызывает CheckCanary(ECanary::FirstFreeBlockIsOSAllocSize)
232 Возвращает (SIZE_T)FirstFreeBlock
```

<a id="sym-1193265"></a>

## FMallocBinned2::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 235 · function

```
void FMallocBinned2::FPoolInfo::SetOSAllocationSizes(SIZE_T InRequestedBytes,UPTRINT InAllocatedBytes)
```

Границы Ctags · строки 235–244

```
237 Вызывает CheckCanary(ECanary::FirstFreeBlockIsOSAllocSize)
238 Вызывает checkSlow(InRequestedBytes != 0)
239 Вызывает checkSlow(InAllocatedBytes >= InRequestedBytes)
240 Вызывает checkSlow(IsSupportedSize(InRequestedBytes))
242 Записывает в AllocSize значение uint32(InRequestedBytes >> UE_MBC_BIN_SIZE_SHIFT)
243 Записывает в FirstFreeBlock значение (FFreeBlock*)InAllocatedBytes
```

<a id="sym-1193266"></a>

## FMallocBinned2::FPoolInfo::Link

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 246 · function

```
void FMallocBinned2::FPoolInfo::Link(FPoolInfo * & PrevNext)
```

Границы Ctags · строки 246–255

```
248 Если (PrevNext)
250   Записывает в PrevNext->PtrToPrevNext значение &Next
252 Записывает в Next значение PrevNext
253 Записывает в PtrToPrevNext значение &PrevNext
254 Записывает в PrevNext значение this
```

<a id="sym-1193267"></a>

## FMallocBinned2::FPoolInfo::Unlink

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 257 · function

```
void FMallocBinned2::FPoolInfo::Unlink()
```

Границы Ctags · строки 257–264

```
259 Если (Next)
261   Записывает в Next->PtrToPrevNext значение PtrToPrevNext
263 Записывает в *PtrToPrevNext значение Next
```

<a id="sym-1193268"></a>

## FMallocBinned2::FPoolInfo::ExhaustPoolIfNecessary

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 266 · function

```
void FMallocBinned2::FPoolInfo::ExhaustPoolIfNecessary()
```

Границы Ctags · строки 266–273

```
268 Если (FirstFreeBlock->GetNumFreeBins() == 0)
270   Записывает в FirstFreeBlock значение FirstFreeBlock->GetNextFreeBlock()
272 Вызывает check(!FirstFreeBlock || FirstFreeBlock->GetNumFreeBins() != 0)
```

<a id="sym-1193269"></a>

## FMallocBinned2::Private::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 279 · function

```
void FMallocBinned2::Private::FreeBundles(FMallocBinned2 & Allocator,FBundleNode * BundlesToRecycle,uint32 InPoolIndex)
```

AST · строки 279–345

```
281 Объявляет — FPoolTable& Table = Allocator.SmallPoolTables[InPoolIndex];
282 Объявляет — const uint32 BinSize = Table.BinSize;
284 Объявляет — UE::TUniqueLock Lock(Table.Mutex);
286 Объявляет — FBundleNode* Node = BundlesToRecycle;
287 Тело цикла — do
289   Объявляет — FBundleNode* NextNode = Node->GetNextNodeInCurrentBundle();
290   Объявляет — FPoolInfo* NodePool = Internal::FindPoolInfo(Allocator, Node);
291   Если (!NodePool)
293     Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned2 Attempt to free an unrecognized small block %p", Node)
295   Вызывает NodePool->CheckCanary(FPoolInfo::ECanary::FirstFreeBlockIsPtr)
298   Если (!NodePool->FirstFreeBlock)
300     Вызывает Table.ActivePools.LinkToFront(NodePool)
302   Иначе
305     Вызывает check(GetPoolHeaderFromPointer(NodePool->FirstFreeBlock)->CanaryAndForkState == EBlockCanary::Zero || GetPoolHeaderFromPointer(NodePool->FirstFreeBlock)->CanaryAndForkState == Allocator.CurrentCanary)
309   Объявляет — FFreeBlock* Free = (FFreeBlock*)Node;
310   Записывает в Free->NumFreeBins значение 1
311   Вызывает Free->SetNextFreeBlock(NodePool->FirstFreeBlock)
312   Записывает в NodePool->FirstFreeBlock значение Free
314   Вызывает UE_MBC_UPDATE_STATS(--Table.TotalUsedBins)
317   Вызывает check(NodePool->Taken >= 1)
318   Если (--NodePool->Taken == 0)
320     Вызывает NodePool->SetCanary(FPoolInfo::ECanary::Unassigned, true, false)
321     Объявляет — FPoolHeader* BasePtrOfNode = GetPoolHeaderFromPointer(Node);
324     Вызывает NodePool->Unlink()
326     Объявляет — UE::TUniqueLock InnerLock(Allocator.ExternalAllocMutex);
327     Вызывает Allocator.CachedOSPageAllocator.Free(BasePtrOfNode, GMB2PageSize)
330     Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
331       Объявляет — int NumBinsInBlock = GMB2PageSize / BinSize;
332       Если (NumBinsInBlock * BinSize + sizeof(FPoolHeader) > GMB2PageSize)
334         Операция — NumBinsInBlock--
337       Обновляет Table.TotalAllocatedBins операцией -= с NumBinsInBlock
338       Обновляет Table.TotalAllocatedMem операцией -= с GMB2PageSize
339       Вызывает AllocatedOSSmallPoolMemory.fetch_sub((int64)GMB2PageSize, std::memory_order_relaxed)
343   Записывает в Node значение NextNode
287 Условие продолжения — (Node)
```

<a id="sym-1193270"></a>

## FMallocBinned2::Private::CheckThreadFreeBlockListsForFork

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 348 · function

```
void FMallocBinned2::Private::CheckThreadFreeBlockListsForFork()
```

AST · строки 348–357

```
350 Если (GMallocBinnedPerThreadCaches)
352   Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
353   Объявляет — TArray<FPerThreadFreeBlockLists*>& List = GetRegisteredFreeBlockLists();
354   Вызывает UE_CLOGF(List.Num() == 1 && List[0] != FPerThreadFreeBlockLists::Get(), LogMemory, Fatal, "There was a thread-local free list at fork time which did not belong to the main forking thread. No other threads should be alive at fork time. If threads are spawned before forking, they must be killed and FMallocBinned2::ClearAndDisableTLSCachesOnCurrentThread() must be called.")
355   Вызывает UE_CLOGF(List.Num() > 1, LogMemory, Fatal, "There were multiple thread-local free lists at fork time. No other threads should be alive at fork time. If threads are spawned before forking, they must be killed and FMallocBinned2::ClearAndDisableTLSCachesOnCurrentThread() must be called.")
```

<a id="sym-1193271"></a>

## FMallocBinned2::FPoolList::Clear

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 363 · function

```
void FMallocBinned2::FPoolList::Clear()
```

Выполняет присваивание Front из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 363–366

```
365 Записывает в Front значение nullptr
```

<a id="sym-1193272"></a>

## FMallocBinned2::FPoolList::IsEmpty

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 368 · function

```
bool FMallocBinned2::FPoolList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Front и правого операнда nullptr.

Границы Ctags · строки 368–371

```
370 Возвращает Front == nullptr
```

<a id="sym-1193273"></a>

## FMallocBinned2::FPoolList::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 373 · function

```
FMallocBinned2::FPoolInfo & FMallocBinned2::FPoolList::GetFrontPool()
```

Границы Ctags · строки 373–377

```
375 Вызывает check(!IsEmpty())
376 Возвращает *Front
```

<a id="sym-1193274"></a>

## FMallocBinned2::FPoolList::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 379 · function

```
const FMallocBinned2::FPoolInfo & FMallocBinned2::FPoolList::GetFrontPool() const
```

Границы Ctags · строки 379–383

```
381 Вызывает check(!IsEmpty())
382 Возвращает *Front
```

<a id="sym-1193275"></a>

## FMallocBinned2::FPoolList::LinkToFront

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 385 · function

```
void FMallocBinned2::FPoolList::LinkToFront(FPoolInfo * Pool)
```

Границы Ctags · строки 385–389

```
387 Вызывает Pool->Unlink()
388 Вызывает Pool->Link(Front)
```

<a id="sym-1193276"></a>

## FMallocBinned2::FPoolList::PushNewPoolToFront

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 391 · function

```
FMallocBinned2::FPoolInfo & FMallocBinned2::FPoolList::PushNewPoolToFront(FMallocBinned2 & Allocator,FPoolTable & Table,uint32 InPoolIndex)
```

Границы Ctags · строки 391–422

```
393 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
395 Объявляет — void* FreePtr;
397 Объявляет — UE::TUniqueLock Lock(Allocator.ExternalAllocMutex);
398 Записывает в FreePtr значение Allocator.CachedOSPageAllocator.Allocate(GMB2PageSize, FMemory::AllocationHints::SmallPool)
400 Если (!FreePtr)
402   Вызывает OutOfMemory(GMB2PageSize)
405 Объявляет — FPoolHeader* Header = new (FreePtr) FPoolHeader(GMB2PageSize, Table.BinSize, InPoolIndex, Allocator.CurrentCanary);
406 Вызывает check(IsAligned(Header, GMB2PageSize))
408 Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
409   Обновляет Table.TotalAllocatedBins операцией += с Header->NumFreeBins
410   Обновляет Table.TotalAllocatedMem операцией += с GMB2PageSize
411   Вызывает AllocatedOSSmallPoolMemory.fetch_add((int64)GMB2PageSize, std::memory_order_relaxed)
414 Объявляет — UE::TUniqueLock Lock(Allocator.ExternalAllocMutex);
416 Объявляет — FPoolInfo* Result = Internal::GetOrCreatePoolInfo(Allocator, Header, FPoolInfo::ECanary::FirstFreeBlockIsPtr);
417 Вызывает Result->Link(Front)
418 Записывает в Result->Taken значение 0
419 Записывает в Result->FirstFreeBlock значение Header
421 Возвращает *Result
```

<a id="sym-1193277"></a>

## FMallocBinned2::FMallocBinned2

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 424 · function

```
FMallocBinned2::FMallocBinned2()
```

AST · строки 424–482

```
426 Объявляет — static bool bOnce = false;
427 Вызывает check(!bOnce)
428 Записывает в bOnce значение true
430 Вызывает FMemory::Memcpy(SmallBinSizes, SmallBinSizesInternal)
432 Операция — static_assert(sizeof(FFreeBlock) <= SmallBinSizesInternal[0], "sizeof(FFreeBlock)  must be fit in smallest allocation size handled by FMallocBinned2.");
433 Операция — static_assert(sizeof(FBundleNode) <= SmallBinSizesInternal[0], "sizeof(FBundleNode) must fit in smallest allocation size handled by FMallocBinned2.");
434 Операция — static_assert(sizeof(FFreeBlock) == 8, "FFreeBlock should fit into 8 bytes");
435 Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
436   Операция — static_assert(sizeof(FBundleNode) <= sizeof(FFreeBlock), "FBundleNode must fit within FFreeBlock.");
439 Объявляет — const FGenericPlatformMemoryConstants Constants = FPlatformMemory::GetConstants();
440 Записывает в GMB2PageSize значение Constants.BinnedPageSize
441 Записывает в OsAllocationGranularity значение Constants.BinnedAllocationGranularity ? Constants.BinnedAllocationGranularity : GMB2PageSize
442 Записывает в NumPoolsPerPage значение GMB2PageSize / sizeof(FPoolInfo)
443 Вызывает PtrToPoolMapping.Init(GMB2PageSize, NumPoolsPerPage, Constants.AddressStart, Constants.AddressLimit)
445 Вызывает checkf(FMath::IsPowerOfTwo(GMB2PageSize), TEXT("OS page size must be a power of two"))
446 Вызывает checkf(Constants.AddressLimit > GMB2PageSize, TEXT("OS address limit must be greater than the page size"))
447 Вызывает checkf(GMB2PageSize % UE_MB2_LARGE_ALLOC == 0, TEXT("OS page size must be a multiple of UE_MB2_LARGE_ALLOC"))
449 Операция — static_assert(SmallBinSizesInternal[UE_MB2_SMALL_POOL_COUNT - 1] == UE_MB2_MAX_SMALL_POOL_SIZE, "UE_MB2_MAX_SMALL_POOL_SIZE must equal the largest bin size");
450 Операция — static_assert(UE_ARRAY_COUNT(SmallBinSizesInternal) == UE_MB2_SMALL_POOL_COUNT, "Number of bins in SmallBinSizesInternal must match UE_MB2_SMALL_POOL_COUNT");
451 Операция — static_assert(UE_ARRAY_COUNT(SmallBinSizesInternal) <= 256, "Number of bins in SmallBinSizesInternal fit in one byte");
454 Цикл — for (uint32 Index = 0; Index != UE_MB2_SMALL_POOL_COUNT; ++Index)
456   Вызывает checkf(Index == 0 || SmallBinSizes[Index - 1] < SmallBinSizes[Index], TEXT("Small bin sizes must be strictly increasing"))
457   Вызывает checkf(SmallBinSizes[Index] <= GMB2PageSize, TEXT("Small bin size must be small enough to fit into a page"))
458   Вызывает checkf(SmallBinSizes[Index] % UE_MBC_MIN_SMALL_POOL_ALIGNMENT == 0, TEXT("Small bin size must be a multiple of UE_MBC_MINIMUM_ALIGNMENT"))
460   Записывает в SmallPoolTables[Index].BinSize значение SmallBinSizes[Index]
464 Объявляет — uint8* IndexEntry = MemSizeToPoolIndex;
465 Объявляет — uint32 PoolIndex = 0;
466 Цикл — for (uint32 Index = 0; Index != SIZE_TO_POOL_INDEX_NUM; ++Index)
468   Объявляет — const uint32 BinSize = Index << UE_MBC_BIN_SIZE_SHIFT;
469   Цикл с условием — while (SmallBinSizes[PoolIndex] < BinSize)
471     Операция — ++PoolIndex
472     Вызывает check(PoolIndex != UE_MB2_SMALL_POOL_COUNT)
474   Вызывает check(PoolIndex < 256)
475   Записывает в *IndexEntry++ значение uint8(PoolIndex)
478 Вызывает AllocateHashBuckets()
480 Записывает в MallocBinned2 значение this
481 Записывает в GFixedMallocLocationPtr значение (FMalloc**)(&MallocBinned2)
```

<a id="sym-1193278"></a>

## FMallocBinned2::~FMallocBinned2

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 484 · function

```
FMallocBinned2::~FMallocBinned2()
```

AST · строки 484–486

```
485 Пустое тело функции.
```

<a id="sym-1193279"></a>

## FMallocBinned2::OnMallocInitialized

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 488 · function

```
void FMallocBinned2::OnMallocInitialized()
```

AST · строки 488–507

```
490 Вызывает TMallocBinnedCommon::OnMallocInitialized()
492 Ветка препроцессора — #if UE_USE_VERYLARGEPAGEALLOCATOR
493   Вызывает FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate().AddLambda([this]() { UE::TUniqueLock Lock(ExternalAllocMutex); CachedOSPageAllocator.FreeAll(&ExternalAllocMutex); } )
500   Вызывает FCoreDelegates::GetRefreshLowLevelAllocatorDelegate().AddLambda([this]() { UE::TUniqueLock Lock(ExternalAllocMutex); CachedOSPageAllocator.Refresh(); } )
```

<a id="sym-1193280"></a>

## FMallocBinned2::OnMallocInitialized::__anon74af03e90102

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 494 · function

```
FMallocBinned2::OnMallocInitialized::__anon74af03e90102()
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [this]
495 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
496 Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193281"></a>

## FMallocBinned2::OnMallocInitialized::__anon74af03e90202

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 501 · function

```
FMallocBinned2::OnMallocInitialized::__anon74af03e90202()
```

Лямбда AST · строки 501–504

```
500 Захват лямбды — [this]
502 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
503 Вызывает CachedOSPageAllocator.Refresh()
```

<a id="sym-1193282"></a>

## FMallocBinned2::OnPreFork

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 509 · function

```
void FMallocBinned2::OnPreFork()
```

AST · строки 509–533

```
511 Ветка препроцессора — #if BINNED2_FORK_SUPPORT
513   Если (GMallocBinnedPerThreadCaches)
515     Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this)
516     Вызывает FMallocBinned2::Private::CheckThreadFreeBlockListsForFork()
519   Цикл — for (int32 PoolIndex = 0; PoolIndex < UE_ARRAY_COUNT(SmallPoolTables); ++PoolIndex)
521     Цикл с условием — while (FBundleNode* Node = FMallocBinned2::Private::GGlobalRecycler.PopBundle(PoolIndex))
523       Вызывает FMallocBinned2::Private::FreeBundles(*this, Node, PoolIndex)
527   Ветка препроцессора — #if !UE_USE_VERYLARGEPAGEALLOCATOR
528     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
529     Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193283"></a>

## FMallocBinned2::OnPostFork

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 535 · function

```
void FMallocBinned2::OnPostFork()
```

AST · строки 535–558

```
537 Ветка препроцессора — #if BINNED2_FORK_SUPPORT
538   Если (GMallocBinnedPerThreadCaches)
540     Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this)
541     Вызывает FMallocBinned2::Private::CheckThreadFreeBlockListsForFork()
545   Вызывает UE_CLOGF(CurrentCanary != EBlockCanary::PreFork, LogMemory, Fatal, "FMallocBinned2 only supports forking once!")
547   Записывает в OldCanary значение CurrentCanary
548   Записывает в CurrentCanary значение EBlockCanary::PostFork
550   Перебор — for (FPoolTable& Table : SmallPoolTables)
552     Объявляет — UE::TUniqueLock Lock(Table.Mutex);
554     Вызывает Table.ActivePools.Clear()
555     Вызывает Table.ExhaustedPools.Clear()
```

<a id="sym-1193284"></a>

## FMallocBinned2::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 560 · function

```
bool FMallocBinned2::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 560–563

```
562 Возвращает true
```

<a id="sym-1193285"></a>

## UseSmallAlloc

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 565 · function

```
bool UseSmallAlloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 565–568

```
567 Возвращает ((Size <= UE_MB2_MAX_SMALL_POOL_SIZE) & (Alignment <= UE_MBC_STANDARD_ALIGNMENT))
```

<a id="sym-1193286"></a>

## FMallocBinned2::Malloc

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 570 · function

```
void * FMallocBinned2::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 570–585

```
574 Объявляет — bool bUseSmallPool = UseSmallAlloc(Size, Alignment);
575 Если (!bUseSmallPool)
577   Записывает в bUseSmallPool значение PromoteToLargerBin(Size, Alignment, *this)
580 Если (bUseSmallPool)
582   Возвращает MallocExternalSmall(Size, Alignment)
584 Возвращает MallocExternalLarge(Size, Alignment)
```

<a id="sym-1193287"></a>

## FMallocBinned2::MallocExternalSmall

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 587 · function

```
void * FMallocBinned2::MallocExternalSmall(SIZE_T Size,uint32 Alignment)
```

AST · строки 587–661

```
589 Объявляет — const uint32 PoolIndex = BoundSizeToPoolIndex(Size, MemSizeToPoolIndex);
590 Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
591 Если (Lists)
593   Если (Lists->ObtainRecycledPartial(PoolIndex, Private::GGlobalRecycler))
595     Если (void* Result = Lists->Malloc(PoolIndex))
597       Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
598         Вызывает ClearDoubleFreeCanary(Result)
600       Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
601         Объявляет — const uint32 BinSize = PoolIndexToBinSize(PoolIndex);
602         Обновляет Lists->AllocatedMemory операцией += с BinSize
604       Возвращает Result
609 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_MallocExternalSmall)
612 Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
614 Объявляет — UE::TUniqueLock Lock(Table.Mutex);
616 Объявляет — FPoolInfo* Pool;
617 Если (!Table.ActivePools.IsEmpty())
619   Записывает в Pool значение &Table.ActivePools.GetFrontPool()
621 Иначе
623   Записывает в Pool значение &Table.ActivePools.PushNewPoolToFront(*this, Table, PoolIndex)
626 Объявляет — void* Result = Pool->AllocateBin(Table.BinSize);
627 Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
628   Вызывает ClearDoubleFreeCanary(Result)
630 Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
631   Операция — ++Table.TotalUsedBins
632   Вызывает AllocatedSmallPoolMemory.fetch_add(Table.BinSize, std::memory_order_relaxed)
635 Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
636   Вызывает TrackBinAllocation(Table.BinSize, Table.TotalAllocatedMem)
639 Если (GMallocBinnedAllocExtra)
641   Если (Lists)
644     Цикл — for (int32 Index = 0; Index < GMallocBinnedAllocExtra && Pool->HasFreeBin(); Index++)
646       Если (!Lists->Free(Result, PoolIndex, Table.BinSize))
648         Выходит из ближайшего цикла или switch — break;
650       Записывает в Result значение Pool->AllocateBin(Table.BinSize)
651       Вызывает UE_MBC_UPDATE_STATS(++Table.TotalUsedBins)
655 Если (!Pool->HasFreeBin())
657   Вызывает Table.ExhaustedPools.LinkToFront(Pool)
660 Возвращает Result
```

<a id="sym-1193288"></a>

## FMallocBinned2::MallocNoTLS

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 663 · function

```
void * FMallocBinned2::MallocNoTLS(SIZE_T Size,uint32 Alignment)
```

AST · строки 663–715

```
667 Объявляет — bool bUseSmallPool = UseSmallAlloc(Size, Alignment);
668 Если (!bUseSmallPool)
670   Записывает в bUseSmallPool значение PromoteToLargerBin(Size, Alignment, *this)
673 Если (bUseSmallPool)
675   Объявляет — const uint32 PoolIndex = BoundSizeToPoolIndex(Size, MemSizeToPoolIndex);
677   Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_MallocExternalSmall)
680   Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
682   Объявляет — UE::TUniqueLock Lock(Table.Mutex);
684   Объявляет — FPoolInfo* Pool;
685   Если (!Table.ActivePools.IsEmpty())
687     Записывает в Pool значение &Table.ActivePools.GetFrontPool()
689   Иначе
691     Записывает в Pool значение &Table.ActivePools.PushNewPoolToFront(*this, Table, PoolIndex)
694   Объявляет — void* Result = Pool->AllocateBin(Table.BinSize);
695   Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
696     Вызывает ClearDoubleFreeCanary(Result)
698   Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
699     Операция — ++Table.TotalUsedBins
700     Вызывает AllocatedSmallPoolMemory.fetch_add(Table.BinSize, std::memory_order_relaxed)
703   Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
704     Вызывает TrackBinAllocation(Table.BinSize, Table.TotalAllocatedMem)
707   Если (!Pool->HasFreeBin())
709     Вызывает Table.ExhaustedPools.LinkToFront(Pool)
712   Возвращает Result
714 Возвращает MallocExternalLarge(Size, Alignment)
```

<a id="sym-1193289"></a>

## FMallocBinned2::MallocExternalLarge

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 717 · function

```
void * FMallocBinned2::MallocExternalLarge(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 717–762

```
719 Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
720 Записывает в Size значение Align(FMath::Max((SIZE_T)1, Size), Alignment)
722 Вызывает checkf(FMath::IsPowerOfTwo(Alignment), TEXT("Invalid Malloc alignment: '%u' is not a power of two"), Alignment)
723 Вызывает checkf(Alignment <= GMB2PageSize, TEXT("Invalid Malloc alignment: '%u' is greater than the page size '%u'"), Alignment, GMB2PageSize)
725 Объявляет — const SIZE_T AlignedSize = Align(Size, OsAllocationGranularity);
726 Вызывает checkf(IsSupportedSize(AlignedSize), TEXT("Invalid Malloc size: '%" SIZE_T_FMT "'"), AlignedSize)
728 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
730 Объявляет — FPoolInfo* Pool;
731 Объявляет — void* Result;
733 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_MallocExternalLarge)
735 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
738 Вызывает LogLargeAllocation(AlignedSize)
739 Записывает в Result значение CachedOSPageAllocator.Allocate(AlignedSize, 0, &ExternalAllocMutex)
740 Если (!Result)
742   Вызывает ExternalAllocMutex.Unlock()
743   Вызывает OutOfMemory(AlignedSize)
746 Записывает в Pool значение Internal::GetOrCreatePoolInfo(*this, Result, FPoolInfo::ECanary::FirstFreeBlockIsOSAllocSize)
749 Вызывает UE_CLOGF(!IsAligned(Result, Alignment) ,LogMemory, Fatal, "FMallocBinned2 alignment was too large for OS. Alignment=%d   Ptr=%p", Alignment, Result)
750 Вызывает check(IsAligned(Result, GMB2PageSize) && IsOSAllocation(Result))
752 Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
753   Вызывает AllocatedLargePoolMemory.fetch_add(Size, std::memory_order_relaxed)
754   Вызывает AllocatedLargePoolMemoryWAlignment.fetch_add(AlignedSize, std::memory_order_relaxed)
758 Вызывает check(Size > 0 && AlignedSize >= OsAllocationGranularity)
759 Вызывает Pool->SetOSAllocationSizes(Size, AlignedSize)
761 Возвращает Result
```

<a id="sym-1193290"></a>

## FMallocBinned2::Realloc

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 764 · function

```
void * FMallocBinned2::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST с фрагментами · строки 764–859

```
766 Если (NewSize == 0)
768   Вызывает FMallocBinned2::Free(Ptr)
769   Возвращает nullptr
772 Вызывает checkf(FMath::IsPowerOfTwo(Alignment), TEXT("Invalid Realloc alignment: '%u' is not a power of two"), Alignment)
774 Если (!IsOSAllocation(Ptr))
776   Вызывает check(Ptr)
778   Объявляет — FPoolHeader* Header = GetPoolHeaderFromPointer(Ptr);
779   Вызывает CanaryTest(Header)
780   Объявляет — const uint32 BinSize = Header->BinSize;
781   Объявляет — const uint32 PoolIndex = Header->PoolIndex;
782   Ветка препроцессора — #if BINNED2_FORK_SUPPORT
784     Если (Header->CanaryAndForkState == CurrentCanary && #else if( #endif ((NewSize <= BinSize) & (IsAligned(BinSize, Alignment))) && // one branch, not two (PoolIndex == 0 || NewSize > PoolIndexToBinSize(PoolIndex - 1)))
791       Возвращает Ptr
795     Объявляет — void* Result = FMallocBinned2::Malloc(NewSize, Alignment);
796     Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min<SIZE_T>(NewSize, BinSize))
797     Вызывает FMallocBinned2::Free(Ptr)
798     Возвращает Result
799     Фрагмент с неоднозначным синтаксисом — }
800     Если (!Ptr)
802       Объявляет — void* Result = FMallocBinned2::Malloc(NewSize, Alignment);
803       Возвращает Result
806     Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_ReallocExternal)
809     Вызывает ExternalAllocMutex.Lock()
810     Объявляет — FPoolInfo* Pool = Internal::FindPoolInfo(*this, Ptr);
811     Вызывает UE_CLOGF(!Pool, LogMemory, Fatal, "FMallocBinned2 Attempt to realloc an unrecognized pointer %p", Ptr)
813     Объявляет — const UPTRINT PoolOsBytes = Pool->GetOsAllocatedBytes();
814     Объявляет — const SIZE_T PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
815     Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned2::Realloc %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
816     Объявляет — bool bUseSmallMalloc = UseSmallAlloc(NewSize, Alignment);
817     Если (!bUseSmallMalloc)
819       Записывает в bUseSmallMalloc значение PromoteToLargerBin(NewSize, Alignment, *this)
822     Если (NewSize > PoolOsBytes || // can't fit in the old block bUseSmallMalloc || // can switch to the small bin allocator Align(NewSize, OsAllocationGranularity) < PoolOsBytes)
827       Объявляет — void* Result;
828       Если (bUseSmallMalloc)
831         Вызывает ExternalAllocMutex.Unlock()
832         Записывает в Result значение MallocExternalSmall(NewSize, Alignment)
834       Иначе
837         Записывает в Result значение MallocExternalLarge(NewSize, Alignment)
838         Вызывает ExternalAllocMutex.Unlock()
841       Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, PoolOSRequestedBytes))
842       Вызывает FMallocBinned2::Free(Ptr)
843       Возвращает Result
846     Вызывает ExternalAllocMutex.Unlock()
848     Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
849     Записывает в NewSize значение Align(FMath::Max((SIZE_T)1, NewSize), Alignment)
851     Вызывает checkf(Alignment <= GMB2PageSize, TEXT("Invalid Realloc alignment: '%u' is greater than the page size '%u'"), Alignment, GMB2PageSize)
852     Вызывает checkf(IsSupportedSize(NewSize), TEXT("Invalid Realloc size: '%" SIZE_T_FMT "'"), NewSize)
854     Вызывает UE_MBC_UPDATE_STATS(AllocatedLargePoolMemory.fetch_add((int64)NewSize - (int64)PoolOSRequestedBytes, std::memory_order_relaxed))
856     Вызывает Pool->SetOSAllocationSizes(NewSize, PoolOsBytes)
858     Возвращает Ptr
```

<a id="sym-1193291"></a>

## FMallocBinned2::Free

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 861 · function

```
void FMallocBinned2::Free(void * Ptr)
```

AST · строки 861–933

```
863 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_FreeExternal)
865 Если (!IsOSAllocation(Ptr))
867   Вызывает check(Ptr)
868   Объявляет — FPoolHeader* Header = GetPoolHeaderFromPointer(Ptr);
869   Вызывает CanaryTest(Header)
871   Ветка препроцессора — #if BINNED2_FORK_SUPPORT
872     Если (Header->CanaryAndForkState != CurrentCanary)
875       Завершает вызов без значения
878   Объявляет — const uint32 BinSize = Header->BinSize;
879   Объявляет — const uint32 PoolIndex = Header->PoolIndex;
881   Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
882     Вызывает SetAndValidateDoubleFreeCanary(Ptr)
885   Объявляет — FBundleNode* BundlesToRecycle = nullptr;
886   Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
887   Если (Lists)
889     Записывает в BundlesToRecycle значение Lists->RecycleFullBundle(PoolIndex, Private::GGlobalRecycler)
890     Объявляет — const bool bPushed = Lists->Free(Ptr, PoolIndex, BinSize);
891     Вызывает check(bPushed)
892     Вызывает UE_MBC_UPDATE_STATS(Lists->AllocatedMemory -= BinSize)
894   Иначе
896     Записывает в BundlesToRecycle значение (FBundleNode*)Ptr
897     Вызывает BundlesToRecycle->SetNextNodeInCurrentBundle(nullptr)
900   Если (BundlesToRecycle)
902     Вызывает Private::FreeBundles(*this, BundlesToRecycle, PoolIndex)
903     Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
904       Если (!Lists)
907         Вызывает AllocatedSmallPoolMemory.fetch_sub((int64)BinSize, std::memory_order_relaxed)
912 Иначе
912   Если (Ptr)
914     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
915     Объявляет — FPoolInfo* Pool = Internal::FindPoolInfo(*this, Ptr);
916     Если (!Pool)
918       Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned2 Attempt to free an unrecognized pointer %p", Ptr)
920     Объявляет — const UPTRINT PoolOsBytes = Pool->GetOsAllocatedBytes();
921     Объявляет — const SIZE_T PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
923     Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
924       Вызывает AllocatedLargePoolMemory.fetch_sub((int64)PoolOSRequestedBytes, std::memory_order_relaxed)
925       Вызывает AllocatedLargePoolMemoryWAlignment.fetch_sub((int64)PoolOsBytes, std::memory_order_relaxed)
928     Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned2::Free %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
929     Вызывает Pool->SetCanary(FPoolInfo::ECanary::Unassigned, true, false)
931     Вызывает CachedOSPageAllocator.Free(Ptr, PoolOsBytes, &ExternalAllocMutex, FPerThreadFreeBlockLists::Get() != nullptr && GBinned2MoveOSFreesOffTimeCriticalThreads != 0)
```

<a id="sym-1193292"></a>

## FMallocBinned2::FreeNoTLS

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 935 · function

```
void FMallocBinned2::FreeNoTLS(void * Ptr)
```

AST · строки 935–966

```
937 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_FreeExternal)
939 Если (!IsOSAllocation(Ptr))
941   Вызывает check(Ptr)
942   Объявляет — FPoolHeader* Header = GetPoolHeaderFromPointer(Ptr);
943   Вызывает CanaryTest(Header)
945   Ветка препроцессора — #if BINNED2_FORK_SUPPORT
946     Если (Header->CanaryAndForkState != CurrentCanary)
949       Завершает вызов без значения
953   Ветка препроцессора — #if UE_MB2_DOUBLE_FREE_DETECTION
954     Вызывает SetAndValidateDoubleFreeCanary(Ptr)
957   Объявляет — FBundleNode* BundlesToRecycle = (FBundleNode*)Ptr;
958   Вызывает BundlesToRecycle->SetNextNodeInCurrentBundle(nullptr)
960   Вызывает Private::FreeBundles(*this, BundlesToRecycle, Header->PoolIndex)
962 Иначе
962   Если (Ptr)
964     Вызывает Free(Ptr)
```

<a id="sym-1193293"></a>

## FMallocBinned2::FPoolList::ValidateActivePools

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 968 · function

```
void FMallocBinned2::FPoolList::ValidateActivePools() const
```

Границы Ctags · строки 968–980

```
970 Цикл — for (const FPoolInfo* const* PoolPtr = &Front; *PoolPtr; PoolPtr = &(*PoolPtr)->Next)
972   Объявляет — const FPoolInfo* Pool = *PoolPtr;
973   Вызывает check(Pool->PtrToPrevNext == PoolPtr)
974   Вызывает check(Pool->FirstFreeBlock)
975   Цикл — for (FFreeBlock* Free = Pool->FirstFreeBlock; Free; Free = Free->GetNextFreeBlock())
977     Вызывает check(Free->GetNumFreeBins() > 0)
```

<a id="sym-1193294"></a>

## FMallocBinned2::FPoolList::ValidateExhaustedPools

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 982 · function

```
void FMallocBinned2::FPoolList::ValidateExhaustedPools() const
```

Границы Ctags · строки 982–990

```
984 Цикл — for (const FPoolInfo* const* PoolPtr = &Front; *PoolPtr; PoolPtr = &(*PoolPtr)->Next)
986   Объявляет — const FPoolInfo* Pool = *PoolPtr;
987   Вызывает check(Pool->PtrToPrevNext == PoolPtr)
988   Вызывает check(!Pool->FirstFreeBlock)
```

<a id="sym-1193295"></a>

## FMallocBinned2::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 992 · function

```
bool FMallocBinned2::ValidateHeap()
```

AST · строки 992–1004

```
994 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned2_ValidateHeap)
996 Перебор — for (FPoolTable& Table : SmallPoolTables)
998   Объявляет — UE::TUniqueLock Lock(Table.Mutex);
999   Вызывает Table.ActivePools.ValidateActivePools()
1000   Вызывает Table.ExhaustedPools.ValidateExhaustedPools()
1003 Возвращает true
```

<a id="sym-1193296"></a>

## FMallocBinned2::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1006 · function

```
const TCHAR * FMallocBinned2::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Binned2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1009

```
1008 Возвращает TEXT("Binned2")
```

<a id="sym-1193297"></a>

## FMallocBinned2::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1011 · function

```
void FMallocBinned2::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

Передаёт управление Private::FreeBundles с аргументами *this, Bundles, PoolIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1014

```
1013 Вызывает Private::FreeBundles(*this, Bundles, PoolIndex)
```

<a id="sym-1193298"></a>

## FMallocBinned2::Trim

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1016 · function

```
void FMallocBinned2::Trim(bool bTrimThreadCaches)
```

AST · строки 1016–1029

```
1018 Если (GMallocBinnedPerThreadCaches && bTrimThreadCaches)
1020   Вызывает FMallocBinnedCommonUtils::Trim(*this)
1022   Ветка препроцессора — #if !UE_USE_VERYLARGEPAGEALLOCATOR
1023     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
1025     Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193299"></a>

## FMallocBinned2::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1031 · function

```
void FMallocBinned2::FlushCurrentThreadCacheInternal(bool bNewEpochOnly)
```

Передаёт управление FMallocBinnedCommonUtils::FlushCurrentThreadCache с аргументами *this, bNewEpochOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1031–1034

```
1033 Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this, bNewEpochOnly)
```

<a id="sym-1193300"></a>

## FMallocBinned2::CanaryFail

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1036 · function

```
void FMallocBinned2::CanaryFail(const FPoolHeader * Header) const
```

AST · строки 1036–1043

```
1038 Ветка препроцессора — #if BINNED2_FORK_SUPPORT
1039   Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned2 Attempt to realloc an unrecognized block %p   canary == 0x%x != 0x%x or 0x%x ", (void*)Header, (int32)Header->CanaryAndForkState, EnumToUnderlyingType(CurrentCanary), EnumToUnderlyingType(OldCanary))
1040   Ветка препроцессора — #else
1041     Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned2 Attempt to realloc an unrecognized block %p   canary == 0x%x != 0x%x", (void*)Header, (int32)Header->CanaryAndForkState, int(CurrentCanary))
```

<a id="sym-1193301"></a>

## FMallocBinned2::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1045 · function

```
void FMallocBinned2::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 1045–1089

```
1047 Ветка препроцессора — #if UE_MB2_ALLOCATOR_STATS
1049   Объявляет — const int64 TotalAllocatedSmallPoolMemory = GetTotalAllocatedSmallPoolMemory();
1050   Объявляет — const int64 LocalAllocatedLargePoolMemory = AllocatedLargePoolMemory.load(std::memory_order_relaxed);
1051   Объявляет — const int64 LocalAllocatedLargePoolMemoryWAlignment = AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed);
1052   Объявляет — const uint64 OSPageAllocatorCachedFreeSize = CachedOSPageAllocator.GetCachedFreeTotal();
1054   Вызывает Ar.Logf(TEXT("FMallocBinned2 Mem report"))
1055   Вызывает Ar.Logf(TEXT("Constants.BinnedPageSize = %d"), int32(GMB2PageSize))
1056   Вызывает Ar.Logf(TEXT("Constants.BinnedAllocationGranularity = %d"), int32(OsAllocationGranularity))
1057   Вызывает Ar.Logf(TEXT("Small Pool Allocations: %fmb  (including bin size padding)"), ((double)TotalAllocatedSmallPoolMemory) / (1024.0f * 1024.0f))
1058   Вызывает Ar.Logf(TEXT("Small Pool OS Allocated: %fmb"), ((double)AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1059   Вызывает Ar.Logf(TEXT("Large Pool Requested Allocations: %fmb"), ((double)AllocatedLargePoolMemory) / (1024.0f * 1024.0f))
1060   Вызывает Ar.Logf(TEXT("Large Pool OS Allocated: %fmb"), ((double)AllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f))
1061   Вызывает Ar.Logf(TEXT("Requested Allocations: %fmb"), ((double)LocalAllocatedLargePoolMemory) / (1024.0f * 1024.0f))
1062   Вызывает Ar.Logf(TEXT("OS Allocated: %fmb"), ((double)LocalAllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f))
1063   Вызывает Ar.Logf(TEXT("PoolInfo: %fmb"), ((double)PoolInfoMemory) / (1024.0f * 1024.0f))
1064   Вызывает Ar.Logf(TEXT("Hash: %fmb"), ((double)Binned2HashMemory) / (1024.0f * 1024.0f))
1065   Вызывает Ar.Logf(TEXT("TLS: %fmb"), ((double)TLSMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1066   Вызывает Ar.Logf(TEXT("Total allocated from OS: %fmb"), ((double) AllocatedOSSmallPoolMemory + AllocatedLargePoolMemoryWAlignment + PoolInfoMemory + Binned2HashMemory + TLSMemory.load(std::memory_order_relaxed) ) / (1024.0f * 1024.0f))
1070   Вызывает Ar.Logf(TEXT("Cached free OS pages: %fmb"), ((double)OSPageAllocatorCachedFreeSize) / (1024.0f * 1024.0f))
1072   Цикл — for (int32 i = 0; i < UE_MB2_SMALL_POOL_COUNT; i++)
1074     Объявляет — const float Fragmentation = (SmallPoolTables[i].TotalAllocatedBins > 0) ? 1.0f - (float)SmallPoolTables[i].TotalUsedBins / (float)SmallPoolTables[i].TotalAllocatedBins : 0;
1075     Объявляет — const float TotalMem = (float)SmallPoolTables[i].TotalAllocatedMem / 1024.0f / 1024.0f;
1076     Вызывает Ar.Logf(TEXT("Bin %6d Fragmentation %d %%, Wasted Mem %.2f MB, Total Allocated Mem %.2f MB"), PoolIndexToBinSize(i), int(Fragmentation * 100.0f), TotalMem * Fragmentation, TotalMem)
1080   Ветка препроцессора — #if !PLATFORM_UNIX && !PLATFORM_ANDROID
1082     Ветка препроцессора — #else
1083       Вызывает CachedOSPageAllocator.DumpAllocatorStats(Ar)
1086   Ветка препроцессора — #else
1087     Вызывает Ar.Logf(TEXT("Allocator Stats for binned2 are not in this build. Define UE_MBC_ALLOCATOR_STATS for your project"))
```

<a id="sym-1193302"></a>

## FMallocBinned2::UpdateStats

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1091 · function

```
void FMallocBinned2::UpdateStats()
```

AST · строки 1091–1100

```
1094 Вызывает CSV_CUSTOM_STAT(FMemory, AllocatorCachedSlackMB, (int32)(CachedOSPageAllocator.GetCachedFreeTotal() / (1024 * 1024)), ECsvCustomStatOp::Set)
1095 Вызывает CSV_CUSTOM_STAT(FMemory, AllocatorImmediatelyFreeableCachedSlackMB, (int32)(CachedOSPageAllocator.GetCachedImmediatelyFreeable() / (1024 * 1024)), ECsvCustomStatOp::Set)
1097 Вызывает FMallocBinnedCommonUtils::UpdateStatsCommon(*this)
1098 Вызывает CachedOSPageAllocator.UpdateStats()
1099 Вызывает FScopedVirtualMallocTimer::UpdateStats()
```

<a id="sym-1193303"></a>

## FMallocBinned2::AllocateMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1102 · function

```
void * FMallocBinned2::AllocateMetaDataMemory(SIZE_T Size)
```

AST · строки 1102–1107

```
1104 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
1105 Записывает в Size значение Align(Size, OsAllocationGranularity)
1106 Возвращает FPlatformMemory::BinnedAllocFromOS(Size)
```

<a id="sym-1193304"></a>

## FMallocBinned2::FreeMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned2.cpp, строка 1109 · function

```
void FMallocBinned2::FreeMetaDataMemory(void * Ptr,SIZE_T Size)
```

AST · строки 1109–1116

```
1111 Если (Ptr)
1113   Записывает в Size значение Align(Size, FMallocBinned2::OsAllocationGranularity)
1114   Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
```

<a id="sym-1193305"></a>

## LargeAllocsCacheEnabledState

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 28 · prototype

```
std::atomic<EMB3CacheState> LargeAllocsCacheEnabledState(EMB3CacheState::Enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1193306"></a>

## GetCachedOSPageAllocator

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 32 · function

```
TBinned3CachedOSPageAllocator & GetCachedOSPageAllocator()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static TBinned3CachedOSPageAllocator Singleton;
35 Возвращает Singleton
```

<a id="sym-1193307"></a>

## SetCanaryInternal

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 66 · function

```
void SetCanaryInternal(T & PoolInfo,typename T::ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

AST · строки 66–101

```
68 Если (bPreexisting)
70   Если (bGuarnteedToBeNew)
72     Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, should be 0x%x. This block is both preexisting and guaranteed to be new; which makes no sense.", int32(PoolInfo.Canary), int32(ShouldBe))
74   Если (ShouldBe == T::ECanary::Unassigned)
76     Если (PoolInfo.Canary != T::ECanary::Assigned)
78       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, will be 0x%x because this block should be preexisting and in use.", int32(PoolInfo.Canary), int32(ShouldBe))
81   Иначе
81     Если (PoolInfo.Canary != ShouldBe)
83       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, should be 0x%x because this block should be preexisting.", int32(PoolInfo.Canary), int32(ShouldBe))
86 Иначе
88   Если (bGuarnteedToBeNew)
90     Если (PoolInfo.Canary != T::ECanary::Unassigned)
92       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, will be 0x%x. This block is guaranteed to be new yet is it already assigned.", int32(PoolInfo.Canary), int32(ShouldBe))
95   Иначе
95     Если (PoolInfo.Canary != ShouldBe && PoolInfo.Canary != T::ECanary::Unassigned)
97       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, will be 0x%x does not have an expected value.", int32(PoolInfo.Canary), int32(ShouldBe))
100 Записывает в PoolInfo.Canary значение ShouldBe
```

<a id="sym-1193308"></a>

## FFreeBlock::FFreeBlock

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 111 · function

```
FFreeBlock::FFreeBlock(uint32 InBlockSize,uint32 InBinSize,uint8 InPoolIndex)
```

Границы Ctags · строки 111–119

```
117 Вызывает check(InPoolIndex < MAX_uint8 && (InBinSize >> UE_MBC_BIN_SIZE_SHIFT) <= MAX_uint16)
118 Записывает в NumFreeBins значение InBlockSize / InBinSize
```

<a id="sym-1193309"></a>

## FFreeBlock::GetNumFreeBins

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 121 · function

```
uint32 FFreeBlock::GetNumFreeBins() const
```

AST · строки 121–124

```
123 Возвращает NumFreeBins
```

<a id="sym-1193310"></a>

## FFreeBlock::IsCanaryOk

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 126 · function

```
bool FFreeBlock::IsCanaryOk() const
```

Результат определяет оператор == для левого операнда Canary и правого операнда FFreeBlock::CANARY_VALUE.

AST · строки 126–129

```
128 Возвращает Canary == FFreeBlock::CANARY_VALUE
```

<a id="sym-1193311"></a>

## FFreeBlock::CanaryTest

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 131 · function

```
void FFreeBlock::CanaryTest() const
```

AST · строки 131–138

```
133 Если (!IsCanaryOk())
135   Вызывает CanaryFail()
```

<a id="sym-1193312"></a>

## FFreeBlock::CanaryFail

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 140 · function

```
void FFreeBlock::CanaryFail() const
```

AST · строки 140–143

```
142 Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned3 Attempt to realloc an unrecognized pointer %p   canary == 0x%x != 0x%x", (void*)this, (int32)Canary, (int32)CANARY_VALUE)
```

<a id="sym-1193313"></a>

## FFreeBlock::AllocateBin

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 145 · function

```
void * FFreeBlock::AllocateBin()
```

AST · строки 145–149

```
147 Операция — --NumFreeBins
148 Возвращает (uint8*)this + NumFreeBins * (uint32(BinSizeShifted) << UE_MBC_BIN_SIZE_SHIFT)
```

<a id="sym-1193314"></a>

## FMallocBinned3::FPoolInfoSmall::FPoolInfoSmall

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 179 · function

```
FMallocBinned3::FPoolInfoSmall::FPoolInfoSmall()
```

AST · строки 179–186

```
180 Инициализирует — : Canary(ECanary::Unassigned) , Taken(0) , NoFirstFreeIndex(1) , FirstFreeIndex(0)
185 Операция — static_assert(sizeof(FPoolInfoSmall) == 4, "Padding fail");
```

<a id="sym-1193315"></a>

## FMallocBinned3::FPoolInfoSmall::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 188 · function

```
void FMallocBinned3::FPoolInfoSmall::CheckCanary(ECanary ShouldBe) const
```

AST · строки 188–194

```
190 Если (Canary != ShouldBe)
192   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193316"></a>

## FMallocBinned3::FPoolInfoSmall::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 196 · function

```
void FMallocBinned3::FPoolInfoSmall::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

Передаёт управление SetCanaryInternal с аргументами *this, ShouldBe, bPreexisting, bGuarnteedToBeNew. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает SetCanaryInternal(*this, ShouldBe, bPreexisting, bGuarnteedToBeNew)
```

<a id="sym-1193317"></a>

## FMallocBinned3::FPoolInfoSmall::HasFreeBin

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 201 · function

```
bool FMallocBinned3::FPoolInfoSmall::HasFreeBin() const
```

AST · строки 201–205

```
203 Вызывает CheckCanary(ECanary::Assigned)
204 Возвращает !NoFirstFreeIndex
```

<a id="sym-1193318"></a>

## FMallocBinned3::FPoolInfoSmall::AllocateBin

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 207 · function

```
void * FMallocBinned3::FPoolInfoSmall::AllocateBin(uint8 * BlockPtr,uint32 BinSize)
```

AST · строки 207–230

```
209 Вызывает check(HasFreeBin())
210 Операция — ++Taken
211 Вызывает check(Taken != 0)
212 Объявляет — FFreeBlock* Free = (FFreeBlock*)(BlockPtr + BinSize * FirstFreeIndex);
213 Объявляет — void* Result = Free->AllocateBin();
214 Если (Free->GetNumFreeBins() == 0)
216   Если (Free->NextFreeBlockIndex == FFreeBlock::InvalidNextFreeBlock)
218     Записывает в FirstFreeIndex значение 0
219     Записывает в NoFirstFreeIndex значение 1
221   Иначе
223     Записывает в FirstFreeIndex значение Free->NextFreeBlockIndex
224     Вызывает check(uint32(FirstFreeIndex) == Free->NextFreeBlockIndex)
225     Вызывает check(((FFreeBlock*)(BlockPtr + BinSize * FirstFreeIndex))->GetNumFreeBins())
229 Возвращает Result
```

<a id="sym-1193319"></a>

## FMallocBinned3::FPoolInfo::FPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 233 · function

```
FMallocBinned3::FPoolInfo::FPoolInfo()
```

Границы Ctags · строки 233–239

```
238 Пустое тело функции.
```

<a id="sym-1193320"></a>

## FMallocBinned3::FPoolInfo::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 241 · function

```
void FMallocBinned3::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

Границы Ctags · строки 241–247

```
243 Если (Canary != ShouldBe)
245   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned3 Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193321"></a>

## FMallocBinned3::FPoolInfo::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 249 · function

```
void FMallocBinned3::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

Передаёт управление SetCanaryInternal с аргументами *this, ShouldBe, bPreexisting, bGuarnteedToBeNew. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 249–252

```
251 Вызывает SetCanaryInternal(*this, ShouldBe, bPreexisting, bGuarnteedToBeNew)
```

<a id="sym-1193322"></a>

## FMallocBinned3::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 254 · function

```
uint32 FMallocBinned3::FPoolInfo::GetOSRequestedBytes() const
```

Границы Ctags · строки 254–257

```
256 Возвращает AllocSize
```

<a id="sym-1193323"></a>

## FMallocBinned3::FPoolInfo::GetOsCommittedBytes

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 259 · function

```
uint32 FMallocBinned3::FPoolInfo::GetOsCommittedBytes() const
```

Границы Ctags · строки 259–262

```
261 Возвращает CommitSize
```

<a id="sym-1193324"></a>

## FMallocBinned3::FPoolInfo::GetOsVMPages

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 264 · function

```
uint32 FMallocBinned3::FPoolInfo::GetOsVMPages() const
```

Границы Ctags · строки 264–268

```
266 Вызывает CheckCanary(ECanary::Assigned)
267 Возвращает VMSizeDivVirtualSizeAlignment
```

<a id="sym-1193325"></a>

## FMallocBinned3::FPoolInfo::SetOSAllocationSize

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 270 · function

```
void FMallocBinned3::FPoolInfo::SetOSAllocationSize(uint32 InRequestedBytes)
```

Границы Ctags · строки 270–275

```
272 Вызывает CheckCanary(ECanary::Assigned)
273 Записывает в AllocSize значение InRequestedBytes
274 Вызывает check(AllocSize > 0 && CommitSize >= AllocSize && VMSizeDivVirtualSizeAlignment * FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment() >= CommitSize)
```

<a id="sym-1193326"></a>

## FMallocBinned3::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 277 · function

```
void FMallocBinned3::FPoolInfo::SetOSAllocationSizes(uint32 InRequestedBytes,UPTRINT InCommittedBytes,uint32 InVMSizeDivVirtualSizeAlignment)
```

Границы Ctags · строки 277–284

```
279 Вызывает CheckCanary(ECanary::Assigned)
280 Записывает в AllocSize значение InRequestedBytes
281 Записывает в CommitSize значение InCommittedBytes
282 Записывает в VMSizeDivVirtualSizeAlignment значение InVMSizeDivVirtualSizeAlignment
283 Вызывает check(AllocSize > 0 && CommitSize >= AllocSize && VMSizeDivVirtualSizeAlignment * FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment() >= CommitSize)
```

<a id="sym-1193327"></a>

## FMallocBinned3::Private::GetOrCreatePoolInfoSmall

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 291 · function

```
FPoolInfoSmall * FMallocBinned3::Private::GetOrCreatePoolInfoSmall(FMallocBinned3 & Allocator,uint32 InPoolIndex,uint32 BlockIndex)
```

AST · строки 291–315

```
293 Объявляет — const uint32 InfosPerPage = Allocator.SmallPoolInfosPerPlatformPage;
294 Объявляет — const uint32 InfoOuterIndex = BlockIndex / InfosPerPage;
295 Объявляет — const uint32 InfoInnerIndex = BlockIndex % InfosPerPage;
296 Объявляет — FPoolInfoSmall*& InfoBlock = Allocator.SmallPoolTables[InPoolIndex].PoolInfos[InfoOuterIndex];
297 Если (!InfoBlock)
299   Записывает в InfoBlock значение (FPoolInfoSmall*)Allocator.AllocateMetaDataMemory(Allocator.OsAllocationGranularity)
300   Вызывает UE_MBC_UPDATE_STATS(PoolInfoMemory += Allocator.OsAllocationGranularity)
302   Вызывает DefaultConstructItems<FPoolInfoSmall>((void*)InfoBlock, InfosPerPage)
305 Объявляет — FPoolInfoSmall* Result = &InfoBlock[InfoInnerIndex];
307 Объявляет — bool bGuaranteedToBeNew = false;
308 Если (BlockIndex >= Allocator.SmallPoolTables[InPoolIndex].NumEverUsedBlocks)
310   Записывает в bGuaranteedToBeNew значение true
311   Записывает в Allocator.SmallPoolTables[InPoolIndex].NumEverUsedBlocks значение BlockIndex + 1
313 Вызывает Result->SetCanary(FPoolInfoSmall::ECanary::Assigned, false, bGuaranteedToBeNew)
314 Возвращает Result
```

<a id="sym-1193328"></a>

## FMallocBinned3::Private::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 319 · function

```
void FMallocBinned3::Private::FreeBundles(FMallocBinned3 & Allocator,FBundleNode * BundlesToRecycle,uint32 InPoolIndex)
```

AST · строки 319–386

```
321 Объявляет — FPoolTable& Table = Allocator.SmallPoolTables[InPoolIndex];
322 Объявляет — UE::TUniqueLock Lock(Table.Mutex);
324 Объявляет — FBundleNode* Node = BundlesToRecycle;
325 Тело цикла — do
327   Объявляет — FBundleNode* NextNode = Node->GetNextNodeInCurrentBundle();
329   Объявляет — uint32 OutBlockIndex;
330   Объявляет — const uint32 BinSize = Allocator.SmallPoolTables[InPoolIndex].BinSize;
331   Объявляет — void* BaseBlockPtr = Allocator.BlockPointerFromContainedPtr(Node, Allocator.SmallPoolTables[InPoolIndex].NumMemoryPagesPerBlock, OutBlockIndex);
332   Объявляет — const uint32 BinIndexWithinBlock = (((uint8*)Node) - ((uint8*)BaseBlockPtr)) / BinSize;
334   Объявляет — FPoolInfoSmall* NodePoolBlock = Allocator.SmallPoolTables[InPoolIndex].PoolInfos[OutBlockIndex / Allocator.SmallPoolInfosPerPlatformPage];
335   Если (!NodePoolBlock)
337     Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned3 Attempt to free an unrecognized small block %p", Node)
339   Объявляет — FPoolInfoSmall* NodePool = &NodePoolBlock[OutBlockIndex % Allocator.SmallPoolInfosPerPlatformPage];
341   Вызывает NodePool->CheckCanary(FPoolInfoSmall::ECanary::Assigned)
343   Объявляет — const bool bWasExhaused = NodePool->NoFirstFreeIndex;
346   Объявляет — FFreeBlock* Free = (FFreeBlock*)Node;
347   Записывает в Free->NumFreeBins значение 1
348   Записывает в Free->NextFreeBlockIndex значение NodePool->NoFirstFreeIndex ? FFreeBlock::InvalidNextFreeBlock : NodePool->FirstFreeIndex
349   Записывает в Free->BinSizeShifted значение (BinSize >> UE_MBC_BIN_SIZE_SHIFT)
350   Записывает в Free->Canary значение FFreeBlock::CANARY_VALUE
351   Записывает в Free->PoolIndex значение InPoolIndex
352   Записывает в NodePool->FirstFreeIndex значение BinIndexWithinBlock
353   Записывает в NodePool->NoFirstFreeIndex значение 0
354   Вызывает check(uint32(NodePool->FirstFreeIndex) == BinIndexWithinBlock)
356   Вызывает UE_MBC_UPDATE_STATS(--Table.TotalUsedBins)
359   Вызывает check(NodePool->Taken >= 1)
360   Если (--NodePool->Taken == 0)
362     Вызывает NodePool->SetCanary(FPoolInfoSmall::ECanary::Unassigned, true, false)
363     Вызывает Table.BlocksAllocatedBits.FreeBit(OutBlockIndex)
365     Если (!bWasExhaused)
367       Вызывает Table.BlocksExhaustedBits.AllocBit(OutBlockIndex)
370     Объявляет — const uint64 BlockSize = Allocator.SmallPoolTables[InPoolIndex].BlockSize;
371     Вызывает Allocator.Decommit(InPoolIndex, BaseBlockPtr, BlockSize)
373     Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
374       Обновляет Table.TotalAllocatedBins операцией -= с BlockSize / BinSize
375       Обновляет Table.TotalAllocatedMem операцией -= с BlockSize
376       Вызывает AllocatedOSSmallPoolMemory.fetch_sub(BlockSize, std::memory_order_relaxed)
379   Иначе
379     Если (bWasExhaused)
381       Вызывает Table.BlocksExhaustedBits.FreeBit(OutBlockIndex)
384   Записывает в Node значение NextNode
325 Условие продолжения — (Node)
```

<a id="sym-1193329"></a>

## FMallocBinned3::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 391 · function

```
void FMallocBinned3::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

Передаёт управление Private::FreeBundles с аргументами *this, Bundles, PoolIndex. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает Private::FreeBundles(*this, Bundles, PoolIndex)
```

<a id="sym-1193330"></a>

## FMallocBinned3::PushNewPoolToFront

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 396 · function

```
FMallocBinned3::FPoolInfoSmall * FMallocBinned3::PushNewPoolToFront(FMallocBinned3::FPoolTable & Table,uint32 InBinSize,uint32 InPoolIndex,uint32 & OutBlockIndex)
```

AST · строки 396–431

```
399 Объявляет — const uint32 BlockIndex = Table.BlocksAllocatedBits.AllocBit();
400 Если (BlockIndex == MAX_uint32)
402   Возвращает nullptr
404 Объявляет — uint8* FreePtr = BlockPointerFromIndecies(InPoolIndex, BlockIndex, Table.BlockSize);
406 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
407 Вызывает Commit(InPoolIndex, FreePtr, Table.BlockSize)
408 Объявляет — const uint64 EndOffset = UPTRINT(FreePtr + Table.BlockSize) - UPTRINT(PoolBasePtr(InPoolIndex));
409 Если (EndOffset > Table.UnusedAreaOffsetLow)
411   Записывает в Table.UnusedAreaOffsetLow значение EndOffset
413 Объявляет — FFreeBlock* Free = new ((void*)FreePtr) FFreeBlock(Table.BlockSize, InBinSize, InPoolIndex);
414 Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
415   Вызывает AllocatedOSSmallPoolMemory.fetch_add((int64)Table.BlockSize, std::memory_order_relaxed)
416   Обновляет Table.TotalAllocatedBins операцией += с Free->NumFreeBins
417   Обновляет Table.TotalAllocatedMem операцией += с Table.BlockSize
419 Вызывает check(IsAligned(Free, OsAllocationGranularity))
421 Объявляет — FPoolInfoSmall* Result = Private::GetOrCreatePoolInfoSmall(*this, InPoolIndex, BlockIndex);
422 Вызывает Result->CheckCanary(FPoolInfoSmall::ECanary::Assigned)
423 Записывает в Result->Taken значение 0
424 Записывает в Result->FirstFreeIndex значение 0
425 Записывает в Result->NoFirstFreeIndex значение 0
426 Вызывает Table.BlocksExhaustedBits.FreeBit(BlockIndex)
428 Записывает в OutBlockIndex значение BlockIndex
430 Возвращает Result
```

<a id="sym-1193331"></a>

## FMallocBinned3::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 433 · function

```
FMallocBinned3::FPoolInfoSmall * FMallocBinned3::GetFrontPool(FPoolTable & Table,uint32 InPoolIndex,uint32 & OutBlockIndex)
```

AST · строки 433–441

```
435 Записывает в OutBlockIndex значение Table.BlocksExhaustedBits.NextAllocBit()
436 Если (OutBlockIndex == MAX_uint32)
438   Возвращает nullptr
440 Возвращает Private::GetOrCreatePoolInfoSmall(*this, InPoolIndex, OutBlockIndex)
```

<a id="sym-1193332"></a>

## FMallocBinned3::FMallocBinned3

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 443 · function

```
FMallocBinned3::FMallocBinned3(const FPlatformMemory::FPlatformVirtualMemoryBlock * ExternalMemoryBlock)
```

AST · строки 443–549

```
445 Объявляет — static bool bOnce = false;
446 Вызывает check(!bOnce)
447 Записывает в bOnce значение true
449 Записывает в OsAllocationGranularity значение FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
450 Вызывает checkf(FMath::IsPowerOfTwo(OsAllocationGranularity), TEXT("OS page size must be a power of two"))
454 Записывает в Binned3BaseVMBlock значение ExternalMemoryBlock ? *ExternalMemoryBlock : FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(UE_MB3_SMALL_POOL_COUNT * UE_MB3_MAX_MEMORY_PER_POOL_SIZE, OsAllocationGranularity)
455 Вызывает check(Binned3BaseVMBlock.GetActualSize() >= UE_MB3_SMALL_POOL_COUNT * UE_MB3_MAX_MEMORY_PER_POOL_SIZE)
456 Записывает в Binned3BaseVMPtr значение (uint8*)Binned3BaseVMBlock.GetVirtualPointer()
457 Вызывает check(IsAligned(Binned3BaseVMPtr, OsAllocationGranularity))
458 Вызывает verify(Binned3BaseVMPtr)
460 Объявляет — FGenericPlatformMemoryConstants Constants = FPlatformMemory::GetConstants();
461 Если (Constants.AddressStart == (uint64)Binned3BaseVMPtr)
463   Обновляет Constants.AddressStart операцией += с Align(UE_MB3_SMALL_POOL_COUNT * UE_MB3_MAX_MEMORY_PER_POOL_SIZE, OsAllocationGranularity)
467 Записывает в NumPoolsPerPage значение OsAllocationGranularity / sizeof(FPoolInfo)
468 Вызывает check(OsAllocationGranularity % sizeof(FPoolInfo) == 0)
469 Вызывает PtrToPoolMapping.Init(OsAllocationGranularity, NumPoolsPerPage, Constants.AddressStart, Constants.AddressLimit)
471 Вызывает checkf(Constants.AddressLimit > OsAllocationGranularity, TEXT("OS address limit must be greater than the page size"))
472 Операция — static_assert(UE_MB3_SMALL_POOL_COUNT <= 256, "Small bins size array size must fit in a byte");
473 Операция — static_assert(sizeof(FFreeBlock) <= UE_MBC_MIN_BIN_SIZE, "Free block struct must be small enough to fit into the smallest bin");
476 Объявляет — FSizeTableEntry SizeTable[UE_MB3_SMALL_POOL_COUNT];
478 Вызывает verify(FSizeTableEntry::FillSizeTable(OsAllocationGranularity, SizeTable, UE_MB3_BASE_PAGE_SIZE, UE_MB3_MAX_SMALL_POOL_SIZE, UE_MB3_BASE_PAGE_SIZE) == UE_MB3_SMALL_POOL_COUNT)
479 Вызывает checkf(SizeTable[UE_MB3_SMALL_POOL_COUNT - 1].BinSize == UE_MB3_MAX_SMALL_POOL_SIZE, TEXT("UE_MB3_MAX_SMALL_POOL_SIZE must be equal to the largest bin size"))
480 Вызывает checkf(sizeof(FFreeBlock) <= SizeTable[0].BinSize, TEXT("Pool header must be able to fit into the smallest bin"))
482 Записывает в SmallPoolInfosPerPlatformPage значение OsAllocationGranularity / sizeof(FPoolInfoSmall)
484 Объявляет — uint32 RequiredMetaMem = 0;
485 Цикл — for (uint32 Index = 0; Index < UE_MB3_SMALL_POOL_COUNT; ++Index)
487   Вызывает checkf(Index == 0 || SizeTable[Index - 1].BinSize < SizeTable[Index].BinSize, TEXT("Small bin sizes must be strictly increasing"))
489   Записывает в SmallPoolTables[Index].BinSize значение SizeTable[Index].BinSize
490   Записывает в SmallPoolTables[Index].NumMemoryPagesPerBlock значение SizeTable[Index].NumMemoryPagesPerBlock
491   Записывает в SmallPoolTables[Index].BlockSize значение SizeTable[Index].NumMemoryPagesPerBlock * OsAllocationGranularity
493   Записывает в SmallBinSizesShifted[Index + 1] значение (SizeTable[Index].BinSize >> UE_MBC_BIN_SIZE_SHIFT)
495   Объявляет — const int64 TotalNumberOfBlocks = UE_MB3_MAX_MEMORY_PER_POOL_SIZE / SmallPoolTables[Index].BlockSize;
496   Объявляет — const uint32 Size = Align(sizeof(FPoolInfoSmall**) * (TotalNumberOfBlocks + SmallPoolInfosPerPlatformPage - 1) / SmallPoolInfosPerPlatformPage, PLATFORM_CACHE_LINE_SIZE);
497   Обновляет RequiredMetaMem операцией += с Size
499   Объявляет — const int64 AllocationSize = Align(FBitTree::GetMemoryRequirements(TotalNumberOfBlocks), PLATFORM_CACHE_LINE_SIZE);
500   Обновляет RequiredMetaMem операцией += с AllocationSize * 2
502   Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
503     Обновляет PoolInfoMemory операцией += с Size
504     Обновляет Binned3FreeBitsMemory операцией += с AllocationSize * 2
508 Записывает в RequiredMetaMem значение Align(RequiredMetaMem, OsAllocationGranularity)
509 Объявляет — uint8* MetaMem = (uint8*)AllocateMetaDataMemory(RequiredMetaMem);
510 Объявляет — const uint8* MetaMemEnd = MetaMem + RequiredMetaMem;
511 Вызывает FMemory::Memzero(MetaMem, RequiredMetaMem)
513 Цикл — for (uint32 Index = 0; Index < UE_MB3_SMALL_POOL_COUNT; ++Index)
515   Объявляет — const int64 TotalNumberOfBlocks = UE_MB3_MAX_MEMORY_PER_POOL_SIZE / SmallPoolTables[Index].BlockSize;
516   Объявляет — const uint32 Size = Align(sizeof(FPoolInfoSmall**) * (TotalNumberOfBlocks + SmallPoolInfosPerPlatformPage - 1) / SmallPoolInfosPerPlatformPage, PLATFORM_CACHE_LINE_SIZE);
518   Записывает в SmallPoolTables[Index].PoolInfos значение (FPoolInfoSmall**)MetaMem
519   Обновляет MetaMem операцией += с Size
521   Объявляет — const int64 AllocationSize = Align(FBitTree::GetMemoryRequirements(TotalNumberOfBlocks), PLATFORM_CACHE_LINE_SIZE);
522   Вызывает SmallPoolTables[Index].BlocksAllocatedBits.FBitTreeInit(TotalNumberOfBlocks, MetaMem, AllocationSize, false)
523   Обновляет MetaMem операцией += с AllocationSize
525   Вызывает SmallPoolTables[Index].BlocksExhaustedBits.FBitTreeInit(TotalNumberOfBlocks, MetaMem, AllocationSize, true)
526   Обновляет MetaMem операцией += с AllocationSize
528 Вызывает check(MetaMem <= MetaMemEnd)
531 Объявляет — uint8* IndexEntry = MemSizeToPoolIndex;
532 Объявляет — uint32 PoolIndex = 0;
533 Цикл — for (uint32 Index = 0; Index != SIZE_TO_POOL_INDEX_NUM; ++Index)
535   Объявляет — const uint32 BinSize = Index << UE_MBC_BIN_SIZE_SHIFT;
536   Цикл с условием — while (SizeTable[PoolIndex].BinSize < BinSize)
538     Операция — ++PoolIndex
539     Вызывает check(PoolIndex != UE_MB3_SMALL_POOL_COUNT)
541   Вызывает check(PoolIndex < 256)
542   Записывает в *IndexEntry++ значение uint8(PoolIndex)
545 Вызывает AllocateHashBuckets()
547 Записывает в MallocBinned3 значение this
548 Записывает в GFixedMallocLocationPtr значение (FMalloc**)(&MallocBinned3)
```

<a id="sym-1193333"></a>

## FMallocBinned3::~FMallocBinned3

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 551 · function

```
FMallocBinned3::~FMallocBinned3()
```

AST · строки 551–553

```
552 Пустое тело функции.
```

<a id="sym-1193334"></a>

## FMallocBinned3::Commit

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 555 · function

```
void FMallocBinned3::Commit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

AST · строки 555–560

```
557 Вызывает UE_MBC_UPDATE_STATS(Binned3Commits++)
558 Вызывает Binned3BaseVMBlock.CommitByPtr(Ptr, Size)
559 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
```

<a id="sym-1193335"></a>

## FMallocBinned3::Decommit

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 562 · function

```
void FMallocBinned3::Decommit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

AST · строки 562–567

```
564 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
565 Вызывает UE_MBC_UPDATE_STATS(Binned3Decommits++)
566 Вызывает Binned3BaseVMBlock.DecommitByPtr(Ptr, Size)
```

<a id="sym-1193336"></a>

## FMallocBinned3::AllocateMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 569 · function

```
void * FMallocBinned3::AllocateMetaDataMemory(SIZE_T Size)
```

AST · строки 569–578

```
571 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
572 Объявляет — const size_t VirtualAlignedSize = Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment());
573 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(VirtualAlignedSize);
574 Объявляет — const size_t CommitAlignedSize = Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment());
575 Вызывает Block.Commit(0, CommitAlignedSize)
576 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Block.GetVirtualPointer(), CommitAlignedSize))
577 Возвращает Block.GetVirtualPointer()
```

<a id="sym-1193337"></a>

## FMallocBinned3::FreeMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 580 · function

```
void FMallocBinned3::FreeMetaDataMemory(void * Ptr,SIZE_T InSize)
```

AST · строки 580–590

```
582 Если (Ptr)
584   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
586   Записывает в InSize значение Align(InSize, FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment())
587   Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block(Ptr, InSize / FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment());
588   Вызывает Block.FreeVirtual()
```

<a id="sym-1193338"></a>

## FMallocBinned3::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 592 · function

```
bool FMallocBinned3::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 592–595

```
594 Возвращает true
```

<a id="sym-1193339"></a>

## FMallocBinned3::Malloc

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 597 · function

```
void * FMallocBinned3::Malloc(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 597–766

```
603 Объявляет — bool UsePools = (Size <= UE_MB3_MAX_SMALL_POOL_SIZE);
605 Вызывает check(FMath::IsPowerOfTwo(Alignment))
607 Если (UNLIKELY(UsePools && (Alignment > UE_MBC_STANDARD_ALIGNMENT)))
612   Записывает в UsePools значение PromoteToLargerBin(Size, Alignment, *this)
615 Если (UsePools)
617   Объявляет — const uint32 PoolIndex = BoundSizeToPoolIndex(Size, MemSizeToPoolIndex);
618   Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
619   Если (Lists)
621     Если (Lists->ObtainRecycledPartial(PoolIndex, Private::GGlobalRecycler))
623       Если (void* Result = Lists->Malloc(PoolIndex))
625         Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
626           Вызывает SmallPoolTables[PoolIndex].HeadEndAlloc(Size)
627           Объявляет — const uint32 BinSize = SmallPoolTables[PoolIndex].BinSize;
628           Обновляет Lists->AllocatedMemory операцией += с BinSize
630         Возвращает Result
635   Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_MallocExternalSmall)
638   Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
640   Объявляет — UE::TUniqueLock Lock(Table.Mutex);
642   Объявляет — uint32 BlockIndex = MAX_uint32;
643   Объявляет — FPoolInfoSmall* Pool = GetFrontPool(Table, PoolIndex, BlockIndex);
644   Если (!Pool)
646     Записывает в Pool значение PushNewPoolToFront(Table, Table.BinSize, PoolIndex, BlockIndex)
649     Если (!Pool)
651       Если ((PoolIndex + 1) < UE_MB3_SMALL_POOL_COUNT)
653         Возвращает FMallocBinned3::Malloc(SmallPoolTables[PoolIndex + 1].BinSize, Alignment)
655       Иначе
657         Возвращает FMallocBinned3::Malloc(UE_MB3_MAX_SMALL_POOL_SIZE + 1, Alignment)
662   Объявляет — uint8* BlockPtr = BlockPointerFromIndecies(PoolIndex, BlockIndex, Table.BlockSize);
664   Объявляет — void* Result = Pool->AllocateBin(BlockPtr, Table.BinSize);
665   Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
666     Операция — ++Table.TotalUsedBins
667     Вызывает Table.HeadEndAlloc(Size)
668     Вызывает AllocatedSmallPoolMemory.fetch_add(Table.BinSize, std::memory_order_relaxed)
671   Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
672     Вызывает TrackBinAllocation(Table.BinSize, Table.TotalAllocatedMem)
675   Если (GMallocBinnedAllocExtra)
677     Если (Lists)
680       Цикл — for (int32 Index = 0; Index < GMallocBinnedAllocExtra && Pool->HasFreeBin(); Index++)
682         Если (!Lists->Free(Result, PoolIndex, Table.BinSize))
684           Выходит из ближайшего цикла или switch — break;
686         Записывает в Result значение Pool->AllocateBin(BlockPtr, Table.BinSize)
687         Вызывает UE_MBC_UPDATE_STATS(++Table.TotalUsedBins)
691   Если (!Pool->HasFreeBin())
693     Вызывает Table.BlocksExhaustedBits.AllocBit(BlockIndex)
696   Возвращает Result
698 Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
701 Объявляет — const uint64 AlignedSize = Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment());
703 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
705 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_MallocExternalLarge)
707 Вызывает LogLargeAllocation(AlignedSize)
709 Ветка препроцессора — #if UE_MB3_TIME_LARGE_BLOCKS
710   Объявляет — const double StartTime = FPlatformTime::Seconds();
713 Объявляет — void* Result;
715 Объявляет — size_t VMPages;
717 Ветка препроцессора — #if UE_MB3_USE_CACHED_PAGE_ALLOCATOR_FOR_LARGE_ALLOCS
718   Если (LargeAllocsCacheEnabledState.load(std::memory_order_relaxed) == EMB3CacheState::Enabled)
720     Записывает в VMPages значение AlignedSize / FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
722     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
723     Записывает в Result значение GetCachedOSPageAllocator().Allocate(AlignedSize)
725   Фрагмент с неоднозначным синтаксисом — else
728 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(AlignedSize, Alignment);
729 Вызывает Block.Commit(0, AlignedSize)
730 Записывает в Result значение Block.GetVirtualPointer()
731 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Result, AlignedSize))
732 Записывает в VMPages значение Block.GetActualSizeInPages()
735 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
736 Если (!Result)
738   Вызывает OutOfMemory(AlignedSize)
742 Объявляет — FPoolInfo* Pool = Internal::GetOrCreatePoolInfo(*this, Result, FPoolInfo::ECanary::Assigned);
743 Вызывает check(Size > 0 && Size <= AlignedSize && AlignedSize >= FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment())
744 Вызывает Pool->SetOSAllocationSizes(Size, AlignedSize, VMPages)
747 Ветка препроцессора — #if UE_MB3_TIME_LARGE_BLOCKS
748   Объявляет — const double Add = FPlatformTime::Seconds() - StartTime;
749   Объявляет — double Old;
750   Тело цикла — do
752     Записывает в Old значение MemoryRangeReserveTotalTime.Load()
750   Условие продолжения — (!MemoryRangeReserveTotalTime.CompareExchange(Old, Old + Add))
754   Операция — MemoryRangeReserveTotalCount++
757 Вызывает UE_CLOGF(!IsAligned(Result, Alignment) ,LogMemory, Fatal, "FMallocBinned3 alignment was too large for OS. Alignment=%d Ptr=%p", Alignment, Result)
758 Вызывает check(IsOSAllocation(Result))
760 Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
761   Вызывает AllocatedLargePoolMemory.fetch_add(Size, std::memory_order_relaxed)
762   Вызывает AllocatedLargePoolMemoryWAlignment.fetch_add(AlignedSize, std::memory_order_relaxed)
765 Возвращает Result
```

<a id="sym-1193340"></a>

## FMallocBinned3::MallocNoTLS

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 768 · function

```
void * FMallocBinned3::MallocNoTLS(SIZE_T Size,uint32 Alignment)
```

AST · строки 768–835

```
770 Объявляет — bool UsePools = (Size <= UE_MB3_MAX_SMALL_POOL_SIZE);
772 Вызывает check(FMath::IsPowerOfTwo(Alignment))
774 Если (UNLIKELY(UsePools && (Alignment > UE_MBC_STANDARD_ALIGNMENT)))
779   Записывает в UsePools значение PromoteToLargerBin(Size, Alignment, *this)
782 Если (UsePools)
784   Объявляет — const uint32 PoolIndex = BoundSizeToPoolIndex(Size, MemSizeToPoolIndex);
786   Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_MallocExternalSmall)
789   Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
791   Объявляет — UE::TUniqueLock Lock(Table.Mutex);
793   Объявляет — uint32 BlockIndex = MAX_uint32;
794   Объявляет — FPoolInfoSmall* Pool = GetFrontPool(Table, PoolIndex, BlockIndex);
795   Если (!Pool)
797     Записывает в Pool значение PushNewPoolToFront(Table, Table.BinSize, PoolIndex, BlockIndex)
800     Если (!Pool)
802       Если ((PoolIndex + 1) < UE_MB3_SMALL_POOL_COUNT)
804         Возвращает FMallocBinned3::Malloc(SmallPoolTables[PoolIndex + 1].BinSize, Alignment)
806       Иначе
808         Возвращает FMallocBinned3::Malloc(UE_MB3_MAX_SMALL_POOL_SIZE + 1, Alignment)
813   Объявляет — uint8* BlockPtr = BlockPointerFromIndecies(PoolIndex, BlockIndex, Table.BlockSize);
815   Объявляет — void* Result = Pool->AllocateBin(BlockPtr, Table.BinSize);
816   Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
817     Операция — ++Table.TotalUsedBins
818     Вызывает Table.HeadEndAlloc(Size)
819     Вызывает AllocatedSmallPoolMemory.fetch_add(Table.BinSize, std::memory_order_relaxed)
822   Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
823     Вызывает TrackBinAllocation(Table.BinSize, Table.TotalAllocatedMem)
826   Если (!Pool->HasFreeBin())
828     Вызывает Table.BlocksExhaustedBits.AllocBit(BlockIndex)
831   Возвращает Result
834 Возвращает Malloc(Size, Alignment)
```

<a id="sym-1193341"></a>

## FMallocBinned3::Realloc

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 837 · function

```
void * FMallocBinned3::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 837–908

```
839 Объявляет — const uint64 PoolIndex = PoolIndexFromPtr(Ptr);
840 Если (NewSize == 0)
842   Вызывает FMallocBinned3::FreeExternal(Ptr, PoolIndex)
843   Возвращает nullptr
846 Вызывает check(FMath::IsPowerOfTwo(Alignment))
847 Вызывает check(Alignment <= OsAllocationGranularity)
849 Если (PoolIndex < UE_MB3_SMALL_POOL_COUNT)
851   Вызывает check(Ptr)
852   Объявляет — const uint32 BinSize = PoolIndexToBinSize(PoolIndex);
853   Если ( ((NewSize <= BinSize) & (IsAligned(BinSize, Alignment))) && // one branch, not two (PoolIndex == 0 || NewSize > PoolIndexToBinSize(PoolIndex - 1)))
857     Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
858       Вызывает SmallPoolTables[PoolIndex].HeadEndAlloc(NewSize)
859       Вызывает SmallPoolTables[PoolIndex].HeadEndFree()
861     Возвращает Ptr
865   Объявляет — void* Result = FMallocBinned3::Malloc(NewSize, Alignment);
866   Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min<SIZE_T>(NewSize, BinSize))
867   Вызывает FMallocBinned3::FreeExternal(Ptr, PoolIndex)
868   Возвращает Result
870 Если (!Ptr)
872   Объявляет — void* Result = FMallocBinned3::Malloc(NewSize, Alignment);
873   Возвращает Result
876 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_ReallocExternal)
878 Вызывает ExternalAllocMutex.Lock()
881 Объявляет — FPoolInfo* Pool = Internal::FindPoolInfo(*this, Ptr);
882 Если (!Pool)
884   Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned3 Attempt to realloc an unrecognized pointer %p", Ptr)
886 Объявляет — const uint32 PoolOsBytes = Pool->GetOsCommittedBytes();
887 Объявляет — const uint32 PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
888 Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned3::ReallocExternal %u %u"), PoolOSRequestedBytes, PoolOsBytes)
889 Если (NewSize > PoolOsBytes || // can't fit in the old block (NewSize <= UE_MB3_MAX_SMALL_POOL_SIZE && Alignment <= UE_MBC_STANDARD_ALIGNMENT) || // can switch to the small bin allocator Align(NewSize, OsAllocationGranularity) < PoolOsBytes)
893   Вызывает ExternalAllocMutex.Unlock()
895   Объявляет — void* Result = FMallocBinned3::Malloc(NewSize, Alignment);
896   Объявляет — SIZE_T CopySize = FMath::Min<SIZE_T>(NewSize, PoolOSRequestedBytes);
897   Вызывает FMemory::Memcpy(Result, Ptr, CopySize)
898   Вызывает FMallocBinned3::FreeExternal(Ptr, PoolIndex)
899   Возвращает Result
902 Вызывает UE_MBC_UPDATE_STATS(AllocatedLargePoolMemory.fetch_add((int64)NewSize - (int64)PoolOSRequestedBytes, std::memory_order_relaxed))
905 Вызывает Pool->SetOSAllocationSize(NewSize)
906 Вызывает ExternalAllocMutex.Unlock()
907 Возвращает Ptr
```

<a id="sym-1193342"></a>

## FMallocBinned3::FreeExternal

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 910 · function

```
void FMallocBinned3::FreeExternal(void * Ptr,uint64 PoolIndex)
```

AST с фрагментами · строки 910–1003

```
912 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_FreeExternal)
914 Если (PoolIndex < UE_MB3_SMALL_POOL_COUNT)
916   Вызывает check(Ptr)
917   Объявляет — const uint32 BinSize = PoolIndexToBinSize(PoolIndex);
919   Объявляет — FBundleNode* BundlesToRecycle = nullptr;
920   Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
921   Если (Lists)
923     Записывает в BundlesToRecycle значение Lists->RecycleFullBundle(PoolIndex, Private::GGlobalRecycler)
924     Объявляет — const bool bPushed = Lists->Free(Ptr, PoolIndex, BinSize);
925     Вызывает check(bPushed)
926     Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
927       Вызывает SmallPoolTables[PoolIndex].HeadEndFree()
928       Обновляет Lists->AllocatedMemory операцией -= с BinSize
931   Иначе
933     Записывает в BundlesToRecycle значение (FBundleNode*)Ptr
934     Вызывает BundlesToRecycle->SetNextNodeInCurrentBundle(nullptr)
936   Если (BundlesToRecycle)
938     Вызывает Private::FreeBundles(*this, BundlesToRecycle, PoolIndex)
939     Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
940       Если (!Lists)
942         Вызывает SmallPoolTables[PoolIndex].HeadEndFree()
944         Вызывает AllocatedSmallPoolMemory.fetch_sub((int64)BinSize, std::memory_order_relaxed)
949 Иначе
949   Если (Ptr)
951     Объявляет — FPoolInfo* Pool;
953     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
955     Записывает в Pool значение Internal::FindPoolInfo(*this, Ptr)
958     Если (!Pool)
960       Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned3 Attempt to free an unrecognized pointer %p", Ptr)
962     Объявляет — const uint32 PoolOsBytes = Pool->GetOsCommittedBytes();
963     Объявляет — const uint32 PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
964     Объявляет — const uint32 VMPages = Pool->GetOsVMPages();
966     Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
967       Вызывает AllocatedLargePoolMemory.fetch_sub((int64)PoolOSRequestedBytes, std::memory_order_relaxed)
968       Вызывает AllocatedLargePoolMemoryWAlignment.fetch_sub((int64)PoolOsBytes, std::memory_order_relaxed)
971     Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned3::FreeExternal %u %u"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
972     Вызывает Pool->SetCanary(FPoolInfo::ECanary::Unassigned, true, false)
975     Ветка препроцессора — #if UE_MB3_TIME_LARGE_BLOCKS
976       Объявляет — const double StartTime = FPlatformTime::Seconds();
979     Ветка препроцессора — #if UE_MB3_USE_CACHED_PAGE_ALLOCATOR_FOR_LARGE_ALLOCS
980       Если (LargeAllocsCacheEnabledState.load(std::memory_order_relaxed) == EMB3CacheState::Enabled)
982         Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
983         Вызывает GetCachedOSPageAllocator().Free(Ptr, VMPages * FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment())
985       Фрагмент с неоднозначным синтаксисом — else
988     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
989     Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block(Ptr, VMPages);
990     Вызывает Block.FreeVirtual()
993     Ветка препроцессора — #if UE_MB3_TIME_LARGE_BLOCKS
994       Объявляет — const double Add = FPlatformTime::Seconds() - StartTime;
995       Объявляет — double Old;
996       Тело цикла — do
998         Записывает в Old значение MemoryRangeFreeTotalTime.Load()
996       Условие продолжения — (!MemoryRangeFreeTotalTime.CompareExchange(Old, Old + Add))
1000       Операция — MemoryRangeFreeTotalCount++
```

<a id="sym-1193343"></a>

## FMallocBinned3::FreeNoTLS

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1005 · function

```
void FMallocBinned3::FreeNoTLS(void * Ptr)
```

AST · строки 1005–1029

```
1007 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned3_FreeExternal)
1009 Объявляет — const uint64 PoolIndex = PoolIndexFromPtr(Ptr);
1010 Если (PoolIndex < UE_MB3_SMALL_POOL_COUNT)
1012   Вызывает check(Ptr)
1013   Объявляет — const uint32 BinSize = PoolIndexToBinSize(PoolIndex);
1015   Объявляет — FBundleNode* BundlesToRecycle = (FBundleNode*)Ptr;
1016   Вызывает BundlesToRecycle->SetNextNodeInCurrentBundle(nullptr)
1018   Вызывает Private::FreeBundles(*this, BundlesToRecycle, PoolIndex)
1019   Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
1020     Вызывает SmallPoolTables[PoolIndex].HeadEndFree()
1022     Вызывает AllocatedSmallPoolMemory.fetch_sub((int64)BinSize, std::memory_order_relaxed)
1025 Иначе
1025   Если (Ptr)
1027     Вызывает FreeExternal(Ptr, PoolIndex)
```

<a id="sym-1193344"></a>

## FMallocBinned3::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1031 · function

```
bool FMallocBinned3::ValidateHeap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1031–1036

```
1035 Возвращает true
```

<a id="sym-1193345"></a>

## FMallocBinned3::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1038 · function

```
const TCHAR * FMallocBinned3::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Binned3". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1040 Возвращает TEXT("Binned3")
```

<a id="sym-1193346"></a>

## FMallocBinned3::Trim

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1043 · function

```
void FMallocBinned3::Trim(bool bTrimThreadCaches)
```

AST · строки 1043–1060

```
1045 Если (GMallocBinnedPerThreadCaches && bTrimThreadCaches)
1048   Вызывает FMallocBinnedCommonUtils::Trim(*this)
1051 Ветка препроцессора — #if UE_MB3_USE_CACHED_PAGE_ALLOCATOR_FOR_LARGE_ALLOCS
1052   Если (LargeAllocsCacheEnabledState.load(std::memory_order_relaxed) == EMB3CacheState::Disabled)
1055     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
1056     Вызывает GetCachedOSPageAllocator().FreeAll()
1057     Вызывает LargeAllocsCacheEnabledState.store(EMB3CacheState::Trimmed, std::memory_order_relaxed)
```

<a id="sym-1193347"></a>

## FMallocBinned3::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1062 · function

```
void FMallocBinned3::FlushCurrentThreadCacheInternal(bool bNewEpochOnly)
```

Передаёт управление FMallocBinnedCommonUtils::FlushCurrentThreadCache с аргументами *this, bNewEpochOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1062–1065

```
1064 Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this, bNewEpochOnly)
```

<a id="sym-1193348"></a>

## FMallocBinned3::EnableLargeAllocsCache

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1067 · function

```
void FMallocBinned3::EnableLargeAllocsCache()
```

AST · строки 1067–1072

```
1069 Ветка препроцессора — #if UE_MB3_USE_CACHED_PAGE_ALLOCATOR_FOR_LARGE_ALLOCS
1070   Вызывает LargeAllocsCacheEnabledState.store(EMB3CacheState::Enabled, std::memory_order_relaxed)
```

<a id="sym-1193349"></a>

## FMallocBinned3::DisableLargeAllocsCache

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1074 · function

```
void FMallocBinned3::DisableLargeAllocsCache()
```

AST · строки 1074–1081

```
1076 Ветка препроцессора — #if UE_MB3_USE_CACHED_PAGE_ALLOCATOR_FOR_LARGE_ALLOCS
1077   Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
1078   Вызывает LargeAllocsCacheEnabledState.store(EMB3CacheState::Disabled, std::memory_order_relaxed)
1079   Вызывает GetCachedOSPageAllocator().FreeAll()
```

<a id="sym-1193350"></a>

## FMallocBinned3::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1083 · function

```
void FMallocBinned3::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 1083–1153

```
1085 Ветка препроцессора — #if UE_MB3_ALLOCATOR_STATS
1086   Объявляет — const int64 TotalAllocatedSmallPoolMemory = GetTotalAllocatedSmallPoolMemory();
1088   Вызывает Ar.Logf(TEXT("FMallocBinned3 Mem report"))
1089   Вызывает Ar.Logf(TEXT("Constants.BinnedAllocationGranularity = %d"), int32(OsAllocationGranularity))
1090   Вызывает Ar.Logf(TEXT("UE_MB3_MAX_SMALL_POOL_SIZE = %d"), int32(UE_MB3_MAX_SMALL_POOL_SIZE))
1091   Вызывает Ar.Logf(TEXT("UE_MB3_MAX_MEMORY_PER_POOL_SIZE = %llu"), uint64(UE_MB3_MAX_MEMORY_PER_POOL_SIZE))
1092   Вызывает Ar.Logf(TEXT("Small Pool Allocations: %fmb  (including bin size padding)"), ((double)TotalAllocatedSmallPoolMemory) / (1024.0f * 1024.0f))
1093   Вызывает Ar.Logf(TEXT("Small Pool OS Allocated: %fmb"), ((double)AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1094   Вызывает Ar.Logf(TEXT("Large Pool Requested Allocations: %fmb"), ((double)AllocatedLargePoolMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1095   Вызывает Ar.Logf(TEXT("Large Pool OS Allocated: %fmb"), ((double)AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1096   Вызывает Ar.Logf(TEXT("PoolInfo: %fmb"), ((double)PoolInfoMemory) / (1024.0f * 1024.0f))
1097   Вызывает Ar.Logf(TEXT("Hash: %fmb"), ((double)HashMemory) / (1024.0f * 1024.0f))
1098   Вызывает Ar.Logf(TEXT("Free Bits: %fmb"), ((double)Binned3FreeBitsMemory) / (1024.0f * 1024.0f))
1099   Вызывает Ar.Logf(TEXT("TLS: %fmb"), ((double)TLSMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
1100   Вызывает Ar.Logf(TEXT("Slab Commits: %llu"), Binned3Commits.Load())
1101   Вызывает Ar.Logf(TEXT("Slab Decommits: %llu"), Binned3Decommits.Load())
1102   Вызывает Ar.Logf(TEXT("Total allocated from OS: %fmb"), ((double) AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed) + AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed) + PoolInfoMemory + HashMemory + Binned3FreeBitsMemory + TLSMemory.load(std::memory_order_relaxed) ) / (1024.0f * 1024.0f))
1108   Ветка препроцессора — #if UE_MB3_TIME_LARGE_BLOCKS
1109     Вызывает Ar.Logf(TEXT("MemoryRangeReserve %d calls %6.3fs    %6.3fus / call"), MemoryRangeReserveTotalCount.Load(), float(MemoryRangeReserveTotalTime.Load()), float(MemoryRangeReserveTotalTime.Load()) * 1000000.0f / float(MemoryRangeReserveTotalCount.Load()))
1110     Вызывает Ar.Logf(TEXT("MemoryRangeFree    %d calls %6.3fs    %6.3fus / call"), MemoryRangeFreeTotalCount.Load(), float(MemoryRangeFreeTotalTime.Load()), float(MemoryRangeFreeTotalTime.Load()) * 1000000.0f / float(MemoryRangeFreeTotalCount.Load()))
1113   Цикл — for (int32 i = 0; i < UE_MB3_SMALL_POOL_COUNT; i++)
1115     Объявляет — const float Fragmentation = (SmallPoolTables[i].TotalAllocatedBins > 0) ? 1.0f - (float)SmallPoolTables[i].TotalUsedBins / (float)SmallPoolTables[i].TotalAllocatedBins : 0;
1116     Объявляет — const float TotalMem = (float)SmallPoolTables[i].TotalAllocatedMem / 1024.0f / 1024.0f;
1117     Вызывает Ar.Logf(TEXT("Bin %6d Fragmentation %d %%, Wasted Mem %.2f MB, Total Allocated Mem %.2f MB"), PoolIndexToBinSize(i), int(Fragmentation * 100.0f), TotalMem * Fragmentation, TotalMem)
1121   Ветка препроцессора — #if UE_M3_ALLOCATOR_PER_BIN_STATS
1122     Цикл — for (int32 PoolIndex = 0; PoolIndex < UE_MB3_SMALL_POOL_COUNT; PoolIndex++)
1124       Объявляет — const int64 VM = SmallPoolTables[PoolIndex].UnusedAreaOffsetLow;
1125       Объявляет — const uint32 CommittedBlocks = SmallPoolTables[PoolIndex].BlocksAllocatedBits.CountOnes(SmallPoolTables[PoolIndex].NumEverUsedBlocks);
1126       Объявляет — const uint32 PartialBlocks = SmallPoolTables[PoolIndex].NumEverUsedBlocks - SmallPoolTables[PoolIndex].BlocksExhaustedBits.CountOnes(SmallPoolTables[PoolIndex].NumEverUsedBlocks);
1127       Объявляет — const uint32 FullBlocks = CommittedBlocks - PartialBlocks;
1128       Объявляет — const int64 ComittedVM = VM - (SmallPoolTables[PoolIndex].NumEverUsedBlocks - CommittedBlocks) * SmallPoolTables[PoolIndex].BlockSize;
1130       Объявляет — const int64 AveSize = SmallPoolTables[PoolIndex].TotalAllocCount.load(std::memory_order_relaxed) ? SmallPoolTables[PoolIndex].TotalRequestedAllocSize.load(std::memory_order_relaxed) / SmallPoolTables[PoolIndex].TotalAllocCount.load(std::memory_order_relaxed) : 0;
1131       Объявляет — const int64 EstPadWaste = ((SmallPoolTables[PoolIndex].TotalAllocCount.load(std::memory_order_relaxed) - SmallPoolTables[PoolIndex].TotalFreeCount.load(std::memory_order_relaxed)) * (PoolIndexToBinSize(PoolIndex) - AveSize));
1133       Вызывает Ar.Logf(TEXT("Pool %2d   Size %6d   Allocs %8lld  Frees %8lld  AveAllocSize %6d  EstPadWaste %4dKB  UsedVM %3dMB  CommittedVM %3dMB  HighSlabs %6d  CommittedSlabs %6d  FullSlabs %6d  PartialSlabs  %6d"), PoolIndex, PoolIndexToBinSize(PoolIndex), SmallPoolTables[PoolIndex].TotalAllocCount.load(std::memory_order_relaxed), SmallPoolTables[PoolIndex].TotalFreeCount.load(std::memory_order_relaxed), AveSize, EstPadWaste / 1024, VM / (1024 * 1024), ComittedVM / (1024 * 1024), SmallPoolTables[PoolIndex].NumEverUsedBlocks, CommittedBlocks, FullBlocks, PartialBlocks )
1150   Ветка препроцессора — #else
1151     Вызывает Ar.Logf(TEXT("Allocator Stats for Binned3 are not in this build set UE_MB3_ALLOCATOR_STATS 1 in MallocBinned3.cpp"))
```

<a id="sym-1193351"></a>

## FMallocBinned3::UpdateStats

Source/Runtime/Core/Private/HAL/MallocBinned3.cpp, строка 1155 · function

```
void FMallocBinned3::UpdateStats()
```

Передаёт управление FMallocBinnedCommonUtils::UpdateStatsCommon с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1158

```
1157 Вызывает FMallocBinnedCommonUtils::UpdateStatsCommon(*this)
```

<a id="sym-1193352"></a>

## MB4IsSupportedSize

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 98 · function

```
bool MB4IsSupportedSize(SIZE_T Size)
```

AST · строки 98–103

```
100 Объявляет — bool bResult = IsAligned(Size, UE_MBC_MIN_SMALL_POOL_ALIGNMENT);
101 Записывает в bResult значение bResult && (Size >> UE_MBC_BIN_SIZE_SHIFT) <= SIZE_T(MAX_uint32)
102 Возвращает bResult
```

<a id="sym-1193353"></a>

## FMallocBinned4::FPoolInfo::FPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 105 · function

```
FMallocBinned4::FPoolInfo::FPoolInfo()
```

Границы Ctags · строки 105–113

```
112 Пустое тело функции.
```

<a id="sym-1193354"></a>

## FMallocBinned4::FPoolInfo::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 115 · function

```
void FMallocBinned4::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

Границы Ctags · строки 115–121

```
117 Если (Canary != ShouldBe)
119   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193355"></a>

## FMallocBinned4::FPoolInfo::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 123 · function

```
void FMallocBinned4::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuaranteedToBeNew)
```

Границы Ctags · строки 123–158

```
125 Если (bPreexisting)
127   Если (bGuaranteedToBeNew)
129     Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, should be 0x%x. This block is both preexisting and guaranteed to be new; which makes no sense.", int32(Canary), int32(ShouldBe))
131   Если (ShouldBe == ECanary::Unassigned)
133     Если (Canary != ECanary::FirstFreeBlockIsOSAllocSize && Canary != ECanary::FirstFreeBlockIsPtr)
135       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, will be 0x%x because this block should be preexisting and in use.", int32(Canary), int32(ShouldBe))
138   Иначе
138     Если (Canary != ShouldBe)
140       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, should be 0x%x because this block should be preexisting.", int32(Canary), int32(ShouldBe))
143 Иначе
145   Если (bGuaranteedToBeNew)
147     Если (Canary != ECanary::Unassigned)
149       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, will be 0x%x. This block is guaranteed to be new yet is it already assigned.", int32(Canary), int32(ShouldBe))
152   Иначе
152     Если (Canary != ShouldBe && Canary != ECanary::Unassigned)
154       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinned4 Corruption Canary was 0x%x, will be 0x%x does not have an expected value.", int32(Canary), int32(ShouldBe))
157 Записывает в Canary значение ShouldBe
```

<a id="sym-1193356"></a>

## FMallocBinned4::FPoolInfo::HasFreeBin

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 160 · function

```
bool FMallocBinned4::FPoolInfo::HasFreeBin() const
```

Границы Ctags · строки 160–164

```
162 Вызывает CheckCanary(ECanary::FirstFreeBlockIsPtr)
163 Возвращает FirstFreeBlock && FirstFreeBlock->GetNumFreeBins() != 0
```

<a id="sym-1193357"></a>

## FMallocBinned4::FPoolInfo::AllocateBin

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 166 · function

```
void * FMallocBinned4::FPoolInfo::AllocateBin()
```

Границы Ctags · строки 166–173

```
168 Вызывает check(HasFreeBin())
169 Операция — ++Taken
170 Объявляет — void* Result = FirstFreeBlock->AllocateBin();
171 Вызывает ExhaustPoolIfNecessary()
172 Возвращает Result
```

<a id="sym-1193358"></a>

## FMallocBinned4::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 175 · function

```
SIZE_T FMallocBinned4::FPoolInfo::GetOSRequestedBytes() const
```

Границы Ctags · строки 175–178

```
177 Возвращает SIZE_T(AllocSize) << UE_MBC_BIN_SIZE_SHIFT
```

<a id="sym-1193359"></a>

## FMallocBinned4::FPoolInfo::GetOsAllocatedBytes

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 180 · function

```
SIZE_T FMallocBinned4::FPoolInfo::GetOsAllocatedBytes() const
```

Границы Ctags · строки 180–184

```
182 Вызывает CheckCanary(ECanary::FirstFreeBlockIsOSAllocSize)
183 Возвращает (SIZE_T)FirstFreeBlock
```

<a id="sym-1193360"></a>

## FMallocBinned4::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 186 · function

```
void FMallocBinned4::FPoolInfo::SetOSAllocationSizes(SIZE_T InRequestedBytes,UPTRINT InAllocatedBytes)
```

Границы Ctags · строки 186–195

```
188 Вызывает CheckCanary(ECanary::FirstFreeBlockIsOSAllocSize)
189 Вызывает checkSlow(InRequestedBytes != 0)
190 Вызывает checkSlow(InAllocatedBytes >= InRequestedBytes)
191 Вызывает checkSlow(MB4IsSupportedSize(InRequestedBytes))
193 Записывает в AllocSize значение uint32(InRequestedBytes >> UE_MBC_BIN_SIZE_SHIFT)
194 Записывает в FirstFreeBlock значение (FFreeBlock*)InAllocatedBytes
```

<a id="sym-1193361"></a>

## FMallocBinned4::FPoolInfo::Link

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 197 · function

```
void FMallocBinned4::FPoolInfo::Link(FPoolInfo * & PrevNext)
```

Границы Ctags · строки 197–206

```
199 Если (PrevNext)
201   Записывает в PrevNext->PtrToPrevNext значение &Next
203 Записывает в Next значение PrevNext
204 Записывает в PtrToPrevNext значение &PrevNext
205 Записывает в PrevNext значение this
```

<a id="sym-1193362"></a>

## FMallocBinned4::FPoolInfo::Unlink

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 208 · function

```
void FMallocBinned4::FPoolInfo::Unlink()
```

Границы Ctags · строки 208–215

```
210 Если (Next)
212   Записывает в Next->PtrToPrevNext значение PtrToPrevNext
214 Записывает в *PtrToPrevNext значение Next
```

<a id="sym-1193363"></a>

## FMallocBinned4::FPoolInfo::ExhaustPoolIfNecessary

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 217 · function

```
void FMallocBinned4::FPoolInfo::ExhaustPoolIfNecessary()
```

Границы Ctags · строки 217–224

```
219 Если (FirstFreeBlock->GetNumFreeBins() == 0)
221   Записывает в FirstFreeBlock значение FirstFreeBlock->GetNextFreeBlock()
223 Вызывает check(!FirstFreeBlock || FirstFreeBlock->GetNumFreeBins() != 0)
```

<a id="sym-1193364"></a>

## FMallocBinned4::Private::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 230 · function

```
void FMallocBinned4::Private::FreeBundles(FMallocBinned4 & Allocator,FBundleNode * BundlesToRecycle,uint32 InPoolIndex)
```

AST · строки 230–294

```
232 Объявляет — FPoolTable& Table = Allocator.SmallPoolTables[InPoolIndex];
233 Объявляет — const uint32 BinSize = Table.BinSize;
235 Объявляет — UE::TUniqueLock Lock(Table.Mutex);
237 Объявляет — FBundleNode* Node = BundlesToRecycle;
238 Тело цикла — do
240   Объявляет — FBundleNode* NextNode = Node->GetNextNodeInCurrentBundle();
241   Объявляет — FPoolInfo* NodePool = Internal::FindPoolInfo(Allocator, Node);
242   Если (!NodePool)
244     Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned4 Attempt to free an unrecognized small block %p", Node)
246   Вызывает NodePool->CheckCanary(FPoolInfo::ECanary::FirstFreeBlockIsPtr)
249   Если (!NodePool->FirstFreeBlock)
251     Вызывает Table.ActivePools.LinkToFront(NodePool)
253   Иначе
256     Вызывает check(NodePool->FirstFreeBlock->CanaryAndForkState == EBlockCanary::Zero || NodePool->FirstFreeBlock->CanaryAndForkState == Allocator.CurrentCanary)
260   Объявляет — FFreeBlock* Free = (FFreeBlock*)Node;
261   Записывает в Free->NumFreeBins значение 1
262   Вызывает Free->SetNextFreeBlock(NodePool->FirstFreeBlock)
263   Записывает в Free->BinSize значение BinSize
264   Записывает в Free->CanaryAndForkState значение Allocator.CurrentCanary
265   Записывает в NodePool->FirstFreeBlock значение Free
267   Вызывает UE_MBC_UPDATE_STATS(--Table.TotalUsedBins)
270   Вызывает check(NodePool->Taken >= 1)
271   Если (--NodePool->Taken == 0)
273     Вызывает NodePool->SetCanary(FPoolInfo::ECanary::Unassigned, true, false)
274     Объявляет — void* BasePtrOfNode = (void*)AlignDown(Node, UE_MB4_LARGE_ALLOC);
277     Вызывает NodePool->Unlink()
279     Объявляет — UE::TUniqueLock InnerLock(Allocator.ExternalAllocMutex);
280     Вызывает Allocator.UnregisterBlockPool(BasePtrOfNode)
281     Вызывает Allocator.CachedOSPageAllocator.Free(BasePtrOfNode, GMB4PageSize)
284     Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
285       Объявляет — const int NumBinsInBlock = GMB4PageSize / BinSize;
286       Обновляет Table.TotalAllocatedBins операцией -= с NumBinsInBlock
287       Обновляет Table.TotalAllocatedMem операцией -= с GMB4PageSize
288       Вызывает AllocatedOSSmallPoolMemory.fetch_sub((int64)GMB4PageSize, std::memory_order_relaxed)
292   Записывает в Node значение NextNode
238 Условие продолжения — (Node)
```

<a id="sym-1193365"></a>

## FMallocBinned4::Private::CheckThreadFreeBlockListsForFork

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 297 · function

```
void FMallocBinned4::Private::CheckThreadFreeBlockListsForFork()
```

AST · строки 297–306

```
299 Если (GMallocBinnedPerThreadCaches)
301   Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
302   Объявляет — TArray<FPerThreadFreeBlockLists*>& List = GetRegisteredFreeBlockLists();
303   Вызывает UE_CLOGF(List.Num() == 1 && List[0] != FPerThreadFreeBlockLists::Get(), LogMemory, Fatal, "There was a thread-local free list at fork time which did not belong to the main forking thread. No other threads should be alive at fork time. If threads are spawned before forking, they must be killed and FMallocBinned4::ClearAndDisableTLSCachesOnCurrentThread() must be called.")
304   Вызывает UE_CLOGF(List.Num() > 1, LogMemory, Fatal, "There were multiple thread-local free lists at fork time. No other threads should be alive at fork time. If threads are spawned before forking, they must be killed and FMallocBinned4::ClearAndDisableTLSCachesOnCurrentThread() must be called.")
```

<a id="sym-1193366"></a>

## FMallocBinned4::FPoolList::Clear

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 312 · function

```
void FMallocBinned4::FPoolList::Clear()
```

Выполняет присваивание Front из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 312–315

```
314 Записывает в Front значение nullptr
```

<a id="sym-1193367"></a>

## FMallocBinned4::FPoolList::IsEmpty

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 317 · function

```
bool FMallocBinned4::FPoolList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Front и правого операнда nullptr.

Границы Ctags · строки 317–320

```
319 Возвращает Front == nullptr
```

<a id="sym-1193368"></a>

## FMallocBinned4::FPoolList::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 322 · function

```
FMallocBinned4::FPoolInfo & FMallocBinned4::FPoolList::GetFrontPool()
```

Границы Ctags · строки 322–326

```
324 Вызывает check(!IsEmpty())
325 Возвращает *Front
```

<a id="sym-1193369"></a>

## FMallocBinned4::FPoolList::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 328 · function

```
const FMallocBinned4::FPoolInfo & FMallocBinned4::FPoolList::GetFrontPool() const
```

Границы Ctags · строки 328–332

```
330 Вызывает check(!IsEmpty())
331 Возвращает *Front
```

<a id="sym-1193370"></a>

## FMallocBinned4::FPoolList::LinkToFront

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 334 · function

```
void FMallocBinned4::FPoolList::LinkToFront(FPoolInfo * Pool)
```

Границы Ctags · строки 334–338

```
336 Вызывает Pool->Unlink()
337 Вызывает Pool->Link(Front)
```

<a id="sym-1193371"></a>

## FMallocBinned4::FPoolList::PushNewPoolToFront

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 340 · function

```
FMallocBinned4::FPoolInfo & FMallocBinned4::FPoolList::PushNewPoolToFront(FMallocBinned4 & Allocator,FPoolTable & Table,uint32 InPoolIndex)
```

Границы Ctags · строки 340–372

```
342 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
344 Объявляет — void* FreePtr;
346 Объявляет — UE::TUniqueLock Lock(Allocator.ExternalAllocMutex);
347 Записывает в FreePtr значение Allocator.CachedOSPageAllocator.Allocate(GMB4PageSize, FMemory::AllocationHints::SmallPool)
349 Если (!FreePtr)
351   Вызывает OutOfMemory(GMB4PageSize)
354 Объявляет — FFreeBlock* Free = new (FreePtr) FFreeBlock(GMB4PageSize, Table.BinSize, Allocator.CurrentCanary);
355 Вызывает check(IsAligned(Free, GMB4PageSize))
357 Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
358   Обновляет Table.TotalAllocatedBins операцией += с Free->NumFreeBins
359   Обновляет Table.TotalAllocatedMem операцией += с GMB4PageSize
360   Вызывает AllocatedOSSmallPoolMemory.fetch_add((int64)GMB4PageSize, std::memory_order_relaxed)
363 Объявляет — UE::TUniqueLock Lock(Allocator.ExternalAllocMutex);
364 Вызывает Allocator.RegisterBlockPool(FreePtr, InPoolIndex)
366 Объявляет — FPoolInfo* Result = Internal::GetOrCreatePoolInfo(Allocator, Free, FPoolInfo::ECanary::FirstFreeBlockIsPtr);
367 Вызывает Result->Link(Front)
368 Записывает в Result->Taken значение 0
369 Записывает в Result->FirstFreeBlock значение Free
371 Возвращает *Result
```

<a id="sym-1193372"></a>

## FMallocBinned4::FMallocBinned4

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 374 · function

```
FMallocBinned4::FMallocBinned4()
```

AST · строки 374–431

```
376 Объявляет — static bool bOnce = false;
377 Вызывает check(!bOnce)
378 Записывает в bOnce значение true
380 Вызывает FMemory::Memcpy(SmallBinSizes, MB4SmallBinSizesInternal)
382 Операция — static_assert(sizeof(FFreeBlock) <= MB4SmallBinSizesInternal[0], "sizeof(FFreeBlock)  must be fit in smallest allocation size handled by FMallocBinned4.");
383 Операция — static_assert(sizeof(FBundleNode) <= MB4SmallBinSizesInternal[0], "sizeof(FBundleNode) must fit in smallest allocation size handled by FMallocBinned4.");
385 Объявляет — const FGenericPlatformMemoryConstants Constants = FPlatformMemory::GetConstants();
386 Записывает в GMB4PageSize значение Constants.BinnedPageSize
387 Записывает в OsAllocationGranularity значение Constants.BinnedAllocationGranularity ? Constants.BinnedAllocationGranularity : GMB4PageSize
388 Записывает в NumPoolsPerPage значение GMB4PageSize / sizeof(FPoolInfo)
389 Вызывает PtrToPoolMapping.Init(GMB4PageSize, NumPoolsPerPage, Constants.AddressStart, Constants.AddressLimit)
391 Вызывает checkf(FMath::IsPowerOfTwo(GMB4PageSize), TEXT("OS page size must be a power of two"))
392 Вызывает checkf(Constants.AddressLimit > GMB4PageSize, TEXT("OS address limit must be greater than the page size"))
393 Вызывает checkf(GMB4PageSize % UE_MB4_LARGE_ALLOC == 0, TEXT("OS page size must be a multiple of UE_MB4_LARGE_ALLOC"))
395 Операция — static_assert(MB4SmallBinSizesInternal[UE_MB4_SMALL_POOL_COUNT - 1] == UE_MB4_MAX_SMALL_POOL_SIZE, "UE_MB4_MAX_SMALL_POOL_SIZE must equal the largest bin size");
396 Операция — static_assert(UE_ARRAY_COUNT(MB4SmallBinSizesInternal) == UE_MB4_SMALL_POOL_COUNT, "Number of bins in MB4SmallBinSizesInternal must match UE_MB4_SMALL_POOL_COUNT");
397 Операция — static_assert(UE_ARRAY_COUNT(MB4SmallBinSizesInternal) <= 256, "Number of bins in MB4SmallBinSizesInternal fit in one byte");
400 Цикл — for (uint32 Index = 0; Index != UE_MB4_SMALL_POOL_COUNT; ++Index)
402   Вызывает checkf(Index == 0 || SmallBinSizes[Index - 1] < SmallBinSizes[Index], TEXT("Small bin sizes must be strictly increasing"))
403   Вызывает checkf(SmallBinSizes[Index] <= GMB4PageSize, TEXT("Small bin size must be small enough to fit into a page"))
404   Вызывает checkf(SmallBinSizes[Index] % UE_MBC_MIN_SMALL_POOL_ALIGNMENT == 0, TEXT("Small bin size must be a multiple of UE_MBC_MINIMUM_ALIGNMENT"))
406   Записывает в SmallPoolTables[Index].BinSize значение SmallBinSizes[Index]
410 Объявляет — uint8* IndexEntry = MemSizeToPoolIndex;
411 Объявляет — uint32 PoolIndex = 0;
412 Цикл — for (uint32 Index = 0; Index != SIZE_TO_POOL_INDEX_NUM; ++Index)
414   Объявляет — const uint32 BinSize = Index << UE_MBC_BIN_SIZE_SHIFT;
415   Цикл с условием — while (SmallBinSizes[PoolIndex] < BinSize)
417     Операция — ++PoolIndex
418     Вызывает check(PoolIndex != UE_MB4_SMALL_POOL_COUNT)
420   Вызывает check(PoolIndex < 256)
421   Записывает в *IndexEntry++ значение uint8(PoolIndex)
424 Вызывает AllocateHashBuckets()
426 Записывает в BlockPoolL1Table значение (uint8**)AllocateMetaDataMemory(65536 * sizeof(uint8*))
427 Вызывает FMemory::Memzero(BlockPoolL1Table, 65536 * sizeof(uint8*))
429 Записывает в MallocBinned4 значение this
430 Записывает в GFixedMallocLocationPtr значение (FMalloc**)(&MallocBinned4)
```

<a id="sym-1193373"></a>

## FMallocBinned4::~FMallocBinned4

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 433 · function

```
FMallocBinned4::~FMallocBinned4()
```

AST · строки 433–443

```
435 Цикл — for (int32 i = 0; i < 65536; ++i)
437   Если (BlockPoolL1Table[i])
439     Вызывает FreeMetaDataMemory(BlockPoolL1Table[i], 65536)
442 Вызывает FreeMetaDataMemory(BlockPoolL1Table, 65536 * sizeof(uint8*))
```

<a id="sym-1193374"></a>

## FMallocBinned4::OnMallocInitialized

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 445 · function

```
void FMallocBinned4::OnMallocInitialized()
```

AST · строки 445–464

```
447 Вызывает TMallocBinnedCommon::OnMallocInitialized()
449 Ветка препроцессора — #if UE_USE_VERYLARGEPAGEALLOCATOR
450   Вызывает FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate().AddLambda([this]() { UE::TUniqueLock Lock(ExternalAllocMutex); CachedOSPageAllocator.FreeAll(&ExternalAllocMutex); } )
457   Вызывает FCoreDelegates::GetRefreshLowLevelAllocatorDelegate().AddLambda([this]() { UE::TUniqueLock Lock(ExternalAllocMutex); CachedOSPageAllocator.Refresh(); } )
```

<a id="sym-1193375"></a>

## FMallocBinned4::OnMallocInitialized::__anon74d334eb0102

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 451 · function

```
FMallocBinned4::OnMallocInitialized::__anon74d334eb0102()
```

Лямбда AST · строки 451–454

```
450 Захват лямбды — [this]
452 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
453 Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193376"></a>

## FMallocBinned4::OnMallocInitialized::__anon74d334eb0202

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 458 · function

```
FMallocBinned4::OnMallocInitialized::__anon74d334eb0202()
```

Лямбда AST · строки 458–461

```
457 Захват лямбды — [this]
459 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
460 Вызывает CachedOSPageAllocator.Refresh()
```

<a id="sym-1193377"></a>

## FMallocBinned4::OnPreFork

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 466 · function

```
void FMallocBinned4::OnPreFork()
```

AST · строки 466–490

```
468 Ветка препроцессора — #if BINNED4_FORK_SUPPORT
470   Если (GMallocBinnedPerThreadCaches)
472     Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this)
473     Вызывает FMallocBinned4::Private::CheckThreadFreeBlockListsForFork()
476   Цикл — for (int32 PoolIndex = 0; PoolIndex < UE_ARRAY_COUNT(SmallPoolTables); ++PoolIndex)
478     Цикл с условием — while (FBundleNode* Node = FMallocBinned4::Private::GGlobalRecycler.PopBundle(PoolIndex))
480       Вызывает FMallocBinned4::Private::FreeBundles(*this, Node, PoolIndex)
484   Ветка препроцессора — #if !UE_USE_VERYLARGEPAGEALLOCATOR
485     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
486     Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193378"></a>

## FMallocBinned4::OnPostFork

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 492 · function

```
void FMallocBinned4::OnPostFork()
```

AST · строки 492–533

```
494 Ветка препроцессора — #if BINNED4_FORK_SUPPORT
495   Если (GMallocBinnedPerThreadCaches)
497     Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this)
498     Вызывает FMallocBinned4::Private::CheckThreadFreeBlockListsForFork()
501   Вызывает UE_CLOGF(CurrentCanary != EBlockCanary::PreFork, LogMemory, Fatal, "FMallocBinned4 only supports forking once!")
503   Записывает в OldCanary значение CurrentCanary
504   Записывает в CurrentCanary значение EBlockCanary::PostFork
508   Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
509   Цикл — for (int32 i = 0; i < 65536; ++i)
511     Объявляет — uint8* L2 = BlockPoolL1Table[i];
512     Если (L2)
514       Цикл — for (int32 j = 0; j < 65536; ++j)
516         Если (L2[j] != UnregisteredBlock)
518           Обновляет L2[j] операцией |= с PreForkFlag
525   Перебор — for (FPoolTable& Table : SmallPoolTables)
527     Объявляет — UE::TUniqueLock Lock(Table.Mutex);
529     Вызывает Table.ActivePools.Clear()
530     Вызывает Table.ExhaustedPools.Clear()
```

<a id="sym-1193379"></a>

## FMallocBinned4::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 535 · function

```
bool FMallocBinned4::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 535–538

```
537 Возвращает true
```

<a id="sym-1193380"></a>

## MB4UseSmallAlloc

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 540 · function

```
bool MB4UseSmallAlloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 540–543

```
542 Возвращает ((Size <= UE_MB4_MAX_SMALL_POOL_SIZE) & (Alignment <= UE_MBC_STANDARD_ALIGNMENT))
```

<a id="sym-1193381"></a>

## FMallocBinned4::Malloc

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 545 · function

```
void * FMallocBinned4::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 545–560

```
549 Объявляет — bool bUseSmallPool = MB4UseSmallAlloc(Size, Alignment);
550 Если (!bUseSmallPool)
552   Записывает в bUseSmallPool значение PromoteToLargerBin(Size, Alignment, *this)
555 Если (bUseSmallPool)
557   Возвращает MallocExternalSmall(Size, Alignment)
559 Возвращает MallocExternalLarge(Size, Alignment)
```

<a id="sym-1193382"></a>

## FMallocBinned4::MallocExternalSmall

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 562 · function

```
void * FMallocBinned4::MallocExternalSmall(SIZE_T Size,uint32 Alignment)
```

AST · строки 562–630

```
564 Объявляет — const uint32 PoolIndex = BoundSizeToPoolIndex(Size, MemSizeToPoolIndex);
565 Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
566 Если (Lists)
568   Если (Lists->ObtainRecycledPartial(PoolIndex, Private::GGlobalRecycler))
570     Если (void* Result = Lists->Malloc(PoolIndex))
572       Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
573         Объявляет — const uint32 BinSize = PoolIndexToBinSize(PoolIndex);
574         Обновляет Lists->AllocatedMemory операцией += с BinSize
576       Возвращает Result
581 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned4_MallocExternalSmall)
584 Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
586 Объявляет — UE::TUniqueLock Lock(Table.Mutex);
588 Объявляет — FPoolInfo* Pool;
589 Если (!Table.ActivePools.IsEmpty())
591   Записывает в Pool значение &Table.ActivePools.GetFrontPool()
593 Иначе
595   Записывает в Pool значение &Table.ActivePools.PushNewPoolToFront(*this, Table, PoolIndex)
598 Объявляет — void* Result = Pool->AllocateBin();
599 Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
600   Операция — ++Table.TotalUsedBins
601   Вызывает AllocatedSmallPoolMemory.fetch_add(Table.BinSize, std::memory_order_relaxed)
604 Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
605   Вызывает TrackBinAllocation(Table.BinSize, Table.TotalAllocatedMem)
608 Если (GMallocBinnedAllocExtra)
610   Если (Lists)
613     Цикл — for (int32 Index = 0; Index < GMallocBinnedAllocExtra && Pool->HasFreeBin(); Index++)
615       Если (!Lists->Free(Result, PoolIndex, Table.BinSize))
617         Выходит из ближайшего цикла или switch — break;
619       Записывает в Result значение Pool->AllocateBin()
620       Вызывает UE_MBC_UPDATE_STATS(++Table.TotalUsedBins)
624 Если (!Pool->HasFreeBin())
626   Вызывает Table.ExhaustedPools.LinkToFront(Pool)
629 Возвращает Result
```

<a id="sym-1193383"></a>

## FMallocBinned4::MallocExternalLarge

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 632 · function

```
void * FMallocBinned4::MallocExternalLarge(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 632–677

```
634 Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
635 Записывает в Size значение Align(FMath::Max((SIZE_T)1, Size), Alignment)
637 Вызывает checkf(FMath::IsPowerOfTwo(Alignment), TEXT("Invalid Malloc alignment: '%u' is not a power of two"), Alignment)
638 Вызывает checkf(Alignment <= GMB4PageSize, TEXT("Invalid Malloc alignment: '%u' is greater than the page size '%u'"), Alignment, GMB4PageSize)
640 Объявляет — const SIZE_T AlignedSize = Align(Size, OsAllocationGranularity);
641 Вызывает checkf(MB4IsSupportedSize(AlignedSize), TEXT("Invalid Malloc size: '%" SIZE_T_FMT "'"), AlignedSize)
643 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
645 Объявляет — FPoolInfo* Pool;
646 Объявляет — void* Result;
648 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned4_MallocExternalLarge)
650 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
653 Вызывает LogLargeAllocation(AlignedSize)
654 Записывает в Result значение CachedOSPageAllocator.Allocate(AlignedSize, 0, &ExternalAllocMutex)
655 Если (!Result)
657   Вызывает ExternalAllocMutex.Unlock()
658   Вызывает OutOfMemory(AlignedSize)
661 Записывает в Pool значение Internal::GetOrCreatePoolInfo(*this, Result, FPoolInfo::ECanary::FirstFreeBlockIsOSAllocSize)
664 Вызывает UE_CLOGF(!IsAligned(Result, Alignment) ,LogMemory, Fatal, "FMallocBinned4 alignment was too large for OS. Alignment=%d   Ptr=%p", Alignment, Result)
665 Вызывает check(IsAligned(Result, GMB4PageSize) && IsOSAllocation(Result))
667 Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
668   Вызывает AllocatedLargePoolMemory.fetch_add(Size, std::memory_order_relaxed)
669   Вызывает AllocatedLargePoolMemoryWAlignment.fetch_add(AlignedSize, std::memory_order_relaxed)
673 Вызывает check(Size > 0 && AlignedSize >= OsAllocationGranularity)
674 Вызывает Pool->SetOSAllocationSizes(Size, AlignedSize)
676 Возвращает Result
```

<a id="sym-1193384"></a>

## FMallocBinned4::Realloc

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 679 · function

```
void * FMallocBinned4::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST с фрагментами · строки 679–774

```
681 Если (NewSize == 0)
683   Вызывает FMallocBinned4::Free(Ptr)
684   Возвращает nullptr
687 Вызывает checkf(FMath::IsPowerOfTwo(Alignment), TEXT("Invalid Realloc alignment: '%u' is not a power of two"), Alignment)
689 Объявляет — const uint8 ReallocEntry = GetSmallBinEntry(Ptr);
690 Если (ReallocEntry != UnregisteredBlock)
693   Объявляет — const uint32 PoolIndex = ReallocEntry & PoolIndexMask;
694   Вызывает CA_ASSUME(PoolIndex < UE_MB4_SMALL_POOL_COUNT)
695   Объявляет — const uint32 BinSize = SmallPoolTables[PoolIndex].BinSize;
696   Ветка препроцессора — #if BINNED4_FORK_SUPPORT
698     Если (!(ReallocEntry & PreForkFlag) && #else if( #endif ((NewSize <= BinSize) & (IsAligned(BinSize, Alignment))) && // one branch, not two (PoolIndex == 0 || NewSize > PoolIndexToBinSize(PoolIndex - 1)))
705       Возвращает Ptr
709     Объявляет — void* Result = FMallocBinned4::Malloc(NewSize, Alignment);
710     Вызывает CA_ASSUME(Ptr)
711     Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min<SIZE_T>(NewSize, BinSize))
712     Вызывает FMallocBinned4::Free(Ptr)
713     Возвращает Result
714     Фрагмент с неоднозначным синтаксисом — }
715     Если (!Ptr)
717       Объявляет — void* Result = FMallocBinned4::Malloc(NewSize, Alignment);
718       Возвращает Result
721     Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned4_ReallocExternal)
724     Вызывает ExternalAllocMutex.Lock()
725     Объявляет — FPoolInfo* Pool = Internal::FindPoolInfo(*this, Ptr);
726     Вызывает UE_CLOGF(!Pool, LogMemory, Fatal, "FMallocBinned4 Attempt to realloc an unrecognized pointer %p", Ptr)
728     Объявляет — const UPTRINT PoolOsBytes = Pool->GetOsAllocatedBytes();
729     Объявляет — const SIZE_T PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
730     Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned4::Realloc %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
731     Объявляет — bool bUseSmallMalloc = MB4UseSmallAlloc(NewSize, Alignment);
732     Если (!bUseSmallMalloc)
734       Записывает в bUseSmallMalloc значение PromoteToLargerBin(NewSize, Alignment, *this)
737     Если (NewSize > PoolOsBytes || // can't fit in the old block bUseSmallMalloc || // can switch to the small bin allocator Align(NewSize, OsAllocationGranularity) < PoolOsBytes)
742       Объявляет — void* Result;
743       Если (bUseSmallMalloc)
746         Вызывает ExternalAllocMutex.Unlock()
747         Записывает в Result значение MallocExternalSmall(NewSize, Alignment)
749       Иначе
752         Записывает в Result значение MallocExternalLarge(NewSize, Alignment)
753         Вызывает ExternalAllocMutex.Unlock()
756       Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, PoolOSRequestedBytes))
757       Вызывает FMallocBinned4::Free(Ptr)
758       Возвращает Result
761     Вызывает ExternalAllocMutex.Unlock()
763     Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
764     Записывает в NewSize значение Align(FMath::Max((SIZE_T)1, NewSize), Alignment)
766     Вызывает checkf(Alignment <= GMB4PageSize, TEXT("Invalid Realloc alignment: '%u' is greater than the page size '%u'"), Alignment, GMB4PageSize)
767     Вызывает checkf(MB4IsSupportedSize(NewSize), TEXT("Invalid Realloc size: '%" SIZE_T_FMT "'"), NewSize)
769     Вызывает UE_MBC_UPDATE_STATS(AllocatedLargePoolMemory.fetch_add((int64)NewSize - (int64)PoolOSRequestedBytes, std::memory_order_relaxed))
771     Вызывает Pool->SetOSAllocationSizes(NewSize, PoolOsBytes)
773     Возвращает Ptr
```

<a id="sym-1193385"></a>

## FMallocBinned4::Free

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 776 · function

```
void FMallocBinned4::Free(void * Ptr)
```

AST · строки 776–842

```
778 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned4_FreeExternal)
780 Объявляет — const uint8 Entry = GetSmallBinEntry(Ptr);
781 Если (Entry != UnregisteredBlock)
783   Ветка препроцессора — #if BINNED4_FORK_SUPPORT
784     Если (Entry & PreForkFlag)
787       Завершает вызов без значения
790   Объявляет — const uint32 PoolIndex = Entry & PoolIndexMask;
791   Вызывает CA_ASSUME(PoolIndex < UE_MB4_SMALL_POOL_COUNT)
792   Объявляет — const uint32 BinSize = SmallPoolTables[PoolIndex].BinSize;
794   Объявляет — FBundleNode* BundlesToRecycle = nullptr;
795   Объявляет — FPerThreadFreeBlockLists* Lists = GMallocBinnedPerThreadCaches ? FPerThreadFreeBlockLists::Get() : nullptr;
796   Если (Lists)
798     Записывает в BundlesToRecycle значение Lists->RecycleFullBundle(PoolIndex, Private::GGlobalRecycler)
799     Объявляет — const bool bPushed = Lists->Free(Ptr, PoolIndex, BinSize);
800     Вызывает check(bPushed)
801     Вызывает UE_MBC_UPDATE_STATS(Lists->AllocatedMemory -= BinSize)
803   Иначе
805     Записывает в BundlesToRecycle значение (FBundleNode*)Ptr
806     Вызывает BundlesToRecycle->SetNextNodeInCurrentBundle(nullptr)
809   Если (BundlesToRecycle)
811     Вызывает Private::FreeBundles(*this, BundlesToRecycle, PoolIndex)
812     Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
813       Если (!Lists)
816         Вызывает AllocatedSmallPoolMemory.fetch_sub((int64)BinSize, std::memory_order_relaxed)
821 Иначе
821   Если (Ptr)
823     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
824     Объявляет — FPoolInfo* Pool = Internal::FindPoolInfo(*this, Ptr);
825     Если (!Pool)
827       Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned4 Attempt to free an unrecognized pointer %p", Ptr)
829     Объявляет — const UPTRINT PoolOsBytes = Pool->GetOsAllocatedBytes();
830     Объявляет — const SIZE_T PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
832     Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
833       Вызывает AllocatedLargePoolMemory.fetch_sub((int64)PoolOSRequestedBytes, std::memory_order_relaxed)
834       Вызывает AllocatedLargePoolMemoryWAlignment.fetch_sub((int64)PoolOsBytes, std::memory_order_relaxed)
837     Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned4::Free %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
838     Вызывает Pool->SetCanary(FPoolInfo::ECanary::Unassigned, true, false)
840     Вызывает CachedOSPageAllocator.Free(Ptr, PoolOsBytes, &ExternalAllocMutex, FPerThreadFreeBlockLists::Get() != nullptr && GBinned4MoveOSFreesOffTimeCriticalThreads != 0)
```

<a id="sym-1193386"></a>

## FMallocBinned4::FPoolList::ValidateActivePools

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 844 · function

```
void FMallocBinned4::FPoolList::ValidateActivePools() const
```

Границы Ctags · строки 844–856

```
846 Цикл — for (const FPoolInfo* const* PoolPtr = &Front; *PoolPtr; PoolPtr = &(*PoolPtr)->Next)
848   Объявляет — const FPoolInfo* Pool = *PoolPtr;
849   Вызывает check(Pool->PtrToPrevNext == PoolPtr)
850   Вызывает check(Pool->FirstFreeBlock)
851   Цикл — for (FFreeBlock* Free = Pool->FirstFreeBlock; Free; Free = Free->GetNextFreeBlock())
853     Вызывает check(Free->GetNumFreeBins() > 0)
```

<a id="sym-1193387"></a>

## FMallocBinned4::FPoolList::ValidateExhaustedPools

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 858 · function

```
void FMallocBinned4::FPoolList::ValidateExhaustedPools() const
```

Границы Ctags · строки 858–866

```
860 Цикл — for (const FPoolInfo* const* PoolPtr = &Front; *PoolPtr; PoolPtr = &(*PoolPtr)->Next)
862   Объявляет — const FPoolInfo* Pool = *PoolPtr;
863   Вызывает check(Pool->PtrToPrevNext == PoolPtr)
864   Вызывает check(!Pool->FirstFreeBlock)
```

<a id="sym-1193388"></a>

## FMallocBinned4::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 868 · function

```
bool FMallocBinned4::ValidateHeap()
```

AST · строки 868–880

```
870 Вызывает NOALLOC_SCOPE_CYCLE_COUNTER(STAT_FMallocBinned4_ValidateHeap)
872 Перебор — for (FPoolTable& Table : SmallPoolTables)
874   Объявляет — UE::TUniqueLock Lock(Table.Mutex);
875   Вызывает Table.ActivePools.ValidateActivePools()
876   Вызывает Table.ExhaustedPools.ValidateExhaustedPools()
879 Возвращает true
```

<a id="sym-1193389"></a>

## FMallocBinned4::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 882 · function

```
const TCHAR * FMallocBinned4::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Binned4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает TEXT("Binned4")
```

<a id="sym-1193390"></a>

## FMallocBinned4::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 887 · function

```
void FMallocBinned4::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

Передаёт управление Private::FreeBundles с аргументами *this, Bundles, PoolIndex. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает Private::FreeBundles(*this, Bundles, PoolIndex)
```

<a id="sym-1193391"></a>

## FMallocBinned4::Trim

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 892 · function

```
void FMallocBinned4::Trim(bool bTrimThreadCaches)
```

AST · строки 892–905

```
894 Если (GMallocBinnedPerThreadCaches && bTrimThreadCaches)
896   Вызывает FMallocBinnedCommonUtils::Trim(*this)
898   Ветка препроцессора — #if !UE_USE_VERYLARGEPAGEALLOCATOR
899     Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
901     Вызывает CachedOSPageAllocator.FreeAll(&ExternalAllocMutex)
```

<a id="sym-1193392"></a>

## FMallocBinned4::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 907 · function

```
void FMallocBinned4::FlushCurrentThreadCacheInternal(bool bNewEpochOnly)
```

Передаёт управление FMallocBinnedCommonUtils::FlushCurrentThreadCache с аргументами *this, bNewEpochOnly. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает FMallocBinnedCommonUtils::FlushCurrentThreadCache(*this, bNewEpochOnly)
```

<a id="sym-1193393"></a>

## FMallocBinned4::CanaryFail

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 912 · function

```
void FMallocBinned4::CanaryFail(const void * Ptr) const
```

AST · строки 912–919

```
914 Ветка препроцессора — #if BINNED4_FORK_SUPPORT
915   Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned4 Attempt to free/realloc an unrecognized block %p  (no side table entry - expected pre-fork or post-fork registered block)", Ptr)
916   Ветка препроцессора — #else
917     Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinned4 Attempt to free/realloc an unrecognized block %p  (no side table entry)", Ptr)
```

<a id="sym-1193394"></a>

## FMallocBinned4::RegisterBlockPool

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 921 · function

```
void FMallocBinned4::RegisterBlockPool(void * BlockBase,uint32 PoolIndex)
```

AST · строки 921–931

```
923 Объявляет — const uint64 Addr = uint64(BlockBase);
924 Объявляет — uint8*& L2 = BlockPoolL1Table[Addr >> 32];
925 Если (!L2)
927   Записывает в L2 значение (uint8*)AllocateMetaDataMemory(65536)
928   Вызывает FMemory::Memset(L2, UnregisteredBlock, 65536)
930 Записывает в L2[(Addr >> 16) & 0xFFFF] значение uint8(PoolIndex)
```

<a id="sym-1193395"></a>

## FMallocBinned4::UnregisterBlockPool

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 933 · function

```
void FMallocBinned4::UnregisterBlockPool(void * BlockBase)
```

AST · строки 933–938

```
935 Объявляет — const uint64 Addr = uint64(BlockBase);
936 Объявляет — uint8* L2 = BlockPoolL1Table[Addr >> 32];
937 Если (L2)
937   Записывает в L2[(Addr >> 16) & 0xFFFF] значение UnregisteredBlock
```

<a id="sym-1193396"></a>

## FMallocBinned4::GetSmallBinEntry

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 940 · function

```
uint8 FMallocBinned4::GetSmallBinEntry(const void * Ptr) const
```

AST · строки 940–950

```
942 Объявляет — const uint8 Entry = LookupBlockPoolEntry(Ptr);
943 Если (!IsAligned(Ptr, UE_MB4_LARGE_ALLOC) || Entry != UnregisteredBlock)
945   Вызывает check(Ptr)
946   Если (Entry == UnregisteredBlock)
946     Вызывает CanaryFail(Ptr)
947   Возвращает Entry
949 Возвращает UnregisteredBlock
```

<a id="sym-1193397"></a>

## FMallocBinned4::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 952 · function

```
void FMallocBinned4::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 952–996

```
954 Ветка препроцессора — #if UE_MB4_ALLOCATOR_STATS
956   Объявляет — const int64 TotalAllocatedSmallPoolMemory = GetTotalAllocatedSmallPoolMemory();
957   Объявляет — const int64 LocalAllocatedLargePoolMemory = AllocatedLargePoolMemory.load(std::memory_order_relaxed);
958   Объявляет — const int64 LocalAllocatedLargePoolMemoryWAlignment = AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed);
959   Объявляет — const uint64 OSPageAllocatorCachedFreeSize = CachedOSPageAllocator.GetCachedFreeTotal();
961   Вызывает Ar.Logf(TEXT("FMallocBinned4 Mem report"))
962   Вызывает Ar.Logf(TEXT("Constants.BinnedPageSize = %d"), int32(GMB4PageSize))
963   Вызывает Ar.Logf(TEXT("Constants.BinnedAllocationGranularity = %d"), int32(OsAllocationGranularity))
964   Вызывает Ar.Logf(TEXT("Small Pool Allocations: %fmb  (including bin size padding)"), ((double)TotalAllocatedSmallPoolMemory) / (1024.0f * 1024.0f))
965   Вызывает Ar.Logf(TEXT("Small Pool OS Allocated: %fmb"), ((double)AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
966   Вызывает Ar.Logf(TEXT("Large Pool Requested Allocations: %fmb"), ((double)AllocatedLargePoolMemory) / (1024.0f * 1024.0f))
967   Вызывает Ar.Logf(TEXT("Large Pool OS Allocated: %fmb"), ((double)AllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f))
968   Вызывает Ar.Logf(TEXT("Requested Allocations: %fmb"), ((double)LocalAllocatedLargePoolMemory) / (1024.0f * 1024.0f))
969   Вызывает Ar.Logf(TEXT("OS Allocated: %fmb"), ((double)LocalAllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f))
970   Вызывает Ar.Logf(TEXT("PoolInfo: %fmb"), ((double)PoolInfoMemory) / (1024.0f * 1024.0f))
971   Вызывает Ar.Logf(TEXT("Hash: %fmb"), ((double)Binned4HashMemory) / (1024.0f * 1024.0f))
972   Вызывает Ar.Logf(TEXT("TLS: %fmb"), ((double)TLSMemory.load(std::memory_order_relaxed)) / (1024.0f * 1024.0f))
973   Вызывает Ar.Logf(TEXT("Total allocated from OS: %fmb"), ((double) AllocatedOSSmallPoolMemory + AllocatedLargePoolMemoryWAlignment + PoolInfoMemory + Binned4HashMemory + TLSMemory.load(std::memory_order_relaxed) ) / (1024.0f * 1024.0f))
977   Вызывает Ar.Logf(TEXT("Cached free OS pages: %fmb"), ((double)OSPageAllocatorCachedFreeSize) / (1024.0f * 1024.0f))
979   Цикл — for (int32 i = 0; i < UE_MB4_SMALL_POOL_COUNT; i++)
981     Объявляет — const float Fragmentation = (SmallPoolTables[i].TotalAllocatedBins > 0) ? 1.0f - (float)SmallPoolTables[i].TotalUsedBins / (float)SmallPoolTables[i].TotalAllocatedBins : 0;
982     Объявляет — const float TotalMem = (float)SmallPoolTables[i].TotalAllocatedMem / 1024.0f / 1024.0f;
983     Вызывает Ar.Logf(TEXT("Bin %6d Fragmentation %d %%, Wasted Mem %.2f MB, Total Allocated Mem %.2f MB"), PoolIndexToBinSize(i), int(Fragmentation * 100.0f), TotalMem * Fragmentation, TotalMem)
987   Ветка препроцессора — #if !PLATFORM_UNIX && !PLATFORM_ANDROID
989     Ветка препроцессора — #else
990       Вызывает CachedOSPageAllocator.DumpAllocatorStats(Ar)
993   Ветка препроцессора — #else
994     Вызывает Ar.Logf(TEXT("Allocator Stats for Binned4 are not in this build. Define UE_MBC_ALLOCATOR_STATS for your project"))
```

<a id="sym-1193398"></a>

## FMallocBinned4::UpdateStats

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 998 · function

```
void FMallocBinned4::UpdateStats()
```

AST · строки 998–1007

```
1001 Вызывает CSV_CUSTOM_STAT(FMemory, AllocatorCachedSlackMB, (int32)(CachedOSPageAllocator.GetCachedFreeTotal() / (1024 * 1024)), ECsvCustomStatOp::Set)
1002 Вызывает CSV_CUSTOM_STAT(FMemory, AllocatorImmediatelyFreeableCachedSlackMB, (int32)(CachedOSPageAllocator.GetCachedImmediatelyFreeable() / (1024 * 1024)), ECsvCustomStatOp::Set)
1004 Вызывает FMallocBinnedCommonUtils::UpdateStatsCommon(*this)
1005 Вызывает CachedOSPageAllocator.UpdateStats()
1006 Вызывает FScopedVirtualMallocTimer::UpdateStats()
```

<a id="sym-1193399"></a>

## FMallocBinned4::AllocateMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 1009 · function

```
void * FMallocBinned4::AllocateMetaDataMemory(SIZE_T Size)
```

AST · строки 1009–1014

```
1011 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
1012 Записывает в Size значение Align(Size, OsAllocationGranularity)
1013 Возвращает FPlatformMemory::BinnedAllocFromOS(Size)
```

<a id="sym-1193400"></a>

## FMallocBinned4::FreeMetaDataMemory

Source/Runtime/Core/Private/HAL/MallocBinned4.cpp, строка 1016 · function

```
void FMallocBinned4::FreeMetaDataMemory(void * Ptr,SIZE_T Size)
```

AST · строки 1016–1023

```
1018 Если (Ptr)
1020   Записывает в Size значение Align(Size, FMallocBinned4::OsAllocationGranularity)
1021   Вызывает FPlatformMemory::BinnedFreeToOS(Ptr, Size)
```

<a id="sym-1193401"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 22 · prototype

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS CSV_DEFINE_CATEGORY(MallocBinned,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1193402"></a>

## FSizeTableEntry::FSizeTableEntry

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 104 · function

```
FSizeTableEntry::FSizeTableEntry(uint32 InBinSize,uint64 PlatformPageSize,uint8 Num4kbPages,uint32 BasePageSize)
```

AST · строки 104–128

```
105 Инициализирует — : BinSize(InBinSize)
107 Вызывает check((PlatformPageSize & (BasePageSize - 1)) == 0 && PlatformPageSize >= BasePageSize)
108 Вызывает checkf(InBinSize % UE_MBC_MIN_BIN_SIZE == 0, TEXT("Small bin size must be a multiple of UE_MBC_MIN_BIN_SIZE"))
110 Объявляет — const uint64 NumBasePagesPerPlatformPage = PlatformPageSize / BasePageSize;
112 Записывает в NumMemoryPagesPerBlock значение 0
113 Цикл с условием — while (true)
115   Вызывает check(NumMemoryPagesPerBlock < MAX_uint8)
116   Операция — NumMemoryPagesPerBlock++
117   Если (NumMemoryPagesPerBlock * NumBasePagesPerPlatformPage < Num4kbPages)
119     Переходит к следующей итерации — continue;
121   Если (NumMemoryPagesPerBlock * NumBasePagesPerPlatformPage % Num4kbPages != 0)
123     Переходит к следующей итерации — continue;
125   Выходит из ближайшего цикла или switch — break;
127 Вызывает check((PlatformPageSize * NumMemoryPagesPerBlock) / BinSize <= MAX_uint32)
```

<a id="sym-1193403"></a>

## FillTable

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 130 · function

```
void FillTable(FSizeTableEntry * SizeTable,int32 & Index,const uint32 * BinsList,uint32 BinListSize,uint32 Num4kbPages,uint64 PlatformPageSize,uint32 BasePageSize)
```

AST · строки 130–140

```
132 Цикл — for (uint32 Sub = 0; Sub < BinListSize; Sub++)
135   Если (BinsList[Sub] <= UE_MBC_MAX_LISTED_SMALL_POOL_SIZE)
137     Записывает в SizeTable[Index++] значение FSizeTableEntry(BinsList[Sub], PlatformPageSize, Num4kbPages, BasePageSize)
```

<a id="sym-1193404"></a>

## FSizeTableEntry::FillSizeTable

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 142 · function

```
uint8 FSizeTableEntry::FillSizeTable(uint64 PlatformPageSize,FSizeTableEntry * SizeTable,uint32 BasePageSize,uint32 MaxSize,uint32 SizeIncrement)
```

AST · строки 142–166

```
144 Вызывает check(BasePageSize <= UE_MBC_MAX_SUPPORTED_PLATFORM_PAGE_SIZE)
146 Объявляет — int32 Index = 0;
147 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes4k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes4k), 1, PlatformPageSize, BasePageSize)
148 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes8k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes8k), 2, PlatformPageSize, BasePageSize)
149 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes12k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes12k), 3, PlatformPageSize, BasePageSize)
150 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes16k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes16k), 4, PlatformPageSize, BasePageSize)
151 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes20k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes20k), 5, PlatformPageSize, BasePageSize)
152 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes24k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes24k), 6, PlatformPageSize, BasePageSize)
153 Вызывает FillTable(SizeTable, Index, BinnedCommonSmallBinSizes28k, UE_ARRAY_COUNT(BinnedCommonSmallBinSizes28k), 7, PlatformPageSize, BasePageSize)
155 Вызывает check(Index == UE_MBC_NUM_LISTED_SMALL_POOLS)
157 Вызывает Algo::Sort(MakeArrayView(SizeTable, Index))
158 Вызывает check(SizeTable[Index - 1].BinSize == UE_MBC_MAX_LISTED_SMALL_POOL_SIZE)
159 Вызывает check((UE_MBC_MAX_LISTED_SMALL_POOL_SIZE == MaxSize) || IsAligned(UE_MBC_MAX_LISTED_SMALL_POOL_SIZE, BasePageSize))
160 Цикл — for (uint32 Size = UE_MBC_MAX_LISTED_SMALL_POOL_SIZE + BasePageSize; Size <= MaxSize; Size += SizeIncrement)
162   Записывает в SizeTable[Index++] значение FSizeTableEntry(Size, PlatformPageSize, Size / BasePageSize, BasePageSize)
164 Вызывает check(Index < 256)
165 Возвращает (uint8)Index
```

<a id="sym-1193405"></a>

## FBitTree::FBitTreeInit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 168 · function

```
void FBitTree::FBitTreeInit(uint32 InDesiredCapacity,void * Memory,uint32 MemorySize,bool InitialValue)
```

AST · строки 168–227

```
170 Записывает в Bits значение (uint64*)Memory
171 Записывает в DesiredCapacity значение InDesiredCapacity
172 Записывает в AllocationSize значение 8
173 Записывает в Rows значение 1
174 Объявляет — uint32 RowsUint64s = 1;
175 Записывает в Capacity значение 64
176 Записывает в OffsetOfLastRow значение 0
178 Объявляет — uint32 RowOffsets[10];
179 Записывает в RowOffsets[0] значение 0
180 Объявляет — uint32 RowNum[10];
181 Записывает в RowNum[0] значение 1
183 Цикл с условием — while (Capacity < DesiredCapacity)
185   Обновляет Capacity операцией *= с 64
186   Обновляет RowsUint64s операцией *= с 64
187   Записывает в OffsetOfLastRow значение AllocationSize / 8
188   Вызывает check(Rows < 10)
189   Записывает в RowOffsets[Rows] значение OffsetOfLastRow
190   Записывает в RowNum[Rows] значение RowsUint64s
191   Обновляет AllocationSize операцией += с 8 * RowsUint64s
192   Операция — Rows++
195 Объявляет — uint32 LastRowTotal = (AllocationSize - OffsetOfLastRow * 8) * 8;
196 Объявляет — uint32 ExtraBits = LastRowTotal - DesiredCapacity;
197 Обновляет AllocationSize операцией -= с (ExtraBits / 64) * 8
198 Вызывает check(AllocationSize <= MemorySize && Bits)
200 Вызывает FMemory::Memset(Bits, InitialValue ? 0xff : 0, AllocationSize)
202 Если (!InitialValue)
205   Объявляет — uint32 ItemsPerBit = 64;
206   Цикл — for (int32 FillRow = Rows - 2; FillRow >= 0; FillRow--)
208     Объявляет — uint32 NeededOneBits = RowNum[FillRow] * 64 - (DesiredCapacity + ItemsPerBit - 1) / ItemsPerBit;
209     Объявляет — uint32 NeededOne64s = NeededOneBits / 64;
210     Обновляет NeededOneBits операцией %= с 64
211     Цикл — for (uint32 Fill = RowNum[FillRow] - NeededOne64s; Fill < RowNum[FillRow]; Fill++)
213       Записывает в Bits[RowOffsets[FillRow] + Fill] значение MAX_uint64
215     Если (NeededOneBits)
217       Записывает в Bits[RowOffsets[FillRow] + RowNum[FillRow] - NeededOne64s - 1] значение (MAX_uint64 << (64 - NeededOneBits))
219     Обновляет ItemsPerBit операцией *= с 64
222   Если (DesiredCapacity % 64)
224     Записывает в Bits[AllocationSize / 8 - 1] значение (MAX_uint64 << (DesiredCapacity % 64))
```

<a id="sym-1193406"></a>

## FBitTree::AllocBit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 229 · function

```
uint32 FBitTree::AllocBit()
```

AST · строки 229–276

```
231 Объявляет — uint32 Result = MAX_uint32;
232 Если (*Bits != MAX_uint64)
234   Записывает в Result значение 0
235   Объявляет — uint32 Offset = 0;
236   Объявляет — uint32 Row = 0;
237   Цикл с условием — while (true)
239     Объявляет — uint64* At = Bits + Offset;
240     Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
241     Объявляет — const uint32 LowestZeroBit = FMath::CountTrailingZeros64(~*At);
242     Вызывает check(LowestZeroBit < 64)
243     Записывает в Result значение Result * 64 + LowestZeroBit
244     Если (Row == Rows - 1)
246       Вызывает check(!((*At) & (1ull << LowestZeroBit)))
247       Обновляет *At операцией |= с (1ull << LowestZeroBit)
248       Если (Row > 0)
250         Если (*At == MAX_uint64)
252           Тело цикла — do
254             Объявляет — const uint32 Rem = (Offset - 1) % 64;
255             Записывает в Offset значение (Offset - 1) / 64
256             Записывает в At значение Bits + Offset
257             Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
258             Вызывает check(*At != MAX_uint64)
259             Обновляет *At операцией |= с (1ull << Rem)
260             Если (*At != MAX_uint64)
262               Выходит из ближайшего цикла или switch — break;
264             Операция — Row--
252           Условие продолжения — (Row)
268       Выходит из ближайшего цикла или switch — break;
270     Записывает в Offset значение Offset * 64 + 1 + LowestZeroBit
271     Операция — Row++
275 Возвращает Result
```

<a id="sym-1193407"></a>

## FBitTree::IsAllocated

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 278 · function

```
bool FBitTree::IsAllocated(uint32 Index) const
```

AST · строки 278–287

```
280 Вызывает check(Index < DesiredCapacity)
281 Объявляет — const uint32 Row = Rows - 1;
282 Объявляет — const uint32 Rem = Index % 64;
283 Объявляет — const uint32 Offset = OffsetOfLastRow + Index / 64;
284 Объявляет — const uint64* At = Bits + Offset;
285 Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
286 Возвращает !!((*At) & (1ull << Rem))
```

<a id="sym-1193408"></a>

## FBitTree::AllocBit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 289 · function

```
void FBitTree::AllocBit(uint32 Index)
```

AST · строки 289–317

```
291 Вызывает check(Index < DesiredCapacity)
292 Объявляет — uint32 Row = Rows - 1;
293 Объявляет — uint32 Rem = Index % 64;
294 Объявляет — uint32 Offset = OffsetOfLastRow + Index / 64;
295 Объявляет — uint64* At = Bits + Offset;
296 Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
297 Вызывает check(!((*At) & (1ull << Rem)))
298 Обновляет *At операцией |= с (1ull << Rem)
299 Если (*At == MAX_uint64 && Row > 0)
301   Тело цикла — do
303     Записывает в Rem значение (Offset - 1) % 64
304     Записывает в Offset значение (Offset - 1) / 64
305     Записывает в At значение Bits + Offset
306     Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
307     Вызывает check(!((*At) & (1ull << Rem)))
308     Обновляет *At операцией |= с (1ull << Rem)
309     Если (*At != MAX_uint64)
311       Выходит из ближайшего цикла или switch — break;
313     Операция — Row--
301   Условие продолжения — (Row)
```

<a id="sym-1193409"></a>

## FBitTree::NextAllocBit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 319 · function

```
uint32 FBitTree::NextAllocBit() const
```

AST · строки 319–345

```
321 Объявляет — uint32 Result = MAX_uint32;
322 Если (*Bits != MAX_uint64)
324   Записывает в Result значение 0
325   Объявляет — uint32 Offset = 0;
326   Объявляет — uint32 Row = 0;
327   Цикл с условием — while (true)
329     Объявляет — const uint64* At = Bits + Offset;
330     Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
331     Объявляет — const uint32 LowestZeroBit = FMath::CountTrailingZeros64(~*At);
332     Вызывает check(LowestZeroBit < 64)
333     Записывает в Result значение Result * 64 + LowestZeroBit
334     Если (Row == Rows - 1)
336       Вызывает check(!((*At) & (1ull << LowestZeroBit)))
337       Выходит из ближайшего цикла или switch — break;
339     Записывает в Offset значение Offset * 64 + 1 + LowestZeroBit
340     Операция — Row++
344 Возвращает Result
```

<a id="sym-1193410"></a>

## FBitTree::NextAllocBit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 347 · function

```
uint32 FBitTree::NextAllocBit(uint32 StartIndex) const
```

AST · строки 347–413

```
349 Если (*Bits != MAX_uint64)
351   Объявляет — const uint32 Index = StartIndex;
352   Вызывает check(Index < DesiredCapacity)
353   Объявляет — uint32 Row = Rows - 1;
354   Объявляет — uint32 Rem = Index % 64;
355   Объявляет — uint32 Offset = OffsetOfLastRow + Index / 64;
356   Объявляет — const uint64* At = Bits + Offset;
357   Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
358   Объявляет — uint64 LocalAt = *At;
359   Если (!(LocalAt & (1ull << Rem)))
361     Возвращает Index
364   Обновляет LocalAt операцией |= с MAX_uint64 >> (63 - Rem)
365   Если (LocalAt != MAX_uint64)
368     Объявляет — const uint32 LowestZeroBit = FMath::CountTrailingZeros64(~LocalAt);
369     Вызывает check(LowestZeroBit < 64)
370     Возвращает Index - Rem + LowestZeroBit
374   Если (Row > 0)
376     Тело цикла — do
378       Операция — Row--
379       Записывает в Rem значение (Offset - 1) % 64
380       Записывает в Offset значение (Offset - 1) / 64
381       Записывает в At значение Bits + Offset
382       Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
383       Записывает в LocalAt значение *At
384       Обновляет LocalAt операцией |= с MAX_uint64 >> (63 - Rem)
385       Если (LocalAt != MAX_uint64)
389         Цикл с условием — while (true)
391           Объявляет — const uint32 LowestZeroBit = FMath::CountTrailingZeros64(~LocalAt);
392           Вызывает check(LowestZeroBit < 64)
393           Если (Row == Rows - 1)
395             Вызывает check(!(LocalAt & (1ull << LowestZeroBit)))
396             Объявляет — const uint32 Result = (Offset - OffsetOfLastRow) * 64 + LowestZeroBit;
397             Вызывает check(Result < DesiredCapacity)
398             Возвращает Result
401           Записывает в Offset значение Offset * 64 + 1 + LowestZeroBit
402           Записывает в At значение Bits + Offset
403           Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
404           Записывает в LocalAt значение *At
405           Операция — Row++
376     Условие продолжения — (Row)
412 Возвращает MAX_uint32
```

<a id="sym-1193411"></a>

## FBitTree::FreeBit

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 415 · function

```
void FBitTree::FreeBit(uint32 Index)
```

AST · строки 415–443

```
417 Вызывает check(Index < DesiredCapacity)
418 Объявляет — uint32 Row = Rows - 1;
419 Объявляет — uint32 Rem = Index % 64;
420 Объявляет — uint32 Offset = OffsetOfLastRow + Index / 64;
421 Объявляет — uint64* At = Bits + Offset;
422 Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
423 Объявляет — bool bWasFull = *At == MAX_uint64;
424 Вызывает check((*At) & (1ull << Rem))
425 Обновляет *At операцией &= с ~(1ull << Rem)
426 Если (bWasFull && Row > 0)
428   Тело цикла — do
430     Записывает в Rem значение (Offset - 1) % 64
431     Записывает в Offset значение (Offset - 1) / 64
432     Записывает в At значение Bits + Offset
433     Вызывает check(At >= Bits && At < Bits + AllocationSize / 8)
434     Записывает в bWasFull значение *At == MAX_uint64
435     Обновляет *At операцией &= с ~(1ull << Rem)
436     Если (!bWasFull)
438       Выходит из ближайшего цикла или switch — break;
440     Операция — Row--
428   Условие продолжения — (Row)
```

<a id="sym-1193412"></a>

## FBitTree::CountOnes

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 445 · function

```
uint32 FBitTree::CountOnes(uint32 UpTo) const
```

AST · строки 445–460

```
447 Объявляет — uint32 Result = 0;
448 Объявляет — const uint64* At = Bits + OffsetOfLastRow;
449 Цикл с условием — while (UpTo >= 64)
451   Обновляет Result операцией += с FMath::CountBits64(*At)
452   Операция — At++
453   Обновляет UpTo операцией -= с 64
455 Если (UpTo)
457   Обновляет Result операцией += с FMath::CountBits64((*At) << (64 - UpTo))
459 Возвращает Result
```

<a id="sym-1193413"></a>

## FBitTree::Slow_NextAllocBits

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 472 · function

```
uint32 FBitTree::Slow_NextAllocBits(uint32 NumBits,uint64 StartIndex)
```

AST · строки 472–535

```
474 Вызывает check(FMath::IsPowerOfTwo(NumBits) || NumBits % 64 == 0)
476 Объявляет — uint32 Offset = OffsetOfLastRow + StartIndex / 64;
477 Объявляет — uint32 MaxOffset = OffsetOfLastRow + DesiredCapacity / 64;
480 Если (NumBits >= 64)
482   Объявляет — uint32 NumInts = NumBits / 64;
483   Объявляет — uint32 FreeInts = 0;
485   Цикл с условием — while (Offset < MaxOffset)
488     Записывает в FreeInts значение Bits[Offset] ? 0 : (FreeInts + 1)
490     Если (FreeInts == NumInts)
493       Возвращает ((Offset - OffsetOfLastRow) - (NumInts - 1)) * 64
496     Операция — Offset++
501 Иначе
503   Объявляет — uint32 SlotsPerInt = 64 / NumBits;
505   Цикл с условием — while (Offset < MaxOffset)
509     Объявляет — uint64 Mask = (1ull << NumBits) - 1;
513     Цикл — for (uint32 i = 0; i < SlotsPerInt; i++)
515       Если (!(Mask & Bits[Offset]))
517         Объявляет — uint64 Result = (Offset - OffsetOfLastRow) * 64 + (i * NumBits);
520         Если (Result >= StartIndex)
521           Возвращает Result
526       Обновляет Mask операцией <<= с NumBits
529     Операция — Offset++
533 Вызывает check(false)
534 Возвращает MAX_uint32
```

<a id="sym-1193414"></a>

## FMallocBinnedCommonBase::GetAllocatorStatsInternal

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 612 · function

```
void FMallocBinnedCommonBase::GetAllocatorStatsInternal(FGenericMemoryStats & OutStats,int64 TotalAllocatedSmallPoolMemory)
```

AST · строки 612–630

```
614 Объявляет — const int64 LocalAllocatedOSSmallPoolMemory = AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed);
615 Объявляет — const int64 LocalAllocatedLargePoolMemory = AllocatedLargePoolMemory.load(std::memory_order_relaxed);
616 Объявляет — const int64 LocalAllocatedLargePoolMemoryWAlignment = AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed);
618 Вызывает OutStats.Add(TEXT("AllocatedSmallPoolMemory"), TotalAllocatedSmallPoolMemory)
619 Вызывает OutStats.Add(TEXT("AllocatedOSSmallPoolMemory"), LocalAllocatedOSSmallPoolMemory)
620 Вызывает OutStats.Add(TEXT("AllocatedLargePoolMemory"), LocalAllocatedLargePoolMemory)
621 Вызывает OutStats.Add(TEXT("AllocatedLargePoolMemoryWAlignment"), LocalAllocatedLargePoolMemoryWAlignment)
623 Объявляет — const uint64 TotalAllocated = TotalAllocatedSmallPoolMemory + LocalAllocatedLargePoolMemory;
624 Объявляет — const uint64 TotalOSAllocated = LocalAllocatedOSSmallPoolMemory + LocalAllocatedLargePoolMemoryWAlignment + GetTotalFreeCachedMemorySize();
626 Вызывает OutStats.Add(TEXT("TotalAllocated"), TotalAllocated)
627 Вызывает OutStats.Add(TEXT("TotalOSAllocated"), TotalOSAllocated)
629 Вызывает FMalloc::GetAllocatorStats(OutStats)
```

<a id="sym-1193415"></a>

## FMallocBinnedCommonBase::UnrecognizedPointerFatalError

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 633 · function

```
void FMallocBinnedCommonBase::UnrecognizedPointerFatalError(void * Ptr)
```

AST · строки 633–637

```
635 Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinnedCommon attempted to GetAllocationSizeExternal on an unrecognized pointer %p", Ptr)
636 Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1193416"></a>

## FMallocBinnedCommonBase::LogLargeAllocation

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 647 · function

```
void FMallocBinnedCommonBase::LogLargeAllocation(SIZE_T Size) const
```

AST · строки 647–697

```
649 Если (GLogLargeAllocationSizeInMB <= 0)
651   Завершает вызов без значения
654 Объявляет — const int32 AllocationSizeInMB = int32((Size / 1024) / 1024);
656 Если (AllocationSizeInMB < GLogLargeAllocationSizeInMB)
658   Завершает вызов без значения
661 Объявляет — static bool bInFunction = false;
662 Если (bInFunction)
664   Завершает вызов без значения
667 Объявляет — TGuardValue<bool> GuardInFunction(bInFunction, true);
670 Объявляет — static constexpr int32 MaxCallStackDepth = 16;
671 Объявляет — static constexpr int32 CallStackEntriesToSkipCount = 2;
673 Объявляет — uint64 FullCallStack[MaxCallStackDepth + CallStackEntriesToSkipCount] = { 0 };
674 Вызывает FPlatformStackWalk::CaptureStackBackTrace(&FullCallStack[0], MaxCallStackDepth + CallStackEntriesToSkipCount)
677 Объявляет — uint64* CallStack = &FullCallStack[CallStackEntriesToSkipCount];
679 Вызывает UE_LOGF(LogMemory, Log, "Allocating %d MB - 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx 0x%08llx", AllocationSizeInMB, CallStack[0], CallStack[1], CallStack[2], CallStack[3], CallStack[4], CallStack[5], CallStack[6], CallStack[7], CallStack[8], CallStack[9], CallStack[10], CallStack[11], CallStack[12], CallStack[13], CallStack[14], CallStack[15])
```

<a id="sym-1193417"></a>

## FBinCallStackTracker::Track

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 715 · prototype

```
void FBinCallStackTracker::Track(uint32 BinSize,uint32 TotalAllocatedMem)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193420)

<a id="sym-1193418"></a>

## FBinCallStackTracker::ForceCrash

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 716 · prototype

```
void FBinCallStackTracker::ForceCrash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1193419"></a>

## FMallocBinnedCommonBase::TrackBinAllocation

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 730 · function

```
void FMallocBinnedCommonBase::TrackBinAllocation(uint32 BinSize,uint32 TotalAllocatedMem)
```

Передаёт управление GMBCBinCallStackTracker.Track с аргументами BinSize, TotalAllocatedMem. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает GMBCBinCallStackTracker.Track(BinSize, TotalAllocatedMem)
```

<a id="sym-1193420"></a>

## FBinCallStackTracker::Track

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 735 · function

```
void FBinCallStackTracker::Track(uint32 BinSize,uint32 TotalAllocatedMem)
```

AST · строки 735–772

```
737 Если (GMBCBinSizeToTrack <= 0 || GMBCTotalBinSizeInMBThresholdToTrack <= 0)
739   Завершает вызов без значения
742 Объявляет — int32 TotalAllocatedMemInMb = (TotalAllocatedMem / 1024) / 1024;
743 Если (GMBCBinSizeToTrack != BinSize || TotalAllocatedMemInMb < GMBCTotalBinSizeInMBThresholdToTrack)
745   Завершает вызов без значения
748 Объявляет — static bool bInFunction = false;
749 Если (bInFunction)
751   Завершает вызов без значения
754 Объявляет — TGuardValue<bool> GuardInFunction(bInFunction, true);
755 Объявляет — FScopeLock Lock(&Mutex);
758 Объявляет — static constexpr int32 CallStackEntriesToSkipCount = 2;
759 Объявляет — static constexpr int32 MaxCallStackDepth = NumFramePointers + CallStackEntriesToSkipCount;
761 Объявляет — uint64 FullCallStack[MaxCallStackDepth] = { 0 };
762 Вызывает FPlatformStackWalk::CaptureStackBackTrace(&FullCallStack[0], MaxCallStackDepth)
764 Объявляет — uint64* CallStackSrc = &FullCallStack[CallStackEntriesToSkipCount];
765 Объявляет — uint64* CallStackDst = &AllocationCallStacks[CallStackIndex][0];
766 Вызывает FMemory::Memcpy(CallStackDst, CallStackSrc, NumFramePointers * sizeof(uint64))
768 Записывает в AllocationCallStacksFrame[CallStackIndex] значение CallStackFrame.load(std::memory_order_relaxed)
770 Операция — CallStackIndex++
771 Записывает в CallStackIndex значение CallStackIndex % NumCallStacks
```

<a id="sym-1193421"></a>

## FBinCallStackTracker::ForceCrash

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 777 · function

```
UE_DISABLE_OPTIMIZATION_SHIP UE_NO_PROFILE_ATTRIBUTE void FBinCallStackTracker::ForceCrash()
```

AST · строки 777–809

```
780 Если (GMBCBinSizeToTrack <= 0 || GMBCTotalBinSizeInMBThresholdToTrack <= 0)
782   Завершает вызов без значения
785 Объявляет — FScopeLock Lock(&Mutex);
788 Объявляет — static constexpr int NumLocalCallStacks = 32;
789 Операция — static_assert(NumLocalCallStacks <= NumCallStacks);
791 Объявляет — uint64 StackAllocationCallStacks[NumLocalCallStacks][NumFramePointers];
792 Объявляет — int32 StackAllocationCallStacksFrame[NumLocalCallStacks];
794 Цикл — for (int32 Index = 0; Index < NumLocalCallStacks; Index++)
796   Операция — CallStackIndex--
797   Записывает в CallStackIndex значение CallStackIndex % NumCallStacks
799   Объявляет — uint64* CallStackSrc = &AllocationCallStacks[CallStackIndex][0];
800   Цикл — for (int32 FramePointerIndex = 0; FramePointerIndex < NumFramePointers; FramePointerIndex++)
802     Записывает в StackAllocationCallStacks[Index][FramePointerIndex] значение CallStackSrc[FramePointerIndex]
805   Записывает в StackAllocationCallStacksFrame[Index] значение AllocationCallStacksFrame[CallStackIndex]
808 Вызывает UE_LOGF(LogMemory, Fatal, "OOM Force crash requested by MallocBinned Light Weight CallStack tracker, Frame %d", CallStackFrame.load(std::memory_order_relaxed))
```

<a id="sym-1193422"></a>

## FMallocBinnedCommonBase::OnMallocInitialized

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 814 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void FMallocBinnedCommonBase::OnMallocInitialized()
```

AST · строки 814–837

```
816 Ветка препроцессора — #if UE_MBC_LIGHTWEIGHT_BIN_CALLSTACK_TRACKER
819   Вызывает FCoreDelegates::TSConfigReadyForUse().AddLambda([this]() { UE_CALL_ONCE([&]() { FCoreDelegates::OnBeginFrame.AddLambda([this]() { GMBCBinCallStackTracker.CallStackFrame++; GMBCBinCallStackTracker.CallStackFrame &= 0xFFFF; // Wrap it around 65536 to get it more human readable }); }); })
832   Вызывает FCoreDelegates::GetOutOfMemoryDelegate().AddLambda([this]() { GMBCBinCallStackTracker.ForceCrash(); })
```

<a id="sym-1193423"></a>

## FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 820 · function

```
FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102()
```

Лямбда AST · строки 820–829

```
819 Захват лямбды — [this]
821 Вызывает UE_CALL_ONCE([&]() { FCoreDelegates::OnBeginFrame.AddLambda([this]() { GMBCBinCallStackTracker.CallStackFrame++; GMBCBinCallStackTracker.CallStackFrame &= 0xFFFF; // Wrap it around 65536 to get it more human readable }); })
```

<a id="sym-1193424"></a>

## FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102::__anon0a8718c00202

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 822 · function

```
FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102::__anon0a8718c00202()
```

Лямбда AST · строки 822–828

```
821 Захват лямбды — [&]
823 Вызывает FCoreDelegates::OnBeginFrame.AddLambda([this]() { GMBCBinCallStackTracker.CallStackFrame++; GMBCBinCallStackTracker.CallStackFrame &= 0xFFFF; // Wrap it around 65536 to get it more human readable })
```

<a id="sym-1193425"></a>

## FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102::__anon0a8718c00202::__anon0a8718c00302

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 824 · function

```
FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00102::__anon0a8718c00202::__anon0a8718c00302()
```

Лямбда AST · строки 824–827

```
823 Захват лямбды — [this]
825 Операция — GMBCBinCallStackTracker.CallStackFrame++
826 Обновляет GMBCBinCallStackTracker.CallStackFrame операцией &= с 0xFFFF
```

<a id="sym-1193426"></a>

## FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00402

Source/Runtime/Core/Private/HAL/MallocBinnedCommon.cpp, строка 833 · function

```
FMallocBinnedCommonBase::OnMallocInitialized::__anon0a8718c00402()
```

Лямбда AST · строки 833–835

```
832 Захват лямбды — [this]
834 Вызывает GMBCBinCallStackTracker.ForceCrash()
```

<a id="sym-1193427"></a>

## FMallocBinnedGPU::FPoolInfoSmall::FPoolInfoSmall

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 30 · function

```
FMallocBinnedGPU::FPoolInfoSmall::FPoolInfoSmall()
```

AST · строки 30–36

```
31 Инициализирует — : Canary(ECanary::SmallUnassigned) , Taken(0) , FirstFreeProxy(nullptr)
35 Операция — static_assert(sizeof(FPoolInfoSmall) == 16, "Padding fail");
```

<a id="sym-1193428"></a>

## FMallocBinnedGPU::FPoolInfoSmall::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 37 · function

```
void FMallocBinnedGPU::FPoolInfoSmall::CheckCanary(ECanary ShouldBe) const
```

AST · строки 37–43

```
39 Если (Canary != ShouldBe)
41   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193429"></a>

## FMallocBinnedGPU::FPoolInfoSmall::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 44 · function

```
void FMallocBinnedGPU::FPoolInfoSmall::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

AST · строки 44–79

```
46 Если (bPreexisting)
48   Если (bGuarnteedToBeNew)
50     Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x. This block is both preexisting and guaranteed to be new; which makes no sense.", int32(Canary), int32(ShouldBe))
52   Если (ShouldBe == ECanary::SmallUnassigned)
54     Если (Canary != ECanary::SmallAssigned)
56       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x because this block should be preexisting and in use.", int32(Canary), int32(ShouldBe))
59   Иначе
59     Если (Canary != ShouldBe)
61       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x because this block should be preexisting.", int32(Canary), int32(ShouldBe))
64 Иначе
66   Если (bGuarnteedToBeNew)
68     Если (Canary != ECanary::SmallUnassigned)
70       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x. This block is guaranteed to be new yet is it already assigned.", int32(Canary), int32(ShouldBe))
73   Иначе
73     Если (Canary != ShouldBe && Canary != ECanary::SmallUnassigned)
75       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x does not have an expected value.", int32(Canary), int32(ShouldBe))
78 Записывает в Canary значение ShouldBe
```

<a id="sym-1193430"></a>

## FMallocBinnedGPU::FPoolInfoSmall::HasFreeRegularBlock

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 80 · function

```
bool FMallocBinnedGPU::FPoolInfoSmall::HasFreeRegularBlock() const
```

AST · строки 80–84

```
82 Вызывает CheckCanary(ECanary::SmallAssigned)
83 Возвращает !!FirstFreeProxy
```

<a id="sym-1193431"></a>

## FMallocBinnedGPU::FPoolInfoSmall::AllocateRegularBlock

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 86 · function

```
void * FMallocBinnedGPU::FPoolInfoSmall::AllocateRegularBlock(FMallocBinnedGPU & Allocator,uint8 MinimumAlignmentShift)
```

AST с фрагментами · строки 86–100

```
88 Вызывает check(HasFreeRegularBlock())
89 Операция — ++Taken
90 Объявляет — FFreeBlock* Free = FirstFreeProxy;
91 Объявляет — void* Result = Free->AllocateRegularBlock(MinimumAlignmentShift);
92 Если (Free->GetNumFreeRegularBlocks() == 0)
94   Записывает в FirstFreeProxy значение Free->NextFreeBlock
95   Операция — delete (FGPUMemoryBlockProxy*)Free
96   Вызывает MBG_STAT(Allocator.GPUProxyMemory -= sizeof(FGPUMemoryBlockProxy);)
99 Возвращает Result
```

<a id="sym-1193432"></a>

## FMallocBinnedGPU::FPoolInfoLarge::FPoolInfoLarge

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 119 · function

```
FMallocBinnedGPU::FPoolInfoLarge::FPoolInfoLarge()
```

AST · строки 119–125

```
119 Инициализирует — : Canary(ECanary::LargeUnassigned), VMSizeDivVirtualSizeAlignment(0), OSCommitSize(0), AllocSize(0)
124 Пустое тело функции.
```

<a id="sym-1193433"></a>

## FMallocBinnedGPU::FPoolInfoLarge::CheckCanary

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 126 · function

```
void FMallocBinnedGPU::FPoolInfoLarge::CheckCanary(ECanary ShouldBe) const
```

AST · строки 126–132

```
128 Если (Canary != ShouldBe)
130   Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x", int32(Canary), int32(ShouldBe))
```

<a id="sym-1193434"></a>

## FMallocBinnedGPU::FPoolInfoLarge::SetCanary

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 133 · function

```
void FMallocBinnedGPU::FPoolInfoLarge::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

AST · строки 133–168

```
135 Если (bPreexisting)
137   Если (bGuarnteedToBeNew)
139     Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x. This block is both preexisting and guaranteed to be new; which makes no sense.", int32(Canary), int32(ShouldBe))
141   Если (ShouldBe == ECanary::LargeUnassigned)
143     Если (Canary != ECanary::LargeAssigned)
145       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x because this block should be preexisting and in use.", int32(Canary), int32(ShouldBe))
148   Иначе
148     Если (Canary != ShouldBe)
150       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, should be 0x%x because this block should be preexisting.", int32(Canary), int32(ShouldBe))
153 Иначе
155   Если (bGuarnteedToBeNew)
157     Если (Canary != ECanary::LargeUnassigned)
159       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x. This block is guaranteed to be new yet is it already assigned.", int32(Canary), int32(ShouldBe))
162   Иначе
162     Если (Canary != ShouldBe && Canary != ECanary::LargeUnassigned)
164       Вызывает UE_LOGF(LogMemory, Fatal, "MallocBinnedGPU Corruption Canary was 0x%x, will be 0x%x does not have an expected value.", int32(Canary), int32(ShouldBe))
167 Записывает в Canary значение ShouldBe
```

<a id="sym-1193435"></a>

## FMallocBinnedGPU::FPoolInfoLarge::GetOSRequestedBytes

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 169 · function

```
uint32 FMallocBinnedGPU::FPoolInfoLarge::GetOSRequestedBytes() const
```

AST · строки 169–172

```
171 Возвращает AllocSize
```

<a id="sym-1193436"></a>

## FMallocBinnedGPU::FPoolInfoLarge::GetOsVMSizeDivVirtualSizeAlignment

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 174 · function

```
uint32 FMallocBinnedGPU::FPoolInfoLarge::GetOsVMSizeDivVirtualSizeAlignment() const
```

AST · строки 174–178

```
176 Вызывает CheckCanary(ECanary::LargeAssigned)
177 Возвращает VMSizeDivVirtualSizeAlignment
```

<a id="sym-1193437"></a>

## FMallocBinnedGPU::FPoolInfoLarge::GetOsCommittedBytes

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 180 · function

```
UPTRINT FMallocBinnedGPU::FPoolInfoLarge::GetOsCommittedBytes() const
```

AST · строки 180–184

```
182 Вызывает CheckCanary(ECanary::LargeAssigned)
183 Возвращает (UPTRINT)OSCommitSize
```

<a id="sym-1193438"></a>

## FMallocBinnedGPU::FPoolInfoLarge::SetOSAllocationSizes

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 186 · function

```
void FMallocBinnedGPU::FPoolInfoLarge::SetOSAllocationSizes(uint32 InRequestedBytes,UPTRINT InCommittedBytes,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 186–195

```
188 Вызывает CheckCanary(ECanary::LargeAssigned)
189 Вызывает check(InRequestedBytes != 0)
190 Вызывает check(InCommittedBytes >= InRequestedBytes)
192 Записывает в AllocSize значение InRequestedBytes
193 Записывает в OSCommitSize значение InCommittedBytes
194 Записывает в VMSizeDivVirtualSizeAlignment значение InVMSizeDivVirtualSizeAlignment
```

<a id="sym-1193439"></a>

## FMallocBinnedGPU::PoolHashBucket::PoolHashBucket

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 207 · function

```
FMallocBinnedGPU::PoolHashBucket::PoolHashBucket()
```

AST · строки 207–213

```
209 Записывает в BucketIndex значение 0
210 Записывает в FirstPool значение nullptr
211 Записывает в Prev значение this
212 Записывает в Next значение this
```

<a id="sym-1193440"></a>

## FMallocBinnedGPU::PoolHashBucket::Link

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 215 · function

```
void FMallocBinnedGPU::PoolHashBucket::Link(PoolHashBucket * After)
```

AST · строки 215–221

```
217 Записывает в After->Prev значение Prev
218 Записывает в After->Next значение this
219 Записывает в Prev->Next значение After
220 Записывает в this->Prev значение After
```

<a id="sym-1193441"></a>

## FMallocBinnedGPU::PoolHashBucket::Unlink

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 223 · function

```
void FMallocBinnedGPU::PoolHashBucket::Unlink()
```

AST · строки 223–229

```
225 Записывает в Next->Prev значение Prev
226 Записывает в Prev->Next значение Next
227 Записывает в Prev значение this
228 Записывает в Next значение this
```

<a id="sym-1193442"></a>

## FMallocBinnedGPU::Private::OutOfMemory

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 237 · function

```
CA_NO_RETURN void FMallocBinnedGPU::Private::OutOfMemory(uint64 Size,uint32 Alignment=0)
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами Size, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 237–241

```
240 Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
```

<a id="sym-1193443"></a>

## FMallocBinnedGPU::Private::GetOrCreatePoolInfoSmall

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 246 · function

```
FPoolInfoSmall * FMallocBinnedGPU::Private::GetOrCreatePoolInfoSmall(FMallocBinnedGPU & Allocator,uint32 InPoolIndex,uint32 BlockOfBlocksIndex)
```

AST с фрагментами · строки 246–270

```
248 Объявляет — const uint32 InfosPerPage = Allocator.SmallPoolInfosPerPlatformPage;
249 Объявляет — const uint32 InfoOuterIndex = BlockOfBlocksIndex / InfosPerPage;
250 Объявляет — const uint32 InfoInnerIndex = BlockOfBlocksIndex % InfosPerPage;
251 Объявляет — FPoolInfoSmall*& InfoBlock = Allocator.SmallPoolTables[InPoolIndex].PoolInfos[InfoOuterIndex];
252 Если (!InfoBlock)
254   Записывает в InfoBlock значение (FPoolInfoSmall*)FMemory::Malloc(Allocator.ArenaParams.BasePageSize)
255   Вызывает Allocator.MallocedPointers.Add(InfoBlock)
256   Вызывает MBG_STAT(Allocator.BinnedGPUPoolInfoMemory += Allocator.ArenaParams.AllocationGranularity;)
257   Вызывает DefaultConstructItems<FPoolInfoSmall>((void*)InfoBlock, InfosPerPage)
260 Объявляет — FPoolInfoSmall* Result = &InfoBlock[InfoInnerIndex];
262 Объявляет — bool bGuaranteedToBeNew = false;
263 Если (BlockOfBlocksIndex >= Allocator.SmallPoolTables[InPoolIndex].NumEverUsedBlockOfBlocks)
265   Записывает в bGuaranteedToBeNew значение true
266   Записывает в Allocator.SmallPoolTables[InPoolIndex].NumEverUsedBlockOfBlocks значение BlockOfBlocksIndex + 1
268 Вызывает Result->SetCanary(FPoolInfoSmall::ECanary::SmallAssigned, false, bGuaranteedToBeNew)
269 Возвращает Result
```

<a id="sym-1193444"></a>

## FMallocBinnedGPU::Private::GetOrCreatePoolInfoLarge

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 274 · function

```
FPoolInfoLarge * FMallocBinnedGPU::Private::GetOrCreatePoolInfoLarge(FMallocBinnedGPU & Allocator,void * InPtr)
```

AST с фрагментами · строки 274–359

```
279 Объявляет — auto CreatePoolArray = [](FMallocBinnedGPU& LocalAllocator) { uint64 PoolArraySize = LocalAllocator.NumLargePoolsPerPage * sizeof(FPoolInfoLarge); void* Result; Result = FMemory::Malloc(PoolArraySize); LocalAllocator.MallocedPointers.Add(Result); MBG_STAT(LocalAllocator.BinnedGPUPoolInfoMemory += PoolArraySize;) DefaultConstructItems<FPoolInfoLarge>(Result, LocalAllocator.NumLargePoolsPerPage); return (FPoolInfoLarge*)Result; };
292 Объявляет — uint32 BucketIndex;
293 Объявляет — UPTRINT BucketIndexCollision;
294 Объявляет — uint32 PoolIndex;
295 Вызывает Allocator.PtrToPoolMapping.GetHashBucketAndPoolIndices(InPtr, BucketIndex, BucketIndexCollision, PoolIndex)
297 Объявляет — PoolHashBucket* FirstBucket = &Allocator.HashBuckets[BucketIndex];
298 Объявляет — PoolHashBucket* Collision = FirstBucket;
299 Тело цикла — do
301   Если (!Collision->FirstPool)
303     Записывает в Collision->BucketIndex значение BucketIndexCollision
304     Записывает в Collision->FirstPool значение CreatePoolArray(Allocator)
305     Вызывает Collision->FirstPool[PoolIndex].SetCanary(FPoolInfoLarge::ECanary::LargeAssigned, false, true)
306     Возвращает &Collision->FirstPool[PoolIndex]
309   Если (Collision->BucketIndex == BucketIndexCollision)
311     Вызывает Collision->FirstPool[PoolIndex].SetCanary(FPoolInfoLarge::ECanary::LargeAssigned, false, false)
312     Возвращает &Collision->FirstPool[PoolIndex]
315   Записывает в Collision значение Collision->Next
299 Условие продолжения — (Collision != FirstBucket)
319 Если (!Allocator.HashBucketFreeList)
322   Записывает в Allocator.HashBucketFreeList значение (PoolHashBucket*)FMemory::Malloc(Allocator.ArenaParams.AllocationGranularity)
323   Вызывает Allocator.MallocedPointers.Add(Allocator.HashBucketFreeList)
324   Вызывает MBG_STAT(Allocator.BinnedGPUHashMemory += Allocator.ArenaParams.AllocationGranularity;)
327   Цикл — for (UPTRINT i = 0, n = Allocator.ArenaParams.AllocationGranularity / sizeof(PoolHashBucket); i < n; ++i)
329     Вызывает Allocator.HashBucketFreeList->Link(new (Allocator.HashBucketFreeList + i) PoolHashBucket())
333 Объявляет — PoolHashBucket* NextFree = Allocator.HashBucketFreeList->Next;
334 Объявляет — PoolHashBucket* NewBucket = Allocator.HashBucketFreeList;
336 Вызывает NewBucket->Unlink()
338 Если (NextFree == NewBucket)
340   Записывает в NextFree значение nullptr
342 Записывает в Allocator.HashBucketFreeList значение NextFree
344 Если (!NewBucket->FirstPool)
346   Записывает в NewBucket->FirstPool значение CreatePoolArray(Allocator)
347   Вызывает NewBucket->FirstPool[PoolIndex].SetCanary(FPoolInfoLarge::ECanary::LargeAssigned, false, true)
349 Иначе
351   Вызывает NewBucket->FirstPool[PoolIndex].SetCanary(FPoolInfoLarge::ECanary::LargeAssigned, false, false)
354 Записывает в NewBucket->BucketIndex значение BucketIndexCollision
356 Вызывает FirstBucket->Link(NewBucket)
358 Возвращает &NewBucket->FirstPool[PoolIndex]
```

<a id="sym-1193445"></a>

## FMallocBinnedGPU::Private::GetOrCreatePoolInfoLarge::__anonfb3452e30102

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 280 · function

```
FMallocBinnedGPU::Private::GetOrCreatePoolInfoLarge::__anonfb3452e30102(FMallocBinnedGPU& LocalAllocator)
```

Лямбда AST с фрагментами · строки 280–290

```
279 Захват лямбды — []
281 Объявляет — uint64 PoolArraySize = LocalAllocator.NumLargePoolsPerPage * sizeof(FPoolInfoLarge);
283 Объявляет — void* Result;
284 Записывает в Result значение FMemory::Malloc(PoolArraySize)
285 Вызывает LocalAllocator.MallocedPointers.Add(Result)
286 Вызывает MBG_STAT(LocalAllocator.BinnedGPUPoolInfoMemory += PoolArraySize;)
288 Вызывает DefaultConstructItems<FPoolInfoLarge>(Result, LocalAllocator.NumLargePoolsPerPage)
289 Возвращает (FPoolInfoLarge*)Result
```

<a id="sym-1193446"></a>

## FMallocBinnedGPU::Private::FindPoolInfo

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 361 · function

```
FPoolInfoLarge * FMallocBinnedGPU::Private::FindPoolInfo(FMallocBinnedGPU & Allocator,void * InPtr)
```

AST · строки 361–382

```
363 Объявляет — uint32 BucketIndex;
364 Объявляет — UPTRINT BucketIndexCollision;
365 Объявляет — uint32 PoolIndex;
366 Вызывает Allocator.PtrToPoolMapping.GetHashBucketAndPoolIndices(InPtr, BucketIndex, BucketIndexCollision, PoolIndex)
369 Объявляет — PoolHashBucket* FirstBucket = &Allocator.HashBuckets[BucketIndex];
370 Объявляет — PoolHashBucket* Collision = FirstBucket;
371 Тело цикла — do
373   Если (Collision->BucketIndex == BucketIndexCollision)
375     Возвращает &Collision->FirstPool[PoolIndex]
378   Записывает в Collision значение Collision->Next
371 Условие продолжения — (Collision != FirstBucket)
381 Возвращает nullptr
```

<a id="sym-1193447"></a>

## FMallocBinnedGPU::Private::FreeBundles

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 385 · function

```
void FMallocBinnedGPU::Private::FreeBundles(FMallocBinnedGPU & Allocator,FBundleNode * BundlesToRecycle,uint32 InBlockSize,uint32 InPoolIndex)
```

AST с фрагментами · строки 385–465

```
387 Объявляет — FPoolTable& Table = Allocator.SmallPoolTables[InPoolIndex];
389 Объявляет — FBundleNode* Bundle = BundlesToRecycle;
390 Цикл с условием — while (Bundle)
392   Объявляет — FBundleNode* NextBundle = Bundle->NextBundle;
394   Объявляет — FBundleNode* Node = Bundle;
395   Тело цикла — do
397     Объявляет — FBundleNode* NextNode = Node->NextNodeInCurrentBundle;
399     Объявляет — uint32 OutBlockOfBlocksIndex;
401     Объявляет — void *GPUNode = ((FGPUMemoryBlockProxy*)Node)->GPUMemory;
402     Вызывает check(GPUNode)
403     Объявляет — void* BasePtrOfNode = Allocator.BlockOfBlocksPointerFromContainedPtr(GPUNode, Allocator.SmallPoolTables[InPoolIndex].PagesPlatformForBlockOfBlocks, OutBlockOfBlocksIndex);
404     Объявляет — uint32 BlockWithinIndex = (((uint8*)GPUNode) - ((uint8*)BasePtrOfNode)) / Allocator.SmallPoolTables[InPoolIndex].BlockSize;
406     Объявляет — FPoolInfoSmall* NodePoolBlock = Allocator.SmallPoolTables[InPoolIndex].PoolInfos[OutBlockOfBlocksIndex / Allocator.SmallPoolInfosPerPlatformPage];
407     Если (!NodePoolBlock)
409       Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinnedGPU Attempt to free an unrecognized small block %p", GPUNode)
411     Объявляет — FPoolInfoSmall* NodePool = &NodePoolBlock[OutBlockOfBlocksIndex % Allocator.SmallPoolInfosPerPlatformPage];
413     Вызывает NodePool->CheckCanary(FPoolInfoSmall::ECanary::SmallAssigned)
415     Объявляет — bool bWasExhaused = !NodePool->FirstFreeProxy;
418     Объявляет — FFreeBlock* Free = (FFreeBlock*)Node;
419     Записывает в Free->NumFreeBlocks значение 1
420     Записывает в Free->NextFreeBlock значение NodePool->FirstFreeProxy
421     Записывает в Free->BlockSizeShifted значение (InBlockSize >> Allocator.ArenaParams.MinimumAlignmentShift)
422     Записывает в Free->Canary значение FFreeBlock::CANARY_VALUE
423     Записывает в Free->PoolIndex значение InPoolIndex
424     Записывает в NodePool->FirstFreeProxy значение Free
427     Вызывает check(NodePool->Taken >= 1)
428     Если (--NodePool->Taken == 0)
430       Вызывает NodePool->SetCanary(FPoolInfoSmall::ECanary::SmallUnassigned, true, false)
431       Вызывает Table.BlockOfBlockAllocationBits.FreeBit(OutBlockOfBlocksIndex)
433       Объявляет — uint64 AllocSize = static_cast<uint64>(Allocator.SmallPoolTables[InPoolIndex].PagesPlatformForBlockOfBlocks) * Allocator.ArenaParams.AllocationGranularity;
435       Если (!bWasExhaused)
437         Вызывает Table.BlockOfBlockIsExhausted.AllocBit(OutBlockOfBlocksIndex)
440       Вызывает Allocator.Decommit(InPoolIndex, BasePtrOfNode, AllocSize)
441       Вызывает MBG_STAT(Allocator.BinnedGPUAllocatedOSSmallPoolMemory -= AllocSize;)
444       Объявляет — int64 TotalFree = 0;
445       Тело цикла — do
447         Объявляет — FFreeBlock* NextFree = Free->NextFreeBlock;
448         Операция — delete (FGPUMemoryBlockProxy*)Free
449         Обновляет TotalFree операцией += с sizeof(FGPUMemoryBlockProxy)
450         Записывает в Free значение NextFree
445       Условие продолжения — (Free)
452       Записывает в MBG_STAT(Allocator.GPUProxyMemory -= TotalFree;) NodePool->FirstFreeProxy значение nullptr
455     Иначе
455       Если (bWasExhaused)
457         Вызывает Table.BlockOfBlockIsExhausted.FreeBit(OutBlockOfBlocksIndex)
460     Записывает в Node значение NextNode
395   Условие продолжения — (Node)
463   Записывает в Bundle значение NextBundle
```

<a id="sym-1193448"></a>

## FMallocBinnedGPU::PushNewPoolToFront

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 470 · function

```
FMallocBinnedGPU::FPoolInfoSmall * FMallocBinnedGPU::PushNewPoolToFront(FMallocBinnedGPU & Allocator,uint32 InBlockSize,uint32 InPoolIndex,uint32 & OutBlockOfBlocksIndex)
```

AST с фрагментами · строки 470–510

```
472 Объявляет — FMallocBinnedGPU::FPoolTable& Table = Allocator.SmallPoolTables[InPoolIndex];
473 Объявляет — const uint32 BlockOfBlocksSize = Allocator.ArenaParams.AllocationGranularity * Table.PagesPlatformForBlockOfBlocks;
477 Объявляет — uint32 BlockOfBlocksIndex = Table.BlockOfBlockAllocationBits.AllocBit();
478 Если (BlockOfBlocksIndex == MAX_uint32)
480   Вызывает Private::OutOfMemory(InBlockSize + 1)
482 Объявляет — uint8* FreePtr = BlockPointerFromIndecies(InPoolIndex, BlockOfBlocksIndex, BlockOfBlocksSize);
484 Вызывает Allocator.Commit(InPoolIndex, FreePtr, BlockOfBlocksSize)
485 Объявляет — uint64 EndOffset = UPTRINT(FreePtr + BlockOfBlocksSize) - UPTRINT(PoolBasePtr(InPoolIndex));
486 Если (EndOffset > Table.UnusedAreaOffsetLow)
488   Записывает в Table.UnusedAreaOffsetLow значение EndOffset
491 Объявляет — FGPUMemoryBlockProxy* Proxy = new FGPUMemoryBlockProxy(FreePtr);
492 Вызывает MBG_STAT(Allocator.GPUProxyMemory += sizeof(FGPUMemoryBlockProxy);)
495 Объявляет — FFreeBlock* Free = new ((void*)Proxy) FFreeBlock(BlockOfBlocksSize, InBlockSize, InPoolIndex, Allocator.ArenaParams.MinimumAlignmentShift);
498 Вызывает MBG_STAT(BinnedGPUAllocatedOSSmallPoolMemory += (int64)BlockOfBlocksSize;)
499 Вызывает check(IsAligned(FreePtr, Allocator.ArenaParams.AllocationGranularity))
501 Объявляет — FPoolInfoSmall* Result = Private::GetOrCreatePoolInfoSmall(*this, InPoolIndex, BlockOfBlocksIndex);
502 Вызывает Result->CheckCanary(FPoolInfoSmall::ECanary::SmallAssigned)
503 Записывает в Result->Taken значение 0
504 Записывает в Result->FirstFreeProxy значение Free
505 Вызывает Table.BlockOfBlockIsExhausted.FreeBit(BlockOfBlocksIndex)
507 Записывает в OutBlockOfBlocksIndex значение BlockOfBlocksIndex
509 Возвращает Result
```

<a id="sym-1193449"></a>

## FMallocBinnedGPU::GetFrontPool

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 512 · function

```
FMallocBinnedGPU::FPoolInfoSmall * FMallocBinnedGPU::GetFrontPool(FPoolTable & Table,uint32 InPoolIndex,uint32 & OutBlockOfBlocksIndex)
```

AST · строки 512–520

```
514 Записывает в OutBlockOfBlocksIndex значение Table.BlockOfBlockIsExhausted.NextAllocBit()
515 Если (OutBlockOfBlocksIndex == MAX_uint32)
517   Возвращает nullptr
519 Возвращает Private::GetOrCreatePoolInfoSmall(*this, InPoolIndex, OutBlockOfBlocksIndex)
```

<a id="sym-1193450"></a>

## FMallocBinnedGPU::FMallocBinnedGPU

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 523 · function

```
FMallocBinnedGPU::FMallocBinnedGPU()
```

AST с фрагментами · строки 523–552

```
524 Инициализирует — : HashBucketFreeList(nullptr)
526 Вызывает MBG_STAT(ConsolidatedMemory = 0;)
527 Вызывает MBG_STAT(GPUProxyMemory = 0;)
529 Записывает в ArenaParams.BasePageSize значение 4096
530 Записывает в ArenaParams.AllocationGranularity значение FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
532 Записывает в ArenaParams.ReserveVM значение [](SIZE_T Size) -> FPlatformMemory::FPlatformVirtualMemoryBlock { return FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()); }
537 Записывает в ArenaParams.LargeBlockAlloc значение [](SIZE_T Size, SIZE_T Alignment, SIZE_T& OutCommitSize, uint32& OutVMSizeDivVirtualSizeAlignment) -> void* { FPlatformMemory::FPlatformVirtualMemoryBlock Block = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(Size, Alignment); check(IsAligned(Block.GetVirtualPointer(), Alignment)); OutCommitSize = Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()); Block.Commit(0, OutCommitSize); OutVMSizeDivVirtualSizeAlignment = Block.GetActualSizeInPages(); return Block.GetVirtualPointer(); }
546 Записывает в ArenaParams.LargeBlockFree значение [](void* Ptr, uint32 VMSizeDivVirtualSizeAlignment) { FPlatformMemory::FPlatformVirtualMemoryBlock Block(Ptr, VMSizeDivVirtualSizeAlignment); Block.FreeVirtual(); }
```

<a id="sym-1193451"></a>

## FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30202

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 533 · function

```
FPlatformMemory::FPlatformVirtualMemoryBlock FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30202(SIZE_T Size)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — []
534 Возвращает FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment())
```

<a id="sym-1193452"></a>

## FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30302

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 538 · function

```
void * FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30302(SIZE_T Size, SIZE_T Alignment, SIZE_T& OutCommitSize, uint32& OutVMSizeDivVirtualSizeAlignment)
```

Лямбда AST · строки 538–545

```
537 Захват лямбды — []
539 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(Size, Alignment);
540 Вызывает check(IsAligned(Block.GetVirtualPointer(), Alignment))
541 Записывает в OutCommitSize значение Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment())
542 Вызывает Block.Commit(0, OutCommitSize)
543 Записывает в OutVMSizeDivVirtualSizeAlignment значение Block.GetActualSizeInPages()
544 Возвращает Block.GetVirtualPointer()
```

<a id="sym-1193453"></a>

## FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30402

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 547 · function

```
FMallocBinnedGPU::FMallocBinnedGPU::__anonfb3452e30402(void* Ptr, uint32 VMSizeDivVirtualSizeAlignment)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — []
548 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block(Ptr, VMSizeDivVirtualSizeAlignment);
549 Вызывает Block.FreeVirtual()
```

<a id="sym-1193454"></a>

## FMallocBinnedGPU::InitMallocBinned

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 554 · function

```
void FMallocBinnedGPU::InitMallocBinned()
```

AST с фрагментами · строки 554–774

```
556 Записывает в ArenaParams.MinimumAlignment значение uint32(1) << ArenaParams.MinimumAlignmentShift
557 Вызывает check(sizeof(FBundleNode) <= ArenaParams.MinimumAlignment)
559 Записывает в ArenaParams.MaxMemoryPerBlockSize значение uint64(1) << ArenaParams.MaxMemoryPerBlockSizeShift
561 Вызывает check(ArenaParams.BasePageSize % sizeof(FPoolInfoLarge) == 0)
562 Записывает в NumLargePoolsPerPage значение ArenaParams.BasePageSize / sizeof(FPoolInfoLarge)
563 Вызывает PtrToPoolMapping.Init(ArenaParams.BasePageSize, NumLargePoolsPerPage, ArenaParams.AddressLimit)
565 Вызывает checkf(FMath::IsPowerOfTwo(ArenaParams.AllocationGranularity), TEXT("OS page size must be a power of two"))
566 Вызывает checkf(FMath::IsPowerOfTwo(ArenaParams.BasePageSize), TEXT("OS page size must be a power of two"))
567 Вызывает check(ArenaParams.PoolCount <= 256)
571 Объявляет — TArray<FSizeTableEntry> SizeTable;
573 Если (ArenaParams.bUseStandardSmallPoolSizes)
575   Вызывает SizeTable.AddZeroed(UE_MBC_NUM_LISTED_SMALL_POOLS + ArenaParams.MaxStandardPoolSize / ArenaParams.BasePageSize)
576   Записывает в ArenaParams.PoolCount значение FSizeTableEntry::FillSizeTable(ArenaParams.AllocationGranularity, &SizeTable[0], ArenaParams.BasePageSize, ArenaParams.MaxStandardPoolSize, ArenaParams.BasePageSize)
577   Вызывает SizeTable.RemoveAt(ArenaParams.PoolCount, SizeTable.Num() - ArenaParams.PoolCount)
579 Иначе
581   Записывает в ArenaParams.PoolCount значение 0
583 Перебор — for (uint32 Size : ArenaParams.AdditionalBlockSizes)
585   Если (Size > ArenaParams.BasePageSize)
587     Вызывает check(Size % 4096 == 0)
588     Вызывает check(Size / 4096 <= std::numeric_limits<uint8>::max()) // Make sure we don't try to allocate more pages than fits in our counter. SizeTable.Emplace(Size, ArenaParams.AllocationGranularity, (uint8)(Size / 4096), ArenaParams.BasePageSize)
591   Иначе
594     Вызывает SizeTable.Emplace(Size, ArenaParams.AllocationGranularity, (uint8)1, ArenaParams.BasePageSize)
596   Операция — ArenaParams.PoolCount++
598 Если (ArenaParams.AdditionalBlockSizes.Num())
600   Вызывает Algo::Sort(SizeTable)
602 Вызывает check(ArenaParams.PoolCount == SizeTable.Num())
603 Вызывает check(SizeTable.Num() < 256)
604 Записывает в ArenaParams.MaxPoolSize значение SizeTable[ArenaParams.PoolCount - 1].BinSize
606 Вызывает check(ArenaParams.BasePageSize % sizeof(FPoolInfoSmall) == 0)
607 Записывает в SmallPoolInfosPerPlatformPage значение ArenaParams.BasePageSize / sizeof(FPoolInfoSmall)
609 Вызывает GGlobalRecycler.Init(ArenaParams.PoolCount)
610 Вызывает SmallPoolTables.AddDefaulted(ArenaParams.PoolCount)
611 Вызывает SmallBlockSizesReversedShifted.AddDefaulted(ArenaParams.PoolCount)
612 Вызывает PoolBaseVMPtr.AddDefaulted(ArenaParams.PoolCount)
613 Вызывает PoolBaseVMBlocks.AddDefaulted(ArenaParams.PoolCount)
614 Вызывает MemSizeToIndex.AddDefaulted(1 + (ArenaParams.MaxPoolSize >> ArenaParams.MinimumAlignmentShift))
616 Записывает в ArenaParams.MaximumAlignmentForSmallBlock значение ArenaParams.MinimumAlignment
617 Вызывает check(ArenaParams.MaximumAlignmentForSmallBlock > 0)
619 Цикл — for (uint32 Index = 0; Index < ArenaParams.PoolCount; ++Index)
621   Вызывает checkf(Index == 0 || SizeTable[Index - 1].BinSize < SizeTable[Index].BinSize, TEXT("Small block sizes must be strictly increasing"))
622   Вызывает checkf(SizeTable[Index].BinSize % ArenaParams.MinimumAlignment == 0, TEXT("Small block size must be a multiple of ArenaParams.MinimumAlignment"))
625   Цикл с условием — while (ArenaParams.MaximumAlignmentForSmallBlock < ArenaParams.AllocationGranularity && IsAligned(SizeTable[Index].BinSize, ArenaParams.MaximumAlignmentForSmallBlock * 2))
627     Обновляет ArenaParams.MaximumAlignmentForSmallBlock операцией *= с 2
630   Записывает в SmallPoolTables[Index].BlockSize значение SizeTable[Index].BinSize
631   Записывает в SmallPoolTables[Index].PagesPlatformForBlockOfBlocks значение SizeTable[Index].NumMemoryPagesPerBlock
633   Записывает в SmallPoolTables[Index].UnusedAreaOffsetLow значение 0
634   Записывает в SmallPoolTables[Index].NumEverUsedBlockOfBlocks значение 0
636   Объявляет — int64 TotalNumberOfBlocksOfBlocks = ArenaParams.MaxMemoryPerBlockSize / (SizeTable[Index].NumMemoryPagesPerBlock * ArenaParams.AllocationGranularity);
638   Объявляет — int64 MaxPoolInfoMemory = sizeof(FPoolInfoSmall**) * (TotalNumberOfBlocksOfBlocks + SmallPoolInfosPerPlatformPage - 1) / SmallPoolInfosPerPlatformPage;
639   Записывает в SmallPoolTables[Index].PoolInfos значение (FPoolInfoSmall**)FMemory::Malloc(MaxPoolInfoMemory)
640   Вызывает MallocedPointers.Add(SmallPoolTables[Index].PoolInfos)
642   Вызывает FMemory::Memzero(SmallPoolTables[Index].PoolInfos, MaxPoolInfoMemory)
643   Вызывает MBG_STAT(BinnedGPUPoolInfoMemory += MaxPoolInfoMemory;)
646   Объявляет — int64 AllocationSize = FBitTree::GetMemoryRequirements(TotalNumberOfBlocksOfBlocks);
649   Объявляет — void *Bits = FMemory::Malloc(AllocationSize);
650   Вызывает MallocedPointers.Add(Bits)
651   Вызывает check(Bits)
652   Вызывает MBG_STAT(BinnedGPUFreeBitsMemory += AllocationSize;)
653   Вызывает SmallPoolTables[Index].BlockOfBlockAllocationBits.FBitTreeInit(TotalNumberOfBlocksOfBlocks, Bits, AllocationSize, false)
656   Объявляет — void *Bits = FMemory::Malloc(AllocationSize);
657   Вызывает MallocedPointers.Add(Bits)
658   Вызывает check(Bits)
659   Вызывает MBG_STAT(BinnedGPUFreeBitsMemory += AllocationSize;)
660   Вызывает SmallPoolTables[Index].BlockOfBlockIsExhausted.FBitTreeInit(TotalNumberOfBlocksOfBlocks, Bits, AllocationSize, true)
667 Объявляет — uint8* IndexEntry = &MemSizeToIndex[0];
668 Объявляет — uint32 PoolIndex = 0;
669 Цикл — for (uint32 Index = 0; Index != 1 + (ArenaParams.MaxPoolSize >> ArenaParams.MinimumAlignmentShift); ++Index)
672   Объявляет — uint32 BlockSize = Index << ArenaParams.MinimumAlignmentShift;
673   Цикл с условием — while (SizeTable[PoolIndex].BinSize < BlockSize)
675     Операция — ++PoolIndex
676     Вызывает check(PoolIndex != ArenaParams.PoolCount)
678   Вызывает check(PoolIndex < 256)
679   Записывает в *IndexEntry++ значение uint8(PoolIndex)
683 Цикл — for (uint32 Index = 0; Index != ArenaParams.PoolCount; ++Index)
685   Объявляет — uint32 Partner = ArenaParams.PoolCount - Index - 1;
686   Записывает в SmallBlockSizesReversedShifted[Index] значение (SizeTable[Partner].BinSize >> ArenaParams.MinimumAlignmentShift)
688 Объявляет — uint64 MaxHashBuckets = PtrToPoolMapping.GetMaxHashBuckets();
691 Объявляет — int64 HashAllocSize = MaxHashBuckets * sizeof(PoolHashBucket);
692 Записывает в HashBuckets значение (PoolHashBucket*)FMemory::Malloc(HashAllocSize)
693 Вызывает MallocedPointers.Add(HashBuckets)
695 Вызывает MBG_STAT(BinnedGPUHashMemory += HashAllocSize;)
696 Вызывает verify(HashBuckets)
699 Вызывает DefaultConstructItems<PoolHashBucket>(HashBuckets, MaxHashBuckets)
701 Объявляет — uint8* BinnedGPUBaseVMPtr;
702 Если (!ArenaParams.bUseSeparateVMPerPool)
704   Записывает в PoolBaseVMBlock значение ArenaParams.ReserveVM(ArenaParams.PoolCount * ArenaParams.MaxMemoryPerBlockSize)
705   Записывает в BinnedGPUBaseVMPtr значение (uint8*)PoolBaseVMBlock.GetVirtualPointer()
707 Иначе
709   Записывает в BinnedGPUBaseVMPtr значение nullptr
711 Цикл — for (uint32 Index = 0; Index < ArenaParams.PoolCount; ++Index)
713   Объявляет — uint8* NewVM;
714   Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock NewBlock;
715   Если (BinnedGPUBaseVMPtr)
717     Записывает в NewVM значение BinnedGPUBaseVMPtr
718     Обновляет BinnedGPUBaseVMPtr операцией += с ArenaParams.MaxMemoryPerBlockSize
720   Иначе
722     Записывает в NewBlock значение ArenaParams.ReserveVM(ArenaParams.MaxMemoryPerBlockSize)
723     Записывает в NewVM значение (uint8*)NewBlock.GetVirtualPointer()
727   Если (Index && NewVM < PoolBaseVMPtr[Index - 1])
729     Объявляет — uint32 InsertIndex = 0;
730     Цикл — for (; InsertIndex < Index; ++InsertIndex)
732       Если (NewVM < PoolBaseVMPtr[InsertIndex])
734         Выходит из ближайшего цикла или switch — break;
737     Вызывает check(InsertIndex < Index)
738     Цикл — for (uint32 MoveIndex = Index; MoveIndex > InsertIndex; --MoveIndex)
740       Записывает в PoolBaseVMPtr[MoveIndex] значение PoolBaseVMPtr[MoveIndex - 1]
741       Записывает в PoolBaseVMBlocks[MoveIndex] значение PoolBaseVMBlocks[MoveIndex - 1]
743     Записывает в PoolBaseVMPtr[InsertIndex] значение NewVM
744     Записывает в PoolBaseVMBlocks[InsertIndex] значение NewBlock
746   Иначе
748     Записывает в PoolBaseVMPtr[Index] значение NewVM
749     Записывает в PoolBaseVMBlocks[Index] значение NewBlock
752 Записывает в HighestPoolBaseVMPtr значение PoolBaseVMPtr[ArenaParams.PoolCount - 1]
753 Объявляет — uint64 TotalGaps = 0;
754 Цикл — for (uint32 Index = 0; Index < uint32(ArenaParams.PoolCount - 1); ++Index)
756   Вызывает check(PoolBaseVMPtr[Index + 1] > PoolBaseVMPtr[Index])
757   Вызывает check(PoolBaseVMPtr[Index + 1] >= PoolBaseVMPtr[Index] + ArenaParams.MaxMemoryPerBlockSize)
758   Обновляет TotalGaps операцией += с PoolBaseVMPtr[Index + 1] - (PoolBaseVMPtr[Index] + ArenaParams.MaxMemoryPerBlockSize)
760 Если (TotalGaps == 0)
762   Записывает в PoolSearchDiv значение 0
764 Иначе
764   Если (TotalGaps < ArenaParams.MaxMemoryPerBlockSize)
766     Вызывает check(ArenaParams.bUseSeparateVMPerPool)
767     Записывает в PoolSearchDiv значение ArenaParams.MaxMemoryPerBlockSize
769   Иначе
771     Вызывает check(ArenaParams.bUseSeparateVMPerPool)
772     Записывает в PoolSearchDiv значение ArenaParams.MaxMemoryPerBlockSize + ((TotalGaps + ArenaParams.PoolCount - 2) / (ArenaParams.PoolCount - 1))
```

<a id="sym-1193455"></a>

## FMallocBinnedGPU::Commit

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 776 · function

```
void FMallocBinnedGPU::Commit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

AST · строки 776–786

```
778 Если (!ArenaParams.bUseSeparateVMPerPool)
780   Вызывает PoolBaseVMBlock.CommitByPtr(Ptr, Size)
782 Иначе
784   Вызывает PoolBaseVMBlocks[InPoolIndex].CommitByPtr(Ptr, Size)
```

<a id="sym-1193456"></a>

## FMallocBinnedGPU::Decommit

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 787 · function

```
void FMallocBinnedGPU::Decommit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

AST · строки 787–797

```
789 Если (!ArenaParams.bUseSeparateVMPerPool)
791   Вызывает PoolBaseVMBlock.DecommitByPtr(Ptr, Size)
793 Иначе
795   Вызывает PoolBaseVMBlocks[InPoolIndex].DecommitByPtr(Ptr, Size)
```

<a id="sym-1193457"></a>

## FMallocBinnedGPU::~FMallocBinnedGPU

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 800 · function

```
FMallocBinnedGPU::~FMallocBinnedGPU()
```

AST с фрагментами · строки 800–844

```
802 Объявляет — UE::TUniqueLock Lock(Mutex);
803 Объявляет — UE::TUniqueLock Lock2(GetFreeBlockListsRegistrationMutex());
805 Вызывает MBG_STAT( UE_CLOGF(BinnedGPUAllocatedOSSmallPoolMemory > 0, LogCore, Error, "FMallocBinnedGPU leaked small block memory: %fmb", ((double)BinnedGPUAllocatedOSSmallPoolMemory) / (1024.0f * 1024.0f))
807 Вызывает UE_CLOGF(BinnedGPUAllocatedLargePoolMemoryWAlignment > 0, LogCore, Error, "FMallocBinnedGPU leaked large block memory: %fmb", ((double)BinnedGPUAllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f))
808 Фрагмент с неоднозначным синтаксисом — )
809 Перебор — for (FPerThreadFreeBlockLists* Lists : GetRegisteredFreeBlockLists())
811   Если (Lists)
813     Цикл — for (int32 PoolIndex = 0; PoolIndex != ArenaParams.PoolCount; ++PoolIndex)
815       Объявляет — FBundleNode* Bundles = Lists->PopBundles(PoolIndex);
816       Если (Bundles)
818         Вызывает Private::FreeBundles(*this, Bundles, PoolIndexToBlockSize(PoolIndex), PoolIndex)
821     Операция — delete Lists
825 Если (ArenaParams.bUseSeparateVMPerPool)
827   Цикл — for (int32 PoolIndex = 0; PoolIndex != ArenaParams.PoolCount; ++PoolIndex)
829     Вызывает PoolBaseVMBlocks[PoolIndex].FreeVirtual()
832 Иначе
834   Вызывает PoolBaseVMBlock.FreeVirtual()
838 Перебор — for (void* Ptr : MallocedPointers)
840   Вызывает FMemory::Free(Ptr)
843 Вызывает FPlatformTLS::FreeTlsSlot(BinnedGPUTlsSlot)
```

<a id="sym-1193458"></a>

## FMallocBinnedGPU::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 846 · function

```
bool FMallocBinnedGPU::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 846–849

```
848 Возвращает true
```

<a id="sym-1193459"></a>

## FMallocBinnedGPU::MallocExternal

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 851 · function

```
void * FMallocBinnedGPU::MallocExternal(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 851–936

```
853 Вызывает check(FMath::IsPowerOfTwo(Alignment))
854 Вызывает checkf(DEFAULT_ALIGNMENT <= ArenaParams.MinimumAlignment, TEXT("DEFAULT_ALIGNMENT is assumed to be zero"))
856 Если (AdjustSmallBlockSizeForAlignment(Size, Alignment))
858   Объявляет — uint32 PoolIndex = BoundSizeToPoolIndex(Size);
859   Объявляет — FPerThreadFreeBlockLists* Lists = ArenaParams.bPerThreadCaches ? FPerThreadFreeBlockLists::Get(BinnedGPUTlsSlot) : nullptr;
860   Если (Lists)
862     Если (Lists->ObtainRecycledPartial(ArenaParams, GGlobalRecycler, PoolIndex))
864       Если (void* Result = Lists->Malloc(*this, PoolIndex))
866         Объявляет — uint32 BlockSize = PoolIndexToBlockSize(PoolIndex);
867         Обновляет Lists->AllocatedMemory операцией += с BlockSize
868         Вызывает checkSlow(IsAligned(Result, Alignment))
869         Возвращает Result
874   Объявляет — UE::TUniqueLock Lock(Mutex);
877   Объявляет — FPoolTable& Table = SmallPoolTables[PoolIndex];
879   Объявляет — uint32 BlockOfBlocksIndex = MAX_uint32;
880   Объявляет — FPoolInfoSmall* Pool = GetFrontPool(Table, PoolIndex, BlockOfBlocksIndex);
881   Если (!Pool)
883     Записывает в Pool значение PushNewPoolToFront(*this, Table.BlockSize, PoolIndex, BlockOfBlocksIndex)
886   Объявляет — const uint32 BlockOfBlocksSize = ArenaParams.AllocationGranularity * Table.PagesPlatformForBlockOfBlocks;
887   Объявляет — uint8* BlockOfBlocksPtr = BlockPointerFromIndecies(PoolIndex, BlockOfBlocksIndex, BlockOfBlocksSize);
889   Объявляет — void* Result = Pool->AllocateRegularBlock(*this, ArenaParams.MinimumAlignmentShift);
890   Вызывает MBG_STAT(BinnedGPUAllocatedSmallPoolMemory += PoolIndexToBlockSize(PoolIndex);)
891   Если (ArenaParams.EmptyCacheAllocExtra)
893     Если (Lists)
896       Цикл — for (int32 Index = 0; Index < ArenaParams.EmptyCacheAllocExtra && Pool->HasFreeRegularBlock(); Index++)
898         Если (!Lists->Free(*this, Result, PoolIndex, Table.BlockSize, ArenaParams))
900           Выходит из ближайшего цикла или switch — break;
902         Записывает в Result значение Pool->AllocateRegularBlock(*this, ArenaParams.MinimumAlignmentShift)
906   Если (!Pool->HasFreeRegularBlock())
908     Вызывает Table.BlockOfBlockIsExhausted.AllocBit(BlockOfBlocksIndex)
910   Вызывает checkSlow(IsAligned(Result, Alignment))
911   Возвращает Result
914 Объявляет — uint32 VMSizeDivVirtualSizeAlignment = 0;
915 Объявляет — SIZE_T CommitSize = 0;
916 Объявляет — void* Result = ArenaParams.LargeBlockAlloc(Size, Alignment, CommitSize, VMSizeDivVirtualSizeAlignment);
918 Вызывает UE_CLOGF(!IsAligned(Result, Alignment), LogMemory, Fatal, "FMallocBinnedGPU alignment was too large for OS. Alignment=%d   Ptr=%p", Alignment, Result)
920 Если (!Result)
922   Вызывает Private::OutOfMemory(Size)
924 Вызывает check(IsOSAllocation(Result))
925 Объявляет — UE::TUniqueLock Lock(Mutex);
927 Вызывает MBG_STAT(BinnedGPUAllocatedLargePoolMemory += (int64)Size;)
928 Вызывает MBG_STAT(BinnedGPUAllocatedLargePoolMemoryWAlignment += CommitSize;)
931 Объявляет — FPoolInfoLarge* Pool = Private::GetOrCreatePoolInfoLarge(*this, Result);
932 Вызывает check(Size > 0 && Size <= CommitSize && CommitSize >= ArenaParams.BasePageSize)
933 Вызывает Pool->SetOSAllocationSizes(Size, CommitSize, VMSizeDivVirtualSizeAlignment)
935 Возвращает Result
```

<a id="sym-1193460"></a>

## FMallocBinnedGPU::FreeExternal

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 940 · function

```
void FMallocBinnedGPU::FreeExternal(void * Ptr)
```

AST с фрагментами · строки 940–999

```
942 Объявляет — uint64 PoolIndex = PoolIndexFromPtr(Ptr);
943 Если (PoolIndex < ArenaParams.PoolCount)
945   Вызывает check(Ptr)
946   Объявляет — uint32 BlockSize = PoolIndexToBlockSize(PoolIndex);
948   Объявляет — FBundleNode* BundlesToRecycle = nullptr;
949   Объявляет — FPerThreadFreeBlockLists* Lists = ArenaParams.bPerThreadCaches ? FPerThreadFreeBlockLists::Get(BinnedGPUTlsSlot) : nullptr;
950   Если (Lists)
952     Записывает в BundlesToRecycle значение Lists->RecycleFullBundle(ArenaParams, GGlobalRecycler, PoolIndex)
953     Объявляет — bool bPushed = Lists->Free(*this, Ptr, PoolIndex, BlockSize, ArenaParams);
954     Вызывает check(bPushed)
955     Обновляет Lists->AllocatedMemory операцией -= с BlockSize
957   Иначе
959     Записывает в BundlesToRecycle значение (FBundleNode*)new FGPUMemoryBlockProxy(Ptr)
960     Вызывает MBG_STAT(GPUProxyMemory += sizeof(FGPUMemoryBlockProxy);)
961     Записывает в BundlesToRecycle->NextNodeInCurrentBundle значение nullptr
963   Если (BundlesToRecycle)
965     Записывает в BundlesToRecycle->NextBundle значение nullptr
966     Объявляет — UE::TUniqueLock Lock(Mutex);
967     Вызывает Private::FreeBundles(*this, BundlesToRecycle, BlockSize, PoolIndex)
968     Если (!Lists)
971       Вызывает MBG_STAT(BinnedGPUAllocatedSmallPoolMemory -= ((int64)(BlockSize));)
975 Иначе
975   Если (Ptr)
977     Объявляет — uint32 VMSizeDivVirtualSizeAlignment;
980     Объявляет — UE::TUniqueLock Lock(Mutex);
981     Объявляет — FPoolInfoLarge* Pool = Private::FindPoolInfo(*this, Ptr);
982     Если (!Pool)
984       Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinnedGPU Attempt to free an unrecognized block %p", Ptr)
986     Объявляет — UPTRINT PoolOsCommittedBytes = Pool->GetOsCommittedBytes();
987     Объявляет — UPTRINT PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
988     Записывает в VMSizeDivVirtualSizeAlignment значение Pool->GetOsVMSizeDivVirtualSizeAlignment()
990     Вызывает MBG_STAT(BinnedGPUAllocatedLargePoolMemory -= ((int64)PoolOSRequestedBytes);)
991     Вызывает MBG_STAT(BinnedGPUAllocatedLargePoolMemoryWAlignment -= ((int64)PoolOsCommittedBytes);)
993     Вызывает checkf(PoolOSRequestedBytes <= PoolOsCommittedBytes, TEXT("FMallocBinnedGPU::FreeExternal %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsCommittedBytes))
994     Вызывает Pool->SetCanary(FPoolInfoLarge::ECanary::LargeUnassigned, true, false)
997     Вызывает ArenaParams.LargeBlockFree(Ptr, VMSizeDivVirtualSizeAlignment)
```

<a id="sym-1193461"></a>

## FMallocBinnedGPU::GetAllocationSizeExternal

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1001 · function

```
bool FMallocBinnedGPU::GetAllocationSizeExternal(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 1001–1025

```
1003 Объявляет — uint64 PoolIndex = PoolIndexFromPtr(Ptr);
1004 Если (PoolIndex < ArenaParams.PoolCount)
1006   Вызывает check(Ptr)
1007   Записывает в SizeOut значение PoolIndexToBlockSize(PoolIndex)
1008   Возвращает true
1010 Если (!Ptr)
1012   Возвращает false
1014 Объявляет — UE::TUniqueLock Lock(Mutex);
1015 Объявляет — FPoolInfoLarge* Pool = Private::FindPoolInfo(*this, Ptr);
1016 Если (!Pool)
1018   Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinnedGPU Attempt to GetAllocationSizeExternal an unrecognized block %p", Ptr)
1020 Объявляет — UPTRINT PoolOsBytes = Pool->GetOsCommittedBytes();
1021 Объявляет — uint32 PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
1022 Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinnedGPU::GetAllocationSizeExternal %d %d"), int32(PoolOSRequestedBytes), int32(PoolOsBytes))
1023 Записывает в SizeOut значение PoolOsBytes
1024 Возвращает true
```

<a id="sym-1193462"></a>

## FMallocBinnedGPU::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1027 · function

```
bool FMallocBinnedGPU::ValidateHeap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1027–1032

```
1031 Возвращает true
```

<a id="sym-1193463"></a>

## FMallocBinnedGPU::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1034 · function

```
const TCHAR * FMallocBinnedGPU::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "BinnedGPU". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1037

```
1036 Возвращает TEXT("BinnedGPU")
```

<a id="sym-1193464"></a>

## FMallocBinnedGPU::FlushCurrentThreadCache

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1039 · function

```
void FMallocBinnedGPU::FlushCurrentThreadCache()
```

AST · строки 1039–1072

```
1041 Объявляет — double StartTimeInner = FPlatformTime::Seconds();
1042 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocBinnedGPU_FlushCurrentThreadCache)
1043 Объявляет — FPerThreadFreeBlockLists* Lists = FPerThreadFreeBlockLists::Get(BinnedGPUTlsSlot);
1045 Объявляет — double WaitForMutexTime = 0.0;
1046 Объявляет — double WaitForMutexAndTrimTime = 0.0;
1048 Если (Lists)
1050   Объявляет — UE::TUniqueLock Lock(Mutex);
1051   Записывает в WaitForMutexTime значение FPlatformTime::Seconds() - StartTimeInner
1052   Цикл — for (int32 PoolIndex = 0; PoolIndex != ArenaParams.PoolCount; ++PoolIndex)
1054     Объявляет — FBundleNode* Bundles = Lists->PopBundles(PoolIndex);
1055     Если (Bundles)
1057       Вызывает Private::FreeBundles(*this, Bundles, PoolIndexToBlockSize(PoolIndex), PoolIndex)
1060   Записывает в WaitForMutexAndTrimTime значение FPlatformTime::Seconds() - StartTimeInner
1064 Если (WaitForMutexTime > 0.02f)
1066   Вызывает UE_LOGF(LogMemory, Warning, "FMallocBinnedGPU took %6.2fms to wait for mutex for trim.", WaitForMutexTime * 1000.0f)
1068 Если (WaitForMutexAndTrimTime > 0.02f)
1070   Вызывает UE_LOGF(LogMemory, Warning, "FMallocBinnedGPU took %6.2fms to wait for mutex AND trim.", WaitForMutexAndTrimTime * 1000.0f)
```

<a id="sym-1193465"></a>

## FMallocBinnedGPU::Trim

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1076 · function

```
void FMallocBinnedGPU::Trim(bool bTrimThreadCaches)
```

AST · строки 1076–1091

```
1078 Если (bTrimThreadCaches && ArenaParams.bPerThreadCaches)
1080   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocBinnedGPU_Trim)
1082   Объявляет — TFunction<void(ENamedThreads::Type CurrentThread)> Broadcast = [this](ENamedThreads::Type MyThread) { FlushCurrentThreadCache(); };
1088   Вызывает FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes(!PLATFORM_DESKTOP, false, Broadcast)
```

<a id="sym-1193466"></a>

## FMallocBinnedGPU::Trim::__anonfb3452e30502

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1084 · function

```
FMallocBinnedGPU::Trim::__anonfb3452e30502(ENamedThreads::Type MyThread)
```

Лямбда AST · строки 1084–1086

```
1083 Захват лямбды — [this]
1085 Вызывает FlushCurrentThreadCache()
```

<a id="sym-1193467"></a>

## FMallocBinnedGPU::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1093 · function

```
void FMallocBinnedGPU::SetupTLSCachesOnCurrentThread()
```

AST · строки 1093–1105

```
1095 Если (!ArenaParams.bPerThreadCaches)
1097   Завершает вызов без значения
1099 Если (!FPlatformTLS::IsValidTlsSlot(BinnedGPUTlsSlot))
1101   Записывает в BinnedGPUTlsSlot значение FPlatformTLS::AllocTlsSlot()
1103 Вызывает check(FPlatformTLS::IsValidTlsSlot(BinnedGPUTlsSlot))
1104 Вызывает FPerThreadFreeBlockLists::SetTLS(*this)
```

<a id="sym-1193468"></a>

## FMallocBinnedGPU::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1107 · function

```
void FMallocBinnedGPU::ClearAndDisableTLSCachesOnCurrentThread()
```

AST с фрагментами · строки 1107–1111

```
1109 Вызывает FlushCurrentThreadCache()
1110 Вызывает MBG_STAT(ConsolidatedMemory +=) FPerThreadFreeBlockLists::ClearTLS(*this)
```

<a id="sym-1193469"></a>

## FMallocBinnedGPU::FFreeBlockList::ObtainPartial

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1114 · function

```
bool FMallocBinnedGPU::FFreeBlockList::ObtainPartial(FArenaParams & LocalArenaParams,FGlobalRecycler & GlobalRecycler,uint32 InPoolIndex)
```

Границы Ctags · строки 1114–1129

```
1116 Если (!PartialBundle.Head)
1118   Записывает в PartialBundle.Count значение 0
1119   Записывает в PartialBundle.Head значение GlobalRecycler.PopBundle(LocalArenaParams.MaxGlobalBundles, InPoolIndex)
1120   Если (PartialBundle.Head)
1122     Записывает в PartialBundle.Count значение PartialBundle.Head->Count
1123     Записывает в PartialBundle.Head->NextBundle значение nullptr
1124     Возвращает true
1126   Возвращает false
1128 Возвращает true
```

<a id="sym-1193470"></a>

## FMallocBinnedGPU::FFreeBlockList::RecyleFull

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1131 · function

```
FMallocBinnedGPU::FBundleNode * FMallocBinnedGPU::FFreeBlockList::RecyleFull(FArenaParams & LocalArenaParams,FGlobalRecycler & GlobalRecycler,uint32 InPoolIndex)
```

Границы Ctags · строки 1131–1145

```
1133 Объявляет — FMallocBinnedGPU::FBundleNode* Result = nullptr;
1134 Если (FullBundle.Head)
1136   Записывает в FullBundle.Head->Count значение FullBundle.Count
1137   Если (!GlobalRecycler.PushBundle(LocalArenaParams.MaxGlobalBundles, InPoolIndex, FullBundle.Head))
1139     Записывает в Result значение FullBundle.Head
1140     Записывает в Result->NextBundle значение nullptr
1142   Вызывает FullBundle.Reset()
1144 Возвращает Result
```

<a id="sym-1193471"></a>

## FMallocBinnedGPU::FFreeBlockList::PopBundles

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1147 · function

```
FMallocBinnedGPU::FBundleNode * FMallocBinnedGPU::FFreeBlockList::PopBundles(uint32 InPoolIndex)
```

Границы Ctags · строки 1147–1174

```
1149 Объявляет — FBundleNode* Partial = PartialBundle.Head;
1150 Если (Partial)
1152   Вызывает PartialBundle.Reset()
1153   Записывает в Partial->NextBundle значение nullptr
1156 Объявляет — FBundleNode* Full = FullBundle.Head;
1157 Если (Full)
1159   Вызывает FullBundle.Reset()
1160   Записывает в Full->NextBundle значение nullptr
1163 Объявляет — FBundleNode* Result = Partial;
1164 Если (Result)
1166   Записывает в Result->NextBundle значение Full
1168 Иначе
1170   Записывает в Result значение Full
1173 Возвращает Result
```

<a id="sym-1193472"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::SetTLS

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1176 · function

```
void FMallocBinnedGPU::FPerThreadFreeBlockLists::SetTLS(FMallocBinnedGPU & Allocator)
```

Границы Ctags с фрагментами · строки 1176–1190

```
1178 Объявляет — uint32 BinnedGPUTlsSlot = Allocator.BinnedGPUTlsSlot;
1179 Вызывает check(FPlatformTLS::IsValidTlsSlot(BinnedGPUTlsSlot))
1180 Объявляет — FPerThreadFreeBlockLists* ThreadSingleton = (FPerThreadFreeBlockLists*)FPlatformTLS::GetTlsValue(BinnedGPUTlsSlot);
1181 Если (!ThreadSingleton)
1183   Объявляет — int64 TLSSize = sizeof(FPerThreadFreeBlockLists);
1184   Записывает в ThreadSingleton значение new FPerThreadFreeBlockLists(Allocator.ArenaParams.PoolCount)
1185   Вызывает MBG_STAT(Allocator.BinnedGPUTLSMemory += TLSSize;)
1186   Вызывает verify(ThreadSingleton)
1187   Вызывает FPlatformTLS::SetTlsValue(BinnedGPUTlsSlot, ThreadSingleton)
1188   Вызывает Allocator.RegisterThreadFreeBlockLists(ThreadSingleton)
```

<a id="sym-1193473"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::ClearTLS

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1192 · function

```
int64 FMallocBinnedGPU::FPerThreadFreeBlockLists::ClearTLS(FMallocBinnedGPU & Allocator)
```

Границы Ctags с фрагментами · строки 1192–1206

```
1194 Объявляет — uint32 BinnedGPUTlsSlot = Allocator.BinnedGPUTlsSlot;
1195 Вызывает check(FPlatformTLS::IsValidTlsSlot(BinnedGPUTlsSlot))
1196 Объявляет — int64 Result = 0;
1197 Объявляет — FPerThreadFreeBlockLists* ThreadSingleton = (FPerThreadFreeBlockLists*)FPlatformTLS::GetTlsValue(BinnedGPUTlsSlot);
1198 Если (ThreadSingleton)
1200   Объявляет — int64 TLSSize = sizeof(FPerThreadFreeBlockLists);
1201   Обновляет MBG_STAT(Allocator.BinnedGPUTLSMemory -= TLSSize;) операцией Result = с Allocator.UnregisterThreadFreeBlockLists(ThreadSingleton)
1204 Вызывает FPlatformTLS::SetTlsValue(BinnedGPUTlsSlot, nullptr)
1205 Возвращает Result
```

<a id="sym-1193474"></a>

## FMallocBinnedGPU::FFreeBlock::CanaryFail

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1208 · function

```
void FMallocBinnedGPU::FFreeBlock::CanaryFail() const
```

Границы Ctags · строки 1208–1211

```
1210 Вызывает UE_LOGF(LogMemory, Fatal, "FMallocBinnedGPU Attempt to realloc an unrecognized block %p   canary == 0x%x != 0x%x", (void*)this, (int32)Canary, (int32)FMallocBinnedGPU::FFreeBlock::CANARY_VALUE)
```

<a id="sym-1193475"></a>

## MBG_STAT

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1213 · function

```
MBG_STAT(int64 FMallocBinnedGPU::GetTotalAllocatedSmallPoolMemory (){ int64 FreeBlockAllocatedMemory = 0; { UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex()); for (const FPerThreadFreeBlockLists* FreeBlockLists : GetRegisteredFreeBlockLists()) { FreeBlockAllocatedMemory += FreeBlockLists->AllocatedMemory; } FreeBlockAllocatedMemory += ConsolidatedMemory; } return BinnedGPUAllocatedSmallPoolMemory + FreeBlockAllocatedMemory; })
```

AST · строки 1213–1245

```
1216 Объявляет — int64 FreeBlockAllocatedMemory = 0;
1218 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
1219 Перебор — for (const FPerThreadFreeBlockLists* FreeBlockLists : GetRegisteredFreeBlockLists())
1221   Обновляет FreeBlockAllocatedMemory операцией += с FreeBlockLists->AllocatedMemory
1223 Обновляет FreeBlockAllocatedMemory операцией += с ConsolidatedMemory
1225 Возвращает BinnedGPUAllocatedSmallPoolMemory + FreeBlockAllocatedMemory
```

<a id="sym-1193476"></a>

## FMallocBinnedGPU::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocBinnedGPU.cpp, строка 1247 · function

```
void FMallocBinnedGPU::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST с фрагментами · строки 1247–1299

```
1250 Вызывает Ar.Logf(TEXT("FMallocBinnedGPU Mem report"))
1251 Вызывает Ar.Logf(TEXT("Constants.BinnedAllocationGranularity = %d"), int32(ArenaParams.AllocationGranularity))
1252 Вызывает Ar.Logf(TEXT("ArenaParams.MaxPoolSize = %d"), int32(ArenaParams.MaxPoolSize))
1253 Вызывает Ar.Logf(TEXT("MAX_MEMORY_PER_BLOCK_SIZE = %llu"), uint64(ArenaParams.MaxMemoryPerBlockSize))
1254 Фрагмент с неоднозначным синтаксисом — MBG_STAT( int64 TotalAllocatedSmallPoolMemory = GetTotalAllocatedSmallPoolMemory(); Ar.Logf(TEXT("Small Pool Allocations: %fmb  (including block size padding)"), ((double)TotalAllocatedSmallPoolMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Small Pool OS Allocated: %fmb"), ((double)BinnedGPUAllocatedOSSmallPoolMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Large Pool Requested Allocations: %fmb"), ((double)BinnedGPUAllocatedLargePoolMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Large Pool OS Allocated: %fmb"), ((double)BinnedGPUAllocatedLargePoolMemoryWAlignment) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("PoolInfo: %fmb"), ((double)BinnedGPUPoolInfoMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Hash: %fmb"), ((double)BinnedGPUHashMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Free Bits: %fmb"), ((double)BinnedGPUFreeBitsMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("TLS: %fmb"), ((double)BinnedGPUTLSMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("GPU Memory Proxies: %fmb"), ((double)GPUProxyMemory) / (1024.0f * 1024.0f)); Ar.Logf(TEXT("Total allocated from OS: %fmb"), ((double) BinnedGPUAllocatedOSSmallPoolMemory + BinnedGPUAllocatedLargePoolMemoryWAlignment + BinnedGPUPoolInfoMemory + BinnedGPUHashMemory + BinnedGPUFreeBitsMemory + BinnedGPUTLSMemory + GPUProxyMemory ) / (1024.0f * 1024.0f)); )
1270 Вызывает Ar.Logf(TEXT("BINNEDGPU_USE_SEPARATE_VM_PER_POOL is true - VM is Contiguous = %d"), PoolSearchDiv == 0)
1271 Если (PoolSearchDiv)
1273   Объявляет — uint64 TotalMem = PoolBaseVMPtr[ArenaParams.PoolCount - 1] + ArenaParams.MaxMemoryPerBlockSize - PoolBaseVMPtr[0];
1274   Объявляет — uint64 MinimumMem = uint64(ArenaParams.PoolCount) * ArenaParams.MaxMemoryPerBlockSize;
1275   Вызывает Ar.Logf(TEXT("Percent of gaps in the address range %6.4f  (hopefully < 1, or the searches above will suffer)"), 100.0f * (1.0f - float(MinimumMem) / float(TotalMem)))
1278 Цикл — for (int32 PoolIndex = 0; PoolIndex < ArenaParams.PoolCount; PoolIndex++)
1281   Объявляет — int64 VM = SmallPoolTables[PoolIndex].UnusedAreaOffsetLow;
1282   Объявляет — uint32 CommittedBlocks = SmallPoolTables[PoolIndex].BlockOfBlockAllocationBits.CountOnes(SmallPoolTables[PoolIndex].NumEverUsedBlockOfBlocks);
1283   Объявляет — uint32 PartialBlocks = SmallPoolTables[PoolIndex].NumEverUsedBlockOfBlocks - SmallPoolTables[PoolIndex].BlockOfBlockIsExhausted.CountOnes(SmallPoolTables[PoolIndex].NumEverUsedBlockOfBlocks);
1284   Объявляет — uint32 FullBlocks = CommittedBlocks - PartialBlocks;
1285   Объявляет — int64 ComittedVM = VM - (SmallPoolTables[PoolIndex].NumEverUsedBlockOfBlocks - CommittedBlocks) * SmallPoolTables[PoolIndex].PagesPlatformForBlockOfBlocks * ArenaParams.AllocationGranularity;
1288   Вызывает Ar.Logf(TEXT("Pool %2d   Size %6d   UsedVM %3dMB  CommittedVM %3dMB  HighSlabs %6d  CommittedSlabs %6d  FullSlabs %6d  PartialSlabs  %6d"), PoolIndex, PoolIndexToBlockSize(PoolIndex), VM / (1024 * 1024), ComittedVM / (1024 * 1024), SmallPoolTables[PoolIndex].NumEverUsedBlockOfBlocks, CommittedBlocks, FullBlocks, PartialBlocks )
```

<a id="sym-1193477"></a>

## FMallocCallstackHandler::FMallocCallstackHandler

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 18 · function

```
FMallocCallstackHandler::FMallocCallstackHandler(FMalloc * InMalloc)
```

AST · строки 18–25

```
19 Инициализирует — : UsedMalloc(InMalloc) , Initialized(false)
22 Записывает в DisabledTLS значение FPlatformTLS::AllocTlsSlot()
23 Объявляет — uint64_t Count = 0;
24 Вызывает FPlatformTLS::SetTlsValue(DisabledTLS, (void*)Count)
```

<a id="sym-1193478"></a>

## FMallocCallstackHandler::Init

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 27 · function

```
void FMallocCallstackHandler::Init()
```

AST · строки 27–37

```
29 Если (Initialized)
31   Завершает вызов без значения
33 Вызывает CallStackInfoArray.Reserve(1250000)
34 Вызывает CallStackMapKeyToCallStackIndexMap.Reserve(1250000)
35 Записывает в Initialized значение true
36 Записывает в GMallocCallstackHandler значение this
```

<a id="sym-1193479"></a>

## FMallocCallstackHandler::Malloc

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 43 · function

```
void * FMallocCallstackHandler::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 43–68

```
45 Если (IsDisabled())
47   Возвращает UsedMalloc->Malloc(Size, Alignment)
50 Объявляет — FScopeDisableMallocCallstackHandler Disable;
52 Объявляет — int32 CallStackIndex = GetCallStackIndex();
54 Объявляет — FScopeLock Lock(&CriticalSection);
56 Объявляет — void* Ptr = UsedMalloc->Malloc(Size, Alignment);
58 Объявляет — SIZE_T AllocatedSize = Size;
59 Если (UsedMalloc->GetAllocationSize(Ptr, AllocatedSize))
61   Вызывает TrackMalloc(Ptr, (uint32)AllocatedSize, CallStackIndex)
63 Иначе
65   Вызывает TrackMalloc(Ptr, (uint32)Size, CallStackIndex)
67 Возвращает Ptr
```

<a id="sym-1193480"></a>

## FMallocCallstackHandler::Realloc

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 70 · function

```
void * FMallocCallstackHandler::Realloc(void * OldPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 70–98

```
72 Если (IsDisabled())
74   Возвращает UsedMalloc->Realloc(OldPtr, NewSize, Alignment)
77 Объявляет — FScopeDisableMallocCallstackHandler Disable;
79 Объявляет — int32 CallStackIndex = GetCallStackIndex();
80 Объявляет — SIZE_T OldSize = 0;
82 Объявляет — FScopeLock Lock(&CriticalSection);
84 Вызывает UsedMalloc->GetAllocationSize(OldPtr, OldSize)
86 Объявляет — void* NewPtr = UsedMalloc->Realloc(OldPtr, NewSize, Alignment);
88 Объявляет — SIZE_T AllocatedSize = NewSize;
89 Если (UsedMalloc->GetAllocationSize(NewPtr, AllocatedSize))
91   Вызывает TrackRealloc(OldPtr, NewPtr, (uint32)AllocatedSize, (uint32)OldSize, CallStackIndex)
93 Иначе
95   Вызывает TrackRealloc(OldPtr, NewPtr, (uint32)NewSize, (uint32)OldSize, CallStackIndex)
97 Возвращает NewPtr
```

<a id="sym-1193481"></a>

## FMallocCallstackHandler::Free

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 100 · function

```
void FMallocCallstackHandler::Free(void * Ptr)
```

AST · строки 100–116

```
102 Если (IsDisabled() || Ptr == nullptr)
104   Возвращает UsedMalloc->Free(Ptr)
107 Объявляет — FScopeDisableMallocCallstackHandler Disable;
109 Объявляет — int32 CallStackIndex = GetCallStackIndex();
111 Объявляет — FScopeLock Lock(&CriticalSection);
112 Объявляет — SIZE_T OldSize = 0;
113 Вызывает UsedMalloc->GetAllocationSize(Ptr, OldSize)
114 Вызывает UsedMalloc->Free(Ptr)
115 Вызывает TrackFree(Ptr, (uint32)OldSize, CallStackIndex)
```

<a id="sym-1193482"></a>

## FMallocCallstackHandler::TrackRealloc

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 118 · function

```
void FMallocCallstackHandler::TrackRealloc(void * OldPtr,void * NewPtr,uint32 NewSize,uint32 OldSize,int32 CallStackIndex)
```

AST · строки 118–138

```
120 Если (OldPtr == nullptr)
122   Вызывает TrackMalloc(NewPtr, NewSize, CallStackIndex)
124 Иначе
126   Если (OldPtr != NewPtr)
128     Если (OldPtr)
130       Вызывает TrackFree(OldPtr, OldSize, CallStackIndex)
132     Если (NewPtr)
134       Вызывает TrackMalloc(NewPtr, NewSize, CallStackIndex)
```

<a id="sym-1193483"></a>

## FMallocCallstackHandler::GetCallStackIndex

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 141 · function

```
int32 FMallocCallstackHandler::GetCallStackIndex()
```

AST · строки 141–183

```
144 Объявляет — int32 Index = INDEX_NONE;
147 Объявляет — uint64 FullCallStack[MaxCallStackDepth + CallStackEntriesToSkipCount] = { 0 };
148 Вызывает FPlatformStackWalk::CaptureStackBackTrace(&FullCallStack[0], MaxCallStackDepth + CallStackEntriesToSkipCount)
150 Объявляет — uint64* CallStack = &FullCallStack[CallStackEntriesToSkipCount];
151 Объявляет — FCallStackMapKey CallStackMapKey(CallStack);
152 Вызывает RWLock.ReadLock()
153 Объявляет — int32* IndexPtr = CallStackMapKeyToCallStackIndexMap.Find(CallStackMapKey);
154 Если (IndexPtr)
157   Записывает в Index значение *IndexPtr
158   Вызывает RWLock.ReadUnlock()
160 Иначе
163   Вызывает RWLock.ReadUnlock()
164   Объявляет — FCallStackInfo CallStackInfo;
165   Записывает в CallStackInfo.Count значение MaxCallStackDepth
166   Цикл — for (int32 i = 0; i < MaxCallStackDepth; i++)
168     Если (!CallStack[i] && CallStackInfo.Count == MaxCallStackDepth)
170       Записывает в CallStackInfo.Count значение i
172     Записывает в CallStackInfo.FramePointers[i] значение CallStack[i]
175   Вызывает RWLock.WriteLock()
176   Записывает в Index значение CallStackInfoArray.Num()
177   Вызывает CallStackInfoArray.Append(&CallStackInfo, 1)
178   Записывает в CallStackMapKey.CallStack значение &CallStackInfoArray[Index].FramePointers[0]
179   Вызывает CallStackMapKeyToCallStackIndexMap.Add(CallStackMapKey, Index)
180   Вызывает RWLock.WriteUnlock()
182 Возвращает Index
```

<a id="sym-1193484"></a>

## FMallocCallstackHandler::DumpStackTraceToLog

Source/Runtime/Core/Private/HAL/MallocCallstackHandler.cpp, строка 185 · function

```
FORCENOINLINE void FMallocCallstackHandler::DumpStackTraceToLog(int32 StackIndex)
```

AST · строки 185–206

```
187 Ветка препроцессора — #if !NO_LOGGING
189   Объявляет — const SIZE_T StackTraceStringSize = 16384;
190   Объявляет — ANSICHAR StackTraceString[StackTraceStringSize];
192   Записывает в StackTraceString[0] значение 0
193   Объявляет — uint32 CurrentDepth = 0;
194   Цикл с условием — while (CurrentDepth < MaxCallStackDepth && CallStackInfoArray[StackIndex].FramePointers[CurrentDepth] != 0)
196     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(CurrentDepth, CallStackInfoArray[StackIndex].FramePointers[CurrentDepth], &StackTraceString[0], StackTraceStringSize, reinterpret_cast<FGenericCrashContext*>(0))
197     Вызывает FCStringAnsi::StrncatTruncateDest(StackTraceString, StackTraceStringSize, LINE_TERMINATOR_ANSI)
198     Операция — CurrentDepth++
203   Вызывает FDebug::LogFormattedMessageWithCallstack(LogOutputDevice.GetCategoryName(), __FILE__, __LINE__, TEXT("FMallocCallstackHandler::DumpStackTraceToLog"), ANSI_TO_TCHAR(&StackTraceString[0]), ELogVerbosity::Error)
204   Вызывает GLog->Flush()
```

<a id="sym-1193485"></a>

## FMallocDoubleFreeFinder::FMallocDoubleFreeFinder

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 19 · function

```
FMallocDoubleFreeFinder::FMallocDoubleFreeFinder(FMalloc * InMalloc)
```

AST · строки 19–22

```
20 Инициализирует — : FMallocCallstackHandler(InMalloc)
21 Пустое тело функции.
```

<a id="sym-1193486"></a>

## FMallocDoubleFreeFinder::Init

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 24 · function

```
void FMallocDoubleFreeFinder::Init()
```

AST · строки 24–34

```
26 Если (Initialized)
28   Завершает вызов без значения
31 Вызывает FMallocCallstackHandler::Init()
32 Вызывает TrackedFreeAllocations.Reserve(6000000)
33 Вызывает TrackedCurrentAllocations.Reserve(8000000)
```

<a id="sym-1193487"></a>

## FMallocDoubleFreeFinder::TrackMalloc

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 37 · function

```
void FMallocDoubleFreeFinder::TrackMalloc(void * Ptr,uint32 Size,int32 CallStackIndex)
```

AST · строки 37–50

```
39 Если (Ptr != nullptr)
41   Объявляет — TrackedAllocationData* AlreadyThere = TrackedCurrentAllocations.Find(Ptr);
42   Если (AlreadyThere != nullptr)
44     Объявляет — static TrackedAllocationData* AlreadyThereStatic = AlreadyThere;
45     Вызывает TrackSpecial(Ptr)
46     Вызывает PLATFORM_BREAK()
48   Вызывает TrackedCurrentAllocations.Add(Ptr, TrackedAllocationData(Size, CallStackIndex))
```

<a id="sym-1193488"></a>

## FMallocDoubleFreeFinder::TrackFree

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 52 · function

```
void FMallocDoubleFreeFinder::TrackFree(void * Ptr,uint32 OldSize,int32 CallStackIndex)
```

AST · строки 52–72

```
54 Объявляет — TrackedAllocationData Removed;
55 Если (!TrackedCurrentAllocations.RemoveAndCopyValue(Ptr, Removed))
57   Объявляет — static TrackedAllocationData WhatHaveWeHere;
59   Объявляет — TrackedAllocationData*AlreadyThere = TrackedFreeAllocations.Find(Ptr);
60   Записывает в WhatHaveWeHere значение *AlreadyThere
61   Вызывает DumpStackTraceToLog(AlreadyThere->CallStackIndex)
62   Вызывает PLATFORM_BREAK()
64 Иначе
66   Если (OldSize != 0 && OldSize != Removed.Size)
68     Вызывает PLATFORM_BREAK()
70   Вызывает TrackedFreeAllocations.Add(Ptr, TrackedAllocationData(OldSize, CallStackIndex))
```

<a id="sym-1193489"></a>

## FMallocDoubleFreeFinder::TrackSpecial

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 78 · function

```
void FMallocDoubleFreeFinder::TrackSpecial(void * Ptr)
```

AST · строки 78–135

```
80 Объявляет — FScopeDisableMallocCallstackHandler Disable;
81 Объявляет — FScopeLock Lock(&CriticalSection);
82 Объявляет — static TrackedAllocationData WhatHaveWeHere;
83 Объявляет — TrackedAllocationData*AlreadyThere;
84 Объявляет — TrackedAllocationData Removed;
85 Если (GTrackFreeSpecialPtr != nullptr)
87   Если (!TrackedCurrentAllocations.RemoveAndCopyValue(GTrackFreeSpecialPtr, Removed))
90     Записывает в AlreadyThere значение TrackedFreeAllocations.Find(GTrackFreeSpecialPtr)
91     Записывает в WhatHaveWeHere значение *AlreadyThere
92     Вызывает DumpStackTraceToLog(AlreadyThere->CallStackIndex)
93     Вызывает PLATFORM_BREAK()
97 Если (!TrackedCurrentAllocations.RemoveAndCopyValue(Ptr, Removed))
100   Записывает в AlreadyThere значение TrackedFreeAllocations.Find(Ptr)
101   Записывает в WhatHaveWeHere значение *AlreadyThere
102   Вызывает DumpStackTraceToLog(AlreadyThere->CallStackIndex)
103   Вызывает PLATFORM_BREAK()
107 Записывает в AlreadyThere значение TrackedFreeAllocations.Find(Ptr)
108 Если (AlreadyThere)
111   Записывает в WhatHaveWeHere значение *AlreadyThere
112   Вызывает DumpStackTraceToLog(AlreadyThere->CallStackIndex)
113   Вызывает PLATFORM_BREAK()
115 Иначе
118   Объявляет — auto MyIterator = TrackedFreeAllocations.CreateIterator();
119   Цикл — for (; MyIterator; ++MyIterator)
121     Объявляет — intptr_t MyKey = (intptr_t)MyIterator.Key();
122     Объявляет — intptr_t MyPtr = (intptr_t)Ptr;
123     Объявляет — TrackedAllocationData *AlreadyThere2 = &MyIterator.Value();
124     Если (MyPtr >= MyKey)
126       Если (MyPtr < (MyKey + (intptr_t)AlreadyThere2->Size))
128         Записывает в WhatHaveWeHere значение *AlreadyThere2
129         Вызывает DumpStackTraceToLog(AlreadyThere2->CallStackIndex)
130         Вызывает PLATFORM_BREAK()
```

<a id="sym-1193490"></a>

## FMallocDoubleFreeFinder::Exec

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 138 · function

```
bool FMallocDoubleFreeFinder::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 138–150

```
140 Если (FParse::Command(&Cmd, TEXT("DoubleFreeFinderCrash")))
142   Объявляет — void * test;
143   Записывает в test значение FMemory::Malloc(128)
144   Вызывает FMemory::Free(test)
145   Вызывает FMemory::Free(test)
146   Возвращает true
149 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193491"></a>

## FMallocDoubleFreeFinder::OverrideIfEnabled

Source/Runtime/Core/Private/HAL/MallocDoubleFreeFinder.cpp, строка 153 · function

```
FMalloc * FMallocDoubleFreeFinder::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

AST · строки 153–162

```
155 Если (GMallocDoubleFreeFinderEnabled)
157   Записывает в GMallocDoubleFreeFinder значение new FMallocDoubleFreeFinder(InUsedAlloc)
158   Вызывает GMallocDoubleFreeFinder->Init()
159   Возвращает GMallocDoubleFreeFinder
161 Возвращает InUsedAlloc
```

<a id="sym-1193492"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMallocFrameProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1193493"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogMallocFrameProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1193494"></a>

## FMallocFrameProfiler::FMallocFrameProfiler

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 23 · function

```
FMallocFrameProfiler::FMallocFrameProfiler(FMalloc * InMalloc)
```

AST · строки 23–29

```
24 Инициализирует — : FMallocCallstackHandler(InMalloc) , bEnabled(false) , FrameCount(0) , EntriesToOutput(15)
28 Пустое тело функции.
```

<a id="sym-1193495"></a>

## FMallocFrameProfiler::Init

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 31 · function

```
void FMallocFrameProfiler::Init()
```

AST · строки 31–41

```
33 Если (Initialized)
35   Завершает вызов без значения
37 Вызывает FMallocCallstackHandler::Init()
39 Вызывает TrackedCurrentAllocations.Reserve(8000000)
40 Вызывает CallStackStatsArray.Reserve(8000000)
```

<a id="sym-1193496"></a>

## FMallocFrameProfiler::TrackMalloc

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 43 · function

```
void FMallocFrameProfiler::TrackMalloc(void * Ptr,uint32 Size,int32 CallStackIndex)
```

AST · строки 43–68

```
45 Если (Ptr != nullptr)
47   Если (CallStackStatsArray.Num() <= CallStackIndex)
49     Вызывает CallStackStatsArray.AddDefaulted(CallStackIndex - CallStackStatsArray.Num() + 1)
52   Записывает в CallStackStatsArray[CallStackIndex].CallStackIndex значение CallStackIndex
53   Операция — CallStackStatsArray[CallStackIndex].Mallocs++
55   Если (CallStackStatsArray[CallStackIndex].UniqueFrames == 0)
57     Операция — CallStackStatsArray[CallStackIndex].UniqueFrames++
60   Если (CallStackStatsArray[CallStackIndex].LastFrameSeen != FrameCount)
62     Операция — CallStackStatsArray[CallStackIndex].UniqueFrames++
63     Записывает в CallStackStatsArray[CallStackIndex].LastFrameSeen значение FrameCount
66   Вызывает TrackedCurrentAllocations.Add(Ptr, CallStackIndex)
```

<a id="sym-1193497"></a>

## FMallocFrameProfiler::TrackFree

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 70 · function

```
void FMallocFrameProfiler::TrackFree(void * Ptr,uint32 OldSize,int32 CallStackIndex)
```

AST · строки 70–84

```
72 Объявляет — int32* CallStackIndexMalloc = TrackedCurrentAllocations.Find(Ptr);
73 Если (CallStackIndexMalloc!=nullptr)
75   Если (CallStackStatsArray.Num() <= *CallStackIndexMalloc)
78     Вызывает PLATFORM_BREAK()
81   Операция — CallStackStatsArray[*CallStackIndexMalloc].UsageCount++
82   Операция — CallStackStatsArray[*CallStackIndexMalloc].Frees++
```

<a id="sym-1193498"></a>

## FMallocFrameProfiler::TrackRealloc

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 86 · function

```
void FMallocFrameProfiler::TrackRealloc(void * OldPtr,void * NewPtr,uint32 NewSize,uint32 OldSize,int32 CallStackIndex)
```

AST · строки 86–106

```
88 Если (OldPtr == nullptr)
90   Вызывает TrackMalloc(NewPtr, NewSize, CallStackIndex)
92 Иначе
94   Если (OldPtr != NewPtr)
96     Если (OldPtr)
98       Вызывает TrackFree(OldPtr, OldSize, CallStackIndex)
100     Если (NewPtr)
102       Вызывает TrackMalloc(NewPtr, NewSize, CallStackIndex)
```

<a id="sym-1193499"></a>

## FMallocFrameProfiler::IsDisabled

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 108 · function

```
bool FMallocFrameProfiler::IsDisabled()
```

AST · строки 108–111

```
110 Возвращает FMallocCallstackHandler::IsDisabled() || !bEnabled
```

<a id="sym-1193500"></a>

## FMallocFrameProfiler::UpdateStats

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 113 · function

```
void FMallocFrameProfiler::UpdateStats()
```

AST · строки 113–164

```
115 Вызывает UsedMalloc->UpdateStats()
117 Если (!bEnabled)
119   Завершает вызов без значения
122 Объявляет — FScopeLock Lock(&CriticalSection);
123 Вызывает TrackedCurrentAllocations.Reset()
125 Если (FrameCount > 0)
127   Операция — FrameCount--
128   Завершает вызов без значения
131 Записывает в bEnabled значение false
133 Вызывает CallStackStatsArray.Sort ( [](const FCallStackStats& A, const FCallStackStats& B) { return A.Mallocs > B.Mallocs; } )
141 Цикл — for (int32 CallStackIndex=0; CallStackIndex< CallStackStatsArray.Num(); CallStackIndex++)
143   Если (CallStackStatsArray[CallStackIndex].CallStackIndex != 0)
145     Вызывает UE_LOGF(LogMallocFrameProfiler, Display, "---- Call Stack Stats for Index %d Mallocs %d Frees %d Pairs %d FramesSeen %d Avg %.2f ----", CallStackStatsArray[CallStackIndex].CallStackIndex, CallStackStatsArray[CallStackIndex].Mallocs, CallStackStatsArray[CallStackIndex].Frees, CallStackStatsArray[CallStackIndex].UsageCount, CallStackStatsArray[CallStackIndex].UniqueFrames, ((float)CallStackStatsArray[CallStackIndex].Mallocs / (float)CallStackStatsArray[CallStackIndex].UniqueFrames))
152     Вызывает DumpStackTraceToLog(CallStackStatsArray[CallStackIndex].CallStackIndex)
155   Если (CallStackIndex == EntriesToOutput)
157     Выходит из ближайшего цикла или switch — break;
161 Вызывает CallStackInfoArray.Reset()
162 Вызывает CallStackMapKeyToCallStackIndexMap.Reset()
163 Вызывает CallStackStatsArray.Reset()
```

<a id="sym-1193501"></a>

## FMallocFrameProfiler::UpdateStats::__anon6026e9750102

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 136 · function

```
FMallocFrameProfiler::UpdateStats::__anon6026e9750102(const FCallStackStats& A, const FCallStackStats& B)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает A.Mallocs > B.Mallocs
```

<a id="sym-1193502"></a>

## FMallocFrameProfiler::Exec

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 167 · function

```
bool FMallocFrameProfiler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 167–186

```
169 Если (FParse::Command(&Cmd, TEXT("MallocFrameProfiler")))
171   Если (!FParse::Value(Cmd, TEXT("FrameCount="), FrameCount))
173     Записывает в FrameCount значение 0
176   Если (!FParse::Value(Cmd, TEXT("Entries="), EntriesToOutput))
178     Записывает в EntriesToOutput значение 15
181   Записывает в bEnabled значение true
182   Возвращает true
185 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193503"></a>

## FMallocFrameProfiler::OverrideIfEnabled

Source/Runtime/Core/Private/HAL/MallocFrameProfiler.cpp, строка 189 · function

```
FMalloc * FMallocFrameProfiler::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

AST · строки 189–198

```
191 Если (GMallocFrameProfilerEnabled)
193   Записывает в GMallocFrameProfiler значение new FMallocFrameProfiler(InUsedAlloc)
194   Вызывает GMallocFrameProfiler->Init()
195   Возвращает GMallocFrameProfiler
197 Возвращает InUsedAlloc
```

<a id="sym-1193504"></a>

## FMallocJemalloc::Malloc

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 15 · function

```
void * FMallocJemalloc::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 15–48

```
17 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
19 Объявляет — void* Free = NULL;
20 Если ( Alignment != DEFAULT_ALIGNMENT )
22   Записывает в Alignment значение FMath::Max(Size >= 16 ? (uint32)16 : (uint32)8, Alignment)
26   Вызывает checkSlow(0 == (Alignment & (Alignment - 1)))
27   Если ((Size & (Alignment - 1)) == 0)
29     Записывает в Free значение je_aligned_alloc(Alignment, Size)
31   Иначе
31     Если (0 != je_posix_memalign(&Free, Alignment, Size))
33       Записывает в Free значение NULL
34   Операция — ;
36 Иначе
38   Записывает в Free значение je_malloc( Size )
41 Если ( !Free )
43   Вызывает OutOfMemory()
46 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
47 Возвращает Free
```

<a id="sym-1193505"></a>

## FMallocJemalloc::Realloc

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 50 · function

```
void * FMallocJemalloc::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 50–76

```
52 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
54 Объявляет — SIZE_T OldSize = 0;
55 Если (Ptr)
57   Записывает в OldSize значение je_malloc_usable_size(Ptr)
59 Объявляет — void* NewPtr = NULL;
60 Если (Alignment != DEFAULT_ALIGNMENT)
62   Записывает в NewPtr значение Malloc(NewSize, Alignment)
63   Если (Ptr)
65     Вызывает FMemory::Memcpy(NewPtr, Ptr, OldSize)
66     Вызывает Free(Ptr)
69 Иначе
71   Записывает в NewPtr значение je_realloc(Ptr, NewSize)
74 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
75 Возвращает NewPtr
```

<a id="sym-1193506"></a>

## FMallocJemalloc::Free

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 78 · function

```
void FMallocJemalloc::Free(void * Ptr)
```

AST · строки 78–90

```
80 Если ( !Ptr )
82   Завершает вызов без значения
85 Вызывает MEM_TIME(MemTime -= FPlatformTime::Seconds())
87 Вызывает je_free(Ptr)
89 Вызывает MEM_TIME(MemTime += FPlatformTime::Seconds())
```

<a id="sym-1193507"></a>

## __anonfde67b2e0111::JemallocStatsPrintCallback

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 94 · function

```
void __anonfde67b2e0111::JemallocStatsPrintCallback(void * UserData,const char * String)
```

AST · строки 94–106

```
96 Объявляет — FOutputDevice* Ar = reinterpret_cast< FOutputDevice* >(UserData);
98 Вызывает check(Ar)
99 Если (Ar)
101   Объявляет — FString Sanitized(ANSI_TO_TCHAR(String));
102   Вызывает Sanitized.ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
103   Вызывает Sanitized.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
104   Вызывает Ar->Logf(TEXT("%s"), *Sanitized)
```

<a id="sym-1193508"></a>

## FMallocJemalloc::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 109 · function

```
void FMallocJemalloc::DumpAllocatorStats(FOutputDevice & Ar)
```

AST · строки 109–116

```
111 Вызывает MEM_TIME(Ar.Logf( TEXT("Seconds     % 5.3f"), MemTime ))
115 Вызывает je_malloc_stats_print(JemallocStatsPrintCallback, &Ar, "gla")
```

<a id="sym-1193509"></a>

## FMallocJemalloc::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocJemalloc.cpp, строка 118 · function

```
bool FMallocJemalloc::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 118–122

```
120 Записывает в SizeOut значение je_malloc_usable_size(Original)
121 Возвращает true
```

<a id="sym-1193510"></a>

## FMallocLeakDetectionStatics::FMallocLeakDetectionStatics

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 33 · function

```
FMallocLeakDetectionStatics::FMallocLeakDetectionStatics()
```

AST · строки 33–37

```
35 Записывает в SuppressDetectionCountTLSID значение FPlatformTLS::AllocTlsSlot()
36 Записывает в ContextsTLSID значение FPlatformTLS::AllocTlsSlot()
```

<a id="sym-1193511"></a>

## FMallocLeakDetectionStatics::Get

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 39 · function

```
FMallocLeakDetectionStatics & FMallocLeakDetectionStatics::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FMallocLeakDetectionStatics Singleton;
42 Возвращает Singleton
```

<a id="sym-1193512"></a>

## FMallocLeakDetection::FMallocLeakDetection

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 46 · function

```
FMallocLeakDetection::FMallocLeakDetection()
```

AST · строки 46–54

```
47 Инициализирует — : bRecursive(false) , bCaptureAllocs(false) , MinAllocationSize(0) , TotalTracked(0) , AllocsWithoutCompact(0)
53 Вызывает Contexts.Empty(16)
```

<a id="sym-1193513"></a>

## FMallocLeakDetection::Get

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 56 · function

```
FMallocLeakDetection & FMallocLeakDetection::Get()
```

Границы Ctags · строки 56–60

```
58 Объявляет — static FMallocLeakDetection Singleton;
59 Возвращает Singleton
```

<a id="sym-1193514"></a>

## FMallocLeakDetection::~FMallocLeakDetection

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 62 · function

```
FMallocLeakDetection::~FMallocLeakDetection()
```

AST · строки 62–68

```
64 Записывает в bRecursive значение true
65 Вызывает OpenPointers.Empty()
66 Записывает в bRecursive значение false
67 Вызывает SetAllocationCollection(false)
```

<a id="sym-1193515"></a>

## FMallocLeakDetection::SetDisabledForThisThread

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 71 · function

```
void FMallocLeakDetection::SetDisabledForThisThread(const bool Disabled)
```

AST · строки 71–78

```
73 Объявляет — int Count = (int)(size_t)FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().SuppressDetectionCountTLSID);
74 Обновляет Count операцией += с Disabled ? 1 : -1
75 Вызывает check(Count >= 0)
77 Вызывает FPlatformTLS::SetTlsValue(FMallocLeakDetectionStatics::Get().SuppressDetectionCountTLSID, (void*)(size_t)Count)
```

<a id="sym-1193516"></a>

## FMallocLeakDetection::IsDisabledForThisThread

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 80 · function

```
bool FMallocLeakDetection::IsDisabledForThisThread() const
```

AST · строки 80–83

```
82 Возвращает !!FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().SuppressDetectionCountTLSID)
```

<a id="sym-1193517"></a>

## FMallocLeakDetection::PushContext

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 85 · function

```
void FMallocLeakDetection::PushContext(const TCHAR * Context)
```

AST · строки 85–102

```
87 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
89 Объявляет — TArray<FContextString>* TLContexts = (TArray<FContextString>*)FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().ContextsTLSID);
90 Если (!TLContexts)
92   Записывает в TLContexts значение new TArray<FContextString>()
93   Вызывает FPlatformTLS::SetTlsValue(FMallocLeakDetectionStatics::Get().ContextsTLSID, TLContexts)
96 Записывает в bRecursive значение true
98 Объявляет — FContextString Str;
99 Вызывает FCString::Strncpy(Str.Buffer, Context, UE_ARRAY_COUNT(Str.Buffer))
100 Вызывает TLContexts->Push(Str)
101 Записывает в bRecursive значение false
```

<a id="sym-1193518"></a>

## FMallocLeakDetection::PopContext

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 104 · function

```
void FMallocLeakDetection::PopContext()
```

AST · строки 104–109

```
106 Объявляет — TArray<FContextString>* TLContexts = (TArray<FContextString>*)FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().ContextsTLSID);
107 Вызывает check(TLContexts)
108 Вызывает TLContexts->Pop(EAllowShrinking::No)
```

<a id="sym-1193519"></a>

## FMallocLeakDetection::AddCallstack

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 111 · function

```
void FMallocLeakDetection::AddCallstack(FCallstackTrack & Callstack)
```

AST · строки 111–134

```
113 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
114 Объявляет — CallstackHashType CallstackHash = Callstack.GetHash();
115 Объявляет — FCallstackTrack& UniqueCallstack = UniqueCallstacks.FindOrAdd(CallstackHash);
117 Если ((UniqueCallstack.Count > 0 || UniqueCallstack.NumCheckPoints > 0) && UniqueCallstack != Callstack)
119   Вызывает ensureMsgf(false, TEXT("Callstack hash collision.  Throwing away new stack."))
120   Завершает вызов без значения
123 Если (UniqueCallstack.Count == 0 && UniqueCallstack.NumCheckPoints == 0)
125   Записывает в UniqueCallstack значение Callstack
127 Иначе
129   Обновляет UniqueCallstack.Size операцией += с Callstack.Size
130   Записывает в UniqueCallstack.LastFrame значение Callstack.LastFrame
132 Операция — UniqueCallstack.Count++
133 Обновляет TotalTracked операцией += с Callstack.Size
```

<a id="sym-1193520"></a>

## FMallocLeakDetection::RemoveCallstack

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 136 · function

```
void FMallocLeakDetection::RemoveCallstack(FCallstackTrack & Callstack)
```

AST · строки 136–154

```
138 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
139 Объявляет — CallstackHashType CallstackHash = Callstack.GetHash();
140 Объявляет — FCallstackTrack* UniqueCallstack = UniqueCallstacks.Find(CallstackHash);
141 Если (UniqueCallstack)
143   Операция — UniqueCallstack->Count--
144   Обновляет UniqueCallstack->Size операцией -= с Callstack.Size
146   Если (UniqueCallstack->Count == 0)
148     Записывает в UniqueCallstack значение nullptr
149     Вызывает UniqueCallstacks.Remove(CallstackHash)
152   Обновляет TotalTracked операцией -= с Callstack.Size
```

<a id="sym-1193521"></a>

## FMallocLeakDetection::SetAllocationCollection

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 156 · function

```
void FMallocLeakDetection::SetAllocationCollection(bool bEnabled,int32 Size)
```

AST · строки 156–165

```
158 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
159 Записывает в bCaptureAllocs значение bEnabled
161 Если (bEnabled)
163   Записывает в MinAllocationSize значение Size
```

<a id="sym-1193522"></a>

## FMallocLeakDetection::GetOpenCallstacks

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 167 · function

```
void FMallocLeakDetection::GetOpenCallstacks(TArray<CallstackHashType> & OutCallstacks,SIZE_T & OutTotalSize,const FMallocLeakReportOptions & Options)
```

AST · строки 167–248

```
170 Вызывает OutCallstacks.Empty(UniqueCallstacks.Num() + 32)
172 Записывает в OutTotalSize значение 0
174 Объявляет — TMap<CallstackHashType, float> HashesToAllocRate;
175 Вызывает HashesToAllocRate.Empty(UniqueCallstacks.Num() + 32)
178 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
181 Записывает в bRecursive значение true
183 Объявляет — const int kRequiredRateCheckpoints = 3;
185 Перебор — for (const auto& Pair : UniqueCallstacks)
187   Объявляет — const FCallstackTrack& Callstack = Pair.Value;
190   Если (Options.RateFilter > 0.0f && (Callstack.NumCheckPoints < kRequiredRateCheckpoints || Callstack.BytesPerFrame < Options.RateFilter))
192     Переходит к следующей итерации — continue;
196   Если (Options.OnlyNonDeleters && (KnownDeleters.Contains(Callstack.CachedHash) || KnownTrimmers.Contains(Callstack.CachedHash)))
199     Переходит к следующей итерации — continue;
203   Если (Options.FrameStart > Callstack.LastFrame)
205     Переходит к следующей итерации — continue;
208   Если (Options.FrameEnd && Options.FrameEnd < Callstack.LastFrame)
210     Переходит к следующей итерации — continue;
214   Если (Callstack.Size < Options.SizeFilter)
216     Переходит к следующей итерации — continue;
219   Вызывает HashesToAllocRate.Add(Callstack.CachedHash, Callstack.BytesPerFrame)
221   Вызывает OutCallstacks.Add(Pair.Key)
223   Обновляет OutTotalSize операцией += с Callstack.Size
227 Вызывает OutCallstacks.Sort([this, &Options, &HashesToAllocRate](CallstackHashType lhs, CallstackHashType rhs) { if (Options.SortBy == FMallocLeakReportOptions::ESortOption::SortRate) { return HashesToAllocRate[lhs] >= HashesToAllocRate[rhs]; } FCallstackTrack& Left = UniqueCallstacks[lhs]; FCallstackTrack& Right = UniqueCallstacks[rhs]; if (Options.SortBy == FMallocLeakReportOptions::ESortOption::SortHash) { return Left.CachedHash < Right.CachedHash; } // else sort by Ascending size return Left.Size >= Right.Size; })
246 Записывает в bRecursive значение false
```

<a id="sym-1193523"></a>

## FMallocLeakDetection::GetOpenCallstacks::__anon609055030102

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 227 · function

```
FMallocLeakDetection::GetOpenCallstacks::__anon609055030102(CallstackHashType lhs, CallstackHashType rhs)
```

Лямбда AST · строки 227–244

```
227 Захват лямбды — [this, &Options, &HashesToAllocRate]
229 Если (Options.SortBy == FMallocLeakReportOptions::ESortOption::SortRate)
231   Возвращает HashesToAllocRate[lhs] >= HashesToAllocRate[rhs]
234 Объявляет — FCallstackTrack& Left = UniqueCallstacks[lhs];
235 Объявляет — FCallstackTrack& Right = UniqueCallstacks[rhs];
237 Если (Options.SortBy == FMallocLeakReportOptions::ESortOption::SortHash)
239   Возвращает Left.CachedHash < Right.CachedHash
243 Возвращает Left.Size >= Right.Size
```

<a id="sym-1193524"></a>

## FMallocLeakDetection::CheckpointLinearFit

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 250 · function

```
void FMallocLeakDetection::CheckpointLinearFit()
```

AST · строки 250–268

```
252 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
254 Объявляет — float FrameNum = float(GFrameCounter);
255 Объявляет — float FrameNum2 = FrameNum * FrameNum;
257 Перебор — for (auto& Pair : UniqueCallstacks)
259   Объявляет — FCallstackTrack& Callstack = Pair.Value;
261   Операция — Callstack.NumCheckPoints++
262   Обновляет Callstack.SumOfFramesNumbers операцией += с FrameNum
263   Обновляет Callstack.SumOfFramesNumbersSquared операцией += с FrameNum2
264   Обновляет Callstack.SumOfMemory операцией += с float(Callstack.Size)
265   Обновляет Callstack.SumOfMemoryTimesFrameNumber операцией += с float(Callstack.Size) * FrameNum
266   Вызывает Callstack.GetLinearFit()
```

<a id="sym-1193525"></a>

## FMallocLeakDetection::FCallstackTrack::GetLinearFit

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 270 · function

```
void FMallocLeakDetection::FCallstackTrack::GetLinearFit()
```

Границы Ctags · строки 270–290

```
272 Записывает в Baseline значение 0.0f
273 Записывает в BytesPerFrame значение 0.0f
274 Объявляет — float DetInv = (float(NumCheckPoints) * SumOfFramesNumbersSquared) - (2.0f * SumOfFramesNumbers);
275 Если (!NumCheckPoints || DetInv == 0.0f)
277   Завершает вызов без значения
279 Объявляет — float Det = 1.0f / DetInv;
281 Объявляет — float AtAInv[2][2];
283 Записывает в AtAInv[0][0] значение Det * SumOfFramesNumbersSquared
284 Записывает в AtAInv[0][1] значение -Det * SumOfFramesNumbers
285 Записывает в AtAInv[1][0] значение -Det * SumOfFramesNumbers
286 Записывает в AtAInv[1][1] значение Det * float(NumCheckPoints)
288 Записывает в Baseline значение AtAInv[0][0] * SumOfMemory + AtAInv[0][1] * SumOfMemoryTimesFrameNumber
289 Записывает в BytesPerFrame значение AtAInv[1][0] * SumOfMemory + AtAInv[1][1] * SumOfMemoryTimesFrameNumber
```

<a id="sym-1193526"></a>

## FMallocLeakDetection::DumpOpenCallstacks

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 292 · function

```
int32 FMallocLeakDetection::DumpOpenCallstacks(const TCHAR * FileName,const FMallocLeakReportOptions & Options)
```

AST · строки 292–438

```
294 Вызывает check(FCString::Strlen(FileName))
296 Объявляет — SIZE_T ReportedSize = 0;
297 Объявляет — SIZE_T TotalSize = 0;
298 Объявляет — TArray<CallstackHashType> SortedKeys;
300 Вызывает GetOpenCallstacks(SortedKeys, ReportedSize, Options)
303 Если (SortedKeys.Num() == 0)
305   Возвращает 0
308 Объявляет — FOutputDevice* ReportAr = nullptr;
309 Объявляет — FArchive* FileAr = nullptr;
310 Объявляет — FOutputDeviceArchiveWrapper* FileArWrapper = nullptr;
312 Если (Options.OutputDevice)
314   Записывает в ReportAr значение Options.OutputDevice
316 Иначе
318   Ветка препроцессора — #if ALLOW_DEBUG_FILES
319     Объявляет — const FString PathName = *(FPaths::ProfilingDir() + TEXT("memreports/"));
320     Вызывает IFileManager::Get().MakeDirectory(*PathName)
322     Объявляет — FString FilePath = PathName + CreateProfileFilename(FileName, TEXT(""), true);
324     Записывает в FileAr значение IFileManager::Get().CreateDebugFileWriter(*FilePath)
325     Записывает в FileArWrapper значение new FOutputDeviceArchiveWrapper(FileAr)
326     Записывает в ReportAr значение FileArWrapper
327     Ветка препроцессора — #else
329       Возвращает 0
333 Объявляет — const float InvToMb = 1.0 / (1024 * 1024);
334 Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
336 Вызывает ReportAr->Logf(TEXT("Current Time: %s, Current Frame %d"), *FDateTime::Now().ToString(TEXT("%m.%d-%H.%M.%S")), GFrameCounter)
338 Вызывает ReportAr->Logf(TEXT("Current Memory: %.02fMB (Peak: %.02fMB)."), (float)MemoryStats.UsedPhysical * InvToMb, (float)MemoryStats.PeakUsedPhysical * InvToMb)
342 Вызывает ReportAr->Logf(TEXT("Tracking %d callstacks that hold %.02fMB"), UniqueCallstacks.Num(), (float)TotalTracked * InvToMb)
344 Вызывает ReportAr->Logf(TEXT("Allocation filter: %dKB"), MinAllocationSize / 1024)
345 Вызывает ReportAr->Logf(TEXT("Report filter: %dKB"), Options.SizeFilter / 1024)
346 Вызывает ReportAr->Logf(TEXT("Have %i open callstacks at frame: %i"), UniqueCallstacks.Num(),(int32)GFrameCounter)
349 Вызывает ReportAr->Logf(TEXT("Dumping %d callstacks that hold more than %uKBs and total %uKBs"), SortedKeys.Num(), Options.SizeFilter / 1024, ReportedSize / 1024)
352 Объявляет — const int32 MaxCallstackLineChars = 2048;
353 Объявляет — char CallstackString[MaxCallstackLineChars];
354 Объявляет — TCHAR CallstackStringWide[MaxCallstackLineChars];
355 Вызывает FMemory::Memzero(CallstackString)
357 Перебор — for (const auto& Key : SortedKeys)
359   Объявляет — FCallstackTrack Callstack;
362   Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
363   Если (UniqueCallstacks.Contains(Key) == false)
364     Переходит к следующей итерации — continue;
366   Записывает в Callstack значение UniqueCallstacks[Key]
369   Объявляет — bool KnownDeleter = KnownDeleters.Contains(Callstack.GetHash());
370   Объявляет — bool KnownTrimmer = KnownTrimmers.Contains(Callstack.CachedHash);
372   Вызывает ReportAr->Logf(TEXT("\nAllocSize: %i KB, Num: %i, FirstFrame %i, LastFrame %i, KnownDeleter: %d, KnownTrimmer: %d, Alloc Rate %.2fB/frame") , Callstack.Size / 1024 , Callstack.Count , Callstack.FirstFrame , Callstack.LastFrame , KnownDeleter , KnownTrimmer , Callstack.BytesPerFrame)
381   Цикл — for (int32 i = 0; i < FCallstackTrack::Depth; ++i)
383     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(i, Callstack.Callstack[i], CallstackString, MaxCallstackLineChars)
385     Если (Callstack.Callstack[i] && FCStringAnsi::Strlen(CallstackString) > 0)
388       Цикл — for (int32 CurrChar = 0; CurrChar < MaxCallstackLineChars; ++CurrChar)
390         Записывает в CallstackStringWide[CurrChar] значение CallstackString[CurrChar]
393       Вызывает ReportAr->Logf(TEXT("%s"), CallstackStringWide)
395     Вызывает FMemory::Memzero(CallstackString)
398   Объявляет — TArray<FString> SortedContexts;
400   Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
401   Записывает в bRecursive значение true
403   Перебор — for (const TPair<void*, FCallstackTrack>& Pair : CopyTemp(OpenPointers))
405     Если (Pair.Value.CachedHash == Key)
407       Если (PointerContexts.Contains(Pair.Key))
409         Вызывает SortedContexts.Add(*PointerContexts.Find(Pair.Key))
413   Записывает в bRecursive значение false
415   Если (SortedContexts.Num())
417     Вызывает ReportAr->Logf(TEXT("%d contexts:"), SortedContexts.Num(), CallstackStringWide)
419     Вызывает SortedContexts.Sort()
421     Перебор — for (const auto& Str : SortedContexts)
423       Вызывает ReportAr->Logf(TEXT("\t%s"), *Str)
427   Вызывает ReportAr->Logf(TEXT("\n"))
430 Если (FileArWrapper != nullptr)
432   Вызывает FileArWrapper->TearDown()
433   Операция — delete FileArWrapper
434   Операция — delete FileAr
437 Возвращает SortedKeys.Num()
```

<a id="sym-1193527"></a>

## FMallocLeakDetection::ClearData

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 440 · function

```
void FMallocLeakDetection::ClearData()
```

AST · строки 440–456

```
442 Объявляет — bool OldCapture = bCaptureAllocs;
444 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
445 Записывает в bCaptureAllocs значение false
448 Вызывает OpenPointers.Empty()
449 Вызывает UniqueCallstacks.Empty()
450 Вызывает PointerContexts.Empty()
453 Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
454 Записывает в bCaptureAllocs значение OldCapture
```

<a id="sym-1193528"></a>

## FMallocLeakDetection::Malloc

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 458 · function

```
void FMallocLeakDetection::Malloc(void * Ptr,SIZE_T Size)
```

AST · строки 458–512

```
460 Если (Ptr)
462   Объявляет — bool Enabled = bCaptureAllocs && IsDisabledForThisThread() == false;
464   Если (Enabled && (MinAllocationSize == 0 || Size >= MinAllocationSize))
466     Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
468     Если (!bRecursive)
470       Записывает в bRecursive значение true
471       Объявляет — FCallstackTrack Callstack;
472       Вызывает FPlatformStackWalk::CaptureStackBackTrace(Callstack.Callstack, FCallstackTrack::Depth)
473       Записывает в Callstack.FirstFrame значение (uint32)GFrameCounter
474       Записывает в Callstack.LastFrame значение (uint32)GFrameCounter
475       Записывает в Callstack.Size значение Size
476       Вызывает AddCallstack(Callstack)
477       Вызывает OpenPointers.Add(Ptr, Callstack)
478       Операция — AllocsWithoutCompact++
480       Объявляет — TArray<FContextString>* TLContexts = (TArray<FContextString>*)FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().ContextsTLSID);
482       Если (TLContexts && TLContexts->Num())
484         Объявляет — FString Context;
486         Цикл — for (int i = TLContexts->Num() - 1; i >= 0; i--)
488           Если (Context.Len())
490             Обновляет Context операцией += с TEXT(".")
493           Обновляет Context операцией += с (*TLContexts)[i].Buffer
496         Вызывает PointerContexts.Add(Ptr, Context)
499       Если (AllocsWithoutCompact >= 100000)
501         Вызывает OpenPointers.Compact()
502         Вызывает OpenPointers.Shrink()
503         Записывает в AllocsWithoutCompact значение 0
506       Записывает в bRecursive значение false
```

<a id="sym-1193529"></a>

## FMallocLeakDetection::Realloc

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 514 · function

```
void FMallocLeakDetection::Realloc(void * OldPtr,SIZE_T OldSize,void * NewPtr,SIZE_T NewSize)
```

AST · строки 514–613

```
516 Если (bCaptureAllocs || OpenPointers.Num())
518   Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
520   Если (bRecursive)
522     Завершает вызов без значения
527   Если (OldPtr != NewPtr)
529     Объявляет — FCallstackTrack* Callstack = OpenPointers.Find(OldPtr);
530     Объявляет — CallstackHashType OldHash = 0;
531     Объявляет — bool WasKnownDeleter = false;
533     Если (Callstack)
535       Записывает в OldSize значение Callstack->Size
536       Записывает в OldHash значение Callstack->GetHash()
537       Записывает в WasKnownDeleter значение KnownDeleters.Contains(OldHash)
542     Вызывает Malloc(NewPtr, NewSize)
545     Если (OldPtr && NewPtr)
547       Объявляет — FString* OldContext = PointerContexts.Find(OldPtr);
548       Объявляет — FString* NewContext = PointerContexts.Find(NewPtr);
550       Если (OldContext && !NewContext)
552         Объявляет — FString Tmp = *OldContext;
553         Записывает в PointerContexts.Add(NewPtr) значение Tmp
557     Вызывает Free(OldPtr)
560     Если (OldPtr != nullptr)
563       Если (NewSize < OldSize)
566         Записывает в bRecursive значение true
570         Если (OldHash)
572           Вызывает KnownTrimmers.Add(OldHash)
575         Объявляет — FCallstackTrack* NewCallstack = OpenPointers.Find(NewPtr);
579         Если (NewCallstack)
581           Если (NewSize > 0)
583             Вызывает KnownTrimmers.Add(NewCallstack->CachedHash)
587         Записывает в bRecursive значение false
592       Если (OldHash && NewSize > 0 && WasKnownDeleter == false)
594         Вызывает KnownDeleters.Remove(OldHash)
598   Иначе
602     Объявляет — TArray<FContextString>* TLContexts = (TArray<FContextString>*)FPlatformTLS::GetTlsValue(FMallocLeakDetectionStatics::Get().ContextsTLSID);
604     Если (TLContexts && TLContexts->Num())
606       Записывает в bRecursive значение true
607       Вызывает PointerContexts.Remove(OldPtr)
608       Записывает в PointerContexts.FindOrAdd(NewPtr) значение TLContexts->Top().Buffer
609       Записывает в bRecursive значение false
```

<a id="sym-1193530"></a>

## FMallocLeakDetection::Free

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 615 · function

```
void FMallocLeakDetection::Free(void * Ptr)
```

AST · строки 615–641

```
617 Если (Ptr)
619   Если (bCaptureAllocs || OpenPointers.Num())
621     Объявляет — FScopeLock Lock(&AllocatedPointersCritical);
622     Если (!bRecursive)
624       Записывает в bRecursive значение true
625       Объявляет — FCallstackTrack* Callstack = OpenPointers.Find(Ptr);
626       Если (Callstack)
628         Вызывает RemoveCallstack(*Callstack)
629         Вызывает KnownDeleters.Add(Callstack->GetHash())
631       Вызывает OpenPointers.Remove(Ptr)
632       Записывает в bRecursive значение false
635     Если (PointerContexts.Contains(Ptr))
637       Вызывает PointerContexts.Remove(Ptr)
```

<a id="sym-1193531"></a>

## FMallocLeakDetectionProxy::FMallocLeakDetectionProxy

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 645 · function

```
FMallocLeakDetectionProxy::FMallocLeakDetectionProxy(FMalloc * InMalloc)
```

AST · строки 645–651

```
646 Инициализирует — : UsedMalloc(InMalloc) , Verify(FMallocLeakDetection::Get())
649 Вызывает check(ProxySingleton == nullptr)
650 Записывает в ProxySingleton значение this
```

<a id="sym-1193532"></a>

## FMallocLeakDetectionProxy::Get

Source/Runtime/Core/Private/HAL/MallocLeakDetection.cpp, строка 653 · function

```
FMallocLeakDetectionProxy & FMallocLeakDetectionProxy::Get()
```

Границы Ctags · строки 653–657

```
655 Вызывает check(ProxySingleton)
656 Возвращает *ProxySingleton
```

<a id="sym-1193533"></a>

## FMallocLeakDetectionProxy::FMallocLeakDetectionProxy

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 37 · prototype

```
FMallocLeakDetectionProxy::FMallocLeakDetectionProxy(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193531)

<a id="sym-1193534"></a>

## FMallocLeakDetectionProxy::Get

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 39 · prototype

```
FMallocLeakDetectionProxy & FMallocLeakDetectionProxy::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193532)

<a id="sym-1193535"></a>

## FMallocLeakDetectionProxy::Malloc

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 41 · function

```
void * FMallocLeakDetectionProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 41–46

```
43 Объявляет — void* Result = UsedMalloc->Malloc(Size, Alignment);
44 Вызывает Verify.Malloc(Result, Size)
45 Возвращает Result
```

<a id="sym-1193536"></a>

## FMallocLeakDetectionProxy::Realloc

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 48 · function

```
void * FMallocLeakDetectionProxy::Realloc(void * OldPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 48–55

```
50 Объявляет — SIZE_T OldSize(0);
51 Вызывает GetAllocationSize(OldPtr, OldSize)
52 Объявляет — void* NewPtr = UsedMalloc->Realloc(OldPtr, NewSize, Alignment);
53 Вызывает Verify.Realloc(OldPtr, OldSize, NewPtr, NewSize)
54 Возвращает NewPtr
```

<a id="sym-1193537"></a>

## FMallocLeakDetectionProxy::Free

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 57 · function

```
void FMallocLeakDetectionProxy::Free(void * Ptr)
```

AST · строки 57–64

```
59 Если (Ptr)
61   Вызывает Verify.Free(Ptr)
62   Вызывает UsedMalloc->Free(Ptr)
```

<a id="sym-1193538"></a>

## FMallocLeakDetectionProxy::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 66 · function

```
void FMallocLeakDetectionProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1193539"></a>

## FMallocLeakDetectionProxy::GetAllocatorStats

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 71 · function

```
void FMallocLeakDetectionProxy::GetAllocatorStats(FGenericMemoryStats & OutStats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает UsedMalloc->GetAllocatorStats(OutStats)
```

<a id="sym-1193540"></a>

## FMallocLeakDetectionProxy::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 76 · function

```
void FMallocLeakDetectionProxy::DumpAllocatorStats(FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 76–80

```
79 Вызывает UsedMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1193541"></a>

## FMallocLeakDetectionProxy::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 82 · function

```
bool FMallocLeakDetectionProxy::IsInternallyThreadSafe() const
```

Возвращает результат UsedMalloc->IsInternallyThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает UsedMalloc->IsInternallyThreadSafe()
```

<a id="sym-1193542"></a>

## FMallocLeakDetectionProxy::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 87 · function

```
bool FMallocLeakDetectionProxy::ValidateHeap()
```

Возвращает результат UsedMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает UsedMalloc->ValidateHeap()
```

<a id="sym-1193543"></a>

## FMallocLeakDetectionProxy::Exec

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 92 · function

```
bool FMallocLeakDetectionProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UsedMalloc->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193544"></a>

## FMallocLeakDetectionProxy::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 97 · function

```
bool FMallocLeakDetectionProxy::GetAllocationSize(void * Original,SIZE_T & OutSize)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original, OutSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает UsedMalloc->GetAllocationSize(Original, OutSize)
```

<a id="sym-1193545"></a>

## FMallocLeakDetectionProxy::QuantizeSize

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 102 · function

```
SIZE_T FMallocLeakDetectionProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1193546"></a>

## FMallocLeakDetectionProxy::Trim

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 107 · function

```
void FMallocLeakDetectionProxy::Trim(bool bTrimThreadCaches)
```

Возвращает результат UsedMalloc->Trim с аргументами bTrimThreadCaches. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1193547"></a>

## FMallocLeakDetectionProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 111 · function

```
void FMallocLeakDetectionProxy::SetupTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1193548"></a>

## FMallocLeakDetectionProxy::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 116 · function

```
void FMallocLeakDetectionProxy::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1193549"></a>

## FMallocLeakDetectionProxy::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 121 · function

```
void FMallocLeakDetectionProxy::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1193550"></a>

## FMallocLeakDetectionProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 126 · function

```
void FMallocLeakDetectionProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1193551"></a>

## FMallocLeakDetectionProxy::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 131 · function

```
const TCHAR * FMallocLeakDetectionProxy::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1193552"></a>

## FMallocLeakDetectionProxy::OnMallocInitialized

Source/Runtime/Core/Private/HAL/MallocLeakDetectionProxy.h, строка 136 · function

```
void FMallocLeakDetectionProxy::OnMallocInitialized()
```

Передаёт управление UsedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает UsedMalloc->OnMallocInitialized()
```

<a id="sym-1193553"></a>

## FMallocLibpas::FMallocLibpas

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 14 · function

```
FMallocLibpas::FMallocLibpas()
```

AST · строки 14–20

```
16 Если (!FPlatformProcess::SupportsMultithreading())
18   Вызывает pas_scavenger_suspend()
```

<a id="sym-1193554"></a>

## FMallocLibpas::TryMalloc

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 22 · function

```
void * FMallocLibpas::TryMalloc(SIZE_T Size,uint32 Alignment)
```

Возвращает результат bmalloc_try_allocate_with_alignment с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает bmalloc_try_allocate_with_alignment(Size, Alignment)
```

<a id="sym-1193555"></a>

## FMallocLibpas::Malloc

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 27 · function

```
void * FMallocLibpas::Malloc(SIZE_T Size,uint32 Alignment)
```

Возвращает результат bmalloc_allocate_with_alignment с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает bmalloc_allocate_with_alignment(Size, Alignment)
```

<a id="sym-1193556"></a>

## FMallocLibpas::TryRealloc

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 32 · function

```
void * FMallocLibpas::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Возвращает результат bmalloc_try_reallocate_with_alignment с аргументами Ptr, NewSize, Alignment, pas_reallocate_free_if_successful. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает bmalloc_try_reallocate_with_alignment(Ptr, NewSize, Alignment, pas_reallocate_free_if_successful)
```

<a id="sym-1193557"></a>

## FMallocLibpas::Realloc

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 37 · function

```
void * FMallocLibpas::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Возвращает результат bmalloc_reallocate_with_alignment с аргументами Ptr, NewSize, Alignment, pas_reallocate_free_if_successful. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает bmalloc_reallocate_with_alignment(Ptr, NewSize, Alignment, pas_reallocate_free_if_successful)
```

<a id="sym-1193558"></a>

## FMallocLibpas::Free

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 42 · function

```
void FMallocLibpas::Free(void * Ptr)
```

Передаёт управление bmalloc_deallocate с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает bmalloc_deallocate(Ptr)
```

<a id="sym-1193559"></a>

## FMallocLibpas::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 47 · function

```
bool FMallocLibpas::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 47–51

```
49 Записывает в SizeOut значение bmalloc_get_allocation_size(Original)
50 Возвращает true
```

<a id="sym-1193560"></a>

## FMallocLibpas::Trim

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 53 · function

```
void FMallocLibpas::Trim(bool bTrimThreadCaches)
```

AST · строки 53–63

```
55 Если (bTrimThreadCaches)
57   Вызывает pas_scavenger_run_synchronously_now()
59 Иначе
61   Вызывает pas_scavenger_do_everything_except_remote_tlcs()
```

<a id="sym-1193561"></a>

## FMallocLibpas::OnPreFork

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 65 · function

```
void FMallocLibpas::OnPreFork()
```

AST · строки 65–71

```
67 Если (!FPlatformProcess::SupportsMultithreading())
69   Вызывает check(pas_scavenger_should_suspend_count)
```

<a id="sym-1193562"></a>

## FMallocLibpas::OnPostFork

Source/Runtime/Core/Private/HAL/MallocLibpas.cpp, строка 73 · function

```
void FMallocLibpas::OnPostFork()
```

AST · строки 73–79

```
75 Если (FForkProcessHelper::IsForkedMultithreadInstance())
77   Вызывает pas_scavenger_resume()
```

<a id="sym-1193563"></a>

## UE::Mimalloc::ApplyMemoryResetDelayChange

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 37 · function

```
void UE::Mimalloc::ApplyMemoryResetDelayChange(IConsoleVariable * InConsolveVariable=nullptr)
```

Передаёт управление mi_option_set с аргументами mi_option_reset_delay, GMiMallocMemoryResetDelay. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает mi_option_set(mi_option_reset_delay, GMiMallocMemoryResetDelay)
```

<a id="sym-1193564"></a>

## UE::Mimalloc::OnAlloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 52 · function

```
void UE::Mimalloc::OnAlloc(void * Ptr,size_t Size,bool bIsLarge,bool bCommitted)
```

AST · строки 52–59

```
54 Если (bCommitted)
56   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
57   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
```

<a id="sym-1193565"></a>

## UE::Mimalloc::OnFree

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 62 · function

```
void UE::Mimalloc::OnFree(void * Ptr,size_t Size)
```

AST · строки 62–67

```
64 Операция — (void)Size
65 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
66 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
```

<a id="sym-1193566"></a>

## UE::Mimalloc::OnCommit

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 70 · function

```
void UE::Mimalloc::OnCommit(void * Ptr,size_t Size)
```

AST · строки 70–74

```
72 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
73 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
```

<a id="sym-1193567"></a>

## UE::Mimalloc::OnDecommit

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 77 · function

```
void UE::Mimalloc::OnDecommit(void * Ptr,size_t Size,bool)
```

AST · строки 77–81

```
79 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
80 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
```

<a id="sym-1193568"></a>

## UE::Mimalloc::SetupTrackingIfAvailable

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 83 · function

```
void UE::Mimalloc::SetupTrackingIfAvailable()
```

AST · строки 83–91

```
85 Объявляет — mi_ext_os_tracking_t hooks {};
86 Записывает в hooks.on_alloc значение OnAlloc
87 Записывает в hooks.on_free значение OnFree
88 Записывает в hooks.on_commit значение OnCommit
89 Записывает в hooks.on_decommit значение OnDecommit
90 Вызывает mi_ext_set_os_tracking(&hooks)
```

<a id="sym-1193569"></a>

## UE::Mimalloc::SetupTrackingIfAvailable

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 93 · function

```
void UE::Mimalloc::SetupTrackingIfAvailable()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1193570"></a>

## FMallocMimalloc::FMallocMimalloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 97 · function

```
FMallocMimalloc::FMallocMimalloc()
```

AST · строки 97–122

```
99 Вызывает FPlatformMemory::MiMallocInit()
101 Вызывает UE::Mimalloc::ApplyMemoryResetDelayChange()
103 Ветка препроцессора — #if AGGRESSIVE_MEMORY_SAVING
104   Ветка препроцессора — # if MI_MALLOC_VERSION == 212
105     Вызывает mi_option_set(mi_option_deprecated_page_reset, 1)
106     Вызывает mi_option_set(mi_option_abandoned_page_purge, 1)
107     Вызывает mi_option_set(mi_option_deprecated_segment_reset, 1)
108     Вызывает mi_option_set(mi_option_purge_delay, 0)
109     Ветка препроцессора — # else
110       Вызывает mi_option_set(mi_option_reset_decommits, 1)
111       Вызывает mi_option_set(mi_option_page_reset, 1)
112       Вызывает mi_option_set(mi_option_abandoned_page_reset, 1)
113       Вызывает mi_option_set(mi_option_segment_reset, 1)
114       Вызывает mi_option_set(mi_option_reset_delay, 0)
115       Вызывает mi_option_set(mi_option_segment_decommit_delay, 0)
118   Вызывает mi_option_set(mi_option_eager_commit_delay, 4)
121 Вызывает UE::Mimalloc::SetupTrackingIfAvailable()
```

<a id="sym-1193571"></a>

## FMallocMimalloc::TryMalloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 124 · function

```
void * FMallocMimalloc::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 124–154

```
126 Ветка препроцессора — #if !UE_BUILD_SHIPPING
127   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
128   Если (LocalMaxSingleAlloc != 0 && Size > LocalMaxSingleAlloc)
130     Возвращает nullptr
134 Объявляет — void* NewPtr = nullptr;
136 Если (Alignment != DEFAULT_ALIGNMENT)
138   Записывает в Alignment значение FMath::Max(uint32(Size >= 16 ? 16 : 8), Alignment)
139   Записывает в NewPtr значение mi_malloc_aligned(Size, Alignment)
141 Иначе
143   Записывает в NewPtr значение mi_malloc_aligned(Size, uint32(Size >= 16 ? 16 : 8))
146 Ветка препроцессора — #if UE_BUILD_DEBUG
147   Если (Size && NewPtr != nullptr)
149     Вызывает FMemory::Memset(NewPtr, DEBUG_FILL_NEW, mi_usable_size(NewPtr))
153 Возвращает NewPtr
```

<a id="sym-1193572"></a>

## FMallocMimalloc::Malloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 156 · function

```
void * FMallocMimalloc::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 156–166

```
158 Объявляет — void* Result = TryMalloc(Size, Alignment);
160 Если (Result == nullptr && Size)
162   Вызывает OutOfMemory(Size, Alignment)
165 Возвращает Result
```

<a id="sym-1193573"></a>

## FMallocMimalloc::TryRealloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 168 · function

```
void * FMallocMimalloc::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 168–221

```
170 Ветка препроцессора — #if !UE_BUILD_SHIPPING
171   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
172   Если (LocalMaxSingleAlloc != 0 && NewSize > LocalMaxSingleAlloc)
174     Возвращает nullptr
178 Ветка препроцессора — #if UE_BUILD_DEBUG
179   Объявляет — SIZE_T OldSize = 0;
180   Если (Ptr)
182     Записывает в OldSize значение mi_malloc_size(Ptr)
183     Если (NewSize < OldSize)
185       Вызывает FMemory::Memset((uint8*)Ptr + NewSize, DEBUG_FILL_FREED, OldSize - NewSize)
189 Объявляет — void* NewPtr = nullptr;
191 Если (NewSize == 0)
193   Вызывает mi_free(Ptr)
195   Возвращает nullptr
198 Ветка препроцессора — #if PLATFORM_MAC
200   Записывает в Alignment значение AlignArbitrary(FMath::Max((uint32)16, Alignment), (uint32)16)
201   Записывает в NewPtr значение mi_realloc_aligned(Ptr, NewSize, Alignment)
202   Ветка препроцессора — #else
203     Если (Alignment != DEFAULT_ALIGNMENT)
205       Записывает в Alignment значение FMath::Max(NewSize >= 16 ? (uint32)16 : (uint32)8, Alignment)
206       Записывает в NewPtr значение mi_realloc_aligned(Ptr, NewSize, Alignment)
208     Иначе
210       Записывает в NewPtr значение mi_realloc(Ptr, NewSize)
213 Ветка препроцессора — #if UE_BUILD_DEBUG
214   Если (NewPtr && NewSize > OldSize )
216     Вызывает FMemory::Memset((uint8*)NewPtr + OldSize, DEBUG_FILL_NEW, mi_usable_size(NewPtr) - OldSize)
220 Возвращает NewPtr
```

<a id="sym-1193574"></a>

## FMallocMimalloc::Realloc

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 223 · function

```
void * FMallocMimalloc::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 223–233

```
225 Объявляет — void* Result = TryRealloc(Ptr, NewSize, Alignment);
227 Если (Result == nullptr && NewSize)
229   Вызывает OutOfMemory(NewSize, Alignment)
232 Возвращает Result
```

<a id="sym-1193575"></a>

## FMallocMimalloc::Free

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 235 · function

```
void FMallocMimalloc::Free(void * Ptr)
```

AST · строки 235–245

```
237 Если ( !Ptr )
239   Завершает вызов без значения
241 Ветка препроцессора — #if UE_BUILD_DEBUG
242   Вызывает FMemory::Memset(Ptr, DEBUG_FILL_FREED, mi_usable_size(Ptr))
244 Вызывает mi_free(Ptr)
```

<a id="sym-1193576"></a>

## FMallocMimalloc::MallocZeroed

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 247 · function

```
void * FMallocMimalloc::MallocZeroed(SIZE_T Size,uint32 Alignment)
```

AST · строки 247–257

```
249 Объявляет — void* Result = TryMallocZeroed(Size, Alignment);
251 Если (Result == nullptr && Size)
253   Вызывает OutOfMemory(Size, Alignment)
256 Возвращает Result
```

<a id="sym-1193577"></a>

## FMallocMimalloc::TryMallocZeroed

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 259 · function

```
void * FMallocMimalloc::TryMallocZeroed(SIZE_T Size,uint32 Alignment)
```

AST · строки 259–282

```
261 Ветка препроцессора — #if !UE_BUILD_SHIPPING
262   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
263   Если (LocalMaxSingleAlloc != 0 && Size > LocalMaxSingleAlloc)
265     Возвращает nullptr
269 Объявляет — void* NewPtr = nullptr;
271 Если (Alignment != DEFAULT_ALIGNMENT)
273   Записывает в Alignment значение FMath::Max(uint32(Size >= 16 ? 16 : 8), Alignment)
274   Записывает в NewPtr значение mi_zalloc_aligned(Size, Alignment)
276 Иначе
278   Записывает в NewPtr значение mi_zalloc_aligned(Size, uint32(Size >= 16 ? 16 : 8))
281 Возвращает NewPtr
```

<a id="sym-1193578"></a>

## FMallocMimalloc::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 284 · function

```
bool FMallocMimalloc::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 284–288

```
286 Записывает в SizeOut значение mi_malloc_size(Original)
287 Возвращает true
```

<a id="sym-1193579"></a>

## FMallocMimalloc::Trim

Source/Runtime/Core/Private/HAL/MallocMimalloc.cpp, строка 290 · function

```
void FMallocMimalloc::Trim(bool bTrimThreadCaches)
```

Передаёт управление mi_collect с аргументами bTrimThreadCaches. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает mi_collect(bTrimThreadCaches)
```

<a id="sym-1193580"></a>

## FMallocReplayProxyCloserOnExit::~FMallocReplayProxyCloserOnExit

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 19 · function

```
FMallocReplayProxyCloserOnExit::~FMallocReplayProxyCloserOnExit()
```

AST · строки 19–25

```
21 Если (InstanceToClose)
23   Вызывает InstanceToClose->CloseHistory()
```

<a id="sym-1193581"></a>

## FMallocReplayProxy::FMallocReplayProxy

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 31 · function

```
FMallocReplayProxy::FMallocReplayProxy(FMalloc * InMalloc)
```

AST · строки 31–49

```
32 Инициализирует — : UsedMalloc(InMalloc) , CurrentCacheIdx(0) , OperationNumber(0)
36 Вызывает checkf(UsedMalloc, TEXT("FMallocReplayProxy is used without a valid malloc!"))
38 Объявляет — char Buf[128];
39 Вызывает FCStringAnsi::Sprintf(Buf, "mallocreplay-pid-%d.txt", FPlatformProcess::GetCurrentProcessId())
40 Записывает в HistoryFile значение fopen(Buf, "wb")
42 Если (HistoryFile)
44   Вызывает fprintf(HistoryFile, "Operation ResultPointer PointerIn SizeIn AlignmentIn\n")
47   Записывает в MallocReplayProxyCloserOnExit.InstanceToClose значение this
```

<a id="sym-1193582"></a>

## FMallocReplayProxy::~FMallocReplayProxy

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 51 · function

```
FMallocReplayProxy::~FMallocReplayProxy()
```

Передаёт управление CloseHistory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает CloseHistory()
```

<a id="sym-1193583"></a>

## FMallocReplayProxy::CloseHistory

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 56 · function

```
void FMallocReplayProxy::CloseHistory()
```

AST · строки 56–67

```
58 Объявляет — FScopeLock Lock(&HistoryLock);
60 Вызывает DumpHistoryToDisk()
61 Если (HistoryFile)
63   Вызывает fprintf(HistoryFile, "\nGracefully closed\n")
64   Вызывает fclose(HistoryFile)
65   Записывает в HistoryFile значение nullptr
```

<a id="sym-1193584"></a>

## FMallocReplayProxy::DumpHistoryToDisk

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 69 · function

```
void FMallocReplayProxy::DumpHistoryToDisk()
```

AST · строки 69–80

```
71 Если (LIKELY(HistoryFile))
73   Цикл — for (int32 Idx = 0; Idx < CurrentCacheIdx; ++Idx)
75     Вызывает fprintf(HistoryFile, "%s %llu %llu %llu %u\t# %llu\n", HistoryCache[Idx].Operation, (uint64)(HistoryCache[Idx].PointerOut), (uint64)(HistoryCache[Idx].PointerIn), (uint64)HistoryCache[Idx].Size, HistoryCache[Idx].Alignment, ++OperationNumber)
79 Записывает в CurrentCacheIdx значение 0
```

<a id="sym-1193585"></a>

## FMallocReplayProxy::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 82 · function

```
void FMallocReplayProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1193586"></a>

## FMallocReplayProxy::Malloc

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 87 · function

```
void * FMallocReplayProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 87–92

```
89 Объявляет — void* Result = UsedMalloc->Malloc(Size, Alignment);
90 Вызывает AddToHistory("Malloc", Result, nullptr, Size, Alignment)
91 Возвращает Result
```

<a id="sym-1193587"></a>

## FMallocReplayProxy::Realloc

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 94 · function

```
void * FMallocReplayProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 94–99

```
96 Объявляет — void* Result = UsedMalloc->Realloc(Ptr, NewSize, Alignment);
97 Вызывает AddToHistory("Realloc", Result, Ptr, NewSize, Alignment)
98 Возвращает Result
```

<a id="sym-1193588"></a>

## FMallocReplayProxy::Free

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 101 · function

```
void FMallocReplayProxy::Free(void * Ptr)
```

AST · строки 101–108

```
103 Если (LIKELY(Ptr))
105   Вызывает UsedMalloc->Free(Ptr)
106   Вызывает AddToHistory("Free", nullptr, Ptr, 0, 0)
```

<a id="sym-1193589"></a>

## FMallocReplayProxy::QuantizeSize

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 110 · function

```
SIZE_T FMallocReplayProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1193590"></a>

## FMallocReplayProxy::UpdateStats

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 115 · function

```
void FMallocReplayProxy::UpdateStats()
```

Передаёт управление UsedMalloc->UpdateStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает UsedMalloc->UpdateStats()
```

<a id="sym-1193591"></a>

## FMallocReplayProxy::GetAllocatorStats

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 120 · function

```
void FMallocReplayProxy::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами out_Stats. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает UsedMalloc->GetAllocatorStats(out_Stats)
```

<a id="sym-1193592"></a>

## FMallocReplayProxy::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 125 · function

```
void FMallocReplayProxy::DumpAllocatorStats(class FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает UsedMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1193593"></a>

## FMallocReplayProxy::IsInternallyThreadSafe

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 130 · function

```
bool FMallocReplayProxy::IsInternallyThreadSafe() const
```

Возвращает результат UsedMalloc->IsInternallyThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает UsedMalloc->IsInternallyThreadSafe()
```

<a id="sym-1193594"></a>

## FMallocReplayProxy::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 135 · function

```
bool FMallocReplayProxy::ValidateHeap()
```

Возвращает результат UsedMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает UsedMalloc->ValidateHeap()
```

<a id="sym-1193595"></a>

## FMallocReplayProxy::Exec

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 140 · function

```
bool FMallocReplayProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UsedMalloc->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193596"></a>

## FMallocReplayProxy::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 145 · function

```
bool FMallocReplayProxy::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original, SizeOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает UsedMalloc->GetAllocationSize(Original, SizeOut)
```

<a id="sym-1193597"></a>

## FMallocReplayProxy::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 150 · function

```
const TCHAR * FMallocReplayProxy::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1193598"></a>

## FMallocReplayProxy::Trim

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 155 · function

```
void FMallocReplayProxy::Trim(bool bTrimThreadCaches)
```

Передаёт управление UsedMalloc->Trim с аргументами bTrimThreadCaches. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1193599"></a>

## FMallocReplayProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 160 · function

```
void FMallocReplayProxy::SetupTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1193600"></a>

## FMallocReplayProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocReplayProxy.cpp, строка 165 · function

```
void FMallocReplayProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1193601"></a>

## MallocStompOverrunTest

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 32 · function

```
void MallocStompOverrunTest()
```

AST · строки 32–40

```
34 Ветка препроцессора — #if !USING_CODE_ANALYSIS
35   Объявляет — const uint32 ArraySize = 4;
36   Объявляет — uint8* Pointer = new uint8[ArraySize];
38   Записывает в Pointer[ArraySize+1+ STOMPALIGNMENT] значение 0
```

<a id="sym-1193602"></a>

## FMallocStomp::FAllocationData::CalculateSentinel

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 61 · function

```
SIZE_T FMallocStomp::FAllocationData::CalculateSentinel() const
```

AST · строки 61–64

```
63 Возвращает (SIZE_T)FXxHash64::HashBuffer(this, offsetof(FAllocationData, Sentinel)).Hash
```

<a id="sym-1193603"></a>

## FMallocStomp::FMallocStomp

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 67 · function

```
FMallocStomp::FMallocStomp(const bool InUseUnderrunMode)
```

AST · строки 67–71

```
68 Инициализирует — : PageSize(FPlatformMemory::GetConstants().PageSize) , bUseUnderrunMode(InUseUnderrunMode)
70 Пустое тело функции.
```

<a id="sym-1193604"></a>

## FMallocStomp::Malloc

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 73 · function

```
void * FMallocStomp::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 73–83

```
75 Объявляет — void* Result = TryMalloc(Size, Alignment);
77 Если (Result == nullptr)
79   Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
82 Возвращает Result
```

<a id="sym-1193605"></a>

## FMallocStomp::TryMalloc

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 85 · function

```
void * FMallocStomp::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 85–195

```
87 Если (Size == 0U)
89   Записывает в Size значение 1U
93 Записывает в Alignment значение FMath::Max<uint32>(Alignment, STOMPALIGNMENT)
95 Объявляет — constexpr static SIZE_T AllocationDataSize = sizeof(FAllocationData);
97 Объявляет — const SIZE_T AlignedSize = ((Size + Alignment - 1) & -(int32)Alignment);
98 Объявляет — const SIZE_T AlignmentSize = Alignment > PageSize ? Alignment - PageSize : 0;
99 Объявляет — const SIZE_T AllocFullPageSize = (AlignedSize + AlignmentSize + AllocationDataSize + PageSize - 1) & -(SSIZE_T)PageSize;
100 Объявляет — const SIZE_T TotalAllocationSize = AllocFullPageSize + PageSize;
102 Ветка препроцессора — #if PLATFORM_UNIX || PLATFORM_MAC
103   Объявляет — void* FullAllocationPointer = mmap(nullptr, TotalAllocationSize, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
104   Ветка препроцессора — #elif PLATFORM_WINDOWS && MALLOC_STOMP_KEEP_VIRTUAL_MEMORY
107     Объявляет — void* FullAllocationPointer = nullptr;
108     Если (VirtualAddressCursor + TotalAllocationSize <= VirtualAddressMax)
110       Записывает в FullAllocationPointer значение (void*)(VirtualAddressCursor)
112     Иначе
114       Объявляет — const SIZE_T ReserveSize = FMath::Max(VirtualAddressBlockSize, TotalAllocationSize);
118       Записывает в FullAllocationPointer значение VirtualAlloc(nullptr, ReserveSize, MEM_RESERVE, PAGE_NOACCESS)
120       Записывает в VirtualAddressCursor значение UPTRINT(FullAllocationPointer)
121       Записывает в VirtualAddressMax значение VirtualAddressCursor + ReserveSize
125     Обновляет VirtualAddressCursor операцией += с TotalAllocationSize
127     Ветка препроцессора — #else
128       Объявляет — void* FullAllocationPointer = FPlatformMemory::BinnedAllocFromOS(TotalAllocationSize);
131 Если (!FullAllocationPointer)
133   Возвращает nullptr
136 Объявляет — void* ReturnedPointer = nullptr;
138 Вызывает checkSlow(IsAligned(FullAllocationPointer, PageSize))
140 Если (bUseUnderrunMode)
142   Записывает в ReturnedPointer значение Align((uint8*)FullAllocationPointer + PageSize + AllocationDataSize, Alignment)
143   Объявляет — void* AllocDataPointerStart = static_cast<FAllocationData*>(ReturnedPointer) - 1;
144   Вызывает checkSlow(AllocDataPointerStart >= FullAllocationPointer)
146   Ветка препроцессора — #if PLATFORM_WINDOWS && MALLOC_STOMP_KEEP_VIRTUAL_MEMORY
148     Объявляет — void* CommittedMemory = VirtualAlloc(AllocDataPointerStart, AllocationDataSize + AlignedSize, MEM_COMMIT, PAGE_READWRITE);
149     Если (!CommittedMemory)
152       Возвращает nullptr
154     Вызывает check(CommittedMemory == AlignDown(AllocDataPointerStart, PageSize))
155     Ветка препроцессора — #else
157       Вызывает FPlatformMemory::PageProtect((uint8*)AlignDown(AllocDataPointerStart, PageSize) - PageSize, PageSize, false, false)
160 Иначе
162   Записывает в ReturnedPointer значение AlignDown((uint8*)FullAllocationPointer + AllocFullPageSize - AlignedSize, Alignment)
163   Объявляет — void* ReturnedPointerEnd = (uint8*)ReturnedPointer + AlignedSize;
164   Вызывает checkSlow(IsAligned(ReturnedPointerEnd, PageSize))
166   Объявляет — void* AllocDataPointerStart = static_cast<FAllocationData*>(ReturnedPointer) - 1;
167   Вызывает checkSlow(AllocDataPointerStart >= FullAllocationPointer)
169   Ветка препроцессора — #if PLATFORM_WINDOWS && MALLOC_STOMP_KEEP_VIRTUAL_MEMORY
171     Объявляет — void* CommitPointerStart = AlignDown(AllocDataPointerStart, PageSize);
172     Объявляет — void* CommittedMemory = VirtualAlloc(CommitPointerStart, SIZE_T((uint8*)ReturnedPointerEnd - (uint8*)CommitPointerStart), MEM_COMMIT, PAGE_READWRITE);
173     Если (!CommittedMemory)
176       Возвращает nullptr
178     Вызывает check(CommittedMemory == CommitPointerStart)
179     Ветка препроцессора — #else
181       Вызывает FPlatformMemory::PageProtect(ReturnedPointerEnd, PageSize, false, false)
185 Вызывает checkSlow(IsAligned(FullAllocationPointer, PageSize))
186 Вызывает checkSlow(IsAligned(TotalAllocationSize, PageSize))
187 Вызывает checkSlow(IsAligned(ReturnedPointer, Alignment))
188 Вызывает checkSlow((uint8*)ReturnedPointer + AlignedSize <= (uint8*)FullAllocationPointer + TotalAllocationSize)
190 Объявляет — FAllocationData& AllocationData = static_cast<FAllocationData*>(ReturnedPointer)[-1];
191 Записывает в AllocationData значение { FullAllocationPointer, TotalAllocationSize, AlignedSize, 0 }
192 Записывает в AllocationData.Sentinel значение AllocationData.CalculateSentinel()
194 Возвращает ReturnedPointer
```

<a id="sym-1193606"></a>

## FMallocStomp::Realloc

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 197 · function

```
void * FMallocStomp::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 197–207

```
199 Объявляет — void* Result = TryRealloc(InPtr, NewSize, Alignment);
201 Если (Result == nullptr && NewSize)
203   Вызывает FPlatformMemory::OnOutOfMemory(NewSize, Alignment)
206 Возвращает Result
```

<a id="sym-1193607"></a>

## FMallocStomp::TryRealloc

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 209 · function

```
void * FMallocStomp::TryRealloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 209–236

```
211 Если (NewSize == 0U)
213   Вызывает Free(InPtr)
214   Возвращает nullptr
217 Объявляет — void* ReturnPtr = nullptr;
219 Если (InPtr != nullptr)
221   Записывает в ReturnPtr значение TryMalloc(NewSize, Alignment)
223   Если (ReturnPtr != nullptr)
225     Объявляет — FAllocationData* AllocDataPtr = reinterpret_cast<FAllocationData*>(reinterpret_cast<uint8*>(InPtr) - sizeof(FAllocationData));
226     Вызывает FMemory::Memcpy(ReturnPtr, InPtr, FMath::Min(AllocDataPtr->Size, NewSize))
227     Вызывает Free(InPtr)
230 Иначе
232   Записывает в ReturnPtr значение TryMalloc(NewSize, Alignment)
235 Возвращает ReturnPtr
```

<a id="sym-1193608"></a>

## FMallocStomp::Free

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 238 · function

```
void FMallocStomp::Free(void * InPtr)
```

AST с фрагментами · строки 238–272

```
240 Если (InPtr == nullptr)
242   Завершает вызов без значения
245 Объявляет — FAllocationData *AllocDataPtr = reinterpret_cast<FAllocationData*>(InPtr);
246 Операция — AllocDataPtr--
249 Если (AllocDataPtr->Sentinel != AllocDataPtr->CalculateSentinel())
252   Вызывает UE_DEBUG_BREAK()
255 Ветка препроцессора — #if PLATFORM_UNIX || PLATFORM_MAC
256   Вызывает munmap(AllocDataPtr->FullAllocationPointer, AllocDataPtr->FullSize)
257   Ветка препроцессора — #elif PLATFORM_WINDOWS && MALLOC_STOMP_KEEP_VIRTUAL_MEMORY
259     Ветка препроцессора — #if USING_CODE_ANALYSIS
260       Объявляет — MSVC_PRAGMA(warning(push))
261       Вызывает MSVC_PRAGMA(warning(disable : 6250))
264     Вызывает VirtualFree(AllocDataPtr->FullAllocationPointer, AllocDataPtr->FullSize, MEM_DECOMMIT)
266     Ветка препроцессора — #if USING_CODE_ANALYSIS
267       Объявляет — MSVC_PRAGMA(warning(pop))
269     Ветка препроцессора — #else
270       Вызывает FPlatformMemory::BinnedFreeToOS(AllocDataPtr->FullAllocationPointer, AllocDataPtr->FullSize)
```

<a id="sym-1193609"></a>

## FMallocStomp::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocStomp.cpp, строка 274 · function

```
bool FMallocStomp::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 274–288

```
276 Если (Original == nullptr)
278   Записывает в SizeOut значение 0U
280 Иначе
282   Объявляет — FAllocationData *AllocDataPtr = reinterpret_cast<FAllocationData*>(Original);
283   Операция — AllocDataPtr--
284   Записывает в SizeOut значение AllocDataPtr->Size
287 Возвращает true
```

<a id="sym-1193610"></a>

## MallocStomp2OverrunTest

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 27 · function

```
void MallocStomp2OverrunTest()
```

AST · строки 27–35

```
29 Ветка препроцессора — #if !USING_CODE_ANALYSIS
30   Объявляет — const uint32 ArraySize = 16;
31   Объявляет — uint8* Pointer = new uint8[ArraySize];
33   Записывает в Pointer[ArraySize+1] значение 0
```

<a id="sym-1193611"></a>

## FMallocStomp2::FMallocStomp2

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 44 · function

```
FMallocStomp2::FMallocStomp2(FMalloc * InMalloc,const bool InUseUnderrunMode)
```

AST · строки 44–49

```
45 Инициализирует — : PageSize(FPlatformMemory::GetConstants().PageSize) , UsedMalloc(InMalloc) , bUseUnderrunMode(InUseUnderrunMode)
48 Пустое тело функции.
```

<a id="sym-1193612"></a>

## FMallocStomp2::Malloc

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 51 · function

```
void * FMallocStomp2::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 51–61

```
53 Объявляет — void* Result = TryMalloc(Size, Alignment);
55 Если (Result == nullptr)
57   Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
60 Возвращает Result
```

<a id="sym-1193613"></a>

## FMallocStomp2::TryMalloc

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 63 · function

```
void * FMallocStomp2::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 63–122

```
66 Записывает в Alignment значение FMath::Max<uint32>(Alignment, 16U)
68 Объявляет — void* FullAllocationPointer = nullptr;
70 Если (Size < MinSize || Size >= MaxSize || Alignment > PageSize || FPlatformTLS::GetTlsValue(FMallocStomp2::DisableTlsSlot) != 0)
72   Возвращает UsedMalloc->Malloc(Size, Alignment)
75 Объявляет — const SIZE_T AlignedSize = Align(Size, Alignment);
76 Объявляет — const SIZE_T AllocFullPageSize = Align(AlignedSize + sizeof(FAllocationData), PageSize);
77 Объявляет — const SIZE_T TotalAllocationSize = AllocFullPageSize + PageSize;
80 Объявляет — int64 LocalCurrentAddressSpaceStompDataBlockIndex = CurrentAddressSpaceStompDataBlockIndex;
81 Цикл с условием — while (FullAllocationPointer == nullptr && LocalCurrentAddressSpaceStompDataBlockIndex < MaxAddressSpaceStompDataBlocks)
83   Записывает в FullAllocationPointer значение AddressSpaceStompDataBlocks[LocalCurrentAddressSpaceStompDataBlockIndex].Malloc(TotalAllocationSize, PageSize, bUseUnderrunMode)
84   Если (FullAllocationPointer == nullptr)
86     Объявляет — int64 WantedLocalCurrentAddressSpaceStompDataBlockIndex = LocalCurrentAddressSpaceStompDataBlockIndex + 1;
87     Если (CurrentAddressSpaceStompDataBlockIndex.compare_exchange_weak(LocalCurrentAddressSpaceStompDataBlockIndex, WantedLocalCurrentAddressSpaceStompDataBlockIndex))
89       Записывает в LocalCurrentAddressSpaceStompDataBlockIndex значение WantedLocalCurrentAddressSpaceStompDataBlockIndex
94 Если (!FullAllocationPointer)
96   Возвращает nullptr
99 Объявляет — void* ReturnedPointer = nullptr;
100 Объявляет — static const SIZE_T AllocationDataSize = sizeof(FAllocationData);
102 Если (bUseUnderrunMode)
104   Объявляет — const SIZE_T AlignedAllocationData = Align(AllocationDataSize, Alignment);
105   Записывает в ReturnedPointer значение reinterpret_cast<void*>(reinterpret_cast<uint8*>(FullAllocationPointer) + PageSize + AlignedAllocationData)
107 Иначе
109   Записывает в ReturnedPointer значение reinterpret_cast<void*>(reinterpret_cast<uint8*>(FullAllocationPointer) + AllocFullPageSize - AlignedSize)
113 Объявляет — FAllocationData* AllocDataPointer = reinterpret_cast<FAllocationData*>(reinterpret_cast<uint8*>(ReturnedPointer) - AllocationDataSize);
114 Записывает в AllocDataPointer->FullAllocationPointer значение FullAllocationPointer
115 Записывает в AllocDataPointer->FullSize значение TotalAllocationSize
116 Записывает в AllocDataPointer->Size значение Size
117 Записывает в AllocDataPointer->Sentinel значение SentinelExpectedValue
119 Вызывает memset(ReturnedPointer, 0, Size)
121 Возвращает ReturnedPointer
```

<a id="sym-1193614"></a>

## FMallocStomp2::Realloc

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 124 · function

```
void * FMallocStomp2::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 124–134

```
126 Объявляет — void* Result = TryRealloc(InPtr, NewSize, Alignment);
128 Если (Result == nullptr && NewSize)
130   Вызывает FPlatformMemory::OnOutOfMemory(NewSize, Alignment)
133 Возвращает Result
```

<a id="sym-1193615"></a>

## FMallocStomp2::TryRealloc

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 136 · function

```
void * FMallocStomp2::TryRealloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 136–163

```
138 Если (NewSize == 0U)
140   Вызывает Free(InPtr)
141   Возвращает nullptr
144 Объявляет — void* ReturnPtr = nullptr;
146 Если (InPtr != nullptr)
148   Записывает в ReturnPtr значение TryMalloc(NewSize, Alignment)
150   Если (ReturnPtr != nullptr)
152     Объявляет — SIZE_T OldSize = 0;
153     Вызывает GetAllocationSize(InPtr, OldSize)
154     Вызывает FMemory::Memcpy(ReturnPtr, InPtr, FMath::Min(OldSize, NewSize))
155     Вызывает Free(InPtr)
158 Иначе
160   Записывает в ReturnPtr значение TryMalloc(NewSize, Alignment)
162 Возвращает ReturnPtr
```

<a id="sym-1193616"></a>

## FMallocStomp2::Free

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 165 · function

```
void FMallocStomp2::Free(void * InPtr)
```

AST · строки 165–194

```
167 Если (InPtr == nullptr)
169   Завершает вызов без значения
172 Объявляет — int Index = IsPartOf(InPtr);
173 Если (Index >= 0)
177   Записывает в Index значение FindAddressSpaceStompDataBlockIndex(InPtr, AddressSpaceStompDataBlocksRangeEntries[Index].StartIndex)
179   Объявляет — FAllocationData* AllocDataPtr = reinterpret_cast<FAllocationData*>(InPtr);
180   Операция — AllocDataPtr--
182   Если (AllocDataPtr->Sentinel != SentinelExpectedValue)
185     Вызывает UE_DEBUG_BREAK()
188   Вызывает AddressSpaceStompDataBlocks[Index].Free(AllocDataPtr->FullAllocationPointer, AllocDataPtr->FullSize-PageSize)
190 Иначе
192   Вызывает UsedMalloc->Free(InPtr)
```

<a id="sym-1193617"></a>

## FMallocStomp2::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 196 · function

```
bool FMallocStomp2::GetAllocationSize(void * InPtr,SIZE_T & SizeOut)
```

AST · строки 196–219

```
198 Если (InPtr == nullptr)
200   Записывает в SizeOut значение 0U
202 Иначе
205   Объявляет — int Index = IsPartOf(InPtr);
206   Если (Index >= 0)
208     Объявляет — FAllocationData* AllocDataPtr = reinterpret_cast<FAllocationData*>(InPtr);
209     Операция — AllocDataPtr--
210     Записывает в SizeOut значение AllocDataPtr->Size
212   Иначе
214     Возвращает UsedMalloc->GetAllocationSize(InPtr, SizeOut)
218 Возвращает true
```

<a id="sym-1193618"></a>

## qsort_compare_FAddressSpaceStompDataBlock

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 221 · function

```
int32 CDECL qsort_compare_FAddressSpaceStompDataBlock(const void * A,const void * B)
```

AST · строки 221–230

```
223 Объявляет — const FMallocStomp2::FAddressSpaceStompDataBlock* Element1 = (const FMallocStomp2::FAddressSpaceStompDataBlock*)A;
224 Объявляет — const FMallocStomp2::FAddressSpaceStompDataBlock* Element2 = (const FMallocStomp2::FAddressSpaceStompDataBlock*)B;
225 Если (Element1->StartAddress < Element2->StartAddress)
227   Возвращает -1
229 Возвращает 1
```

<a id="sym-1193619"></a>

## FMallocStomp2::IsPartOf

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 233 · function

```
int FORCENOINLINE FMallocStomp2::IsPartOf(void * InPtr)
```

Границы Ctags · строки 233–273

```
235 Объявляет — UPTRINT Ptr = (UPTRINT)InPtr;
237 Ветка препроцессора — #if 0
238   Цикл — for (int BlockRangeIndex = 0; BlockRangeIndex < NumberOfRangeEntries; ++BlockRangeIndex)
240     Если (AddressSpaceStompDataBlocksRangeEntries[BlockRangeIndex].StartIndex > CurrentAddressSpaceStompDataBlockIndex)
242       Возвращает -1
244     Если (Ptr >= AddressSpaceStompDataBlocksRangeEntries[BlockRangeIndex].StartAddress && Ptr < AddressSpaceStompDataBlocksRangeEntries[BlockRangeIndex].EndAddress)
246       Возвращает AddressSpaceStompDataBlocksRangeEntries[BlockRangeIndex].StartIndex
252 Объявляет — int Offset = NumberOfRangeEntries;
253 Объявляет — int Start = 0;
254 Цикл с условием — while (Offset > 0 )
257   Объявляет — int LeftoverSize = Offset % 2;
258   Обновляет Offset операцией /= с 2
260   Объявляет — const int32 CheckIndex = Start + Offset;
262   Если (Ptr >= AddressSpaceStompDataBlocksRangeEntries[CheckIndex].EndAddress)
264     Записывает в Start значение CheckIndex + LeftoverSize
266   Иначе
266     Если (Ptr >= AddressSpaceStompDataBlocksRangeEntries[CheckIndex].StartAddress)
269       Возвращает CheckIndex
272 Возвращает -1
```

<a id="sym-1193620"></a>

## FMallocStomp2::FindAddressSpaceStompDataBlockIndex

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 275 · function

```
int FMallocStomp2::FindAddressSpaceStompDataBlockIndex(void * InPtr,int Index)
```

AST · строки 275–286

```
277 Объявляет — UPTRINT Ptr = (UPTRINT)InPtr;
278 Цикл — for (; Index < MaxAddressSpaceStompDataBlocks; ++Index)
280   Если ( Ptr < AddressSpaceStompDataBlocks[Index].EndAddress )
282     Выходит из ближайшего цикла или switch — break;
285 Возвращает Index
```

<a id="sym-1193621"></a>

## FMallocStomp2::Init

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 288 · function

```
FORCENOINLINE void FMallocStomp2::Init()
```

AST · строки 288–349

```
290 Записывает в DisableTlsSlot значение FPlatformTLS::AllocTlsSlot()
292 Записывает в CurrentAddressSpaceStompDataBlockIndex значение 0
293 Объявляет — SIZE_T AddressSpaceReserved = 0;
294 Объявляет — int InitializedBlocks = 0;
295 Цикл — for ( ; InitializedBlocks < MaxAddressSpaceStompDataBlocks; ++InitializedBlocks)
297   Если (AddressSpaceStompDataBlocks[InitializedBlocks].Init())
299     Обновляет AddressSpaceReserved операцией += с AddressSpaceStompDataBlocks[InitializedBlocks].Size
300     Если (AddressSpaceReserved >= TargetAddressSpaceToReserve)
302       Выходит из ближайшего цикла или switch — break;
305   Иначе
307     Выходит из ближайшего цикла или switch — break;
311 Цикл — for (int i = InitializedBlocks; i < MaxAddressSpaceStompDataBlocks; ++i)
313   Вызывает memset(&AddressSpaceStompDataBlocks[i], 0, sizeof(AddressSpaceStompDataBlocks[i]))
319 Вызывает qsort(&AddressSpaceStompDataBlocks, InitializedBlocks, sizeof(FAddressSpaceStompDataBlock), qsort_compare_FAddressSpaceStompDataBlock)
322 Записывает в NumberOfRangeEntries значение 0
325 Цикл — for (int Index = 0; Index < InitializedBlocks; )
327   Объявляет — int EndOfRunIndex = Index;
328   Цикл с условием — while (EndOfRunIndex <= MaxAddressSpaceStompDataBlocks-1)
330     Если (AddressSpaceStompDataBlocks[EndOfRunIndex].EndAddress == AddressSpaceStompDataBlocks[EndOfRunIndex+1].StartAddress)
333       Операция — EndOfRunIndex++
335     Иначе
337       Выходит из ближайшего цикла или switch — break;
341   Записывает в AddressSpaceStompDataBlocksRangeEntries[NumberOfRangeEntries].StartAddress значение AddressSpaceStompDataBlocks[Index].StartAddress
342   Записывает в AddressSpaceStompDataBlocksRangeEntries[NumberOfRangeEntries].EndAddress значение AddressSpaceStompDataBlocks[EndOfRunIndex].EndAddress
343   Записывает в AddressSpaceStompDataBlocksRangeEntries[NumberOfRangeEntries].StartIndex значение Index
344   Записывает в AddressSpaceStompDataBlocksRangeEntries[NumberOfRangeEntries].EndIndex значение EndOfRunIndex
345   Операция — NumberOfRangeEntries++
346   Записывает в Index значение EndOfRunIndex + 1
```

<a id="sym-1193622"></a>

## FMallocStomp2::OverrideIfEnabled

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 351 · function

```
FMalloc * FMallocStomp2::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

AST · строки 351–370

```
353 Если (GMallocStomp2Enabled)
355   Ветка препроцессора — #if !UE_BUILD_SHIPPING
356     Объявляет — const TCHAR* CommandLine = ::GetCommandLineW();
357     Вызывает FParse::Value(CommandLine, TEXT("MallocStomp2MinSize="), MinSize)
358     Вызывает FParse::Value(CommandLine, TEXT("MallocStomp2MaxSize="), MaxSize)
359     Объявляет — bool bUseUnderrunMode = FParse::Param(CommandLine, TEXT("MallocStomp2UnderrunMode"));
360     Вызывает ensureMsgf(MaxSize > 0, TEXT("MallocStomp2 has been enabled but MallocStomp2MaxSize is set to 0 - this will not produce meaningful results."))
361     Вызывает ensureMsgf(MaxSize >= MinSize, TEXT("MallocStomp2 has been enabled but MallocStomp2MaxSize is smaller than MallocStomp2MinSize - this will not produce meaningful results."))
362     Ветка препроцессора — #else
363       Объявляет — bool bUseUnderrunMode = false;
365   Записывает в GMallocStomp2 значение new FMallocStomp2(InUsedAlloc, bUseUnderrunMode)
366   Вызывает GMallocStomp2->Init()
367   Возвращает GMallocStomp2
369 Возвращает InUsedAlloc
```

<a id="sym-1193623"></a>

## EnableMallocStomp2

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 372 · function

```
void EnableMallocStomp2(const TArray<FString> & Args)
```

Выполняет присваивание GMallocStomp2Enabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в GMallocStomp2Enabled значение true
```

<a id="sym-1193624"></a>

## DisableMallocStomp2

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 378 · function

```
void DisableMallocStomp2(const TArray<FString> & Args)
```

Выполняет присваивание GMallocStomp2Enabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в GMallocStomp2Enabled значение false
```

<a id="sym-1193625"></a>

## MallocStomp2SetMinSize

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 384 · function

```
void MallocStomp2SetMinSize(const TArray<FString> & Args)
```

AST · строки 384–390

```
386 Если (GMallocStomp2 != nullptr && Args.Num())
388   Записывает в GMallocStomp2->MinSize значение FCString::Atoi64(*Args[0])
```

<a id="sym-1193626"></a>

## MallocStomp2SetMaxSize

Source/Runtime/Core/Private/HAL/MallocStomp2.cpp, строка 393 · function

```
void MallocStomp2SetMaxSize(const TArray<FString> & Args)
```

AST · строки 393–399

```
395 Если (GMallocStomp2 != nullptr && Args.Num())
397   Записывает в GMallocStomp2->MaxSize значение FCString::Atoi64(*Args[0])
```

<a id="sym-1193627"></a>

## FMallocTBB::TryMalloc

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 33 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void * FMallocTBB::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 33–73

```
35 Ветка препроцессора — #if !UE_BUILD_SHIPPING
36   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
37   Если (LocalMaxSingleAlloc != 0 && Size > LocalMaxSingleAlloc)
39     Возвращает nullptr
43 Объявляет — void* NewPtr = nullptr;
44 Ветка препроцессора — #if PLATFORM_MAC
49   Записывает в Alignment значение FMath::Max((uint32)16, Alignment)
50   Записывает в NewPtr значение scalable_aligned_malloc(Size ? Size : sizeof(size_t), Alignment)
51   Ветка препроцессора — #else
52     Если ( Alignment != DEFAULT_ALIGNMENT )
54       Записывает в Alignment значение FMath::Max(Size >= 16 ? (uint32)16 : (uint32)8, Alignment)
55       Записывает в NewPtr значение scalable_aligned_malloc( Size, Alignment )
57     Иначе
61       Записывает в NewPtr значение scalable_aligned_malloc( Size, Size >= 16 ? (uint32)16 : (uint32)8)
65 Ветка препроцессора — #if UE_BUILD_DEBUG
66   Если (Size && NewPtr != nullptr)
68     Вызывает FMemory::Memset(NewPtr, DEBUG_FILL_NEW, scalable_msize(NewPtr))
72 Возвращает NewPtr
```

<a id="sym-1193628"></a>

## FMallocTBB::Malloc

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 75 · function

```
void * FMallocTBB::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 75–85

```
77 Объявляет — void* Result = TryMalloc(Size, Alignment);
79 Если (Result == nullptr && Size)
81   Вызывает OutOfMemory(Size, Alignment)
84 Возвращает Result
```

<a id="sym-1193629"></a>

## FMallocTBB::TryRealloc

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 87 · function

```
void * FMallocTBB::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 87–134

```
89 Ветка препроцессора — #if !UE_BUILD_SHIPPING
90   Объявляет — uint64 LocalMaxSingleAlloc = MaxSingleAlloc.Load(EMemoryOrder::Relaxed);
91   Если (LocalMaxSingleAlloc != 0 && NewSize > LocalMaxSingleAlloc)
93     Возвращает nullptr
97 Ветка препроцессора — #if UE_BUILD_DEBUG
98   Объявляет — SIZE_T OldSize = 0;
99   Если (Ptr)
101     Записывает в OldSize значение scalable_msize(Ptr)
102     Если (NewSize < OldSize)
104       Вызывает FMemory::Memset((uint8*)Ptr + NewSize, DEBUG_FILL_FREED, OldSize - NewSize)
108 Объявляет — void* NewPtr = nullptr;
109 Ветка препроцессора — #if PLATFORM_MAC
111   Записывает в Alignment значение FMath::Max((uint32)16, Alignment)
112   Записывает в NewPtr значение scalable_aligned_realloc(Ptr, NewSize, Alignment)
113   Ветка препроцессора — #else
114     Если (Alignment != DEFAULT_ALIGNMENT)
116       Записывает в Alignment значение FMath::Max(NewSize >= 16 ? (uint32)16 : (uint32)8, Alignment)
117       Записывает в NewPtr значение scalable_aligned_realloc(Ptr, NewSize, Alignment)
119     Иначе
123       Записывает в NewPtr значение scalable_aligned_realloc( Ptr, NewSize, NewSize >= 16 ? (uint32)16 : (uint32)8)
126 Ветка препроцессора — #if UE_BUILD_DEBUG
127   Если (NewPtr && NewSize > OldSize )
129     Вызывает FMemory::Memset((uint8*)NewPtr + OldSize, DEBUG_FILL_NEW, scalable_msize(NewPtr) -OldSize)
133 Возвращает NewPtr
```

<a id="sym-1193630"></a>

## FMallocTBB::Realloc

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 136 · function

```
void * FMallocTBB::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 136–146

```
138 Объявляет — void* Result = TryRealloc(Ptr, NewSize, Alignment);
140 Если (Result == nullptr && NewSize)
142   Вызывает OutOfMemory(NewSize, Alignment)
145 Возвращает Result
```

<a id="sym-1193631"></a>

## FMallocTBB::Free

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 148 · function

```
void FMallocTBB::Free(void * Ptr)
```

AST · строки 148–159

```
150 Если ( !Ptr )
152   Завершает вызов без значения
154 Ветка препроцессора — #if UE_BUILD_DEBUG
155   Вызывает FMemory::Memset(Ptr, DEBUG_FILL_FREED, scalable_msize(Ptr))
157 Вызывает scalable_free(Ptr)
```

<a id="sym-1193632"></a>

## FMallocTBB::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 161 · function

```
bool FMallocTBB::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 161–165

```
163 Записывает в SizeOut значение scalable_msize(Original)
164 Возвращает true
```

<a id="sym-1193633"></a>

## FMallocTBB::Trim

Source/Runtime/Core/Private/HAL/MallocTBB.cpp, строка 167 · function

```
void FMallocTBB::Trim(bool bTrimThreadCaches)
```

AST · строки 167–174

```
171 Ветка препроцессора — #if WITH_EDITOR
172   Вызывает scalable_allocation_command(bTrimThreadCaches ? TBBMALLOC_CLEAN_ALL_BUFFERS : TBBMALLOC_CLEAN_THREAD_BUFFERS, 0)
```

<a id="sym-1193634"></a>

## FScopedVirtualMallocTimer::UpdateStats

Source/Runtime/Core/Private/HAL/MallocTimer.cpp, строка 13 · function

```
void FScopedVirtualMallocTimer::UpdateStats()
```

AST · строки 13–89

```
15 Объявляет — static uint64 GLastTotalCycles[IndexType::Max][PlatormIndexType::PlatormIndexTypeMax] = { 0 };
16 Объявляет — static uint64 GLastFrame = 0;
18 Объявляет — uint64 Frames = GFrameCounter - GLastFrame;
19 Если (Frames)
21   Записывает в GLastFrame значение GFrameCounter
23   Объявляет — uint64 TotalCycles[IndexType::Max][PlatormIndexType::PlatormIndexTypeMax] = { 0 };
24   Объявляет — float TotalSeconds = 0.0f;
25   Цикл — for (int32 Comp = 0; Comp < IndexType::Max; Comp++)
27     Цикл — for (int32 PlatformType = 0; PlatformType < PlatormIndexType::PlatormIndexTypeMax; PlatformType++)
29       Записывает в TotalCycles[Comp][PlatformType] значение GTotalCycles[Comp][PlatformType] - GLastTotalCycles[Comp][PlatformType]
31       Записывает в GLastTotalCycles[Comp][PlatformType] значение GTotalCycles[Comp][PlatformType]
32       Обновляет TotalSeconds операцией += с 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[Comp][PlatformType])
35   Ветка препроцессора — #if 1 // extra detail
36     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Reserve_OrdinaryCPU, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[0][0]), ECsvCustomStatOp::Set)
37     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Reserve_GPU_WriteCombine, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[0][1]), ECsvCustomStatOp::Set)
38     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Reserve_GPU_Cacheable, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[0][2]), ECsvCustomStatOp::Set)
39     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Reserve_GPU_WriteCombineRenderTarget, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[0][3]), ECsvCustomStatOp::Set)
41     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Commit_OrdinaryCPU, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[1][0]), ECsvCustomStatOp::Set)
42     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Commit_GPU_WriteCombine, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[1][1]), ECsvCustomStatOp::Set)
43     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Commit_GPU_Cacheable, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[1][2]), ECsvCustomStatOp::Set)
44     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Commit_GPU_WriteCombineRenderTarget, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[1][3]), ECsvCustomStatOp::Set)
46     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Combined_OrdinaryCPU, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[2][0]), ECsvCustomStatOp::Set)
47     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Combined_GPU_WriteCombine, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[2][1]), ECsvCustomStatOp::Set)
48     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Combined_GPU_Cacheable, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[2][2]), ECsvCustomStatOp::Set)
49     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Combined_GPU_WriteCombineRenderTarget, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[2][3]), ECsvCustomStatOp::Set)
51     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommit_OrdinaryCPU, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[3][0]), ECsvCustomStatOp::Set)
52     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommit_GPU_WriteCombine, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[3][1]), ECsvCustomStatOp::Set)
53     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommit_GPU_Cacheable, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[3][2]), ECsvCustomStatOp::Set)
54     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommit_GPU_WriteCombineRenderTarget, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[3][3]), ECsvCustomStatOp::Set)
56     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Free_OrdinaryCPU, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[4][0]), ECsvCustomStatOp::Set)
57     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Free_GPU_WriteCombine, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[4][1]), ECsvCustomStatOp::Set)
58     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Free_GPU_Cacheable, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[4][2]), ECsvCustomStatOp::Set)
59     Вызывает CSV_CUSTOM_STAT(VirtualMemory, Free_GPU_WriteCombineRenderTarget, 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[4][3]), ECsvCustomStatOp::Set)
62     Вызывает CSV_CUSTOM_STAT(VirtualMemory, ReserveCount_OrdinaryCPU, float(GTotalCounts[0][0]), ECsvCustomStatOp::Set)
63     Вызывает CSV_CUSTOM_STAT(VirtualMemory, ReserveCount_GPU_WriteCombine, float(GTotalCounts[0][1]), ECsvCustomStatOp::Set)
64     Вызывает CSV_CUSTOM_STAT(VirtualMemory, ReserveCount_GPU_Cacheable, float(GTotalCounts[0][2]), ECsvCustomStatOp::Set)
65     Вызывает CSV_CUSTOM_STAT(VirtualMemory, ReserveCount_GPU_WriteCombineRenderTarget, float(GTotalCounts[0][3]), ECsvCustomStatOp::Set)
67     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CommitCount_OrdinaryCPU, float(GTotalCounts[1][0]), ECsvCustomStatOp::Set)
68     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CommitCount_GPU_WriteCombine, float(GTotalCounts[1][1]), ECsvCustomStatOp::Set)
69     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CommitCount_GPU_Cacheable, float(GTotalCounts[1][2]), ECsvCustomStatOp::Set)
70     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CommitCount_GPU_WriteCombineRenderTarget, float(GTotalCounts[1][3]), ECsvCustomStatOp::Set)
72     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CombinedCount_OrdinaryCPU, float(GTotalCounts[2][0]), ECsvCustomStatOp::Set)
73     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CombinedCount_GPU_WriteCombine, float(GTotalCounts[2][1]), ECsvCustomStatOp::Set)
74     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CombinedCount_GPU_Cacheable, float(GTotalCounts[2][2]), ECsvCustomStatOp::Set)
75     Вызывает CSV_CUSTOM_STAT(VirtualMemory, CombinedCount_GPU_WriteCombineRenderTarget, float(GTotalCounts[2][3]), ECsvCustomStatOp::Set)
77     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommitCount_OrdinaryCPU, float(GTotalCounts[3][0]), ECsvCustomStatOp::Set)
78     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommitCount_GPU_WriteCombine, float(GTotalCounts[3][1]), ECsvCustomStatOp::Set)
79     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommitCount_GPU_Cacheable, float(GTotalCounts[3][2]), ECsvCustomStatOp::Set)
80     Вызывает CSV_CUSTOM_STAT(VirtualMemory, DeCommitCount_GPU_WriteCombineRenderTarget, float(GTotalCounts[3][3]), ECsvCustomStatOp::Set)
82     Вызывает CSV_CUSTOM_STAT(VirtualMemory, FreeCount_OrdinaryCPU, float(GTotalCounts[4][0]), ECsvCustomStatOp::Set)
83     Вызывает CSV_CUSTOM_STAT(VirtualMemory, FreeCount_GPU_WriteCombine, float(GTotalCounts[4][1]), ECsvCustomStatOp::Set)
84     Вызывает CSV_CUSTOM_STAT(VirtualMemory, FreeCount_GPU_Cacheable, float(GTotalCounts[4][2]), ECsvCustomStatOp::Set)
85     Вызывает CSV_CUSTOM_STAT(VirtualMemory, FreeCount_GPU_WriteCombineRenderTarget, float(GTotalCounts[4][3]), ECsvCustomStatOp::Set)
87   Вызывает CSV_CUSTOM_STAT(VirtualMemory, TotalInSeconds, TotalSeconds, ECsvCustomStatOp::Set)
```

<a id="sym-1193635"></a>

## FMallocVerify::Malloc

Source/Runtime/Core/Private/HAL/MallocVerify.cpp, строка 12 · function

```
void FMallocVerify::Malloc(void * Ptr)
```

AST · строки 12–20

```
14 Если (Ptr)
16   Вызывает UE_CLOGF(AllocatedPointers.Contains(Ptr), LogMemory, Fatal, "Malloc allocated pointer that's already been allocated: 0x%016llx", (int64)(PTRINT)Ptr)
18   Вызывает AllocatedPointers.Add(Ptr)
```

<a id="sym-1193636"></a>

## FMallocVerify::Realloc

Source/Runtime/Core/Private/HAL/MallocVerify.cpp, строка 22 · function

```
void FMallocVerify::Realloc(void * OldPtr,void * NewPtr)
```

AST · строки 22–43

```
24 Если (OldPtr != NewPtr)
26   Если (OldPtr)
28     Вызывает UE_CLOGF(!AllocatedPointers.Contains(OldPtr), LogMemory, Fatal, "Realloc entered with old pointer that hasn't been allocated yet: 0x%016llx", (int64)(PTRINT)OldPtr)
30     Вызывает AllocatedPointers.Remove(OldPtr)
32   Если (NewPtr)
34     Вызывает UE_CLOGF(AllocatedPointers.Contains(NewPtr), LogMemory, Fatal, "Realloc allocated new pointer that has already been allocated: 0x%016llx", (int64)(PTRINT)NewPtr)
36     Вызывает AllocatedPointers.Add(NewPtr)
39 Иначе
39   Если (OldPtr)
41     Вызывает UE_CLOGF(!AllocatedPointers.Contains(OldPtr), LogMemory, Fatal, "Realloc entered with old pointer that hasn't been allocated yet: 0x%016llx", (int64)(PTRINT)OldPtr)
```

<a id="sym-1193637"></a>

## FMallocVerify::Free

Source/Runtime/Core/Private/HAL/MallocVerify.cpp, строка 45 · function

```
void FMallocVerify::Free(void * Ptr)
```

AST · строки 45–53

```
47 Если (Ptr)
49   Вызывает UE_CLOGF(!AllocatedPointers.Contains(Ptr), LogMemory, Fatal, "Free attempts to free a pointer that hasn't been allocated yet: 0x%016llx", (int64)(PTRINT)Ptr)
51   Вызывает AllocatedPointers.Remove(Ptr)
```

<a id="sym-1193638"></a>

## FMallocVerify::Malloc

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 30 · prototype

```
void FMallocVerify::Malloc(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193635)

Комментарий исходника

```
Handles new allocated pointer
```

<a id="sym-1193639"></a>

## FMallocVerify::Realloc

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 33 · prototype

```
void FMallocVerify::Realloc(void * OldPtr,void * NewPtr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193636)

Комментарий исходника

```
Handles reallocation
```

<a id="sym-1193640"></a>

## FMallocVerify::Free

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 36 · prototype

```
void FMallocVerify::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193637)

Комментарий исходника

```
Removes allocated pointer from list
```

<a id="sym-1193641"></a>

## FMallocVerifyProxy::FMallocVerifyProxy

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 56 · function

```
FMallocVerifyProxy::FMallocVerifyProxy(FMalloc * InMalloc)
```

AST · строки 56–59

```
57 Инициализирует — : UsedMalloc(InMalloc)
58 Пустое тело функции.
```

<a id="sym-1193642"></a>

## FMallocVerifyProxy::Malloc

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 61 · function

```
void * FMallocVerifyProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 61–67

```
63 Объявляет — FScopeLock VerifyLock(&VerifyCritical);
64 Объявляет — void* Result = UsedMalloc->Malloc(Size, Alignment);
65 Вызывает Verify.Malloc(Result)
66 Возвращает Result
```

<a id="sym-1193643"></a>

## FMallocVerifyProxy::Realloc

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 69 · function

```
void * FMallocVerifyProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 69–75

```
71 Объявляет — FScopeLock VerifyLock(&VerifyCritical);
72 Объявляет — void* Result = UsedMalloc->Realloc(Ptr, NewSize, Alignment);
73 Вызывает Verify.Realloc(Ptr, Result)
74 Возвращает Result
```

<a id="sym-1193644"></a>

## FMallocVerifyProxy::Free

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 77 · function

```
void FMallocVerifyProxy::Free(void * Ptr)
```

AST · строки 77–85

```
79 Если (Ptr)
81   Объявляет — FScopeLock VerifyLock(&VerifyCritical);
82   Вызывает Verify.Free(Ptr)
83   Вызывает UsedMalloc->Free(Ptr)
```

<a id="sym-1193645"></a>

## FMallocVerifyProxy::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 87 · function

```
void FMallocVerifyProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1193646"></a>

## FMallocVerifyProxy::GetAllocatorStats

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 92 · function

```
void FMallocVerifyProxy::GetAllocatorStats(FGenericMemoryStats & OutStats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает UsedMalloc->GetAllocatorStats(OutStats)
```

<a id="sym-1193647"></a>

## FMallocVerifyProxy::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 97 · function

```
void FMallocVerifyProxy::DumpAllocatorStats(FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает UsedMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1193648"></a>

## FMallocVerifyProxy::ValidateHeap

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 102 · function

```
bool FMallocVerifyProxy::ValidateHeap()
```

Возвращает результат UsedMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает UsedMalloc->ValidateHeap()
```

<a id="sym-1193649"></a>

## FMallocVerifyProxy::Exec

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 107 · function

```
bool FMallocVerifyProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UsedMalloc->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193650"></a>

## FMallocVerifyProxy::GetAllocationSize

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 112 · function

```
bool FMallocVerifyProxy::GetAllocationSize(void * Original,SIZE_T & OutSize)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original, OutSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает UsedMalloc->GetAllocationSize(Original, OutSize)
```

<a id="sym-1193651"></a>

## FMallocVerifyProxy::QuantizeSize

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 116 · function

```
SIZE_T FMallocVerifyProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1193652"></a>

## FMallocVerifyProxy::Trim

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 120 · function

```
void FMallocVerifyProxy::Trim(bool bTrimThreadCaches)
```

Возвращает результат UsedMalloc->Trim с аргументами bTrimThreadCaches. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1193653"></a>

## FMallocVerifyProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 124 · function

```
void FMallocVerifyProxy::SetupTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1193654"></a>

## FMallocVerifyProxy::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 128 · function

```
void FMallocVerifyProxy::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1193655"></a>

## FMallocVerifyProxy::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 133 · function

```
void FMallocVerifyProxy::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1193656"></a>

## FMallocVerifyProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 137 · function

```
void FMallocVerifyProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1193657"></a>

## FMallocVerifyProxy::GetDescriptiveName

Source/Runtime/Core/Private/HAL/MallocVerify.h, строка 142 · function

```
const TCHAR * FMallocVerifyProxy::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1193658"></a>

## FCurrentFrameCalls::FCurrentFrameCalls

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 28 · function

```
FCurrentFrameCalls::FCurrentFrameCalls()
```

AST · строки 28–36

```
29 Инициализирует — : LastMallocCalls(0) , LastReallocCalls(0) , LastFreeCalls(0) , MallocCalls(0) , ReallocCalls(0) , FreeCalls(0) , AllocatorCalls(0)
36 Пустое тело функции.
```

<a id="sym-1193659"></a>

## FCurrentFrameCalls::Update

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 38 · function

```
void FCurrentFrameCalls::Update()
```

AST · строки 38–52

```
40 Объявляет — uint32 LocalTotalMallocCalls = 0;
41 Объявляет — uint32 LocalTotalReallocCalls = 0;
42 Объявляет — uint32 LocalTotalFreeCalls = 0;
44 Записывает в MallocCalls значение LocalTotalMallocCalls - LastMallocCalls
45 Записывает в ReallocCalls значение LocalTotalReallocCalls - LastReallocCalls
46 Записывает в FreeCalls значение LocalTotalFreeCalls - LastFreeCalls
47 Записывает в AllocatorCalls значение MallocCalls + ReallocCalls + FreeCalls
49 Записывает в LastMallocCalls значение LocalTotalMallocCalls
50 Записывает в LastReallocCalls значение LocalTotalReallocCalls
51 Записывает в LastFreeCalls значение LocalTotalFreeCalls
```

<a id="sym-1193660"></a>

## GetCurrentFrameCalls

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 55 · function

```
FCurrentFrameCalls & GetCurrentFrameCalls()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static FCurrentFrameCalls CurrentFrameCalls;
58 Возвращает CurrentFrameCalls
```

<a id="sym-1193661"></a>

## FMalloc::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 61 · function

```
void FMalloc::InitializeStatsMetadata()
```

AST · строки 61–69

```
65 Вызывает GET_STATFNAME(STAT_MallocCalls)
66 Вызывает GET_STATFNAME(STAT_ReallocCalls)
67 Вызывает GET_STATFNAME(STAT_FreeCalls)
68 Вызывает GET_STATFNAME(STAT_TotalAllocatorCalls)
```

<a id="sym-1193662"></a>

## FMalloc::UpdateStats

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 72 · function

```
void FMalloc::UpdateStats()
```

AST · строки 72–82

```
74 Ветка препроцессора — #if STATS
75   Вызывает GetCurrentFrameCalls().Update()
77   Вызывает SET_DWORD_STAT( STAT_MallocCalls, GetCurrentFrameCalls().MallocCalls )
78   Вызывает SET_DWORD_STAT( STAT_ReallocCalls, GetCurrentFrameCalls().ReallocCalls )
79   Вызывает SET_DWORD_STAT( STAT_FreeCalls, GetCurrentFrameCalls().FreeCalls )
80   Вызывает SET_DWORD_STAT( STAT_TotalAllocatorCalls, GetCurrentFrameCalls().AllocatorCalls )
```

<a id="sym-1193663"></a>

## FMalloc::GetAllocatorStats

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 85 · function

```
void FMalloc::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

AST · строки 85–93

```
87 Ветка препроцессора — #if STATS
88   Вызывает out_Stats.Add( TEXT("Malloc calls"), GetCurrentFrameCalls().MallocCalls )
89   Вызывает out_Stats.Add( TEXT("Realloc calls"), GetCurrentFrameCalls().ReallocCalls )
90   Вызывает out_Stats.Add( TEXT("Free calls"), GetCurrentFrameCalls().FreeCalls )
91   Вызывает out_Stats.Add( TEXT("Total Allocator calls"), GetCurrentFrameCalls().AllocatorCalls )
```

<a id="sym-1193664"></a>

## FMalloc::TryMalloc

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 95 · function

```
void * FMalloc::TryMalloc(SIZE_T Count,uint32 Alignment)
```

Возвращает результат Malloc с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Malloc(Count, Alignment)
```

<a id="sym-1193665"></a>

## FMalloc::TryRealloc

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 100 · function

```
void * FMalloc::TryRealloc(void * Original,SIZE_T Count,uint32 Alignment)
```

Возвращает результат Realloc с аргументами Original, Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Realloc(Original, Count, Alignment)
```

<a id="sym-1193666"></a>

## FMalloc::MallocZeroed

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 105 · function

```
void * FMalloc::MallocZeroed(SIZE_T Count,uint32 Alignment)
```

AST · строки 105–115

```
107 Объявляет — void* const Memory = Malloc(Count, Alignment);
109 Если (Memory)
111   Вызывает FPlatformMemory::Memzero(Memory, Count)
114 Возвращает Memory
```

<a id="sym-1193667"></a>

## FMalloc::TryMallocZeroed

Source/Runtime/Core/Private/HAL/MemoryBase.cpp, строка 117 · function

```
void * FMalloc::TryMallocZeroed(SIZE_T Count,uint32 Alignment)
```

AST · строки 117–127

```
119 Объявляет — void* const Memory = Malloc(Count, Alignment);
121 Если (Memory)
123   Вызывает FPlatformMemory::Memzero(Memory, Count)
126 Возвращает Memory
```

<a id="sym-1193668"></a>

## MemoryMiscInternal::MemDeltaInMB

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 9 · function

```
float MemoryMiscInternal::MemDeltaInMB(uint64 Current,uint64 Previous)
```

AST · строки 9–12

```
11 Возвращает ((static_cast<float>(Current) - static_cast<float>(Previous)) / (1024.f * 1024.f))
```

<a id="sym-1193669"></a>

## MemoryMiscInternal::BytesToMB

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 14 · function

```
float MemoryMiscInternal::BytesToMB(uint64 Bytes)
```

AST · строки 14–17

```
16 Возвращает (static_cast<float>(Bytes) / (1024.0f * 1024.0f))
```

<a id="sym-1193670"></a>

## MemoryMiscInternal::LogMemoryDiff

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 19 · function

```
void MemoryMiscInternal::LogMemoryDiff(const TCHAR * Context,const FPlatformMemoryStats & StartStats,const FPlatformMemoryStats & EndStats)
```

AST · строки 19–31

```
21 Вызывает UE_LOGF(LogMemory, Log, "ScopedMemoryStat[%ls] UsedPhysical %.02fMB (%+.02fMB), PeakPhysical: %.02fMB (%+.02fMB), UsedVirtual: %.02fMB (%+.02fMB) PeakVirtual: %.02fMB (%+.02fMB)", Context, BytesToMB(EndStats.UsedPhysical), MemDeltaInMB(EndStats.UsedPhysical, StartStats.UsedPhysical), BytesToMB(EndStats.PeakUsedPhysical), MemDeltaInMB(EndStats.PeakUsedPhysical, StartStats.PeakUsedPhysical), BytesToMB(EndStats.UsedVirtual), MemDeltaInMB(EndStats.UsedVirtual, StartStats.UsedVirtual), BytesToMB(EndStats.PeakUsedVirtual), MemDeltaInMB(EndStats.PeakUsedVirtual, StartStats.PeakUsedVirtual))
```

<a id="sym-1193671"></a>

## MemoryMiscInternal::LogSharedMemoryDiff

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 34 · function

```
void MemoryMiscInternal::LogSharedMemoryDiff(const TCHAR * Context,const FExtendedPlatformMemoryStats & StartStats,const FExtendedPlatformMemoryStats & EndStats)
```

AST · строки 34–60

```
36 Если (EndStats.bIs_KSM_Enabled)
38   Вызывает UE_LOGF(LogMemory, Log, "SharedMemoryTracker[%ls] Unique: %.02fMB (%+.02fMB), Shared: %.02fMB (%+.02fMB), KSM Profit: %.02fMB (%+.02fMB), Shared To Unique: %.02fMB (%+.02fMB)", Context, BytesToMB(EndStats.Private_Clean + EndStats.Private_Dirty), MemDeltaInMB(EndStats.Private_Clean + EndStats.Private_Dirty, StartStats.Private_Clean + StartStats.Private_Dirty), BytesToMB(EndStats.Shared_Clean + EndStats.Shared_Dirty), MemDeltaInMB(EndStats.Shared_Clean + EndStats.Shared_Dirty, StartStats.Shared_Clean + StartStats.Shared_Dirty), BytesToMB(EndStats.KSM_Process_Profit), MemDeltaInMB(EndStats.KSM_Process_Profit, StartStats.KSM_Process_Profit), BytesToMB(EndStats.Shared_Memory_COW_Bytes), MemDeltaInMB(EndStats.Shared_Memory_COW_Bytes, StartStats.Shared_Memory_COW_Bytes))
49 Иначе
51   Вызывает UE_LOGF(LogMemory, Log, "SharedMemoryTracker[%ls] Unique: %.02fMB (%+.02fMB), Shared: %.02fMB (%+.02fMB), Shared To Unique: %.02fMB (%+.02fMB)", Context, BytesToMB(EndStats.Private_Clean + EndStats.Private_Dirty), MemDeltaInMB(EndStats.Private_Clean + EndStats.Private_Dirty, StartStats.Private_Clean + StartStats.Private_Dirty), BytesToMB(EndStats.Shared_Clean + EndStats.Shared_Dirty), MemDeltaInMB(EndStats.Shared_Clean + EndStats.Shared_Dirty, StartStats.Shared_Clean + StartStats.Shared_Dirty), BytesToMB(EndStats.Shared_Memory_COW_Bytes), MemDeltaInMB(EndStats.Shared_Memory_COW_Bytes, StartStats.Shared_Memory_COW_Bytes))
```

<a id="sym-1193672"></a>

## FScopedMemoryStats::FScopedMemoryStats

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 65 · function

```
FScopedMemoryStats::FScopedMemoryStats(const TCHAR * Name)
```

AST · строки 65–69

```
66 Инициализирует — : Text(Name) , StartStats(FPlatformMemory::GetStats())
68 Пустое тело функции.
```

<a id="sym-1193673"></a>

## FScopedMemoryStats::~FScopedMemoryStats

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 71 · function

```
FScopedMemoryStats::~FScopedMemoryStats()
```

AST · строки 71–75

```
73 Объявляет — const FPlatformMemoryStats EndStats = FPlatformMemory::GetStats();
74 Вызывает MemoryMiscInternal::LogMemoryDiff(Text, StartStats, EndStats)
```

<a id="sym-1193674"></a>

## FSharedMemoryTracker::PrintMemoryDiff

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 80 · function

```
void FSharedMemoryTracker::PrintMemoryDiff(const TCHAR * Context)
```

AST · строки 80–88

```
82 Объявляет — static FExtendedPlatformMemoryStats LastStats = { 0,0,0,0 };
83 Объявляет — const FExtendedPlatformMemoryStats CurrentStats = FPlatformMemory::GetExtendedStats();
85 Вызывает MemoryMiscInternal::LogSharedMemoryDiff(Context, LastStats, CurrentStats)
87 Записывает в LastStats значение CurrentStats
```

<a id="sym-1193675"></a>

## FSharedMemoryTracker::FSharedMemoryTracker

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 90 · function

```
FSharedMemoryTracker::FSharedMemoryTracker(const FString & InContext)
```

AST · строки 90–95

```
91 Инициализирует — : PrintContext(InContext) , StartStats(FPlatformMemory::GetExtendedStats())
93 Пустое тело функции.
```

<a id="sym-1193676"></a>

## FSharedMemoryTracker::~FSharedMemoryTracker

Source/Runtime/Core/Private/HAL/MemoryMisc.cpp, строка 97 · function

```
FSharedMemoryTracker::~FSharedMemoryTracker()
```

AST · строки 97–101

```
99 Объявляет — const FExtendedPlatformMemoryStats EndStats = FPlatformMemory::GetExtendedStats();
100 Вызывает MemoryMiscInternal::LogSharedMemoryDiff(*PrintContext, StartStats, EndStats)
```

<a id="sym-1193677"></a>

## FRunnableThreadPThread::Run

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.cpp, строка 9 · function

```
uint32 FRunnableThreadPThread::Run()
```

AST · строки 9–41

```
12 Объявляет — uint32 ExitCode = 1;
13 Вызывает check(Runnable)
16 Если (Runnable->Init() == true)
19   Вызывает ThreadInitSyncEvent->Trigger()
22   Вызывает SetTls()
25   Записывает в ExitCode значение Runnable->Run()
27   Вызывает Runnable->Exit()
29   Ветка препроцессора — #if STATS
30     Вызывает FThreadStats::Shutdown()
32   Вызывает FreeTls()
34 Иначе
37   Вызывает ThreadInitSyncEvent->Trigger()
40 Возвращает ExitCode
```

<a id="sym-1193678"></a>

## FRunnableThreadPThread::TranslateThreadPriority

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 46 · function

```
int32 FRunnableThreadPThread::TranslateThreadPriority(EThreadPriority Priority)
```

AST · строки 46–63

```
49 Выбор ветви — switch (Priority)
52   Ветка TPri_Highest
52   Ветка TPri_TimeCritical
52     Возвращает 30
53   Ветка TPri_AboveNormal
53     Возвращает 25
54   Ветка TPri_Normal
54     Возвращает 15
55   Ветка TPri_BelowNormal
55     Возвращает 5
56   Ветка TPri_Lowest
56     Возвращает 1
57   Ветка TPri_SlightlyBelowNormal
57     Возвращает 14
58   Ветка TPri_Num
59   Ветка default
60     Вызывает UE_LOGF(LogHAL, Fatal, "Unknown Priority passed to FRunnableThreadPThread::TranslateThreadPriority()")
61     Возвращает 15
```

<a id="sym-1193679"></a>

## FRunnableThreadPThread::SetThreadPriority

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 65 · function

```
void FRunnableThreadPThread::SetThreadPriority(pthread_t InThread,EThreadPriority NewPriority)
```

AST · строки 65–77

```
67 Объявляет — struct sched_param Sched;
68 Вызывает FMemory::Memzero(&Sched, sizeof(struct sched_param))
69 Объявляет — int32 Policy = SCHED_RR;
72 Вызывает pthread_getschedparam(InThread, &Policy, &Sched)
75 Записывает в Sched.sched_priority значение TranslateThreadPriority(NewPriority)
76 Вызывает pthread_setschedparam(InThread, Policy, &Sched)
```

<a id="sym-1193680"></a>

## FRunnableThreadPThread::CreateThreadWithName

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 87 · function

```
int FRunnableThreadPThread::CreateThreadWithName(pthread_t * HandlePtr,pthread_attr_t * AttrPtr,PthreadEntryPoint Proc,void * Arg,const ANSICHAR *)
```

Возвращает результат pthread_create с аргументами HandlePtr, AttrPtr, Proc, Arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–91

```
90 Возвращает pthread_create(HandlePtr, AttrPtr, Proc, Arg)
```

<a id="sym-1193681"></a>

## FRunnableThreadPThread::GetDefaultStackSize

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 96 · function

```
int FRunnableThreadPThread::GetDefaultStackSize()
```

AST · строки 96–104

```
103 Возвращает 0
```

<a id="sym-1193682"></a>

## FRunnableThreadPThread::AdjustStackSize

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 109 · function

```
uint32 FRunnableThreadPThread::AdjustStackSize(uint32 InStackSize)
```

AST · строки 109–117

```
112 Если (InStackSize == 0)
114   Записывает в InStackSize значение GetDefaultStackSize()
116 Возвращает InStackSize
```

<a id="sym-1193683"></a>

## FRunnableThreadPThread::SetThreadAttr

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 119 · function

```
bool FRunnableThreadPThread::SetThreadAttr(pthread_attr_t * ThreadAttr,uint32 InStackSize,EThreadCreateFlags InCreateFlags)
```

AST · строки 119–143

```
122 Записывает в InStackSize значение AdjustStackSize(InStackSize)
124 Если (InStackSize != 0)
126   Если (pthread_attr_init(ThreadAttr) == 0)
129     Объявляет — const size_t StackSize = (size_t)InStackSize;
130     Если (pthread_attr_setstacksize(ThreadAttr, StackSize) != 0)
132       Вызывает UE_LOGF(LogHAL, Log, "Failed to change pthread stack size to %d bytes", (int)InStackSize)
134     Возвращает true
136   Иначе
138     Вызывает UE_LOGF(LogHAL, Log, "Failed to init thread attr")
142 Возвращает false
```

<a id="sym-1193684"></a>

## FRunnableThreadPThread::SpinPthread

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 145 · function

```
bool FRunnableThreadPThread::SpinPthread(pthread_t * HandlePtr,bool * OutThreadCreated,PthreadEntryPoint Proc,uint32 InStackSize,EThreadCreateFlags InCreateFlags,void * Arg)
```

AST · строки 145–165

```
147 Записывает в *OutThreadCreated значение false
148 Объявляет — pthread_attr_t ThreadAttr;
149 Объявляет — pthread_attr_t *ThreadAttrPtr = SetThreadAttr(&ThreadAttr, InStackSize, InCreateFlags) ? &ThreadAttr : nullptr;
151 Объявляет — const int ThreadErrno = CreateThreadWithName(HandlePtr, ThreadAttrPtr, Proc, Arg, TCHAR_TO_ANSI(*ThreadName));
152 Записывает в *OutThreadCreated значение (ThreadErrno == 0)
153 Если (ThreadAttrPtr)
155   Вызывает pthread_attr_destroy(ThreadAttrPtr)
159 Если (!*OutThreadCreated)
161   Вызывает UE_LOGF(LogHAL, Log, "Failed to create thread! (err=%d, %ls)", ThreadErrno, UTF8_TO_TCHAR(strerror(ThreadErrno)))
164 Возвращает *OutThreadCreated
```

<a id="sym-1193685"></a>

## FRunnableThreadPThread::_ThreadProc

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 171 · function

```
void * STDCALL FRunnableThreadPThread::_ThreadProc(void * pThis)
```

AST · строки 171–197

```
173 Вызывает check(pThis)
175 Объявляет — FRunnableThreadPThread* ThisThread = (FRunnableThreadPThread*)pThis;
178 Записывает в ThisThread->ThreadID значение FPlatformTLS::GetCurrentThreadId()
180 Если (ThisThread->ThreadID == ~uint32(0))
180   Операция — [[unlikely]] { LowLevelFatalError(TEXT("Thread ID is -1. Reconsider implementation of FThread::InvalidThreadId")); }
185 Вызывает FThreadManager::Get().AddThread(ThisThread->ThreadID, ThisThread)
188 Вызывает FPlatformProcess::SetThreadAffinityMask(ThisThread->ThreadAffinityMask)
191 Вызывает ThisThread->PreRun()
192 Вызывает ThisThread->Run()
193 Вызывает ThisThread->PostRun()
195 Вызывает pthread_exit(NULL)
196 Возвращает NULL
```

<a id="sym-1193686"></a>

## FRunnableThreadPThread::GetThreadEntryPoint

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 199 · function

```
PthreadEntryPoint FRunnableThreadPThread::GetThreadEntryPoint()
```

AST · строки 199–202

```
201 Возвращает _ThreadProc
```

<a id="sym-1193687"></a>

## FRunnableThreadPThread::PreRun

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 207 · function

```
void FRunnableThreadPThread::PreRun()
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-1193688"></a>

## FRunnableThreadPThread::PostRun

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 214 · function

```
void FRunnableThreadPThread::PostRun()
```

AST · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-1193689"></a>

## FRunnableThreadPThread::Run

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 222 · prototype

```
uint32 FRunnableThreadPThread::Run()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193677)

Комментарий исходника

```
The real thread entry point. It calls the Init/Run/Exit methods on
the runnable object
```

<a id="sym-1193690"></a>

## FRunnableThreadPThread::FRunnableThreadPThread_DestructorBody

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 233 · function

```
void FRunnableThreadPThread::FRunnableThreadPThread_DestructorBody()
```

AST · строки 233–242

```
236 Если (bThreadStartedAndNotCleanedUp)
238   Вызывает Kill(true)
240 Вызывает checkf(!bThreadStartedAndNotCleanedUp, TEXT("Thread still not cleaned up after Kill(true)!"))
241 Записывает в ThreadID значение 0
```

<a id="sym-1193691"></a>

## FRunnableThreadPThread::FRunnableThreadPThread

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 245 · function

```
FRunnableThreadPThread::FRunnableThreadPThread()
```

AST · строки 245–248

```
246 Инициализирует — : bThreadStartedAndNotCleanedUp(false)
247 Пустое тело функции.
```

<a id="sym-1193692"></a>

## FRunnableThreadPThread::~FRunnableThreadPThread

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 250 · function

```
FRunnableThreadPThread::~FRunnableThreadPThread()
```

Передаёт управление FRunnableThreadPThread_DestructorBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает FRunnableThreadPThread_DestructorBody()
```

<a id="sym-1193693"></a>

## FRunnableThreadPThread::SetThreadPriority

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 255 · function

```
void FRunnableThreadPThread::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 255–263

```
258 Если (NewPriority != ThreadPriority)
260   Записывает в ThreadPriority значение NewPriority
261   Вызывает SetThreadPriority(Thread, NewPriority)
```

<a id="sym-1193694"></a>

## FRunnableThreadPThread::Suspend

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 265 · function

```
void FRunnableThreadPThread::Suspend(bool bShouldPause=1)
```

Передаёт управление check с аргументами Thread. Сам вызов записан как отдельная инструкция.

AST · строки 265–269

```
267 Вызывает check(Thread)
```

<a id="sym-1193695"></a>

## FRunnableThreadPThread::Kill

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 271 · function

```
bool FRunnableThreadPThread::Kill(bool bShouldWait)
```

AST · строки 271–294

```
273 Вызывает check(Thread && "Did you forget to call Create()?")
274 Объявляет — bool bDidExitOK = true;
276 Если (Runnable)
278   Вызывает Runnable->Stop()
282 Если (bShouldWait && bThreadStartedAndNotCleanedUp)
284   Объявляет — int JoinResult = pthread_join(Thread, nullptr);
286   Вызывает UE_CLOGF(JoinResult != 0, LogHAL, Warning, "Failed to join thread %u (%ls). (err=%d, %ls)", ThreadID, *ThreadName, JoinResult, UTF8_TO_TCHAR(strerror(JoinResult)))
288   Записывает в bDidExitOK значение (JoinResult == 0)
289   Записывает в bThreadStartedAndNotCleanedUp значение false
293 Возвращает bDidExitOK
```

<a id="sym-1193696"></a>

## FRunnableThreadPThread::WaitForCompletion

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 296 · function

```
void FRunnableThreadPThread::WaitForCompletion()
```

AST · строки 296–307

```
299 Если (bThreadStartedAndNotCleanedUp)
301   Объявляет — int JoinResult = pthread_join(Thread, nullptr);
303   Вызывает UE_CLOGF(JoinResult != 0, LogHAL, Warning, "Failed to join thread %u (%ls). (err=%d, %ls)", ThreadID, *ThreadName, JoinResult, UTF8_TO_TCHAR(strerror(JoinResult)))
305   Записывает в bThreadStartedAndNotCleanedUp значение false
```

<a id="sym-1193697"></a>

## FRunnableThreadPThread::CreateInternal

Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h, строка 311 · function

```
bool FRunnableThreadPThread::CreateInternal(FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize=0,EThreadPriority InThreadPri=TPri_Normal,uint64 InThreadAffinityMask=0,EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None)
```

AST · строки 311–347

```
316 Вызывает check(InRunnable)
317 Записывает в Runnable значение InRunnable
320 Записывает в ThreadInitSyncEvent значение FPlatformProcess::GetSynchEventFromPool(true)
322 Записывает в ThreadName значение InThreadName ? InThreadName : TEXT("Unnamed UE4")
323 Записывает в ThreadPriority значение InThreadPri
324 Записывает в ThreadAffinityMask значение InThreadAffinityMask
327 Объявляет — const bool ThreadCreated = SpinPthread(&Thread, &bThreadStartedAndNotCleanedUp, GetThreadEntryPoint(), InStackSize, InCreateFlags, this);
329 Если (ThreadCreated)
332   Вызывает ThreadInitSyncEvent->Wait((uint32)-1)
335   Записывает в ThreadPriority значение TPri_Num
336   Вызывает SetThreadPriority(InThreadPri)
338 Иначе
340   Записывает в Runnable значение NULL
344 Вызывает FPlatformProcess::ReturnSynchEventToPool( ThreadInitSyncEvent )
345 Записывает в ThreadInitSyncEvent значение nullptr
346 Возвращает bThreadStartedAndNotCleanedUp
```

<a id="sym-1193698"></a>

## FPlatformAffinity::SetAudioRenderThreadMask

Source/Runtime/Core/Private/HAL/PlatformAffinity.cpp, строка 13 · function

```
void FPlatformAffinity::SetAudioRenderThreadMask(const uint64 InNewValue)
```

Передаёт управление UE::HAL::AudioRenderThreadMask.Emplace с аргументами InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает UE::HAL::AudioRenderThreadMask.Emplace(InNewValue)
```

<a id="sym-1193699"></a>

## FPlatformAffinity::GetAudioRenderThreadMask

Source/Runtime/Core/Private/HAL/PlatformAffinity.cpp, строка 18 · function

```
const uint64 FPlatformAffinity::GetAudioRenderThreadMask()
```

AST · строки 18–21

```
20 Возвращает UE::HAL::AudioRenderThreadMask.Get(FPlatformAffinityBase::GetAudioRenderThreadMask())
```

<a id="sym-1193700"></a>

## FPlatformFileManager::FPlatformFileManager

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 18 · function

```
FPlatformFileManager::FPlatformFileManager()
```

AST · строки 18–20

```
19 Инициализирует — : TopmostPlatformFile(NULL)
20 Пустое тело функции.
```

<a id="sym-1193701"></a>

## FPlatformFileManager::GetPlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 22 · function

```
IPlatformFile & FPlatformFileManager::GetPlatformFile()
```

Границы Ctags · строки 22–29

```
24 Если (TopmostPlatformFile == NULL)
26   Записывает в TopmostPlatformFile значение &IPlatformFile::GetPlatformPhysical()
28 Возвращает *TopmostPlatformFile
```

<a id="sym-1193702"></a>

## FPlatformFileManager::GetPlatformPhysical

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 31 · function

```
IPlatformFile & FPlatformFileManager::GetPlatformPhysical()
```

Границы Ctags · строки 31–39

```
33 Если (PhysicalPlatformFile == nullptr)
35   Записывает в PhysicalPlatformFile значение &IPlatformFile::GetPlatformPhysical()
38 Возвращает *PhysicalPlatformFile
```

<a id="sym-1193703"></a>

## FPlatformFileManager::SetPlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 41 · function

```
void FPlatformFileManager::SetPlatformFile(IPlatformFile & NewTopmostPlatformFile)
```

AST · строки 41–45

```
43 Записывает в TopmostPlatformFile значение &NewTopmostPlatformFile
44 Вызывает NewTopmostPlatformFile.InitializeAfterSetActive()
```

<a id="sym-1193704"></a>

## FPlatformFileManager::SetPlatformPhysical

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 47 · function

```
void FPlatformFileManager::SetPlatformPhysical(IPlatformFile & NewPhysicalPlatformFile)
```

AST · строки 47–51

```
49 Записывает в PhysicalPlatformFile значение &NewPhysicalPlatformFile
50 Вызывает NewPhysicalPlatformFile.InitializeAfterSetActive()
```

<a id="sym-1193705"></a>

## FPlatformFileManager::FindPlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 53 · function

```
IPlatformFile * FPlatformFileManager::FindPlatformFile(const TCHAR * Name)
```

AST · строки 53–64

```
55 Вызывает check(TopmostPlatformFile != NULL)
56 Цикл — for (IPlatformFile* ChainElement = TopmostPlatformFile; ChainElement; ChainElement = ChainElement->GetLowerLevel())
58   Если (FCString::Stricmp(ChainElement->GetName(), Name) == 0)
60     Возвращает ChainElement
63 Возвращает NULL
```

<a id="sym-1193706"></a>

## FPlatformFileManager::TickActivePlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 66 · function

```
void FPlatformFileManager::TickActivePlatformFile()
```

AST · строки 66–72

```
68 Цикл — for ( IPlatformFile* ChainElement = TopmostPlatformFile; ChainElement; ChainElement = ChainElement->GetLowerLevel() )
70   Вызывает ChainElement->Tick()
```

<a id="sym-1193707"></a>

## FPlatformFileManager::GetPlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 74 · function

```
IPlatformFile * FPlatformFileManager::GetPlatformFile(const TCHAR * Name)
```

AST с фрагментами · строки 74–107

```
76 Объявляет — IPlatformFile* PlatformFile = NULL;
79 Если (FCString::Strcmp(FLoggedPlatformFile::GetTypeName(), Name) == 0)
81   Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton(new FLoggedPlatformFile());
82   Записывает в PlatformFile значение AutoDestroySingleton.Get()
84 Ветка препроцессора — #if !UE_BUILD_SHIPPING
85   Объявляет — else if (FCString::Strcmp(FPlatformFileOpenLog::GetTypeName(), Name) == 0)
87   Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton(new FPlatformFileOpenLog());
88   Записывает в PlatformFile значение AutoDestroySingleton.Get()
91 Объявляет — else if (FCString::Strcmp(FCachedReadPlatformFile::GetTypeName(), Name) == 0)
93 Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton(new FCachedReadPlatformFile());
94 Записывает в PlatformFile значение AutoDestroySingleton.Get()
96 Объявляет — else if (FModuleManager::Get().ModuleExists(Name))
98 Объявляет — class IPlatformFileModule* PlatformFileModule = FModuleManager::LoadModulePtr<IPlatformFileModule>(Name);
100 Если (PlatformFileModule != NULL)
102   Записывает в PlatformFile значение PlatformFileModule->GetPlatformFile()
106 Возвращает PlatformFile
```

<a id="sym-1193708"></a>

## FPlatformFileManager::RemovePlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 109 · function

```
void FPlatformFileManager::RemovePlatformFile(IPlatformFile * PlatformFileToRemove)
```

AST · строки 109–132

```
111 Вызывает check(TopmostPlatformFile != nullptr)
112 Вызывает check(PlatformFileToRemove != nullptr)
114 Объявляет — IPlatformFile* HigherLevelPlatformFile = nullptr;
115 Объявляет — IPlatformFile* FoundElement = nullptr;
116 Цикл — for (FoundElement = TopmostPlatformFile; FoundElement && FoundElement != PlatformFileToRemove; FoundElement = FoundElement->GetLowerLevel())
118   Записывает в HigherLevelPlatformFile значение FoundElement
120 Вызывает check(FoundElement == PlatformFileToRemove)
121 Если (HigherLevelPlatformFile)
123   Вызывает check(HigherLevelPlatformFile->GetLowerLevel() == PlatformFileToRemove)
124   Вызывает HigherLevelPlatformFile->SetLowerLevel(PlatformFileToRemove->GetLowerLevel())
126 Иначе
128   Вызывает check(TopmostPlatformFile == PlatformFileToRemove)
129   Вызывает check(PlatformFileToRemove->GetLowerLevel())
130   Вызывает SetPlatformFile(*PlatformFileToRemove->GetLowerLevel())
```

<a id="sym-1193709"></a>

## FPlatformFileManager::InsertPlatformFile

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 134 · function

```
bool FPlatformFileManager::InsertPlatformFile(IPlatformFile * NewPlatformFile)
```

AST · строки 134–165

```
136 Вызывает check(TopmostPlatformFile != nullptr)
137 Вызывает check(NewPlatformFile != nullptr)
139 Если (FindPlatformFile(NewPlatformFile->GetName()))
141   Возвращает false
144 Если (NewPlatformFile->GetLowerLevel() == nullptr)
146   Возвращает false
149 Если (NewPlatformFile->GetLowerLevel() == TopmostPlatformFile)
151   Вызывает SetPlatformFile(*NewPlatformFile)
152   Возвращает true
155 Цикл — for (IPlatformFile* ChainElement = TopmostPlatformFile; ChainElement; ChainElement = ChainElement->GetLowerLevel())
157   Если (ChainElement->GetLowerLevel() == NewPlatformFile->GetLowerLevel())
159     Вызывает ChainElement->SetLowerLevel(NewPlatformFile)
160     Возвращает true
164 Возвращает false
```

<a id="sym-1193710"></a>

## FPlatformFileManager::InitializeNewAsyncIO

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 167 · function

```
void FPlatformFileManager::InitializeNewAsyncIO()
```

AST · строки 167–174

```
170 Цикл — for (IPlatformFile* ChainElement = TopmostPlatformFile; ChainElement; ChainElement = ChainElement->GetLowerLevel())
172   Вызывает ChainElement->InitializeNewAsyncIO()
```

<a id="sym-1193711"></a>

## FPlatformFileManager::Get

Source/Runtime/Core/Private/HAL/PlatformFileManager.cpp, строка 176 · function

```
FPlatformFileManager & FPlatformFileManager::Get()
```

Границы Ctags · строки 176–181

```
178 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::File)
179 Объявляет — static FPlatformFileManager Singleton;
180 Возвращает Singleton
```

<a id="sym-1193712"></a>

## PlatformMemoryHelpers::GetFrameMemoryStats

Source/Runtime/Core/Private/HAL/PlatformMemoryHelpers.cpp, строка 14 · function

```
FPlatformMemoryStats PlatformMemoryHelpers::GetFrameMemoryStats()
```

AST · строки 14–27

```
16 Если (IsInGameThread())
18   Если (GFrameCounter != CachedMemoryStatsAtFrame)
20     Записывает в CachedMemoryStatsAtFrame значение GFrameCounter
21     Записывает в CachedMemoryStats значение FPlatformMemory::GetStats()
23   Возвращает CachedMemoryStats
26 Возвращает FPlatformMemory::GetStats()
```

<a id="sym-1193713"></a>

## FThreadImpl::FThreadImpl

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 18 · function

```
FThreadImpl::FThreadImpl(TCHAR const * ThreadName,TUniqueFunction<void ()> && InThreadFunction,TUniqueFunction<void ()> && InSingleThreadTickFunction,uint32 StackSize,EThreadPriority ThreadPriority,FThreadAffinity ThreadAffinity,FThread::EForkable IsForkable)
```

AST · строки 18–34

```
27 Инициализирует — : ThreadFunction(MoveTemp(InThreadFunction)) , SingleThreadTickFunction(MoveTemp(InSingleThreadTickFunction)) , RunnableThread(IsForkable == FThread::Forkable ? FForkProcessHelper::CreateForkableThread(this, ThreadName, StackSize, ThreadPriority, ThreadAffinity.ThreadAffinityMask) : FRunnableThread::Create(this, ThreadName, StackSize, ThreadPriority, ThreadAffinity.ThreadAffinityMask))
32 Вызывает checkf(IsJoinable(), TEXT("Failed to create a thread. Check if it ran out of memory or a similar \"out of system resources\" issue"))
33 Вызывает RunnableThread->SetThreadAffinity(ThreadAffinity)
```

<a id="sym-1193714"></a>

## FThreadImpl::Initialize

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 37 · function

```
void FThreadImpl::Initialize(const TSharedPtr<FThreadImpl,ESPMode::ThreadSafe> & InSelf)
```

AST · строки 37–41

```
39 Записывает в Self значение InSelf
40 Записывает в bIsInitialized значение true
```

<a id="sym-1193715"></a>

## FThreadImpl::IsJoinable

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 43 · function

```
bool FThreadImpl::IsJoinable() const
```

AST · строки 43–46

```
45 Возвращает RunnableThread.IsValid() && FPlatformTLS::GetCurrentThreadId() != RunnableThread->GetThreadID()
```

<a id="sym-1193716"></a>

## FThreadImpl::Join

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 48 · function

```
void FThreadImpl::Join()
```

AST · строки 48–54

```
50 Вызывает check(IsJoinable())
52 Вызывает RunnableThread->WaitForCompletion()
53 Вызывает RunnableThread.Reset()
```

<a id="sym-1193717"></a>

## FThreadImpl::GetThreadId

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 56 · function

```
uint32 FThreadImpl::GetThreadId() const
```

AST · строки 56–59

```
58 Возвращает RunnableThread.IsValid() ? RunnableThread->GetThreadID() : FThread::InvalidThreadId
```

<a id="sym-1193718"></a>

## FThreadImpl::Run

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 62 · function

```
uint32 FThreadImpl::Run()
```

AST · строки 62–69

```
66 Вызывает ThreadFunction()
68 Возвращает 0
```

<a id="sym-1193719"></a>

## FThreadImpl::Exit

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 71 · function

```
void FThreadImpl::Exit()
```

AST · строки 71–81

```
74 Цикл с условием — while (!bIsInitialized)
76 Вызывает check(Self.IsValid())
80 Вызывает Self.Reset()
```

<a id="sym-1193720"></a>

## FThreadImpl::GetSingleThreadInterface

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 83 · function

```
FSingleThreadRunnable * FThreadImpl::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 83–86

```
85 Возвращает this
```

<a id="sym-1193721"></a>

## FThreadImpl::Tick

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 88 · function

```
void FThreadImpl::Tick()
```

Передаёт управление SingleThreadTickFunction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает SingleThreadTickFunction()
```

<a id="sym-1193722"></a>

## __anon0961e2a70102

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 117 · function

```
__anon0961e2a70102
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Пустое тело функции.
```

<a id="sym-1193723"></a>

## FThread::FThread

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 109 · function

```
FThread::FThread(TCHAR const * ThreadName,TUniqueFunction<void ()> && ThreadFunction,uint32 StackSize,EThreadPriority ThreadPriority,FThreadAffinity ThreadAffinity,EForkable IsForkable)
```

AST · строки 109–120

```
117 Инициализирует — : Impl(MakeShared<FThreadImpl, ESPMode::ThreadSafe>(ThreadName, MoveTemp(ThreadFunction), [] {}, StackSize, ThreadPriority, ThreadAffinity, IsForkable))
119 Вызывает Impl->Initialize(Impl)
```

<a id="sym-1193724"></a>

## FThread::FThread

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 122 · function

```
FThread::FThread(TCHAR const * ThreadName,TUniqueFunction<void ()> && ThreadFunction,TUniqueFunction<void ()> && SingleThreadTickFunction,uint32 StackSize,EThreadPriority ThreadPriority,FThreadAffinity ThreadAffinity,EForkable IsForkable)
```

AST · строки 122–134

```
131 Инициализирует — : Impl(MakeShared<FThreadImpl, ESPMode::ThreadSafe>(ThreadName, MoveTemp(ThreadFunction), MoveTemp(SingleThreadTickFunction), StackSize, ThreadPriority, ThreadAffinity, IsForkable))
133 Вызывает Impl->Initialize(Impl)
```

<a id="sym-1193725"></a>

## FThread::operator =

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 136 · function

```
FThread & FThread::operator =(FThread && Other)
```

Границы Ctags · строки 136–141

```
138 Вызывает checkf(!IsJoinable(), TEXT("Joinable thread cannot be assigned"))
139 Записывает в Impl значение MoveTemp(Other.Impl)
140 Возвращает *this
```

<a id="sym-1193726"></a>

## FThread::~FThread

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 143 · function

```
FThread::~FThread()
```

AST · строки 143–146

```
145 Вызывает checkf(!Impl.IsValid(), TEXT("FThread must be either joined or detached before destruction"))
```

<a id="sym-1193727"></a>

## FThread::IsJoinable

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 148 · function

```
bool FThread::IsJoinable() const
```

AST · строки 148–151

```
150 Возвращает Impl.IsValid() && Impl->IsJoinable()
```

<a id="sym-1193728"></a>

## FThread::Join

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 153 · function

```
void FThread::Join()
```

AST · строки 153–158

```
155 Вызывает check(Impl.IsValid())
156 Вызывает Impl->Join()
157 Вызывает Impl.Reset()
```

<a id="sym-1193729"></a>

## FThread::GetThreadId

Source/Runtime/Core/Private/HAL/Thread.cpp, строка 160 · function

```
uint32 FThread::GetThreadId() const
```

AST · строки 160–163

```
162 Возвращает Impl.IsValid() ? Impl->GetThreadId() : FThread::InvalidThreadId
```

<a id="sym-1193730"></a>

## FThreadHeartBeatClock::FThreadHeartBeatClock

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 39 · function

```
FThreadHeartBeatClock::FThreadHeartBeatClock(double InMaxTimeStep)
```

AST · строки 39–44

```
40 Инициализирует — : MaxTimeStepCycles(FPlatformTime::SecondsToCycles64(InMaxTimeStep))
42 Записывает в CurrentCycles значение FPlatformTime::Cycles64()
43 Записывает в LastRealTickCycles значение CurrentCycles
```

<a id="sym-1193731"></a>

## FThreadHeartBeatClock::Tick

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 46 · function

```
void FThreadHeartBeatClock::Tick()
```

AST · строки 46–54

```
48 Объявляет — uint64 CurrentRealTickCycles = FPlatformTime::Cycles64();
49 Объявляет — uint64 DeltaCycles = CurrentRealTickCycles - LastRealTickCycles;
50 Объявляет — uint64 ClampedCycles = FMath::Min(DeltaCycles, MaxTimeStepCycles);
52 Обновляет CurrentCycles операцией += с ClampedCycles
53 Записывает в LastRealTickCycles значение CurrentRealTickCycles
```

<a id="sym-1193732"></a>

## FThreadHeartBeatClock::Seconds

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 56 · function

```
double FThreadHeartBeatClock::Seconds()
```

AST · строки 56–66

```
58 Объявляет — uint64 Offset = FPlatformTime::Cycles64() - LastRealTickCycles;
59 Объявляет — uint64 ClampedOffset = FMath::Min(Offset, MaxTimeStepCycles);
60 Объявляет — uint64 CyclesPerSecond = FPlatformTime::SecondsToCycles64(1.0);
61 Объявляет — uint64 Cycles = CurrentCycles + ClampedOffset;
62 Объявляет — uint64 Seconds = Cycles / CyclesPerSecond;
63 Объявляет — uint64 RemainderCycles = Cycles % CyclesPerSecond;
65 Возвращает (double)Seconds + FPlatformTime::ToSeconds64(RemainderCycles)
```

<a id="sym-1193733"></a>

## FThreadHeartBeat::FThreadHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 68 · function

```
FThreadHeartBeat::FThreadHeartBeat()
```

AST · строки 68–108

```
69 Инициализирует — : Thread(nullptr) , bReadyToCheckHeartbeat(false) , ConfigHangDuration(0) , CurrentHangDuration(0) , ConfigPresentDuration(0) , CurrentPresentDuration(0) , ConfigStuckDuration(0) , CurrentStuckDuration(0) , HangDurationMultiplier(1.0) , LastHangCallstackCRC(0) , LastHungThreadId(InvalidThreadId) , LastStuckThreadId(InvalidThreadId) , bHangsAreFatal(false) , GlobalSuspendCount(0) , CheckpointSuspendCount(0) , Clock(HangDetectorClock_MaxTimeStep_MS / 1000)
88 Записывает в PresentHeartBeat.SuspendedCount значение 1
90 Вызывает InitSettingsInternal()
92 Объявляет — const bool bAllowThreadHeartBeat = FPlatformMisc::AllowThreadHeartBeat() && (ConfigHangDuration > 0.0 || ConfigPresentDuration > 0.0);
95 Ветка препроцессора — #if USE_HANG_DETECTION
96   Если (bAllowThreadHeartBeat && FPlatformProcess::SupportsMultithreading())
98     Записывает в Thread значение FRunnableThread::Create(this, TEXT("FHeartBeatThread"), 0, TPri_AboveNormal)
102 Если (!bAllowThreadHeartBeat)
105   Записывает в ConfigHangDuration значение 0.0
106   Записывает в ConfigPresentDuration значение 0.0
```

<a id="sym-1193734"></a>

## FThreadHeartBeat::~FThreadHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 110 · function

```
FThreadHeartBeat::~FThreadHeartBeat()
```

AST · строки 110–117

```
112 Если (Thread)
114   Операция — delete Thread
115   Записывает в Thread значение nullptr
```

<a id="sym-1193735"></a>

## FThreadHeartBeat::Get

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 121 · function

```
FThreadHeartBeat & FThreadHeartBeat::Get()
```

Границы Ctags · строки 121–147

```
123 Операция — struct FInitHelper { FThreadHeartBeat* Instance; FInitHelper() { check(!Singleton); Instance = new FThreadHeartBeat(); Singleton = Instance; } ~FInitHelper() { Singleton = nullptr; delete Instance; Instance = nullptr; } }
145 Объявляет — static FInitHelper Helper;
146 Возвращает *Helper.Instance
```

<a id="sym-1193736"></a>

## FThreadHeartBeat::Get::FInitHelper::FInitHelper

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 127 · function

```
FThreadHeartBeat::Get::FInitHelper::FInitHelper()
```

AST · строки 127–132

```
129 Вызывает check(!Singleton)
130 Записывает в Instance значение new FThreadHeartBeat()
131 Записывает в Singleton значение Instance
```

<a id="sym-1193737"></a>

## FThreadHeartBeat::Get::FInitHelper::~FInitHelper

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 134 · function

```
FThreadHeartBeat::Get::FInitHelper::~FInitHelper()
```

AST · строки 134–140

```
136 Записывает в Singleton значение nullptr
138 Операция — delete Instance
139 Записывает в Instance значение nullptr
```

<a id="sym-1193738"></a>

## FThreadHeartBeat::GetNoInit

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 149 · function

```
FThreadHeartBeat * FThreadHeartBeat::GetNoInit()
```

AST · строки 149–152

```
151 Возвращает Singleton
```

<a id="sym-1193739"></a>

## FThreadHeartBeat::Init

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 155 · function

```
bool FThreadHeartBeat::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–158

```
157 Возвращает true
```

<a id="sym-1193740"></a>

## FThreadHeartBeat::OnPresentHang

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 160 · function

```
void FORCENOINLINE FThreadHeartBeat::OnPresentHang(double HangDuration)
```

Границы Ctags · строки 160–184

```
162 Ветка препроцессора — #if MINIMAL_FATAL_HANG_DETECTION
164   Записывает в LastHungThreadId значение FThreadHeartBeat::PresentThreadId
165   Вызывает FGenericCrashContext::SetEngineData(TEXT("HungThread"), TEXT("Present"))
171   Вызывает OnHangDelegate.ExecuteIfBound(FThreadHeartBeat::PresentThreadId)
177   Записывает в *((uint32*)3) значение 0xe0000002
179   Ветка препроцессора — #elif UE_ASSERT_ON_HANG
180     Вызывает UE_LOGF(LogCore, Fatal, "Frame present hang detected. A frame has not been presented for %.2f seconds.", HangDuration)
181     Ветка препроцессора — #else
182       Вызывает UE_LOGF(LogCore, Error, "Frame present hang detected. A frame has not been presented for %.2f seconds.", HangDuration)
```

<a id="sym-1193741"></a>

## FThreadHeartBeat::OnHang

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 186 · function

```
void FORCENOINLINE FThreadHeartBeat::OnHang(double HangDuration,uint32 ThreadThatHung)
```

Границы Ctags · строки 186–291

```
188 Ветка препроцессора — #if MINIMAL_FATAL_HANG_DETECTION
190   Записывает в LastHungThreadId значение ThreadThatHung
191   Вызывает FGenericCrashContext::SetEngineData(TEXT("HungThread"), LexToString(ThreadThatHung))
194   Вызывает OnHangDelegate.ExecuteIfBound(ThreadThatHung)
203   Записывает в *((uint32*)3) значение 0xe0000001
205   Ветка препроцессора — #else // MINIMAL_FATAL_HANG_DETECTION == 0
208     Объявляет — static const int32 MaxStackFrames = 100;
209     Объявляет — uint64 StackFrames[MaxStackFrames];
210     Объявляет — int32 NumStackFrames = FPlatformStackWalk::CaptureThreadStackBackTrace(ThreadThatHung, StackFrames, MaxStackFrames);
213     Объявляет — uint32 CallstackCRC = FCrc::MemCrc32(StackFrames, sizeof(StackFrames[0]) * NumStackFrames);
214     Если (CallstackCRC != LastHangCallstackCRC || ThreadThatHung != LastHungThreadId)
216       Записывает в LastHangCallstackCRC значение CallstackCRC
217       Записывает в LastHungThreadId значение ThreadThatHung
220       Объявляет — TArray<FString> StackLines;
221       Цикл — for (int32 Idx = 0; Idx < NumStackFrames; Idx++)
223         Объявляет — ANSICHAR Buffer[1024];
224         Записывает в Buffer[0] значение '\0'
225         Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Idx, StackFrames[Idx], Buffer, sizeof(Buffer))
226         Вызывает StackLines.Add(Buffer)
230       Объявляет — FString ThreadName = FThreadManager::GetThreadName(ThreadThatHung);
231       Если (ThreadName.IsEmpty())
233         Записывает в ThreadName значение FString::Printf(TEXT("unknown thread (%u)"), ThreadThatHung)
235       Вызывает UE_LOGF(LogCore, Error, "Hang detected on %ls (thread hasn't sent a heartbeat for %.2f seconds):", *ThreadName, HangDuration)
236       Цикл — for (int32 Idx = 0; Idx < StackLines.Num(); Idx++)
238         Вызывает UE_LOGF(LogCore, Error, "  %ls", *StackLines[Idx])
242       Объявляет — FString StackTrimmed;
243       Цикл — for (int32 LineIndex = 0; LineIndex < StackLines.Num() && StackTrimmed.Len() < 512; ++LineIndex)
245         Обновляет StackTrimmed операцией += с TEXT("  ")
246         Обновляет StackTrimmed операцией += с StackLines[LineIndex]
247         Обновляет StackTrimmed операцией += с LINE_TERMINATOR
250       Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Hang detected on %s:%s%s%sCheck log for full callstack."), *ThreadName, LINE_TERMINATOR, *StackTrimmed, LINE_TERMINATOR);
252       Ветка препроцессора — #if PLATFORM_USE_REPORT_ENSURE
253         Вызывает UE_LOGF(LogCore, Error, "%ls", *ErrorMessage)
255         Если (bHangsAreFatal)
257           Вызывает GLog->Panic()
258           Вызывает FCoreDelegates::OnHandleSystemHang.Broadcast()
260         Иначе
262           Вызывает GLog->FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions::Async)
266         Вызывает ReportHang(*ErrorMessage, StackFrames, NumStackFrames, ThreadThatHung)
268         Если (bHangsAreFatal)
270           Если (FApp::CanEverRender())
272             Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("MessageDialog", "ReportHangError_Body", "The application has hung and will now close. We apologize for the inconvenience.").ToString(), *NSLOCTEXT("MessageDialog", "ReportHangError_Title", "Application Hang Detected").ToString())
277           Вызывает FPlatformMisc::RequestExit(true, TEXT("FThreadHeartbeat::OnHang"))
279         Ветка препроцессора — #else
280           Если (bHangsAreFatal)
282             Вызывает UE_LOGF(LogCore, Fatal, "%ls", *ErrorMessage)
284           Иначе
286             Вызывает UE_LOGF(LogCore, Error, "%ls", *ErrorMessage)
```

<a id="sym-1193742"></a>

## FThreadHeartBeat::OnGPUHang

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 293 · function

```
void FORCENOINLINE FThreadHeartBeat::OnGPUHang(double HangDuration)
```

Границы Ctags · строки 293–310

```
295 Ветка препроцессора — #if MINIMAL_FATAL_HANG_DETECTION
303   Записывает в *((uint32*)3) значение 0xe0000003
305   Ветка препроцессора — #elif UE_ASSERT_ON_HANG
306     Вызывает UE_LOGF(LogCore, Fatal, "GPU hang detected. A frame has not been presented for %.2f seconds.", HangDuration)
307     Ветка препроцессора — #else
308       Вызывает UE_LOGF(LogCore, Error, "GPU hang detected. A frame has not been presented for %.2f seconds.", HangDuration)
```

<a id="sym-1193743"></a>

## FThreadHeartBeat::Run

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 312 · function

```
uint32 FThreadHeartBeat::Run()
```

AST · строки 312–364

```
314 Объявляет — bool InHungState = false;
316 Ветка препроцессора — #if USE_HANG_DETECTION
317   Цикл с условием — while (StopTaskCounter.GetValue() == 0 && !IsEngineExitRequested())
319     Объявляет — double HangDuration;
320     Объявляет — uint32 ThreadThatHung = CheckHeartBeat(HangDuration);
321     Если (ThreadThatHung == FThreadHeartBeat::InvalidThreadId)
323       Записывает в ThreadThatHung значение CheckFunctionHeartBeat(HangDuration)
326     Если (ThreadThatHung == FThreadHeartBeat::InvalidThreadId)
328       Записывает в ThreadThatHung значение CheckCheckpointHeartBeat(HangDuration)
331     Если (ThreadThatHung == FThreadHeartBeat::InvalidThreadId)
333       Записывает в InHungState значение false
335     Иначе
335       Если (InHungState == false)
338         Записывает в InHungState значение true
340         Если (GIsGPUCrashed)
342           Вызывает OnGPUHang(HangDuration)
344         Иначе
344           Если (ThreadThatHung == FThreadHeartBeat::PresentThreadId)
346             Вызывает OnPresentHang(HangDuration)
348           Иначе
350             Вызывает OnHang(HangDuration, ThreadThatHung)
354     Если (StopTaskCounter.GetValue() == 0 && !IsEngineExitRequested())
356       Вызывает FPlatformProcess::SleepNoStats(0.5f)
359     Вызывает Clock.Tick()
363 Возвращает 0
```

<a id="sym-1193744"></a>

## FThreadHeartBeat::Stop

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 366 · function

```
void FThreadHeartBeat::Stop()
```

AST · строки 366–370

```
368 Записывает в bReadyToCheckHeartbeat значение false
369 Вызывает StopTaskCounter.Increment()
```

<a id="sym-1193745"></a>

## FThreadHeartBeat::Start

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 372 · function

```
void FThreadHeartBeat::Start()
```

Выполняет присваивание bReadyToCheckHeartbeat из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в bReadyToCheckHeartbeat значение true
```

<a id="sym-1193746"></a>

## FThreadHeartBeat::InitSettings

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 377 · function

```
void FThreadHeartBeat::InitSettings()
```

AST · строки 377–385

```
379 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
380 Если (ThreadId == GGameThreadId && GConfig)
382   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
383   Вызывает InitSettingsInternal()
```

<a id="sym-1193747"></a>

## FThreadHeartBeat::InitSettingsInternal

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 387 · function

```
void FThreadHeartBeat::InitSettingsInternal()
```

AST · строки 387–453

```
389 Объявляет — double NewStuckDuration = 1.0;
392 Объявляет — double NewHangDuration = 25.0;
393 Объявляет — double NewPresentDuration = 0.0;
395 Объявляет — bool bNewHangsAreFatal = !!(UE_ASSERT_ON_HANG);
397 Если (GConfig)
399   Вызывает GConfig->GetDouble(TEXT("Core.System"), TEXT("StuckDuration"), NewStuckDuration, GEngineIni)
400   Вызывает GConfig->GetDouble(TEXT("Core.System"), TEXT("HangDuration"), NewHangDuration, GEngineIni)
401   Вызывает GConfig->GetDouble(TEXT("Core.System"), TEXT("PresentHangDuration"), NewPresentDuration, GEngineIni)
402   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("HangsAreFatal"), bNewHangsAreFatal, GEngineIni)
404   Объявляет — const double MinStuckDuration = 1.0;
405   Если (NewStuckDuration > 0.0 && NewStuckDuration < MinStuckDuration)
407     Вызывает UE_LOGF(LogCore, Warning, "StuckDuration is set to %.4fs which is a very short time for stuck detection. Changing to %.2fs.", NewStuckDuration, MinStuckDuration)
408     Записывает в NewStuckDuration значение MinStuckDuration
411   Объявляет — const double MinHangDuration = 5.0;
412   Если (NewHangDuration > 0.0 && NewHangDuration < MinHangDuration)
414     Вызывает UE_LOGF(LogCore, Warning, "HangDuration is set to %.4fs which is a very short time for hang detection. Changing to %.2fs.", NewHangDuration, MinHangDuration)
415     Записывает в NewHangDuration значение MinHangDuration
418   Объявляет — const double MinPresentDuration = 5.0;
419   Если (NewPresentDuration > 0.0 && NewPresentDuration < MinPresentDuration)
421     Вызывает UE_LOGF(LogCore, Warning, "PresentHangDuration is set to %.4fs which is a very short time for hang detection. Changing to %.2fs.", NewPresentDuration, MinPresentDuration)
422     Записывает в NewPresentDuration значение MinPresentDuration
426 Записывает в ConfigStuckDuration значение NewStuckDuration
427 Записывает в CurrentStuckDuration значение ConfigStuckDuration
429 Записывает в ConfigHangDuration значение NewHangDuration
430 Записывает в ConfigPresentDuration значение NewPresentDuration
432 Записывает в CurrentHangDuration значение ConfigHangDuration * HangDurationMultiplier
433 Записывает в CurrentPresentDuration значение ConfigPresentDuration * HangDurationMultiplier
435 Записывает в bHangsAreFatal значение bNewHangsAreFatal
441 Перебор — for (TPair<uint32, FHeartBeatInfo>& Pair : ThreadHeartBeat)
443   Если (Pair.Value.HangDuration < CurrentHangDuration)
445     Записывает в Pair.Value.HangDuration значение CurrentHangDuration
449 Если (PresentHeartBeat.HangDuration < CurrentPresentDuration)
451   Записывает в PresentHeartBeat.HangDuration значение CurrentPresentDuration
```

<a id="sym-1193748"></a>

## FThreadHeartBeat::HeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 455 · function

```
void FThreadHeartBeat::HeartBeat(bool bReadConfig)
```

AST · строки 455–475

```
457 Ветка препроцессора — #if USE_HANG_DETECTION
459   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
461     Завершает вызов без значения
464   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
465   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
466   Если (bReadConfig && ThreadId == GGameThreadId && GConfig)
468     Вызывает InitSettingsInternal()
470   Объявляет — FHeartBeatInfo& HeartBeatInfo = ThreadHeartBeat.FindOrAdd(ThreadId);
471   Записывает в HeartBeatInfo.LastHeartBeatTime значение Clock.Seconds()
472   Записывает в HeartBeatInfo.HangDuration значение CurrentHangDuration
473   Записывает в HeartBeatInfo.StuckDuration значение CurrentStuckDuration
```

<a id="sym-1193749"></a>

## FThreadHeartBeat::HeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 477 · function

```
void FThreadHeartBeat::HeartBeat()
```

AST · строки 477–494

```
479 Ветка препроцессора — #if USE_HANG_DETECTION
481   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
483     Завершает вызов без значения
486   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
487   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
489   Объявляет — FHeartBeatInfo& HeartBeatInfo = ThreadHeartBeat.FindOrAdd(ThreadId);
490   Записывает в HeartBeatInfo.LastHeartBeatTime значение Clock.Seconds()
491   Записывает в HeartBeatInfo.HangDuration значение CurrentHangDuration
492   Записывает в HeartBeatInfo.StuckDuration значение CurrentStuckDuration
```

<a id="sym-1193750"></a>

## FThreadHeartBeat::PresentFrame

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 496 · function

```
void FThreadHeartBeat::PresentFrame()
```

AST · строки 496–512

```
498 Ветка препроцессора — #if USE_HANG_DETECTION
499   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
500   Записывает в PresentHeartBeat.LastHeartBeatTime значение Clock.Seconds()
501   Записывает в PresentHeartBeat.HangDuration значение CurrentPresentDuration
503   Объявляет — static bool bFirst = true;
504   Если (bFirst)
508     Операция — PresentHeartBeat.SuspendedCount--
509     Записывает в bFirst значение false
```

<a id="sym-1193751"></a>

## FThreadHeartBeat::MonitorFunctionStart

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 514 · function

```
void FThreadHeartBeat::MonitorFunctionStart()
```

AST · строки 514–531

```
516 Ветка препроцессора — #if USE_HANG_DETECTION
518   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
520     Завершает вызов без значения
523   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
524   Объявляет — FScopeLock FunctionHeartBeatLock(&FunctionHeartBeatCritical);
526   Объявляет — FHeartBeatInfo& HeartBeatInfo = FunctionHeartBeat.FindOrAdd(ThreadId);
527   Записывает в HeartBeatInfo.LastHeartBeatTime значение Clock.Seconds()
528   Записывает в HeartBeatInfo.HangDuration значение CurrentHangDuration
529   Записывает в HeartBeatInfo.SuspendedCount значение 0
```

<a id="sym-1193752"></a>

## FThreadHeartBeat::MonitorFunctionEnd

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 533 · function

```
void FThreadHeartBeat::MonitorFunctionEnd()
```

AST · строки 533–554

```
535 Ветка препроцессора — #if USE_HANG_DETECTION
537   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
539     Завершает вызов без значения
541   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
542   Объявляет — FScopeLock FunctionHeartBeatLock(&FunctionHeartBeatCritical);
543   Объявляет — FHeartBeatInfo* HeartBeatInfo = FunctionHeartBeat.Find(ThreadId);
544   Если (HeartBeatInfo != nullptr)
546     Записывает в HeartBeatInfo->SuspendedCount значение 1
548   Иначе
551     Вызывает check(0)
```

<a id="sym-1193753"></a>

## FThreadHeartBeat::IsEnabled

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 557 · function

```
bool FThreadHeartBeat::IsEnabled()
```

AST · строки 557–572

```
559 Объявляет — bool CheckBeats = false;
560 Ветка препроцессора — #if USE_HANG_DETECTION
561   Объявляет — static bool bForceEnabled = FParse::Param(FCommandLine::Get(), TEXT("debughangdetection"));
562   Объявляет — static bool bDisabled = !bForceEnabled && FParse::Param(FCommandLine::Get(), TEXT("nothreadtimeout"));
564   Записывает в CheckBeats значение (ConfigHangDuration > 0.0 || ConfigPresentDuration > 0.0) && bReadyToCheckHeartbeat && !IsEngineExitRequested() && (bForceEnabled || !FPlatformMisc::IsDebuggerPresent()) && !bDisabled && !GlobalSuspendCount.GetValue()
571 Возвращает CheckBeats
```

<a id="sym-1193754"></a>

## FThreadHeartBeat::CheckHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 575 · function

```
uint32 FThreadHeartBeat::CheckHeartBeat(double & OutHangDuration)
```

AST · строки 575–665

```
578 Ветка препроцессора — #if USE_HANG_DETECTION
579   Объявляет — bool CheckBeats = IsEnabled();
581   Если (CheckBeats)
583     Объявляет — const double CurrentTime = Clock.Seconds();
584     Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
586     Если (ConfigHangDuration > 0.0)
588       Объявляет — uint32 LongestStuckThreadId = InvalidThreadId;
589       Объявляет — double LongestStuckThreadStuckTime = 0.0;
594       Перебор — for (TPair<uint32, FHeartBeatInfo>& LastHeartBeat : ThreadHeartBeat)
596         Объявляет — FHeartBeatInfo& HeartBeatInfo = LastHeartBeat.Value;
597         Если (HeartBeatInfo.SuspendedCount == 0)
599           Объявляет — double TimeSinceLastHeartbeat = (CurrentTime - HeartBeatInfo.LastHeartBeatTime);
601           Если (TimeSinceLastHeartbeat > HeartBeatInfo.HangDuration && HeartBeatInfo.LastHeartBeatTime >= HeartBeatInfo.LastHangTime)
603             Записывает в HeartBeatInfo.LastHangTime значение CurrentTime
604             Записывает в OutHangDuration значение HeartBeatInfo.HangDuration
605             Возвращает LastHeartBeat.Key
607           Иначе
607             Если (HeartBeatInfo.LastHeartBeatTime >= HeartBeatInfo.LastStuckTime)
610               Если (TimeSinceLastHeartbeat > HeartBeatInfo.StuckDuration)
613                 Если ((LastStuckThreadId == InvalidThreadId) || (CurrentTime - HeartBeatInfo.LastHeartBeatTime) > LongestStuckThreadStuckTime)
615                   Записывает в LongestStuckThreadId значение LastHeartBeat.Key
616                   Записывает в LongestStuckThreadStuckTime значение CurrentTime - HeartBeatInfo.LastHeartBeatTime
619               Иначе
619                 Если (LastHeartBeat.Key == LastStuckThreadId)
622                   Вызывает OnUnstuck.ExecuteIfBound(LastStuckThreadId)
623                   Записывает в LastStuckThreadId значение InvalidThreadId
627         Иначе
627           Если (LastHeartBeat.Key == LastStuckThreadId)
630             Вызывает OnUnstuck.ExecuteIfBound(LastStuckThreadId)
631             Записывает в LastStuckThreadId значение InvalidThreadId
635       Если (LongestStuckThreadId != InvalidThreadId)
638         Если (LastStuckThreadId != LongestStuckThreadId)
640           Вызывает OnUnstuck.ExecuteIfBound(LastStuckThreadId)
644         Записывает в LastStuckThreadId значение LongestStuckThreadId
645         Записывает в ThreadHeartBeat[LastStuckThreadId].LastStuckTime значение CurrentTime
646         Вызывает OnStuck.ExecuteIfBound(LastStuckThreadId)
651     Если (ConfigPresentDuration > 0.0)
653       Если (PresentHeartBeat.SuspendedCount == 0 && (CurrentTime - PresentHeartBeat.LastHeartBeatTime) > PresentHeartBeat.HangDuration)
656         Записывает в PresentHeartBeat.LastHeartBeatTime значение CurrentTime
657         Записывает в OutHangDuration значение PresentHeartBeat.HangDuration
658         Возвращает PresentThreadId
664 Возвращает InvalidThreadId
```

<a id="sym-1193755"></a>

## FThreadHeartBeat::CheckFunctionHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 667 · function

```
uint32 FThreadHeartBeat::CheckFunctionHeartBeat(double & OutHangDuration)
```

AST · строки 667–696

```
670 Ветка препроцессора — #if USE_HANG_DETECTION
671   Объявляет — bool CheckBeats = IsEnabled();
673   Если (CheckBeats)
675     Объявляет — const double CurrentTime = Clock.Seconds();
676     Объявляет — FScopeLock HeartBeatLock(&FunctionHeartBeatCritical);
677     Если (ConfigHangDuration > 0.0)
682       Перебор — for (TPair<uint32, FHeartBeatInfo>& LastHeartBeat : FunctionHeartBeat)
684         Объявляет — FHeartBeatInfo& HeartBeatInfo = LastHeartBeat.Value;
685         Если (HeartBeatInfo.SuspendedCount == 0 && (CurrentTime - HeartBeatInfo.LastHeartBeatTime) > HeartBeatInfo.HangDuration && HeartBeatInfo.LastHeartBeatTime >= HeartBeatInfo.LastHangTime)
687           Записывает в HeartBeatInfo.LastHangTime значение CurrentTime
688           Записывает в OutHangDuration значение HeartBeatInfo.HangDuration
689           Возвращает LastHeartBeat.Key
695 Возвращает InvalidThreadId
```

<a id="sym-1193756"></a>

## FThreadHeartBeat::MonitorCheckpointStart

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 698 · function

```
void FThreadHeartBeat::MonitorCheckpointStart(FName EndCheckpoint,double TimeToReachCheckpoint)
```

AST · строки 698–718

```
700 Ветка препроцессора — #if USE_HANG_DETECTION
702   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
704     Завершает вызов без значения
707   Объявляет — FScopeLock CheckpointHeartBeatLock(&CheckpointHeartBeatCritical);
709   Если (CheckpointHeartBeat.Find(EndCheckpoint) == nullptr)
711     Объявляет — FHeartBeatInfo& HeartBeatInfo = CheckpointHeartBeat.Add(EndCheckpoint);
712     Записывает в HeartBeatInfo.LastHeartBeatTime значение Clock.Seconds()
713     Записывает в HeartBeatInfo.HangDuration значение TimeToReachCheckpoint
714     Записывает в HeartBeatInfo.HeartBeatName значение EndCheckpoint
715     Записывает в HeartBeatInfo.SuspendedCount значение CheckpointSuspendCount
```

<a id="sym-1193757"></a>

## FThreadHeartBeat::MonitorCheckpointEnd

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 720 · function

```
void FThreadHeartBeat::MonitorCheckpointEnd(FName Checkpoint)
```

AST · строки 720–731

```
722 Ветка препроцессора — #if USE_HANG_DETECTION
724   Если (FPlatformMisc::AllowThreadHeartBeat() == false)
726     Завершает вызов без значения
728   Объявляет — FScopeLock CheckpointHeartBeatLock(&CheckpointHeartBeatCritical);
729   Вызывает CheckpointHeartBeat.Remove(Checkpoint)
```

<a id="sym-1193758"></a>

## FThreadHeartBeat::CheckCheckpointHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 733 · function

```
uint32 FThreadHeartBeat::CheckCheckpointHeartBeat(double & OutHangDuration)
```

AST · строки 733–772

```
736 Ветка препроцессора — #if USE_HANG_DETECTION
737   Объявляет — static bool bCheckpointDisabled = FParse::Param(FCommandLine::Get(), TEXT("nocheckpointhangdetector"));
738   Объявляет — bool CheckBeats = IsEnabled() && !bCheckpointDisabled;
740   Если (CheckBeats)
742     Объявляет — const double CurrentTime = Clock.Seconds();
743     Объявляет — FScopeLock HeartBeatLock(&CheckpointHeartBeatCritical);
744     Если (ConfigHangDuration > 0.0)
749       Перебор — for (TPair<FName, FHeartBeatInfo>& LastHeartBeat : CheckpointHeartBeat)
751         Объявляет — FHeartBeatInfo& HeartBeatInfo = LastHeartBeat.Value;
752         Если (HeartBeatInfo.SuspendedCount == 0 && (CurrentTime - HeartBeatInfo.LastHeartBeatTime > HeartBeatInfo.HangDuration && HeartBeatInfo.LastHeartBeatTime >= HeartBeatInfo.LastHangTime))
754           Если (HeartBeatInfo.HangDuration > 0.0)
756             Вызывает UE_LOGF(LogCore, Warning, "Failed to reach checkpoint: '%ls' within alotted time of %.2f. Triggering hang detector.", *HeartBeatInfo.HeartBeatName.ToString(), HeartBeatInfo.HangDuration)
758             Записывает в HeartBeatInfo.LastHangTime значение CurrentTime
759             Записывает в OutHangDuration значение HeartBeatInfo.HangDuration
760             Записывает в LastHungThreadId значение FPlatformTLS::GetCurrentThreadId()
762             Записывает в *((uint32*)3) значение 0xe0000001
764             Возвращает 0
771 Возвращает InvalidThreadId
```

<a id="sym-1193759"></a>

## FThreadHeartBeat::KillHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 774 · function

```
void FThreadHeartBeat::KillHeartBeat()
```

AST · строки 774–781

```
776 Ветка препроцессора — #if USE_HANG_DETECTION
777   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
778   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
779   Вызывает ThreadHeartBeat.Remove(ThreadId)
```

<a id="sym-1193760"></a>

## FThreadHeartBeat::SuspendHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 783 · function

```
void FThreadHeartBeat::SuspendHeartBeat(bool bAllThreads)
```

AST · строки 783–820

```
785 Ветка препроцессора — #if USE_HANG_DETECTION
787   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
788   Если (bAllThreads)
790     Вызывает GlobalSuspendCount.Increment()
792   Иначе
794     Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
795     Объявляет — FHeartBeatInfo* HeartBeatInfo = ThreadHeartBeat.Find(ThreadId);
796     Если (HeartBeatInfo)
798       Вызывает HeartBeatInfo->Suspend()
803   Операция — PresentHeartBeat.SuspendedCount++
808   Если (!bAllThreads)
810     Объявляет — FScopeLock HeartBeatLock(&CheckpointHeartBeatCritical);
811     Вызывает check(CheckpointSuspendCount >= 0)
812     Операция — ++CheckpointSuspendCount
813     Перебор — for (TPair<FName, FHeartBeatInfo>& HeartBeatEntry : CheckpointHeartBeat)
815       Вызывает HeartBeatEntry.Value.Suspend()
```

<a id="sym-1193761"></a>

## FThreadHeartBeat::ResumeHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 823 · function

```
void FThreadHeartBeat::ResumeHeartBeat(bool bAllThreads)
```

AST · строки 823–887

```
825 Ветка препроцессора — #if USE_HANG_DETECTION
826   Объявляет — bool bLastThreadResumed = false;
828   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
830   Объявляет — const double CurrentTime = Clock.Seconds();
831   Если (bAllThreads)
833     Если (GlobalSuspendCount.GetValue() == 0)
836       Завершает вызов без значения
839     Если (GlobalSuspendCount.Decrement() == 0)
841       Записывает в bLastThreadResumed значение true
842       Перебор — for (TPair<uint32, FHeartBeatInfo>& HeartBeatEntry : ThreadHeartBeat)
844         Записывает в HeartBeatEntry.Value.LastHeartBeatTime значение CurrentTime
848   Иначе
850     Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
851     Объявляет — FHeartBeatInfo* HeartBeatInfo = ThreadHeartBeat.Find(ThreadId);
852     Если (HeartBeatInfo)
854       Вызывает HeartBeatInfo->Resume(CurrentTime)
858   Операция — PresentHeartBeat.SuspendedCount--
859   Записывает в PresentHeartBeat.LastHeartBeatTime значение Clock.Seconds()
864   Объявляет — const double CurrentTime = Clock.Seconds();
865   Объявляет — FScopeLock HeartBeatLock(&CheckpointHeartBeatCritical);
866   Если (bAllThreads)
868     Если (bLastThreadResumed)
870       Перебор — for (TPair<FName, FHeartBeatInfo>& HeartBeatEntry : CheckpointHeartBeat)
872         Записывает в HeartBeatEntry.Value.LastHeartBeatTime значение CurrentTime
876   Иначе
878     Вызывает check(CheckpointSuspendCount > 0)
879     Операция — CheckpointSuspendCount--
880     Перебор — for (TPair<FName, FHeartBeatInfo>& HeartBeatEntry : CheckpointHeartBeat)
882       Вызывает HeartBeatEntry.Value.Resume(CurrentTime)
```

<a id="sym-1193762"></a>

## FThreadHeartBeat::IsBeating

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 889 · function

```
bool FThreadHeartBeat::IsBeating()
```

AST · строки 889–902

```
891 Если (GlobalSuspendCount.GetValue() == 0)
893   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
894   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
895   Объявляет — FHeartBeatInfo* HeartBeatInfo = ThreadHeartBeat.Find(ThreadId);
896   Если (HeartBeatInfo && HeartBeatInfo->SuspendedCount == 0)
898     Возвращает true
901 Возвращает false
```

<a id="sym-1193763"></a>

## FThreadHeartBeat::SetDurationMultiplier

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 904 · function

```
void FThreadHeartBeat::SetDurationMultiplier(double NewMultiplier)
```

AST · строки 904–922

```
906 Вызывает check(IsInGameThread())
908 Ветка препроцессора — #if USE_HANG_DETECTION
909   Если (NewMultiplier < 1.0)
911     Вызывает UE_LOGF(LogCore, Warning, "Cannot set the hang duration multiplier to less than 1.0. Specified value was %.4fs.", NewMultiplier)
912     Записывает в NewMultiplier значение 1.0
915   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
917   Записывает в HangDurationMultiplier значение NewMultiplier
918   Вызывает InitSettingsInternal()
920   Вызывает UE_LOGF(LogCore, Display, "Setting hang detector multiplier to %.4fs. New hang duration: %.4fs. New present duration: %.4fs.", NewMultiplier, CurrentHangDuration, CurrentPresentDuration)
```

<a id="sym-1193764"></a>

## FGameThreadHitchHeartBeatThreaded::FGameThreadHitchHeartBeatThreaded

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 924 · function

```
FGameThreadHitchHeartBeatThreaded::FGameThreadHitchHeartBeatThreaded()
```

AST · строки 924–938

```
925 Инициализирует — : Thread(nullptr) #if USE_HITCH_DETECTION , bWalkStackOnHitch(false) , FirstStartTime(0.0) , FrameStartTime(0.0) , SuspendedCount(0) #endif , Clock(HitchDetectorClock_MaxTimeStep_MS / 1000.0)
935 Ветка препроцессора — #if USE_HITCH_DETECTION
936   Вызывает InitSettingsInternal()
```

<a id="sym-1193765"></a>

## FGameThreadHitchHeartBeatThreaded::~FGameThreadHitchHeartBeatThreaded

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 940 · function

```
FGameThreadHitchHeartBeatThreaded::~FGameThreadHitchHeartBeatThreaded()
```

AST · строки 940–947

```
942 Если (Thread)
944   Операция — delete Thread
945   Записывает в Thread значение nullptr
```

<a id="sym-1193766"></a>

## FGameThreadHitchHeartBeatThreaded::Get

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 951 · function

```
FGameThreadHitchHeartBeatThreaded & FGameThreadHitchHeartBeatThreaded::Get()
```

Границы Ctags · строки 951–977

```
953 Операция — struct FInitHelper { FGameThreadHitchHeartBeatThreaded* Instance; FInitHelper() { check(!Singleton); Instance = new FGameThreadHitchHeartBeatThreaded(); Singleton = Instance; } ~FInitHelper() { Singleton = nullptr; delete Instance; Instance = nullptr; } }
975 Объявляет — static FInitHelper Helper;
976 Возвращает *Helper.Instance
```

<a id="sym-1193767"></a>

## FGameThreadHitchHeartBeatThreaded::Get::FInitHelper::FInitHelper

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 957 · function

```
FGameThreadHitchHeartBeatThreaded::Get::FInitHelper::FInitHelper()
```

AST · строки 957–962

```
959 Вызывает check(!Singleton)
960 Записывает в Instance значение new FGameThreadHitchHeartBeatThreaded()
961 Записывает в Singleton значение Instance
```

<a id="sym-1193768"></a>

## FGameThreadHitchHeartBeatThreaded::Get::FInitHelper::~FInitHelper

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 964 · function

```
FGameThreadHitchHeartBeatThreaded::Get::FInitHelper::~FInitHelper()
```

AST · строки 964–970

```
966 Записывает в Singleton значение nullptr
968 Операция — delete Instance
969 Записывает в Instance значение nullptr
```

<a id="sym-1193769"></a>

## FGameThreadHitchHeartBeatThreaded::GetNoInit

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 979 · function

```
FGameThreadHitchHeartBeatThreaded * FGameThreadHitchHeartBeatThreaded::GetNoInit()
```

AST · строки 979–982

```
981 Возвращает Singleton
```

<a id="sym-1193770"></a>

## FGameThreadHitchHeartBeatThreaded::Init

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 985 · function

```
bool FGameThreadHitchHeartBeatThreaded::Init()
```

AST · строки 985–989

```
987 Вызывает StopTaskCounter.Reset()
988 Возвращает true
```

<a id="sym-1193771"></a>

## FGameThreadHitchHeartBeatThreaded::InitSettings

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 991 · function

```
void FGameThreadHitchHeartBeatThreaded::InitSettings()
```

AST · строки 991–997

```
993 Ветка препроцессора — #if USE_HITCH_DETECTION
994   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
995   Вызывает InitSettingsInternal()
```

<a id="sym-1193772"></a>

## FGameThreadHitchHeartBeatThreaded::InitSettingsInternal

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 999 · function

```
void FGameThreadHitchHeartBeatThreaded::InitSettingsInternal()
```

AST · строки 999–1080

```
1001 Ветка препроцессора — #if USE_HITCH_DETECTION
1002   Объявляет — static bool bFirst = true;
1003   Объявляет — static bool bHasCmdLine = false;
1004   Объявляет — static float CmdLine_HangDuration = 0.0f;
1005   Объявляет — static bool CmdLine_StackWalk = false;
1007   Объявляет — float OldHangDuration = HangDuration;
1009   Если (bFirst)
1011     Записывает в bHasCmdLine значение FParse::Value(FCommandLine::Get(), TEXT("hitchdetection="), CmdLine_HangDuration)
1012     Записывает в CmdLine_StackWalk значение FParse::Param(FCommandLine::Get(), TEXT("hitchdetectionstackwalk"))
1015     Записывает в bStartSuspended значение false
1016     Если (GConfig)
1018       Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("GameThreadHeartBeatStartSuspended"), bStartSuspended, GEngineIni)
1020     Если (FParse::Param(FCommandLine::Get(), TEXT("hitchdetectionstartsuspended")))
1022       Записывает в bStartSuspended значение true
1024     Иначе
1024       Если (FParse::Param(FCommandLine::Get(), TEXT("hitchdetectionstartrunning")))
1026         Записывает в bStartSuspended значение false
1028     Если (bStartSuspended)
1030       Вызывает UE_LOGF(LogCore, Display, "Starting with HitchHeartbeat suspended")
1031       Записывает в SuspendedCount значение 1
1033     Записывает в bFirst значение false
1036   Если (bHasCmdLine)
1039     Записывает в HangDuration значение CmdLine_HangDuration
1040     Записывает в bWalkStackOnHitch значение CmdLine_StackWalk
1042   Иначе
1044     Объявляет — static float Config_Duration = -1.0f;
1045     Объявляет — static bool Config_StackWalk = false;
1048     Объявляет — bool bReadFromConfig = false;
1049     Если (GConfig)
1051       Объявляет — static bool bDidReadDurationsetting = GConfig->GetFloat(TEXT("Core.System"), TEXT("GameThreadHeartBeatHitchDuration"), Config_Duration, GEngineIni);
1052       Объявляет — static bool bDidReadStackwalkSetting = GConfig->GetBool(TEXT("Core.System"), TEXT("GameThreadHeartBeatStackWalk"), Config_StackWalk, GEngineIni);
1053       Записывает в bReadFromConfig значение bDidReadDurationsetting || bDidReadStackwalkSetting
1056     Если (bReadFromConfig)
1058       Записывает в HangDuration значение Config_Duration
1059       Записывает в bWalkStackOnHitch значение Config_StackWalk
1061     Иначе
1064       Записывает в HangDuration значение -1.0f
1065       Записывает в bWalkStackOnHitch значение false
1069   Если (OldHangDuration != HangDuration)
1071     Вызывает UE_LOGF(LogCore, Display, "Hitch detector threshold: %dms", int32(HangDuration * 1000.0f))
1075   Если (Thread == nullptr && (FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::SupportsMultithreadingPostFork()) && HangDuration > 0)
1077     Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, TEXT("FGameThreadHitchHeartBeatThreaded"), 0, TPri_AboveNormal)
```

<a id="sym-1193773"></a>

## FGameThreadHitchHeartBeatThreaded::Run

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1082 · function

```
uint32 FGameThreadHitchHeartBeatThreaded::Run()
```

AST · строки 1082–1176

```
1084 Ветка препроцессора — #if USE_HITCH_DETECTION
1085   Ветка препроцессора — #if WALK_STACK_ON_HITCH_DETECTED
1086     Если (bWalkStackOnHitch)
1090       Ветка препроцессора — #if LOOKUP_SYMBOLS_IN_HITCH_STACK_WALK
1091         Вызывает FPlatformStackWalk::ThreadStackWalkAndDump(StackTrace, StackTraceSize, 0, GGameThreadId)
1092         Ветка препроцессора — #else
1093           Вызывает FPlatformStackWalk::CaptureThreadStackBackTrace(GGameThreadId, StackTrace, MaxStackDepth)
1098   Цикл с условием — while (StopTaskCounter.GetValue() == 0 && !IsEngineExitRequested())
1100     Если (!IsEngineExitRequested() && !GHitchDetected && UE_LOG_ACTIVE(LogCore, Error))
1102       Объявляет — double LocalFrameStartTime;
1103       Объявляет — float LocalHangDuration;
1105       Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
1106       Записывает в LocalFrameStartTime значение FrameStartTime
1107       Записывает в LocalHangDuration значение HangDuration
1109       Если (LocalFrameStartTime > 0.0 && LocalHangDuration > 0.0f && SuspendedCount == 0)
1111         Объявляет — const double CurrentTime = Clock.Seconds();
1112         Если (float(CurrentTime - LocalFrameStartTime) > LocalHangDuration)
1114           Если (StopTaskCounter.GetValue() == 0)
1116             Записывает в GHitchDetected значение true
1117             Вызывает UE_LOGF(LogCore, Error, "Hitch detected on gamethread (frame hasn't finished for %8.2fms):", float(CurrentTime - LocalFrameStartTime) * 1000.0f)
1118             Вызывает CSV_EVENT_GLOBAL(TEXT("HitchDetector"))
1120             Ветка препроцессора — #if WALK_STACK_ON_HITCH_DETECTED
1121               Если (bWalkStackOnHitch)
1123                 Объявляет — double StartTime = FPlatformTime::Seconds();
1125                 Ветка препроцессора — #if LOOKUP_SYMBOLS_IN_HITCH_STACK_WALK
1127                   Записывает в StackTrace[0] значение 0
1128                   Вызывает FPlatformStackWalk::ThreadStackWalkAndDump(StackTrace, StackTraceSize, 0, GGameThreadId)
1129                   Объявляет — FString StackTraceText(StackTrace);
1130                   Объявляет — TArray<FString> StackLines;
1131                   Вызывает StackTraceText.ParseIntoArrayLines(StackLines)
1133                   Вызывает UE_LOGF(LogCore, Error, "------Stack start")
1134                   Перебор — for (FString& StackLine : StackLines)
1136                     Вызывает UE_LOGF(LogCore, Error, "  %ls", *StackLine)
1138                   Вызывает UE_LOGF(LogCore, Error, "------Stack end")
1140                   Ветка препроцессора — #else // LOOKUP_SYMBOLS_IN_HITCH_STACK_WALK == 0
1143                     Объявляет — uint32 Depth = FPlatformStackWalk::CaptureThreadStackBackTrace(GGameThreadId, StackTrace, MaxStackDepth);
1145                     Вызывает UE_LOGF(LogCore, Error, "------Stack start")
1146                     Цикл — for (uint32 Index = 0; Index < Depth; ++Index)
1148                       Вызывает UE_LOGF(LogCore, Error, "  0x%016llx", StackTrace[Index])
1150                     Вызывает UE_LOGF(LogCore, Error, "------Stack end")
1155                 Объявляет — double EndTime = FPlatformTime::Seconds();
1156                 Объявляет — double Duration = EndTime - StartTime;
1157                 Вызывает UE_LOGF(LogCore, Error, " ## Stack tracing took %f seconds.", Duration)
1161             Вызывает Clock.Tick()
1162             Вызывает UE_LOGF(LogCore, Error, "Leaving hitch detector (+%8.2fms)", float(Clock.Seconds() - LocalFrameStartTime) * 1000.0f)
1167     Если (StopTaskCounter.GetValue() == 0 && !IsEngineExitRequested())
1169       Вызывает FPlatformProcess::SleepNoStats(0.008f)
1172     Вызывает Clock.Tick()
1175 Возвращает 0
```

<a id="sym-1193774"></a>

## FGameThreadHitchHeartBeatThreaded::Stop

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1178 · function

```
void FGameThreadHitchHeartBeatThreaded::Stop()
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1178–1181

```
1180 Вызывает StopTaskCounter.Increment()
```

<a id="sym-1193775"></a>

## FGameThreadHitchHeartBeatThreaded::FrameStart

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1183 · function

```
void FGameThreadHitchHeartBeatThreaded::FrameStart(bool bSkipThisFrame)
```

AST · строки 1183–1204

```
1185 Ветка препроцессора — #if USE_HITCH_DETECTION
1186   Вызывает check(IsInGameThread())
1187   Объявляет — FScopeLock HeartBeatLock(&HeartBeatCritical);
1189   Если (!bSkipThisFrame)
1191     Вызывает InitSettingsInternal()
1193   Объявляет — double Now = Clock.Seconds();
1194   Если (FirstStartTime == 0.0)
1196     Записывает в FirstStartTime значение Now
1200   Записывает в FrameStartTime значение bSkipThisFrame ? 0.0 : Now
1202   Записывает в GHitchDetected значение false
```

<a id="sym-1193776"></a>

## FGameThreadHitchHeartBeatThreaded::SuspendHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1206 · function

```
void FGameThreadHitchHeartBeatThreaded::SuspendHeartBeat()
```

AST с фрагментами · строки 1206–1222

```
1208 Ветка препроцессора — #if USE_HITCH_DETECTION
1209   Если (!IsInGameThread())
1210     Завершает вызов без значения
1212   Операция — UE_AUTORTFM_OPEN { FPlatformAtomics::InterlockedIncrement(&SuspendedCount)
1215   Вызывает UE_LOGF(LogCore, Log, "HitchHeartBeat Suspend called (count %d) - State: %ls", SuspendedCount, SuspendedCount == 0 ? TEXT("Running") : TEXT("Suspended"))
1216   Фрагмент с неоднозначным синтаксисом — }
1216   Операция — ;
1217   Вложенное определение — UE_AUTORTFM_ONABORT(this)
1220   Операция — ;
```

<a id="sym-1193777"></a>

## FGameThreadHitchHeartBeatThreaded::ResumeHeartBeat

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1224 · function

```
void FGameThreadHitchHeartBeatThreaded::ResumeHeartBeat()
```

AST · строки 1224–1248

```
1226 Ветка препроцессора — #if USE_HITCH_DETECTION
1227   Если (!IsInGameThread())
1228     Завершает вызов без значения
1231   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
1246   Операция — ;
```

<a id="sym-1193778"></a>

## FGameThreadHitchHeartBeatThreaded::IsStartedSuspended

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1250 · function

```
bool FGameThreadHitchHeartBeatThreaded::IsStartedSuspended()
```

AST · строки 1250–1257

```
1252 Ветка препроцессора — #if USE_HITCH_DETECTION
1253   Возвращает bStartSuspended
1254   Ветка препроцессора — #else
1255     Возвращает true
```

<a id="sym-1193779"></a>

## FGameThreadHitchHeartBeatThreaded::GetFrameStartTime

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1259 · function

```
double FGameThreadHitchHeartBeatThreaded::GetFrameStartTime()
```

AST · строки 1259–1266

```
1261 Ветка препроцессора — #if USE_HITCH_DETECTION
1262   Возвращает FrameStartTime
1263   Ветка препроцессора — #else
1264     Возвращает 0.0
```

<a id="sym-1193780"></a>

## FGameThreadHitchHeartBeatThreaded::GetCurrentTime

Source/Runtime/Core/Private/HAL/ThreadHeartBeat.cpp, строка 1268 · function

```
double FGameThreadHitchHeartBeatThreaded::GetCurrentTime()
```

Возвращает результат Clock.Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Clock.Seconds()
```

<a id="sym-1193781"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_EventWaitWithId)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193782"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_EventTriggerWithId)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1193783"></a>

## FTaskTagScope::GetStaticThreadId

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 59 · function

```
int32 FTaskTagScope::GetStaticThreadId()
```

AST · строки 59–63

```
61 Объявляет — static int32 ThreadID = FPlatformTLS::GetCurrentThreadId();
62 Возвращает ThreadID
```

<a id="sym-1193784"></a>

## FTaskTagScope::SwapTag

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 68 · function

```
ETaskTag FTaskTagScope::SwapTag(ETaskTag Tag)
```

AST · строки 68–73

```
70 Объявляет — ETaskTag ReturnValue = ActiveTaskTag;
71 Записывает в ActiveTaskTag значение Tag
72 Возвращает ReturnValue
```

<a id="sym-1193785"></a>

## FTaskTagScope::SetTagNone

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 75 · function

```
void FTaskTagScope::SetTagNone()
```

Выполняет присваивание ActiveTaskTag из ETaskTag::ENone. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в ActiveTaskTag значение ETaskTag::ENone
```

<a id="sym-1193786"></a>

## FTaskTagScope::SetTagStaticInit

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 80 · function

```
void FTaskTagScope::SetTagStaticInit()
```

Выполняет присваивание ActiveTaskTag из ETaskTag::EStaticInit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ActiveTaskTag значение ETaskTag::EStaticInit
```

<a id="sym-1193787"></a>

## FTaskTagScope::FTaskTagScope

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 85 · function

```
FTaskTagScope::FTaskTagScope(ETaskTag InTag)
```

AST с фрагментами · строки 85–150

```
85 Инициализирует — : Tag(InTag)
87 Вызывает checkf(Tag != ETaskTag::ENone, TEXT("None cannot be used as a Tag"))
88 Вызывает checkf(Tag != ETaskTag::EParallelThread, TEXT("Parallel cannot be used on it's own"))
90 Записывает в TagOnlyIfNone значение true
91 Если (ActiveTaskTag == ETaskTag::EStaticInit)
95   Вызывает GetStaticThreadId()
98   Записывает в TagOnlyIfNone значение Tag != ETaskTag::EGameThread
100   Вызывает checkf(Tag == ETaskTag::EGameThread, TEXT("The Gamethread can only be tagged on the inital thread of the application"))
101   Ветка препроцессора — #if !IS_RUNNING_GAMETHREAD_ON_EXTERNAL_THREAD
102     Ветка препроцессора — # if PLATFORM_WINDOWS && DO_CHECK
110       Объявляет — static bool bRenderDocDetected = (::GetModuleHandleW(L"renderdoc.dll") != nullptr);
111       Если (!bRenderDocDetected)
111         Операция — 
114     Вызывает ensureMsgf(IsRunningDuringStaticInit(), TEXT("Static initialization should have happened on the same thread as the main thread"))
119 Если (!EnumHasAllFlags(Tag, ETaskTag::EParallelThread))
121   Объявляет — ETaskTag NamedThreadBits = (Tag & ETaskTag::ENamedThreadBits);
122   Операция — static_assert(sizeof(ETaskTag) == sizeof(int32), "EnumSize must match interlockedOr");
123   Объявляет — ETaskTag OldTag = ETaskTag(ActiveNamedThreads.fetch_or(int32(NamedThreadBits)));
124   Объявляет — bool IsOK = (OldTag & NamedThreadBits) == ETaskTag::ENone;
125   Если (!IsOK)
128     Вызывает ActiveNamedThreads.store(int32(ETaskTag::ENone))
130   Вызывает checkf(IsOK || IsEngineExitRequested(), TEXT("Only Scopes tagged with ETaskTag::EParallelThread can be tagged multiple times. ActiveNamedThreads(%x) cannot be tagged multiple times in the same callstack with the current Tag(%x)"), int32{EnumToUnderlyingType(OldTag)}, int32{EnumToUnderlyingType(Tag)})
133 Записывает в ParentTag значение ActiveTaskTag
134 Если (!TagOnlyIfNone || ActiveTaskTag == ETaskTag::ENone || ActiveTaskTag == ETaskTag::EWorkerThread)
136   Записывает в ActiveTaskTag значение Tag
138 Иначе
138   Если (TagOnlyIfNone && ActiveTaskTag != Tag)
140     Если (EnumHasAllFlags(Tag, ETaskTag::EParallelRenderingThread))
142       Вызывает checkf(IsInRenderingThread(), TEXT("ETaskTag::EParallelRenderingThread can only be retagged if they are in a parallel for on the RenderingThread or not tagged check the ActiveNamedThreads(%x)"), int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
145     Если (EnumHasAllFlags(Tag, ETaskTag::EParallelGameThread))
147       Вызывает checkf(IsInGameThread(), TEXT("ETaskTag::EParallelGameThread can only be retagged if they are in a parallel for on the GameThread or not tagged check the ActiveNamedThreads(%x)"), int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
```

<a id="sym-1193788"></a>

## FTaskTagScope::~FTaskTagScope

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 152 · function

```
FTaskTagScope::~FTaskTagScope()
```

AST · строки 152–173

```
154 Вызывает checkf(TagOnlyIfNone || ActiveTaskTag == Tag, TEXT("ActiveTaskTag(%x) corrupted needs to be Tag(%x)"), int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())}, int32{EnumToUnderlyingType(Tag)})
155 Если (!TagOnlyIfNone || ParentTag == ETaskTag::ENone || ParentTag == ETaskTag::EWorkerThread)
157   Записывает в ActiveTaskTag значение ParentTag
160 Если (!EnumHasAllFlags(Tag, ETaskTag::EParallelThread))
162   Объявляет — ETaskTag NamedThreadBits = (Tag & ETaskTag::ENamedThreadBits);
163   Операция — static_assert(sizeof(ETaskTag) == sizeof(int32), "EnumSize must match interlockedAnd");
164   Объявляет — ETaskTag OldTag = ETaskTag(ActiveNamedThreads.fetch_and(int32(~NamedThreadBits)));
165   Вызывает checkf((OldTag & NamedThreadBits) == (NamedThreadBits) || IsEngineExitRequested(), TEXT("Currently active Threads(%x) got corrupted check the ActiveNamedThreads(%x)"), int32{EnumToUnderlyingType(OldTag)}, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
169 Если (Tag == ETaskTag::EGameThread && ActiveTaskTag == ETaskTag::EStaticInit)
171   Записывает в ActiveTaskTag значение ETaskTag::EGameThread
```

<a id="sym-1193789"></a>

## FTaskTagScope::IsCurrentTag

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 175 · function

```
bool FTaskTagScope::IsCurrentTag(ETaskTag InTag)
```

Результат определяет оператор == для левого операнда ActiveTaskTag и правого операнда InTag.

AST · строки 175–178

```
177 Возвращает ActiveTaskTag == InTag
```

<a id="sym-1193790"></a>

## FTaskTagScope::GetCurrentTag

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 180 · function

```
ETaskTag FTaskTagScope::GetCurrentTag()
```

AST · строки 180–183

```
182 Возвращает ActiveTaskTag
```

<a id="sym-1193791"></a>

## FTaskTagScope::IsRunningDuringStaticInit

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 185 · function

```
bool FTaskTagScope::IsRunningDuringStaticInit()
```

AST · строки 185–188

```
187 Возвращает ActiveTaskTag == ETaskTag::EStaticInit && GetStaticThreadId() == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1193792"></a>

## IsInGameThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 190 · function

```
bool IsInGameThread()
```

AST с фрагментами · строки 190–210

```
192 Если (GIsGameThreadIdInitialized)
194   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool newValue = FTaskTagScope::IsCurrentTag(ETaskTag::EGameThread) || FTaskTagScope::IsRunningDuringStaticInit();
196   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && !USING_INSTRUMENTATION
197     Если (!UE::Tasks::Private::IsThreadRetractingTask())
199       Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
200       Объявляет — bool oldValue = CurrentThreadId == GGameThreadId;
201       Вызывает ensureMsgf(oldValue == newValue, TEXT("oldValue(%i) newValue(%i) If this check fails make sure that there is a FTaskTagScope(ETaskTag::EGameThread) as deep as possible on the current callstack, you can see the current value in ActiveNamedThreads(%x)"), oldValue, newValue, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
202       Записывает в newValue значение oldValue
205   Возвращает newValue
206   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
209 Возвращает true
```

<a id="sym-1193793"></a>

## IsInParallelGameThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 212 · function

```
bool IsInParallelGameThread()
```

Возвращает результат FTaskTagScope::IsCurrentTag с аргументами ETaskTag::EParallelGameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FTaskTagScope::IsCurrentTag(ETaskTag::EParallelGameThread)
```

<a id="sym-1193794"></a>

## IsInParallelLoadingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 217 · function

```
bool IsInParallelLoadingThread()
```

Возвращает результат FTaskTagScope::IsCurrentTag с аргументами ETaskTag::EParallelLoadingThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FTaskTagScope::IsCurrentTag(ETaskTag::EParallelLoadingThread)
```

<a id="sym-1193795"></a>

## IsInWorkerThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 222 · function

```
bool IsInWorkerThread()
```

AST · строки 222–225

```
224 Возвращает LowLevelTasks::FScheduler::Get().IsWorkerThread()
```

<a id="sym-1193796"></a>

## IsInSlateThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 227 · function

```
bool IsInSlateThread()
```

AST с фрагментами · строки 227–242

```
229 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If this explicitly is a slate thread, not just the main thread running slate bool newValue = FTaskTagScope::IsCurrentTag(ETaskTag::ESlateThread);
232 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && !USING_INSTRUMENTATION
233   Если (!UE::Tasks::Private::IsThreadRetractingTask())
235     Объявляет — bool oldValue = GSlateLoadingThreadId != 0 && FPlatformTLS::GetCurrentThreadId() == GSlateLoadingThreadId;
236     Вызывает ensureMsgf(oldValue == newValue, TEXT("oldValue(%i) newValue(%i) If this check fails make sure that there is a FTaskTagScope(ETaskTag::ESlateThread) as as deep as possible on the current callstack, you can see the current value in ActiveNamedThreads(%x)"), oldValue, newValue, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
237     Записывает в newValue значение oldValue
240 Возвращает newValue
241 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1193797"></a>

## IsAudioThreadRunning

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 251 · function

```
bool IsAudioThreadRunning()
```

AST · строки 251–254

```
253 Возвращает GIsAudioThreadRunning.load(std::memory_order_acquire) && !GIsAudioThreadSuspended.load(std::memory_order_acquire)
```

<a id="sym-1193798"></a>

## IsInAudioThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 256 · function

```
bool IsInAudioThread()
```

AST · строки 256–259

```
258 Возвращает (GIsAudioThreadRunning.load(std::memory_order_acquire) && !GIsAudioThreadSuspended.load(std::memory_order_acquire)) ? GAudioPipe.IsInContext() : IsInGameThread()
```

<a id="sym-1193799"></a>

## IsInActualRenderingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 261 · function

```
bool IsInActualRenderingThread()
```

AST с фрагментами · строки 261–274

```
263 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool newValue = FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread);
265 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
267   Объявляет — bool oldValue = FPlatformTLS::GetCurrentThreadId() == GRenderThreadId;
268   Вызывает ensureMsgf(oldValue == newValue, TEXT("oldValue(%i) newValue(%i) If this check fails make sure that there is a FTaskTagScope(ETaskTag::ERenderingThread) as deep as possible on the current callstack, you can see the current value in ActiveNamedThreads(%x)"), oldValue, newValue, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
269   Записывает в newValue значение oldValue
272 Возвращает newValue
273 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1193800"></a>

## IsInRenderingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 276 · function

```
bool IsInRenderingThread()
```

AST с фрагментами · строки 276–294

```
278 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool newValue = (GRenderThreadId == 0) ? FTaskTagScope::IsCurrentTag(ETaskTag::EGameThread) || FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread) || FTaskTagScope::IsRunningDuringStaticInit() : FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread);
283 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && !USING_INSTRUMENTATION
284   Если (!UE::Tasks::Private::IsThreadRetractingTask())
286     Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
287     Объявляет — bool oldValue = (GRenderThreadId == 0) ? (CurrentThreadId == GGameThreadId) || FTaskTagScope::IsRunningDuringStaticInit() : (CurrentThreadId == GRenderThreadId);
288     Вызывает ensureMsgf(oldValue == newValue, TEXT("oldValue(%i) newValue(%i) If this check fails make sure that there is a FTaskTagScope(ETaskTag::ERenderingThread) as deep as possible on the current callstack, you can see the current value in ActiveNamedThreads(%x)"), oldValue, newValue, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
289     Записывает в newValue значение oldValue
292 Возвращает newValue
293 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1193801"></a>

## IsInAnyRenderingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 296 · function

```
bool IsInAnyRenderingThread()
```

AST · строки 296–302

```
298 Возвращает FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRenderingThread) || FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread) || FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRhiThread) || FTaskTagScope::IsCurrentTag(ETaskTag::ERhiThread)
```

<a id="sym-1193802"></a>

## IsInParallelRenderingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 304 · function

```
bool IsInParallelRenderingThread()
```

AST с фрагментами · строки 304–331

```
306 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool newValue = false;
308 Если (GRenderThreadId == 0)
310   Записывает в newValue значение FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread) || FTaskTagScope::IsCurrentTag(ETaskTag::EGameThread) || FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRenderingThread)
312 Иначе
314   Записывает в newValue значение FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRenderingThread) || FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread) || FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRhiThread) //TODO lots of RHI functions rely on our broken IsInParallelRenderingThread; || FTaskTagScope::IsCurrentTag(ETaskTag::ERhiThread)
320 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && !USING_INSTRUMENTATION
321   Если (!UE::Tasks::Private::IsThreadRetractingTask())
323     Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
324     Объявляет — bool oldValue = (GRenderThreadId == 0) ? true : CurrentThreadId != GGameThreadId;
325     Вызывает ensureMsgf(oldValue == newValue, TEXT("oldValue(%i) newValue(%i) If this check fails make sure that there is a FTaskTagScope(ETaskTag::EParallelRenderingThread) as deep as possible on the current callstack, you can see the current value in ActiveNamedThreads(%x)"), oldValue, newValue, int32{EnumToUnderlyingType(FTaskTagScope::GetCurrentTag())})
326     Записывает в newValue значение oldValue
329 Возвращает newValue
330 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1193803"></a>

## IsRHIThreadRunning

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 337 · function

```
bool IsRHIThreadRunning()
```

AST · строки 337–340

```
339 Возвращает GIsRunningRHIInDedicatedThread_InternalUseOnly
```

<a id="sym-1193804"></a>

## IsInRHIThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 342 · function

```
bool IsInRHIThread()
```

Возвращает результат FTaskTagScope::IsCurrentTag с аргументами ETaskTag::ERhiThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает FTaskTagScope::IsCurrentTag(ETaskTag::ERhiThread)
```

<a id="sym-1193805"></a>

## IsInParallelRHIThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 347 · function

```
bool IsInParallelRHIThread()
```

AST · строки 347–350

```
349 Возвращает (FTaskTagScope::GetCurrentTag() & ETaskTag::ERhiThread) == ETaskTag::ERhiThread
```

<a id="sym-1193806"></a>

## IsInAsyncLoadingThreadCoreInternal

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 355 · function

```
bool IsInAsyncLoadingThreadCoreInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–359

```
358 Возвращает false
```

<a id="sym-1193807"></a>

## IsInActualLoadingThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 362 · function

```
bool IsInActualLoadingThread()
```

AST · строки 362–365

```
364 Возвращает IsInAsyncLoadingThread() && !IsInGameThread()
```

<a id="sym-1193808"></a>

## FFakeThread::FFakeThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 389 · function

```
FFakeThread::FFakeThread()
```

AST · строки 389–397

```
390 Инициализирует — : bIsSuspended(false) , SingleThreadRunnable(nullptr)
393 Записывает в ThreadID значение ThreadIdCounter++
394 Обновляет ThreadID операцией |= с FakeIdReservedBit
396 Вызывает FThreadManager::Get().AddThread(ThreadID, this)
```

<a id="sym-1193809"></a>

## FFakeThread::~FFakeThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 400 · function

```
FFakeThread::~FFakeThread()
```

AST · строки 400–404

```
403 Вызывает FThreadManager::Get().RemoveThread(this)
```

<a id="sym-1193810"></a>

## FFakeThread::Tick

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 407 · function

```
void FFakeThread::Tick()
```

AST · строки 407–413

```
409 Если (SingleThreadRunnable && !bIsSuspended)
411   Вызывает SingleThreadRunnable->Tick()
```

<a id="sym-1193811"></a>

## FFakeThread::SetThreadPriority

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 419 · function

```
void FFakeThread::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 419–422

```
420 Пустое тело функции.
```

<a id="sym-1193812"></a>

## FFakeThread::Suspend

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 424 · function

```
void FFakeThread::Suspend(bool bShouldPause)
```

Выполняет присваивание bIsSuspended из bShouldPause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в bIsSuspended значение bShouldPause
```

<a id="sym-1193813"></a>

## FFakeThread::Kill

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 429 · function

```
bool FFakeThread::Kill(bool bShouldWait)
```

AST · строки 429–433

```
431 Вызывает FThreadManager::Get().RemoveThread(this)
432 Возвращает true
```

<a id="sym-1193814"></a>

## FFakeThread::WaitForCompletion

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 435 · function

```
void FFakeThread::WaitForCompletion()
```

AST · строки 435–438

```
437 Вызывает FThreadManager::Get().RemoveThread(this)
```

<a id="sym-1193815"></a>

## FFakeThread::GetThreadType

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 440 · function

```
FRunnableThread::ThreadType FFakeThread::GetThreadType() const
```

AST · строки 440–443

```
442 Возвращает ThreadType::Fake
```

<a id="sym-1193816"></a>

## FFakeThread::CreateInternal

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 445 · function

```
bool FFakeThread::CreateInternal(FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None)
```

AST · строки 445–462

```
451 Записывает в ThreadName значение InThreadName
452 Записывает в ThreadAffinityMask значение InThreadAffinityMask
454 Записывает в SingleThreadRunnable значение InRunnable->GetSingleThreadInterface()
455 Если (SingleThreadRunnable)
457   Вызывает InRunnable->Init()
459   Записывает в Runnable значение InRunnable
461 Возвращает SingleThreadRunnable != nullptr
```

<a id="sym-1193817"></a>

## FThreadManager::FThreadManager

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 466 · function

```
FThreadManager::FThreadManager()
```

Передаёт управление FCoreDelegates::OnParentPreFork.AddRaw с аргументами this, &FThreadManager::HandleOnParentPreFork. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает FCoreDelegates::OnParentPreFork.AddRaw(this, &FThreadManager::HandleOnParentPreFork)
```

<a id="sym-1193818"></a>

## FThreadManager::~FThreadManager

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 471 · function

```
FThreadManager::~FThreadManager()
```

Передаёт управление FCoreDelegates::OnParentPreFork.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает FCoreDelegates::OnParentPreFork.RemoveAll(this)
```

<a id="sym-1193819"></a>

## FThreadManager::CheckThreadListSafeToContinueIteration

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 476 · function

```
bool FThreadManager::CheckThreadListSafeToContinueIteration()
```

AST · строки 476–485

```
478 Если (bIsThreadListDirty)
480   Вызывает UE_LOGF(LogCore, Error, "FThreadManager::Threads was modified during unsafe iteration. Iteration will be aborted.")
481   Возвращает false
484 Возвращает true
```

<a id="sym-1193820"></a>

## FThreadManager::OnThreadListModified

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 487 · function

```
void FThreadManager::OnThreadListModified()
```

Выполняет присваивание bIsThreadListDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 487–490

```
489 Записывает в bIsThreadListDirty значение true
```

<a id="sym-1193821"></a>

## FThreadManager::AddThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 492 · function

```
void FThreadManager::AddThread(uint32 ThreadId,FRunnableThread * Thread)
```

AST · строки 492–544

```
498 Объявляет — int8 PriRemap[][2] = { { TPri_TimeCritical, 0x10 }, { TPri_Highest, 0x20 }, { TPri_AboveNormal, 0x30 }, { TPri_Normal, 0x40 }, { TPri_SlightlyBelowNormal, 0x50 }, { TPri_BelowNormal, 0x60 }, { TPri_Lowest, 0x70 }, };
507 Операция — static_assert(TPri_Num == UE_ARRAY_COUNT(PriRemap), "Please update PriRemap when adding/removing thread priorities. Many thanks.");
508 Объявляет — int32 SortHint = UE_ARRAY_COUNT(PriRemap);
509 Перебор — for (auto Candidate : PriRemap)
511   Если (Candidate[0] == Thread->GetThreadPriority())
513     Записывает в SortHint значение Candidate[1]
514     Выходит из ближайшего цикла или switch — break;
519 Вызывает UE::Trace::ThreadRegister(*(Thread->GetThreadName()), Thread->GetThreadID(), SortHint)
521 Объявляет — const bool bIsSingleThreadEnvironment = FPlatformProcess::SupportsMultithreading() == false;
523 Если (bIsSingleThreadEnvironment && Thread->GetThreadType() == FRunnableThread::ThreadType::Real)
525   Вызывает checkf((ThreadId & FFakeThread::FakeIdReservedBit) == 0, TEXT("The thread ID  assigned by the kernel clashes with the bit reserved for identifying fake threads. Need to revisit the fake ID assignment algo."))
528 Объявляет — bool bAlreadyInThreadPool = false;
530 Объявляет — const FScopeLock ThreadsLock(&ThreadsCritical);
532 Записывает в bAlreadyInThreadPool значение Threads.Contains(ThreadId)
533 Если (!bAlreadyInThreadPool)
535   Вызывает Threads.Add(ThreadId, Thread)
536   Вызывает OnThreadListModified()
540 Если (!bAlreadyInThreadPool)
542   Вызывает ThreadEvent.Broadcast(ThreadId, Thread, EThreadEventType::Added)
```

<a id="sym-1193822"></a>

## FThreadManager::RemoveThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 546 · function

```
void FThreadManager::RemoveThread(FRunnableThread * Thread)
```

AST · строки 546–565

```
548 Объявляет — TOptional<uint32> RemovedThreadId;
550 Объявляет — FScopeLock ThreadsLock(&ThreadsCritical);
551 Объявляет — const uint32* ThreadId = Threads.FindKey(Thread);
552 Если (ThreadId)
554   Вызывает RemovedThreadId.Emplace(*ThreadId)
556   Вызывает Threads.Remove(*ThreadId)
557   Вызывает OnThreadListModified()
561 Если (RemovedThreadId)
563   Вызывает ThreadEvent.Broadcast(RemovedThreadId.GetValue(), Thread, EThreadEventType::Removed)
```

<a id="sym-1193823"></a>

## FThreadManager::OnThreadEvent

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 567 · function

```
FThreadManager::FThreadEvent & FThreadManager::OnThreadEvent()
```

Границы Ctags · строки 567–570

```
569 Возвращает ThreadEvent
```

<a id="sym-1193824"></a>

## FThreadManager::Tick

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 572 · function

```
void FThreadManager::Tick()
```

AST · строки 572–590

```
574 Объявляет — const bool bIsSingleThreadEnvironment = FPlatformProcess::SupportsMultithreading() == false;
575 Если (bIsSingleThreadEnvironment)
577   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSingleThreadManager_Tick)
579   Вызывает ForEachThread( [] (uint32 ThreadId, FRunnableThread* Thread) { // Only fake and forkable threads are ticked by the ThreadManager if (Thread->GetThreadType() != FRunnableThread::ThreadType::Real) { Thread->Tick(); } } )
```

<a id="sym-1193825"></a>

## FThreadManager::Tick::__anon6a1027800102

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 581 · function

```
FThreadManager::Tick::__anon6a1027800102(uint32 ThreadId, FRunnableThread* Thread)
```

Лямбда AST · строки 581–587

```
580 Захват лямбды — []
583 Если (Thread->GetThreadType() != FRunnableThread::ThreadType::Real)
585   Вызывает Thread->Tick()
```

<a id="sym-1193826"></a>

## FThreadManager::GetThreadNameInternal

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 592 · function

```
const FString & FThreadManager::GetThreadNameInternal(uint32 ThreadId)
```

Границы Ctags · строки 592–602

```
594 Объявляет — static FString NoThreadName;
595 Объявляет — FScopeLock ThreadsLock(&ThreadsCritical);
596 Объявляет — FRunnableThread** Thread = Threads.Find(ThreadId);
597 Если (Thread)
599   Возвращает (*Thread)->GetThreadName()
601 Возвращает NoThreadName
```

<a id="sym-1193827"></a>

## ThreadStackBackTraces_PerformStackWalk

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 605 · function

```
TConstArrayView<uint64> ThreadStackBackTraces_PerformStackWalk(uint32 CurThreadId,uint32 ThreadId,TArrayView<uint64> OutProgramCounters)
```

AST · строки 605–617

```
607 Объявляет — uint32 Depth;
608 Если (CurThreadId != ThreadId)
610   Записывает в Depth значение FPlatformStackWalk::CaptureThreadStackBackTrace(ThreadId, OutProgramCounters.GetData(), OutProgramCounters.Num())
612 Иначе
614   Записывает в Depth значение FPlatformStackWalk::CaptureStackBackTrace(OutProgramCounters.GetData(), OutProgramCounters.Num())
616 Возвращает OutProgramCounters.Left(Depth)
```

<a id="sym-1193828"></a>

## GetAllThreadStackBackTraces_ProcessSingle

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 619 · function

```
void GetAllThreadStackBackTraces_ProcessSingle(uint32 CurThreadId,uint32 ThreadId,const TCHAR * ThreadName,typename FThreadManager::FThreadStackBackTrace & OutStackTrace)
```

AST · строки 619–632

```
625 Записывает в OutStackTrace.ThreadId значение ThreadId
626 Записывает в OutStackTrace.ThreadName значение ThreadName
628 Объявляет — FThreadManager::FThreadStackBackTrace::FProgramCountersArray& PCs = OutStackTrace.ProgramCounters;
629 Вызывает PCs.SetNumZeroed(FThreadManager::FThreadStackBackTrace::ProgramCountersMaxStackSize)
630 Объявляет — const TConstArrayView<uint64> WrittenProgramCounters = ThreadStackBackTraces_PerformStackWalk(CurThreadId, ThreadId, PCs);
631 Вызывает PCs.SetNum(WrittenProgramCounters.Num())
```

<a id="sym-1193829"></a>

## FThreadManager::GetAllThreadStackBackTraces

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 634 · function

```
void FThreadManager::GetAllThreadStackBackTraces(TArray<FThreadStackBackTrace> & StackTraces)
```

AST · строки 634–653

```
636 Объявляет — const uint32 CurThreadId = FPlatformTLS::GetCurrentThreadId();
637 Объявляет — FScopeLock Lock(&ThreadsCritical);
638 Объявляет — const int32 NumThreads = Threads.Num() + 1;
640 Вызывает StackTraces.Empty(NumThreads)
641 Ветка препроцессора — #if PLATFORM_MAC && MAC_SEPARATE_GAME_THREAD
642   Вызывает GetAllThreadStackBackTraces_ProcessSingle(CurThreadId, GMacMainThreadId, TEXT("MacMainThread"), StackTraces.AddDefaulted_GetRef())
644 Вызывает GetAllThreadStackBackTraces_ProcessSingle(CurThreadId, GGameThreadId, TEXT("GameThread"), StackTraces.AddDefaulted_GetRef())
646 Вызывает ForEachThread( [CurThreadId, &StackTraces] (uint32 ThreadId, FRunnableThread* Thread) { const FString& Name = Thread->GetThreadName(); GetAllThreadStackBackTraces_ProcessSingle(CurThreadId, ThreadId, *Name, StackTraces.AddDefaulted_GetRef()); } )
```

<a id="sym-1193830"></a>

## FThreadManager::GetAllThreadStackBackTraces::__anon6a1027800202

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 648 · function

```
FThreadManager::GetAllThreadStackBackTraces::__anon6a1027800202(uint32 ThreadId, FRunnableThread* Thread)
```

Лямбда AST · строки 648–651

```
647 Захват лямбды — [CurThreadId, &StackTraces]
649 Объявляет — const FString& Name = Thread->GetThreadName();
650 Вызывает GetAllThreadStackBackTraces_ProcessSingle(CurThreadId, ThreadId, *Name, StackTraces.AddDefaulted_GetRef())
```

<a id="sym-1193831"></a>

## FThreadManager::ForEachThreadStackBackTrace

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 655 · function

```
void FThreadManager::ForEachThreadStackBackTrace(TFunctionRef<bool (uint32 ThreadId,const TCHAR * ThreadName,const TConstArrayView<uint64> & StackTrace)> Func)
```

AST · строки 655–696

```
657 Объявляет — const uint32 CurThreadId = FPlatformTLS::GetCurrentThreadId();
658 Объявляет — FThreadStackBackTrace::FProgramCountersArray ProgramCounterBuffer;
659 Вызывает ProgramCounterBuffer.SetNumZeroed(FThreadStackBackTrace::ProgramCountersMaxStackSize)
661 Объявляет — FScopeLock Lock(&ThreadsCritical);
662 Записывает в bIsThreadListDirty значение false
664 Ветка препроцессора — #if PLATFORM_MAC && MAC_SEPARATE_GAME_THREAD
666   Объявляет — const TConstArrayView<uint64> ProgramCounterOutputArrayView = ThreadStackBackTraces_PerformStackWalk(CurThreadId, GMacMainThreadId, ProgramCounterBuffer);
667   Объявляет — const bool bContinue = Func(GMacMainThreadId, TEXT("MacMainThread"), ProgramCounterOutputArrayView);
668   Если (!CheckThreadListSafeToContinueIteration() || !bContinue)
670     Завершает вызов без значения
676 Объявляет — const TConstArrayView<uint64> ProgramCounterOutputArrayView = ThreadStackBackTraces_PerformStackWalk(CurThreadId, GGameThreadId, ProgramCounterBuffer);
677 Объявляет — const bool bContinue = Func(GGameThreadId, TEXT("GameThread"), ProgramCounterOutputArrayView);
678 Если (!CheckThreadListSafeToContinueIteration() || !bContinue)
680   Завершает вызов без значения
684 Перебор — for (const TPair<uint32, FRunnableThread*>& Pair : Threads)
686   Объявляет — const uint32 ThreadId = Pair.Key;
687   Объявляет — const FRunnableThread* Thread = Pair.Value;
688   Объявляет — const FString& ThreadName = Thread->GetThreadName();
689   Объявляет — const TConstArrayView<uint64> ProgramCounterOutputArrayView = ThreadStackBackTraces_PerformStackWalk(CurThreadId, ThreadId, ProgramCounterBuffer);
690   Объявляет — const bool bContinue = Func(ThreadId, *ThreadName, ProgramCounterOutputArrayView);
691   Если (!CheckThreadListSafeToContinueIteration() || !bContinue)
693     Завершает вызов без значения
```

<a id="sym-1193832"></a>

## FThreadManager::ForEachThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 699 · function

```
void FThreadManager::ForEachThread(TFunction<void (uint32,FRunnableThread *)> Func)
```

AST · строки 699–709

```
701 Объявляет — FScopeLock Lock(&ThreadsCritical);
703 Объявляет — FThreads ThreadsCopy = Threads;
705 Перебор — for (const TPair<uint32, FRunnableThread*>& Pair : ThreadsCopy)
707   Вызывает Func(Pair.Key, Pair.Value)
```

<a id="sym-1193833"></a>

## FThreadManager::Get

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 711 · function

```
FThreadManager & FThreadManager::Get()
```

Границы Ctags · строки 711–715

```
713 Объявляет — static FThreadManager Singleton;
714 Возвращает Singleton
```

<a id="sym-1193834"></a>

## FThreadManager::GetForkableThreads

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 717 · function

```
TArray<FRunnableThread * > FThreadManager::GetForkableThreads()
```

AST · строки 717–731

```
719 Объявляет — TArray<FRunnableThread*> ForkableThreads;
720 Вызывает ForEachThread( [&ForkableThreads] (uint32 ThreadId, FRunnableThread* Thread) { if (Thread->GetThreadType() == FRunnableThread::ThreadType::Forkable) { ForkableThreads.Add(Thread); } } )
730 Возвращает ForkableThreads
```

<a id="sym-1193835"></a>

## FThreadManager::GetForkableThreads::__anon6a1027800302

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 722 · function

```
FThreadManager::GetForkableThreads::__anon6a1027800302(uint32 ThreadId, FRunnableThread* Thread)
```

Лямбда AST · строки 722–727

```
721 Захват лямбды — [&ForkableThreads]
723 Если (Thread->GetThreadType() == FRunnableThread::ThreadType::Forkable)
725   Вызывает ForkableThreads.Add(Thread)
```

<a id="sym-1193836"></a>

## FThreadManager::HandleOnParentPreFork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 733 · function

```
void FThreadManager::HandleOnParentPreFork()
```

AST · строки 733–741

```
736 Объявляет — TArray<FRunnableThread*> ForkableThreads = GetForkableThreads();
737 Перебор — for (FRunnableThread* ForkableThread : ForkableThreads)
739   Вызывает ForkableThread->OnPreFork()
```

<a id="sym-1193837"></a>

## FEvent::AdvanceStats

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 749 · function

```
void FEvent::AdvanceStats()
```

AST · строки 749–755

```
751 Ветка препроцессора — #if STATS
752   Записывает в EventId значение EventUniqueId++
753   Записывает в EventStartCycles значение 0
```

<a id="sym-1193838"></a>

## FEvent::WaitForStats

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 757 · function

```
void FEvent::WaitForStats()
```

AST · строки 757–768

```
759 Ветка препроцессора — #if STATS
761   Если ( FThreadStats::IsCollectingData() && EventStartCycles.Load(EMemoryOrder::Relaxed) == 0 )
763     Объявляет — const uint64 PacketEventIdAndCycles = ((uint64)EventId << 32) | 0;
764     Вызывает STAT_ADD_CUSTOMMESSAGE_PTR( STAT_EventWaitWithId, PacketEventIdAndCycles )
765     Записывает в EventStartCycles значение FPlatformTime::Cycles()
```

<a id="sym-1193839"></a>

## FEvent::TriggerForStats

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 770 · function

```
void FEvent::TriggerForStats()
```

AST · строки 770–785

```
772 Ветка препроцессора — #if STATS
774   Объявляет — uint32 LocalEventStartCycles = EventStartCycles.Load(EMemoryOrder::Relaxed);
775   Если ( LocalEventStartCycles > 0 && FThreadStats::IsCollectingData() )
777     Объявляет — const uint32 EndCycles = FPlatformTime::Cycles();
778     Объявляет — const int32 DeltaCycles = int32( EndCycles - LocalEventStartCycles );
779     Объявляет — const uint64 PacketEventIdAndCycles = ((uint64)EventId << 32) | DeltaCycles;
780     Вызывает STAT_ADD_CUSTOMMESSAGE_PTR( STAT_EventTriggerWithId, PacketEventIdAndCycles )
782     Вызывает AdvanceStats()
```

<a id="sym-1193840"></a>

## FEvent::ResetForStats

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 787 · function

```
void FEvent::ResetForStats()
```

AST · строки 787–792

```
789 Ветка препроцессора — #if STATS
790   Вызывает AdvanceStats()
```

<a id="sym-1193841"></a>

## FScopedEvent::FScopedEvent

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 794 · function

```
FScopedEvent::FScopedEvent()
```

AST · строки 794–796

```
795 Инициализирует — : Event(TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().GetRawEvent())
796 Пустое тело функции.
```

<a id="sym-1193842"></a>

## FScopedEvent::IsReady

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 798 · function

```
bool FScopedEvent::IsReady()
```

AST · строки 798–807

```
800 Если ( Event && Event->Wait(1) )
802   Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnRawEvent(Event)
803   Записывает в Event значение nullptr
804   Возвращает true
806 Возвращает Event == nullptr
```

<a id="sym-1193843"></a>

## FScopedEvent::~FScopedEvent

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 809 · function

```
FScopedEvent::~FScopedEvent()
```

AST · строки 809–816

```
811 Если (Event)
813   Вызывает Event->Wait()
814   Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnRawEvent(Event)
```

<a id="sym-1193844"></a>

## FEventRef::FEventRef

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 823 · function

```
FEventRef::FEventRef(EEventMode Mode)
```

AST · строки 823–833

```
825 Если (Mode == EEventMode::AutoReset)
827   Записывает в Event значение TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().GetRawEvent()
829 Иначе
831   Записывает в Event значение TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().GetRawEvent()
```

<a id="sym-1193845"></a>

## FEventRef::~FEventRef

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 835 · function

```
FEventRef::~FEventRef()
```

AST · строки 835–845

```
837 Если (Event->IsManualReset())
839   Вызывает TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().ReturnRawEvent(Event)
841 Иначе
843   Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnRawEvent(Event)
```

<a id="sym-1193846"></a>

## __anon6a1027800402

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 856 · function

```
__anon6a1027800402(FEvent* Event)
```

Лямбда AST · строки 856–865

```
855 Захват лямбды — []
857 Если (Event->IsManualReset())
859   Вызывает TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().ReturnRawEvent(Event)
861 Иначе
863   Вызывает TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnRawEvent(Event)
```

<a id="sym-1193847"></a>

## FSharedEventRef::FSharedEventRef

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 851 · function

```
FSharedEventRef::FSharedEventRef(EEventMode Mode)
```

AST · строки 851–867

```
852 Инициализирует — : Ptr(Mode == EEventMode::ManualReset ? TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().GetRawEvent() : TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().GetRawEvent(), [](FEvent* Event) { if (Event->IsManualReset()) { TLazySingleton<TEventPool<EEventMode::ManualReset>>::Get().ReturnRawEvent(Event); } else { TLazySingleton<TEventPool<EEventMode::AutoReset>>::Get().ReturnRawEvent(Event); } })
866 Пустое тело функции.
```

<a id="sym-1193848"></a>

## FRunnableThread::GetTlsSlot

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 875 · function

```
uint32 FRunnableThread::GetTlsSlot()
```

AST · строки 875–881

```
877 Вызывает check( IsInGameThread() )
878 Объявляет — uint32 TlsSlot = FPlatformTLS::AllocTlsSlot();
879 Вызывает check( FPlatformTLS::IsValidTlsSlot( TlsSlot ) )
880 Возвращает TlsSlot
```

<a id="sym-1193849"></a>

## FRunnableThread::FRunnableThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 883 · function

```
FRunnableThread::FRunnableThread()
```

AST · строки 883–890

```
884 Инициализирует — : Runnable(nullptr) , ThreadInitSyncEvent(nullptr) , ThreadAffinityMask(FPlatformAffinity::GetNoAffinityMask()) , ThreadPriority(TPri_Normal) , ThreadID(0)
889 Пустое тело функции.
```

<a id="sym-1193850"></a>

## FRunnableThread::~FRunnableThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 892 · function

```
FRunnableThread::~FRunnableThread()
```

AST · строки 892–898

```
894 Если (!IsEngineExitRequested())
896   Вызывает FThreadManager::Get().RemoveThread(this)
```

<a id="sym-1193851"></a>

## FRunnableThread::Create

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 900 · function

```
FRunnableThread * FRunnableThread::Create(class FRunnable * InRunnable,const TCHAR * ThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags)
```

AST · строки 900–930

```
908 Объявляет — bool bCreateRealThread = FPlatformProcess::SupportsMultithreading();
910 Объявляет — FRunnableThread* NewThread = nullptr;
912 Если (bCreateRealThread)
914   Вызывает check(InRunnable)
916   Записывает в NewThread значение FPlatformProcess::CreateRunnableThread()
918 Иначе
918   Если (InRunnable->GetSingleThreadInterface())
921     Записывает в NewThread значение new FFakeThread()
924 Если (NewThread)
926   Вызывает SetupCreatedThread(NewThread, InRunnable, ThreadName, InStackSize, InThreadPri, InThreadAffinityMask, InCreateFlags)
929 Возвращает NewThread
```

<a id="sym-1193852"></a>

## FRunnableThread::SetupCreatedThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 932 · function

```
void FRunnableThread::SetupCreatedThread(FRunnableThread * & NewThread,class FRunnable * InRunnable,const TCHAR * ThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags)
```

AST · строки 932–948

```
935 Объявляет — bool bIsValid = NewThread->CreateInternal(InRunnable, ThreadName, InStackSize, InThreadPri, InThreadAffinityMask, InCreateFlags);
937 Если ( bIsValid )
939   Вызывает check(NewThread->Runnable)
940   Вызывает NewThread->PostCreate(InThreadPri)
942 Иначе
945   Операция — delete NewThread
946   Записывает в NewThread значение nullptr
```

<a id="sym-1193853"></a>

## FRunnableThread::PostCreate

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 950 · function

```
void FRunnableThread::PostCreate(EThreadPriority InThreadPriority)
```

AST · строки 950–956

```
952 Ветка препроцессора — #if STATS
953   Вызывает AutoRTFM::UnreachableIfClosed("TODO: Can remove this if we mark `FRunnableThread` as `AUTORTFM_DISABLE`!")
954   Вызывает FStartupMessages::Get().AddThreadMetadata( FName( *GetThreadName() ), GetThreadID() )
```

<a id="sym-1193854"></a>

## FRunnableThread::SetTls

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 958 · function

```
void FRunnableThread::SetTls()
```

AST · строки 958–965

```
961 Вызывает check( ThreadID == FPlatformTLS::GetCurrentThreadId() )
962 Вызывает check( FPlatformTLS::IsValidTlsSlot(RunnableTlsSlot) )
963 Вызывает FPlatformTLS::SetTlsValue( RunnableTlsSlot, this )
964 Вызывает FTaskTagScope::SetTagNone()
```

<a id="sym-1193855"></a>

## FRunnableThread::FreeTls

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 967 · function

```
void FRunnableThread::FreeTls()
```

AST · строки 967–973

```
970 Вызывает check( ThreadID == FPlatformTLS::GetCurrentThreadId() )
971 Вызывает check( FPlatformTLS::IsValidTlsSlot(RunnableTlsSlot) )
972 Вызывает FPlatformTLS::SetTlsValue( RunnableTlsSlot, nullptr )
```

<a id="sym-1193856"></a>

## FThreadPoolPriorityQueue::FThreadPoolPriorityQueue

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 979 · function

```
FThreadPoolPriorityQueue::FThreadPoolPriorityQueue()
```

AST · строки 979–982

```
980 Инициализирует — : NumQueuedWork(0)
981 Пустое тело функции.
```

<a id="sym-1193857"></a>

## FThreadPoolPriorityQueue::Enqueue

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 984 · function

```
void FThreadPoolPriorityQueue::Enqueue(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority)
```

AST · строки 984–998

```
986 Объявляет — int32 QueueIndex = static_cast<int32>(InPriority);
987 Если (PriorityQueuedWork.Num() <= QueueIndex)
989   Вызывает PriorityQueuedWork.SetNum(QueueIndex + 1)
992 Операция — NumQueuedWork++
993 Если (QueueIndex < FirstNonEmptyQueueIndex)
995   Записывает в FirstNonEmptyQueueIndex значение QueueIndex
997 Вызывает PriorityQueuedWork[QueueIndex].Add(InQueuedWork)
```

<a id="sym-1193858"></a>

## FThreadPoolPriorityQueue::Retract

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1000 · function

```
bool FThreadPoolPriorityQueue::Retract(IQueuedWork * InQueuedWork)
```

AST · строки 1000–1012

```
1002 Цикл — for (int32 QueueIndex = FirstNonEmptyQueueIndex, Num = PriorityQueuedWork.Num(); QueueIndex < Num; ++QueueIndex)
1004   Если (PriorityQueuedWork[QueueIndex].RemoveSingle(InQueuedWork))
1006     Операция — NumQueuedWork--
1007     Возвращает true
1011 Возвращает false
```

<a id="sym-1193859"></a>

## FThreadPoolPriorityQueue::Dequeue

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1014 · function

```
IQueuedWork * FThreadPoolPriorityQueue::Dequeue(EQueuedWorkPriority * OutDequeuedWorkPriority)
```

AST · строки 1014–1042

```
1016 Объявляет — IQueuedWork* Work = nullptr;
1017 Цикл — for (int32 QueueIndex = FirstNonEmptyQueueIndex, Num = PriorityQueuedWork.Num(); QueueIndex < Num; ++QueueIndex)
1019   Объявляет — TArray<IQueuedWork*>& QueuedWork = PriorityQueuedWork[QueueIndex];
1020   Если (QueuedWork.Num() > 0)
1025     Записывает в Work значение QueuedWork[0]
1027     Вызывает QueuedWork.RemoveAt(0, EAllowShrinking::No)
1029     Записывает в FirstNonEmptyQueueIndex значение QueueIndex
1030     Операция — NumQueuedWork--
1032     Если (OutDequeuedWorkPriority)
1034       Записывает в *OutDequeuedWorkPriority значение (EQueuedWorkPriority)QueueIndex
1037     Выходит из ближайшего цикла или switch — break;
1041 Возвращает Work
```

<a id="sym-1193860"></a>

## FThreadPoolPriorityQueue::Peek

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1044 · function

```
IQueuedWork * FThreadPoolPriorityQueue::Peek(EQueuedWorkPriority * OutDequeuedWorkPriority) const
```

AST · строки 1044–1064

```
1046 Объявляет — IQueuedWork* Work = nullptr;
1047 Цикл — for (int32 QueueIndex = FirstNonEmptyQueueIndex, Num = PriorityQueuedWork.Num(); QueueIndex < Num; ++QueueIndex)
1049   Объявляет — const TArray<IQueuedWork*>& QueuedWork = PriorityQueuedWork[QueueIndex];
1050   Если (QueuedWork.Num() > 0)
1052     Записывает в Work значение QueuedWork[0]
1054     Если (OutDequeuedWorkPriority)
1056       Записывает в *OutDequeuedWorkPriority значение (EQueuedWorkPriority)QueueIndex
1059     Выходит из ближайшего цикла или switch — break;
1063 Возвращает Work
```

<a id="sym-1193861"></a>

## FThreadPoolPriorityQueue::Reset

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1066 · function

```
void FThreadPoolPriorityQueue::Reset()
```

AST · строки 1066–1071

```
1068 Вызывает PriorityQueuedWork.Empty()
1069 Записывает в FirstNonEmptyQueueIndex значение 0
1070 Записывает в NumQueuedWork значение 0
```

<a id="sym-1193862"></a>

## FThreadPoolPriorityQueue::Sort

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1073 · function

```
void FThreadPoolPriorityQueue::Sort(EQueuedWorkPriority InPriorityBucket,TFunctionRef<bool (const IQueuedWork * A,const IQueuedWork * B)> Predicate)
```

AST · строки 1073–1080

```
1075 Объявляет — int32 QueueIndex = static_cast<int32>(InPriorityBucket);
1076 Если (QueueIndex < PriorityQueuedWork.Num())
1078   Вызывает Algo::Sort(PriorityQueuedWork[QueueIndex], Predicate)
```

<a id="sym-1193863"></a>

## FQueuedThread::Run

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1117 · prototype

```
uint32 FQueuedThread::Run()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193884)

Комментарий исходника

```
The real thread entry point. It waits for work events to be queued. Once
an event is queued, it executes it and goes back to waiting.
```

<a id="sym-1193864"></a>

## FQueuedThread::SetupForCreate

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1120 · function

```
FString FQueuedThread::SetupForCreate(class FQueuedThreadPoolBase * InPool,const TCHAR * ThreadName)
```

AST · строки 1120–1128

```
1122 Объявляет — static int32 PoolThreadIndex = 0;
1123 Объявляет — const FString PoolThreadName = ThreadName ? FString(ThreadName) : FString::Printf(TEXT("PoolThread %d"), PoolThreadIndex++);
1125 Записывает в OwningThreadPool значение InPool
1126 Записывает в DoWorkEvent значение FPlatformProcess::GetSynchEventFromPool()
1127 Возвращает PoolThreadName
```

<a id="sym-1193865"></a>

## FQueuedThread::FQueuedThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1133 · prototype

```
FQueuedThread::FQueuedThread()
```

Явное объявление · строки 1133–1133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1193866"></a>

## FQueuedThread::Create

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1144 · function

```
bool FQueuedThread::Create(class FQueuedThreadPoolBase * InPool,uint32 InStackSize=0,EThreadPriority ThreadPriority=TPri_Normal,const TCHAR * ThreadName=nullptr)
```

AST · строки 1144–1151

```
1146 Объявляет — const FString PoolThreadName = SetupForCreate(InPool, ThreadName);
1148 Записывает в Thread значение FRunnableThread::Create(this, *PoolThreadName, InStackSize, ThreadPriority, FPlatformAffinity::GetPoolThreadMask())
1149 Вызывает check(Thread)
1150 Возвращает true
```

<a id="sym-1193867"></a>

## FQueuedThread::CreateForkable

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1164 · function

```
bool FQueuedThread::CreateForkable(class FQueuedThreadPoolBase * InPool,uint32 InStackSize=0,EThreadPriority ThreadPriority=TPri_Normal,const TCHAR * ThreadName=nullptr)
```

AST · строки 1164–1171

```
1166 Объявляет — const FString PoolThreadName = SetupForCreate(InPool, ThreadName);
1169 Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, *PoolThreadName, InStackSize, ThreadPriority, FPlatformAffinity::GetPoolThreadMask())
1170 Возвращает !!Thread
```

<a id="sym-1193868"></a>

## FQueuedThread::KillThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1181 · function

```
bool FQueuedThread::KillThread()
```

AST · строки 1181–1197

```
1183 Объявляет — bool bDidExitOK = true;
1185 Записывает в TimeToDie значение true
1188 Вызывает DoWorkEvent->Trigger()
1191 Вызывает Thread->WaitForCompletion()
1193 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoWorkEvent)
1194 Записывает в DoWorkEvent значение nullptr
1195 Операция — delete Thread
1196 Возвращает bDidExitOK
```

<a id="sym-1193869"></a>

## FQueuedThread::DoWork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1205 · function

```
void FQueuedThread::DoWork(IQueuedWork * InQueuedWork)
```

AST · строки 1205–1215

```
1207 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "FQueuedThread::DoWork" ), STAT_FQueuedThread_DoWork, STATGROUP_ThreadPoolAsyncTasks )
1209 Вызывает check(QueuedWork == nullptr && "Can't do more than one task at a time")
1211 Записывает в QueuedWork значение InQueuedWork
1212 Вызывает FPlatformMisc::MemoryBarrier()
1214 Вызывает DoWorkEvent->Trigger()
```

<a id="sym-1193870"></a>

## FQueuedThreadPoolBase::FQueuedThreadPoolBase

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1244 · function

```
FQueuedThreadPoolBase::FQueuedThreadPoolBase()
```

AST · строки 1244–1247

```
1245 Инициализирует — : SynchQueue(nullptr) , TimeToDie(0)
1247 Пустое тело функции.
```

<a id="sym-1193871"></a>

## FQueuedThreadPoolBase::~FQueuedThreadPoolBase

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1250 · function

```
FQueuedThreadPoolBase::~FQueuedThreadPoolBase()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1250–1253

```
1252 Вызывает Destroy()
```

<a id="sym-1193872"></a>

## FQueuedThreadPoolBase::CreateInternal

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1255 · function

```
bool FQueuedThreadPoolBase::CreateInternal(bool bForkable,uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

AST · строки 1255–1305

```
1257 Вызывает UE::Trace::ThreadGroupBegin(Name)
1260 Объявляет — bool bWasSuccessful = true;
1261 Вызывает check(SynchQueue == nullptr)
1262 Записывает в SynchQueue значение new FCriticalSection()
1263 Объявляет — FScopeLock Lock(SynchQueue);
1265 Вызывает check(QueuedThreads.Num() == 0)
1266 Вызывает QueuedThreads.Empty(InNumQueuedThreads)
1267 Вызывает QueuedWork.Reset()
1270 Если ( OverrideStackSize > StackSize )
1272   Записывает в StackSize значение OverrideStackSize
1276 Цикл — for (uint32 Count = 0; Count < InNumQueuedThreads && bWasSuccessful == true; Count++)
1279   Объявляет — FQueuedThread* pThread = new FQueuedThread();
1281   Объявляет — const FString ThreadName = FString::Printf(TEXT("%s #%d"), Name, Count);
1282   Объявляет — const bool bCreateSuccess = bForkable ? pThread->CreateForkable(this, StackSize, ThreadPriority, *ThreadName) : pThread->Create(this, StackSize, ThreadPriority, *ThreadName);
1285   Если (bCreateSuccess)
1287     Вызывает QueuedThreads.Add(pThread)
1288     Вызывает AllThreads.Add(pThread)
1290   Иначе
1293     Записывает в bWasSuccessful значение false
1294     Операция — delete pThread
1298 Если (bWasSuccessful == false)
1300   Вызывает Destroy()
1303 Вызывает UE::Trace::ThreadGroupEnd()
1304 Возвращает bWasSuccessful
```

<a id="sym-1193873"></a>

## FQueuedThreadPoolBase::Create

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1307 · function

```
bool FQueuedThreadPoolBase::Create(uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

Возвращает результат CreateInternal с аргументами false, InNumQueuedThreads, StackSize, ThreadPriority, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1310

```
1309 Возвращает CreateInternal(false, InNumQueuedThreads, StackSize, ThreadPriority, Name)
```

<a id="sym-1193874"></a>

## FQueuedThreadPoolBase::CreateForkable

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1312 · function

```
bool FQueuedThreadPoolBase::CreateForkable(uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

Возвращает результат CreateInternal с аргументами true, InNumQueuedThreads, StackSize, ThreadPriority, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1312–1315

```
1314 Возвращает CreateInternal(true, InNumQueuedThreads, StackSize, ThreadPriority, Name)
```

<a id="sym-1193875"></a>

## FQueuedThreadPoolBase::Destroy

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1317 · function

```
void FQueuedThreadPoolBase::Destroy()
```

AST · строки 1317–1360

```
1319 Если (SynchQueue)
1322   Объявляет — FScopeLock Lock(SynchQueue);
1323   Записывает в TimeToDie значение 1
1324   Вызывает FPlatformMisc::MemoryBarrier()
1326   Цикл с условием — while (IQueuedWork * WorkItem = QueuedWork.Dequeue())
1328     Вызывает WorkItem->Abandon()
1331   Вызывает QueuedWork.Reset()
1334   Цикл с условием — while (1)
1337     Объявляет — FScopeLock Lock(SynchQueue);
1338     Если (AllThreads.Num() == QueuedThreads.Num())
1340       Выходит из ближайшего цикла или switch — break;
1343     Вызывает FPlatformProcess::Sleep(0.0f)
1347   Объявляет — FScopeLock Lock(SynchQueue);
1349   Цикл — for (int32 Index = 0; Index < AllThreads.Num(); Index++)
1351     Вызывает AllThreads[Index]->KillThread()
1352     Операция — delete AllThreads[Index]
1354   Вызывает QueuedThreads.Empty()
1355   Вызывает AllThreads.Empty()
1357   Операция — delete SynchQueue
1358   Записывает в SynchQueue значение nullptr
```

<a id="sym-1193876"></a>

## FQueuedThreadPoolBase::GetNumQueuedJobs

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1362 · function

```
int32 FQueuedThreadPoolBase::GetNumQueuedJobs() const
```

Возвращает результат QueuedWork.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1362–1366

```
1365 Возвращает QueuedWork.Num()
```

<a id="sym-1193877"></a>

## FQueuedThreadPoolBase::GetNumThreads

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1368 · function

```
int32 FQueuedThreadPoolBase::GetNumThreads() const
```

Возвращает результат AllThreads.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает AllThreads.Num()
```

<a id="sym-1193878"></a>

## FQueuedThreadPoolBase::AddQueuedWork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1373 · function

```
void FQueuedThreadPoolBase::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InQueuedWorkPriority)
```

AST · строки 1373–1416

```
1375 Вызывает check(InQueuedWork != nullptr)
1377 Если (TimeToDie)
1379   Вызывает InQueuedWork->Abandon()
1380   Завершает вызов без значения
1392 Вызывает check(SynchQueue)
1394 Объявляет — FQueuedThread* Thread = nullptr;
1397 Объявляет — FScopeLock sl(SynchQueue);
1398 Объявляет — const int32 AvailableThreadCount = QueuedThreads.Num();
1399 Если (AvailableThreadCount == 0)
1403   Вызывает QueuedWork.Enqueue(InQueuedWork, InQueuedWorkPriority)
1404   Завершает вызов без значения
1407 Объявляет — const int32 ThreadIndex = AvailableThreadCount - 1;
1409 Записывает в Thread значение QueuedThreads[ThreadIndex]
1411 Вызывает QueuedThreads.RemoveAt(ThreadIndex, EAllowShrinking::No)
1415 Вызывает Thread->DoWork(InQueuedWork)
```

<a id="sym-1193879"></a>

## FQueuedThreadPoolBase::RetractQueuedWork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1418 · function

```
bool FQueuedThreadPoolBase::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

AST · строки 1418–1428

```
1420 Если (TimeToDie)
1422   Возвращает false
1424 Вызывает check(InQueuedWork != nullptr)
1425 Вызывает check(SynchQueue)
1426 Объявляет — FScopeLock sl(SynchQueue);
1427 Возвращает QueuedWork.Retract(InQueuedWork)
```

<a id="sym-1193880"></a>

## FQueuedThreadPoolBase::ReturnToPoolOrGetNextJob

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1430 · function

```
IQueuedWork * FQueuedThreadPoolBase::ReturnToPoolOrGetNextJob(FQueuedThread * InQueuedThread)
```

AST · строки 1430–1449

```
1432 Вызывает check(InQueuedThread != nullptr)
1433 Объявляет — IQueuedWork* Work = nullptr;
1435 Объявляет — FScopeLock sl(SynchQueue);
1436 Если (TimeToDie)
1438   Вызывает check(!QueuedWork.Num())
1441 Записывает в Work значение QueuedWork.Dequeue()
1443 Если (!Work)
1446   Вызывает QueuedThreads.Add(InQueuedThread)
1448 Возвращает Work
```

<a id="sym-1193881"></a>

## FQueuedThreadPool::Allocate

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1454 · function

```
FQueuedThreadPool * FQueuedThreadPool::Allocate()
```

AST · строки 1454–1457

```
1456 Возвращает new FQueuedThreadPoolBase
```

<a id="sym-1193882"></a>

## FQueuedThreadPool::FQueuedThreadPool

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1459 · prototype

```
FQueuedThreadPool::FQueuedThreadPool()
```

Явное объявление · строки 1459–1459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1193883"></a>

## FQueuedThreadPool::~FQueuedThreadPool

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1460 · prototype

```
FQueuedThreadPool::~FQueuedThreadPool()
```

Явное объявление · строки 1460–1460

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1193884"></a>

## FQueuedThread::Run

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1465 · function

```
uint32 FQueuedThread::Run()
```

AST · строки 1465–1513

```
1467 Цикл с условием — while (!TimeToDie.Load(EMemoryOrder::Relaxed))
1470   Вызывает SET_DWORD_STAT(STAT_ThreadPoolDummyCounter, 0)
1472   Объявляет — bool bContinueWaiting = true;
1477   Ветка препроцессора — #if STATS
1478     Если (FThreadStats::IsCollectingData())
1480       Цикл с условием — while (bContinueWaiting)
1482         Вызывает DECLARE_CYCLE_STAT_WITH_FLAGS(TEXT("FQueuedThread::Run.WaitForWork"), STAT_FQueuedThread_Run_WaitForWork, STATGROUP_ThreadPoolAsyncTasks, EStatFlags::Verbose)
1486         Вызывает SCOPE_CYCLE_COUNTER(STAT_FQueuedThread_Run_WaitForWork)
1490         Записывает в bContinueWaiting значение !DoWorkEvent->Wait(GDoPooledThreadWaitTimeouts ? 10 : MAX_uint32)
1495   Если (bContinueWaiting)
1497     Вызывает DoWorkEvent->Wait()
1500   Объявляет — IQueuedWork* LocalQueuedWork = QueuedWork;
1501   Записывает в QueuedWork значение nullptr
1502   Вызывает FPlatformMisc::MemoryBarrier()
1503   Вызывает check(LocalQueuedWork || TimeToDie.Load(EMemoryOrder::Relaxed))
1504   Цикл с условием — while (LocalQueuedWork)
1507     Вызывает LocalQueuedWork->DoThreadedWork()
1509     Записывает в LocalQueuedWork значение OwningThreadPool->ReturnToPoolOrGetNextJob(this)
1512 Возвращает 0
```

<a id="sym-1193885"></a>

## FThreadSingletonInitializer::Get

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1519 · function

```
FTlsAutoCleanup * FThreadSingletonInitializer::Get(TFunctionRef<FTlsAutoCleanup * ()> CreateInstance,uint32 & InOutTlsSlot)
```

AST с фрагментами · строки 1519–1557

```
1521 Объявляет — uint32 TlsSlot;
1522 Объявляет — FTlsAutoCleanup* ThreadSingleton = nullptr;
1529 Операция — UE_AUTORTFM_OPEN_NO_SANITIZE { TlsSlot = (uint32)FPlatformAtomics::AtomicRead_Relaxed((int32*)&InOutTlsSlot)
1532 Если (TlsSlot == FPlatformTLS::InvalidTlsSlot)
1534   Объявляет — const uint32 ThisTlsSlot = FPlatformTLS::AllocTlsSlot();
1535   Вызывает check(FPlatformTLS::IsValidTlsSlot(ThisTlsSlot))
1536   Объявляет — const uint32 PrevTlsSlot = FPlatformAtomics::InterlockedCompareExchange( (int32*)&InOutTlsSlot, (int32)ThisTlsSlot, FPlatformTLS::InvalidTlsSlot );
1537   Если (PrevTlsSlot != FPlatformTLS::InvalidTlsSlot)
1539     Вызывает FPlatformTLS::FreeTlsSlot( ThisTlsSlot )
1540     Записывает в TlsSlot значение PrevTlsSlot
1542   Иначе
1544     Записывает в TlsSlot значение ThisTlsSlot
1548 Записывает в ThreadSingleton значение (FTlsAutoCleanup*)FPlatformTLS::GetTlsValue( TlsSlot )
1549 Если ( !ThreadSingleton )
1551   Записывает в ThreadSingleton значение CreateInstance()
1552   Вызывает ThreadSingleton->Register()
1553   Вызывает FPlatformTLS::SetTlsValue( TlsSlot, ThreadSingleton )
```

<a id="sym-1193886"></a>

## FThreadSingletonInitializer::TryGet

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1559 · function

```
FTlsAutoCleanup * FThreadSingletonInitializer::TryGet(uint32 & TlsSlot)
```

AST · строки 1559–1568

```
1561 Если (TlsSlot == FPlatformTLS::InvalidTlsSlot)
1563   Возвращает nullptr
1566 Объявляет — FTlsAutoCleanup* ThreadSingleton = (FTlsAutoCleanup*)FPlatformTLS::GetTlsValue(TlsSlot);
1567 Возвращает ThreadSingleton
```

<a id="sym-1193887"></a>

## FThreadSingletonInitializer::Inject

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1570 · function

```
FTlsAutoCleanup * FThreadSingletonInitializer::Inject(FTlsAutoCleanup * Instance,uint32 & TlsSlot)
```

AST · строки 1570–1586

```
1572 Если (TlsSlot == FPlatformTLS::InvalidTlsSlot)
1574   Объявляет — const uint32 ThisTlsSlot = FPlatformTLS::AllocTlsSlot();
1575   Вызывает check(FPlatformTLS::IsValidTlsSlot(ThisTlsSlot))
1576   Объявляет — const uint32 PrevTlsSlot = FPlatformAtomics::InterlockedCompareExchange( (int32*)&TlsSlot, (int32)ThisTlsSlot, FPlatformTLS::InvalidTlsSlot);
1577   Если (PrevTlsSlot != FPlatformTLS::InvalidTlsSlot)
1579     Вызывает FPlatformTLS::FreeTlsSlot( ThisTlsSlot )
1583 Объявляет — FTlsAutoCleanup* ThreadSingleton = (FTlsAutoCleanup*)FPlatformTLS::GetTlsValue(TlsSlot);
1584 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, Instance)
1585 Возвращает ThreadSingleton
```

<a id="sym-1193888"></a>

## FTlsAutoCleanup::Register

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1588 · function

```
void FTlsAutoCleanup::Register()
```

AST · строки 1588–1604

```
1591 Операция — struct FTlsContainer : public TArray<TUniquePtr<FTlsAutoCleanup>> { ~FTlsContainer() { for (int32 Index = Num() - 1; Index >= 0; Index--) { (*this)[Index].Reset(); } } }
1602 Объявляет — static thread_local FTlsContainer TlsInstances;
1603 Вызывает TlsInstances.Add(TUniquePtr<FTlsAutoCleanup>(this))
```

<a id="sym-1193889"></a>

## FTlsAutoCleanup::Register::FTlsContainer::~FTlsContainer

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1593 · function

```
FTlsAutoCleanup::Register::FTlsContainer::~FTlsContainer()
```

AST · строки 1593–1599

```
1595 Цикл — for (int32 Index = Num() - 1; Index >= 0; Index--)
1597   Вызывает (*this)[Index].Reset()
```

<a id="sym-1193890"></a>

## FForkableThread::FForkableThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1631 · function

```
FForkableThread::FForkableThread(bool InAllowPreForkRealThread)
```

AST · строки 1631–1633

```
1632 Инициализирует — : bAllowPreForkRealThread(InAllowPreForkRealThread)
1633 Пустое тело функции.
```

<a id="sym-1193891"></a>

## FForkableThread::~FForkableThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1635 · function

```
FForkableThread::~FForkableThread()
```

AST · строки 1635–1639

```
1637 Операция — delete RealThread
1638 Записывает в RealThread значение nullptr
```

<a id="sym-1193892"></a>

## FForkableThread::Tick

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1641 · function

```
void FForkableThread::Tick()
```

AST · строки 1641–1648

```
1644 Если (RealThread == nullptr)
1646   Вызывает Super::Tick()
```

<a id="sym-1193893"></a>

## FForkableThread::SetThreadPriority

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1650 · function

```
void FForkableThread::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 1650–1658

```
1652 Записывает в CachedPriority значение NewPriority
1654 Если (RealThread)
1656   Вызывает RealThread->SetThreadPriority(NewPriority)
```

<a id="sym-1193894"></a>

## FForkableThread::Suspend

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1660 · function

```
void FForkableThread::Suspend(bool bShouldPause)
```

AST · строки 1660–1668

```
1662 Вызывает Super::Suspend(bShouldPause)
1664 Если (RealThread)
1666   Вызывает RealThread->Suspend(bShouldPause)
```

<a id="sym-1193895"></a>

## FForkableThread::Kill

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1670 · function

```
bool FForkableThread::Kill(bool bShouldWait)
```

AST · строки 1670–1682

```
1672 Объявляет — bool bExitedCorrectly = true;
1674 Если (RealThread)
1676   Записывает в bExitedCorrectly значение RealThread->Kill(bShouldWait)
1679 Вызывает Super::Kill(bShouldWait)
1681 Возвращает bExitedCorrectly
```

<a id="sym-1193896"></a>

## FForkableThread::WaitForCompletion

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1684 · function

```
void FForkableThread::WaitForCompletion()
```

AST · строки 1684–1692

```
1686 Если (RealThread)
1688   Вызывает RealThread->WaitForCompletion()
1691 Вызывает Super::WaitForCompletion()
```

<a id="sym-1193897"></a>

## FForkableThread::GetThreadType

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1694 · function

```
FRunnableThread::ThreadType FForkableThread::GetThreadType() const
```

AST · строки 1694–1697

```
1696 Возвращает ThreadType::Forkable
```

<a id="sym-1193898"></a>

## FForkableThread::CreateInternal

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1699 · function

```
bool FForkableThread::CreateInternal(FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags)
```

AST · строки 1699–1724

```
1701 Вызывает checkf(FForkProcessHelper::SupportsMultithreadingPostFork(), TEXT("ForkableThreads should only be created when -PostForkThreading is enabled"))
1702 Вызывает checkf(FForkProcessHelper::IsForkedMultithreadInstance() == false, TEXT("Once forked we create a real runnable thread instead of a ForkableThread"))
1704 Объявляет — bool bCreated = false;
1705 Если (bAllowPreForkRealThread)
1707   Записывает в ThreadName значение InThreadName
1708   Записывает в ThreadAffinityMask значение InThreadAffinityMask
1709   Записывает в Runnable значение InRunnable
1710   Вызывает InRunnable->Init()
1711   Записывает в bCreated значение CreateRealThread()
1713 Иначе
1716   Записывает в bCreated значение Super::CreateInternal(InRunnable, InThreadName, InStackSize, InThreadPri, InThreadAffinityMask, InCreateFlags)
1720 Записывает в CachedStackSize значение InStackSize
1721 Записывает в CachedPriority значение InThreadPri
1723 Возвращает bCreated
```

<a id="sym-1193899"></a>

## FForkableThread::OnPreFork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1728 · function

```
void FForkableThread::OnPreFork()
```

AST · строки 1728–1731

```
1730 Вызывает checkf(!bAllowPreForkRealThread, TEXT("A forkable thread that allows real threading before the fork point was left alive. You must delete all forkable threads that were created with bAllowPrefork == true before forking. ThreadName:%s ThreadID:%d"), *GetThreadName(), GetThreadID())
```

<a id="sym-1193900"></a>

## FForkableThread::OnPostFork

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1733 · function

```
void FForkableThread::OnPostFork()
```

AST · строки 1733–1737

```
1735 Вызывает check(FForkProcessHelper::IsForkedMultithreadInstance())
1736 Вызывает CreateRealThread()
```

<a id="sym-1193901"></a>

## FForkableThread::CreateRealThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1739 · function

```
bool FForkableThread::CreateRealThread()
```

AST · строки 1739–1763

```
1741 Вызывает check(RealThread == nullptr)
1742 Записывает в RealThread значение FPlatformProcess::CreateRunnableThread()
1743 Объявляет — bool bCreated = RealThread->CreateInternal(Runnable, *GetThreadName(), CachedStackSize, CachedPriority, ThreadAffinityMask, EThreadCreateFlags::None);
1745 Если (bCreated)
1747   Вызывает RealThread->PostCreate(CachedPriority)
1751   Если (bIsSuspended)
1753     Вызывает RealThread->Suspend(bIsSuspended)
1756 Иначе
1758   Операция — delete RealThread
1759   Записывает в RealThread значение nullptr
1762 Возвращает bCreated
```

<a id="sym-1193902"></a>

## FForkProcessHelper::CreateForkableThread

Source/Runtime/Core/Private/HAL/ThreadingBase.cpp, строка 1768 · function

```
FRunnableThread * FForkProcessHelper::CreateForkableThread(class FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags,bool bAllowPrefork)
```

AST · строки 1768–1823

```
1770 Объявляет — bool bCreateRealThread = FPlatformProcess::SupportsMultithreading();
1771 Объявляет — bool bCreateForkableThread(false);
1774 Если (bCreateRealThread == false)
1776   Если ( SupportsMultithreadingPostFork() )
1778     Если ( IsForkedMultithreadInstance() )
1781       Записывает в bCreateRealThread значение true
1783     Иначе
1786       Записывает в bCreateForkableThread значение true
1792 Объявляет — FRunnableThread* NewThread(nullptr);
1793 Если (bCreateRealThread)
1795   Вызывает check(InRunnable)
1796   Записывает в NewThread значение FPlatformProcess::CreateRunnableThread()
1798 Иначе
1798   Если (bCreateForkableThread)
1800     Если (bAllowPrefork)
1802       Записывает в NewThread значение new FForkableThread(true)
1804     Иначе
1804       Если ( InRunnable->GetSingleThreadInterface() )
1806         Записывает в NewThread значение new FForkableThread(false)
1809   Иначе
1811     Если (InRunnable->GetSingleThreadInterface())
1813       Записывает в NewThread значение new FFakeThread()
1817 Если (NewThread)
1819   Вызывает FRunnableThread::SetupCreatedThread(NewThread, InRunnable, InThreadName, InStackSize, InThreadPri, InThreadAffinityMask, InCreateFlags)
1822 Возвращает NewThread
```

<a id="sym-1193903"></a>

## DoGamethreadHook

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 52 · function

```
void DoGamethreadHook(int32 Index)
```

AST · строки 52–59

```
54 Если (GIsRunning && GGameThreadMallocHook // otherwise our hook might not be initialized yet && IsInGameThread())
57   Вызывает (*GGameThreadMallocHook)(Index)
```

<a id="sym-1193904"></a>

## FMallocPurgatoryProxy::FMallocPurgatoryProxy

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 84 · function

```
FMallocPurgatoryProxy::FMallocPurgatoryProxy(FMalloc * InMalloc)
```

AST · строки 84–86

```
85 Инициализирует — : UsedMalloc(InMalloc)
86 Пустое тело функции.
```

<a id="sym-1193905"></a>

## FMallocPurgatoryProxy::InitializeStatsMetadata

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 88 · function

```
void FMallocPurgatoryProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1193906"></a>

## FMallocPurgatoryProxy::Malloc

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 96 · function

```
void * FMallocPurgatoryProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

Возвращает результат UsedMalloc->Malloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает UsedMalloc->Malloc(Size, Alignment)
```

<a id="sym-1193907"></a>

## FMallocPurgatoryProxy::Realloc

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 104 · function

```
void * FMallocPurgatoryProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Возвращает результат UsedMalloc->Realloc с аргументами Ptr, NewSize, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает UsedMalloc->Realloc(Ptr, NewSize, Alignment)
```

<a id="sym-1193908"></a>

## FMallocPurgatoryProxy::Free

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 112 · function

```
void FMallocPurgatoryProxy::Free(void * Ptr)
```

AST с фрагментами · строки 112–160

```
114 Если (!Ptr)
116   Вызывает UsedMalloc->Free(Ptr)
117   Завершает вызов без значения
120 Объявляет — SIZE_T Size = 0;
121 Вызывает verify(GetAllocationSize(Ptr, Size) && Size)
122 Вызывает FMemory::Memset(Ptr, uint8(PURGATORY_STOMP_CHECKS_CANARYBYTE), Size)
123 Вызывает Purgatory[GFrameNumber % PURGATORY_STOMP_CHECKS_FRAMES].Push(Ptr)
124 Вызывает OutstandingSizeInKB.Add((int32)((Size + 1023) / 1024))
126 Вызывает FPlatformMisc::MemoryBarrier()
127 Объявляет — uint32 LocalLastCheckFrame = LastCheckFrame;
128 Объявляет — uint32 LocalGFrameNumber = GFrameNumber;
130 Объявляет — bool bFlushAnyway = OutstandingSizeInKB.GetValue() > PURGATORY_STOMP_MAX_PURGATORY_MEM_KB;
132 Если (bFlushAnyway || LocalLastCheckFrame != LocalGFrameNumber)
134   Если (bFlushAnyway || FPlatformAtomics::InterlockedCompareExchange((volatile int32*)&LastCheckFrame, LocalGFrameNumber, LocalLastCheckFrame) == LocalLastCheckFrame)
136     Объявляет — int32 FrameToPop = ((bFlushAnyway ? NextOversizeClear.Increment() : LocalGFrameNumber) + PURGATORY_STOMP_CHECKS_FRAMES - 1) % PURGATORY_STOMP_CHECKS_FRAMES;
138     Цикл с условием — while (true)
140       Объявляет — uint8* Pop = (uint8*)Purgatory[FrameToPop].Pop();
141       Если (!Pop)
143         Выходит из ближайшего цикла или switch — break;
145       Объявляет — SIZE_T Size = 0;
146       Вызывает verify(GetAllocationSize(Pop, Size) && Size)
147       Цикл — for (SIZE_T At = 0; At < Size; At++)
149         Если (Pop[At] != PURGATORY_STOMP_CHECKS_CANARYBYTE)
151           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Freed memory at %p + %d == %x (should be %x)\r\n"), Pop, At, (int32)Pop[At], (int32)PURGATORY_STOMP_CHECKS_CANARYBYTE)
152           Вызывает UE_LOG(LogMemory, Fatal, TEXT("Freed memory at %p + %" SIZE_T_FMT " == %x (should be %x)"), Pop, At, (int32)Pop[At], (int32)PURGATORY_STOMP_CHECKS_CANARYBYTE)
155       Вызывает UsedMalloc->Free(Pop)
156       Вызывает OutstandingSizeInKB.Subtract((int32)((Size + 1023) / 1024))
```

<a id="sym-1193909"></a>

## FMallocPurgatoryProxy::GetAllocatorStats

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 163 · function

```
void FMallocPurgatoryProxy::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами out_Stats. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает UsedMalloc->GetAllocatorStats(out_Stats)
```

<a id="sym-1193910"></a>

## FMallocPurgatoryProxy::DumpAllocatorStats

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 169 · function

```
void FMallocPurgatoryProxy::DumpAllocatorStats(class FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает UsedMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1193911"></a>

## FMallocPurgatoryProxy::ValidateHeap

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 177 · function

```
bool FMallocPurgatoryProxy::ValidateHeap()
```

AST · строки 177–180

```
179 Возвращает (UsedMalloc->ValidateHeap())
```

<a id="sym-1193912"></a>

## FMallocPurgatoryProxy::Exec

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 183 · function

```
bool FMallocPurgatoryProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UsedMalloc->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1193913"></a>

## FMallocPurgatoryProxy::GetAllocationSize

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 196 · function

```
bool FMallocPurgatoryProxy::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original, SizeOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает UsedMalloc->GetAllocationSize(Original, SizeOut)
```

<a id="sym-1193914"></a>

## FMallocPurgatoryProxy::QuantizeSize

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 201 · function

```
SIZE_T FMallocPurgatoryProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1193915"></a>

## FMallocPurgatoryProxy::Trim

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 205 · function

```
void FMallocPurgatoryProxy::Trim(bool bTrimThreadCaches)
```

Возвращает результат UsedMalloc->Trim с аргументами bTrimThreadCaches. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1193916"></a>

## FMallocPurgatoryProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 209 · function

```
void FMallocPurgatoryProxy::SetupTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1193917"></a>

## FMallocPurgatoryProxy::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 213 · function

```
void FMallocPurgatoryProxy::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1193918"></a>

## FMallocPurgatoryProxy::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 217 · function

```
void FMallocPurgatoryProxy::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1193919"></a>

## FMallocPurgatoryProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 221 · function

```
void FMallocPurgatoryProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

Возвращает результат UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1193920"></a>

## FMallocPurgatoryProxy::GetDescriptiveName

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 225 · function

```
const TCHAR * FMallocPurgatoryProxy::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1193921"></a>

## FMallocPurgatoryProxy::OnMallocInitialized

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 230 · function

```
void FMallocPurgatoryProxy::OnMallocInitialized()
```

Передаёт управление UsedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает UsedMalloc->OnMallocInitialized()
```

<a id="sym-1193922"></a>

## FMallocPurgatoryProxy::OnPreFork

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 235 · function

```
void FMallocPurgatoryProxy::OnPreFork()
```

Передаёт управление UsedMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает UsedMalloc->OnPreFork()
```

<a id="sym-1193923"></a>

## FMallocPurgatoryProxy::OnPostFork

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 240 · function

```
void FMallocPurgatoryProxy::OnPostFork()
```

Передаёт управление UsedMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает UsedMalloc->OnPostFork()
```

<a id="sym-1193924"></a>

## FMemory::EnablePurgatoryTests

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 246 · function

```
void FMemory::EnablePurgatoryTests()
```

AST · строки 246–271

```
248 Если (PLATFORM_USES_FIXED_GMalloc_CLASS)
250   Вызывает UE_LOGF(LogMemory, Error, "Purgatory proxy cannot be turned on because we are using PLATFORM_USES_FIXED_GMalloc_CLASS")
251   Завершает вызов без значения
253 Объявляет — static bool bOnce = false;
254 Если (bOnce)
256   Вызывает UE_LOGF(LogMemory, Error, "Purgatory proxy was already turned on.")
257   Завершает вызов без значения
259 Записывает в bOnce значение true
260 Цикл с условием — while (true)
262   Объявляет — FMalloc* LocalGMalloc = UE::Private::GMalloc;
263   Объявляет — FMalloc* Proxy = new FMallocPurgatoryProxy(LocalGMalloc);
264   Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&UE::Private::GMalloc, Proxy, LocalGMalloc) == LocalGMalloc)
266     Вызывает UE_LOGF(LogConsoleResponse, Display, "Purgatory proxy is now on.")
267     Завершает вызов без значения
269   Операция — delete Proxy
```

<a id="sym-1193925"></a>

## FMemory::EnablePoisonTests

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 273 · function

```
void FMemory::EnablePoisonTests()
```

AST · строки 273–303

```
275 Если ( ! FPlatformProcess::SupportsMultithreading() )
277   Вызывает UE_LOGF(LogConsoleResponse, Display, "SKIPPING Poison proxy - platform does not support multithreads")
278   Завершает вызов без значения
280 Если (PLATFORM_USES_FIXED_GMalloc_CLASS)
282   Вызывает UE_LOGF(LogMemory, Error, "Poison proxy cannot be turned on because we are using PLATFORM_USES_FIXED_GMalloc_CLASS")
283   Завершает вызов без значения
285 Объявляет — static bool bOnce = false;
286 Если (bOnce)
288   Вызывает UE_LOGF(LogMemory, Error, "Poison proxy was already turned on.")
289   Завершает вызов без значения
291 Записывает в bOnce значение true
292 Цикл с условием — while (true)
294   Объявляет — FMalloc* LocalGMalloc = UE::Private::GMalloc;
295   Объявляет — FMalloc* Proxy = new FMallocPoisonProxy(LocalGMalloc);
296   Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&UE::Private::GMalloc, Proxy, LocalGMalloc) == LocalGMalloc)
298     Вызывает UE_LOGF(LogConsoleResponse, Display, "Poison proxy is now on.")
299     Завершает вызов без значения
301   Операция — delete Proxy
```

<a id="sym-1193926"></a>

## FMallocBinnedOverrunTest

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 307 · function

```
void FMallocBinnedOverrunTest()
```

AST · строки 307–320

```
309 Объявляет — const uint32 ArraySize = 64;
310 Объявляет — uint8* Pointer = new uint8[ArraySize];
311 Операция — delete[] Pointer
312 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Pointer, ArraySize]() { //FPlatformProcess::Sleep(.01f); Pointer[ArraySize / 2] = 0xcc; //-V774 }, TStatId() )
```

<a id="sym-1193927"></a>

## FMallocBinnedOverrunTest::__anon60ddba0f0202

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 314 · function

```
FMallocBinnedOverrunTest::__anon60ddba0f0202()
```

Лямбда AST · строки 314–317

```
313 Захват лямбды — [Pointer, ArraySize]
316 Записывает в Pointer[ArraySize / 2] значение 0xcc
```

<a id="sym-1193928"></a>

## FMemory_GCreateMalloc_ThreadUnsafe

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 347 · function

```
int FMemory_GCreateMalloc_ThreadUnsafe()
```

AST · строки 347–418

```
349 Записывает в UE::Private::GMalloc значение FPlatformMemory::BaseAllocator()
351 Ветка препроцессора — #if !PLATFORM_MAC
352   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
353   Объявляет — uint64 ProgramSize = Stats.UsedPhysical;
357 Вызывает FPlatformMallocCrash::Get(UE::Private::GMalloc)
359 Ветка препроцессора — #if PLATFORM_USES_FIXED_GMalloc_CLASS
360   Ветка препроцессора — #if MALLOC_VERIFY || MALLOC_LEAKDETECTION || UE_USE_MALLOC_FILL_BYTES
361     Операция — #error "Turn off PLATFORM_USES_FIXED_GMalloc_CLASS in order to use special allocator proxies"
363   Если (!UE::Private::GMalloc->IsInternallyThreadSafe())
365     Вызывает UE_LOGF(LogMemory, Fatal, "PLATFORM_USES_FIXED_GMalloc_CLASS only makes sense for allocators that are internally threadsafe.")
367   Ветка препроцессора — #else
369     Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
370       Объявляет — FMalloc* TraceMalloc = MemoryTrace_Create(UE::Private::GMalloc);
371       Если (TraceMalloc != UE::Private::GMalloc)
373         Записывает в UE::Private::GMalloc значение TraceMalloc
374         Вызывает MemoryTrace_Initialize()
378     Ветка препроцессора — #if WITH_MALLOC_STOMP2
379       Записывает в UE::Private::GMalloc значение FMallocStomp2::OverrideIfEnabled(UE::Private::GMalloc)
383     Если (!UE::Private::GMalloc->IsInternallyThreadSafe())
385       Записывает в UE::Private::GMalloc значение new FMallocThreadSafeProxy(UE::Private::GMalloc)
388     Ветка препроцессора — #if MALLOC_VERIFY
390       Записывает в UE::Private::GMalloc значение new FMallocVerifyProxy(UE::Private::GMalloc)
393     Ветка препроцессора — #if MALLOC_LEAKDETECTION
394       Записывает в UE::Private::GMalloc значение new FMallocLeakDetectionProxy(UE::Private::GMalloc)
398     Ветка препроцессора — #if UE_USE_MALLOC_FILL_BYTES
399       Записывает в UE::Private::GMalloc значение new FMallocPoisonProxy(UE::Private::GMalloc)
405 Ветка препроцессора — #if !PLATFORM_DESKTOP
407   Объявляет — double SizeInMb = (double)ProgramSize / (1024.0 * 1024.0);
408   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Used memory before allocating anything was %.2fMB\n"), SizeInMb)
409   Вызывает UE_LOGF(LogMemory, Display, "Used memory before allocating anything was %.2fMB", SizeInMb)
412 Записывает в UE::Private::GMalloc значение FMallocDoubleFreeFinder::OverrideIfEnabled(UE::Private::GMalloc)
413 Записывает в UE::Private::GMalloc значение FMallocFrameProfiler::OverrideIfEnabled(UE::Private::GMalloc)
415 Вызывает UE::Private::GMalloc->OnMallocInitialized()
417 Возвращает 0
```

<a id="sym-1193929"></a>

## FMemory::ExplicitInit

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 420 · function

```
void FMemory::ExplicitInit(FMalloc & Allocator)
```

AST · строки 420–428

```
422 Ветка препроцессора — #if defined(REQUIRE_EXPLICIT_GMALLOC_INIT) && REQUIRE_EXPLICIT_GMALLOC_INIT
423   Вызывает check(!UE::Private::GMalloc)
424   Записывает в UE::Private::GMalloc значение &Allocator
425   Ветка препроцессора — #else
426     Вызывает checkf(false, TEXT("ExplicitInit() forbidden when global allocator is created lazily"))
```

<a id="sym-1193930"></a>

## FMemory::GCreateMalloc

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 430 · function

```
void FMemory::GCreateMalloc()
```

AST · строки 430–440

```
432 Ветка препроцессора — #if defined(REQUIRE_EXPLICIT_GMALLOC_INIT) && REQUIRE_EXPLICIT_GMALLOC_INIT
433   Вызывает checkf(false, TEXT("Allocating before ExplicitInit()"))
434   Ветка препроцессора — #else
438     Объявляет — static int ThreadSafeCreationResult = FMemory_GCreateMalloc_ThreadUnsafe();
```

<a id="sym-1193931"></a>

## FScopedMallocTimer::Spew

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 448 · function

```
void FScopedMallocTimer::Spew()
```

AST · строки 448–490

```
450 Объявляет — static uint64 GLastTotalCycles[4] = { 0 };
451 Объявляет — static uint64 GLastTotalCount[4] = { 0 };
452 Объявляет — static uint64 GLastTotalMisses[4] = { 0 };
453 Объявляет — static uint64 GLastFrame = 0;
455 Объявляет — uint64 Frames = GFrameCounter - GLastFrame;
456 Если (Frames)
458   Записывает в GLastFrame значение GFrameCounter
460   Объявляет — uint64 TotalCycles[4] = { 0 };
461   Объявляет — uint64 TotalCount[4] = { 0 };
462   Объявляет — uint64 TotalMisses[4] = { 0 };
463   Цикл — for (int32 Comp = 0; Comp < 4; Comp++)
465     Записывает в TotalCycles[Comp] значение GTotalCycles[Comp] - GLastTotalCycles[Comp]
466     Записывает в TotalCount[Comp] значение GTotalCount[Comp] - GLastTotalCount[Comp]
467     Записывает в TotalMisses[Comp] значение GTotalMisses[Comp] - GLastTotalMisses[Comp]
468     Записывает в GLastTotalCycles[Comp] значение GTotalCycles[Comp]
469     Записывает в GLastTotalCount[Comp] значение GTotalCount[Comp]
470     Записывает в GLastTotalMisses[Comp] значение GTotalMisses[Comp]
472   Объявляет — auto PrintIt = [&TotalCycles, &TotalCount, &TotalMisses, &Frames](const TCHAR * Op, int32 InIndex) { if (TotalCount[InIndex]) { UE_LOGF(LogMemory, Display, "FMemory %8ls  %5d count/frame   %6.2fms / frame (all threads)  %6.2fns / op    inline miss rate %5.2f%%", Op, int32(TotalCount[InIndex] / Frames), 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[InIndex]) / float(Frames), 1000000000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[InIndex]) / float(TotalCount[InIndex]), 100.0f * float(TotalMisses[InIndex]) / float(TotalCount[InIndex]) ); } };
485   Вызывает PrintIt(TEXT("Malloc"), 0)
486   Вызывает PrintIt(TEXT("Realloc"), 1)
487   Вызывает PrintIt(TEXT("Free"), 2)
488   Вызывает PrintIt(TEXT("NullFree"), 3)
```

<a id="sym-1193932"></a>

## FScopedMallocTimer::Spew::__anon60ddba0f0302

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 473 · function

```
FScopedMallocTimer::Spew::__anon60ddba0f0302(const TCHAR * Op, int32 InIndex)
```

Лямбда AST · строки 473–484

```
472 Захват лямбды — [&TotalCycles, &TotalCount, &TotalMisses, &Frames]
474 Если (TotalCount[InIndex])
476   Вызывает UE_LOGF(LogMemory, Display, "FMemory %8ls  %5d count/frame   %6.2fms / frame (all threads)  %6.2fns / op    inline miss rate %5.2f%%", Op, int32(TotalCount[InIndex] / Frames), 1000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[InIndex]) / float(Frames), 1000000000.0f * float(FPlatformTime::GetSecondsPerCycle64()) * float(TotalCycles[InIndex]) / float(TotalCount[InIndex]), 100.0f * float(TotalMisses[InIndex]) / float(TotalCount[InIndex]) )
```

<a id="sym-1193933"></a>

## FMemory::MallocExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 494 · function

```
void * FMemory::MallocExternal(SIZE_T Count,uint32 Alignment)
```

AST · строки 494–502

```
496 Если (!UE::Private::GMalloc)
498   Вызывает GCreateMalloc()
499   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
501 Возвращает UE::Private::GMalloc->Malloc(Count, Alignment)
```

<a id="sym-1193934"></a>

## FMemory::ReallocExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 504 · function

```
void * FMemory::ReallocExternal(void * Original,SIZE_T Count,uint32 Alignment)
```

AST · строки 504–512

```
506 Если (!UE::Private::GMalloc)
508   Вызывает GCreateMalloc()
509   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
511 Возвращает UE::Private::GMalloc->Realloc(Original, Count, Alignment)
```

<a id="sym-1193935"></a>

## FMemory::FreeExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 514 · function

```
void FMemory::FreeExternal(void * Original)
```

AST · строки 514–525

```
516 Если (!UE::Private::GMalloc)
518   Вызывает GCreateMalloc()
519   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
521 Если (Original)
523   Вызывает UE::Private::GMalloc->Free(Original)
```

<a id="sym-1193936"></a>

## FMemory::GetAllocSizeExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 527 · function

```
SIZE_T FMemory::GetAllocSizeExternal(void * Original)
```

AST · строки 527–536

```
529 Если (!UE::Private::GMalloc)
531   Вызывает GCreateMalloc()
532   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
534 Объявляет — SIZE_T Size = 0;
535 Возвращает UE::Private::GMalloc->GetAllocationSize(Original, Size) ? Size : 0
```

<a id="sym-1193937"></a>

## FMemory::MallocZeroedExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 538 · function

```
void * FMemory::MallocZeroedExternal(SIZE_T Count,uint32 Alignment)
```

AST · строки 538–546

```
540 Если (!UE::Private::GMalloc)
542   Вызывает GCreateMalloc()
543   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
545 Возвращает UE::Private::GMalloc->MallocZeroed(Count, Alignment)
```

<a id="sym-1193938"></a>

## FMemory::QuantizeSizeExternal

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 548 · function

```
SIZE_T FMemory::QuantizeSizeExternal(SIZE_T Count,uint32 Alignment)
```

AST · строки 548–556

```
550 Если (!UE::Private::GMalloc)
552   Вызывает GCreateMalloc()
553   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
555 Возвращает UE::Private::GMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1193939"></a>

## FMemory::Trim

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 559 · function

```
void FMemory::Trim(bool bTrimThreadCaches)
```

AST · строки 559–574

```
561 Если (!UE::Private::GMalloc)
563   Вызывает GCreateMalloc()
564   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMemory::Trim)
567 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMemory_Trim)
569 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMemory_Trim_Broadcast)
570 Вызывает FCoreDelegates::GetMemoryTrimDelegate().Broadcast()
572 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMemory_Trim_GMalloc)
573 Вызывает UE::Private::GMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1193940"></a>

## FMemory::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 576 · function

```
void FMemory::SetupTLSCachesOnCurrentThread()
```

AST · строки 576–584

```
578 Если (!UE::Private::GMalloc)
580   Вызывает GCreateMalloc()
581   Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
583 Вызывает UE::Private::GMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1193941"></a>

## FMemory::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 586 · function

```
void FMemory::ClearAndDisableTLSCachesOnCurrentThread()
```

AST · строки 586–592

```
588 Если (UE::Private::GMalloc)
590   Вызывает UE::Private::GMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1193942"></a>

## FMemory::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 594 · function

```
void FMemory::MarkTLSCachesAsUsedOnCurrentThread()
```

AST · строки 594–600

```
596 Если (UE::Private::GMalloc)
598   Вызывает UE::Private::GMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1193943"></a>

## FMemory::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 602 · function

```
void FMemory::MarkTLSCachesAsUnusedOnCurrentThread()
```

AST · строки 602–608

```
604 Если (UE::Private::GMalloc)
606   Вызывает UE::Private::GMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1193944"></a>

## FMemory::TestMemory

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 610 · function

```
void FMemory::TestMemory()
```

AST · строки 610–656

```
612 Ветка препроцессора — #if !UE_BUILD_SHIPPING
613   Если ( !UE::Private::GMalloc)
615     Вызывает GCreateMalloc()
616     Вызывает CA_ASSUME(UE::Private::GMalloc != nullptr)
620   Объявляет — static TArray<void*> LeakedPointers;
621   Объявляет — TArray<void*> SavedLeakedPointers = LeakedPointers;
625   Объявляет — static const int NumFreedAllocations = 1000;
626   Объявляет — static const int NumLeakedAllocations = 100;
627   Объявляет — static const int MaxAllocationSize = 128 * 1024;
629   Объявляет — TArray<void*> FreedPointers;
631   Цикл — for (int32 Index = 0; Index < NumFreedAllocations; Index++)
633     Вызывает FreedPointers.Add(FMemory::Malloc(FMath::RandHelper(MaxAllocationSize)))
638   Вызывает LeakedPointers.Empty()
639   Цикл — for (int32 Index = 0; Index < NumLeakedAllocations; Index++)
641     Вызывает LeakedPointers.Add(FMemory::Malloc(FMath::RandHelper(MaxAllocationSize)))
645   Цикл — for (int32 Index = 0; Index < SavedLeakedPointers.Num(); Index++)
647     Вызывает FMemory::Free(SavedLeakedPointers[Index])
651   Цикл — for (int32 Index = 0; Index < FreedPointers.Num(); Index++)
653     Вызывает FMemory::Free(FreedPointers[Index])
```

<a id="sym-1193945"></a>

## FUseSystemMallocForNew::operator new

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 658 · function

```
void * FUseSystemMallocForNew::operator new(size_t Size)
```

Возвращает результат FMemory::SystemMalloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает FMemory::SystemMalloc(Size)
```

<a id="sym-1193946"></a>

## FUseSystemMallocForNew::operator delete

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 663 · function

```
void FUseSystemMallocForNew::operator delete(void * Ptr)
```

Передаёт управление FMemory::SystemFree с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает FMemory::SystemFree(Ptr)
```

<a id="sym-1193947"></a>

## FUseSystemMallocForNew::operator new[]

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 668 · function

```
void * FUseSystemMallocForNew::operator new[](size_t Size)
```

Возвращает результат FMemory::SystemMalloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает FMemory::SystemMalloc(Size)
```

<a id="sym-1193948"></a>

## FUseSystemMallocForNew::operator delete[]

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 673 · function

```
void FUseSystemMallocForNew::operator delete[](void * Ptr)
```

Передаёт управление FMemory::SystemFree с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает FMemory::SystemFree(Ptr)
```

<a id="sym-1193949"></a>

## FMemory::Malloc

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 678 · function

```
void * FMemory::Malloc(SIZE_T Count,uint32 Alignment)
```

Возвращает результат FMemory_MallocInline с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает FMemory_MallocInline(Count, Alignment)
```

<a id="sym-1193950"></a>

## FMemory::Realloc

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 683 · function

```
void * FMemory::Realloc(void * Original,SIZE_T Count,uint32 Alignment)
```

Возвращает результат FMemory_ReallocInline с аргументами Original, Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает FMemory_ReallocInline(Original, Count, Alignment)
```

<a id="sym-1193951"></a>

## FMemory::Free

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 688 · function

```
void FMemory::Free(void * Original)
```

Возвращает результат FMemory_FreeInline с аргументами Original. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает FMemory_FreeInline(Original)
```

<a id="sym-1193952"></a>

## FMemory::GetAllocSize

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 693 · function

```
SIZE_T FMemory::GetAllocSize(void * Original)
```

Возвращает результат FMemory_GetAllocSizeInline с аргументами Original. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает FMemory_GetAllocSizeInline(Original)
```

<a id="sym-1193953"></a>

## FMemory::MallocZeroed

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 698 · function

```
void * FMemory::MallocZeroed(SIZE_T Count,uint32 Alignment)
```

Возвращает результат FMemory_MallocZeroedInline с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает FMemory_MallocZeroedInline(Count, Alignment)
```

<a id="sym-1193954"></a>

## FMemory::QuantizeSize

Source/Runtime/Core/Private/HAL/UnrealMemory.cpp, строка 703 · function

```
SIZE_T FMemory::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат FMemory_QuantizeSizeInline с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает FMemory_QuantizeSizeInline(Count, Alignment)
```

<a id="sym-1193955"></a>

## FBlake3::Reset

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 22 · function

```
void FBlake3::Reset()
```

AST с фрагментами · строки 22–37

```
24 Объявляет — blake3_hasher& Hasher = reinterpret_cast<blake3_hasher&>(HasherBytes);
28 Объявляет — bool bIsClosed = AutoRTFM::IsClosed();
29 Операция — UE_AUTORTFM_OPEN { if (bIsClosed) { AutoRTFM::RecordOpenWrite(&Hasher, sizeof(Hasher)); } blake3_hasher_init(&Hasher); }
```

<a id="sym-1193956"></a>

## FBlake3::Update

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 39 · function

```
void FBlake3::Update(FMemoryView View)
```

AST · строки 39–42

```
41 Вызывает Update(View.GetData(), View.GetSize())
```

<a id="sym-1193957"></a>

## FBlake3::Update

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 44 · function

```
void FBlake3::Update(const void * Data,uint64 Size)
```

AST с фрагментами · строки 44–59

```
46 Объявляет — blake3_hasher& Hasher = reinterpret_cast<blake3_hasher&>(HasherBytes);
47 Объявляет — bool bIsClosed = AutoRTFM::IsClosed();
51 Операция — UE_AUTORTFM_OPEN { if (bIsClosed) { AutoRTFM::RecordOpenWrite(&Hasher, sizeof(Hasher)); } blake3_hasher_update(&Hasher, Data, Size); }
```

<a id="sym-1193958"></a>

## FBlake3::Update

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 61 · function

```
void FBlake3::Update(const FCompositeBuffer & Buffer)
```

AST · строки 61–67

```
63 Перебор — for (const FSharedBuffer& Segment : Buffer.GetSegments())
65   Вызывает Update(Segment.GetData(), Segment.GetSize())
```

<a id="sym-1193959"></a>

## FBlake3::Finalize

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 69 · function

```
FBlake3Hash FBlake3::Finalize() const
```

AST с фрагментами · строки 69–89

```
71 Объявляет — FBlake3Hash Hash;
72 Объявляет — FBlake3Hash::ByteArray& Output = Hash.GetBytes();
73 Операция — static_assert(sizeof(decltype(Output)) == BLAKE3_OUT_LEN, "Mismatch in BLAKE3 hash size.");
74 Объявляет — const blake3_hasher& Hasher = reinterpret_cast<const blake3_hasher&>(HasherBytes);
76 Операция — UE_AUTORTFM_OPEN { blake3_hasher_finalize(&Hasher, Output, BLAKE3_OUT_LEN); }
81 Ветка препроцессора — #if USING_MEMORY_SANITISER
85   Вызывает __msan_unpoison(Output, sizeof(FBlake3Hash::ByteArray))
88 Возвращает Hash
```

<a id="sym-1193960"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 91 · function

```
FBlake3Hash FBlake3::HashBuffer(FMemoryView View)
```

AST · строки 91–96

```
93 Объявляет — FBlake3 Hash;
94 Вызывает Hash.Update(View.GetData(), View.GetSize())
95 Возвращает Hash.Finalize()
```

<a id="sym-1193961"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 98 · function

```
FBlake3Hash FBlake3::HashBuffer(const void * Data,uint64 Size)
```

AST · строки 98–103

```
100 Объявляет — FBlake3 Hash;
101 Вызывает Hash.Update(Data, Size)
102 Возвращает Hash.Finalize()
```

<a id="sym-1193962"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 105 · function

```
FBlake3Hash FBlake3::HashBuffer(const FCompositeBuffer & Buffer)
```

AST · строки 105–110

```
107 Объявляет — FBlake3 Hash;
108 Вызывает Hash.Update(Buffer)
109 Возвращает Hash.Finalize()
```

<a id="sym-1193963"></a>

## operator <<

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 114 · function

```
FArchive & operator <<(FArchive & Ar,FBlake3Hash & Value)
```

Границы Ctags · строки 114–118

```
116 Вызывает Ar.Serialize(Value.GetBytes(), sizeof(decltype(Value.GetBytes())))
117 Возвращает Ar
```

<a id="sym-1193964"></a>

## LexToString

Source/Runtime/Core/Private/Hash/Blake3.cpp, строка 120 · function

```
FString LexToString(const FBlake3Hash & Hash)
```

AST · строки 120–128

```
122 Объявляет — FString Output;
123 Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Output.GetCharArray();
124 Вызывает CharArray.AddUninitialized(sizeof(FBlake3Hash::ByteArray) * 2 + 1)
125 Вызывает UE::String::BytesToHexLower(Hash.GetBytes(), CharArray.GetData())
126 Записывает в CharArray.Last() значение TCHAR('\0')
127 Возвращает Output
```

<a id="sym-1193965"></a>

## UNALIGNED_LOAD64

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 35 · function

```
uint64 UNALIGNED_LOAD64(const char * p)
```

AST · строки 35–39

```
36 Объявляет — uint64 result;
37 Вызывает FPlatformMemory::Memcpy(&result, p, sizeof(result))
38 Возвращает result
```

<a id="sym-1193966"></a>

## UNALIGNED_LOAD32

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 41 · function

```
uint32 UNALIGNED_LOAD32(const char * p)
```

AST · строки 41–45

```
42 Объявляет — uint32 result;
43 Вызывает FPlatformMemory::Memcpy(&result, p, sizeof(result))
44 Возвращает result
```

<a id="sym-1193967"></a>

## Fetch64

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 111 · function

```
uint64 Fetch64(const char * p)
```

AST · строки 111–113

```
112 Возвращает uint64_in_expected_order(UNALIGNED_LOAD64(p))
```

<a id="sym-1193968"></a>

## Fetch32

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 115 · function

```
uint32 Fetch32(const char * p)
```

AST · строки 115–117

```
116 Возвращает uint32_in_expected_order(UNALIGNED_LOAD32(p))
```

<a id="sym-1193969"></a>

## fmix

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 132 · function

```
uint32 fmix(uint32 h)
```

AST · строки 132–140

```
134 Обновляет h операцией ^= с h >> 16
135 Обновляет h операцией *= с 0x85ebca6b
136 Обновляет h операцией ^= с h >> 13
137 Обновляет h операцией *= с 0xc2b2ae35
138 Обновляет h операцией ^= с h >> 16
139 Возвращает h
```

<a id="sym-1193970"></a>

## Rotate32

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 142 · function

```
uint32 Rotate32(uint32 val,int shift)
```

AST · строки 142–145

```
144 Возвращает shift == 0 ? val : ((val >> shift) | (val << (32 - shift)))
```

<a id="sym-1193971"></a>

## SwapValues

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 148 · function

```
void SwapValues(T & a,T & b)
```

AST · строки 148–153

```
150 Объявляет — T c = a;
151 Записывает в a значение b
152 Записывает в b значение c
```

<a id="sym-1193972"></a>

## Mur

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 158 · function

```
uint32 Mur(uint32 a,uint32 h)
```

AST · строки 158–168

```
159 Объявляет — using namespace CityHash_Internal;
162 Обновляет a операцией *= с c1
163 Записывает в a значение Rotate32(a, 17)
164 Обновляет a операцией *= с c2
165 Обновляет h операцией ^= с a
166 Записывает в h значение Rotate32(h, 19)
167 Возвращает h * 5 + 0xe6546b64
```

<a id="sym-1193973"></a>

## Hash32Len13to24

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 170 · function

```
uint32 Hash32Len13to24(const char * s,uint32 len)
```

AST · строки 170–180

```
171 Объявляет — uint32 a = Fetch32(s - 4 + (len >> 1));
172 Объявляет — uint32 b = Fetch32(s + 4);
173 Объявляет — uint32 c = Fetch32(s + len - 8);
174 Объявляет — uint32 d = Fetch32(s + (len >> 1));
175 Объявляет — uint32 e = Fetch32(s);
176 Объявляет — uint32 f = Fetch32(s + len - 4);
177 Объявляет — uint32 h = len;
179 Возвращает fmix(Mur(f, Mur(e, Mur(d, Mur(c, Mur(b, Mur(a, h)))))))
```

<a id="sym-1193974"></a>

## Hash32Len0to4

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 182 · function

```
uint32 Hash32Len0to4(const char * s,uint32 len)
```

AST · строки 182–193

```
183 Объявляет — using namespace CityHash_Internal;
185 Объявляет — uint32 b = 0;
186 Объявляет — uint32 c = 9;
187 Цикл — for (uint32 i = 0; i < len; i++)
188   Объявляет — signed char v = s[i];
189   Записывает в b значение b * c1 + v
190   Обновляет c операцией ^= с b
192 Возвращает fmix(Mur(b, Mur(len, c)))
```

<a id="sym-1193975"></a>

## Hash32Len5to12

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 195 · function

```
uint32 Hash32Len5to12(const char * s,uint32 len)
```

AST · строки 195–201

```
196 Объявляет — uint32 a = len, b = len * 5, c = 9, d = b;
197 Обновляет a операцией += с Fetch32(s)
198 Обновляет b операцией += с Fetch32(s + len - 4)
199 Обновляет c операцией += с Fetch32(s + ((len >> 1) & 4))
200 Возвращает fmix(Mur(c, Mur(b, Mur(a, d))))
```

<a id="sym-1193976"></a>

## CityHash32

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 203 · function

```
uint32 CityHash32(const char * s,uint32 len)
```

AST · строки 203–272

```
204 Объявляет — using namespace CityHash_Internal;
206 Если (len <= 24)
207   Возвращает len <= 12 ? (len <= 4 ? Hash32Len0to4(s, len) : Hash32Len5to12(s, len)) : Hash32Len13to24(s, len)
213 Объявляет — uint32 h = len, g = c1 * len, f = g;
214 Объявляет — uint32 a0 = Rotate32(Fetch32(s + len - 4) * c1, 17) * c2;
215 Объявляет — uint32 a1 = Rotate32(Fetch32(s + len - 8) * c1, 17) * c2;
216 Объявляет — uint32 a2 = Rotate32(Fetch32(s + len - 16) * c1, 17) * c2;
217 Объявляет — uint32 a3 = Rotate32(Fetch32(s + len - 12) * c1, 17) * c2;
218 Объявляет — uint32 a4 = Rotate32(Fetch32(s + len - 20) * c1, 17) * c2;
219 Обновляет h операцией ^= с a0
220 Записывает в h значение Rotate32(h, 19)
221 Записывает в h значение h * 5 + 0xe6546b64
222 Обновляет h операцией ^= с a2
223 Записывает в h значение Rotate32(h, 19)
224 Записывает в h значение h * 5 + 0xe6546b64
225 Обновляет g операцией ^= с a1
226 Записывает в g значение Rotate32(g, 19)
227 Записывает в g значение g * 5 + 0xe6546b64
228 Обновляет g операцией ^= с a3
229 Записывает в g значение Rotate32(g, 19)
230 Записывает в g значение g * 5 + 0xe6546b64
231 Обновляет f операцией += с a4
232 Записывает в f значение Rotate32(f, 19)
233 Записывает в f значение f * 5 + 0xe6546b64
234 Объявляет — uint32 iters = (len - 1) / 20;
235 Тело цикла — do
236   Объявляет — uint32 _a0 = Rotate32(Fetch32(s) * c1, 17) * c2;
237   Объявляет — uint32 _a1 = Fetch32(s + 4);
238   Объявляет — uint32 _a2 = Rotate32(Fetch32(s + 8) * c1, 17) * c2;
239   Объявляет — uint32 _a3 = Rotate32(Fetch32(s + 12) * c1, 17) * c2;
240   Объявляет — uint32 _a4 = Fetch32(s + 16);
241   Обновляет h операцией ^= с _a0
242   Записывает в h значение Rotate32(h, 18)
243   Записывает в h значение h * 5 + 0xe6546b64
244   Обновляет f операцией += с _a1
245   Записывает в f значение Rotate32(f, 19)
246   Записывает в f значение f * c1
247   Обновляет g операцией += с _a2
248   Записывает в g значение Rotate32(g, 18)
249   Записывает в g значение g * 5 + 0xe6546b64
250   Обновляет h операцией ^= с _a3 + _a1
251   Записывает в h значение Rotate32(h, 19)
252   Записывает в h значение h * 5 + 0xe6546b64
253   Обновляет g операцией ^= с _a4
254   Записывает в g значение bswap_32(g) * 5
255   Обновляет h операцией += с _a4 * 5
256   Записывает в h значение bswap_32(h)
257   Обновляет f операцией += с _a0
258   Вызывает PERMUTE3(f, h, g)
259   Обновляет s операцией += с 20
235 Условие продолжения — (--iters != 0)
261 Записывает в g значение Rotate32(g, 11) * c1
262 Записывает в g значение Rotate32(g, 17) * c1
263 Записывает в f значение Rotate32(f, 11) * c1
264 Записывает в f значение Rotate32(f, 17) * c1
265 Записывает в h значение Rotate32(h + g, 19)
266 Записывает в h значение h * 5 + 0xe6546b64
267 Записывает в h значение Rotate32(h, 17) * c1
268 Записывает в h значение Rotate32(h + f, 19)
269 Записывает в h значение h * 5 + 0xe6546b64
270 Записывает в h значение Rotate32(h, 17) * c1
271 Возвращает h
```

<a id="sym-1193977"></a>

## Rotate

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 276 · function

```
uint64 Rotate(uint64 val,int shift)
```

AST · строки 276–279

```
278 Возвращает shift == 0 ? val : ((val >> shift) | (val << (64 - shift)))
```

<a id="sym-1193978"></a>

## ShiftMix

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 281 · function

```
uint64 ShiftMix(uint64 val)
```

AST · строки 281–283

```
282 Возвращает val ^ (val >> 47)
```

<a id="sym-1193979"></a>

## HashLen16

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 285 · function

```
uint64 HashLen16(uint64 u,uint64 v)
```

Возвращает результат CityHash128to64 с аргументами { u, v }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–287

```
286 Возвращает CityHash128to64({ u, v })
```

<a id="sym-1193980"></a>

## HashLen16

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 289 · function

```
uint64 HashLen16(uint64 u,uint64 v,uint64 mul)
```

AST · строки 289–297

```
291 Объявляет — uint64 a = (u ^ v) * mul;
292 Обновляет a операцией ^= с (a >> 47)
293 Объявляет — uint64 b = (v ^ a) * mul;
294 Обновляет b операцией ^= с (b >> 47)
295 Обновляет b операцией *= с mul
296 Возвращает b
```

<a id="sym-1193981"></a>

## HashLen0to16

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 299 · function

```
uint64 HashLen0to16(const char * s,uint32 len)
```

AST · строки 299–324

```
300 Объявляет — using namespace CityHash_Internal;
302 Если (len >= 8)
303   Объявляет — uint64 mul = k2 + len * 2;
304   Объявляет — uint64 a = Fetch64(s) + k2;
305   Объявляет — uint64 b = Fetch64(s + len - 8);
306   Объявляет — uint64 c = Rotate(b, 37) * mul + a;
307   Объявляет — uint64 d = (Rotate(a, 25) + b) * mul;
308   Возвращает HashLen16(c, d, mul)
310 Если (len >= 4)
311   Объявляет — uint64 mul = k2 + len * 2;
312   Объявляет — uint64 a = Fetch32(s);
313   Возвращает HashLen16(len + (a << 3), Fetch32(s + len - 4), mul)
315 Если (len > 0)
316   Объявляет — uint8 a = s[0];
317   Объявляет — uint8 b = s[len >> 1];
318   Объявляет — uint8 c = s[len - 1];
319   Объявляет — uint32 y = static_cast<uint32>(a) + (static_cast<uint32>(b) << 8);
320   Объявляет — uint32 z = len + (static_cast<uint32>(c) << 2);
321   Возвращает ShiftMix(y * k2 ^ z * k0) * k2
323 Возвращает k2
```

<a id="sym-1193982"></a>

## HashLen17to32

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 328 · function

```
uint64 HashLen17to32(const char * s,uint32 len)
```

AST · строки 328–338

```
329 Объявляет — using namespace CityHash_Internal;
331 Объявляет — uint64 mul = k2 + len * 2;
332 Объявляет — uint64 a = Fetch64(s) * k1;
333 Объявляет — uint64 b = Fetch64(s + 8);
334 Объявляет — uint64 c = Fetch64(s + len - 8) * mul;
335 Объявляет — uint64 d = Fetch64(s + len - 16) * k2;
336 Возвращает HashLen16(Rotate(a + b, 43) + Rotate(c, 30) + d, a + Rotate(b + k2, 18) + c, mul)
```

<a id="sym-1193983"></a>

## WeakHashLen32WithSeeds

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 342 · function

```
Uint128_64 WeakHashLen32WithSeeds(uint64 w,uint64 x,uint64 y,uint64 z,uint64 a,uint64 b)
```

AST · строки 342–351

```
344 Обновляет a операцией += с w
345 Записывает в b значение Rotate(b + a + z, 21)
346 Объявляет — uint64 c = a;
347 Обновляет a операцией += с x
348 Обновляет a операцией += с y
349 Обновляет b операцией += с Rotate(a, 44)
350 Возвращает { (a + z), (b + c) }
```

<a id="sym-1193984"></a>

## WeakHashLen32WithSeeds

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 354 · function

```
Uint128_64 WeakHashLen32WithSeeds(const char * s,uint64 a,uint64 b)
```

AST · строки 354–362

```
356 Возвращает WeakHashLen32WithSeeds(Fetch64(s), Fetch64(s + 8), Fetch64(s + 16), Fetch64(s + 24), a, b)
```

<a id="sym-1193985"></a>

## HashLen33to64

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 365 · function

```
uint64 HashLen33to64(const char * s,uint32 len)
```

AST · строки 365–386

```
366 Объявляет — using namespace CityHash_Internal;
368 Объявляет — uint64 mul = k2 + len * 2;
369 Объявляет — uint64 a = Fetch64(s) * k2;
370 Объявляет — uint64 b = Fetch64(s + 8);
371 Объявляет — uint64 c = Fetch64(s + len - 24);
372 Объявляет — uint64 d = Fetch64(s + len - 32);
373 Объявляет — uint64 e = Fetch64(s + 16) * k2;
374 Объявляет — uint64 f = Fetch64(s + 24) * 9;
375 Объявляет — uint64 g = Fetch64(s + len - 8);
376 Объявляет — uint64 h = Fetch64(s + len - 16) * mul;
377 Объявляет — uint64 u = Rotate(a + g, 43) + (Rotate(b, 30) + c) * 9;
378 Объявляет — uint64 v = ((a + g) ^ d) + f + 1;
379 Объявляет — uint64 w = bswap_64((u + v) * mul) + h;
380 Объявляет — uint64 x = Rotate(e + f, 42) + c;
381 Объявляет — uint64 y = (bswap_64((v + w) * mul) + g) * mul;
382 Объявляет — uint64 z = e + f + c;
383 Записывает в a значение bswap_64((x + z) * mul + y) + b
384 Записывает в b значение ShiftMix((z + a) * mul + d + h) * mul
385 Возвращает b + x
```

<a id="sym-1193986"></a>

## CityHash64

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 388 · function

```
uint64 CityHash64(const char * s,uint32 len)
```

AST · строки 388–428

```
389 Объявляет — using namespace CityHash_Internal;
391 Если (len <= 32)
392   Если (len <= 16)
393     Возвращает HashLen0to16(s, len)
395   Иначе
396     Возвращает HashLen17to32(s, len)
399 Иначе
399   Если (len <= 64)
400     Возвращает HashLen33to64(s, len)
405 Объявляет — uint64 x = Fetch64(s + len - 40);
406 Объявляет — uint64 y = Fetch64(s + len - 16) + Fetch64(s + len - 56);
407 Объявляет — uint64 z = HashLen16(Fetch64(s + len - 48) + len, Fetch64(s + len - 24));
408 Объявляет — Uint128_64 v = WeakHashLen32WithSeeds(s + len - 64, len, z);
409 Объявляет — Uint128_64 w = WeakHashLen32WithSeeds(s + len - 32, y + k1, x);
410 Записывает в x значение x * k1 + Fetch64(s)
413 Записывает в len значение (len - 1) & ~static_cast<uint32>(63)
414 Тело цикла — do
415   Записывает в x значение Rotate(x + y + v.lo + Fetch64(s + 8), 37) * k1
416   Записывает в y значение Rotate(y + v.hi + Fetch64(s + 48), 42) * k1
417   Обновляет x операцией ^= с w.hi
418   Обновляет y операцией += с v.lo + Fetch64(s + 40)
419   Записывает в z значение Rotate(z + w.lo, 33) * k1
420   Записывает в v значение WeakHashLen32WithSeeds(s, v.hi * k1, x + w.lo)
421   Записывает в w значение WeakHashLen32WithSeeds(s + 32, z + w.hi, y + Fetch64(s + 16))
422   Вызывает SwapValues(z, x)
423   Обновляет s операцией += с 64
424   Обновляет len операцией -= с 64
414 Условие продолжения — (len != 0)
426 Возвращает HashLen16(HashLen16(v.lo, w.lo) + ShiftMix(y) * k1 + z, HashLen16(v.hi, w.hi) + x)
```

<a id="sym-1193987"></a>

## CityHash64WithSeed

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 430 · function

```
uint64 CityHash64WithSeed(const char * s,uint32 len,uint64 seed)
```

AST · строки 430–434

```
431 Объявляет — using namespace CityHash_Internal;
433 Возвращает CityHash64WithSeeds(s, len, k2, seed)
```

<a id="sym-1193988"></a>

## CityHash64WithSeeds

Source/Runtime/Core/Private/Hash/CityHash.cpp, строка 436 · function

```
uint64 CityHash64WithSeeds(const char * s,uint32 len,uint64 seed0,uint64 seed1)
```

AST · строки 436–440

```
437 Объявляет — using namespace CityHash_Internal;
439 Возвращает HashLen16(CityHash64(s, len) - seed0, seed1)
```

<a id="sym-1193989"></a>

## PrivateHashBufferChunked

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 21 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END HashType PrivateHashBufferChunked(const FMemoryView View,const uint64 ChunkSize)
```

AST · строки 21–44

```
23 Если (View.GetSize() <= ChunkSize || ChunkSize == 0)
25   Возвращает HashType::HashBuffer(View)
29 Объявляет — const int32 ChunkCount = IntCastChecked<int32>((View.GetSize() + ChunkSize - 1) / ChunkSize);
31 Объявляет — TArray<TStaticArray<uint8, sizeof(HashType)>, TInlineAllocator<64>> ChunkHashes;
32 Вызывает ChunkHashes.AddZeroed(ChunkCount + 1)
34 Вызывает ParallelFor(TEXT("XxHash.PF"), ChunkCount, 1, [View, ChunkSize, &ChunkHashes](const int32 Index) { FMemoryView ChunkView = View.Mid(Index * ChunkSize, ChunkSize); HashType::HashBuffer(ChunkView).ToByteArray((uint8(&)[sizeof(HashType)])ChunkHashes[Index]); })
40 Операция — static_assert(sizeof(uint64) <= sizeof(HashType));
41 Вызывает FPlatformMemory::WriteUnaligned(&ChunkHashes.Last(), INTEL_ORDER64(View.GetSize()))
43 Возвращает HashType::HashBuffer(ChunkHashes.GetData(), ChunkCount * sizeof(HashType) + sizeof(uint64))
```

<a id="sym-1193990"></a>

## PrivateHashBufferChunked::__anon3c3c54f20102

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 35 · function

```
PrivateHashBufferChunked::__anon3c3c54f20102(const int32 Index)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [View, ChunkSize, &ChunkHashes]
36 Объявляет — FMemoryView ChunkView = View.Mid(Index * ChunkSize, ChunkSize);
37 Вызывает HashType::HashBuffer(ChunkView).ToByteArray((uint8(&)[sizeof(HashType)])ChunkHashes[Index])
```

<a id="sym-1193991"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 46 · function

```
FXxHash64 FXxHash64::HashBuffer(FMemoryView View)
```

AST · строки 46–49

```
48 Возвращает {XXH3_64bits(View.GetData(), View.GetSize())}
```

<a id="sym-1193992"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 51 · function

```
FXxHash64 FXxHash64::HashBuffer(const void * Data,uint64 Size)
```

AST · строки 51–54

```
53 Возвращает {XXH3_64bits(Data, Size)}
```

<a id="sym-1193993"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 56 · function

```
FXxHash64 FXxHash64::HashBuffer(const FCompositeBuffer & Buffer)
```

AST · строки 56–61

```
58 Объявляет — FXxHash64Builder Builder;
59 Вызывает Builder.Update(Buffer)
60 Возвращает Builder.Finalize()
```

<a id="sym-1193994"></a>

## FXxHash64::HashBufferChunked

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 63 · function

```
FXxHash64 FXxHash64::HashBufferChunked(const FMemoryView View,const uint64 ChunkSize)
```

AST · строки 63–66

```
65 Возвращает PrivateHashBufferChunked<FXxHash64>(View, ChunkSize)
```

<a id="sym-1193995"></a>

## FXxHash64::HashBufferChunked

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 68 · function

```
FXxHash64 FXxHash64::HashBufferChunked(const void * Data,uint64 Size,uint64 ChunkSize)
```

AST · строки 68–71

```
70 Возвращает PrivateHashBufferChunked<FXxHash64>(FMemoryView(Data, Size), ChunkSize)
```

<a id="sym-1193996"></a>

## FXxHash64::ToString

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 73 · function

```
FString FXxHash64::ToString() const
```

AST · строки 73–78

```
75 Объявляет — FString Out;
76 Вызывает AppendString(Out)
77 Возвращает Out
```

<a id="sym-1193997"></a>

## FXxHash64::FromString

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 80 · function

```
void FXxHash64::FromString(FStringView Src)
```

AST · строки 80–86

```
82 Вызывает check(Src.Len() == GetStringLen())
83 Объявляет — uint8 Bytes[sizeof(Hash)];
84 Вызывает UE::String::HexToBytes(Src, Bytes)
85 Записывает в *this значение FromByteArray(Bytes)
```

<a id="sym-1193998"></a>

## FXxHash64::AppendString

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 88 · function

```
void FXxHash64::AppendString(FString & Out) const
```

AST · строки 88–93

```
90 Объявляет — uint8 Bytes[sizeof(Hash)];
91 Вызывает ToByteArray(Bytes)
92 Вызывает BytesToHex(Bytes, sizeof(Bytes), Out)
```

<a id="sym-1193999"></a>

## LexToString

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 95 · function

```
FString LexToString(const FXxHash64 & InHash)
```

Возвращает результат InHash.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает InHash.ToString()
```

<a id="sym-1194000"></a>

## LexFromString

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 100 · function

```
void LexFromString(FXxHash64 & InHash,const TCHAR * InString)
```

Передаёт управление InHash.FromString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает InHash.FromString(InString)
```

