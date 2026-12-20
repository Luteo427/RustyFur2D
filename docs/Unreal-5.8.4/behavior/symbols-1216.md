# Записи 1215001–1216000

[По модулям](README.md) · [Предыдущий том](symbols-1215.md) · [Следующий том](symbols-1217.md)

<a id="sym-1215001"></a>

## FLowLevelMemTracker::GetTagClosestEnumTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 671 · prototype

```
ELLMTag FLowLevelMemTracker::GetTagClosestEnumTag(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192491)

Комментарий исходника

```
Return the ELLMTag of closest parent (including possibly TagData) which has true==GetTagIsEnumTag
For FName tags with no ELLMTag parent, they will return ELLMTag::CustomName.
```

<a id="sym-1215002"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 674 · prototype

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,ELLMTag Tag,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192494)

Комментарий исходника

```
Get the amount of memory for an ELLMTag from the given tracker.
```

<a id="sym-1215003"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 677 · prototype

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,const UE::LLMPrivate::FTagData * TagData,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192492)

Комментарий исходника

```
Get the amount of memory for a FTagData from the given tracker.
```

<a id="sym-1215004"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 679 · prototype

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192493)

<a id="sym-1215005"></a>

## FLowLevelMemTracker::SetTagAmountForTracker

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 682 · prototype

```
void FLowLevelMemTracker::SetTagAmountForTracker(ELLMTracker Tracker,ELLMTag Tag,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192495)

Комментарий исходника

```
Set the amount of memory for an ELLMTag for a given tracker and optionally update the total tracked memory.
```

<a id="sym-1215006"></a>

## FLowLevelMemTracker::SetTagAmountForTracker

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 685 · prototype

```
void FLowLevelMemTracker::SetTagAmountForTracker(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192496)

Комментарий исходника

```
Set the amount of memory for an tag name for a given tracker and optionally update the total tracked memory.
```

<a id="sym-1215007"></a>

## FLowLevelMemTracker::DumpTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 688 · prototype

```
uint64 FLowLevelMemTracker::DumpTag(ELLMTracker Tracker,const char * FileName,int LineNumber)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192498)

Комментарий исходника

```
Dump the display name of the current TagData for the given tracker to the output.
```

<a id="sym-1215008"></a>

## FLowLevelMemTracker::PublishDataSingleFrame

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 691 · prototype

```
void FLowLevelMemTracker::PublishDataSingleFrame()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192499)

Комментарий исходника

```
Publishes the active LLM stats in the active frame, useful for single targeted LLM snapshots.
```

<a id="sym-1215009"></a>

## FLowLevelMemTracker::DumpToLog

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 698 · prototype

```
void FLowLevelMemTracker::DumpToLog(EDumpFormat DumpFormat=EDumpFormat::PlainText,FOutputDevice * OutputDevice=nullptr,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192419)

<a id="sym-1215010"></a>

## FLowLevelMemTracker::OnPreFork

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 700 · prototype

```
void FLowLevelMemTracker::OnPreFork()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192459)

<a id="sym-1215011"></a>

## FLowLevelMemTracker::IsInitialized

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 702 · prototype

```
bool FLowLevelMemTracker::IsInitialized() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192456)

<a id="sym-1215012"></a>

## FLowLevelMemTracker::IsConfigured

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 703 · prototype

```
bool FLowLevelMemTracker::IsConfigured() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192457)

<a id="sym-1215013"></a>

## FLowLevelMemTracker::BootstrapInitialise

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 712 · prototype

```
void FLowLevelMemTracker::BootstrapInitialise()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192458)

Комментарий исходника

```
Initialize the data required for tracking allocations if it has not already been done.
This can occur after construction of the singleton FLowLevelMemTracker. 
This function is called automatically by any LLM function that requires it, but can also be triggered
by external systems that need to carefully manage static initialization order.
BootstrapInitialize does NOT make GetTagUniqueName available; that requires FinishInitialize.
```

<a id="sym-1215014"></a>

## FLowLevelMemTracker::FinishInitialise

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 720 · prototype

```
void FLowLevelMemTracker::FinishInitialise()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192477)

Комментарий исходника

```
Finish initialization if not already done. Calls BootstrapInitialise if necessary. After being called,
all functions in LLM including those returning FNames are available.
This function should be called as soon as possible after FNames are available so that other tracking
systems reliant on LLM's FName data can start tracking as soon as possible.
```

<a id="sym-1215015"></a>

## FLowLevelMemTracker::GetGlobals

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 723 · prototype

```
UE::LLMPrivate::FLLMGlobals * FLowLevelMemTracker::GetGlobals()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193065)

<a id="sym-1215016"></a>

## FLowLevelMemTracker::GetGlobals

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 724 · prototype

```
const UE::LLMPrivate::FLLMGlobals * FLowLevelMemTracker::GetGlobals() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193066)

<a id="sym-1215017"></a>

## FLowLevelMemTracker::TryEnterEnabled

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 733 · prototype

```
bool FLowLevelMemTracker::TryEnterEnabled(UE::LLMPrivate::FEnableStateScopeLock & ScopeLock)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192415) · [вариант 2](symbols-1193.md#sym-1192417)

Комментарий исходника

```
A function that returns IsEnabled(), but also enters a lock if current state is NotYetKnown and therefore might
change if the main thread calls ProcessCommandLine and commandline specifies that LLM should disable itself.
The lock is only needed on platforms with PLATFORM_HAS_MULTITHREADED_PREMAIN; other platforms are not
multithreaded until after ProcessCommandLine is called. This function is only necessary on handlers for new
and delete (OnLowLevelAlloc, etc), since those are the only functions that can be called from other threads
before ProcessCommandLine.
```

<a id="sym-1215018"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 745 · prototype

```
FLLMScope::FLLMScope(FName TagName,bool bIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192582)

<a id="sym-1215019"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 746 · prototype

```
FLLMScope::FLLMScope(ELLMTag TagEnum,bool bIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192579)

<a id="sym-1215020"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 747 · prototype

```
FLLMScope::FLLMScope(const UE::LLMPrivate::FTagData * TagData,bool bIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192585)

<a id="sym-1215021"></a>

## FLLMScope::~FLLMScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 748 · function

```
FLLMScope::~FLLMScope()
```

AST · строки 748–754

```
750 Если (bEnabled)
752   Вызывает Destruct()
```

<a id="sym-1215022"></a>

## FLLMScope::Destruct

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 757 · prototype

```
void FLLMScope::Destruct()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192590)

<a id="sym-1215023"></a>

## FLLMScope::DestructInTheOpen

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 758 · prototype

```
AUTORTFM_DISABLE void FLLMScope::DestructInTheOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215024"></a>

## FLLMScope::Init

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 760 · prototype

```
void FLLMScope::Init(ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride,ShouldEnableType && ShouldEnable,OnEnabledType && OnEnable)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192588)

<a id="sym-1215025"></a>

## ILLMDynamicTagConstructor::~ILLMDynamicTagConstructor

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 777 · prototype

```
ILLMDynamicTagConstructor::~ILLMDynamicTagConstructor()
```

Явное объявление · строки 777–777

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215026"></a>

## ILLMDynamicTagConstructor::GetStatName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 778 · function

```
FString ILLMDynamicTagConstructor::GetStatName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает FString()
```

<a id="sym-1215027"></a>

## ILLMDynamicTagConstructor::NeedsStatConstruction

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 782 · function

```
bool ILLMDynamicTagConstructor::NeedsStatConstruction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 782–785

```
784 Возвращает true
```

<a id="sym-1215028"></a>

## FLLMDynamicTagConstructorStatString::FLLMDynamicTagConstructorStatString

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 792 · function

```
FLLMDynamicTagConstructorStatString::FLLMDynamicTagConstructorStatString(FString InStatName)
```

AST · строки 792–792

```
792 Инициализирует — : StatName(MoveTemp(InStatName))
792 Пустое тело функции.
```

<a id="sym-1215029"></a>

## FLLMDynamicTagConstructorStatString::GetStatName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 793 · function

```
FString FLLMDynamicTagConstructorStatString::GetStatName() const
```

AST · строки 793–793

```
793 Возвращает StatName
```

<a id="sym-1215030"></a>

## FLLMScopeDynamic::FLLMScopeDynamic

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 806 · function

```
FLLMScopeDynamic::FLLMScopeDynamic(ELLMTracker InTracker,ELLMTagSet InTagSet)
```

AST · строки 806–812

```
808 Если (FLowLevelMemTracker::IsEnabled())
810   Вызывает Init(InTracker, InTagSet)
```

<a id="sym-1215031"></a>

## FLLMScopeDynamic::IsEnabled

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 813 · function

```
bool FLLMScopeDynamic::IsEnabled() const
```

AST · строки 813–813

```
813 Возвращает bEnabled
```

<a id="sym-1215032"></a>

## FLLMScopeDynamic::TryFindTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 814 · prototype

```
bool FLLMScopeDynamic::TryFindTag(FName UniqueName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192594)

<a id="sym-1215033"></a>

## FLLMScopeDynamic::TryAddTagAndActivate

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 815 · prototype

```
bool FLLMScopeDynamic::TryAddTagAndActivate(FName UniqueName,const ILLMDynamicTagConstructor & Constructor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192595)

<a id="sym-1215034"></a>

## FLLMScopeDynamic::Activate

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 816 · prototype

```
void FLLMScopeDynamic::Activate()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192596)

<a id="sym-1215035"></a>

## FLLMScopeDynamic::~FLLMScopeDynamic

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 818 · function

```
FLLMScopeDynamic::~FLLMScopeDynamic()
```

AST · строки 818–824

```
820 Если (bEnabled)
822   Вызывает Destruct()
```

<a id="sym-1215036"></a>

## FLLMScopeDynamic::Init

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 827 · prototype

```
void FLLMScopeDynamic::Init(ELLMTracker InTracker,ELLMTagSet InTagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192592)

<a id="sym-1215037"></a>

## FLLMScopeDynamic::Destruct

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 828 · prototype

```
void FLLMScopeDynamic::Destruct()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192597)

<a id="sym-1215038"></a>

## FLLMScopeDynamic::DestructInTheOpen

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 829 · prototype

```
AUTORTFM_DISABLE void FLLMScopeDynamic::DestructInTheOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215039"></a>

## FLLMPauseScope::FLLMPauseScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 843 · prototype

```
FLLMPauseScope::FLLMPauseScope(FName TagName,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192599)

<a id="sym-1215040"></a>

## FLLMPauseScope::FLLMPauseScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 844 · prototype

```
FLLMPauseScope::FLLMPauseScope(ELLMTag TagEnum,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192600)

<a id="sym-1215041"></a>

## FLLMPauseScope::~FLLMPauseScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 845 · function

```
FLLMPauseScope::~FLLMPauseScope()
```

AST · строки 845–851

```
847 Если (bEnabled)
849   Вызывает Destruct()
```

<a id="sym-1215042"></a>

## FLLMPauseScope::Init

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 853 · prototype

```
void FLLMPauseScope::Init(FName TagName,ELLMTag EnumTag,bool bIsEnumTag,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192601)

<a id="sym-1215043"></a>

## FLLMPauseScope::Destruct

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 855 · prototype

```
void FLLMPauseScope::Destruct()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192603)

<a id="sym-1215044"></a>

## FLLMPauseScope::DestructInTheOpen

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 856 · prototype

```
AUTORTFM_DISABLE void FLLMPauseScope::DestructInTheOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215045"></a>

## FLLMClearScope::FLLMClearScope

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 868 · prototype

```
FLLMClearScope::FLLMClearScope(ELLMTagSet InTagSet,ELLMTracker InTracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192605)

<a id="sym-1215046"></a>

## FLLMScopeFromPtr::FLLMScopeFromPtr

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 875 · prototype

```
FLLMScopeFromPtr::FLLMScopeFromPtr(void * Ptr,ELLMTracker Tracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192606)

<a id="sym-1215047"></a>

## FLLMScopeFromPtr::~FLLMScopeFromPtr

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 876 · function

```
FLLMScopeFromPtr::~FLLMScopeFromPtr()
```

AST · строки 876–882

```
878 Если (bEnabled)
880   Вызывает Destruct()
```

<a id="sym-1215048"></a>

## FLLMScopeFromPtr::Destruct

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 885 · prototype

```
void FLLMScopeFromPtr::Destruct()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192608)

<a id="sym-1215049"></a>

## FLLMScopeFromPtr::DestructInTheOpen

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 886 · prototype

```
AUTORTFM_DISABLE void FLLMScopeFromPtr::DestructInTheOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215050"></a>

## FLLMTagDeclaration::FLLMTagDeclaration

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 898 · prototype

```
FLLMTagDeclaration::FLLMTagDeclaration(const TCHAR * InCPPName,const FName InDisplayName=NAME_None,FName InParentTagName=NAME_None,FName InStatName=NAME_None,FName InSummaryStatName=NAME_None,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192610)

<a id="sym-1215051"></a>

## FLLMTagDeclaration::GetUniqueName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 899 · function

```
FName FLLMTagDeclaration::GetUniqueName() const
```

AST · строки 899–899

```
899 Возвращает UniqueName
```

<a id="sym-1215052"></a>

## FLLMTagDeclaration::AddCreationCallback

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 904 · prototype

```
void FLLMTagDeclaration::AddCreationCallback(FCreationCallback InCallback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192614)

<a id="sym-1215053"></a>

## FLLMTagDeclaration::ClearCreationCallbacks

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 905 · prototype

```
void FLLMTagDeclaration::ClearCreationCallbacks()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192615)

<a id="sym-1215054"></a>

## FLLMTagDeclaration::GetCreationCallbacks

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 906 · prototype

```
TArrayView<FCreationCallback> FLLMTagDeclaration::GetCreationCallbacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215055"></a>

## FLLMTagDeclaration::GetList

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 907 · prototype

```
FLLMTagDeclaration * FLLMTagDeclaration::GetList()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192617)

<a id="sym-1215056"></a>

## FLLMTagDeclaration::Register

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 909 · prototype

```
void FLLMTagDeclaration::Register()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192618)

<a id="sym-1215057"></a>

## FLLMTagDeclaration::ConstructUniqueName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 912 · prototype

```
void FLLMTagDeclaration::ConstructUniqueName()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192611)

<a id="sym-1215058"></a>

## FLowLevelMemTracker::IsEnabled

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 935 · function

```
bool FLowLevelMemTracker::IsEnabled()
```

Результат определяет оператор != для левого операнда EnabledState и правого операнда UE::LLMPrivate::EEnabled::Disabled.

AST · строки 935–938

```
937 Возвращает EnabledState != UE::LLMPrivate::EEnabled::Disabled
```

<a id="sym-1215059"></a>

## AnsiMalloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 18 · prototype

```
void * AnsiMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193168)

Комментарий исходника

```
AnsiMalloc API: Malloc

Functions in the AnsiMalloc API provide allocations from c++ or operating system allocations functions
without going through an intermediate heap manager.
These allocations are tracked in Unreal's memory trackers.
As usual with allocation functions, AnsiRealloc and AnsiFree should only be called on nullptr or on pointers
returned from AnsiMalloc or AnsiRealloc.
```

<a id="sym-1215060"></a>

## AnsiRealloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 20 · prototype

```
void * AnsiRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193169)

Комментарий исходника

```
AnsiMalloc API: Realloc. @see AnsiMalloc.
```

<a id="sym-1215061"></a>

## AnsiFree

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 22 · prototype

```
void AnsiFree(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193170)

Комментарий исходника

```
AnsiMalloc API: Free. @see AnsiMalloc.
```

<a id="sym-1215062"></a>

## AnsiMallocUntracked

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 39 · prototype

```
void * AnsiMallocUntracked(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193171)

Комментарий исходника

```
AnsiMallocUntracked API: Malloc

Functions in the AnsiMallocUntracked API provide allocations from c++ or operating system allocations functions
without going through an intermediate heap manager.
Unlike AnsiMalloc API, these allocations are NOT tracked in Unreal's memory trackers.
As usual with allocation functions, AnsiReallocUntracked and AnsiFreeUntracked should only be called on nullptr or
on pointers returned from AnsiMallocUntracked or AnsiReallocUntracked.

This API exists only for cases where attempting to track the allocations causes a conflict. We prefer all
allocations to be tracked so memory usage can be analyzed, so if no conflict exists or it can be worked around,
callers should use AnsiMalloc API instead.

Callsites using the AnsiMallocUntracked API should document the conflict.
```

<a id="sym-1215063"></a>

## AnsiReallocUntracked

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 41 · prototype

```
void * AnsiReallocUntracked(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193172)

Комментарий исходника

```
AnsiMallocUntracked API: Realloc. @see AnsiMallocUntracked.
```

<a id="sym-1215064"></a>

## AnsiFreeUntracked

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 43 · prototype

```
void AnsiFreeUntracked(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193173)

Комментарий исходника

```
AnsiMallocUntracked API: Free. @see AnsiMallocUntracked.
```

<a id="sym-1215065"></a>

## FMallocAnsi::FMallocAnsi

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 56 · prototype

```
FMallocAnsi::FMallocAnsi()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193177)

Комментарий исходника

```
Constructor enabling low fragmentation heap on platforms supporting it.
```

<a id="sym-1215066"></a>

## FMallocAnsi::Malloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 59 · prototype

```
void * FMallocAnsi::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193179)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215067"></a>

## FMallocAnsi::TryMalloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 61 · prototype

```
void * FMallocAnsi::TryMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193178)

<a id="sym-1215068"></a>

## FMallocAnsi::Realloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 63 · prototype

```
void * FMallocAnsi::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193181)

<a id="sym-1215069"></a>

## FMallocAnsi::TryRealloc

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 65 · prototype

```
void * FMallocAnsi::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193180)

<a id="sym-1215070"></a>

## FMallocAnsi::Free

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 67 · prototype

```
void FMallocAnsi::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193182)

<a id="sym-1215071"></a>

## FMallocAnsi::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 69 · prototype

```
bool FMallocAnsi::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193183)

<a id="sym-1215072"></a>

## FMallocAnsi::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 77 · prototype

```
bool FMallocAnsi::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193184)

Комментарий исходника

```
Returns if the allocator is guaranteed to be thread-safe and therefore
doesn't need a unnecessary thread-safety wrapper around it.

@return true as we're using system allocator
```

<a id="sym-1215073"></a>

## FMallocAnsi::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 82 · prototype

```
bool FMallocAnsi::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193185)

Комментарий исходника

```
Validates the allocator's heap
```

<a id="sym-1215074"></a>

## FMallocAnsi::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocAnsi.h, строка 84 · function

```
const TCHAR * FMallocAnsi::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "ANSI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает TEXT("ANSI")
```

<a id="sym-1215075"></a>

## FMallocBinned::FFreePageBlock::FFreePageBlock

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 138 · function

```
FMallocBinned::FFreePageBlock::FFreePageBlock()
```

AST · строки 138–142

```
140 Записывает в Ptr значение nullptr
141 Записывает в ByteSize значение 0
```

<a id="sym-1215076"></a>

## FMallocBinned::FPoolTable::FPoolTable

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 180 · function

```
FMallocBinned::FPoolTable::FPoolTable()
```

AST · строки 180–196

```
181 Инициализирует — : FirstPool(nullptr) , ExhaustedPool(nullptr) , BlockSize(0) #if STATS , NumActivePools(0) , MaxActivePools(0) , ActiveRequests(0) , MaxActiveRequests(0) , MinRequest(0) , MaxRequest(0) , TotalRequests(0) , TotalWaste(0)
194 Пустое тело функции.
```

<a id="sym-1215077"></a>

## FMallocBinned::FMallocBinned

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 280 · prototype

```
FMallocBinned::FMallocBinned(uint32 InPageSize,uint64 AddressLimit)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193242)

Комментарий исходника

```
FMalloc interface.
InPageSize - First parameter is page size, all allocs from BinnedAllocFromOS() MUST be aligned to this size
AddressLimit - Second parameter is estimate of the range of addresses expected to be returns by BinnedAllocFromOS(). Binned
Malloc will adjust its internal structures to make lookups for memory allocations O(1) for this range.
It is ok to go outside this range, lookups will just be a little slower
```

<a id="sym-1215078"></a>

## FMallocBinned::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 282 · prototype

```
void FMallocBinned::InitializeStatsMetadata()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193241)

<a id="sym-1215079"></a>

## FMallocBinned::~FMallocBinned

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 284 · prototype

```
FMallocBinned::~FMallocBinned()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193243)

<a id="sym-1215080"></a>

## FMallocBinned::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 290 · prototype

```
bool FMallocBinned::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193244)

Комментарий исходника

```
Returns if the allocator is guaranteed to be thread-safe and therefore
doesn't need a unnecessary thread-safety wrapper around it.
```

<a id="sym-1215081"></a>

## FMallocBinned::Malloc

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 295 · prototype

```
void * FMallocBinned::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193245)

Комментарий исходника

```
Malloc
```

<a id="sym-1215082"></a>

## FMallocBinned::Realloc

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 300 · prototype

```
void * FMallocBinned::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193246)

Комментарий исходника

```
Realloc
```

<a id="sym-1215083"></a>

## FMallocBinned::Free

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 305 · prototype

```
void FMallocBinned::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193247)

Комментарий исходника

```
Free
```

<a id="sym-1215084"></a>

## FMallocBinned::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 314 · prototype

```
bool FMallocBinned::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193248)

Комментарий исходника

```
If possible determine the size of the memory allocated at the given address

@param Original - Pointer to memory we are checking the size of
@param SizeOut - If possible, this value is set to the size of the passed in pointer
@return true if succeeded
```

<a id="sym-1215085"></a>

## FMallocBinned::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 316 · prototype

```
SIZE_T FMallocBinned::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193249)

<a id="sym-1215086"></a>

## FMallocBinned::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 321 · prototype

```
bool FMallocBinned::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193250)

Комментарий исходника

```
Validates the allocator's heap
```

<a id="sym-1215087"></a>

## FMallocBinned::UpdateStats

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 324 · prototype

```
void FMallocBinned::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193251)

Комментарий исходника

```
Called once per frame, gathers and sets all memory allocator statistics into the corresponding stats. MUST BE THREAD SAFE.
```

<a id="sym-1215088"></a>

## FMallocBinned::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 327 · prototype

```
void FMallocBinned::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193240)

Комментарий исходника

```
Writes allocator stats from the last update into the specified destination.
```

<a id="sym-1215089"></a>

## FMallocBinned::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 334 · prototype

```
void FMallocBinned::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193252)

Комментарий исходника

```
Dumps allocator stats to an output device. Subclasses should override to add additional info

@param Ar	[in] Output device
```

<a id="sym-1215090"></a>

## FMallocBinned::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocBinned.h, строка 336 · prototype

```
const TCHAR * FMallocBinned::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193253)

<a id="sym-1215091"></a>

## FMallocBinned2::FPoolInfo::FPoolInfo

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 89 · prototype

```
FMallocBinned2::FPoolInfo::FPoolInfo()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193258)

<a id="sym-1215092"></a>

## FMallocBinned2::FPoolInfo::CheckCanary

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 91 · prototype

```
void FMallocBinned2::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193259)

<a id="sym-1215093"></a>

## FMallocBinned2::FPoolInfo::SetCanary

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 92 · prototype

```
void FMallocBinned2::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuaranteedToBeNew)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193260)

<a id="sym-1215094"></a>

## FMallocBinned2::FPoolInfo::HasFreeBin

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 94 · prototype

```
bool FMallocBinned2::FPoolInfo::HasFreeBin() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193261)

<a id="sym-1215095"></a>

## FMallocBinned2::FPoolInfo::AllocateBin

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 95 · prototype

```
void * FMallocBinned2::FPoolInfo::AllocateBin(uint32 BinSize)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193262)

<a id="sym-1215096"></a>

## FMallocBinned2::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 97 · prototype

```
SIZE_T FMallocBinned2::FPoolInfo::GetOSRequestedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193263)

<a id="sym-1215097"></a>

## FMallocBinned2::FPoolInfo::GetOsAllocatedBytes

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 98 · prototype

```
SIZE_T FMallocBinned2::FPoolInfo::GetOsAllocatedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193264)

<a id="sym-1215098"></a>

## FMallocBinned2::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 99 · prototype

```
void FMallocBinned2::FPoolInfo::SetOSAllocationSizes(SIZE_T InRequestedBytes,UPTRINT InAllocatedBytes)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193265)

<a id="sym-1215099"></a>

## FMallocBinned2::FPoolInfo::Link

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 101 · prototype

```
void FMallocBinned2::FPoolInfo::Link(FPoolInfo * & PrevNext)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193266)

<a id="sym-1215100"></a>

## FMallocBinned2::FPoolInfo::Unlink

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 102 · prototype

```
void FMallocBinned2::FPoolInfo::Unlink()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193267)

<a id="sym-1215101"></a>

## FMallocBinned2::FPoolInfo::ExhaustPoolIfNecessary

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 105 · prototype

```
void FMallocBinned2::FPoolInfo::ExhaustPoolIfNecessary()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193268)

<a id="sym-1215102"></a>

## FMallocBinned2::FFreeBlock::FFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 115 · function

```
FMallocBinned2::FFreeBlock::FFreeBlock(uint32 InPageSize,uint16 InBinSize)
```

AST · строки 115–124

```
116 Инициализирует — : NextFreeBlock(0)
118 Записывает в NumFreeBins значение InPageSize / InBinSize
119 Если (NumFreeBins * InBinSize + sizeof(FFreeBlock) > InPageSize)
121   Операция — NumFreeBins--
123 Вызывает check(NumFreeBins * InBinSize + sizeof(FFreeBlock) <= InPageSize)
```

<a id="sym-1215103"></a>

## FMallocBinned2::FFreeBlock::GetNumFreeBins

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 126 · function

```
uint32 FMallocBinned2::FFreeBlock::GetNumFreeBins() const
```

AST · строки 126–129

```
128 Возвращает NumFreeBins
```

<a id="sym-1215104"></a>

## FMallocBinned2::FFreeBlock::GetNextFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 131 · function

```
FFreeBlock * FMallocBinned2::FFreeBlock::GetNextFreeBlock() const
```

AST · строки 131–134

```
133 Возвращает (FFreeBlock*)NextFreeBlock
```

<a id="sym-1215105"></a>

## FMallocBinned2::FFreeBlock::SetNextFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 136 · function

```
void FMallocBinned2::FFreeBlock::SetNextFreeBlock(FFreeBlock * Next)
```

AST · строки 136–139

```
138 Записывает в NextFreeBlock значение uint64(Next)
```

<a id="sym-1215106"></a>

## FMallocBinned2::FFreeBlock::AllocateBin

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 141 · function

```
void * FMallocBinned2::FFreeBlock::AllocateBin(uint32 BinSize)
```

AST · строки 141–152

```
143 Операция — --NumFreeBins
145 Если (IsAligned(this, UE_MB2_LARGE_ALLOC))
147   Возвращает (uint8*)this + UE_MB2_LARGE_ALLOC - (NumFreeBins + 1) * BinSize
151 Возвращает (uint8*)this + (NumFreeBins * BinSize)
```

<a id="sym-1215107"></a>

## FMallocBinned2::FPoolHeader::FPoolHeader

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 163 · function

```
FMallocBinned2::FPoolHeader::FPoolHeader(uint32 InPageSize,uint16 InBinSize,uint8 InPoolIndex,EBlockCanary InCanary)
```

AST · строки 163–170

```
164 Инициализирует — : FFreeBlock(InPageSize, InBinSize) , BinSize(InBinSize) , PoolIndex(InPoolIndex) , CanaryAndForkState(InCanary)
169 Вызывает check(InPoolIndex < MAX_uint8 && InBinSize <= MAX_uint16)
```

<a id="sym-1215108"></a>

## FMallocBinned2::FPoolList::FPoolList

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 183 · prototype

```
FMallocBinned2::FPoolList::FPoolList()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215109"></a>

## FMallocBinned2::FPoolList::Clear

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 185 · prototype

```
void FMallocBinned2::FPoolList::Clear()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193271)

<a id="sym-1215110"></a>

## FMallocBinned2::FPoolList::IsEmpty

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 186 · prototype

```
bool FMallocBinned2::FPoolList::IsEmpty() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193272)

<a id="sym-1215111"></a>

## FMallocBinned2::FPoolList::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 188 · prototype

```
FPoolInfo & FMallocBinned2::FPoolList::GetFrontPool()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193273)

<a id="sym-1215112"></a>

## FMallocBinned2::FPoolList::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 189 · prototype

```
const FPoolInfo & FMallocBinned2::FPoolList::GetFrontPool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1215113"></a>

## FMallocBinned2::FPoolList::LinkToFront

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 191 · prototype

```
void FMallocBinned2::FPoolList::LinkToFront(FPoolInfo * Pool)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193275)

<a id="sym-1215114"></a>

## FMallocBinned2::FPoolList::PushNewPoolToFront

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 193 · prototype

```
FPoolInfo & FMallocBinned2::FPoolList::PushNewPoolToFront(FMallocBinned2 & Allocator,FPoolTable & Table,uint32 InPoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193276)

<a id="sym-1215115"></a>

## FMallocBinned2::FPoolList::ValidateActivePools

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 195 · prototype

```
void FMallocBinned2::FPoolList::ValidateActivePools() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193293)

<a id="sym-1215116"></a>

## FMallocBinned2::FPoolList::ValidateExhaustedPools

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 196 · prototype

```
void FMallocBinned2::FPoolList::ValidateExhaustedPools() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193294)

<a id="sym-1215117"></a>

## FMallocBinned2::FPoolTable::FPoolTable

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 218 · prototype

```
FMallocBinned2::FPoolTable::FPoolTable()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215118"></a>

## FMallocBinned2::IsOSAllocation

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 242 · function

```
bool FMallocBinned2::IsOSAllocation(const void * Ptr) const
```

AST · строки 242–249

```
244 Ветка препроцессора — #if UE_USE_VERYLARGEPAGEALLOCATOR && !PLATFORM_UNIX && !PLATFORM_ANDROID
245   Возвращает !CachedOSPageAllocator.IsSmallBlockAllocation(Ptr) && IsAligned(Ptr, UE_MB2_LARGE_ALLOC)
246   Ветка препроцессора — #else
247     Возвращает IsAligned(Ptr, UE_MB2_LARGE_ALLOC)
```

<a id="sym-1215119"></a>

## FMallocBinned2::GetPoolHeaderFromPointer

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 251 · function

```
FPoolHeader * FMallocBinned2::GetPoolHeaderFromPointer(void * Ptr)
```

Границы Ctags · строки 251–254

```
253 Возвращает (FPoolHeader*)AlignDown(Ptr, UE_MB2_LARGE_ALLOC)
```

<a id="sym-1215120"></a>

## FMallocBinned2::SetAndValidateDoubleFreeCanary

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 257 · prototype

```
void FMallocBinned2::SetAndValidateDoubleFreeCanary(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193255)

<a id="sym-1215121"></a>

## FMallocBinned2::ClearDoubleFreeCanary

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 258 · prototype

```
void FMallocBinned2::ClearDoubleFreeCanary(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193256)

<a id="sym-1215122"></a>

## FMallocBinned2::ReportSmallDoubleFree

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 259 · prototype

```
void FMallocBinned2::ReportSmallDoubleFree(void * Ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 127](symbols-1194.md#sym-1193255)

<a id="sym-1215123"></a>

## FMallocBinned2::FMallocBinned2

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 263 · prototype

```
FMallocBinned2::FMallocBinned2()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193277)

<a id="sym-1215124"></a>

## FMallocBinned2::~FMallocBinned2

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 264 · prototype

```
FMallocBinned2::~FMallocBinned2()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193278)

<a id="sym-1215125"></a>

## FMallocBinned2::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 267 · prototype

```
bool FMallocBinned2::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193284)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215126"></a>

## FMallocBinned2::Malloc

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 270 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned2::Malloc(SIZE_T Size,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215127"></a>

## FMallocBinned2::MallocNoTLS

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 272 · prototype

```
void * FMallocBinned2::MallocNoTLS(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193288)

<a id="sym-1215128"></a>

## FMallocBinned2::Realloc

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 275 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned2::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215129"></a>

## FMallocBinned2::Free

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 278 · prototype

```
UE_AUTORTFM_NOAUTORTFM void FMallocBinned2::Free(void * Ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 768](symbols-1194.md#sym-1193290) · [строка 964](symbols-1194.md#sym-1193292)

<a id="sym-1215130"></a>

## FMallocBinned2::FreeNoTLS

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 280 · prototype

```
void FMallocBinned2::FreeNoTLS(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193292)

<a id="sym-1215131"></a>

## FMallocBinned2::GetSmallAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 282 · function

```
bool FMallocBinned2::GetSmallAllocationSize(void * Ptr,SIZE_T & SizeOut) const
```

AST · строки 282–292

```
284 Если (!IsOSAllocation(Ptr))
286   Объявляет — const FPoolHeader* Header = GetPoolHeaderFromPointer(Ptr);
287   Вызывает CanaryTest(Header)
288   Записывает в SizeOut значение Header->BinSize
289   Возвращает true
291 Возвращает false
```

<a id="sym-1215132"></a>

## FMallocBinned2::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 294 · function

```
bool FMallocBinned2::GetAllocationSize(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 294–301

```
296 Если (GetSmallAllocationSize(Ptr, SizeOut))
298   Возвращает true
300 Возвращает GetAllocationSizeExternal(Ptr, SizeOut)
```

<a id="sym-1215133"></a>

## FMallocBinned2::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 303 · function

```
SIZE_T FMallocBinned2::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат QuantizeSizeCommon с аргументами Count, Alignment, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает QuantizeSizeCommon(Count, Alignment, *this)
```

<a id="sym-1215134"></a>

## FMallocBinned2::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 308 · prototype

```
bool FMallocBinned2::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193295)

<a id="sym-1215135"></a>

## FMallocBinned2::Trim

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 309 · prototype

```
void FMallocBinned2::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193298)

<a id="sym-1215136"></a>

## FMallocBinned2::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 310 · prototype

```
const TCHAR * FMallocBinned2::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193296)

<a id="sym-1215137"></a>

## FMallocBinned2::UpdateStats

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 311 · prototype

```
void FMallocBinned2::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193302)

<a id="sym-1215138"></a>

## FMallocBinned2::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 312 · prototype

```
void FMallocBinned2::OnMallocInitialized()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193279)

<a id="sym-1215139"></a>

## FMallocBinned2::OnPreFork

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 313 · prototype

```
void FMallocBinned2::OnPreFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193282)

<a id="sym-1215140"></a>

## FMallocBinned2::OnPostFork

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 314 · prototype

```
void FMallocBinned2::OnPostFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193283)

<a id="sym-1215141"></a>

## FMallocBinned2::GetImmediatelyFreeableCachedMemorySize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 315 · function

```
uint64 FMallocBinned2::GetImmediatelyFreeableCachedMemorySize() const
```

Возвращает результат CachedOSPageAllocator.GetCachedImmediatelyFreeable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает CachedOSPageAllocator.GetCachedImmediatelyFreeable()
```

<a id="sym-1215142"></a>

## FMallocBinned2::GetTotalFreeCachedMemorySize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 319 · function

```
uint64 FMallocBinned2::GetTotalFreeCachedMemorySize() const
```

Возвращает результат CachedOSPageAllocator.GetCachedFreeTotal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает CachedOSPageAllocator.GetCachedFreeTotal()
```

<a id="sym-1215143"></a>

## FMallocBinned2::MallocExternalSmall

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 325 · prototype

```
void * FMallocBinned2::MallocExternalSmall(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193287)

<a id="sym-1215144"></a>

## FMallocBinned2::MallocExternalLarge

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 326 · prototype

```
void * FMallocBinned2::MallocExternalLarge(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193289)

<a id="sym-1215145"></a>

## FMallocBinned2::CanaryFail

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 328 · prototype

```
void FMallocBinned2::CanaryFail(const FPoolHeader * Header) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193300)

<a id="sym-1215146"></a>

## FMallocBinned2::CanaryTest

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 329 · function

```
void FMallocBinned2::CanaryTest(const FPoolHeader * Header) const
```

AST с фрагментами · строки 329–340

```
331 Ветка препроцессора — #if BINNED2_FORK_SUPPORT
333   Если (Header->CanaryAndForkState != CurrentCanary && Header->CanaryAndForkState != OldCanary)
335     Если (Header->CanaryAndForkState != CurrentCanary)
335       Операция — 
338 Вызывает CanaryFail(Header)
```

<a id="sym-1215147"></a>

## FMallocBinned2::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 343 · prototype

```
void FMallocBinned2::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193301)

Комментарий исходника

```
Dumps current allocator stats to the log.
```

<a id="sym-1215148"></a>

## FMallocBinned2::AllocateMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 350 · prototype

```
void * FMallocBinned2::AllocateMetaDataMemory(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193303)

<a id="sym-1215149"></a>

## FMallocBinned2::FreeMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 351 · prototype

```
void FMallocBinned2::FreeMetaDataMemory(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193304)

<a id="sym-1215150"></a>

## FMallocBinned2::PoolIndexToBinSize

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 353 · function

```
uint32 FMallocBinned2::PoolIndexToBinSize(uint32 PoolIndex) const
```

Возвращает результат индексирования SmallBinSizes значением PoolIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SmallBinSizes.

AST · строки 353–356

```
355 Возвращает SmallBinSizes[PoolIndex]
```

<a id="sym-1215151"></a>

## FMallocBinned2::FreeBundles

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 358 · prototype

```
void FMallocBinned2::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193297)

<a id="sym-1215152"></a>

## FMallocBinned2::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Public/HAL/MallocBinned2.h, строка 360 · prototype

```
void FMallocBinned2::FlushCurrentThreadCacheInternal(bool bNewEpochOnly=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193299)

<a id="sym-1215153"></a>

## FMallocBinned3::FPoolInfo::FPoolInfo

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 97 · prototype

```
FMallocBinned3::FPoolInfo::FPoolInfo()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193319)

<a id="sym-1215154"></a>

## FMallocBinned3::FPoolInfo::CheckCanary

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 99 · prototype

```
void FMallocBinned3::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193320)

<a id="sym-1215155"></a>

## FMallocBinned3::FPoolInfo::SetCanary

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 100 · prototype

```
void FMallocBinned3::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuarnteedToBeNew)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193321)

<a id="sym-1215156"></a>

## FMallocBinned3::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 102 · prototype

```
uint32 FMallocBinned3::FPoolInfo::GetOSRequestedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193322)

<a id="sym-1215157"></a>

## FMallocBinned3::FPoolInfo::GetOsCommittedBytes

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 103 · prototype

```
uint32 FMallocBinned3::FPoolInfo::GetOsCommittedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193323)

<a id="sym-1215158"></a>

## FMallocBinned3::FPoolInfo::GetOsAllocatedBytes

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 106 · function

```
uint32 FMallocBinned3::FPoolInfo::GetOsAllocatedBytes() const
```

Возвращает результат GetOsCommittedBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GetOsCommittedBytes()
```

<a id="sym-1215159"></a>

## FMallocBinned3::FPoolInfo::GetOsVMPages

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 111 · prototype

```
uint32 FMallocBinned3::FPoolInfo::GetOsVMPages() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193324)

<a id="sym-1215160"></a>

## FMallocBinned3::FPoolInfo::SetOSAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 112 · prototype

```
void FMallocBinned3::FPoolInfo::SetOSAllocationSize(uint32 InRequestedBytes)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193325)

<a id="sym-1215161"></a>

## FMallocBinned3::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 113 · prototype

```
void FMallocBinned3::FPoolInfo::SetOSAllocationSizes(uint32 InRequestedBytes,UPTRINT InCommittedBytes,uint32 InVMSizeDivVirtualSizeAlignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193326)

<a id="sym-1215162"></a>

## FMallocBinned3::FPoolTable::HeadEndAlloc

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 156 · function

```
void FMallocBinned3::FPoolTable::HeadEndAlloc(SIZE_T Size)
```

AST · строки 156–161

```
158 Вызывает check(Size >= 0 && Size <= BinSize)
159 Вызывает TotalRequestedAllocSize.fetch_add(Size, std::memory_order_relaxed)
160 Вызывает TotalAllocCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1215163"></a>

## FMallocBinned3::FPoolTable::HeadEndFree

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 162 · function

```
void FMallocBinned3::FPoolTable::HeadEndFree()
```

Передаёт управление TotalFreeCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает TotalFreeCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1215164"></a>

## FMallocBinned3::FPoolTable::HeadEndAlloc

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 167 · function

```
void FMallocBinned3::FPoolTable::HeadEndAlloc(SIZE_T Size)
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1215165"></a>

## FMallocBinned3::FPoolTable::HeadEndFree

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 170 · function

```
void FMallocBinned3::FPoolTable::HeadEndFree()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-1215166"></a>

## FMallocBinned3::PoolIndexFromPtr

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 182 · function

```
uint64 FMallocBinned3::PoolIndexFromPtr(const void * Ptr) const
```

AST · строки 182–185

```
184 Возвращает (UPTRINT(Ptr) - UPTRINT(Binned3BaseVMPtr)) >> UE_MB3_MAX_MEMORY_PER_POOL_SIZE_SHIFT
```

<a id="sym-1215167"></a>

## FMallocBinned3::PoolBasePtr

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 187 · function

```
uint8 * FMallocBinned3::PoolBasePtr(uint32 InPoolIndex) const
```

AST · строки 187–190

```
189 Возвращает Binned3BaseVMPtr + InPoolIndex * UE_MB3_MAX_MEMORY_PER_POOL_SIZE
```

<a id="sym-1215168"></a>

## FMallocBinned3::PoolIndexFromPtrChecked

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 192 · function

```
uint32 FMallocBinned3::PoolIndexFromPtrChecked(const void * Ptr) const
```

AST · строки 192–197

```
194 Объявляет — const uint64 Result = PoolIndexFromPtr(Ptr);
195 Вызывает check(Result < UE_MB3_SMALL_POOL_COUNT)
196 Возвращает (uint32)Result
```

<a id="sym-1215169"></a>

## FMallocBinned3::IsOSAllocation

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 199 · function

```
bool FMallocBinned3::IsOSAllocation(const void * Ptr) const
```

AST · строки 199–202

```
201 Возвращает PoolIndexFromPtr(Ptr) >= UE_MB3_SMALL_POOL_COUNT
```

<a id="sym-1215170"></a>

## FMallocBinned3::BlockPointerFromContainedPtr

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 204 · function

```
void * FMallocBinned3::BlockPointerFromContainedPtr(const void * Ptr,uint8 NumMemoryPagesPerBlock,uint32 & OutBlockIndex) const
```

AST · строки 204–215

```
206 Объявляет — const uint32 PoolIndex = PoolIndexFromPtrChecked(Ptr);
207 Объявляет — uint8* PoolStart = PoolBasePtr(PoolIndex);
208 Объявляет — const uint64 BlockIndex = (UPTRINT(Ptr) - UPTRINT(PoolStart)) / (UPTRINT(NumMemoryPagesPerBlock) * UPTRINT(OsAllocationGranularity));
209 Записывает в OutBlockIndex значение BlockIndex
211 Объявляет — uint8* Result = PoolStart + BlockIndex * UPTRINT(NumMemoryPagesPerBlock) * UPTRINT(OsAllocationGranularity);
213 Вызывает check(Result < PoolStart + UE_MB3_MAX_MEMORY_PER_POOL_SIZE)
214 Возвращает Result
```

<a id="sym-1215171"></a>

## FMallocBinned3::BlockPointerFromIndecies

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 217 · function

```
uint8 * FMallocBinned3::BlockPointerFromIndecies(uint32 InPoolIndex,uint32 BlockIndex,uint32 BlockSize) const
```

AST · строки 217–223

```
219 Объявляет — uint8* PoolStart = PoolBasePtr(InPoolIndex);
220 Объявляет — uint8* Ptr = PoolStart + BlockIndex * uint64(BlockSize);
221 Вызывает check(Ptr + BlockSize <= PoolStart + UE_MB3_MAX_MEMORY_PER_POOL_SIZE)
222 Возвращает Ptr
```

<a id="sym-1215172"></a>

## FMallocBinned3::PushNewPoolToFront

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 225 · prototype

```
FPoolInfoSmall * FMallocBinned3::PushNewPoolToFront(FPoolTable & Table,uint32 InBinSize,uint32 InPoolIndex,uint32 & OutBlockIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215173"></a>

## FMallocBinned3::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 226 · prototype

```
FPoolInfoSmall * FMallocBinned3::GetFrontPool(FPoolTable & Table,uint32 InPoolIndex,uint32 & OutBlockIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193331)

<a id="sym-1215174"></a>

## FMallocBinned3::FMallocBinned3

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 230 · prototype

```
FMallocBinned3::FMallocBinned3(const FPlatformMemory::FPlatformVirtualMemoryBlock * ExternalMemoryBlock=nullptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193332)

<a id="sym-1215175"></a>

## FMallocBinned3::~FMallocBinned3

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 232 · prototype

```
FMallocBinned3::~FMallocBinned3()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193333)

<a id="sym-1215176"></a>

## FMallocBinned3::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 235 · prototype

```
bool FMallocBinned3::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193338)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215177"></a>

## FMallocBinned3::Malloc

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 238 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned3::Malloc(SIZE_T Size,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 804](symbols-1194.md#sym-1193340)

<a id="sym-1215178"></a>

## FMallocBinned3::MallocNoTLS

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 240 · prototype

```
void * FMallocBinned3::MallocNoTLS(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193340)

<a id="sym-1215179"></a>

## FMallocBinned3::Realloc

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 243 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned3::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215180"></a>

## FMallocBinned3::Free

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 246 · function

```
UE_AUTORTFM_NOAUTORTFM void FMallocBinned3::Free(void * Ptr)
```

AST · строки 246–249

```
248 Вызывает FreeExternal(Ptr, PoolIndexFromPtr(Ptr))
```

<a id="sym-1215181"></a>

## FMallocBinned3::FreeNoTLS

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 251 · prototype

```
void FMallocBinned3::FreeNoTLS(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193343)

<a id="sym-1215182"></a>

## FMallocBinned3::GetSmallAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 253 · function

```
bool FMallocBinned3::GetSmallAllocationSize(void * Ptr,SIZE_T & SizeOut) const
```

AST · строки 253–263

```
255 Объявляет — const uint64 PoolIndex = PoolIndexFromPtr(Ptr);
256 Если (PoolIndex < UE_MB3_SMALL_POOL_COUNT)
258   Записывает в SizeOut значение PoolIndexToBinSize(PoolIndex)
259   Возвращает true
262 Возвращает false
```

<a id="sym-1215183"></a>

## FMallocBinned3::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 265 · function

```
bool FMallocBinned3::GetAllocationSize(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 265–272

```
267 Если (GetSmallAllocationSize(Ptr, SizeOut))
269   Возвращает true
271 Возвращает GetAllocationSizeExternal(Ptr, SizeOut)
```

<a id="sym-1215184"></a>

## FMallocBinned3::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 274 · function

```
SIZE_T FMallocBinned3::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат QuantizeSizeCommon с аргументами Count, Alignment, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает QuantizeSizeCommon(Count, Alignment, *this)
```

<a id="sym-1215185"></a>

## FMallocBinned3::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 279 · prototype

```
bool FMallocBinned3::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193344)

<a id="sym-1215186"></a>

## FMallocBinned3::Trim

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 280 · prototype

```
void FMallocBinned3::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193346)

<a id="sym-1215187"></a>

## FMallocBinned3::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 281 · prototype

```
const TCHAR * FMallocBinned3::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193345)

<a id="sym-1215188"></a>

## FMallocBinned3::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 283 · prototype

```
void FMallocBinned3::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193350)

Комментарий исходника

```
Dumps current allocator stats to the log.
```

<a id="sym-1215189"></a>

## FMallocBinned3::UpdateStats

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 284 · prototype

```
void FMallocBinned3::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193351)

<a id="sym-1215190"></a>

## FMallocBinned3::FreeExternal

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 287 · prototype

```
void FMallocBinned3::FreeExternal(void * Ptr,uint64 PoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193342)

<a id="sym-1215191"></a>

## FMallocBinned3::PoolIndexToBinSize

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 300 · function

```
uint32 FMallocBinned3::PoolIndexToBinSize(uint32 PoolIndex) const
```

AST · строки 300–303

```
302 Возвращает uint32(SmallBinSizesShifted[PoolIndex + 1]) << UE_MBC_BIN_SIZE_SHIFT
```

<a id="sym-1215192"></a>

## FMallocBinned3::FreeBundles

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 305 · prototype

```
void FMallocBinned3::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193329)

<a id="sym-1215193"></a>

## FMallocBinned3::Commit

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 307 · prototype

```
void FMallocBinned3::Commit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193334)

<a id="sym-1215194"></a>

## FMallocBinned3::Decommit

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 308 · prototype

```
void FMallocBinned3::Decommit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193335)

<a id="sym-1215195"></a>

## FMallocBinned3::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 310 · prototype

```
void FMallocBinned3::FlushCurrentThreadCacheInternal(bool bNewEpochOnly=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193347)

<a id="sym-1215196"></a>

## FMallocBinned3::EnableLargeAllocsCache

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 312 · prototype

```
void FMallocBinned3::EnableLargeAllocsCache()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193348)

<a id="sym-1215197"></a>

## FMallocBinned3::DisableLargeAllocsCache

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 313 · prototype

```
void FMallocBinned3::DisableLargeAllocsCache()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193349)

<a id="sym-1215198"></a>

## FMallocBinned3::AllocateMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 315 · prototype

```
void * FMallocBinned3::AllocateMetaDataMemory(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193336)

<a id="sym-1215199"></a>

## FMallocBinned3::FreeMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned3.h, строка 316 · prototype

```
void FMallocBinned3::FreeMetaDataMemory(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193337)

<a id="sym-1215200"></a>

## FMallocBinned4::FPoolInfo::FPoolInfo

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 82 · prototype

```
FMallocBinned4::FPoolInfo::FPoolInfo()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193353)

<a id="sym-1215201"></a>

## FMallocBinned4::FPoolInfo::CheckCanary

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 84 · prototype

```
void FMallocBinned4::FPoolInfo::CheckCanary(ECanary ShouldBe) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193354)

<a id="sym-1215202"></a>

## FMallocBinned4::FPoolInfo::SetCanary

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 85 · prototype

```
void FMallocBinned4::FPoolInfo::SetCanary(ECanary ShouldBe,bool bPreexisting,bool bGuaranteedToBeNew)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193355)

<a id="sym-1215203"></a>

## FMallocBinned4::FPoolInfo::HasFreeBin

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 87 · prototype

```
bool FMallocBinned4::FPoolInfo::HasFreeBin() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193356)

<a id="sym-1215204"></a>

## FMallocBinned4::FPoolInfo::AllocateBin

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 88 · prototype

```
void * FMallocBinned4::FPoolInfo::AllocateBin()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193357)

<a id="sym-1215205"></a>

## FMallocBinned4::FPoolInfo::GetOSRequestedBytes

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 90 · prototype

```
SIZE_T FMallocBinned4::FPoolInfo::GetOSRequestedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193358)

<a id="sym-1215206"></a>

## FMallocBinned4::FPoolInfo::GetOsAllocatedBytes

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 91 · prototype

```
SIZE_T FMallocBinned4::FPoolInfo::GetOsAllocatedBytes() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193359)

<a id="sym-1215207"></a>

## FMallocBinned4::FPoolInfo::SetOSAllocationSizes

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 92 · prototype

```
void FMallocBinned4::FPoolInfo::SetOSAllocationSizes(SIZE_T InRequestedBytes,UPTRINT InAllocatedBytes)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193360)

<a id="sym-1215208"></a>

## FMallocBinned4::FPoolInfo::Link

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 94 · prototype

```
void FMallocBinned4::FPoolInfo::Link(FPoolInfo * & PrevNext)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193361)

<a id="sym-1215209"></a>

## FMallocBinned4::FPoolInfo::Unlink

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 95 · prototype

```
void FMallocBinned4::FPoolInfo::Unlink()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193362)

<a id="sym-1215210"></a>

## FMallocBinned4::FPoolInfo::ExhaustPoolIfNecessary

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 98 · prototype

```
void FMallocBinned4::FPoolInfo::ExhaustPoolIfNecessary()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193363)

<a id="sym-1215211"></a>

## FMallocBinned4::FFreeBlock::FFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 108 · function

```
FMallocBinned4::FFreeBlock::FFreeBlock(uint32 InPageSize,uint16 InBinSize,EBlockCanary InCanary)
```

AST · строки 108–114

```
109 Инициализирует — : BinSize(InBinSize) , CanaryAndForkState(InCanary) , NextFreeBlockIndex(InvalidNextFreeBlock)
113 Записывает в NumFreeBins значение uint16(InPageSize / InBinSize)
```

<a id="sym-1215212"></a>

## FMallocBinned4::FFreeBlock::GetNumFreeBins

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 116 · function

```
uint32 FMallocBinned4::FFreeBlock::GetNumFreeBins() const
```

AST · строки 116–119

```
118 Возвращает NumFreeBins
```

<a id="sym-1215213"></a>

## FMallocBinned4::FFreeBlock::AllocateBin

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 121 · function

```
void * FMallocBinned4::FFreeBlock::AllocateBin()
```

AST · строки 121–126

```
123 Операция — --NumFreeBins
125 Возвращает (uint8*)this + NumFreeBins * BinSize
```

<a id="sym-1215214"></a>

## FMallocBinned4::FFreeBlock::GetNextFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 128 · function

```
FFreeBlock * FMallocBinned4::FFreeBlock::GetNextFreeBlock() const
```

AST · строки 128–136

```
130 Если (NextFreeBlockIndex == InvalidNextFreeBlock)
132   Возвращает nullptr
134 Объявляет — uint8* BlockBase = (uint8*)AlignDown(this, UE_MB4_LARGE_ALLOC);
135 Возвращает (FFreeBlock*)(BlockBase + NextFreeBlockIndex * UE_MBC_MIN_BIN_SIZE)
```

<a id="sym-1215215"></a>

## FMallocBinned4::FFreeBlock::SetNextFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 138 · function

```
void FMallocBinned4::FFreeBlock::SetNextFreeBlock(FFreeBlock * Next)
```

AST · строки 138–149

```
140 Если (Next)
142   Объявляет — uint8* BlockBase = (uint8*)AlignDown(this, UE_MB4_LARGE_ALLOC);
143   Записывает в NextFreeBlockIndex значение uint16((uint8*)Next - BlockBase) / UE_MBC_MIN_BIN_SIZE
145 Иначе
147   Записывает в NextFreeBlockIndex значение InvalidNextFreeBlock
```

<a id="sym-1215216"></a>

## FMallocBinned4::FPoolList::FPoolList

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 164 · prototype

```
FMallocBinned4::FPoolList::FPoolList()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215217"></a>

## FMallocBinned4::FPoolList::Clear

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 166 · prototype

```
void FMallocBinned4::FPoolList::Clear()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193366)

<a id="sym-1215218"></a>

## FMallocBinned4::FPoolList::IsEmpty

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 167 · prototype

```
bool FMallocBinned4::FPoolList::IsEmpty() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193367)

<a id="sym-1215219"></a>

## FMallocBinned4::FPoolList::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 169 · prototype

```
FPoolInfo & FMallocBinned4::FPoolList::GetFrontPool()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193368)

<a id="sym-1215220"></a>

## FMallocBinned4::FPoolList::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 170 · prototype

```
const FPoolInfo & FMallocBinned4::FPoolList::GetFrontPool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1215221"></a>

## FMallocBinned4::FPoolList::LinkToFront

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 172 · prototype

```
void FMallocBinned4::FPoolList::LinkToFront(FPoolInfo * Pool)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193370)

<a id="sym-1215222"></a>

## FMallocBinned4::FPoolList::PushNewPoolToFront

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 174 · prototype

```
FPoolInfo & FMallocBinned4::FPoolList::PushNewPoolToFront(FMallocBinned4 & Allocator,FPoolTable & Table,uint32 InPoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193371)

<a id="sym-1215223"></a>

## FMallocBinned4::FPoolList::ValidateActivePools

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 176 · prototype

```
void FMallocBinned4::FPoolList::ValidateActivePools() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193386)

<a id="sym-1215224"></a>

## FMallocBinned4::FPoolList::ValidateExhaustedPools

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 177 · prototype

```
void FMallocBinned4::FPoolList::ValidateExhaustedPools() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193387)

<a id="sym-1215225"></a>

## FMallocBinned4::FPoolTable::FPoolTable

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 199 · prototype

```
FMallocBinned4::FPoolTable::FPoolTable()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215226"></a>

## FMallocBinned4::LookupBlockPoolEntry

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 230 · function

```
uint8 FMallocBinned4::LookupBlockPoolEntry(const void * Ptr) const
```

AST · строки 230–235

```
232 Объявляет — const uint64 Addr = uint64(AlignDown(Ptr, UE_MB4_LARGE_ALLOC));
233 Объявляет — const uint8* L2 = BlockPoolL1Table[Addr >> 32];
234 Возвращает L2 ? L2[(Addr >> 16) & 0xFFFF] : UnregisteredBlock
```

<a id="sym-1215227"></a>

## FMallocBinned4::RegisterBlockPool

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 237 · prototype

```
void FMallocBinned4::RegisterBlockPool(void * BlockBase,uint32 PoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193394)

<a id="sym-1215228"></a>

## FMallocBinned4::UnregisterBlockPool

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 238 · prototype

```
void FMallocBinned4::UnregisterBlockPool(void * BlockBase)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193395)

<a id="sym-1215229"></a>

## FMallocBinned4::GetSmallBinEntry

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 243 · prototype

```
uint8 FMallocBinned4::GetSmallBinEntry(const void * Ptr) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193396)

Комментарий исходника

```
Returns the validated side-table entry for a small-pool allocation,
or UnregisteredBlock if Ptr is a large OS allocation (64KB-aligned and unregistered) or null.
Calls CanaryFail if Ptr looks like a small-pool pointer but has no registered entry.
```

<a id="sym-1215230"></a>

## FMallocBinned4::IsOSAllocation

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 245 · function

```
bool FMallocBinned4::IsOSAllocation(const void * Ptr) const
```

AST · строки 245–255

```
247 Ветка препроцессора — #if UE_USE_VERYLARGEPAGEALLOCATOR && !PLATFORM_UNIX && !PLATFORM_ANDROID
251   Возвращает !CachedOSPageAllocator.IsSmallBlockAllocation(Ptr) && IsAligned(Ptr, UE_MB4_LARGE_ALLOC) && LookupBlockPoolEntry(Ptr) == UnregisteredBlock
252   Ветка препроцессора — #else
253     Возвращает IsAligned(Ptr, UE_MB4_LARGE_ALLOC) && LookupBlockPoolEntry(Ptr) == UnregisteredBlock
```

<a id="sym-1215231"></a>

## FMallocBinned4::FMallocBinned4

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 258 · prototype

```
FMallocBinned4::FMallocBinned4()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193372)

<a id="sym-1215232"></a>

## FMallocBinned4::~FMallocBinned4

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 259 · prototype

```
FMallocBinned4::~FMallocBinned4()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193373)

<a id="sym-1215233"></a>

## FMallocBinned4::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 262 · prototype

```
bool FMallocBinned4::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193379)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215234"></a>

## FMallocBinned4::Malloc

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 265 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned4::Malloc(SIZE_T Size,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215235"></a>

## FMallocBinned4::Realloc

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 268 · prototype

```
UE_AUTORTFM_NOAUTORTFM void * FMallocBinned4::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215236"></a>

## FMallocBinned4::Free

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 271 · prototype

```
UE_AUTORTFM_NOAUTORTFM void FMallocBinned4::Free(void * Ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 683](symbols-1194.md#sym-1193384)

<a id="sym-1215237"></a>

## FMallocBinned4::GetSmallAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 273 · function

```
bool FMallocBinned4::GetSmallAllocationSize(void * Ptr,SIZE_T & SizeOut) const
```

AST · строки 273–281

```
275 Объявляет — const uint8 Entry = LookupBlockPoolEntry(Ptr);
276 Если (Entry == UnregisteredBlock)
276   Возвращает false
277 Объявляет — const uint32 PoolIndex = Entry & PoolIndexMask;
278 Вызывает CA_ASSUME(PoolIndex < UE_MB4_SMALL_POOL_COUNT)
279 Записывает в SizeOut значение SmallPoolTables[PoolIndex].BinSize
280 Возвращает true
```

<a id="sym-1215238"></a>

## FMallocBinned4::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 283 · function

```
bool FMallocBinned4::GetAllocationSize(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 283–290

```
285 Если (GetSmallAllocationSize(Ptr, SizeOut))
287   Возвращает true
289 Возвращает GetAllocationSizeExternal(Ptr, SizeOut)
```

<a id="sym-1215239"></a>

## FMallocBinned4::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 292 · function

```
SIZE_T FMallocBinned4::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат QuantizeSizeCommon с аргументами Count, Alignment, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает QuantizeSizeCommon(Count, Alignment, *this)
```

<a id="sym-1215240"></a>

## FMallocBinned4::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 297 · prototype

```
bool FMallocBinned4::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193388)

<a id="sym-1215241"></a>

## FMallocBinned4::Trim

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 298 · prototype

```
void FMallocBinned4::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193391)

<a id="sym-1215242"></a>

## FMallocBinned4::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 299 · prototype

```
const TCHAR * FMallocBinned4::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193389)

<a id="sym-1215243"></a>

## FMallocBinned4::UpdateStats

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 300 · prototype

```
void FMallocBinned4::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193398)

<a id="sym-1215244"></a>

## FMallocBinned4::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 301 · prototype

```
void FMallocBinned4::OnMallocInitialized()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193374)

<a id="sym-1215245"></a>

## FMallocBinned4::OnPreFork

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 302 · prototype

```
void FMallocBinned4::OnPreFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193377)

<a id="sym-1215246"></a>

## FMallocBinned4::OnPostFork

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 303 · prototype

```
void FMallocBinned4::OnPostFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193378)

<a id="sym-1215247"></a>

## FMallocBinned4::GetImmediatelyFreeableCachedMemorySize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 304 · function

```
uint64 FMallocBinned4::GetImmediatelyFreeableCachedMemorySize() const
```

Возвращает результат CachedOSPageAllocator.GetCachedImmediatelyFreeable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает CachedOSPageAllocator.GetCachedImmediatelyFreeable()
```

<a id="sym-1215248"></a>

## FMallocBinned4::GetTotalFreeCachedMemorySize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 308 · function

```
uint64 FMallocBinned4::GetTotalFreeCachedMemorySize() const
```

Возвращает результат CachedOSPageAllocator.GetCachedFreeTotal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает CachedOSPageAllocator.GetCachedFreeTotal()
```

<a id="sym-1215249"></a>

## FMallocBinned4::MallocExternalSmall

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 314 · prototype

```
void * FMallocBinned4::MallocExternalSmall(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193382)

<a id="sym-1215250"></a>

## FMallocBinned4::MallocExternalLarge

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 315 · prototype

```
void * FMallocBinned4::MallocExternalLarge(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193383)

<a id="sym-1215251"></a>

## FMallocBinned4::CanaryFail

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 317 · prototype

```
void FMallocBinned4::CanaryFail(const void * Ptr) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193393)

<a id="sym-1215252"></a>

## FMallocBinned4::CanaryTest

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 318 · function

```
void FMallocBinned4::CanaryTest(const void * Ptr) const
```

AST · строки 318–329

```
325 Если (LookupBlockPoolEntry(Ptr) == UnregisteredBlock)
327   Вызывает CanaryFail(Ptr)
```

<a id="sym-1215253"></a>

## FMallocBinned4::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 332 · prototype

```
void FMallocBinned4::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193397)

Комментарий исходника

```
Dumps current allocator stats to the log.
```

<a id="sym-1215254"></a>

## FMallocBinned4::AllocateMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 339 · prototype

```
void * FMallocBinned4::AllocateMetaDataMemory(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193399)

<a id="sym-1215255"></a>

## FMallocBinned4::FreeMetaDataMemory

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 340 · prototype

```
void FMallocBinned4::FreeMetaDataMemory(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193400)

<a id="sym-1215256"></a>

## FMallocBinned4::PoolIndexToBinSize

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 342 · function

```
uint32 FMallocBinned4::PoolIndexToBinSize(uint32 PoolIndex) const
```

Возвращает результат индексирования SmallBinSizes значением PoolIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SmallBinSizes.

AST · строки 342–345

```
344 Возвращает SmallBinSizes[PoolIndex]
```

<a id="sym-1215257"></a>

## FMallocBinned4::FreeBundles

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 347 · prototype

```
void FMallocBinned4::FreeBundles(FBundleNode * Bundles,uint32 PoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193390)

<a id="sym-1215258"></a>

## FMallocBinned4::FlushCurrentThreadCacheInternal

Source/Runtime/Core/Public/HAL/MallocBinned4.h, строка 349 · prototype

```
void FMallocBinned4::FlushCurrentThreadCacheInternal(bool bNewEpochOnly=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193392)

<a id="sym-1215259"></a>

## FBitTree::FBitTree

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 129 · function

```
FBitTree::FBitTree()
```

AST · строки 129–132

```
130 Инициализирует — : Bits(nullptr)
131 Пустое тело функции.
```

<a id="sym-1215260"></a>

## FBitTree::GetMemoryRequirements

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 134 · function

```
uint32 FBitTree::GetMemoryRequirements(uint32 NumPages)
```

AST · строки 134–153

```
136 Объявляет — uint32 AllocationSize = 8;
137 Объявляет — uint32 RowsUint64s = 1;
138 Объявляет — uint32 Capacity = 64;
139 Объявляет — uint32 OffsetOfLastRow = 0;
141 Цикл с условием — while (Capacity < NumPages)
143   Обновляет Capacity операцией *= с 64
144   Обновляет RowsUint64s операцией *= с 64
145   Записывает в OffsetOfLastRow значение AllocationSize / 8
146   Обновляет AllocationSize операцией += с 8 * RowsUint64s
149 Объявляет — uint32 LastRowTotal = (AllocationSize - OffsetOfLastRow * 8) * 8;
150 Объявляет — uint32 ExtraBits = LastRowTotal - NumPages;
151 Обновляет AllocationSize операцией -= с (ExtraBits / 64) * 8
152 Возвращает AllocationSize
```

<a id="sym-1215261"></a>

## FBitTree::FBitTreeInit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 155 · prototype

```
void FBitTree::FBitTreeInit(uint32 InDesiredCapacity,void * Memory,uint32 MemorySize,bool InitialValue)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193405)

<a id="sym-1215262"></a>

## FBitTree::AllocBit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 156 · prototype

```
uint32 FBitTree::AllocBit()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193406)

<a id="sym-1215263"></a>

## FBitTree::IsAllocated

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 157 · prototype

```
bool FBitTree::IsAllocated(uint32 Index) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193407)

<a id="sym-1215264"></a>

## FBitTree::AllocBit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 158 · prototype

```
void FBitTree::AllocBit(uint32 Index)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193408)

<a id="sym-1215265"></a>

## FBitTree::NextAllocBit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 159 · prototype

```
uint32 FBitTree::NextAllocBit() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193409)

<a id="sym-1215266"></a>

## FBitTree::NextAllocBit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 160 · prototype

```
uint32 FBitTree::NextAllocBit(uint32 StartIndex) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193410)

<a id="sym-1215267"></a>

## FBitTree::FreeBit

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 161 · prototype

```
void FBitTree::FreeBit(uint32 Index)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193411)

<a id="sym-1215268"></a>

## FBitTree::CountOnes

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 162 · prototype

```
uint32 FBitTree::CountOnes(uint32 UpTo) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193412)

<a id="sym-1215269"></a>

## FBitTree::Slow_NextAllocBits

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 164 · prototype

```
uint32 FBitTree::Slow_NextAllocBits(uint32 NumBits,uint64 StartIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193413)

<a id="sym-1215270"></a>

## FSizeTableEntry::FSizeTableEntry

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 172 · prototype

```
FSizeTableEntry::FSizeTableEntry()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215271"></a>

## FSizeTableEntry::FSizeTableEntry

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 173 · prototype

```
FSizeTableEntry::FSizeTableEntry(uint32 InBinSize,uint64 PlatformPageSize,uint8 Num4kbPages,uint32 BasePageSize)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193402)

<a id="sym-1215272"></a>

## FSizeTableEntry::operator <

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 175 · function

```
bool FSizeTableEntry::operator <(const FSizeTableEntry & Other) const
```

Результат определяет оператор < для левого операнда BinSize и правого операнда Other.BinSize.

AST · строки 175–178

```
177 Возвращает BinSize < Other.BinSize
```

<a id="sym-1215273"></a>

## FSizeTableEntry::FillSizeTable

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 179 · prototype

```
uint8 FSizeTableEntry::FillSizeTable(uint64 PlatformPageSize,FSizeTableEntry * SizeTable,uint32 BasePageSize,uint32 MaxSize,uint32 SizeIncrement)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193404)

<a id="sym-1215274"></a>

## FMallocBinnedCommonBase::FBundleNode::SetNextNodeInCurrentBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 193 · function

```
void FMallocBinnedCommonBase::FBundleNode::SetNextNodeInCurrentBundle(FBundleNode * Next)
```

AST · строки 193–196

```
195 Записывает в NextNodeInCurrentBundle значение reinterpret_cast<uint64>(Next)
```

<a id="sym-1215275"></a>

## FMallocBinnedCommonBase::FBundleNode::GetNextNodeInCurrentBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 198 · function

```
FBundleNode * FMallocBinnedCommonBase::FBundleNode::GetNextNodeInCurrentBundle()
```

AST · строки 198–201

```
200 Возвращает (FBundleNode*)NextNodeInCurrentBundle
```

<a id="sym-1215276"></a>

## FMallocBinnedCommonBase::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 204 · prototype

```
void FMallocBinnedCommonBase::OnMallocInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215277"></a>

## FMallocBinnedCommonBase::FPtrToPoolMapping::FPtrToPoolMapping

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 209 · function

```
FMallocBinnedCommonBase::FPtrToPoolMapping::FPtrToPoolMapping()
```

AST · строки 209–216

```
210 Инициализирует — : PtrToPoolPageBitShift(0) , HashKeyShift(0) , PoolMask(0) , MaxHashBuckets(0) , AddressSpaceBase(0)
215 Пустое тело функции.
```

<a id="sym-1215278"></a>

## FMallocBinnedCommonBase::FPtrToPoolMapping::FPtrToPoolMapping

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 218 · function

```
FMallocBinnedCommonBase::FPtrToPoolMapping::FPtrToPoolMapping(uint32 InPageSize,uint64 InNumPoolsPerPage,uint64 AddressBase,uint64 AddressLimit)
```

Передаёт управление Init с аргументами InPageSize, InNumPoolsPerPage, AddressBase, AddressLimit. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Init(InPageSize, InNumPoolsPerPage, AddressBase, AddressLimit)
```

<a id="sym-1215279"></a>

## FMallocBinnedCommonBase::FPtrToPoolMapping::Init

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 223 · function

```
void FMallocBinnedCommonBase::FPtrToPoolMapping::Init(uint32 InPageSize,uint64 InNumPoolsPerPage,uint64 AddressBase,uint64 AddressLimit)
```

AST · строки 223–232

```
225 Объявляет — const uint64 PoolPageToPoolBitShift = FPlatformMath::CeilLogTwo64(InNumPoolsPerPage);
227 Записывает в PtrToPoolPageBitShift значение FPlatformMath::CeilLogTwo(InPageSize)
228 Записывает в HashKeyShift значение PtrToPoolPageBitShift + PoolPageToPoolBitShift
229 Записывает в PoolMask значение (1ull << PoolPageToPoolBitShift) - 1
230 Записывает в MaxHashBuckets значение FMath::RoundUpToPowerOfTwo64(AddressLimit - AddressBase) >> HashKeyShift
231 Записывает в AddressSpaceBase значение AddressBase
```

<a id="sym-1215280"></a>

## FMallocBinnedCommonBase::FPtrToPoolMapping::GetHashBucketAndPoolIndices

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 234 · function

```
void FMallocBinnedCommonBase::FPtrToPoolMapping::GetHashBucketAndPoolIndices(const void * InPtr,uint32 & OutBucketIndex,UPTRINT & OutBucketCollision,uint32 & OutPoolIndex) const
```

AST · строки 234–241

```
236 Вызывает check((UPTRINT)InPtr >= AddressSpaceBase)
237 Объявляет — const UPTRINT Ptr = (UPTRINT)InPtr - AddressSpaceBase;
238 Записывает в OutBucketCollision значение Ptr >> HashKeyShift
239 Записывает в OutBucketIndex значение uint32(OutBucketCollision & (MaxHashBuckets - 1))
240 Записывает в OutPoolIndex значение uint32((Ptr >> PtrToPoolPageBitShift) & PoolMask)
```

<a id="sym-1215281"></a>

## FMallocBinnedCommonBase::FPtrToPoolMapping::GetMaxHashBuckets

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 243 · function

```
UE_FORCEINLINE_HINT uint64 FMallocBinnedCommonBase::FPtrToPoolMapping::GetMaxHashBuckets() const
```

AST · строки 243–246

```
245 Возвращает MaxHashBuckets
```

<a id="sym-1215282"></a>

## FMallocBinnedCommonBase::FBundle::FBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 268 · function

```
UE_FORCEINLINE_HINT FMallocBinnedCommonBase::FBundle::FBundle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Reset()
```

<a id="sym-1215283"></a>

## FMallocBinnedCommonBase::FBundle::Reset

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 273 · function

```
void FMallocBinnedCommonBase::FBundle::Reset()
```

AST · строки 273–277

```
275 Записывает в Head значение nullptr
276 Записывает в Count значение 0
```

<a id="sym-1215284"></a>

## FMallocBinnedCommonBase::FBundle::PushHead

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 279 · function

```
void FMallocBinnedCommonBase::FBundle::PushHead(FBundleNode * Node)
```

AST · строки 279–284

```
281 Вызывает Node->SetNextNodeInCurrentBundle(Head)
282 Записывает в Head значение Node
283 Операция — Count++
```

<a id="sym-1215285"></a>

## FMallocBinnedCommonBase::FBundle::PopHead

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 286 · function

```
FBundleNode * FMallocBinnedCommonBase::FBundle::PopHead()
```

AST · строки 286–293

```
288 Объявляет — FBundleNode* Result = Head;
290 Операция — Count--
291 Записывает в Head значение Head->GetNextNodeInCurrentBundle()
292 Возвращает Result
```

<a id="sym-1215286"></a>

## FMallocBinnedCommonBase::FFreeBlockList::PushToFront

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 303 · function

```
bool FMallocBinnedCommonBase::FFreeBlockList::PushToFront(void * InPtr,uint32 InPoolIndex,uint32 InBinSize)
```

AST · строки 303–318

```
305 Вызывает checkSlow(InPtr)
307 Если ((PartialBundle.Count >= (uint32)GMallocBinnedBundleCount) | (PartialBundle.Count * InBinSize >= (uint32)GMallocBinnedBundleSize))
309   Если (FullBundle.Head)
311     Возвращает false
313   Записывает в FullBundle значение PartialBundle
314   Вызывает PartialBundle.Reset()
316 Вызывает PartialBundle.PushHead((FBundleNode*)InPtr)
317 Возвращает true
```

<a id="sym-1215287"></a>

## FMallocBinnedCommonBase::FFreeBlockList::CanPushToFront

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 320 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedCommonBase::FFreeBlockList::CanPushToFront(uint32 InPoolIndex,uint32 InBinSize) const
```

AST · строки 320–323

```
322 Возвращает !((!!FullBundle.Head) & ((PartialBundle.Count >= (uint32)GMallocBinnedBundleCount) | (PartialBundle.Count * InBinSize >= (uint32)GMallocBinnedBundleSize)))
```

<a id="sym-1215288"></a>

## FMallocBinnedCommonBase::FFreeBlockList::PopFromFront

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 325 · function

```
void * FMallocBinnedCommonBase::FFreeBlockList::PopFromFront(uint32 InPoolIndex)
```

AST · строки 325–333

```
327 Если ((!PartialBundle.Head) & (!!FullBundle.Head))
329   Записывает в PartialBundle значение FullBundle
330   Вызывает FullBundle.Reset()
332 Возвращает PartialBundle.Head ? PartialBundle.PopHead() : nullptr
```

<a id="sym-1215289"></a>

## FMallocBinnedCommonBase::FFreeBlockList::RecyleFull

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 337 · function

```
FBundleNode * FMallocBinnedCommonBase::FFreeBlockList::RecyleFull(uint32 InPoolIndex,T & InGlobalRecycler)
```

AST · строки 337–350

```
339 Объявляет — FBundleNode* Result = nullptr;
340 Если (FullBundle.Head)
342   Записывает в FullBundle.Head->Count значение FullBundle.Count
343   Если (!InGlobalRecycler.PushBundle(InPoolIndex, FullBundle.Head))
345     Записывает в Result значение FullBundle.Head
347   Вызывает FullBundle.Reset()
349 Возвращает Result
```

<a id="sym-1215290"></a>

## FMallocBinnedCommonBase::FFreeBlockList::ObtainPartial

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 353 · function

```
bool FMallocBinnedCommonBase::FFreeBlockList::ObtainPartial(uint32 InPoolIndex,T & InGlobalRecycler)
```

AST · строки 353–367

```
355 Если (!PartialBundle.Head)
357   Записывает в PartialBundle.Count значение 0
358   Записывает в PartialBundle.Head значение InGlobalRecycler.PopBundle(InPoolIndex)
359   Если (PartialBundle.Head)
361     Записывает в PartialBundle.Count значение PartialBundle.Head->Count
362     Возвращает true
364   Возвращает false
366 Возвращает true
```

<a id="sym-1215291"></a>

## FMallocBinnedCommonBase::FFreeBlockList::PopBundles

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 369 · function

```
FBundleNode * FMallocBinnedCommonBase::FFreeBlockList::PopBundles(uint32 InPoolIndex)
```

AST · строки 369–401

```
371 Объявляет — FBundleNode* Partial = PartialBundle.Head;
372 Если (Partial)
374   Вызывает PartialBundle.Reset()
377 Объявляет — FBundleNode* Full = FullBundle.Head;
378 Если (Full)
380   Вызывает FullBundle.Reset()
383 Объявляет — FBundleNode* Result = Partial;
384 Если (Result)
386   Объявляет — FBundleNode* Prev = Result;
387   Объявляет — FBundleNode* Next = Result->GetNextNodeInCurrentBundle();
388   Цикл с условием — while (Next)
390     Записывает в Prev значение Next
391     Записывает в Next значение Next->GetNextNodeInCurrentBundle()
393   Вызывает Prev->SetNextNodeInCurrentBundle(Full)
395 Иначе
397   Записывает в Result значение Full
400 Возвращает Result
```

<a id="sym-1215292"></a>

## FMallocBinnedCommonBase::GetAllocatorStatsInternal

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 426 · prototype

```
void FMallocBinnedCommonBase::GetAllocatorStatsInternal(FGenericMemoryStats & OutStats,int64 TotalAllocatedSmallPoolMemory)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193414)

<a id="sym-1215293"></a>

## FMallocBinnedCommonBase::OutOfMemory

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 429 · function

```
void FMallocBinnedCommonBase::OutOfMemory(uint64 Size,uint32 Alignment=0)
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами Size, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 429–433

```
432 Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
```

<a id="sym-1215294"></a>

## FMallocBinnedCommonBase::UnrecognizedPointerFatalError

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 435 · prototype

```
void FMallocBinnedCommonBase::UnrecognizedPointerFatalError(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193415)

<a id="sym-1215295"></a>

## FMallocBinnedCommonBase::LogLargeAllocation

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 438 · prototype

```
void FMallocBinnedCommonBase::LogLargeAllocation(SIZE_T Size) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193416)

<a id="sym-1215296"></a>

## FMallocBinnedCommonBase::LogLargeAllocation

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 440 · function

```
void FMallocBinnedCommonBase::LogLargeAllocation(SIZE_T Size) const
```

Границы Ctags · строки 440–440

```
440 Пустое тело функции.
```

<a id="sym-1215297"></a>

## FMallocBinnedCommonBase::TrackBinAllocation

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 444 · prototype

```
void FMallocBinnedCommonBase::TrackBinAllocation(uint32 BinSize,uint32 TotalAllocatedMem)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193419)

<a id="sym-1215298"></a>

## TMallocBinnedCommon::FPoolHashBucket::FPoolHashBucket

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 464 · function

```
TMallocBinnedCommon::FPoolHashBucket::FPoolHashBucket()
```

AST · строки 464–470

```
466 Записывает в BucketIndex значение 0
467 Записывает в FirstPool значение nullptr
468 Записывает в Prev значение this
469 Записывает в Next значение this
```

<a id="sym-1215299"></a>

## TMallocBinnedCommon::FPoolHashBucket::Link

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 472 · function

```
void TMallocBinnedCommon::FPoolHashBucket::Link(FPoolHashBucket * After)
```

AST · строки 472–478

```
474 Записывает в After->Prev значение Prev
475 Записывает в After->Next значение this
476 Записывает в Prev->Next значение After
477 Записывает в this->Prev значение After
```

<a id="sym-1215300"></a>

## TMallocBinnedCommon::FPoolHashBucket::Unlink

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 480 · function

```
void TMallocBinnedCommon::FPoolHashBucket::Unlink()
```

AST · строки 480–486

```
482 Записывает в Next->Prev значение Prev
483 Записывает в Prev->Next значение Next
484 Записывает в Prev значение this
485 Записывает в Next значение this
```

<a id="sym-1215301"></a>

## TMallocBinnedCommon::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 490 · function

```
void TMallocBinnedCommon::GetAllocatorStats(FGenericMemoryStats & OutStats)
```

AST · строки 490–495

```
492 Ветка препроцессора — #if UE_MBC_ALLOCATOR_STATS
493   Вызывает GetAllocatorStatsInternal(OutStats, GetTotalAllocatedSmallPoolMemory())
```

<a id="sym-1215302"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::Get

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 504 · function

```
FPerThreadFreeBlockLists * TMallocBinnedCommon::FPerThreadFreeBlockLists::Get()
```

Границы Ctags · строки 504–517

```
512 Если (ThreadSingleton && ThreadSingleton->bLockedByOwnerThread)
514   Возвращает ThreadSingleton
516 Возвращает nullptr
```

<a id="sym-1215303"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::SetTLS

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 519 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::SetTLS()
```

AST · строки 519–533

```
521 Если (!ThreadSingleton)
523   Объявляет — const int64 TLSSize = Align(sizeof(FPerThreadFreeBlockLists), AllocType::OsAllocationGranularity);
524   Записывает в ThreadSingleton значение new (AllocType::AllocateMetaDataMemory(TLSSize)) FPerThreadFreeBlockLists()
525   Вызывает UE_MBC_UPDATE_STATS(TLSMemory.fetch_add(TLSSize, std::memory_order_relaxed))
527   Вызывает verify(ThreadSingleton)
528   Записывает в ThreadSingleton->bLockedByOwnerThread значение true
529   Вызывает ThreadSingleton->Lock()
531   Вызывает RegisterThreadFreeBlockLists(ThreadSingleton)
```

<a id="sym-1215304"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::UnlockTLS

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 535 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::UnlockTLS()
```

AST · строки 535–542

```
537 Если (ThreadSingleton)
539   Записывает в ThreadSingleton->bLockedByOwnerThread значение false
540   Вызывает ThreadSingleton->Unlock()
```

<a id="sym-1215305"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::LockTLS

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 544 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::LockTLS()
```

AST · строки 544–551

```
546 Если (ThreadSingleton)
548   Вызывает ThreadSingleton->Lock()
549   Записывает в ThreadSingleton->bLockedByOwnerThread значение true
```

<a id="sym-1215306"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::ClearTLS

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 553 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::ClearTLS()
```

AST · строки 553–569

```
555 Если (ThreadSingleton)
557   Объявляет — const int64 TLSSize = Align(sizeof(FPerThreadFreeBlockLists), AllocType::OsAllocationGranularity);
558   Вызывает UE_MBC_UPDATE_STATS(TLSMemory.fetch_sub(TLSSize, std::memory_order_relaxed))
560   Вызывает UnregisterThreadFreeBlockLists(ThreadSingleton)
561   Записывает в ThreadSingleton->bLockedByOwnerThread значение false
562   Вызывает ThreadSingleton->Unlock()
563   Вызывает ThreadSingleton->~FPerThreadFreeBlockLists()
565   Вызывает AllocType::FreeMetaDataMemory(ThreadSingleton, TLSSize)
567   Записывает в ThreadSingleton значение nullptr
```

<a id="sym-1215307"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::Malloc

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 571 · function

```
UE_FORCEINLINE_HINT void * TMallocBinnedCommon::FPerThreadFreeBlockLists::Malloc(uint32 InPoolIndex)
```

AST · строки 571–574

```
573 Возвращает FreeLists[InPoolIndex].PopFromFront(InPoolIndex)
```

<a id="sym-1215308"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::Free

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 577 · function

```
UE_FORCEINLINE_HINT bool TMallocBinnedCommon::FPerThreadFreeBlockLists::Free(void * InPtr,uint32 InPoolIndex,uint32 InBinSize)
```

AST · строки 577–580

```
579 Возвращает FreeLists[InPoolIndex].PushToFront(InPtr, InPoolIndex, InBinSize)
```

<a id="sym-1215309"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::CanFree

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 583 · function

```
UE_FORCEINLINE_HINT bool TMallocBinnedCommon::FPerThreadFreeBlockLists::CanFree(uint32 InPoolIndex,uint32 InBinSize) const
```

AST · строки 583–586

```
585 Возвращает FreeLists[InPoolIndex].CanPushToFront(InPoolIndex, InBinSize)
```

<a id="sym-1215310"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::RecycleFullBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 590 · function

```
FBundleNode * TMallocBinnedCommon::FPerThreadFreeBlockLists::RecycleFullBundle(uint32 InPoolIndex,T & InGlobalRecycler)
```

AST · строки 590–593

```
592 Возвращает FreeLists[InPoolIndex].RecyleFull(InPoolIndex, InGlobalRecycler)
```

<a id="sym-1215311"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::ObtainRecycledPartial

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 597 · function

```
bool TMallocBinnedCommon::FPerThreadFreeBlockLists::ObtainRecycledPartial(uint32 InPoolIndex,T & InGlobalRecycler)
```

AST · строки 597–600

```
599 Возвращает FreeLists[InPoolIndex].ObtainPartial(InPoolIndex, InGlobalRecycler)
```

<a id="sym-1215312"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::PopBundles

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 602 · function

```
FBundleNode * TMallocBinnedCommon::FPerThreadFreeBlockLists::PopBundles(uint32 InPoolIndex)
```

AST · строки 602–605

```
604 Возвращает FreeLists[InPoolIndex].PopBundles(InPoolIndex)
```

<a id="sym-1215313"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::Lock

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 607 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 607–610

```
609 Вызывает Mutex.Lock()
```

<a id="sym-1215314"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::TryLock

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 612 · function

```
bool TMallocBinnedCommon::FPerThreadFreeBlockLists::TryLock()
```

Возвращает результат Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает Mutex.TryLock()
```

<a id="sym-1215315"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::Unlock

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 617 · function

```
void TMallocBinnedCommon::FPerThreadFreeBlockLists::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 617–620

```
619 Вызывает Mutex.Unlock()
```

<a id="sym-1215316"></a>

## TMallocBinnedCommon::FPerThreadFreeBlockLists::UpdateEpoch

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 623 · function

```
bool TMallocBinnedCommon::FPerThreadFreeBlockLists::UpdateEpoch(uint64 NewEpoch)
```

AST · строки 623–632

```
625 Если (MemoryTrimEpoch >= NewEpoch)
627   Возвращает false
630 Записывает в MemoryTrimEpoch значение NewEpoch
631 Возвращает true
```

<a id="sym-1215317"></a>

## TMallocBinnedCommon::Internal::GetOrCreatePoolInfo

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 651 · function

```
PoolInfo * TMallocBinnedCommon::Internal::GetOrCreatePoolInfo(AllocType & Allocator,void * InPtr,typename PoolInfo::ECanary Kind)
```

AST · строки 651–737

```
656 Объявляет — auto CreatePoolArray = [&Allocator](uint64 NumPools) { const uint64 PoolArraySize = NumPools * sizeof(PoolInfo); void* Result = Allocator.AllocateMetaDataMemory(PoolArraySize); UE_MBC_UPDATE_STATS(PoolInfoMemory += PoolArraySize); if (!Result) { Allocator.ExternalAllocMutex.Unlock(); OutOfMemory(PoolArraySize); // OutOfMemory is fatal and does not return } DefaultConstructItems<PoolInfo>(Result, NumPools); return (PoolInfo*)Result; };
673 Объявляет — uint32 BucketIndex;
674 Объявляет — UPTRINT BucketIndexCollision;
675 Объявляет — uint32 PoolIndex;
676 Вызывает Allocator.PtrToPoolMapping.GetHashBucketAndPoolIndices(InPtr, BucketIndex, BucketIndexCollision, PoolIndex)
678 Объявляет — FPoolHashBucket* FirstBucket = &Allocator.HashBuckets[BucketIndex];
679 Объявляет — FPoolHashBucket* Collision = FirstBucket;
680 Тело цикла — do
682   Если (!Collision->FirstPool)
684     Записывает в Collision->BucketIndex значение BucketIndexCollision
685     Записывает в Collision->FirstPool значение CreatePoolArray(Allocator.NumPoolsPerPage)
686     Вызывает Collision->FirstPool[PoolIndex].SetCanary(Kind, false, true)
687     Возвращает &Collision->FirstPool[PoolIndex]
690   Если (Collision->BucketIndex == BucketIndexCollision)
692     Вызывает Collision->FirstPool[PoolIndex].SetCanary(Kind, false, false)
693     Возвращает &Collision->FirstPool[PoolIndex]
696   Записывает в Collision значение Collision->Next
680 Условие продолжения — (Collision != FirstBucket)
700 Если (!Allocator.HashBucketFreeList)
702   Записывает в Allocator.HashBucketFreeList значение (FPoolHashBucket*)Allocator.AllocateMetaDataMemory(AllocType::OsAllocationGranularity)
703   Вызывает UE_MBC_UPDATE_STATS(HashMemory += AllocType::OsAllocationGranularity)
705   Цикл — for (UPTRINT i = 0, n = AllocType::OsAllocationGranularity / sizeof(FPoolHashBucket); i < n; ++i)
707     Вызывает Allocator.HashBucketFreeList->Link(new (Allocator.HashBucketFreeList + i) FPoolHashBucket())
711 Объявляет — FPoolHashBucket* NextFree = Allocator.HashBucketFreeList->Next;
712 Объявляет — FPoolHashBucket* NewBucket = Allocator.HashBucketFreeList;
714 Вызывает NewBucket->Unlink()
716 Если (NextFree == NewBucket)
718   Записывает в NextFree значение nullptr
720 Записывает в Allocator.HashBucketFreeList значение NextFree
722 Если (!NewBucket->FirstPool)
724   Записывает в NewBucket->FirstPool значение CreatePoolArray(Allocator.NumPoolsPerPage)
725   Вызывает NewBucket->FirstPool[PoolIndex].SetCanary(Kind, false, true)
727 Иначе
729   Вызывает NewBucket->FirstPool[PoolIndex].SetCanary(Kind, false, false)
732 Записывает в NewBucket->BucketIndex значение BucketIndexCollision
734 Вызывает FirstBucket->Link(NewBucket)
736 Возвращает &NewBucket->FirstPool[PoolIndex]
```

<a id="sym-1215318"></a>

## TMallocBinnedCommon::Internal::GetOrCreatePoolInfo::__anon98d4a2890102

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 657 · function

```
TMallocBinnedCommon::Internal::GetOrCreatePoolInfo::__anon98d4a2890102(uint64 NumPools)
```

Лямбда AST · строки 657–671

```
656 Захват лямбды — [&Allocator]
658 Объявляет — const uint64 PoolArraySize = NumPools * sizeof(PoolInfo);
660 Объявляет — void* Result = Allocator.AllocateMetaDataMemory(PoolArraySize);
661 Вызывает UE_MBC_UPDATE_STATS(PoolInfoMemory += PoolArraySize)
663 Если (!Result)
665   Вызывает Allocator.ExternalAllocMutex.Unlock()
666   Вызывает OutOfMemory(PoolArraySize)
669 Вызывает DefaultConstructItems<PoolInfo>(Result, NumPools)
670 Возвращает (PoolInfo*)Result
```

<a id="sym-1215319"></a>

## TMallocBinnedCommon::Internal::FindPoolInfo

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 739 · function

```
PoolInfo * TMallocBinnedCommon::Internal::FindPoolInfo(AllocType & Allocator,void * InPtr)
```

AST · строки 739–759

```
741 Объявляет — uint32 BucketIndex;
742 Объявляет — UPTRINT BucketIndexCollision;
743 Объявляет — uint32 PoolIndex;
744 Вызывает Allocator.PtrToPoolMapping.GetHashBucketAndPoolIndices(InPtr, BucketIndex, BucketIndexCollision, PoolIndex)
746 Объявляет — FPoolHashBucket* FirstBucket = &Allocator.HashBuckets[BucketIndex];
747 Объявляет — FPoolHashBucket* Collision = FirstBucket;
748 Тело цикла — do
750   Если (Collision->BucketIndex == BucketIndexCollision)
752     Возвращает &Collision->FirstPool[PoolIndex]
755   Записывает в Collision значение Collision->Next
748 Условие продолжения — (Collision != FirstBucket)
758 Возвращает nullptr
```

<a id="sym-1215320"></a>

## TMallocBinnedCommon::GetFreeBlockListsRegistrationMutex

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 762 · function

```
UE::FPlatformRecursiveMutex & TMallocBinnedCommon::GetFreeBlockListsRegistrationMutex()
```

Границы Ctags · строки 762–766

```
764 Объявляет — static UE::FPlatformRecursiveMutex FreeBlockListsRegistrationMutex;
765 Возвращает FreeBlockListsRegistrationMutex
```

<a id="sym-1215321"></a>

## TMallocBinnedCommon::GetRegisteredFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 768 · function

```
TArray<FPerThreadFreeBlockLists * > & TMallocBinnedCommon::GetRegisteredFreeBlockLists()
```

Границы Ctags · строки 768–772

```
770 Объявляет — static TArray<FPerThreadFreeBlockLists*> RegisteredFreeBlockLists;
771 Возвращает RegisteredFreeBlockLists
```

<a id="sym-1215322"></a>

## TMallocBinnedCommon::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 774 · function

```
void TMallocBinnedCommon::SetupTLSCachesOnCurrentThread()
```

AST · строки 774–784

```
778 Если (!GMallocBinnedPerThreadCaches)
780   Завершает вызов без значения
783 Вызывает FPerThreadFreeBlockLists::SetTLS()
```

<a id="sym-1215323"></a>

## TMallocBinnedCommon::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 786 · function

```
void TMallocBinnedCommon::ClearAndDisableTLSCachesOnCurrentThread()
```

AST · строки 786–796

```
790 Если (UE_MBC_SUPPORT_RUNTIME_TLC_TOGGLE || GMallocBinnedPerThreadCaches)
793   Вызывает ((AllocType*)this)->FlushCurrentThreadCacheInternal()
794   Вызывает FPerThreadFreeBlockLists::ClearTLS()
```

<a id="sym-1215324"></a>

## TMallocBinnedCommon::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 798 · function

```
void TMallocBinnedCommon::MarkTLSCachesAsUsedOnCurrentThread()
```

AST · строки 798–807

```
802 Если (UE_MBC_SUPPORT_RUNTIME_TLC_TOGGLE || GMallocBinnedPerThreadCaches)
805   Вызывает FPerThreadFreeBlockLists::LockTLS()
```

<a id="sym-1215325"></a>

## TMallocBinnedCommon::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 809 · function

```
void TMallocBinnedCommon::MarkTLSCachesAsUnusedOnCurrentThread()
```

AST · строки 809–821

```
813 Если (UE_MBC_SUPPORT_RUNTIME_TLC_TOGGLE || GMallocBinnedPerThreadCaches)
816   Объявляет — const bool bNewEpochOnly = true;
817   Вызывает ((AllocType*)this)->FlushCurrentThreadCacheInternal(bNewEpochOnly)
819   Вызывает FPerThreadFreeBlockLists::UnlockTLS()
```

<a id="sym-1215326"></a>

## TMallocBinnedCommon::QuantizeSizeCommon

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 823 · function

```
SIZE_T TMallocBinnedCommon::QuantizeSizeCommon(SIZE_T Count,uint32 Alignment,const AllocType & Alloc) const
```

AST · строки 823–856

```
825 Вызывает checkSlow(FMath::IsPowerOfTwo(Alignment))
826 Объявляет — SIZE_T SizeOut;
827 Если ((Count <= MAX_SMALL_POOL_SIZE) & (Alignment <= UE_MBC_STANDARD_ALIGNMENT))
829   Записывает в SizeOut значение Alloc.PoolIndexToBinSize(BoundSizeToPoolIndex(Count, Alloc.MemSizeToPoolIndex))
830   Вызывает check(SizeOut >= Count)
831   Возвращает SizeOut
833 Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
834 Записывает в Count значение Align(Count, Alignment)
835 Если ((Count <= MAX_SMALL_POOL_SIZE) & (Alignment <= UE_MBC_MAX_SMALL_POOL_ALIGNMENT))
837   Объявляет — uint32 PoolIndex = BoundSizeToPoolIndex(Count, Alloc.MemSizeToPoolIndex);
838   Тело цикла — do
840     Объявляет — const uint32 BinSize = Alloc.PoolIndexToBinSize(PoolIndex);
841     Если (IsAligned(BinSize, Alignment))
843       Записывает в SizeOut значение SIZE_T(BinSize)
844       Вызывает check(SizeOut >= Count)
845       Возвращает SizeOut
848     Операция — PoolIndex++
838   Условие продолжения — (PoolIndex < NUM_SMALL_POOLS)
852 Записывает в Alignment значение FPlatformMath::Max<uint32>(Alignment, Alloc.OsAllocationGranularity)
853 Записывает в SizeOut значение Align(Count, Alignment)
854 Вызывает check(SizeOut >= Count)
855 Возвращает SizeOut
```

<a id="sym-1215327"></a>

## TMallocBinnedCommon::BoundSizeToPoolIndex

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 858 · function

```
uint32 TMallocBinnedCommon::BoundSizeToPoolIndex(SIZE_T Size,const uint8 (& MemSizeToPoolIndex)[SIZE_TO_POOL_INDEX_NUM]) const
```

AST · строки 858–865

```
860 Объявляет — const auto Index = ((Size + UE_MBC_MIN_SMALL_POOL_ALIGNMENT - 1) >> UE_MBC_BIN_SIZE_SHIFT);
861 Вызывает checkSlow(Index >= 0 && Index < SIZE_TO_POOL_INDEX_NUM)
862 Объявляет — const uint32 PoolIndex = uint32(MemSizeToPoolIndex[Index]);
863 Вызывает checkSlow(PoolIndex >= 0 && PoolIndex < NUM_SMALL_POOLS)
864 Возвращает PoolIndex
```

<a id="sym-1215328"></a>

## TMallocBinnedCommon::PromoteToLargerBin

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 868 · function

```
FORCENOINLINE bool TMallocBinnedCommon::PromoteToLargerBin(SIZE_T & Size,uint32 & Alignment,const AllocType & Alloc) const
```

AST · строки 868–894

```
873 Записывает в Alignment значение FMath::Max<uint32>(Alignment, UE_MBC_STANDARD_ALIGNMENT)
874 Объявляет — const SIZE_T AlignedSize = Align(Size, Alignment);
875 Если (UNLIKELY((AlignedSize <= MAX_SMALL_POOL_SIZE) && (Alignment <= UE_MBC_MAX_SMALL_POOL_ALIGNMENT)))
877   Объявляет — uint32 PoolIndex = BoundSizeToPoolIndex(AlignedSize, Alloc.MemSizeToPoolIndex);
878   Тело цикла — do
880     Объявляет — const uint32 BlockSize = Alloc.PoolIndexToBinSize(PoolIndex);
881     Если (IsAligned(BlockSize, Alignment))
884       Записывает в Size значение SIZE_T(BlockSize)
885       Записывает в Alignment значение UE_MBC_STANDARD_ALIGNMENT
886       Возвращает true
889     Операция — PoolIndex++
878   Условие продолжения — (PoolIndex < NUM_SMALL_POOLS)
893 Возвращает false
```

<a id="sym-1215329"></a>

## TMallocBinnedCommon::GetAllocationSizeExternal

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 896 · function

```
bool TMallocBinnedCommon::GetAllocationSizeExternal(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 896–923

```
898 Если (((AllocType*)this)->GetSmallAllocationSize(Ptr, SizeOut))
900   Возвращает true
902 Если (!Ptr)
904   Возвращает false
907 Объявляет — typename AllocType::FPoolInfo* Pool;
910 Объявляет — UE::TUniqueLock Lock(ExternalAllocMutex);
911 Записывает в Pool значение Internal::FindPoolInfo(*(AllocType*)this, Ptr)
914 Если (!Pool)
916   Вызывает UnrecognizedPointerFatalError(Ptr)
918 Объявляет — const SIZE_T PoolOsBytes = Pool->GetOsAllocatedBytes();
919 Объявляет — const SIZE_T PoolOSRequestedBytes = Pool->GetOSRequestedBytes();
920 Вызывает checkf(PoolOSRequestedBytes <= PoolOsBytes, TEXT("FMallocBinned::GetAllocationSizeExternal %zu %zu"), PoolOSRequestedBytes, PoolOsBytes)
921 Записывает в SizeOut значение PoolOsBytes
922 Возвращает true
```

<a id="sym-1215330"></a>

## TMallocBinnedCommon::GetTotalAllocatedSmallPoolMemory

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 926 · function

```
int64 TMallocBinnedCommon::GetTotalAllocatedSmallPoolMemory() const
```

AST · строки 926–940

```
929 Объявляет — int64 FreeBlockAllocatedMemory = 0;
931 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
932 Перебор — for (const FPerThreadFreeBlockLists* FreeBlockLists : GetRegisteredFreeBlockLists())
934   Обновляет FreeBlockAllocatedMemory операцией += с FreeBlockLists->AllocatedMemory
936 Обновляет FreeBlockAllocatedMemory операцией += с ConsolidatedMemory.load(std::memory_order_relaxed)
939 Возвращает AllocatedSmallPoolMemory.load(std::memory_order_relaxed) + FreeBlockAllocatedMemory
```

<a id="sym-1215331"></a>

## TMallocBinnedCommon::AllocateHashBuckets

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 943 · function

```
void TMallocBinnedCommon::AllocateHashBuckets()
```

AST · строки 943–952

```
945 Объявляет — const uint64 MaxHashBuckets = PtrToPoolMapping.GetMaxHashBuckets();
946 Объявляет — const uint64 HashAllocSize = Align(MaxHashBuckets * sizeof(FPoolHashBucket), OsAllocationGranularity);
947 Записывает в HashBuckets значение (FPoolHashBucket*)AllocType::AllocateMetaDataMemory(HashAllocSize)
948 Вызывает UE_MBC_UPDATE_STATS(HashMemory += HashAllocSize)
949 Вызывает verify(HashBuckets)
951 Вызывает DefaultConstructItems<FPoolHashBucket>(HashBuckets, MaxHashBuckets)
```

<a id="sym-1215332"></a>

## TMallocBinnedCommon::RegisterThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 958 · function

```
void TMallocBinnedCommon::RegisterThreadFreeBlockLists(FPerThreadFreeBlockLists * FreeBlockLists)
```

AST · строки 958–963

```
961 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
962 Вызывает GetRegisteredFreeBlockLists().Add(FreeBlockLists)
```

<a id="sym-1215333"></a>

## TMallocBinnedCommon::UnregisterThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedCommon.h, строка 965 · function

```
void TMallocBinnedCommon::UnregisterThreadFreeBlockLists(FPerThreadFreeBlockLists * FreeBlockLists)
```

AST · строки 965–971

```
968 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
969 Вызывает GetRegisteredFreeBlockLists().Remove(FreeBlockLists)
970 Вызывает UE_MBC_UPDATE_STATS(ConsolidatedMemory.fetch_add(FreeBlockLists->AllocatedMemory, std::memory_order_relaxed))
```

<a id="sym-1215334"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 13 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(MallocBinned)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1215335"></a>

## FNoAllocScopeCycleCounter::FNoAllocScopeCycleCounter

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 20 · function

```
FNoAllocScopeCycleCounter::FNoAllocScopeCycleCounter(const ANSICHAR * InStatString)
```

AST · строки 20–27

```
22 Если (FFrameProProfiler::IsThreadContextReady() && GCycleStatsShouldEmitNamedEvents)
24   Записывает в StatString значение InStatString
25   Вызывает FFrameProProfiler::PushEvent(StatString)
```

<a id="sym-1215336"></a>

## FNoAllocScopeCycleCounter::~FNoAllocScopeCycleCounter

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 29 · function

```
FNoAllocScopeCycleCounter::~FNoAllocScopeCycleCounter()
```

AST · строки 29–35

```
31 Если (StatString)
33   Вызывает FFrameProProfiler::PopEvent(StatString)
```

<a id="sym-1215337"></a>

## MallocBinnedPrivate::TGlobalRecycler::PushBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 50 · function

```
bool MallocBinnedPrivate::TGlobalRecycler::PushBundle(uint32 InPoolIndex,FMallocBinnedCommonBase::FBundleNode * InBundle)
```

AST · строки 50–64

```
52 Объявляет — const uint32 NumCachedBundles = FMath::Min<uint32>(GMallocBinnedMaxBundlesBeforeRecycle, UE_DEFAULT_GMallocBinnedMaxBundlesBeforeRecycle);
53 Цикл — for (uint32 Slot = 0; Slot < NumCachedBundles; Slot++)
55   Если (!Bundles[InPoolIndex].FreeBundles[Slot])
57     Если (!FPlatformAtomics::InterlockedCompareExchangePointer((void**)&Bundles[InPoolIndex].FreeBundles[Slot], InBundle, nullptr))
59       Возвращает true
63 Возвращает false
```

<a id="sym-1215338"></a>

## MallocBinnedPrivate::TGlobalRecycler::PopBundle

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 66 · function

```
FMallocBinnedCommonBase::FBundleNode * MallocBinnedPrivate::TGlobalRecycler::PopBundle(uint32 InPoolIndex)
```

AST · строки 66–81

```
68 Объявляет — const uint32 NumCachedBundles = FMath::Min<uint32>(GMallocBinnedMaxBundlesBeforeRecycle, UE_DEFAULT_GMallocBinnedMaxBundlesBeforeRecycle);
69 Цикл — for (uint32 Slot = 0; Slot < NumCachedBundles; Slot++)
71   Объявляет — FMallocBinnedCommonBase::FBundleNode* Result = Bundles[InPoolIndex].FreeBundles[Slot];
72   Если (Result)
74     Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&Bundles[InPoolIndex].FreeBundles[Slot], nullptr, Result) == Result)
76       Возвращает Result
80 Возвращает nullptr
```

<a id="sym-1215339"></a>

## MallocBinnedPrivate::TGlobalRecycler::FBundlePointer::FBundlePointer

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 88 · function

```
MallocBinnedPrivate::TGlobalRecycler::FBundlePointer::FBundlePointer()
```

AST · строки 88–91

```
90 Вызывает DefaultConstructItems<FMallocBinnedCommonBase::FBundleNode*>(FreeBundles, UE_DEFAULT_GMallocBinnedMaxBundlesBeforeRecycle)
```

<a id="sym-1215340"></a>

## FMallocBinnedCommonUtils::TrimThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 103 · function

```
void FMallocBinnedCommonUtils::TrimThreadFreeBlockLists(AllocType & Allocator,typename AllocType::FPerThreadFreeBlockLists * FreeBlockLists)
```

AST · строки 103–118

```
105 Если (FreeBlockLists)
107   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMallocBinnedCommonUtils::TrimThreadFreeBlockLists)
109   Цикл — for (int32 PoolIndex = 0; PoolIndex != AllocType::NUM_SMALL_POOLS; ++PoolIndex)
111     Объявляет — typename AllocType::FBundleNode* Bundles = FreeBlockLists->PopBundles(PoolIndex);
112     Если (Bundles)
114       Вызывает Allocator.FreeBundles(Bundles, PoolIndex)
```

<a id="sym-1215341"></a>

## FMallocBinnedCommonUtils::FlushCurrentThreadCache

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 121 · function

```
void FMallocBinnedCommonUtils::FlushCurrentThreadCache(AllocType & Allocator,bool bNewEpochOnly=false)
```

AST · строки 121–140

```
123 Если (typename AllocType::FPerThreadFreeBlockLists* Lists = AllocType::FPerThreadFreeBlockLists::Get())
125   Если (Lists->UpdateEpoch(Allocator.MemoryTrimEpoch.load(std::memory_order_relaxed)) || !bNewEpochOnly)
127     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMallocBinnedCommonUtils::FlushCurrentThreadCache)
128     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocBinnedCommonUtils_FlushCurrentThreadCache)
130     Объявляет — const double StartTimeInner = FPlatformTime::Seconds();
131     Вызывает TrimThreadFreeBlockLists(Allocator, Lists)
132     Объявляет — const double WaitForTrimTime = FPlatformTime::Seconds() - StartTimeInner;
134     Если (WaitForTrimTime > GMallocBinnedFlushThreadCacheMaxWaitTime)
136       Вызывает UE_LOGF(LogMemory, Warning, "FMalloc%ls took %6.2fms to wait for mutex AND trim.", Allocator.GetDescriptiveName(), WaitForTrimTime * 1000.0f)
```

<a id="sym-1215342"></a>

## FMallocBinnedCommonUtils::Trim

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 143 · function

```
void FMallocBinnedCommonUtils::Trim(AllocType & Allocator)
```

AST · строки 143–189

```
146 Вызывает Allocator.MemoryTrimEpoch.fetch_add(1, std::memory_order_relaxed)
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocBinnedCommonUtils_Trim)
152 Если (!PLATFORM_DESKTOP && GMallocBinnedFlushRegisteredThreadCachesOnOneThread != 0)
154   Объявляет — UE::TUniqueLock FreeBlockLock(AllocType::GetFreeBlockListsRegistrationMutex());
155   Перебор — for (typename AllocType::FPerThreadFreeBlockLists* BlockList : AllocType::GetRegisteredFreeBlockLists())
159     Если (BlockList->TryLock())
163       Если (BlockList->UpdateEpoch(Allocator.MemoryTrimEpoch.load(std::memory_order_relaxed)))
165         Вызывает TrimThreadFreeBlockLists(Allocator, BlockList)
167       Вызывает BlockList->Unlock()
172 Объявляет — TFunction<void(ENamedThreads::Type CurrentThread)> Broadcast = [&Allocator](ENamedThreads::Type MyThread) { // We might already have updated the Epoch so we can skip doing anything costly (i.e. Mutex) in that case. const bool bNewEpochOnly = true; FlushCurrentThreadCache(Allocator, bNewEpochOnly); };
181 Если (PLATFORM_DESKTOP)
183   Вызывает FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes(false, false, Broadcast)
185 Иначе
187   Вызывает FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes(FPlatformProcess::SupportsMultithreading() && FApp::ShouldUseThreadingForPerformance(), false, Broadcast)
```

<a id="sym-1215343"></a>

## FMallocBinnedCommonUtils::Trim::__anon3e62fe7a0102

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 174 · function

```
FMallocBinnedCommonUtils::Trim::__anon3e62fe7a0102(ENamedThreads::Type MyThread)
```

Лямбда AST · строки 174–178

```
173 Захват лямбды — [&Allocator]
176 Объявляет — const bool bNewEpochOnly = true;
177 Вызывает FlushCurrentThreadCache(Allocator, bNewEpochOnly)
```

<a id="sym-1215344"></a>

## FMallocBinnedCommonUtils::UpdateStatsCommon

Source/Runtime/Core/Public/HAL/MallocBinnedCommonUtils.h, строка 192 · function

```
void FMallocBinnedCommonUtils::UpdateStatsCommon(const AllocType & Alloc)
```

AST · строки 192–245

```
194 Ветка препроцессора — #if UE_MBC_ALLOCATOR_STATS && CSV_PROFILER_STATS
195   Если (!GMallocBinnedEnableCSVStats && !FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(MallocBinned)))
197     Завершает вызов без значения
200   Объявляет — constexpr int32 NumSmallPools = AllocType::NUM_SMALL_POOLS;
202   Вызывает FCsvProfiler::Get()->EnableCategoryByIndex(CSV_CATEGORY_INDEX(MallocBinned), true)
204   Объявляет — static bool bFirstTime = true;
205   Объявляет — static FName FragmentationsStats[NumSmallPools];
206   Объявляет — static FName WasteStats[NumSmallPools];
207   Объявляет — static FName TotalMemStats[NumSmallPools];
209   Если (bFirstTime)
211     Цикл — for (int32 i = 0; i < NumSmallPools; i++)
213       Объявляет — const int BinSize = Alloc.PoolIndexToBinSize(i);
215       Объявляет — TCHAR Name[64];
216       Вызывает FCString::Sprintf(Name, TEXT("FragmentationBin%d"), BinSize)
217       Записывает в FragmentationsStats[i] значение FName(Name)
219       Вызывает FCString::Sprintf(Name, TEXT("WasteBin%d"), BinSize)
220       Записывает в WasteStats[i] значение FName(Name)
222       Вызывает FCString::Sprintf(Name, TEXT("TotalMemBin%d"), BinSize)
223       Записывает в TotalMemStats[i] значение FName(Name)
226     Записывает в bFirstTime значение false
229   Цикл — for (int32 i = 0; i < NumSmallPools; i++)
231     Объявляет — const float Fragmentation = 1.0f - (float)Alloc.SmallPoolTables[i].TotalUsedBins / (float)Alloc.SmallPoolTables[i].TotalAllocatedBins;
232     Вызывает FCsvProfiler::RecordCustomStat(FragmentationsStats[i], CSV_CATEGORY_INDEX(MallocBinned), int(Fragmentation * 100.0f), ECsvCustomStatOp::Set)
234     Объявляет — const float TotalMem = (float)Alloc.SmallPoolTables[i].TotalAllocatedMem / 1024.0f / 1024.0f;
235     Вызывает FCsvProfiler::RecordCustomStat(TotalMemStats[i], CSV_CATEGORY_INDEX(MallocBinned), TotalMem, ECsvCustomStatOp::Set)
237     Вызывает FCsvProfiler::RecordCustomStat(WasteStats[i], CSV_CATEGORY_INDEX(MallocBinned), TotalMem * Fragmentation, ECsvCustomStatOp::Set)
240   Вызывает CSV_CUSTOM_STAT(MallocBinned, RequestedSmallPoolMemoryMB, (float)Alloc.GetTotalAllocatedSmallPoolMemory() / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
241   Вызывает CSV_CUSTOM_STAT(MallocBinned, TotalAllocatedSmallPoolMemoryMB, (float)Alloc.AllocatedOSSmallPoolMemory.load(std::memory_order_relaxed) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
242   Вызывает CSV_CUSTOM_STAT(MallocBinned, RequestedLargeAllocsMemoryMB, (float)Alloc.AllocatedLargePoolMemory.load(std::memory_order_relaxed) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
243   Вызывает CSV_CUSTOM_STAT(MallocBinned, TotalAllocatedLargeAllocsMemoryMB, (float)Alloc.AllocatedLargePoolMemoryWAlignment.load(std::memory_order_relaxed) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
```

<a id="sym-1215345"></a>

## FMallocBinnedGPU::FGPUMemoryBlockProxy::FGPUMemoryBlockProxy

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 94 · function

```
FMallocBinnedGPU::FGPUMemoryBlockProxy::FGPUMemoryBlockProxy(void * InGPUMemory)
```

AST · строки 94–98

```
95 Инициализирует — : GPUMemory(InGPUMemory)
97 Вызывает check(GPUMemory)
```

<a id="sym-1215346"></a>

## FMallocBinnedGPU::FFreeBlock::FFreeBlock

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 108 · function

```
FMallocBinnedGPU::FFreeBlock::FFreeBlock(uint32 InPageSize,uint32 InBlockSize,uint32 InPoolIndex,uint8 MinimumAlignmentShift)
```

AST · строки 108–116

```
109 Инициализирует — : BlockSizeShifted(InBlockSize >> MinimumAlignmentShift) , PoolIndex(InPoolIndex) , Canary(CANARY_VALUE) , NextFreeBlock(nullptr)
114 Вызывает check(InPoolIndex < MAX_uint8 && (InBlockSize >> MinimumAlignmentShift) <= MAX_uint16)
115 Записывает в NumFreeBlocks значение InPageSize / InBlockSize
```

<a id="sym-1215347"></a>

## FMallocBinnedGPU::FFreeBlock::GetNumFreeRegularBlocks

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 118 · function

```
UE_FORCEINLINE_HINT uint32 FMallocBinnedGPU::FFreeBlock::GetNumFreeRegularBlocks() const
```

AST · строки 118–121

```
120 Возвращает NumFreeBlocks
```

<a id="sym-1215348"></a>

## FMallocBinnedGPU::FFreeBlock::IsCanaryOk

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 122 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedGPU::FFreeBlock::IsCanaryOk() const
```

Результат определяет оператор == для левого операнда Canary и правого операнда FFreeBlock::CANARY_VALUE.

AST · строки 122–125

```
124 Возвращает Canary == FFreeBlock::CANARY_VALUE
```

<a id="sym-1215349"></a>

## FMallocBinnedGPU::FFreeBlock::CanaryTest

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 127 · function

```
void FMallocBinnedGPU::FFreeBlock::CanaryTest() const
```

AST · строки 127–133

```
129 Если (!IsCanaryOk())
131   Вызывает CanaryFail()
```

<a id="sym-1215350"></a>

## FMallocBinnedGPU::FFreeBlock::CanaryFail

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 134 · prototype

```
void FMallocBinnedGPU::FFreeBlock::CanaryFail() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193474)

<a id="sym-1215351"></a>

## FMallocBinnedGPU::FFreeBlock::AllocateRegularBlock

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 136 · function

```
void * FMallocBinnedGPU::FFreeBlock::AllocateRegularBlock(uint8 MinimumAlignmentShift)
```

AST · строки 136–140

```
138 Операция — --NumFreeBlocks
139 Возвращает (uint8*)(((FGPUMemoryBlockProxy*)this)->GPUMemory) + NumFreeBlocks * (uint32(BlockSizeShifted) << MinimumAlignmentShift)
```

<a id="sym-1215352"></a>

## FMallocBinnedGPU::FPtrToPoolMapping::FPtrToPoolMapping

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 166 · function

```
FMallocBinnedGPU::FPtrToPoolMapping::FPtrToPoolMapping()
```

AST · строки 166–172

```
167 Инициализирует — : PtrToPoolPageBitShift(0) , HashKeyShift(0) , PoolMask(0) , MaxHashBuckets(0)
171 Пустое тело функции.
```

<a id="sym-1215353"></a>

## FMallocBinnedGPU::FPtrToPoolMapping::FPtrToPoolMapping

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 173 · function

```
FMallocBinnedGPU::FPtrToPoolMapping::FPtrToPoolMapping(uint32 InPageSize,uint64 InNumPoolsPerPage,uint64 AddressLimit)
```

Передаёт управление Init с аргументами InPageSize, InNumPoolsPerPage, AddressLimit. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Init(InPageSize, InNumPoolsPerPage, AddressLimit)
```

<a id="sym-1215354"></a>

## FMallocBinnedGPU::FPtrToPoolMapping::Init

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 178 · function

```
void FMallocBinnedGPU::FPtrToPoolMapping::Init(uint32 InPageSize,uint64 InNumPoolsPerPage,uint64 AddressLimit)
```

AST · строки 178–186

```
180 Объявляет — uint64 PoolPageToPoolBitShift = FPlatformMath::CeilLogTwo(InNumPoolsPerPage);
182 Записывает в PtrToPoolPageBitShift значение FPlatformMath::CeilLogTwo(InPageSize)
183 Записывает в HashKeyShift значение PtrToPoolPageBitShift + PoolPageToPoolBitShift
184 Записывает в PoolMask значение (1ull << PoolPageToPoolBitShift) - 1
185 Записывает в MaxHashBuckets значение AddressLimit >> HashKeyShift
```

<a id="sym-1215355"></a>

## FMallocBinnedGPU::FPtrToPoolMapping::GetHashBucketAndPoolIndices

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 188 · function

```
void FMallocBinnedGPU::FPtrToPoolMapping::GetHashBucketAndPoolIndices(const void * InPtr,uint32 & OutBucketIndex,UPTRINT & OutBucketCollision,uint32 & OutPoolIndex) const
```

AST · строки 188–193

```
190 Записывает в OutBucketCollision значение (UPTRINT)InPtr >> HashKeyShift
191 Записывает в OutBucketIndex значение uint32(OutBucketCollision & (MaxHashBuckets - 1))
192 Записывает в OutPoolIndex значение ((UPTRINT)InPtr >> PtrToPoolPageBitShift) & PoolMask
```

<a id="sym-1215356"></a>

## FMallocBinnedGPU::FPtrToPoolMapping::GetMaxHashBuckets

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 195 · function

```
UE_FORCEINLINE_HINT uint64 FMallocBinnedGPU::FPtrToPoolMapping::GetMaxHashBuckets() const
```

AST · строки 195–198

```
197 Возвращает MaxHashBuckets
```

<a id="sym-1215357"></a>

## FMallocBinnedGPU::FBundle::FBundle

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 223 · function

```
UE_FORCEINLINE_HINT FMallocBinnedGPU::FBundle::FBundle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Reset()
```

<a id="sym-1215358"></a>

## FMallocBinnedGPU::FBundle::Reset

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 228 · function

```
void FMallocBinnedGPU::FBundle::Reset()
```

AST · строки 228–232

```
230 Записывает в Head значение nullptr
231 Записывает в Count значение 0
```

<a id="sym-1215359"></a>

## FMallocBinnedGPU::FBundle::PushHead

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 234 · function

```
void FMallocBinnedGPU::FBundle::PushHead(FBundleNode * Node)
```

AST · строки 234–240

```
236 Записывает в Node->NextNodeInCurrentBundle значение Head
237 Записывает в Node->NextBundle значение nullptr
238 Записывает в Head значение Node
239 Операция — Count++
```

<a id="sym-1215360"></a>

## FMallocBinnedGPU::FBundle::PopHead

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 242 · function

```
FBundleNode * FMallocBinnedGPU::FBundle::PopHead()
```

AST · строки 242–249

```
244 Объявляет — FBundleNode* Result = Head;
246 Операция — Count--
247 Записывает в Head значение Head->NextNodeInCurrentBundle
248 Возвращает Result
```

<a id="sym-1215361"></a>

## FMallocBinnedGPU::FFreeBlockList::PushToFront

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 258 · function

```
bool FMallocBinnedGPU::FFreeBlockList::PushToFront(FMallocBinnedGPU & Allocator,void * InPtr,uint32 InPoolIndex,uint32 InBlockSize,const FArenaParams & LocalArenaParams)
```

AST с фрагментами · строки 258–274

```
260 Вызывает check(InPtr)
262 Если ((PartialBundle.Count >= (uint32)LocalArenaParams.MaxBlocksPerBundle) | (PartialBundle.Count * InBlockSize >= (uint32)LocalArenaParams.MaxSizePerBundle))
264   Если (FullBundle.Head)
266     Возвращает false
268   Записывает в FullBundle значение PartialBundle
269   Вызывает PartialBundle.Reset()
271 Вызывает PartialBundle.PushHead((FBundleNode*)new FGPUMemoryBlockProxy(InPtr))
272 Вызывает MBG_STAT(Allocator.GPUProxyMemory += sizeof(FGPUMemoryBlockProxy);)
273 Возвращает true
```

<a id="sym-1215362"></a>

## FMallocBinnedGPU::FFreeBlockList::CanPushToFront

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 275 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedGPU::FFreeBlockList::CanPushToFront(uint32 InPoolIndex,uint32 InBlockSize,const FArenaParams & LocalArenaParams)
```

AST · строки 275–278

```
277 Возвращает !((!!FullBundle.Head) & ((PartialBundle.Count >= (uint32)LocalArenaParams.MaxBlocksPerBundle) | (PartialBundle.Count * InBlockSize >= (uint32)LocalArenaParams.MaxSizePerBundle)))
```

<a id="sym-1215363"></a>

## FMallocBinnedGPU::FFreeBlockList::PopFromFront

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 279 · function

```
void * FMallocBinnedGPU::FFreeBlockList::PopFromFront(FMallocBinnedGPU & Allocator,uint32 InPoolIndex)
```

AST с фрагментами · строки 279–296

```
281 Если ((!PartialBundle.Head) & (!!FullBundle.Head))
283   Записывает в PartialBundle значение FullBundle
284   Вызывает FullBundle.Reset()
286 Объявляет — void *Result = nullptr;
287 Если (PartialBundle.Head)
289   Объявляет — FGPUMemoryBlockProxy* Proxy = (FGPUMemoryBlockProxy*)PartialBundle.PopHead();
290   Записывает в Result значение Proxy->GPUMemory
291   Вызывает check(Result)
292   Операция — delete Proxy
293   Вызывает MBG_STAT(Allocator.GPUProxyMemory -= sizeof(FGPUMemoryBlockProxy);)
295 Возвращает Result
```

<a id="sym-1215364"></a>

## FMallocBinnedGPU::FFreeBlockList::RecyleFull

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 299 · prototype

```
FBundleNode * FMallocBinnedGPU::FFreeBlockList::RecyleFull(FArenaParams & LocalArenaParams,FGlobalRecycler & GGlobalRecycler,uint32 InPoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193470)

Комментарий исходника

```
tries to recycle the full bundle, if that fails, it is returned for freeing
```

<a id="sym-1215365"></a>

## FMallocBinnedGPU::FFreeBlockList::ObtainPartial

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 300 · prototype

```
bool FMallocBinnedGPU::FFreeBlockList::ObtainPartial(FArenaParams & LocalArenaParams,FGlobalRecycler & GGlobalRecycler,uint32 InPoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193469)

<a id="sym-1215366"></a>

## FMallocBinnedGPU::FFreeBlockList::PopBundles

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 301 · prototype

```
FBundleNode * FMallocBinnedGPU::FFreeBlockList::PopBundles(uint32 InPoolIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193471)

<a id="sym-1215367"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::Get

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 309 · function

```
UE_FORCEINLINE_HINT FPerThreadFreeBlockLists * FMallocBinnedGPU::FPerThreadFreeBlockLists::Get(uint32 BinnedGPUTlsSlot)
```

Границы Ctags · строки 309–312

```
311 Возвращает FPlatformTLS::IsValidTlsSlot(BinnedGPUTlsSlot) ? (FPerThreadFreeBlockLists*)FPlatformTLS::GetTlsValue(BinnedGPUTlsSlot) : nullptr
```

<a id="sym-1215368"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::SetTLS

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 313 · prototype

```
void FMallocBinnedGPU::FPerThreadFreeBlockLists::SetTLS(FMallocBinnedGPU & Allocator)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193472)

<a id="sym-1215369"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::ClearTLS

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 314 · prototype

```
int64 FMallocBinnedGPU::FPerThreadFreeBlockLists::ClearTLS(FMallocBinnedGPU & Allocator)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193473)

<a id="sym-1215370"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::FPerThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 316 · function

```
FMallocBinnedGPU::FPerThreadFreeBlockLists::FPerThreadFreeBlockLists(uint32 PoolCount)
```

AST · строки 316–320

```
317 Инициализирует — : AllocatedMemory(0)
319 Вызывает FreeLists.AddDefaulted(PoolCount)
```

<a id="sym-1215371"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::Malloc

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 322 · function

```
UE_FORCEINLINE_HINT void * FMallocBinnedGPU::FPerThreadFreeBlockLists::Malloc(FMallocBinnedGPU & Allocator,uint32 InPoolIndex)
```

AST · строки 322–325

```
324 Возвращает FreeLists[InPoolIndex].PopFromFront(Allocator, InPoolIndex)
```

<a id="sym-1215372"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::Free

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 327 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedGPU::FPerThreadFreeBlockLists::Free(FMallocBinnedGPU & Allocator,void * InPtr,uint32 InPoolIndex,uint32 InBlockSize,const FArenaParams & LocalArenaParams)
```

AST · строки 327–330

```
329 Возвращает FreeLists[InPoolIndex].PushToFront(Allocator, InPtr, InPoolIndex, InBlockSize, LocalArenaParams)
```

<a id="sym-1215373"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::CanFree

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 332 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedGPU::FPerThreadFreeBlockLists::CanFree(uint32 InPoolIndex,uint32 InBlockSize,const FArenaParams & LocalArenaParams)
```

AST · строки 332–335

```
334 Возвращает FreeLists[InPoolIndex].CanPushToFront(InPoolIndex, InBlockSize, LocalArenaParams)
```

<a id="sym-1215374"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::RecycleFullBundle

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 337 · function

```
FBundleNode * FMallocBinnedGPU::FPerThreadFreeBlockLists::RecycleFullBundle(FArenaParams & LocalArenaParams,FGlobalRecycler & GlobalRecycler,uint32 InPoolIndex)
```

AST · строки 337–340

```
339 Возвращает FreeLists[InPoolIndex].RecyleFull(LocalArenaParams, GlobalRecycler, InPoolIndex)
```

<a id="sym-1215375"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::ObtainRecycledPartial

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 342 · function

```
bool FMallocBinnedGPU::FPerThreadFreeBlockLists::ObtainRecycledPartial(FArenaParams & LocalArenaParams,FGlobalRecycler & GlobalRecycler,uint32 InPoolIndex)
```

AST · строки 342–345

```
344 Возвращает FreeLists[InPoolIndex].ObtainPartial(LocalArenaParams, GlobalRecycler, InPoolIndex)
```

<a id="sym-1215376"></a>

## FMallocBinnedGPU::FPerThreadFreeBlockLists::PopBundles

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 346 · function

```
FBundleNode * FMallocBinnedGPU::FPerThreadFreeBlockLists::PopBundles(uint32 InPoolIndex)
```

AST · строки 346–349

```
348 Возвращает FreeLists[InPoolIndex].PopBundles(InPoolIndex)
```

<a id="sym-1215377"></a>

## FMallocBinnedGPU::FGlobalRecycler::Init

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 356 · function

```
void FMallocBinnedGPU::FGlobalRecycler::Init(uint32 PoolCount)
```

Передаёт управление Bundles.AddDefaulted с аргументами PoolCount. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает Bundles.AddDefaulted(PoolCount)
```

<a id="sym-1215378"></a>

## FMallocBinnedGPU::FGlobalRecycler::PushBundle

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 360 · function

```
bool FMallocBinnedGPU::FGlobalRecycler::PushBundle(uint32 NumCachedBundles,uint32 InPoolIndex,FBundleNode * InBundle)
```

AST · строки 360–373

```
362 Цикл — for (uint32 Slot = 0; Slot < NumCachedBundles && Slot < BINNEDGPU_MAX_GMallocBinnedGPUMaxBundlesBeforeRecycle; Slot++)
364   Если (!Bundles[InPoolIndex].FreeBundles[Slot])
366     Если (!FPlatformAtomics::InterlockedCompareExchangePointer((void**)&Bundles[InPoolIndex].FreeBundles[Slot], InBundle, nullptr))
368       Возвращает true
372 Возвращает false
```

<a id="sym-1215379"></a>

## FMallocBinnedGPU::FGlobalRecycler::PopBundle

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 375 · function

```
FBundleNode * FMallocBinnedGPU::FGlobalRecycler::PopBundle(uint32 NumCachedBundles,uint32 InPoolIndex)
```

AST · строки 375–389

```
377 Цикл — for (uint32 Slot = 0; Slot < NumCachedBundles && Slot < BINNEDGPU_MAX_GMallocBinnedGPUMaxBundlesBeforeRecycle; Slot++)
379   Объявляет — FBundleNode* Result = Bundles[InPoolIndex].FreeBundles[Slot];
380   Если (Result)
382     Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&Bundles[InPoolIndex].FreeBundles[Slot], nullptr, Result) == Result)
384       Возвращает Result
388 Возвращает nullptr
```

<a id="sym-1215380"></a>

## FMallocBinnedGPU::FGlobalRecycler::FPaddedBundlePointer::FPaddedBundlePointer

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 395 · function

```
FMallocBinnedGPU::FGlobalRecycler::FPaddedBundlePointer::FPaddedBundlePointer()
```

AST · строки 395–398

```
397 Вызывает DefaultConstructItems<FBundleNode*>(FreeBundles, BINNEDGPU_MAX_GMallocBinnedGPUMaxBundlesBeforeRecycle)
```

<a id="sym-1215381"></a>

## FMallocBinnedGPU::PoolIndexFromPtr

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 404 · function

```
uint64 FMallocBinnedGPU::PoolIndexFromPtr(const void * Ptr)
```

AST · строки 404–444

```
406 Если (PoolSearchDiv == 0)
408   Возвращает (UPTRINT(Ptr) - UPTRINT(PoolBaseVMPtr[0])) >> ArenaParams.MaxMemoryPerBlockSizeShift
410 Объявляет — uint64 PoolIndex = ArenaParams.PoolCount;
411 Если (((uint8*)Ptr >= PoolBaseVMPtr[0]) & ((uint8*)Ptr < HighestPoolBaseVMPtr + ArenaParams.MaxMemoryPerBlockSize))
413   Записывает в PoolIndex значение uint64((uint8*)Ptr - PoolBaseVMPtr[0]) / PoolSearchDiv
414   Если (PoolIndex >= ArenaParams.PoolCount)
416     Записывает в PoolIndex значение ArenaParams.PoolCount - 1
418   Если ((uint8*)Ptr < PoolBaseVMPtr[(int32)PoolIndex])
420     Тело цикла — do
422       Операция — PoolIndex--
423       Вызывает check(PoolIndex < ArenaParams.PoolCount)
420     Условие продолжения — ((uint8*)Ptr < PoolBaseVMPtr[(int32)PoolIndex])
425     Если ((uint8*)Ptr >= PoolBaseVMPtr[(int32)PoolIndex] + ArenaParams.MaxMemoryPerBlockSize)
427       Записывает в PoolIndex значение ArenaParams.PoolCount
430   Иначе
430     Если ((uint8*)Ptr >= PoolBaseVMPtr[(int32)PoolIndex] + ArenaParams.MaxMemoryPerBlockSize)
432       Тело цикла — do
434         Операция — PoolIndex++
435         Вызывает check(PoolIndex < ArenaParams.PoolCount)
432       Условие продолжения — ((uint8*)Ptr >= PoolBaseVMPtr[(int32)PoolIndex] + ArenaParams.MaxMemoryPerBlockSize)
437       Если ((uint8*)Ptr < PoolBaseVMPtr[(int32)PoolIndex])
439         Записывает в PoolIndex значение ArenaParams.PoolCount
443 Возвращает PoolIndex
```

<a id="sym-1215382"></a>

## FMallocBinnedGPU::PoolBasePtr

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 446 · function

```
UE_FORCEINLINE_HINT uint8 * FMallocBinnedGPU::PoolBasePtr(uint32 InPoolIndex)
```

Возвращает результат индексирования PoolBaseVMPtr значением InPoolIndex. Проверка допустимости индекса внутри оператора [] зависит от типа PoolBaseVMPtr.

AST · строки 446–449

```
448 Возвращает PoolBaseVMPtr[InPoolIndex]
```

<a id="sym-1215383"></a>

## FMallocBinnedGPU::PoolIndexFromPtrChecked

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 450 · function

```
uint64 FMallocBinnedGPU::PoolIndexFromPtrChecked(const void * Ptr)
```

AST · строки 450–455

```
452 Объявляет — uint64 Result = PoolIndexFromPtr(Ptr);
453 Вызывает check(Result < ArenaParams.PoolCount)
454 Возвращает Result
```

<a id="sym-1215384"></a>

## FMallocBinnedGPU::IsOSAllocation

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 457 · function

```
UE_FORCEINLINE_HINT bool FMallocBinnedGPU::IsOSAllocation(const void * Ptr)
```

AST · строки 457–460

```
459 Возвращает PoolIndexFromPtr(Ptr) >= ArenaParams.PoolCount
```

<a id="sym-1215385"></a>

## FMallocBinnedGPU::BlockOfBlocksPointerFromContainedPtr

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 463 · function

```
void * FMallocBinnedGPU::BlockOfBlocksPointerFromContainedPtr(const void * Ptr,uint8 PagesPlatformForBlockOfBlocks,uint32 & OutBlockOfBlocksIndex)
```

AST · строки 463–474

```
465 Объявляет — uint32 PoolIndex = PoolIndexFromPtrChecked(Ptr);
466 Объявляет — uint8* PoolStart = PoolBasePtr(PoolIndex);
467 Объявляет — uint64 BlockOfBlocksIndex = (UPTRINT(Ptr) - UPTRINT(PoolStart)) / (UPTRINT(PagesPlatformForBlockOfBlocks) * UPTRINT(ArenaParams.AllocationGranularity));
468 Записывает в OutBlockOfBlocksIndex значение BlockOfBlocksIndex
470 Объявляет — uint8* Result = PoolStart + BlockOfBlocksIndex * UPTRINT(PagesPlatformForBlockOfBlocks) * UPTRINT(ArenaParams.AllocationGranularity);
472 Вызывает check(Result < PoolStart + ArenaParams.MaxMemoryPerBlockSize)
473 Возвращает Result
```

<a id="sym-1215386"></a>

## FMallocBinnedGPU::BlockPointerFromIndecies

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 475 · function

```
uint8 * FMallocBinnedGPU::BlockPointerFromIndecies(uint32 InPoolIndex,uint32 BlockOfBlocksIndex,uint32 BlockOfBlocksSize)
```

AST · строки 475–481

```
477 Объявляет — uint8* PoolStart = PoolBasePtr(InPoolIndex);
478 Объявляет — uint8* Ptr = PoolStart + BlockOfBlocksIndex * uint64(BlockOfBlocksSize);
479 Вызывает check(Ptr + BlockOfBlocksSize <= PoolStart + ArenaParams.MaxMemoryPerBlockSize)
480 Возвращает Ptr
```

<a id="sym-1215387"></a>

## FMallocBinnedGPU::PushNewPoolToFront

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 482 · prototype

```
FPoolInfoSmall * FMallocBinnedGPU::PushNewPoolToFront(FMallocBinnedGPU & Allocator,uint32 InBlockSize,uint32 InPoolIndex,uint32 & OutBlockOfBlocksIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193448)

<a id="sym-1215388"></a>

## FMallocBinnedGPU::GetFrontPool

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 483 · prototype

```
FPoolInfoSmall * FMallocBinnedGPU::GetFrontPool(FPoolTable & Table,uint32 InPoolIndex,uint32 & OutBlockOfBlocksIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193449)

<a id="sym-1215389"></a>

## FMallocBinnedGPU::AdjustSmallBlockSizeForAlignment

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 485 · function

```
bool FMallocBinnedGPU::AdjustSmallBlockSizeForAlignment(SIZE_T & InOutSize,uint32 Alignment)
```

AST · строки 485–508

```
487 Если ((InOutSize <= ArenaParams.MaxPoolSize) & (Alignment <= ArenaParams.MinimumAlignment))
489   Возвращает true
491 Объявляет — SIZE_T AlignedSize = Align(InOutSize, Alignment);
492 Если (ArenaParams.bAttemptToAlignSmallBocks & (AlignedSize <= ArenaParams.MaxPoolSize) & (Alignment <= ArenaParams.MaximumAlignmentForSmallBlock))
494   Объявляет — uint32 PoolIndex = BoundSizeToPoolIndex(AlignedSize);
495   Цикл с условием — while (true)
497     Объявляет — uint32 BlockSize = PoolIndexToBlockSize(PoolIndex);
498     Если (IsAligned(BlockSize, Alignment))
500       Записывает в InOutSize значение SIZE_T(BlockSize)
501       Возвращает true
503     Операция — PoolIndex++
504     Вызывает check(PoolIndex < ArenaParams.PoolCount)
507 Возвращает false
```

<a id="sym-1215390"></a>

## FMallocBinnedGPU::FMallocBinnedGPU

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 513 · prototype

```
FMallocBinnedGPU::FMallocBinnedGPU()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193450)

<a id="sym-1215391"></a>

## FMallocBinnedGPU::GetParams

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 514 · function

```
FArenaParams & FMallocBinnedGPU::GetParams()
```

Границы Ctags · строки 514–517

```
516 Возвращает ArenaParams
```

<a id="sym-1215392"></a>

## FMallocBinnedGPU::InitMallocBinned

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 518 · prototype

```
void FMallocBinnedGPU::InitMallocBinned()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193454)

<a id="sym-1215393"></a>

## FMallocBinnedGPU::~FMallocBinnedGPU

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 520 · prototype

```
FMallocBinnedGPU::~FMallocBinnedGPU()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193457)

<a id="sym-1215394"></a>

## FMallocBinnedGPU::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 524 · prototype

```
bool FMallocBinnedGPU::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193458)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215395"></a>

## FMallocBinnedGPU::Malloc

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 525 · function

```
void * FMallocBinnedGPU::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 525–554

```
527 Записывает в Alignment значение FMath::Max<uint32>(Alignment, ArenaParams.MinimumAlignment)
529 Объявляет — void* Result = nullptr;
533 Если (AdjustSmallBlockSizeForAlignment(Size, Alignment))
535   Объявляет — FPerThreadFreeBlockLists* Lists = ArenaParams.bPerThreadCaches ? FPerThreadFreeBlockLists::Get(BinnedGPUTlsSlot) : nullptr;
536   Если (Lists)
538     Объявляет — uint32 PoolIndex = BoundSizeToPoolIndex(Size);
539     Объявляет — uint32 BlockSize = PoolIndexToBlockSize(PoolIndex);
540     Записывает в Result значение Lists->Malloc(*this, PoolIndex)
541     Если (Result)
543       Обновляет Lists->AllocatedMemory операцией += с BlockSize
544       Вызывает checkSlow(IsAligned(Result, Alignment))
548 Если (Result == nullptr)
550   Записывает в Result значение MallocExternal(Size, Alignment)
553 Возвращает Result
```

<a id="sym-1215396"></a>

## FMallocBinnedGPU::Realloc

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 555 · function

```
void * FMallocBinnedGPU::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 555–559

```
557 Вызывает check(!"MallocBinnedGPU cannot realloc memory because the memory is assumed to not be writable by the CPU")
558 Возвращает nullptr
```

<a id="sym-1215397"></a>

## FMallocBinnedGPU::Free

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 561 · function

```
void FMallocBinnedGPU::Free(void * Ptr)
```

AST · строки 561–578

```
563 Объявляет — uint64 PoolIndex = PoolIndexFromPtr(Ptr);
564 Если (PoolIndex < ArenaParams.PoolCount)
566   Объявляет — FPerThreadFreeBlockLists* Lists = ArenaParams.bPerThreadCaches ? FPerThreadFreeBlockLists::Get(BinnedGPUTlsSlot) : nullptr;
567   Если (Lists)
569     Объявляет — int32 BlockSize = PoolIndexToBlockSize(PoolIndex);
570     Если (Lists->Free(*this, Ptr, PoolIndex, BlockSize, ArenaParams))
572       Обновляет Lists->AllocatedMemory операцией -= с BlockSize
573       Завершает вызов без значения
577 Вызывает FreeExternal(Ptr)
```

<a id="sym-1215398"></a>

## FMallocBinnedGPU::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 579 · function

```
bool FMallocBinnedGPU::GetAllocationSize(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 579–588

```
581 Объявляет — uint64 PoolIndex = PoolIndexFromPtr(Ptr);
582 Если (PoolIndex < ArenaParams.PoolCount)
584   Записывает в SizeOut значение PoolIndexToBlockSize(PoolIndex)
585   Возвращает true
587 Возвращает GetAllocationSizeExternal(Ptr, SizeOut)
```

<a id="sym-1215399"></a>

## FMallocBinnedGPU::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 590 · function

```
SIZE_T FMallocBinnedGPU::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

AST · строки 590–606

```
592 Вызывает check(DEFAULT_ALIGNMENT <= ArenaParams.MinimumAlignment)
593 Вызывает checkSlow((Alignment & (Alignment - 1)) == 0)
594 Объявляет — SIZE_T SizeOut;
595 Если ((Count <= ArenaParams.MaxPoolSize) & (Alignment <= ArenaParams.MinimumAlignment))
597   Записывает в SizeOut значение PoolIndexToBlockSize(BoundSizeToPoolIndex(Count))
599 Иначе
601   Записывает в Alignment значение FPlatformMath::Max<uint32>(Alignment, ArenaParams.AllocationGranularity)
602   Записывает в SizeOut значение Align(Count, Alignment)
604 Вызывает check(SizeOut >= Count)
605 Возвращает SizeOut
```

<a id="sym-1215400"></a>

## FMallocBinnedGPU::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 608 · prototype

```
bool FMallocBinnedGPU::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193462)

<a id="sym-1215401"></a>

## FMallocBinnedGPU::Trim

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 609 · prototype

```
void FMallocBinnedGPU::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193465)

<a id="sym-1215402"></a>

## FMallocBinnedGPU::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 610 · prototype

```
void FMallocBinnedGPU::SetupTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193467)

<a id="sym-1215403"></a>

## FMallocBinnedGPU::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 611 · prototype

```
void FMallocBinnedGPU::ClearAndDisableTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193468)

<a id="sym-1215404"></a>

## FMallocBinnedGPU::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 612 · prototype

```
const TCHAR * FMallocBinnedGPU::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193463)

<a id="sym-1215405"></a>

## FMallocBinnedGPU::FlushCurrentThreadCache

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 615 · prototype

```
void FMallocBinnedGPU::FlushCurrentThreadCache()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193464)

<a id="sym-1215406"></a>

## FMallocBinnedGPU::MallocExternal

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 616 · prototype

```
void * FMallocBinnedGPU::MallocExternal(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193459)

<a id="sym-1215407"></a>

## FMallocBinnedGPU::FreeExternal

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 617 · prototype

```
void FMallocBinnedGPU::FreeExternal(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193460)

<a id="sym-1215408"></a>

## FMallocBinnedGPU::GetAllocationSizeExternal

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 618 · prototype

```
bool FMallocBinnedGPU::GetAllocationSizeExternal(void * Ptr,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193461)

<a id="sym-1215409"></a>

## FMallocBinnedGPU::MBG_STAT

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 620 · prototype

```
FMallocBinnedGPU::MBG_STAT(int64 GetTotalAllocatedSmallPoolMemory ();)
```

[Одноимённые определения макроса](macros.md#macro-1540)

Употребления имени в той же области · [строка 492](symbols-1194.md#sym-1193448) · [строка 526](symbols-1194.md#sym-1193450) · [строка 643](symbols-1194.md#sym-1193454) · [строка 805](symbols-1194.md#sym-1193457)

<a id="sym-1215410"></a>

## FMallocBinnedGPU::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 623 · prototype

```
void FMallocBinnedGPU::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193476)

Комментарий исходника

```
Dumps current allocator stats to the log.
```

<a id="sym-1215411"></a>

## FMallocBinnedGPU::BoundSizeToPoolIndex

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 625 · function

```
uint32 FMallocBinnedGPU::BoundSizeToPoolIndex(SIZE_T Size)
```

AST · строки 625–632

```
627 Объявляет — auto Index = ((Size + ArenaParams.MinimumAlignment - 1) >> ArenaParams.MinimumAlignmentShift);
628 Вызывает checkSlow(Index >= 0 && Index <= (ArenaParams.MaxPoolSize >> ArenaParams.MinimumAlignmentShift))
629 Объявляет — uint32 PoolIndex = uint32(MemSizeToIndex[Index]);
630 Вызывает checkSlow(PoolIndex >= 0 && PoolIndex < ArenaParams.PoolCount)
631 Возвращает PoolIndex
```

<a id="sym-1215412"></a>

## FMallocBinnedGPU::PoolIndexToBlockSize

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 633 · function

```
UE_FORCEINLINE_HINT uint32 FMallocBinnedGPU::PoolIndexToBlockSize(uint32 PoolIndex)
```

AST · строки 633–636

```
635 Возвращает uint32(SmallBlockSizesReversedShifted[ArenaParams.PoolCount - PoolIndex - 1]) << ArenaParams.MinimumAlignmentShift
```

<a id="sym-1215413"></a>

## FMallocBinnedGPU::Commit

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 638 · prototype

```
void FMallocBinnedGPU::Commit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193455)

<a id="sym-1215414"></a>

## FMallocBinnedGPU::Decommit

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 639 · prototype

```
void FMallocBinnedGPU::Decommit(uint32 InPoolIndex,void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193456)

<a id="sym-1215415"></a>

## FMallocBinnedGPU::MBG_STAT

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 667 · prototype

```
FMallocBinnedGPU::MBG_STAT(int64 BinnedGPUAllocatedSmallPoolMemory=0;int64 BinnedGPUAllocatedOSSmallPoolMemory=0;int64 BinnedGPUAllocatedLargePoolMemory=0;int64 BinnedGPUAllocatedLargePoolMemoryWAlignment=0;int64 BinnedGPUPoolInfoMemory=0;int64 BinnedGPUHashMemory=0;int64 BinnedGPUFreeBitsMemory=0;int64 BinnedGPUTLSMemory=0;TAtomic<int64> ConsolidatedMemory;TAtomic<int64> GPUProxyMemory;)
```

[Одноимённые определения макроса](macros.md#macro-1540)

Употребления имени в той же области · [строка 492](symbols-1194.md#sym-1193448) · [строка 526](symbols-1194.md#sym-1193450) · [строка 643](symbols-1194.md#sym-1193454) · [строка 805](symbols-1194.md#sym-1193457)

<a id="sym-1215416"></a>

## FMallocBinnedGPU::GetFreeBlockListsRegistrationMutex

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 683 · function

```
UE::FPlatformRecursiveMutex & FMallocBinnedGPU::GetFreeBlockListsRegistrationMutex()
```

Границы Ctags · строки 683–686

```
685 Возвращает FreeBlockListsRegistrationMutex
```

<a id="sym-1215417"></a>

## FMallocBinnedGPU::GetRegisteredFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 688 · function

```
TArray<FPerThreadFreeBlockLists * > & FMallocBinnedGPU::GetRegisteredFreeBlockLists()
```

Границы Ctags · строки 688–691

```
690 Возвращает RegisteredFreeBlockLists
```

<a id="sym-1215418"></a>

## FMallocBinnedGPU::RegisterThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 692 · function

```
void FMallocBinnedGPU::RegisterThreadFreeBlockLists(FPerThreadFreeBlockLists * FreeBlockLists)
```

AST · строки 692–696

```
694 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
695 Вызывает GetRegisteredFreeBlockLists().Add(FreeBlockLists)
```

<a id="sym-1215419"></a>

## FMallocBinnedGPU::UnregisterThreadFreeBlockLists

Source/Runtime/Core/Public/HAL/MallocBinnedGPU.h, строка 697 · function

```
int64 FMallocBinnedGPU::UnregisterThreadFreeBlockLists(FPerThreadFreeBlockLists * FreeBlockLists)
```

AST · строки 697–702

```
699 Объявляет — UE::TUniqueLock Lock(GetFreeBlockListsRegistrationMutex());
700 Вызывает GetRegisteredFreeBlockLists().Remove(FreeBlockLists)
701 Возвращает FreeBlockLists->AllocatedMemory
```

<a id="sym-1215420"></a>

## FMallocCallstackHandler::FMallocCallstackHandler

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 18 · prototype

```
FMallocCallstackHandler::FMallocCallstackHandler(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193477)

<a id="sym-1215421"></a>

## FMallocCallstackHandler::Malloc

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 23 · prototype

```
void * FMallocCallstackHandler::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193479)

Комментарий исходника

```
Malloc
```

<a id="sym-1215422"></a>

## FMallocCallstackHandler::Realloc

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 28 · prototype

```
void * FMallocCallstackHandler::Realloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193480)

Комментарий исходника

```
Realloc
```

<a id="sym-1215423"></a>

## FMallocCallstackHandler::Free

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 33 · prototype

```
void FMallocCallstackHandler::Free(void * Original)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193481)

Комментарий исходника

```
Free
```

<a id="sym-1215424"></a>

## FMallocCallstackHandler::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 41 · function

```
SIZE_T FMallocCallstackHandler::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1215425"></a>

## FMallocCallstackHandler::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 53 · function

```
bool FMallocCallstackHandler::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original, SizeOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает UsedMalloc->GetAllocationSize(Original, SizeOut)
```

<a id="sym-1215426"></a>

## FMallocCallstackHandler::Trim

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 61 · function

```
void FMallocCallstackHandler::Trim(bool bTrimThreadCaches)
```

Передаёт управление UsedMalloc->Trim с аргументами bTrimThreadCaches. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1215427"></a>

## FMallocCallstackHandler::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 69 · function

```
void FMallocCallstackHandler::SetupTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1215428"></a>

## FMallocCallstackHandler::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 77 · function

```
void FMallocCallstackHandler::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1215429"></a>

## FMallocCallstackHandler::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 85 · function

```
void FMallocCallstackHandler::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1215430"></a>

## FMallocCallstackHandler::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 93 · function

```
void FMallocCallstackHandler::ClearAndDisableTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1215431"></a>

## FMallocCallstackHandler::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 102 · function

```
void FMallocCallstackHandler::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1215432"></a>

## FMallocCallstackHandler::UpdateStats

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 108 · function

```
void FMallocCallstackHandler::UpdateStats()
```

Передаёт управление UsedMalloc->UpdateStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает UsedMalloc->UpdateStats()
```

<a id="sym-1215433"></a>

## FMallocCallstackHandler::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 114 · function

```
void FMallocCallstackHandler::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами out_Stats. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает UsedMalloc->GetAllocatorStats(out_Stats)
```

<a id="sym-1215434"></a>

## FMallocCallstackHandler::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 120 · function

```
void FMallocCallstackHandler::DumpAllocatorStats(class FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает UsedMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1215435"></a>

## FMallocCallstackHandler::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 129 · function

```
bool FMallocCallstackHandler::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-1215436"></a>

## FMallocCallstackHandler::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 137 · function

```
bool FMallocCallstackHandler::ValidateHeap()
```

Возвращает результат UsedMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает UsedMalloc->ValidateHeap()
```

<a id="sym-1215437"></a>

## FMallocCallstackHandler::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 147 · function

```
const TCHAR * FMallocCallstackHandler::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1215438"></a>

## FMallocCallstackHandler::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 152 · function

```
void FMallocCallstackHandler::OnMallocInitialized()
```

Передаёт управление UsedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает UsedMalloc->OnMallocInitialized()
```

<a id="sym-1215439"></a>

## FMallocCallstackHandler::OnPreFork

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 157 · function

```
void FMallocCallstackHandler::OnPreFork()
```

Передаёт управление UsedMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UsedMalloc->OnPreFork()
```

<a id="sym-1215440"></a>

## FMallocCallstackHandler::OnPostFork

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 162 · function

```
void FMallocCallstackHandler::OnPostFork()
```

Передаёт управление UsedMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает UsedMalloc->OnPostFork()
```

<a id="sym-1215441"></a>

## FMallocCallstackHandler::FCallStackMapKey::FCallStackMapKey

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 182 · function

```
FMallocCallstackHandler::FCallStackMapKey::FCallStackMapKey(uint64 * InCallStack)
```

AST · строки 182–186

```
183 Инициализирует — : CallStack(InCallStack)
185 Записывает в CRC значение FCrc::MemCrc32(InCallStack, MaxCallStackDepth * sizeof(uint64))
```

<a id="sym-1215442"></a>

## FMallocCallstackHandler::operator ==

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 188 · function

```
bool FMallocCallstackHandler::operator ==(const FCallStackMapKey & A,const FCallStackMapKey & B)
```

AST · строки 188–206

```
190 Если (A.CRC != B.CRC)
192   Возвращает false
194 Цикл — for (int i = 0; i < MaxCallStackDepth; ++i)
196   Объявляет — uint64 APtr = A.CallStack[i];
197   Объявляет — uint64 BPtr = B.CallStack[i];
198   Если (APtr != BPtr)
200     Возвращает false
202   Если (APtr == 0)
203     Выходит из ближайшего цикла или switch — break;
205 Возвращает true
```

<a id="sym-1215443"></a>

## FMallocCallstackHandler::GetTypeHash

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 208 · function

```
uint32 FMallocCallstackHandler::GetTypeHash(const FCallStackMapKey & InKey)
```

AST · строки 208–211

```
210 Возвращает InKey.CRC
```

<a id="sym-1215444"></a>

## FMallocCallstackHandler::Init

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 214 · prototype

```
void FMallocCallstackHandler::Init()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193478)

<a id="sym-1215445"></a>

## FMallocCallstackHandler::DumpStackTraceToLog

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 215 · prototype

```
void FMallocCallstackHandler::DumpStackTraceToLog(int32 StackIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215446"></a>

## FMallocCallstackHandler::IncDisabled

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 226 · function

```
void FMallocCallstackHandler::IncDisabled()
```

AST · строки 226–231

```
228 Объявляет — uint64_t DisabledCount = (uint64_t)FPlatformTLS::GetTlsValue(DisabledTLS);
229 Операция — ++DisabledCount
230 Вызывает FPlatformTLS::SetTlsValue(DisabledTLS, (void*)DisabledCount)
```

<a id="sym-1215447"></a>

## FMallocCallstackHandler::DecDisabled

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 233 · function

```
void FMallocCallstackHandler::DecDisabled()
```

AST · строки 233–238

```
235 Объявляет — uint64_t DisabledCount = (uint64_t)FPlatformTLS::GetTlsValue(DisabledTLS);
236 Операция — --DisabledCount
237 Вызывает FPlatformTLS::SetTlsValue(DisabledTLS, (void*)DisabledCount)
```

<a id="sym-1215448"></a>

## FMallocCallstackHandler::IsDisabled

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 239 · function

```
bool FMallocCallstackHandler::IsDisabled()
```

AST · строки 239–242

```
241 Возвращает FPlatformTLS::GetTlsValue(DisabledTLS) != 0
```

<a id="sym-1215449"></a>

## FMallocCallstackHandler::TrackRealloc

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 244 · prototype

```
void FMallocCallstackHandler::TrackRealloc(void * OldPtr,void * NewPtr,uint32 NewSize,uint32 OldSize,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193482)

<a id="sym-1215450"></a>

## FMallocCallstackHandler::TrackMalloc

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 245 · prototype

```
void FMallocCallstackHandler::TrackMalloc(void * Ptr,uint32 Size,int32 CallStackIndex)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215451"></a>

## FMallocCallstackHandler::TrackFree

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 246 · prototype

```
void FMallocCallstackHandler::TrackFree(void * Ptr,uint32 OldSize,int32 CallStackIndex)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215452"></a>

## FMallocCallstackHandler::GetCallStackIndex

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 253 · prototype

```
int32 FMallocCallstackHandler::GetCallStackIndex()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193483)

<a id="sym-1215453"></a>

## FScopeDisableMallocCallstackHandler::FScopeDisableMallocCallstackHandler

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 267 · function

```
FScopeDisableMallocCallstackHandler::FScopeDisableMallocCallstackHandler()
```

Передаёт управление GMallocCallstackHandler->IncDisabled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает GMallocCallstackHandler->IncDisabled()
```

<a id="sym-1215454"></a>

## FScopeDisableMallocCallstackHandler::~FScopeDisableMallocCallstackHandler

Source/Runtime/Core/Public/HAL/MallocCallstackHandler.h, строка 272 · function

```
FScopeDisableMallocCallstackHandler::~FScopeDisableMallocCallstackHandler()
```

Передаёт управление GMallocCallstackHandler->DecDisabled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает GMallocCallstackHandler->DecDisabled()
```

<a id="sym-1215455"></a>

## FMallocDebug::FMallocDebug

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 51 · function

```
FMallocDebug::FMallocDebug()
```

AST · строки 51–55

```
52 Инициализирует — : GFirstDebug( nullptr ) , TotalAllocationSize( 0 ) , TotalWasteSize( 0 )
55 Пустое тело функции.
```

<a id="sym-1215456"></a>

## FMallocDebug::Malloc

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 60 · function

```
void * FMallocDebug::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 60–86

```
62 Вызывает check(Alignment <= ALLOCATION_ALIGNMENT && "Alignment currently unsupported in this allocator")
63 Объявляет — FMemDebug* Ptr = (FMemDebug*)malloc( AllocatorOverhead + Size );
64 Вызывает check(Ptr)
65 Объявляет — uint8* AlignedPtr = Align( (uint8*) Ptr + sizeof(FMemDebug) + sizeof(FMemDebug*) + sizeof(int32), ALLOCATION_ALIGNMENT );
66 Записывает в Ptr->RefCount значение 1
68 Записывает в Ptr->Size значение Size
69 Записывает в Ptr->Next значение GFirstDebug
70 Записывает в Ptr->PrevLink значение &GFirstDebug
71 Записывает в Ptr->PreTag значение (int32*) (AlignedPtr - sizeof(int32))
72 Записывает в *Ptr->PreTag значение MEM_PreTag
73 Записывает в *((FMemDebug**)(AlignedPtr - sizeof(int32) - sizeof(FMemDebug*))) значение Ptr
74 Записывает в *(int32*)(AlignedPtr+Size) значение MEM_PostTag
75 Вызывает FMemory::Memset( AlignedPtr, MEM_Tag, Size )
76 Если ( GFirstDebug )
78   Вызывает check(GIsCriticalError||GFirstDebug->PrevLink==&GFirstDebug)
79   Записывает в GFirstDebug->PrevLink значение &Ptr->Next
81 Записывает в GFirstDebug значение Ptr
82 Обновляет TotalAllocationSize операцией += с Size
83 Обновляет TotalWasteSize операцией += с AllocatorOverhead
84 Вызывает check(!(PTRINT(AlignedPtr) & ((PTRINT)0xf)))
85 Возвращает AlignedPtr
```

<a id="sym-1215457"></a>

## FMallocDebug::Realloc

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 91 · function

```
void * FMallocDebug::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 91–111

```
93 Если ( InPtr && NewSize )
95   Объявляет — FMemDebug* Ptr = *((FMemDebug**)((uint8*)InPtr - sizeof(int32) - sizeof(FMemDebug*)));
96   Вызывает check(GIsCriticalError||(Ptr->RefCount==1))
97   Объявляет — void* Result = Malloc( NewSize, Alignment );
98   Вызывает FMemory::Memcpy( Result, InPtr, FMath::Min<SIZE_T>(Ptr->Size,NewSize) )
99   Вызывает Free( InPtr )
100   Возвращает Result
102 Иначе
102   Если ( InPtr == nullptr )
104     Возвращает Malloc( NewSize, Alignment )
106   Иначе
108     Вызывает Free( InPtr )
109     Возвращает nullptr
```

<a id="sym-1215458"></a>

## FMallocDebug::Free

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 116 · function

```
void FMallocDebug::Free(void * InPtr)
```

AST · строки 116–145

```
118 Если ( !InPtr )
120   Завершает вызов без значения
123 Объявляет — FMemDebug* Ptr = *((FMemDebug**)((uint8*)InPtr - sizeof(int32) - sizeof(FMemDebug*)));
125 Вызывает check(GIsCriticalError||Ptr->RefCount==1)
126 Вызывает check(GIsCriticalError||*Ptr->PreTag==MEM_PreTag)
127 Вызывает check(GIsCriticalError||*(int32*)((uint8*)InPtr+Ptr->Size)==MEM_PostTag)
129 Обновляет TotalAllocationSize операцией -= с Ptr->Size
130 Обновляет TotalWasteSize операцией -= с AllocatorOverhead
132 Вызывает FMemory::Memset( InPtr, MEM_WipeTag, Ptr->Size )
133 Записывает в Ptr->Size значение 0
134 Записывает в Ptr->RefCount значение 0
136 Вызывает check(GIsCriticalError||Ptr->PrevLink)
137 Вызывает check(GIsCriticalError||*Ptr->PrevLink==Ptr)
138 Записывает в *Ptr->PrevLink значение Ptr->Next
139 Если ( Ptr->Next )
141   Записывает в Ptr->Next->PrevLink значение Ptr->PrevLink
144 Вызывает free( Ptr )
```

<a id="sym-1215459"></a>

## FMallocDebug::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 154 · function

```
bool FMallocDebug::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 154–167

```
156 Если ( !Original )
158   Записывает в SizeOut значение 0
160 Иначе
162   Объявляет — const FMemDebug* Ptr = *((FMemDebug**)((uint8*)Original - sizeof(int32) - sizeof(FMemDebug*)));
163   Записывает в SizeOut значение Ptr->Size
166 Возвращает true
```

<a id="sym-1215460"></a>

## FMallocDebug::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 174 · function

```
void FMallocDebug::DumpAllocatorStats(FOutputDevice & Ar)
```

AST · строки 174–192

```
176 Вызывает Ar.Logf( TEXT( "Total Allocation Size: %u" ), TotalAllocationSize )
177 Вызывает Ar.Logf( TEXT( "Total Waste Size: %u" ), TotalWasteSize )
179 Объявляет — int32 Count = 0;
180 Объявляет — int32 Chunks = 0;
182 Вызывает Ar.Logf( TEXT( "" ) )
183 Вызывает Ar.Logf( TEXT( "Unfreed memory:" ) )
184 Цикл — for( FMemDebug* Ptr = GFirstDebug; Ptr; Ptr = Ptr->Next )
186   Обновляет Count операцией += с (int32)Ptr->Size
187   Операция — Chunks++
190 Вызывает Ar.Logf( TEXT( "End of list: %i Bytes still allocated" ), Count )
191 Вызывает Ar.Logf( TEXT( "             %i Chunks allocated" ), Chunks )
```

<a id="sym-1215461"></a>

## FMallocDebug::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 197 · function

```
bool FMallocDebug::ValidateHeap()
```

AST · строки 197–212

```
199 Цикл — for( FMemDebug** Link = &GFirstDebug; *Link; Link=&(*Link)->Next )
201   Вызывает check(GIsCriticalError||*(*Link)->PrevLink==*Link)
203 Ветка препроцессора — #if PLATFORM_WINDOWS
204   Объявляет — int32 Result = _heapchk();
205   Вызывает check(Result!=_HEAPBADBEGIN)
206   Вызывает check(Result!=_HEAPBADNODE)
207   Вызывает check(Result!=_HEAPBADPTR)
208   Вызывает check(Result!=_HEAPEMPTY)
209   Вызывает check(Result==_HEAPOK)
211 Возвращает ( true )
```

<a id="sym-1215462"></a>

## FMallocDebug::Exec

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 214 · function

```
bool FMallocDebug::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–217

```
216 Возвращает false
```

<a id="sym-1215463"></a>

## FMallocDebug::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocDebug.h, строка 219 · function

```
const TCHAR * FMallocDebug::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "debug". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает TEXT("debug")
```

<a id="sym-1215464"></a>

## FMallocDoubleFreeFinder::FMallocDoubleFreeFinder

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 16 · prototype

```
FMallocDoubleFreeFinder::FMallocDoubleFreeFinder(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193485)

<a id="sym-1215465"></a>

## FMallocDoubleFreeFinder::Exec

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 22 · prototype

```
bool FMallocDoubleFreeFinder::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193490)

Комментарий исходника

```
Handles any commands passed in on the command line
```

<a id="sym-1215466"></a>

## FMallocDoubleFreeFinder::TrackSpecial

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 30 · prototype

```
void FMallocDoubleFreeFinder::TrackSpecial(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193489)

Комментарий исходника

```
If you get an allocation/memory error outside of the allocator you can call this directly
It will dump a callstack of the last allocator free most likely to have caused the problem to the log, if you have symbols loaded
Might be useful to pass an access violation ptr to this!
```

<a id="sym-1215467"></a>

## FMallocDoubleFreeFinder::Init

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 32 · prototype

```
void FMallocDoubleFreeFinder::Init()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193486)

<a id="sym-1215468"></a>

## FMallocDoubleFreeFinder::OverrideIfEnabled

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 34 · prototype

```
FMalloc * FMallocDoubleFreeFinder::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193491)

<a id="sym-1215469"></a>

## FMallocDoubleFreeFinder::TrackMalloc

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 37 · prototype

```
void FMallocDoubleFreeFinder::TrackMalloc(void * Ptr,uint32 Size,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193487)

<a id="sym-1215470"></a>

## FMallocDoubleFreeFinder::TrackFree

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 38 · prototype

```
void FMallocDoubleFreeFinder::TrackFree(void * Ptr,uint32 OldSize,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193488)

<a id="sym-1215471"></a>

## FMallocDoubleFreeFinder::TrackedAllocationData::TrackedAllocationData

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 44 · function

```
FMallocDoubleFreeFinder::TrackedAllocationData::TrackedAllocationData()
```

AST · строки 44–48

```
44 Инициализирует — : Size(0), CallStackIndex(-1)
47 Пустое тело функции.
```

<a id="sym-1215472"></a>

## FMallocDoubleFreeFinder::TrackedAllocationData::TrackedAllocationData

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 49 · function

```
FMallocDoubleFreeFinder::TrackedAllocationData::TrackedAllocationData(SIZE_T InRequestedSize,int32 InCallStackIndex)
```

AST · строки 49–53

```
51 Записывает в Size значение InRequestedSize
52 Записывает в CallStackIndex значение InCallStackIndex
```

<a id="sym-1215473"></a>

## FMallocDoubleFreeFinder::TrackedAllocationData::~TrackedAllocationData

Source/Runtime/Core/Public/HAL/MallocDoubleFreeFinder.h, строка 54 · function

```
FMallocDoubleFreeFinder::TrackedAllocationData::~TrackedAllocationData()
```

AST · строки 54–58

```
56 Записывает в Size значение 0
57 Записывает в CallStackIndex значение -1
```

<a id="sym-1215474"></a>

## FMallocFrameProfiler::FMallocFrameProfiler

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 17 · prototype

```
FMallocFrameProfiler::FMallocFrameProfiler(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193494)

<a id="sym-1215475"></a>

## FMallocFrameProfiler::Init

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 19 · prototype

```
void FMallocFrameProfiler::Init()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193495)

<a id="sym-1215476"></a>

## FMallocFrameProfiler::Exec

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 25 · prototype

```
bool FMallocFrameProfiler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193502)

Комментарий исходника

```
Handles any commands passed in on the command line
```

<a id="sym-1215477"></a>

## FMallocFrameProfiler::UpdateStats

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 31 · prototype

```
void FMallocFrameProfiler::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193500)

Комментарий исходника

```
Called once per frame, gathers and sets all memory allocator statistics into the corresponding stats. MUST BE THREAD SAFE.
```

<a id="sym-1215478"></a>

## FMallocFrameProfiler::OverrideIfEnabled

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 33 · prototype

```
FMalloc * FMallocFrameProfiler::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193503)

<a id="sym-1215479"></a>

## FMallocFrameProfiler::IsDisabled

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 36 · prototype

```
bool FMallocFrameProfiler::IsDisabled()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193499)

<a id="sym-1215480"></a>

## FMallocFrameProfiler::TrackMalloc

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 38 · prototype

```
void FMallocFrameProfiler::TrackMalloc(void * Ptr,uint32 Size,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193496)

<a id="sym-1215481"></a>

## FMallocFrameProfiler::TrackFree

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 39 · prototype

```
void FMallocFrameProfiler::TrackFree(void * Ptr,uint32 OldSize,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193497)

<a id="sym-1215482"></a>

## FMallocFrameProfiler::TrackRealloc

Source/Runtime/Core/Public/HAL/MallocFrameProfiler.h, строка 40 · prototype

```
void FMallocFrameProfiler::TrackRealloc(void * OldPtr,void * NewPtr,uint32 NewSize,uint32 OldSize,int32 CallStackIndex)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193498)

<a id="sym-1215483"></a>

## FMallocJemalloc::FMallocJemalloc

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 32 · function

```
FMallocJemalloc::FMallocJemalloc()
```

AST · строки 32–34

```
33 Инициализирует — : MemTime(0.0)
34 Пустое тело функции.
```

<a id="sym-1215484"></a>

## FMallocJemalloc::Malloc

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 40 · prototype

```
void * FMallocJemalloc::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193504)

<a id="sym-1215485"></a>

## FMallocJemalloc::Realloc

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 41 · prototype

```
void * FMallocJemalloc::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193505)

<a id="sym-1215486"></a>

## FMallocJemalloc::Free

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 42 · prototype

```
void FMallocJemalloc::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193506)

<a id="sym-1215487"></a>

## FMallocJemalloc::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 43 · prototype

```
void FMallocJemalloc::DumpAllocatorStats(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193508)

<a id="sym-1215488"></a>

## FMallocJemalloc::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 44 · prototype

```
bool FMallocJemalloc::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193509)

<a id="sym-1215489"></a>

## FMallocJemalloc::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 45 · function

```
bool FMallocJemalloc::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1215490"></a>

## FMallocJemalloc::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 46 · function

```
const TCHAR * FMallocJemalloc::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "jemalloc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("jemalloc")
```

<a id="sym-1215491"></a>

## FMallocJemalloc::OutOfMemory

Source/Runtime/Core/Public/HAL/MallocJemalloc.h, строка 50 · function

```
void FMallocJemalloc::OutOfMemory()
```

AST · строки 50–53

```
52 Вызывает UE_LOGF(LogHAL, Fatal, "%ls", TEXT("Ran out of virtual memory. To prevent this condition, you must free up more space on your primary hard disk.") )
```

<a id="sym-1215492"></a>

## FMallocLeakReportOptions::FMallocLeakReportOptions

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 37 · function

```
FMallocLeakReportOptions::FMallocLeakReportOptions()
```

AST · строки 37–40

```
39 Вызывает FMemory::Memzero(this, sizeof(FMallocLeakReportOptions))
```

<a id="sym-1215493"></a>

## FMallocLeakDetection::FCallstackTrack::FCallstackTrack

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 75 · function

```
FMallocLeakDetection::FCallstackTrack::FCallstackTrack()
```

AST · строки 75–78

```
77 Вызывает FMemory::Memzero(this, sizeof(FCallstackTrack))
```

<a id="sym-1215494"></a>

## FMallocLeakDetection::FCallstackTrack::operator ==

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 98 · function

```
bool FMallocLeakDetection::FCallstackTrack::operator ==(const FCallstackTrack & Other) const
```

AST · строки 98–110

```
100 Объявляет — bool bEqual = true;
101 Цикл — for (int32 i = 0; i < Depth; ++i)
103   Если (Callstack[i] != Other.Callstack[i])
105     Записывает в bEqual значение false
106     Выходит из ближайшего цикла или switch — break;
109 Возвращает bEqual
```

<a id="sym-1215495"></a>

## FMallocLeakDetection::FCallstackTrack::operator !=

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 112 · function

```
bool FMallocLeakDetection::FCallstackTrack::operator !=(const FCallstackTrack & Other) const
```

AST · строки 112–115

```
114 Возвращает !(*this == Other)
```

<a id="sym-1215496"></a>

## FMallocLeakDetection::FCallstackTrack::GetLinearFit

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 117 · prototype

```
void FMallocLeakDetection::FCallstackTrack::GetLinearFit()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193525)

<a id="sym-1215497"></a>

## FMallocLeakDetection::FCallstackTrack::GetHash

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 119 · function

```
CallstackHashType FMallocLeakDetection::FCallstackTrack::GetHash()
```

AST · строки 119–124

```
121 Объявляет — const char* Data = reinterpret_cast<const char*>(Callstack);
122 Записывает в CachedHash значение CityHash64(Data, sizeof(Callstack))
123 Возвращает CachedHash
```

<a id="sym-1215498"></a>

## FMallocLeakDetection::FMallocLeakDetection

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 129 · prototype

```
FMallocLeakDetection::FMallocLeakDetection()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193512)

<a id="sym-1215499"></a>

## FMallocLeakDetection::~FMallocLeakDetection

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 130 · prototype

```
FMallocLeakDetection::~FMallocLeakDetection()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193514)

<a id="sym-1215500"></a>

## FMallocLeakDetection::AddCallstack

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 135 · prototype

```
void FMallocLeakDetection::AddCallstack(FCallstackTrack & Callstack)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193519)

Комментарий исходника

```
Stop tracking a callstack
```

<a id="sym-1215501"></a>

## FMallocLeakDetection::RemoveCallstack

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 136 · prototype

```
void FMallocLeakDetection::RemoveCallstack(FCallstackTrack & Callstack)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193520)

<a id="sym-1215502"></a>

## FMallocLeakDetection::Get

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 177 · prototype

```
FMallocLeakDetection & FMallocLeakDetection::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193513)

<a id="sym-1215503"></a>

## FMallocLeakDetection::HandleMallocLeakCommand

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 178 · prototype

```
void FMallocLeakDetection::HandleMallocLeakCommand(const TArray<FString> & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215504"></a>

## FMallocLeakDetection::SetAllocationCollection

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 181 · prototype

```
void FMallocLeakDetection::SetAllocationCollection(bool bEnabled,int32 Size=0)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193521)

Комментарий исходника

```
Enable/disable collection of allocation with an optional filter on allocation size
```

<a id="sym-1215505"></a>

## FMallocLeakDetection::IsAllocationCollectionEnabled

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 184 · function

```
bool FMallocLeakDetection::IsAllocationCollectionEnabled(void) const
```

AST · строки 184–184

```
184 Возвращает bCaptureAllocs
```

<a id="sym-1215506"></a>

## FMallocLeakDetection::ClearData

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 187 · prototype

```
void FMallocLeakDetection::ClearData()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193527)

Комментарий исходника

```
Clear currently accumulated data
```

<a id="sym-1215507"></a>

## FMallocLeakDetection::DumpOpenCallstacks

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 190 · prototype

```
int32 FMallocLeakDetection::DumpOpenCallstacks(const TCHAR * FileName,const FMallocLeakReportOptions & Options=FMallocLeakReportOptions ())
```

[Разбор связанной реализации](symbols-1194.md#sym-1193526)

Комментарий исходника

```
Dumps currently open callstacks
```

<a id="sym-1215508"></a>

## FMallocLeakDetection::CheckpointLinearFit

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 193 · prototype

```
void FMallocLeakDetection::CheckpointLinearFit()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193524)

Комментарий исходника

```
Perform a linear fit checkpoint of all open callstacks
```

<a id="sym-1215509"></a>

## FMallocLeakDetection::Malloc

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 196 · prototype

```
void FMallocLeakDetection::Malloc(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193528)

Комментарий исходника

```
Handles new allocated pointer
```

<a id="sym-1215510"></a>

## FMallocLeakDetection::Realloc

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 199 · prototype

```
void FMallocLeakDetection::Realloc(void * OldPtr,SIZE_T OldSize,void * NewPtr,SIZE_T NewSize)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193529)

Комментарий исходника

```
Handles reallocation
```

<a id="sym-1215511"></a>

## FMallocLeakDetection::Free

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 202 · prototype

```
void FMallocLeakDetection::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193530)

Комментарий исходника

```
Removes allocated pointer from list
```

<a id="sym-1215512"></a>

## FMallocLeakDetection::SetDisabledForThisThread

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 205 · prototype

```
void FMallocLeakDetection::SetDisabledForThisThread(const bool Disabled)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193515)

Комментарий исходника

```
Disabled allocation tracking for this thread, @see MALLOCLEAK_IGNORE_SCOPE and FMallocLeakDetectionIgnoreScope.
```

<a id="sym-1215513"></a>

## FMallocLeakDetection::IsDisabledForThisThread

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 208 · prototype

```
bool FMallocLeakDetection::IsDisabledForThisThread() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193516)

Комментарий исходника

```
Returns true of allocation tracking for this thread is
```

<a id="sym-1215514"></a>

## FMallocLeakDetection::PushContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 212 · function

```
void FMallocLeakDetection::PushContext(const FString & Context)
```

Передаёт управление this->PushContext с аргументами *Context. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает this->PushContext(*Context)
```

<a id="sym-1215515"></a>

## FMallocLeakDetection::PushContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 216 · prototype

```
void FMallocLeakDetection::PushContext(const TCHAR * Context)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193517)

<a id="sym-1215516"></a>

## FMallocLeakDetection::PopContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 219 · prototype

```
void FMallocLeakDetection::PopContext()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193518)

Комментарий исходника

```
Pops a context from the above
```

<a id="sym-1215517"></a>

## FMallocLeakDetection::GetOpenCallstacks

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 222 · prototype

```
void FMallocLeakDetection::GetOpenCallstacks(TArray<CallstackHashType> & OutCallstacks,SIZE_T & OutTotalSize,const FMallocLeakReportOptions & Options=FMallocLeakReportOptions ())
```

[Разбор связанной реализации](symbols-1194.md#sym-1193522)

Комментарий исходника

```
Returns
```

<a id="sym-1215518"></a>

## FMallocLeakDetectionIgnoreScope::FMallocLeakDetectionIgnoreScope

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 234 · function

```
FMallocLeakDetectionIgnoreScope::FMallocLeakDetectionIgnoreScope()
```

AST · строки 234–237

```
236 Вызывает FMallocLeakDetection::Get().SetDisabledForThisThread(true)
```

<a id="sym-1215519"></a>

## FMallocLeakDetectionIgnoreScope::~FMallocLeakDetectionIgnoreScope

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 239 · function

```
FMallocLeakDetectionIgnoreScope::~FMallocLeakDetectionIgnoreScope()
```

AST · строки 239–242

```
241 Вызывает FMallocLeakDetection::Get().SetDisabledForThisThread(false)
```

<a id="sym-1215520"></a>

## FMallocLeakDetectionIgnoreScope::FMallocLeakDetectionIgnoreScope

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 245 · prototype

```
FMallocLeakDetectionIgnoreScope::FMallocLeakDetectionIgnoreScope(const FMallocLeakDetectionIgnoreScope &)
```

Явное объявление · строки 245–245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215521"></a>

## FMallocLeakDetectionIgnoreScope::operator =

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 246 · prototype

```
FMallocLeakDetectionIgnoreScope & FMallocLeakDetectionIgnoreScope::operator =(const FMallocLeakDetectionIgnoreScope &)
```

Явное объявление · строки 246–246

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215522"></a>

## FMallocLeakScopedContext::FMallocLeakScopedContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 253 · function

```
FMallocLeakScopedContext::FMallocLeakScopedContext(ArgType && Context)
```

AST · строки 253–256

```
255 Вызывает FMallocLeakDetection::Get().PushContext(Forward<ArgType>(Context))
```

<a id="sym-1215523"></a>

## FMallocLeakScopedContext::~FMallocLeakScopedContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 258 · function

```
FMallocLeakScopedContext::~FMallocLeakScopedContext()
```

AST · строки 258–261

```
260 Вызывает FMallocLeakDetection::Get().PopContext()
```

<a id="sym-1215524"></a>

## FMallocLeakScopedContext::FMallocLeakScopedContext

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 264 · prototype

```
FMallocLeakScopedContext::FMallocLeakScopedContext(const FMallocLeakScopedContext &)
```

Явное объявление · строки 264–264

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215525"></a>

## FMallocLeakScopedContext::operator =

Source/Runtime/Core/Public/HAL/MallocLeakDetection.h, строка 265 · prototype

```
FMallocLeakScopedContext & FMallocLeakScopedContext::operator =(const FMallocLeakScopedContext &)
```

Явное объявление · строки 265–265

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215526"></a>

## FMallocLibpas::FMallocLibpas

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 23 · prototype

```
FMallocLibpas::FMallocLibpas()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193553)

<a id="sym-1215527"></a>

## FMallocLibpas::Malloc

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 24 · prototype

```
void * FMallocLibpas::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193555)

<a id="sym-1215528"></a>

## FMallocLibpas::TryMalloc

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 25 · prototype

```
void * FMallocLibpas::TryMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193554)

<a id="sym-1215529"></a>

## FMallocLibpas::Realloc

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 26 · prototype

```
void * FMallocLibpas::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193557)

<a id="sym-1215530"></a>

## FMallocLibpas::TryRealloc

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 27 · prototype

```
void * FMallocLibpas::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193556)

<a id="sym-1215531"></a>

## FMallocLibpas::Free

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 28 · prototype

```
void FMallocLibpas::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193558)

<a id="sym-1215532"></a>

## FMallocLibpas::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 29 · prototype

```
bool FMallocLibpas::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193559)

<a id="sym-1215533"></a>

## FMallocLibpas::Trim

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 30 · prototype

```
void FMallocLibpas::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193560)

<a id="sym-1215534"></a>

## FMallocLibpas::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 32 · function

```
bool FMallocLibpas::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1215535"></a>

## FMallocLibpas::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 37 · function

```
const TCHAR * FMallocLibpas::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Libpas". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("Libpas")
```

<a id="sym-1215536"></a>

## FMallocLibpas::OnPreFork

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 42 · prototype

```
void FMallocLibpas::OnPreFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193561)

<a id="sym-1215537"></a>

## FMallocLibpas::OnPostFork

Source/Runtime/Core/Public/HAL/MallocLibpas.h, строка 43 · prototype

```
void FMallocLibpas::OnPostFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193562)

<a id="sym-1215538"></a>

## FMallocMimalloc::FMallocMimalloc

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 28 · prototype

```
FMallocMimalloc::FMallocMimalloc()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193570)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215539"></a>

## FMallocMimalloc::Malloc

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 29 · prototype

```
void * FMallocMimalloc::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193572)

<a id="sym-1215540"></a>

## FMallocMimalloc::TryMalloc

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 30 · prototype

```
void * FMallocMimalloc::TryMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193571)

<a id="sym-1215541"></a>

## FMallocMimalloc::Realloc

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 31 · prototype

```
void * FMallocMimalloc::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193574)

<a id="sym-1215542"></a>

## FMallocMimalloc::TryRealloc

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 32 · prototype

```
void * FMallocMimalloc::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193573)

<a id="sym-1215543"></a>

## FMallocMimalloc::Free

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 33 · prototype

```
void FMallocMimalloc::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193575)

<a id="sym-1215544"></a>

## FMallocMimalloc::MallocZeroed

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 34 · prototype

```
void * FMallocMimalloc::MallocZeroed(SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193576)

<a id="sym-1215545"></a>

## FMallocMimalloc::TryMallocZeroed

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 35 · prototype

```
void * FMallocMimalloc::TryMallocZeroed(SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193577)

<a id="sym-1215546"></a>

## FMallocMimalloc::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 36 · prototype

```
bool FMallocMimalloc::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193578)

<a id="sym-1215547"></a>

## FMallocMimalloc::Trim

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 37 · prototype

```
void FMallocMimalloc::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193579)

<a id="sym-1215548"></a>

## FMallocMimalloc::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 39 · function

```
bool FMallocMimalloc::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-1215549"></a>

## FMallocMimalloc::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 44 · function

```
const TCHAR * FMallocMimalloc::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Mimalloc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TEXT("Mimalloc")
```

<a id="sym-1215550"></a>

## FMallocMimalloc::OutOfMemory

Source/Runtime/Core/Public/HAL/MallocMimalloc.h, строка 51 · function

```
void FMallocMimalloc::OutOfMemory(uint64 Size,uint32 Alignment)
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами Size, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 51–55

```
54 Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
```

<a id="sym-1215551"></a>

## FMallocPoisonProxy::FMallocPoisonProxy

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 32 · function

```
FMallocPoisonProxy::FMallocPoisonProxy(FMalloc * InMalloc)
```

AST · строки 32–36

```
33 Инициализирует — : UsedMalloc(InMalloc)
35 Вызывает checkf(UsedMalloc, TEXT("FMallocPoisonProxy is used without a valid malloc!"))
```

<a id="sym-1215552"></a>

## FMallocPoisonProxy::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 38 · function

```
void FMallocPoisonProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1215553"></a>

## FMallocPoisonProxy::Malloc

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 43 · function

```
void * FMallocPoisonProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 43–51

```
45 Объявляет — void* Result = UsedMalloc->Malloc(Size, Alignment);
46 Если (LIKELY(Result != nullptr && Size > 0))
48   Вызывает FMemory::Memset(Result, UE_DEBUG_FILL_NEW, Size)
50 Возвращает Result
```

<a id="sym-1215554"></a>

## FMallocPoisonProxy::MallocZeroed

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 53 · function

```
void * FMallocPoisonProxy::MallocZeroed(SIZE_T Size,uint32 Alignment)
```

AST · строки 53–61

```
55 Объявляет — void* Result = UsedMalloc->Malloc(Size, Alignment);
56 Если (LIKELY(Result != nullptr && Size > 0))
58   Вызывает FMemory::Memset(Result, 0, Size)
60 Возвращает Result
```

<a id="sym-1215555"></a>

## FMallocPoisonProxy::Realloc

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 63 · function

```
void * FMallocPoisonProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 63–82

```
68 Объявляет — SIZE_T OldSize = 0;
69 Если (Ptr != nullptr && GetAllocationSize(Ptr, OldSize) && OldSize > 0 && OldSize > NewSize)
71   Вызывает FMemory::Memset(static_cast<uint8*>(Ptr) + NewSize, UE_DEBUG_FILL_FREED, OldSize - NewSize)
74 Объявляет — void* Result = UsedMalloc->Realloc(Ptr, NewSize, Alignment);
76 Если (Result != nullptr && OldSize > 0 && OldSize < NewSize)
78   Вызывает FMemory::Memset(static_cast<uint8*>(Result) + OldSize, UE_DEBUG_FILL_NEW, NewSize - OldSize)
81 Возвращает Result
```

<a id="sym-1215556"></a>

## FMallocPoisonProxy::Free

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 84 · function

```
void FMallocPoisonProxy::Free(void * Ptr)
```

AST · строки 84–95

```
86 Если (LIKELY(Ptr))
88   Объявляет — SIZE_T AllocSize;
89   Если (LIKELY(GetAllocationSize(Ptr, AllocSize) && AllocSize > 0))
91     Вызывает FMemory::Memset(Ptr, UE_DEBUG_FILL_FREED, AllocSize)
93   Вызывает UsedMalloc->Free(Ptr)
```

<a id="sym-1215557"></a>

## FMallocPoisonProxy::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 97 · function

```
SIZE_T FMallocPoisonProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

Возвращает результат UsedMalloc->QuantizeSize с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает UsedMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1215558"></a>

## FMallocPoisonProxy::UpdateStats

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 102 · function

```
void FMallocPoisonProxy::UpdateStats()
```

Передаёт управление UsedMalloc->UpdateStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает UsedMalloc->UpdateStats()
```

<a id="sym-1215559"></a>

## FMallocPoisonProxy::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 107 · function

```
void FMallocPoisonProxy::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

Передаёт управление UsedMalloc->GetAllocatorStats с аргументами  out_Stats . Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает UsedMalloc->GetAllocatorStats( out_Stats )
```

<a id="sym-1215560"></a>

## FMallocPoisonProxy::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 112 · function

```
void FMallocPoisonProxy::DumpAllocatorStats(class FOutputDevice & Ar)
```

Передаёт управление UsedMalloc->DumpAllocatorStats с аргументами  Ar . Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает UsedMalloc->DumpAllocatorStats( Ar )
```

<a id="sym-1215561"></a>

## FMallocPoisonProxy::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 117 · function

```
bool FMallocPoisonProxy::IsInternallyThreadSafe() const
```

Возвращает результат UsedMalloc->IsInternallyThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает UsedMalloc->IsInternallyThreadSafe()
```

<a id="sym-1215562"></a>

## FMallocPoisonProxy::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 122 · function

```
bool FMallocPoisonProxy::ValidateHeap()
```

Возвращает результат UsedMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает UsedMalloc->ValidateHeap()
```

<a id="sym-1215563"></a>

## FMallocPoisonProxy::Exec

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 128 · function

```
bool FMallocPoisonProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UsedMalloc->Exec с аргументами InWorld, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает UsedMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1215564"></a>

## FMallocPoisonProxy::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 134 · function

```
bool FMallocPoisonProxy::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

Возвращает результат UsedMalloc->GetAllocationSize с аргументами Original,SizeOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает UsedMalloc->GetAllocationSize(Original,SizeOut)
```

<a id="sym-1215565"></a>

## FMallocPoisonProxy::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 139 · function

```
const TCHAR * FMallocPoisonProxy::GetDescriptiveName()
```

Возвращает результат UsedMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1215566"></a>

## FMallocPoisonProxy::Trim

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 144 · function

```
void FMallocPoisonProxy::Trim(bool bTrimThreadCaches)
```

Передаёт управление UsedMalloc->Trim с аргументами bTrimThreadCaches. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1215567"></a>

## FMallocPoisonProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 149 · function

```
void FMallocPoisonProxy::SetupTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->SetupTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает UsedMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1215568"></a>

## FMallocPoisonProxy::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 154 · function

```
void FMallocPoisonProxy::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает UsedMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1215569"></a>

## FMallocPoisonProxy::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 159 · function

```
void FMallocPoisonProxy::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает UsedMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1215570"></a>

## FMallocPoisonProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 164 · function

```
void FMallocPoisonProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

Передаёт управление UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает UsedMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1215571"></a>

## FMallocPoisonProxy::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 169 · function

```
void FMallocPoisonProxy::OnMallocInitialized()
```

Передаёт управление UsedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает UsedMalloc->OnMallocInitialized()
```

<a id="sym-1215572"></a>

## FMallocPoisonProxy::OnPreFork

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 174 · function

```
void FMallocPoisonProxy::OnPreFork()
```

Передаёт управление UsedMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает UsedMalloc->OnPreFork()
```

<a id="sym-1215573"></a>

## FMallocPoisonProxy::OnPostFork

Source/Runtime/Core/Public/HAL/MallocPoisonProxy.h, строка 180 · function

```
void FMallocPoisonProxy::OnPostFork()
```

Передаёт управление UsedMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает UsedMalloc->OnPostFork()
```

<a id="sym-1215574"></a>

## FMallocReplayProxy::AddToHistory

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 71 · function

```
void FMallocReplayProxy::AddToHistory(const char * Op,void * PtrOut,void * PtrIn,SIZE_T Size,SIZE_T Alignment)
```

AST · строки 71–86

```
73 Объявляет — FScopeLock Lock(&HistoryLock);
75 Записывает в HistoryCache[CurrentCacheIdx].Operation значение Op
76 Записывает в HistoryCache[CurrentCacheIdx].PointerOut значение PtrOut
77 Записывает в HistoryCache[CurrentCacheIdx].PointerIn значение PtrIn
78 Записывает в HistoryCache[CurrentCacheIdx].Size значение Size
79 Записывает в HistoryCache[CurrentCacheIdx].Alignment значение Alignment
81 Операция — ++CurrentCacheIdx
82 Если (CurrentCacheIdx > HistoryCacheSize - 1)
84   Вызывает DumpHistoryToDisk()
```

<a id="sym-1215575"></a>

## FMallocReplayProxy::DumpHistoryToDisk

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 89 · prototype

```
void FMallocReplayProxy::DumpHistoryToDisk()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193584)

Комментарий исходника

```
Expected to be called while history lock is taken.
```

<a id="sym-1215576"></a>

## FMallocReplayProxy::FMallocReplayProxy

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 93 · prototype

```
FMallocReplayProxy::FMallocReplayProxy(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193581)

Комментарий исходника

```
FMalloc interface begin
```

<a id="sym-1215577"></a>

## FMallocReplayProxy::~FMallocReplayProxy

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 95 · prototype

```
FMallocReplayProxy::~FMallocReplayProxy()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193582)

<a id="sym-1215578"></a>

## FMallocReplayProxy::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 97 · prototype

```
void FMallocReplayProxy::InitializeStatsMetadata()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193585)

<a id="sym-1215579"></a>

## FMallocReplayProxy::Malloc

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 99 · prototype

```
void * FMallocReplayProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193586)

<a id="sym-1215580"></a>

## FMallocReplayProxy::Realloc

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 101 · prototype

```
void * FMallocReplayProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193587)

<a id="sym-1215581"></a>

## FMallocReplayProxy::Free

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 103 · prototype

```
void FMallocReplayProxy::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193588)

<a id="sym-1215582"></a>

## FMallocReplayProxy::QuantizeSize

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 105 · prototype

```
SIZE_T FMallocReplayProxy::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193589)

<a id="sym-1215583"></a>

## FMallocReplayProxy::UpdateStats

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 107 · prototype

```
void FMallocReplayProxy::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193590)

<a id="sym-1215584"></a>

## FMallocReplayProxy::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 109 · prototype

```
void FMallocReplayProxy::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193591)

<a id="sym-1215585"></a>

## FMallocReplayProxy::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 111 · prototype

```
void FMallocReplayProxy::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193592)

<a id="sym-1215586"></a>

## FMallocReplayProxy::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 113 · prototype

```
bool FMallocReplayProxy::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193593)

<a id="sym-1215587"></a>

## FMallocReplayProxy::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 115 · prototype

```
bool FMallocReplayProxy::ValidateHeap()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193594)

<a id="sym-1215588"></a>

## FMallocReplayProxy::Exec

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 117 · prototype

```
bool FMallocReplayProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193595)

<a id="sym-1215589"></a>

## FMallocReplayProxy::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 119 · prototype

```
bool FMallocReplayProxy::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193596)

<a id="sym-1215590"></a>

## FMallocReplayProxy::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 121 · prototype

```
const TCHAR * FMallocReplayProxy::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193597)

<a id="sym-1215591"></a>

## FMallocReplayProxy::Trim

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 123 · prototype

```
void FMallocReplayProxy::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193598)

<a id="sym-1215592"></a>

## FMallocReplayProxy::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 125 · prototype

```
void FMallocReplayProxy::SetupTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193599)

<a id="sym-1215593"></a>

## FMallocReplayProxy::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 127 · prototype

```
void FMallocReplayProxy::ClearAndDisableTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193600)

<a id="sym-1215594"></a>

## FMallocReplayProxy::CloseHistory

Source/Runtime/Core/Public/HAL/MallocReplayProxy.h, строка 132 · prototype

```
void FMallocReplayProxy::CloseHistory()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193583)

Комментарий исходника

```
called by destructor or otherwise, idempotent
```

<a id="sym-1215595"></a>

## FMallocStomp::FMallocStomp

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 41 · prototype

```
FMallocStomp::FMallocStomp(const bool InUseUnderrunMode=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193603)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215596"></a>

## FMallocStomp::Malloc

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 54 · prototype

```
void * FMallocStomp::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193604)

Комментарий исходника

```
Allocates a block of a given number of bytes of memory with the required alignment.
In the process it allocates as many pages as necessary plus one that will be protected
making it unaccessible and causing an exception. The actual allocation will be pushed
to the end of the last valid unprotected page. To deal with underrun errors a sentinel
is added right before the allocation in page which is checked on free.

@param Size Size in bytes of the memory block to allocate.
@param Alignment Alignment in bytes of the memory block to allocate.
@return A pointer to the beginning of the memory block.
```

<a id="sym-1215597"></a>

## FMallocStomp::TryMalloc

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 56 · prototype

```
void * FMallocStomp::TryMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193605)

<a id="sym-1215598"></a>

## FMallocStomp::Realloc

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 67 · prototype

```
void * FMallocStomp::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193606)

Комментарий исходника

```
Changes the size of the memory block pointed to by OldPtr.
The function may move the memory block to a new location.

@param OldPtr Pointer to a memory block previously allocated with Malloc. 
@param NewSize New size in bytes for the memory block.
@param Alignment Alignment in bytes for the reallocation.
@return A pointer to the reallocated memory block, which may be either the same as ptr or a new location.
```

<a id="sym-1215599"></a>

## FMallocStomp::TryRealloc

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 69 · prototype

```
void * FMallocStomp::TryRealloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193607)

<a id="sym-1215600"></a>

## FMallocStomp::Free

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 76 · prototype

```
void FMallocStomp::Free(void * InPtr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193608)

Комментарий исходника

```
Frees a memory allocation and verifies the sentinel in the process.

@param InPtr Pointer of the data to free.
```

<a id="sym-1215601"></a>

## FMallocStomp::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 87 · prototype

```
bool FMallocStomp::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193609)

Комментарий исходника

```
If possible determine the size of the memory allocated at the given address.
This will included all the pages that were allocated so it will be far more
than what's set on the FAllocationData.

@param Original - Pointer to memory we are checking the size of
@param SizeOut - If possible, this value is set to the size of the passed in pointer
@return true if succeeded
```

<a id="sym-1215602"></a>

## FMallocStomp::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 94 · function

```
void FMallocStomp::DumpAllocatorStats(FOutputDevice & Ar)
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-1215603"></a>

## FMallocStomp::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 102 · function

```
bool FMallocStomp::ValidateHeap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–107

```
106 Возвращает true
```

<a id="sym-1215604"></a>

## FMallocStomp::Exec

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 110 · function

```
bool FMallocStomp::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–113

```
112 Возвращает false
```

<a id="sym-1215605"></a>

## FMallocStomp::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 116 · function

```
const TCHAR * FMallocStomp::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами  "Stomp" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TEXT( "Stomp" )
```

<a id="sym-1215606"></a>

## FMallocStomp::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocStomp.h, строка 121 · function

```
bool FMallocStomp::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–128

```
127 Возвращает true
```

<a id="sym-1215607"></a>

## FMallocStomp2::FAddressSpaceStompDataBlock::Init

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 67 · function

```
bool FMallocStomp2::FAddressSpaceStompDataBlock::Init()
```

AST · строки 67–84

```
69 Объявляет — SIZE_T SizeToTryAndReserve = VirtualAddressSpaceToReserve;
71 Цикл с условием — while (SizeToTryAndReserve >= 1024LL * 1024LL * 1024LL)
73   Записывает в StartAddress значение (UPTRINT) ::VirtualAlloc(nullptr, SizeToTryAndReserve, MEM_RESERVE, PAGE_READWRITE)
74   Если (StartAddress)
76     Записывает в EndAddress значение StartAddress + SizeToTryAndReserve
77     Записывает в Size значение SizeToTryAndReserve
78     Записывает в CurrentAddress значение StartAddress
79     Возвращает true
81   Обновляет SizeToTryAndReserve операцией /= с 2
83 Возвращает false
```

<a id="sym-1215608"></a>

## FMallocStomp2::FAddressSpaceStompDataBlock::Malloc

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 86 · function

```
void * FMallocStomp2::FAddressSpaceStompDataBlock::Malloc(SIZE_T InSizeToAllocate,SIZE_T InPageSize,bool InUnderrun=false)
```

AST · строки 86–104

```
88 Объявляет — UPTRINT Ret = CurrentAddress.fetch_add(InSizeToAllocate);
89 Если (Ret + InSizeToAllocate > EndAddress)
91   Возвращает nullptr
93 Если (!InUnderrun)
96   Записывает в Ret значение (UPTRINT) ::VirtualAlloc((void*)Ret, InSizeToAllocate - InPageSize, MEM_COMMIT, PAGE_READWRITE)
98 Иначе
101   Записывает в Ret значение (UPTRINT) ::VirtualAlloc((void*)(Ret+InPageSize), InSizeToAllocate, MEM_COMMIT, PAGE_READWRITE)
103 Возвращает (void*)Ret
```

<a id="sym-1215609"></a>

## FMallocStomp2::FAddressSpaceStompDataBlock::Free

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 106 · function

```
void FMallocStomp2::FAddressSpaceStompDataBlock::Free(void * InPtr,SIZE_T InSize)
```

AST с фрагментами · строки 106–118

```
108 Ветка препроцессора — #if PLATFORM_WINDOWS && USING_CODE_ANALYSIS
109   Объявляет — MSVC_PRAGMA(warning(push))
110   Вызывает MSVC_PRAGMA(warning(disable : 6250))
113 Вызывает ::VirtualFree(InPtr, InSize, MEM_DECOMMIT)
115 Ветка препроцессора — #if PLATFORM_WINDOWS && USING_CODE_ANALYSIS
116   Объявляет — MSVC_PRAGMA(warning(pop))
```

<a id="sym-1215610"></a>

## FMallocStomp2::IsPartOf

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 136 · prototype

```
int FMallocStomp2::IsPartOf(void * InPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215611"></a>

## FMallocStomp2::FindAddressSpaceStompDataBlockIndex

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 137 · prototype

```
int FMallocStomp2::FindAddressSpaceStompDataBlockIndex(void * InPtr,int Index)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193620)

<a id="sym-1215612"></a>

## FMallocStomp2::FMallocStomp2

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 146 · prototype

```
FMallocStomp2::FMallocStomp2(FMalloc * InMalloc,const bool InUseUnderrunMode=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193611)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1215613"></a>

## FMallocStomp2::Malloc

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 159 · prototype

```
void * FMallocStomp2::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193612)

Комментарий исходника

```
Allocates a block of a given number of bytes of memory with the required alignment.
In the process it allocates as many pages as necessary plus one that will be protected
making it unaccessible and causing an exception. The actual allocation will be pushed
to the end of the last valid unprotected page. To deal with underrun errors a sentinel
is added right before the allocation in page which is checked on free.

@param Size Size in bytes of the memory block to allocate.
@param Alignment Alignment in bytes of the memory block to allocate.
@return A pointer to the beginning of the memory block.
```

<a id="sym-1215614"></a>

## FMallocStomp2::TryMalloc

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 161 · prototype

```
void * FMallocStomp2::TryMalloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193613)

<a id="sym-1215615"></a>

## FMallocStomp2::Realloc

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 172 · prototype

```
void * FMallocStomp2::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193614)

Комментарий исходника

```
Changes the size of the memory block pointed to by OldPtr.
The function may move the memory block to a new location.

@param OldPtr Pointer to a memory block previously allocated with Malloc. 
@param NewSize New size in bytes for the memory block.
@param Alignment Alignment in bytes for the reallocation.
@return A pointer to the reallocated memory block, which may be either the same as ptr or a new location.
```

<a id="sym-1215616"></a>

## FMallocStomp2::TryRealloc

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 174 · prototype

```
void * FMallocStomp2::TryRealloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193615)

<a id="sym-1215617"></a>

## FMallocStomp2::Free

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 181 · prototype

```
void FMallocStomp2::Free(void * InPtr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193616)

Комментарий исходника

```
Frees a memory allocation and verifies the sentinel in the process.

@param InPtr Pointer of the data to free.
```

<a id="sym-1215618"></a>

## FMallocStomp2::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 192 · prototype

```
bool FMallocStomp2::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193617)

Комментарий исходника

```
If possible determine the size of the memory allocated at the given address.
This will included all the pages that were allocated so it will be far more
than what's set on the FAllocationData.

@param Original - Pointer to memory we are checking the size of
@param SizeOut - If possible, this value is set to the size of the passed in pointer
@return true if succeeded
```

<a id="sym-1215619"></a>

## FMallocStomp2::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 199 · function

```
void FMallocStomp2::DumpAllocatorStats(FOutputDevice & Ar)
```

AST · строки 199–202

```
200 Пустое тело функции.
```

<a id="sym-1215620"></a>

## FMallocStomp2::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 207 · function

```
bool FMallocStomp2::ValidateHeap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–212

```
211 Возвращает true
```

<a id="sym-1215621"></a>

## FMallocStomp2::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 214 · function

```
const TCHAR * FMallocStomp2::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами  "Stomp2" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает TEXT( "Stomp2" )
```

<a id="sym-1215622"></a>

## FMallocStomp2::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 219 · function

```
bool FMallocStomp2::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–223

```
222 Возвращает true
```

<a id="sym-1215623"></a>

## FMallocStomp2::OverrideIfEnabled

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 225 · prototype

```
FMalloc * FMallocStomp2::OverrideIfEnabled(FMalloc * InUsedAlloc)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193622)

<a id="sym-1215624"></a>

## FMallocStomp2::Init

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 227 · prototype

```
void FMallocStomp2::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1215625"></a>

## FScopeDisableMallocStomp2::FScopeDisableMallocStomp2

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 253 · function

```
FScopeDisableMallocStomp2::FScopeDisableMallocStomp2()
```

AST · строки 253–258

```
255 Объявляет — uint64 DisableCounter = (uint64)FPlatformTLS::GetTlsValue(FMallocStomp2::DisableTlsSlot);
256 Операция — ++DisableCounter
257 Вызывает FPlatformTLS::SetTlsValue(FMallocStomp2::DisableTlsSlot, (void*)DisableCounter)
```

<a id="sym-1215626"></a>

## FScopeDisableMallocStomp2::~FScopeDisableMallocStomp2

Source/Runtime/Core/Public/HAL/MallocStomp2.h, строка 261 · function

```
FScopeDisableMallocStomp2::~FScopeDisableMallocStomp2()
```

AST · строки 261–266

```
263 Объявляет — uint64 DisableCounter = (uint64)FPlatformTLS::GetTlsValue(FMallocStomp2::DisableTlsSlot);
264 Операция — --DisableCounter
265 Вызывает FPlatformTLS::SetTlsValue(FMallocStomp2::DisableTlsSlot, (void*)DisableCounter)
```

<a id="sym-1215627"></a>

## FMallocTBB::Malloc

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 22 · prototype

```
void * FMallocTBB::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193628)

<a id="sym-1215628"></a>

## FMallocTBB::TryMalloc

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 23 · prototype

```
void * FMallocTBB::TryMalloc(SIZE_T Size,uint32 Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1215629"></a>

## FMallocTBB::Realloc

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 24 · prototype

```
void * FMallocTBB::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193630)

<a id="sym-1215630"></a>

## FMallocTBB::TryRealloc

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 25 · prototype

```
void * FMallocTBB::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193629)

<a id="sym-1215631"></a>

## FMallocTBB::Free

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 26 · prototype

```
void FMallocTBB::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193631)

<a id="sym-1215632"></a>

## FMallocTBB::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 27 · prototype

```
bool FMallocTBB::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193632)

<a id="sym-1215633"></a>

## FMallocTBB::Trim

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 28 · prototype

```
void FMallocTBB::Trim(bool bTrimThreadCaches)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193633)

<a id="sym-1215634"></a>

## FMallocTBB::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 30 · function

```
bool FMallocTBB::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1215635"></a>

## FMallocTBB::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 35 · function

```
const TCHAR * FMallocTBB::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "TBB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("TBB")
```

<a id="sym-1215636"></a>

## FMallocTBB::OutOfMemory

Source/Runtime/Core/Public/HAL/MallocTBB.h, строка 42 · function

```
void FMallocTBB::OutOfMemory(uint64 Size,uint32 Alignment)
```

Передаёт управление FPlatformMemory::OnOutOfMemory с аргументами Size, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 42–46

```
45 Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
```

<a id="sym-1215637"></a>

## FMallocThreadSafeProxy::FMallocThreadSafeProxy

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 28 · function

```
FMallocThreadSafeProxy::FMallocThreadSafeProxy(FMalloc * InMalloc)
```

AST · строки 28–30

```
29 Инициализирует — : UsedMalloc( InMalloc )
30 Пустое тело функции.
```

<a id="sym-1215638"></a>

## FMallocThreadSafeProxy::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 32 · function

```
void FMallocThreadSafeProxy::InitializeStatsMetadata()
```

Передаёт управление UsedMalloc->InitializeStatsMetadata без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает UsedMalloc->InitializeStatsMetadata()
```

<a id="sym-1215639"></a>

## FMallocThreadSafeProxy::Malloc

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 40 · function

```
void * FMallocThreadSafeProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 40–44

```
42 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
43 Возвращает UsedMalloc->Malloc( Size, Alignment )
```

<a id="sym-1215640"></a>

## FMallocThreadSafeProxy::Realloc

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 49 · function

```
void * FMallocThreadSafeProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 49–53

```
51 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
52 Возвращает UsedMalloc->Realloc( Ptr, NewSize, Alignment )
```

<a id="sym-1215641"></a>

## FMallocThreadSafeProxy::Free

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 58 · function

```
void FMallocThreadSafeProxy::Free(void * Ptr)
```

AST · строки 58–65

```
60 Если ( Ptr )
62   Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
63   Вызывает UsedMalloc->Free( Ptr )
```

<a id="sym-1215642"></a>

## FMallocThreadSafeProxy::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 68 · function

```
void FMallocThreadSafeProxy::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

AST · строки 68–72

```
70 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
71 Вызывает UsedMalloc->GetAllocatorStats( out_Stats )
```

<a id="sym-1215643"></a>

## FMallocThreadSafeProxy::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 75 · function

```
void FMallocThreadSafeProxy::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 75–79

```
77 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
78 Вызывает UsedMalloc->DumpAllocatorStats( Ar )
```

<a id="sym-1215644"></a>

## FMallocThreadSafeProxy::ValidateHeap

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 84 · function

```
bool FMallocThreadSafeProxy::ValidateHeap()
```

AST · строки 84–88

```
86 Объявляет — FScopeLock Lock( &SynchronizationObject );
87 Возвращает ( UsedMalloc->ValidateHeap() )
```

<a id="sym-1215645"></a>

## FMallocThreadSafeProxy::Exec

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 91 · function

```
bool FMallocThreadSafeProxy::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 91–95

```
93 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
94 Возвращает UsedMalloc->Exec( InWorld, Cmd, Ar)
```

<a id="sym-1215646"></a>

## FMallocThreadSafeProxy::GetAllocationSize

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 105 · function

```
bool FMallocThreadSafeProxy::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 105–109

```
107 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
108 Возвращает UsedMalloc->GetAllocationSize(Original,SizeOut)
```

<a id="sym-1215647"></a>

## FMallocThreadSafeProxy::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 111 · function

```
const TCHAR * FMallocThreadSafeProxy::GetDescriptiveName()
```

AST · строки 111–116

```
113 Объявляет — FScopeLock ScopeLock( &SynchronizationObject );
114 Вызывает check(UsedMalloc)
115 Возвращает UsedMalloc->GetDescriptiveName()
```

<a id="sym-1215648"></a>

## FMallocThreadSafeProxy::Trim

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 118 · function

```
void FMallocThreadSafeProxy::Trim(bool bTrimThreadCaches)
```

AST · строки 118–123

```
120 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
121 Вызывает check(UsedMalloc)
122 Вызывает UsedMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1215649"></a>

## FMallocThreadSafeProxy::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 125 · function

```
bool FMallocThreadSafeProxy::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-1215650"></a>

## FMallocThreadSafeProxy::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 130 · function

```
void FMallocThreadSafeProxy::OnMallocInitialized()
```

Передаёт управление UsedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает UsedMalloc->OnMallocInitialized()
```

<a id="sym-1215651"></a>

## FMallocThreadSafeProxy::OnPreFork

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 135 · function

```
void FMallocThreadSafeProxy::OnPreFork()
```

Передаёт управление UsedMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает UsedMalloc->OnPreFork()
```

<a id="sym-1215652"></a>

## FMallocThreadSafeProxy::OnPostFork

Source/Runtime/Core/Public/HAL/MallocThreadSafeProxy.h, строка 140 · function

```
void FMallocThreadSafeProxy::OnPostFork()
```

Передаёт управление UsedMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает UsedMalloc->OnPostFork()
```

<a id="sym-1215653"></a>

## FScopedVirtualMallocTimer::FScopedVirtualMallocTimer

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 42 · function

```
FScopedVirtualMallocTimer::FScopedVirtualMallocTimer(int32 InIndex=0,int32 InPlatformTypeIndex=0)
```

AST · строки 42–48

```
43 Инициализирует — : Index(InIndex) , PlatformTypeIndex(InPlatformTypeIndex) , Cycles(FPlatformTime::Cycles64())
47 Вызывает FPlatformAtomics::InterlockedIncrement((volatile int64*)&GTotalCounts[InIndex][InPlatformTypeIndex])
```

<a id="sym-1215654"></a>

## FScopedVirtualMallocTimer::~FScopedVirtualMallocTimer

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 49 · function

```
FScopedVirtualMallocTimer::~FScopedVirtualMallocTimer()
```

AST · строки 49–53

```
51 Объявляет — uint64 Add = uint64(FPlatformTime::Cycles64() - Cycles);
52 Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GTotalCycles[Index][PlatformTypeIndex], Add)
```

<a id="sym-1215655"></a>

## FScopedVirtualMallocTimer::UpdateStats

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 55 · prototype

```
void FScopedVirtualMallocTimer::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193634)

<a id="sym-1215656"></a>

## FScopedVirtualMallocTimer::FScopedVirtualMallocTimer

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 57 · function

```
UE_FORCEINLINE_HINT FScopedVirtualMallocTimer::FScopedVirtualMallocTimer(int32 InIndex=0,int32 InPlatformTypeIndex=0)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1215657"></a>

## FScopedVirtualMallocTimer::~FScopedVirtualMallocTimer

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 60 · prototype

```
UE_FORCEINLINE_HINT FScopedVirtualMallocTimer::~FScopedVirtualMallocTimer()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215658"></a>

## FScopedVirtualMallocTimer::UpdateStats

Source/Runtime/Core/Public/HAL/MallocTimer.h, строка 61 · function

```
UE_FORCEINLINE_HINT void FScopedVirtualMallocTimer::UpdateStats()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1215659"></a>

## FUseSystemMallocForNew::operator new

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 70 · prototype

```
void * FUseSystemMallocForNew::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193945)

Комментарий исходника

```
Overloaded new operator using the system allocator.

@param	Size	Amount of memory to allocate (in bytes)
@return			A pointer to a block of memory with size Size or nullptr
```

<a id="sym-1215660"></a>

## FUseSystemMallocForNew::operator delete

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 77 · prototype

```
void FUseSystemMallocForNew::operator delete(void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193946)

Комментарий исходника

```
Overloaded delete operator using the system allocator

@param	Ptr		Pointer to delete
```

<a id="sym-1215661"></a>

## FUseSystemMallocForNew::operator new[]

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 85 · prototype

```
void * FUseSystemMallocForNew::operator new[](size_t Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193947)

Комментарий исходника

```
Overloaded array new operator using the system allocator.

@param	Size	Amount of memory to allocate (in bytes)
@return			A pointer to a block of memory with size Size or nullptr
```

<a id="sym-1215662"></a>

## FUseSystemMallocForNew::operator delete[]

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 92 · prototype

```
void FUseSystemMallocForNew::operator delete[](void * Ptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193948)

Комментарий исходника

```
Overloaded array delete operator using the system allocator

@param	Ptr		Pointer to delete
```

<a id="sym-1215663"></a>

## FMalloc::Malloc

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 104 · prototype

```
void * FMalloc::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215664"></a>

## FMalloc::TryMalloc

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 110 · prototype

```
void * FMalloc::TryMalloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193664)

Комментарий исходника

```
TryMalloc - like Malloc(), but may return a nullptr result if the allocation
            request cannot be satisfied.
```

<a id="sym-1215665"></a>

## FMalloc::Realloc

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 115 · prototype

```
void * FMalloc::Realloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215666"></a>

## FMalloc::TryRealloc

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 122 · prototype

```
void * FMalloc::TryRealloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193665)

Комментарий исходника

```
TryRealloc - like Realloc(), but may return a nullptr if the allocation
             request cannot be satisfied. Note that in this case the memory
             pointed to by Original will still be valid
```

<a id="sym-1215667"></a>

## FMalloc::Free

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 127 · prototype

```
void FMalloc::Free(void * Original)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215668"></a>

## FMalloc::MallocZeroed

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 132 · prototype

```
void * FMalloc::MallocZeroed(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193666)

Комментарий исходника

```
Malloc zeroed memory
```

<a id="sym-1215669"></a>

## FMalloc::TryMallocZeroed

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 138 · prototype

```
void * FMalloc::TryMallocZeroed(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193667)

Комментарий исходника

```
TryMalloc - like MallocZeroed(), but may return a nullptr result if the allocation
            request cannot be satisfied.
```

<a id="sym-1215670"></a>

## FMalloc::QuantizeSize

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 146 · function

```
SIZE_T FMalloc::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

AST · строки 146–149

```
148 Возвращает Count
```

<a id="sym-1215671"></a>

## FMalloc::GetAllocationSize

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 158 · function

```
bool FMalloc::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–161

```
160 Возвращает false
```

<a id="sym-1215672"></a>

## FMalloc::Trim

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 166 · function

```
void FMalloc::Trim(bool bTrimThreadCaches)
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-1215673"></a>

## FMalloc::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 173 · function

```
void FMalloc::SetupTLSCachesOnCurrentThread()
```

AST · строки 173–175

```
174 Пустое тело функции.
```

<a id="sym-1215674"></a>

## FMalloc::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 180 · function

```
void FMalloc::MarkTLSCachesAsUsedOnCurrentThread()
```

AST · строки 180–182

```
181 Пустое тело функции.
```

<a id="sym-1215675"></a>

## FMalloc::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 187 · function

```
void FMalloc::MarkTLSCachesAsUnusedOnCurrentThread()
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-1215676"></a>

## FMalloc::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 194 · function

```
void FMalloc::ClearAndDisableTLSCachesOnCurrentThread()
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-1215677"></a>

## FMalloc::InitializeStatsMetadata

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 202 · prototype

```
void FMalloc::InitializeStatsMetadata()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193661)

Комментарий исходника

```
Initializes stats metadata. We need to do this as soon as possible, but cannot be done in the constructor
due to the FName::StaticInit
```

<a id="sym-1215678"></a>

## FMalloc::Exec

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 208 · function

```
bool FMalloc::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–211

```
210 Возвращает false
```

<a id="sym-1215679"></a>

## FMalloc::UpdateStats

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 215 · prototype

```
void FMalloc::UpdateStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193662)

Комментарий исходника

```
Called once per frame, gathers and sets all memory allocator statistics into the corresponding stats. MUST BE THREAD SAFE.
```

<a id="sym-1215680"></a>

## FMalloc::GetAllocatorStats

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 218 · prototype

```
void FMalloc::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193663)

Комментарий исходника

```
Writes allocator stats from the last update into the specified destination.
```

<a id="sym-1215681"></a>

## FMalloc::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 221 · function

```
void FMalloc::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 221–224

```
223 Вызывает Ar.Logf( TEXT("Allocator Stats for %s: (not implemented)" ), GetDescriptiveName() )
```

<a id="sym-1215682"></a>

## FMalloc::IsInternallyThreadSafe

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 230 · function

```
bool FMalloc::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–233

```
232 Возвращает false
```

<a id="sym-1215683"></a>

## FMalloc::ValidateHeap

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 238 · function

```
bool FMalloc::ValidateHeap()
```

AST · строки 238–241

```
240 Возвращает ( true )
```

<a id="sym-1215684"></a>

## FMalloc::GetDescriptiveName

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 248 · function

```
const TCHAR * FMalloc::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "Unspecified allocator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает TEXT("Unspecified allocator")
```

<a id="sym-1215685"></a>

## FMalloc::OnMallocInitialized

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 256 · function

```
void FMalloc::OnMallocInitialized()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1215686"></a>

## FMalloc::OnPreFork

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 261 · function

```
void FMalloc::OnPreFork()
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-1215687"></a>

## FMalloc::OnPostFork

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 266 · function

```
void FMalloc::OnPostFork()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1215688"></a>

## FMalloc::GetImmediatelyFreeableCachedMemorySize

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 271 · function

```
uint64 FMalloc::GetImmediatelyFreeableCachedMemorySize() const
```

AST · строки 271–274

```
273 Возвращает 0
```

<a id="sym-1215689"></a>

## FMalloc::GetTotalFreeCachedMemorySize

Source/Runtime/Core/Public/HAL/MemoryBase.h, строка 281 · function

```
uint64 FMalloc::GetTotalFreeCachedMemorySize() const
```

AST · строки 281–284

```
283 Возвращает 0
```

<a id="sym-1215690"></a>

## FGenericMemoryStats::Add

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 29 · function

```
void FGenericMemoryStats::Add(const FStringView & InDescription,SIZE_T InValue)
```

AST · строки 29–33

```
31 Объявляет — const FStringView DescriptionView = Descriptions.Emplace_GetRef(InPlace, InDescription).ToView();
32 Вызывает Data.FInternalMap::Add(DescriptionView, InValue)
```

<a id="sym-1215691"></a>

## FGenericMemoryStats::Find

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 35 · function

```
SIZE_T * FGenericMemoryStats::Find(const FStringView & InDescription)
```

Возвращает результат Data.FInternalMap::Find с аргументами InDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Data.FInternalMap::Find(InDescription)
```

<a id="sym-1215692"></a>

## FGenericMemoryStats::Find

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 40 · function

```
const SIZE_T * FGenericMemoryStats::Find(const FStringView & InDescription) const
```

AST · строки 40–43

```
42 Возвращает const_cast<FGenericMemoryStats*>(this)->Find(InDescription)
```

<a id="sym-1215693"></a>

## FGenericMemoryStats::FindRef

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 45 · function

```
SIZE_T FGenericMemoryStats::FindRef(const FStringView & InDescription) const
```

Возвращает результат Data.FInternalMap::FindRef с аргументами InDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Data.FInternalMap::FindRef(InDescription)
```

<a id="sym-1215694"></a>

## FGenericMemoryStats::begin

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 51 · function

```
FInternalMap::TRangedForConstIterator FGenericMemoryStats::begin() const
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Data.begin()
```

<a id="sym-1215695"></a>

## FGenericMemoryStats::end

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 52 · function

```
FInternalMap::TRangedForConstIterator FGenericMemoryStats::end() const
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Data.end()
```

<a id="sym-1215696"></a>

## FGenericMemoryStats::FGenericMemoryStatsMap::Find

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 61 · function

```
SIZE_T * FGenericMemoryStats::FGenericMemoryStatsMap::Find(const FString & InDescription)
```

AST · строки 61–65

```
63 Объявляет — const FStringView DescriptionView(InDescription);
64 Возвращает FInternalMap::Find(DescriptionView)
```

<a id="sym-1215697"></a>

## FGenericMemoryStats::FGenericMemoryStatsMap::Find

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 67 · function

```
const SIZE_T * FGenericMemoryStats::FGenericMemoryStatsMap::Find(const FString & InDescription) const
```

AST · строки 67–70

```
69 Возвращает const_cast<FGenericMemoryStatsMap*>(this)->Find(InDescription)
```

<a id="sym-1215698"></a>

## FGenericMemoryStats::FGenericMemoryStatsMap::FindRef

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 72 · function

```
SIZE_T FGenericMemoryStats::FGenericMemoryStatsMap::FindRef(const FString & InDescription) const
```

AST · строки 72–76

```
74 Объявляет — const FStringView DescriptionView(InDescription);
75 Возвращает FInternalMap::FindRef(DescriptionView)
```

<a id="sym-1215699"></a>

## FScopedMemoryStats::FScopedMemoryStats

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 96 · prototype

```
FScopedMemoryStats::FScopedMemoryStats(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193672)

<a id="sym-1215700"></a>

## FScopedMemoryStats::~FScopedMemoryStats

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 98 · prototype

```
FScopedMemoryStats::~FScopedMemoryStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193673)

<a id="sym-1215701"></a>

## FScopedMemoryStats::FScopedMemoryStats

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 108 · function

```
FScopedMemoryStats::FScopedMemoryStats(const TCHAR * Name)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1215702"></a>

## FSharedMemoryTracker::PrintMemoryDiff

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 128 · prototype

```
void FSharedMemoryTracker::PrintMemoryDiff(const TCHAR * Context)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193674)

Комментарий исходника

```
Print the difference in memory pool sizes since the last call to this function exclusively
```

<a id="sym-1215703"></a>

## FSharedMemoryTracker::FSharedMemoryTracker

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 132 · prototype

```
FSharedMemoryTracker::FSharedMemoryTracker(const FString & InContext)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193675)

Комментарий исходника

```
Store the memory pool size at construction and log the difference in memory that occurred during the lifetime of the tracker
```

<a id="sym-1215704"></a>

## FSharedMemoryTracker::~FSharedMemoryTracker

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 133 · prototype

```
FSharedMemoryTracker::~FSharedMemoryTracker()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193676)

<a id="sym-1215705"></a>

## FSharedMemoryTracker::PrintMemoryDiff

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 144 · function

```
void FSharedMemoryTracker::PrintMemoryDiff(const TCHAR *)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1215706"></a>

## FSharedMemoryTracker::FSharedMemoryTracker

Source/Runtime/Core/Public/HAL/MemoryMisc.h, строка 146 · function

```
FSharedMemoryTracker::FSharedMemoryTracker(const FString &)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1215707"></a>

## TMipField::GetTotalNumElements

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 56 · function

```
uint64 TMipField::GetTotalNumElements(uint64 NumSlotsThisMip)
```

AST · строки 56–62

```
58 Объявляет — uint64 ParentMipNumElements = (NumSlotsThisMip > 1) ? GetTotalNumElements(NumSlotsThisMip / 2) : 0;
59 Объявляет — uint64 ThisMipNumElements = (NumSlotsThisMip + (SlotsPerElement - 1)) / SlotsPerElement;
61 Возвращает ThisMipNumElements + ParentMipNumElements
```

<a id="sym-1215708"></a>

## TMipField::AddressSingleMipBit

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 88 · function

```
void TMipField::AddressSingleMipBit(uint64 Mip,uint64 Slot,uint64 Bit,uint64 & OutElementIndex,uint64 & OutBitIndex) const
```

AST · строки 88–97

```
90 Вызывает MipCheck(Mip < NumLevels)
92 Объявляет — uint64 SlotsThisMip = uint64(1) << Mip;
93 Вызывает MipCheck(Slot < SlotsThisMip)
95 Записывает в OutElementIndex значение MipLevelOffsets[Mip] + (Slot / SlotsPerElement)
96 Записывает в OutBitIndex значение ((Slot % SlotsPerElement) * BitsPerSlot) + Bit
```

<a id="sym-1215709"></a>

## TMipField::GetMipBit

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 99 · function

```
bool TMipField::GetMipBit(uint64 Mip,uint64 Slot,uint64 Bit) const
```

AST · строки 99–105

```
101 Объявляет — uint64 ElementIndex, BitIndex;
102 Вызывает AddressSingleMipBit(Mip, Slot, Bit, ElementIndex, BitIndex)
104 Возвращает (Elements[ElementIndex] & (uint64(1) << BitIndex)) != 0
```

<a id="sym-1215710"></a>

## TMipField::SetMipBit

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 108 · function

```
bool TMipField::SetMipBit(uint64 Mip,uint64 Slot,uint64 Bit,bool Value)
```

AST · строки 108–125

```
110 Объявляет — uint64 ElementIndex, BitIndex;
111 Вызывает AddressSingleMipBit(Mip, Slot, Bit, ElementIndex, BitIndex)
113 Объявляет — FMipFieldElement OldElementValue = Elements[ElementIndex];
114 Объявляет — uint64 Mask = uint64(1) << BitIndex;
115 Если (Value)
117   Записывает в Elements[ElementIndex] значение static_cast<FMipFieldElement>(OldElementValue | Mask)
119 Иначе
121   Обновляет Elements[ElementIndex] операцией &= с (~Mask)
124 Возвращает !!(OldElementValue & Mask)
```

<a id="sym-1215711"></a>

## TMipField::TMipField

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 127 · function

```
TMipField::TMipField(uint64 InNumSlots)
```

AST · строки 127–148

```
128 Инициализирует — : NumSlots(InNumSlots) , NumLevels(FMath::FloorLog2_64(NumSlots) + 1) , NumElements(GetTotalNumElements(NumSlots)) , Elements(nullptr) , MipLevelOffsets(nullptr)
134 Вызывает checkf(FMath::IsPowerOfTwo(NumSlots), TEXT("Number of slots in a mipfield must be a power of two."))
135 Вызывает checkf(FMath::IsPowerOfTwo(InBitsPerSlot), TEXT("Bits per slot must be a power of two."))
136 Вызывает checkf((sizeof(FMipFieldElement) * 8) >= InBitsPerSlot, TEXT("Mipfield element must be greater than or equal to the number of bits per slot."))
138 Записывает в Elements значение reinterpret_cast<FMipFieldElement*>(TAllocator::Allocate(NumElements * sizeof(FMipFieldElement)))
139 Записывает в MipLevelOffsets значение reinterpret_cast<uint64*>(TAllocator::Allocate(NumLevels * sizeof(uint64)))
141 Вызывает FMemory::Memzero(Elements, NumElements * sizeof(FMipFieldElement))
143 Записывает в MipLevelOffsets[0] значение 0
144 Цикл — for (uint64 Index = 0; Index < NumLevels - 1; ++Index)
146   Записывает в MipLevelOffsets[Index + 1] значение GetTotalNumElements(uint64(1) << Index)
```

<a id="sym-1215712"></a>

## TMipField::~TMipField

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 150 · function

```
TMipField::~TMipField()
```

AST · строки 150–154

```
152 Вызывает TAllocator::Free(Elements)
153 Вызывает TAllocator::Free(MipLevelOffsets)
```

<a id="sym-1215713"></a>

## TMipFieldPageAllocator::TMipFieldPageAllocator

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 163 · function

```
TMipFieldPageAllocator::TMipFieldPageAllocator(uint64 InTotalNumPages)
```

AST · строки 163–167

```
164 Инициализирует — : TotalNumPages(InTotalNumPages) , MipField(TotalNumPages)
166 Пустое тело функции.
```

<a id="sym-1215714"></a>

## TMipFieldPageAllocator::MipSlot_To_PageIndex

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 181 · function

```
uint64 TMipFieldPageAllocator::MipSlot_To_PageIndex(uint64 Mip,uint64 Slot) const
```

AST · строки 181–184

```
183 Возвращает Slot << ((MipField.NumLevels - 1) - Mip)
```

<a id="sym-1215715"></a>

## TMipFieldPageAllocator::PageIndexSize_To_MipSlot

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 187 · function

```
void TMipFieldPageAllocator::PageIndexSize_To_MipSlot(uint64 PageIndex,uint64 Size,uint64 & OutMip,uint64 & OutSlot) const
```

AST · строки 187–191

```
189 Записывает в OutMip значение MipField.NumLevels - (FMath::FloorLog2_64(Size) + 1)
190 Записывает в OutSlot значение PageIndex / Size
```

<a id="sym-1215716"></a>

## TMipFieldPageAllocator::GetSiblingSlot

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 193 · function

```
uint64 TMipFieldPageAllocator::GetSiblingSlot(uint64 Slot)
```

AST · строки 193–197

```
196 Возвращает ((~Slot) & 0x01) | (Slot & ((~uint64(0)) << 1))
```

<a id="sym-1215717"></a>

## TMipFieldPageAllocator::GetPagesInSingleMipSlot

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 200 · function

```
uint64 TMipFieldPageAllocator::GetPagesInSingleMipSlot(uint64 Mip) const
```

AST · строки 200–203

```
202 Возвращает TotalNumPages >> Mip
```

<a id="sym-1215718"></a>

## TMipFieldPageAllocator::CheckTreeRecursive

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 206 · function

```
void TMipFieldPageAllocator::CheckTreeRecursive(uint64 Mip,uint64 LeftSlot,bool ParentAny,bool ParentAll) const
```

AST · строки 206–225

```
208 Объявляет — bool LeftAny = MipField.GetMipBit(Mip, LeftSlot, ANY);
209 Объявляет — bool RightAny = MipField.GetMipBit(Mip, LeftSlot + 1, ANY);
211 Объявляет — bool LeftAll = MipField.GetMipBit(Mip, LeftSlot, ALL);
212 Объявляет — bool RightAll = MipField.GetMipBit(Mip, LeftSlot + 1, ALL);
214 Если (LeftAny || RightAny)
214   Вызывает MipCheck(ParentAny)
215 Если (LeftAll && RightAll)
215   Вызывает MipCheck(ParentAll)
217 Если (LeftAll)
217   Вызывает MipCheck(LeftAny)
218 Если (RightAll)
218   Вызывает MipCheck(RightAny)
220 Если (Mip < MipField.NumLevels - 1)
222   Вызывает CheckTreeRecursive(Mip + 1, LeftSlot << 1, LeftAny, LeftAll)
223   Вызывает CheckTreeRecursive(Mip + 1, (LeftSlot + 1) << 1, RightAny, RightAll)
```

<a id="sym-1215719"></a>

## TMipFieldPageAllocator::CheckTree

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 227 · function

```
void TMipFieldPageAllocator::CheckTree() const
```

AST · строки 227–235

```
230 Объявляет — bool RootAny = MipField.GetMipBit(0, 0, ANY);
231 Объявляет — bool RootAll = MipField.GetMipBit(0, 0, ALL);
232 Если (RootAll)
232   Вызывает MipCheck(RootAny)
234 Вызывает CheckTreeRecursive(1, 0, RootAny, RootAll)
```

<a id="sym-1215720"></a>

## TMipFieldPageAllocator::CheckPages

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 237 · function

```
void TMipFieldPageAllocator::CheckPages(uint64 PageIndex,uint64 NumPages,bool IsAllocated) const
```

AST · строки 237–248

```
240 Цикл — for (uint64 Index = 0; Index < NumPages; ++Index)
242   Объявляет — bool AnyBit = MipField.GetMipBit(MipField.NumLevels - 1, Index + PageIndex, ANY);
243   Объявляет — bool AllBit = MipField.GetMipBit(MipField.NumLevels - 1, Index + PageIndex, ALL);
245   Вызывает MipCheck(AnyBit == AllBit)
246   Вызывает MipCheck(AnyBit == IsAllocated)
```

<a id="sym-1215721"></a>

## TMipFieldPageAllocator::AssignSubtree

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 251 · function

```
void TMipFieldPageAllocator::AssignSubtree(uint64 MipLevel,uint64 Slot,bool Value)
```

AST · строки 251–295

```
253 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
256   Если (MipField.GetMipBit(MipLevel, Slot, ANY) == Value)
258     Объявляет — uint64 ElementIndex, BitIndex, BaseElement, BaseBit;
259     Объявляет — uint64 PageIndex = MipSlot_To_PageIndex(MipLevel, Slot);
260     Вызывает MipField.AddressSingleMipBit(MipLevel, Slot, ANY, ElementIndex, BitIndex)
261     Вызывает MipField.AddressSingleMipBit(MipField.NumLevels - 1, PageIndex, ANY, BaseElement, BaseBit)
262     Вызывает printf("AssignSubtree FAILURE: PageIndex %llu\r\n" "                       Mip %llu, Slot %llu\r\n" "                       Element %llu, Bit %llu\r\n" "                  Base Element %llu, Bit %llu\r\n", PageIndex, MipLevel, Slot, ElementIndex, BitIndex, BaseElement, BaseBit)
267     Вызывает PLATFORM_BREAK()
271   Если (MipField.GetMipBit(MipLevel, Slot, ALL) == Value)
273     Объявляет — uint64 ElementIndex, BitIndex, BaseElement, BaseBit;
274     Объявляет — uint64 PageIndex = MipSlot_To_PageIndex(MipLevel, Slot);
275     Вызывает MipField.AddressSingleMipBit(MipLevel, Slot, ALL, ElementIndex, BitIndex)
276     Вызывает MipField.AddressSingleMipBit(MipField.NumLevels - 1, PageIndex, ALL, BaseElement, BaseBit)
277     Вызывает printf("AssignSubtree FAILURE: PageIndex %llu\r\n" "                       Mip %llu, Slot %llu\r\n" "                       Element %llu, Bit %llu\r\n" "                  Base Element %llu, Bit %llu\r\n", PageIndex, MipLevel, Slot, ElementIndex, BitIndex, BaseElement, BaseBit)
282     Вызывает PLATFORM_BREAK()
286 Если (MipLevel < MipField.NumLevels - 1)
289   Вызывает AssignSubtree(MipLevel + 1, Slot << 1, Value)
290   Вызывает AssignSubtree(MipLevel + 1, (Slot << 1) + 1, Value)
293 Вызывает MipField.SetMipBit(MipLevel, Slot, ANY, Value)
294 Вызывает MipField.SetMipBit(MipLevel, Slot, ALL, Value)
```

<a id="sym-1215722"></a>

## TMipFieldPageAllocator::FixupParents

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 297 · function

```
void TMipFieldPageAllocator::FixupParents(uint64 StartMip,uint64 StartSlot)
```

AST · строки 297–325

```
299 Объявляет — uint64 CurrentMip = StartMip;
300 Объявляет — uint64 CurrentSlot = StartSlot;
304 Цикл с условием — while (CurrentMip >= 1)
306   Объявляет — uint64 ParentMip = CurrentMip - 1;
307   Объявляет — uint64 ParentSlot = CurrentSlot >> 1;
308   Объявляет — uint64 SiblingSlot = GetSiblingSlot(CurrentSlot);
310   Объявляет — bool SiblingAny = MipField.GetMipBit(CurrentMip, SiblingSlot, ANY);
311   Объявляет — bool SiblingAll = MipField.GetMipBit(CurrentMip, SiblingSlot, ALL);
313   Объявляет — bool ThisAny = MipField.GetMipBit(CurrentMip, CurrentSlot, ANY);
314   Объявляет — bool ThisAll = MipField.GetMipBit(CurrentMip, CurrentSlot, ALL);
316   Объявляет — bool NewParentAny = ThisAny || SiblingAny;
317   Объявляет — bool NewParentAll = ThisAll && SiblingAll;
319   Вызывает MipField.SetMipBit(ParentMip, ParentSlot, ANY, NewParentAny)
320   Вызывает MipField.SetMipBit(ParentMip, ParentSlot, ALL, NewParentAll)
322   Записывает в CurrentMip значение ParentMip
323   Записывает в CurrentSlot значение ParentSlot
```

<a id="sym-1215723"></a>

## TMipFieldPageAllocator::FindFreeRegionRecursive_PowerOfTwo

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 327 · function

```
bool TMipFieldPageAllocator::FindFreeRegionRecursive_PowerOfTwo(uint64 NumPages,uint64 MipLevel,uint64 LeftSlot,uint64 & OutMipLevel,uint64 & OutSlot) const
```

AST · строки 327–377

```
329 Объявляет — uint64 PagesInSlot = TotalNumPages >> MipLevel;
330 Объявляет — uint64 RightSlot = LeftSlot + 1;
332 Если (PagesInSlot > NumPages)
336   Если (!MipField.GetMipBit(MipLevel, LeftSlot, ALL) && FindFreeRegionRecursive_PowerOfTwo(NumPages, MipLevel + 1, LeftSlot << 1, OutMipLevel, OutSlot))
338     Возвращает true
341   Иначе
341     Если (!MipField.GetMipBit(MipLevel, RightSlot, ALL) && FindFreeRegionRecursive_PowerOfTwo(NumPages, MipLevel + 1, RightSlot << 1, OutMipLevel, OutSlot))
343       Возвращает true
345     Иначе
348       Возвращает false
351 Иначе
353   Если (!MipField.GetMipBit(MipLevel, LeftSlot, ANY))
355     Вызывает MipCheck(!MipField.GetMipBit(MipLevel, LeftSlot, ALL))
358     Записывает в OutMipLevel значение MipLevel
359     Записывает в OutSlot значение LeftSlot
360     Возвращает true
362   Иначе
362     Если (!MipField.GetMipBit(MipLevel, RightSlot, ANY))
364       Вызывает MipCheck(!MipField.GetMipBit(MipLevel, RightSlot, ALL))
367       Записывает в OutMipLevel значение MipLevel
368       Записывает в OutSlot значение RightSlot
369       Возвращает true
371     Иначе
374       Возвращает false
```

<a id="sym-1215724"></a>

## TMipFieldPageAllocator::FindFreeRegion_PowerOfTwo

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 379 · function

```
bool TMipFieldPageAllocator::FindFreeRegion_PowerOfTwo(uint64 NumPages,uint64 & OutMipLevel,uint64 & OutSlot) const
```

AST · строки 379–393

```
381 Вызывает MipCheck(NumPages != 0 && FMath::IsPowerOfTwo(NumPages))
382 Вызывает MipCheck(NumPages <= TotalNumPages)
385 Если (NumPages == TotalNumPages)
387   Записывает в OutMipLevel значение 0
388   Записывает в OutSlot значение 0
389   Возвращает MipField.GetMipBit(0, 0, ANY) == false
392 Возвращает FindFreeRegionRecursive_PowerOfTwo(NumPages, 1, 0, OutMipLevel, OutSlot)
```

<a id="sym-1215725"></a>

## TMipFieldPageAllocator::SetRegion_PowerOfTwo

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 398 · function

```
void TMipFieldPageAllocator::SetRegion_PowerOfTwo(uint64 PageIndex,uint64 NumPages,bool IsAllocated)
```

AST · строки 398–421

```
400 Вызывает MipCheck(NumPages > 0)
401 Вызывает MipCheck(NumPages <= TotalNumPages)
402 Вызывает MipCheck((NumPages + PageIndex) <= TotalNumPages)
403 Вызывает MipCheck(FMath::IsPowerOfTwo(NumPages))
406 Вызывает MipCheck(((NumPages - 1) & PageIndex) == 0)
408 Объявляет — uint64 Mip, Slot;
409 Вызывает PageIndexSize_To_MipSlot(PageIndex, NumPages, Mip, Slot)
411 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
412   Вызывает CheckTree()
415 Вызывает AssignSubtree(Mip, Slot, IsAllocated)
416 Вызывает FixupParents(Mip, Slot)
418 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
419   Вызывает CheckTree()
```

<a id="sym-1215726"></a>

## TMipFieldPageAllocator::GetRegionBounds_ExpandRegion

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 423 · function

```
void TMipFieldPageAllocator::GetRegionBounds_ExpandRegion(uint64 PageIndex,bool IsAllocated,uint64 & OutLowerBound,uint64 & OutUpperBound) const
```

AST · строки 423–440

```
425 Объявляет — const uint64 BaseMip = MipField.NumLevels - 1;
426 Объявляет — const uint64 TestBit = IsAllocated ? ALL : ANY;
428 Объявляет — uint64 CurrentMip = BaseMip;
429 Объявляет — uint64 CurrentSlot = PageIndex;
431 Цикл с условием — while (CurrentMip >= 1 && MipField.GetMipBit(CurrentMip, GetSiblingSlot(CurrentSlot), TestBit) == IsAllocated)
433   Операция — CurrentMip--
434   Обновляет CurrentSlot операцией >>= с 1
438 Записывает в OutLowerBound значение MipSlot_To_PageIndex(CurrentMip, CurrentSlot)
439 Записывает в OutUpperBound значение OutLowerBound + GetPagesInSingleMipSlot(CurrentMip)
```

<a id="sym-1215727"></a>

## TMipFieldPageAllocator::IsFull

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 444 · function

```
bool TMipFieldPageAllocator::IsFull() const
```

AST · строки 444–444

```
444 Возвращает MipField.GetMipBit(0, 0, ALL) == true
```

<a id="sym-1215728"></a>

## TMipFieldPageAllocator::IsEmpty

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 447 · function

```
bool TMipFieldPageAllocator::IsEmpty() const
```

AST · строки 447–447

```
447 Возвращает MipField.GetMipBit(0, 0, ANY) == false
```

<a id="sym-1215729"></a>

## TMipFieldPageAllocator::IsRegionFull

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 450 · function

```
bool TMipFieldPageAllocator::IsRegionFull(uint64 PageIndex,uint64 NumPages) const
```

AST · строки 450–473

```
452 Цикл с условием — while (NumPages > 0)
454   Объявляет — uint64 MaxPagesThisIteration = uint64(1) << FMath::Min(FMath::CountTrailingZeros64(PageIndex), MipField.NumLevels - 1);
457   Объявляет — uint64 PagesToCheck = FMath::RoundDownToPowerOfTwo64(NumPages);
458   Записывает в PagesToCheck значение FMath::Min(PagesToCheck, MaxPagesThisIteration)
460   Объявляет — uint64 Mip, Slot;
461   Вызывает PageIndexSize_To_MipSlot(PageIndex, PagesToCheck, Mip, Slot)
463   Если (MipField.GetMipBit(Mip, Slot, ALL) == false)
465     Возвращает false
468   Обновляет PageIndex операцией += с PagesToCheck
469   Обновляет NumPages операцией -= с PagesToCheck
472 Возвращает true
```

<a id="sym-1215730"></a>

## TMipFieldPageAllocator::GetRegionBounds

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 477 · function

```
bool TMipFieldPageAllocator::GetRegionBounds(uint64 PageIndex,uint64 & OutFirstPageIndex,uint64 & OutNumPages) const
```

AST · строки 477–531

```
480 Объявляет — const uint64 BaseMip = MipField.NumLevels - 1;
481 Объявляет — const bool IsAllocated = MipField.GetMipBit(BaseMip, PageIndex, ANY);
484 Объявляет — uint64 LowerBound, UpperBound;
485 Вызывает GetRegionBounds_ExpandRegion(PageIndex, IsAllocated, LowerBound, UpperBound)
488 Цикл с условием — while (LowerBound > 0 && MipField.GetMipBit(BaseMip, LowerBound - 1, ANY) == IsAllocated)
490   Объявляет — uint64 LocalLowerBound, LocalUpperBound;
491   Вызывает GetRegionBounds_ExpandRegion(LowerBound - 1, IsAllocated, LocalLowerBound, LocalUpperBound)
493   Вызывает MipCheck(LocalUpperBound == LowerBound)
494   Вызывает MipCheck(LocalLowerBound <= LowerBound)
495   Записывает в LowerBound значение LocalLowerBound
499 Цикл с условием — while (UpperBound < TotalNumPages && MipField.GetMipBit(BaseMip, UpperBound, ANY) == IsAllocated)
501   Объявляет — uint64 LocalLowerBound, LocalUpperBound;
502   Вызывает GetRegionBounds_ExpandRegion(UpperBound, IsAllocated, LocalLowerBound, LocalUpperBound)
504   Вызывает MipCheck(LocalLowerBound == UpperBound)
505   Вызывает MipCheck(UpperBound <= LocalUpperBound)
506   Записывает в UpperBound значение LocalUpperBound
509 Записывает в OutFirstPageIndex значение LowerBound
510 Записывает в OutNumPages значение UpperBound - LowerBound
512 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
514   Если (LowerBound > 0)
516     Вызывает MipCheck(MipField.GetMipBit(BaseMip, LowerBound - 1, ANY) != IsAllocated)
518   Если (UpperBound < TotalNumPages)
520     Вызывает MipCheck(MipField.GetMipBit(BaseMip, UpperBound, ANY) != IsAllocated)
522   Цикл — for (uint64 Index = LowerBound; Index < UpperBound; ++Index)
524     Вызывает MipCheck(MipField.GetMipBit(BaseMip, Index, ANY) == IsAllocated)
527   Вызывает CheckPages(OutFirstPageIndex, OutNumPages, IsAllocated)
530 Возвращает IsAllocated
```

<a id="sym-1215731"></a>

## TMipFieldPageAllocator::SetRegion

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 534 · function

```
void TMipFieldPageAllocator::SetRegion(uint64 PageIndex,uint64 NumPages,bool IsAllocated)
```

AST · строки 534–558

```
536 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
537   Вызывает CheckPages(PageIndex, NumPages, !IsAllocated)
540 Цикл с условием — while (NumPages > 0)
542   Объявляет — uint64 MaxPagesThisIteration = uint64(1) << FMath::Min(FMath::CountTrailingZeros64(PageIndex), MipField.NumLevels - 1);
545   Объявляет — uint64 PagesToAssign = FMath::RoundDownToPowerOfTwo64(NumPages);
546   Записывает в PagesToAssign значение FMath::Min(PagesToAssign, MaxPagesThisIteration)
549   Вызывает SetRegion_PowerOfTwo(PageIndex, PagesToAssign, IsAllocated)
551   Обновляет PageIndex операцией += с PagesToAssign
552   Обновляет NumPages операцией -= с PagesToAssign
555 Ветка препроцессора — #if MIP_FIELD_ALLOCATOR_DEBUG
556   Вызывает CheckPages(PageIndex, NumPages, IsAllocated)
```

<a id="sym-1215732"></a>

## TMipFieldPageAllocator::AllocatePages

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 561 · function

```
bool TMipFieldPageAllocator::AllocatePages(uint64 NumPages,uint64 AlignmentInPages,uint64 & OutPageIndex)
```

AST · строки 561–581

```
565 Записывает в AlignmentInPages значение FMath::Max(NumPages, AlignmentInPages)
566 Объявляет — uint64 RoundedNumPages = FMath::RoundUpToPowerOfTwo64(AlignmentInPages);
568 Объявляет — uint64 RegionStartMip, RegionStartSlot;
569 Если (FindFreeRegion_PowerOfTwo(RoundedNumPages, RegionStartMip, RegionStartSlot))
571   Записывает в OutPageIndex значение MipSlot_To_PageIndex(RegionStartMip, RegionStartSlot)
572   Вызывает SetRegion(OutPageIndex, NumPages, true)
573   Возвращает true
575 Иначе
578   Записывает в OutPageIndex значение 0
579   Возвращает false
```

<a id="sym-1215733"></a>

## TMipFieldPageAllocator::FreePages

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 584 · function

```
void TMipFieldPageAllocator::FreePages(uint64 PageIndex,uint64 NumPages)
```

Передаёт управление SetRegion с аргументами PageIndex, NumPages, false. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает SetRegion(PageIndex, NumPages, false)
```

<a id="sym-1215734"></a>

## TMipFieldPageAllocator::CalcMemoryRequirements

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 589 · function

```
uint64 TMipFieldPageAllocator::CalcMemoryRequirements(uint64 NumSlots)
```

AST · строки 589–598

```
591 Объявляет — const uint64 NumLevels = FMath::FloorLog2_64(NumSlots) + 1;
592 Объявляет — const uint64 NumElements = TMipFieldType::GetTotalNumElements(NumSlots);
594 Объявляет — uint64 Size = NumElements * sizeof(typename TMipFieldType::FMipFieldElement);
595 Обновляет Size операцией += с NumLevels * sizeof(uint64)
596 Записывает в Size значение Align(Size, 8)
597 Возвращает Size
```

<a id="sym-1215735"></a>

## FMipFieldRunTimeAllocator::Allocate

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 605 · function

```
void * FMipFieldRunTimeAllocator::Allocate(uint64 Size)
```

AST · строки 605–605

```
605 Возвращает FPlatformMemory::BaseAllocator()->Malloc(Size)
```

<a id="sym-1215736"></a>

## FMipFieldRunTimeAllocator::Free

Source/Runtime/Core/Public/HAL/MipFieldPageAllocator.h, строка 606 · function

```
void FMipFieldRunTimeAllocator::Free(void * Ptr)
```

AST · строки 606–606

```
606 Вызывает FPlatformMemory::BaseAllocator()->Free(Ptr)
```

<a id="sym-1215737"></a>

## FPThreadEvent::LockEventMutex

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 31 · function

```
void FPThreadEvent::LockEventMutex()
```

AST · строки 31–35

```
33 Объявляет — const int rc = pthread_mutex_lock(&Mutex);
34 Вызывает check(rc == 0)
```

<a id="sym-1215738"></a>

## FPThreadEvent::UnlockEventMutex

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 37 · function

```
void FPThreadEvent::UnlockEventMutex()
```

AST · строки 37–41

```
39 Объявляет — const int rc = pthread_mutex_unlock(&Mutex);
40 Вызывает check(rc == 0)
```

<a id="sym-1215739"></a>

## FPThreadEvent::SubtractTimevals

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 43 · function

```
void FPThreadEvent::SubtractTimevals(const struct timeval * FromThis,struct timeval * SubThis,struct timeval * Difference)
```

AST · строки 43–61

```
45 Если (FromThis->tv_usec < SubThis->tv_usec)
47   Объявляет — int nsec = (SubThis->tv_usec - FromThis->tv_usec) / 1000000 + 1;
48   Обновляет SubThis->tv_usec операцией -= с 1000000 * nsec
49   Обновляет SubThis->tv_sec операцией += с nsec
52 Если (FromThis->tv_usec - SubThis->tv_usec > 1000000)
54   Объявляет — int nsec = (FromThis->tv_usec - SubThis->tv_usec) / 1000000;
55   Обновляет SubThis->tv_usec операцией += с 1000000 * nsec
56   Обновляет SubThis->tv_sec операцией -= с nsec
59 Записывает в Difference->tv_sec значение FromThis->tv_sec - SubThis->tv_sec
60 Записывает в Difference->tv_usec значение FromThis->tv_usec - SubThis->tv_usec
```

<a id="sym-1215740"></a>

## FPThreadEvent::FPThreadEvent

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 65 · function

```
FPThreadEvent::FPThreadEvent()
```

AST · строки 65–71

```
67 Записывает в bInitialized значение false
68 Записывает в bIsManualReset значение false
69 Записывает в Triggered значение TRIGGERED_NONE
70 Записывает в WaitingThreads значение 0
```

<a id="sym-1215741"></a>

## FPThreadEvent::~FPThreadEvent

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 73 · function

```
FPThreadEvent::~FPThreadEvent()
```

AST · строки 73–98

```
77 Если (bInitialized)
80   Вызывает LockEventMutex()
81   Записывает в bIsManualReset значение true
82   Вызывает UnlockEventMutex()
83   Вызывает Trigger()
85   Вызывает LockEventMutex()
86   Записывает в bInitialized значение false
87   Цикл с условием — while (WaitingThreads) // spin while waiting threads wake up.
89     Вызывает UnlockEventMutex()
90     Вызывает LockEventMutex()
93   Вызывает pthread_cond_destroy(&Condition)
95   Вызывает UnlockEventMutex()
96   Вызывает pthread_mutex_destroy(&Mutex)
```

<a id="sym-1215742"></a>

## FPThreadEvent::Create

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 102 · function

```
bool FPThreadEvent::Create(bool _bIsManualReset=false)
```

AST · строки 102–122

```
104 Вызывает check(!bInitialized)
105 Объявляет — bool RetVal = false;
106 Записывает в Triggered значение TRIGGERED_NONE
107 Записывает в bIsManualReset значение _bIsManualReset
109 Если (pthread_mutex_init(&Mutex, nullptr) == 0)
111   Если (pthread_cond_init(&Condition, nullptr) == 0)
113     Записывает в bInitialized значение true
114     Записывает в RetVal значение true
116   Иначе
118     Вызывает pthread_mutex_destroy(&Mutex)
121 Возвращает RetVal
```

<a id="sym-1215743"></a>

## FPThreadEvent::IsManualReset

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 124 · function

```
bool FPThreadEvent::IsManualReset()
```

AST · строки 124–127

```
126 Возвращает bIsManualReset
```

<a id="sym-1215744"></a>

## FPThreadEvent::Trigger

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 129 · function

```
void FPThreadEvent::Trigger()
```

AST · строки 129–154

```
131 Вызывает TriggerForStats()
133 Вызывает check(bInitialized)
135 Вызывает LockEventMutex()
137 Если (bIsManualReset)
140   Записывает в Triggered значение TRIGGERED_ALL
141   Объявляет — int rc = pthread_cond_broadcast(&Condition);
142   Вызывает check(rc == 0)
144 Иначе
148   Записывает в Triggered значение TRIGGERED_ONE
149   Объявляет — int rc = pthread_cond_signal(&Condition);
150   Вызывает check(rc == 0)
153 Вызывает UnlockEventMutex()
```

<a id="sym-1215745"></a>

## FPThreadEvent::Reset

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 156 · function

```
void FPThreadEvent::Reset()
```

AST · строки 156–164

```
158 Вызывает ResetForStats()
160 Вызывает check(bInitialized)
161 Вызывает LockEventMutex()
162 Записывает в Triggered значение TRIGGERED_NONE
163 Вызывает UnlockEventMutex()
```

<a id="sym-1215746"></a>

## FPThreadEvent::Wait

Source/Runtime/Core/Public/HAL/PThreadEvent.h, строка 166 · prototype

```
bool FPThreadEvent::Wait(uint32 WaitTime=(uint32)-1,const bool bIgnoreThreadIdleStats=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191449)

<a id="sym-1215747"></a>

## FPThreadSemaphore::UE_NONCOPYABLE

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 17 · prototype

```
FPThreadSemaphore::UE_NONCOPYABLE(FPThreadSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1215748"></a>

## FPThreadSemaphore::FPThreadSemaphore

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 19 · function

```
FPThreadSemaphore::FPThreadSemaphore(int32 InitialCount,int32 MaxCount)
```

AST · строки 19–23

```
21 Объявляет — int Res = sem_init(&Semaphore, /*pshared = */ 0, InitialCount);
22 Вызывает checkfSlow(Res == 0, TEXT("Failed to create semaphore (%d:%d): %d"), InitialCount, MaxCount, errno)
```

<a id="sym-1215749"></a>

## FPThreadSemaphore::~FPThreadSemaphore

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 25 · function

```
FPThreadSemaphore::~FPThreadSemaphore()
```

AST · строки 25–29

```
27 Объявляет — int Res = sem_destroy(&Semaphore);
28 Вызывает checkfSlow(Res == 0, TEXT("Error destroying semaphore: %d"), errno)
```

<a id="sym-1215750"></a>

## FPThreadSemaphore::Acquire

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 31 · function

```
void FPThreadSemaphore::Acquire()
```

AST · строки 31–35

```
33 Объявляет — int Res = sem_wait(&Semaphore);
34 Вызывает checkfSlow(Res == 0, TEXT("Acquiring semaphore failed: %d"), errno)
```

<a id="sym-1215751"></a>

## FPThreadSemaphore::TryAcquire

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 37 · function

```
bool FPThreadSemaphore::TryAcquire(FTimespan Timeout=FTimespan::Zero ())
```

AST · строки 37–48

```
39 Объявляет — timespec ts;
40 Объявляет — int Res = clock_gettime(CLOCK_REALTIME, &ts);
41 Вызывает checkfSlow(Res == 0, TEXT("clock_gettime failed: %d"), errno)
43 Обновляет ts.tv_sec операцией += с (uint64)Timeout.GetTotalSeconds()
44 Обновляет ts.tv_nsec операцией += с Timeout.GetFractionNano()
45 Записывает в Res значение sem_timedwait(&Semaphore, &ts)
46 Вызывает checkfSlow(Res == 0 || Res == ETIMEDOUT, TEXT("sem_timedwait failed: %d"), errno)
47 Возвращает Res == 0
```

<a id="sym-1215752"></a>

## FPThreadSemaphore::Release

Source/Runtime/Core/Public/HAL/PThreadSemaphore.h, строка 50 · function

```
void FPThreadSemaphore::Release(int32 Count=1)
```

AST · строки 50–58

```
52 Вызывает checkfSlow(Count > 0, TEXT("Releasing semaphore with Count = %d, that should be greater than 0"), Count)
53 Цикл — for (int i = 0; i != Count; ++i)
55   Объявляет — int Res = sem_post(&Semaphore);
56   Вызывает checkfSlow(Res == 0, TEXT("Releasing semaphore failed: %d"), errno)
```

<a id="sym-1215753"></a>

## UE::FPThreadsRecursiveMutex::FPThreadsRecursiveMutex

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 25 · prototype

```
UE::FPThreadsRecursiveMutex::FPThreadsRecursiveMutex(const FPThreadsRecursiveMutex &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215754"></a>

## UE::FPThreadsRecursiveMutex::operator =

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 26 · prototype

```
FPThreadsRecursiveMutex & UE::FPThreadsRecursiveMutex::operator =(const FPThreadsRecursiveMutex &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215755"></a>

## UE::FPThreadsRecursiveMutex::FPThreadsRecursiveMutex

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 28 · function

```
UE::FPThreadsRecursiveMutex::FPThreadsRecursiveMutex()
```

AST · строки 28–35

```
30 Объявляет — pthread_mutexattr_t MutexAttributes;
31 Вызывает pthread_mutexattr_init(&MutexAttributes)
32 Вызывает pthread_mutexattr_settype(&MutexAttributes, PTHREAD_MUTEX_RECURSIVE)
33 Вызывает pthread_mutex_init(&Mutex, &MutexAttributes)
34 Вызывает pthread_mutexattr_destroy(&MutexAttributes)
```

<a id="sym-1215756"></a>

## UE::FPThreadsRecursiveMutex::~FPThreadsRecursiveMutex

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 37 · function

```
UE_FORCEINLINE_HINT UE::FPThreadsRecursiveMutex::~FPThreadsRecursiveMutex()
```

Передаёт управление pthread_mutex_destroy с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает pthread_mutex_destroy(&Mutex)
```

<a id="sym-1215757"></a>

## UE::FPThreadsRecursiveMutex::TryLock

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 42 · function

```
UE_FORCEINLINE_HINT bool UE::FPThreadsRecursiveMutex::TryLock()
```

AST · строки 42–45

```
44 Возвращает pthread_mutex_trylock(&Mutex) == 0
```

<a id="sym-1215758"></a>

## UE::FPThreadsRecursiveMutex::Lock

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 47 · function

```
UE_FORCEINLINE_HINT void UE::FPThreadsRecursiveMutex::Lock()
```

Передаёт управление pthread_mutex_lock с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает pthread_mutex_lock(&Mutex)
```

<a id="sym-1215759"></a>

## UE::FPThreadsRecursiveMutex::Unlock

Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h, строка 52 · function

```
UE_FORCEINLINE_HINT void UE::FPThreadsRecursiveMutex::Unlock()
```

Передаёт управление pthread_mutex_unlock с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает pthread_mutex_unlock(&Mutex)
```

<a id="sym-1215760"></a>

## UE::FPThreadsSharedMutex::FPThreadsSharedMutex

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 26 · prototype

```
UE::FPThreadsSharedMutex::FPThreadsSharedMutex(const FPThreadsSharedMutex &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215761"></a>

## UE::FPThreadsSharedMutex::operator =

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 27 · prototype

```
FPThreadsSharedMutex & UE::FPThreadsSharedMutex::operator =(const FPThreadsSharedMutex &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215762"></a>

## UE::FPThreadsSharedMutex::FPThreadsSharedMutex

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 29 · function

```
UE::FPThreadsSharedMutex::FPThreadsSharedMutex()
```

AST · строки 29–33

```
31 Объявляет — int Err = pthread_rwlock_init(&Mutex, nullptr);
32 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_init failed with error: %d"), Err)
```

<a id="sym-1215763"></a>

## UE::FPThreadsSharedMutex::~FPThreadsSharedMutex

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 35 · function

```
UE::FPThreadsSharedMutex::~FPThreadsSharedMutex()
```

AST · строки 35–39

```
37 Объявляет — int Err = pthread_rwlock_destroy(&Mutex);
38 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_destroy failed with error: %d"), Err)
```

<a id="sym-1215764"></a>

## UE::FPThreadsSharedMutex::TryLock

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 41 · function

```
bool UE::FPThreadsSharedMutex::TryLock()
```

AST · строки 41–45

```
43 Объявляет — int Err = pthread_rwlock_trywrlock(&Mutex);
44 Возвращает Err == 0
```

<a id="sym-1215765"></a>

## UE::FPThreadsSharedMutex::Lock

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 47 · function

```
void UE::FPThreadsSharedMutex::Lock()
```

AST · строки 47–51

```
49 Объявляет — int Err = pthread_rwlock_wrlock(&Mutex);
50 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_wrlock failed with error: %d"), Err)
```

<a id="sym-1215766"></a>

## UE::FPThreadsSharedMutex::Unlock

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 53 · function

```
void UE::FPThreadsSharedMutex::Unlock()
```

AST · строки 53–57

```
55 Объявляет — int Err = pthread_rwlock_unlock(&Mutex);
56 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_unlock failed with error: %d"), Err)
```

<a id="sym-1215767"></a>

## UE::FPThreadsSharedMutex::TryLockShared

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 59 · function

```
bool UE::FPThreadsSharedMutex::TryLockShared()
```

AST · строки 59–63

```
61 Объявляет — int Err = pthread_rwlock_tryrdlock(&Mutex);
62 Возвращает Err == 0
```

<a id="sym-1215768"></a>

## UE::FPThreadsSharedMutex::LockShared

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 65 · function

```
void UE::FPThreadsSharedMutex::LockShared()
```

AST · строки 65–69

```
67 Объявляет — int Err = pthread_rwlock_rdlock(&Mutex);
68 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_rdlock failed with error: %d"), Err)
```

<a id="sym-1215769"></a>

## UE::FPThreadsSharedMutex::UnlockShared

Source/Runtime/Core/Public/HAL/PThreadsSharedMutex.h, строка 71 · function

```
void UE::FPThreadsSharedMutex::UnlockShared()
```

AST · строки 71–75

```
73 Объявляет — int Err = pthread_rwlock_unlock(&Mutex);
74 Вызывает checkf(Err == 0, TEXT("pthread_rwlock_unlock failed with error: %d"), Err)
```

<a id="sym-1215770"></a>

## FPageCache::AddrToPageIndex

Source/Runtime/Core/Public/HAL/PageCache.h, строка 32 · function

```
uint32 FPageCache::AddrToPageIndex(void * Addr) const
```

AST · строки 32–37

```
34 Объявляет — uint32 PageIndex = (((uint8*)Addr) - LowAddress) / PageSize;
35 Вызывает check(PageIndex < NumPages && (uint8*)Addr >= LowAddress)
36 Возвращает PageIndex
```

<a id="sym-1215771"></a>

## FPageCache::PageIndexToAddr

Source/Runtime/Core/Public/HAL/PageCache.h, строка 39 · function

```
void * FPageCache::PageIndexToAddr(uint32 PageIndex) const
```

AST · строки 39–43

```
41 Вызывает check(PageIndex < NumPages)
42 Возвращает (void*)(LowAddress + size_t(PageIndex) * PageSize)
```

<a id="sym-1215772"></a>

## FPageCache::IsCommitted

Source/Runtime/Core/Public/HAL/PageCache.h, строка 45 · function

```
bool FPageCache::IsCommitted(void * Addr) const
```

AST · строки 45–51

```
47 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
48 Объявляет — bool bCommitted = CurrentlyCommitted.IsAllocated(PageIndex);
49 Вызывает check(bCommitted || NotPendingDecommit.IsAllocated(PageIndex))
50 Возвращает bCommitted
```

<a id="sym-1215773"></a>

## FPageCache::IsPendingDecommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 53 · function

```
bool FPageCache::IsPendingDecommit(void * Addr) const
```

AST · строки 53–59

```
55 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
56 Объявляет — bool bPendingDecommit = !NotPendingDecommit.IsAllocated(PageIndex);
57 Вызывает check(!bPendingDecommit || CurrentlyCommitted.IsAllocated(PageIndex))
58 Возвращает bPendingDecommit
```

<a id="sym-1215774"></a>

## FPageCache::Commit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 61 · function

```
void FPageCache::Commit(void * Addr)
```

AST · строки 61–65

```
63 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
64 Вызывает CurrentlyCommitted.AllocBit(PageIndex)
```

<a id="sym-1215775"></a>

## FPageCache::Decommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 66 · function

```
void FPageCache::Decommit(void * Addr)
```

AST · строки 66–70

```
68 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
69 Вызывает CurrentlyCommitted.FreeBit(PageIndex)
```

<a id="sym-1215776"></a>

## FPageCache::MarkPendingDecommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 71 · function

```
void FPageCache::MarkPendingDecommit(void * Addr)
```

AST · строки 71–76

```
73 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
74 Вызывает check(IsCommitted(Addr))
75 Вызывает NotPendingDecommit.FreeBit(PageIndex)
```

<a id="sym-1215777"></a>

## FPageCache::UnMarkPendingDecommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 77 · function

```
void FPageCache::UnMarkPendingDecommit(void * Addr)
```

AST · строки 77–82

```
79 Объявляет — uint32 PageIndex = AddrToPageIndex(Addr);
80 Вызывает check(IsCommitted(Addr))
81 Вызывает NotPendingDecommit.AllocBit(PageIndex)
```

<a id="sym-1215778"></a>

## FPageCache::FPageCache

Source/Runtime/Core/Public/HAL/PageCache.h, строка 86 · function

```
FPageCache::FPageCache(void * InLowAdress,void * InHighAddress,size_t InPageSize)
```

AST · строки 86–91

```
87 Инициализирует — : LowAddress((uint8*)InLowAdress) , HighAddress((uint8*)InHighAddress) , PageSize(InPageSize)
90 Пустое тело функции.
```

<a id="sym-1215779"></a>

## FPageCache::GetMemoryRequirements

Source/Runtime/Core/Public/HAL/PageCache.h, строка 93 · function

```
uint32 FPageCache::GetMemoryRequirements()
```

AST · строки 93–99

```
95 Вызывает check(PageSize && LowAddress && HighAddress > LowAddress)
96 Записывает в NumPages значение (HighAddress - LowAddress) / PageSize
97 Записывает в MemSize значение FBitTree::GetMemoryRequirements(NumPages)
98 Возвращает MemSize * 2
```

<a id="sym-1215780"></a>

## FPageCache::InitPageCache

Source/Runtime/Core/Public/HAL/PageCache.h, строка 101 · function

```
void FPageCache::InitPageCache(void * Memory)
```

AST · строки 101–108

```
103 Вызывает check(NumPages && MemSize)
104 Объявляет — UE::TUniqueLock Lock(Mutex);
105 Записывает в DecommittedPages значение NumPages
106 Вызывает CurrentlyCommitted.FBitTreeInit(NumPages, Memory, MemSize, false)
107 Вызывает NotPendingDecommit.FBitTreeInit(NumPages, (uint8*)Memory + MemSize, MemSize, true)
```

<a id="sym-1215781"></a>

## FPageCache::MarkForPendingDecommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 110 · function

```
size_t FPageCache::MarkForPendingDecommit(void * InAddr,size_t Size)
```

AST · строки 110–130

```
112 Вызывает check(Size > 0 && IsAligned(Size, PageSize))
113 Объявляет — uint32 StartPage = AddrToPageIndex(InAddr);
114 Объявляет — uint32 EndPage = StartPage + Size / PageSize;
116 Объявляет — uint32 NumFound = 0;
118 Объявляет — UE::TUniqueLock Lock(Mutex);
120 Цикл — for (uint32 Index = StartPage; Index < EndPage; Index++)
122   Если (CurrentlyCommitted.IsAllocated(Index) && NotPendingDecommit.IsAllocated(Index))
124     Операция — NumFound++
125     Операция — PendingDecommittedPages++
126     Вызывает NotPendingDecommit.FreeBit(Index)
129 Возвращает size_t(NumFound) * PageSize
```

<a id="sym-1215782"></a>

## FPageCache::Commit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 133 · function

```
size_t FPageCache::Commit(void * InAddr,size_t Size,size_t & OutUnPending,T && CommitFunction)
```

AST · строки 133–184

```
135 Вызывает check(Size > 0 && IsAligned(Size, PageSize))
136 Объявляет — uint32 StartPage = AddrToPageIndex(InAddr);
137 Объявляет — uint32 EndPage = StartPage + Size / PageSize;
139 Объявляет — uint32 LastCommitPage = MAX_uint32;
140 Объявляет — uint32 StartCommitPage = MAX_uint32;
141 Объявляет — UE::TUniqueLock Lock(Mutex);
143 Объявляет — uint32 NumFound = 0;
144 Объявляет — uint32 NumUnPending = 0;
145 Цикл — for (uint32 Index = StartPage; Index < EndPage; Index++)
147   Если (CurrentlyCommitted.IsAllocated(Index))
149     Если (!NotPendingDecommit.IsAllocated(Index))
151       Вызывает check(PendingDecommittedPages)
152       Операция — PendingDecommittedPages--
153       Операция — NumUnPending++
154       Вызывает NotPendingDecommit.AllocBit(Index)
157   Иначе
159     Операция — NumFound++
160     Операция — CommittedPages++
161     Вызывает check(DecommittedPages)
162     Операция — DecommittedPages--
163     Вызывает check(NotPendingDecommit.IsAllocated(Index))
164     Вызывает CurrentlyCommitted.AllocBit(Index)
165     Если (StartCommitPage == MAX_uint32 || LastCommitPage + 1 != Index)
167       Если (StartCommitPage != MAX_uint32)
169         Вызывает CommitFunction(PageIndexToAddr(StartCommitPage), (1 + LastCommitPage - StartCommitPage) * PageSize)
171       Записывает в StartCommitPage значение Index
173     Записывает в LastCommitPage значение Index
176 Если (StartCommitPage != MAX_uint32)
178   Вызывает CommitFunction(PageIndexToAddr(StartCommitPage), (1 + LastCommitPage - StartCommitPage) * PageSize)
180 Обновляет CommitHits операцией += с NumUnPending
181 Обновляет CommitMisses операцией += с NumFound
182 Записывает в OutUnPending значение size_t(NumUnPending) * PageSize
183 Возвращает size_t(NumFound) * PageSize
```

<a id="sym-1215783"></a>

## FPageCache::ForceDecommit

Source/Runtime/Core/Public/HAL/PageCache.h, строка 186 · function

```
size_t FPageCache::ForceDecommit(void * InAddr,size_t Size,size_t & OutUnPending,T && DecommitFunction)
```

AST · строки 186–231

```
188 Вызывает check(Size > 0 && IsAligned(Size, PageSize))
189 Объявляет — uint32 StartPage = AddrToPageIndex(InAddr);
190 Объявляет — uint32 EndPage = StartPage + Size / PageSize;
192 Объявляет — uint32 LastCommitPage = MAX_uint32;
193 Объявляет — uint32 StartCommitPage = MAX_uint32;
194 Объявляет — UE::TUniqueLock Lock(Mutex);
196 Объявляет — uint32 NumFound = 0;
197 Объявляет — uint32 NumUnPending = 0;
198 Цикл — for (uint32 Index = StartPage; Index < EndPage; Index++)
200   Если (CurrentlyCommitted.IsAllocated(Index))
202     Если (!NotPendingDecommit.IsAllocated(Index))
204       Вызывает check(PendingDecommittedPages)
205       Операция — PendingDecommittedPages--
206       Вызывает NotPendingDecommit.AllocBit(Index)
207       Операция — NumUnPending++
209     Операция — NumFound++
210     Вызывает check(CommittedPages)
211     Операция — CommittedPages--
212     Операция — DecommittedPages++
213     Вызывает CurrentlyCommitted.FreeBit(Index)
214     Если (StartCommitPage == MAX_uint32 || LastCommitPage + 1 != Index)
216       Если (StartCommitPage != MAX_uint32)
218         Вызывает DecommitFunction(PageIndexToAddr(StartCommitPage), (1 + LastCommitPage - StartCommitPage) * PageSize)
220       Записывает в StartCommitPage значение Index
222     Записывает в LastCommitPage значение Index
225 Если (StartCommitPage != MAX_uint32)
227   Вызывает DecommitFunction(PageIndexToAddr(StartCommitPage), (1 + LastCommitPage - StartCommitPage) * PageSize)
229 Записывает в OutUnPending значение size_t(NumUnPending) * PageSize
230 Возвращает size_t(NumFound) * PageSize
```

<a id="sym-1215784"></a>

## FPageCache::DecommitPending

Source/Runtime/Core/Public/HAL/PageCache.h, строка 233 · function

```
size_t FPageCache::DecommitPending(size_t Size,T && DecommitFunction)
```

AST · строки 233–286

```
235 Если (!NumPages)
237   Возвращает 0
239 Вызывает check(Size > 0 && IsAligned(Size, PageSize))
240 Объявляет — uint32 NumNeed = Size / PageSize;
242 Объявляет — uint32 LastDecommitPage = MAX_uint32;
243 Объявляет — uint32 StartDecommitPage = MAX_uint32;
244 Объявляет — uint32 NumFound = 0;
245 Объявляет — UE::TUniqueLock Lock(Mutex);
247 Цикл с условием — while (NumFound < NumNeed)
249   Вызывает check(SweepPage < NumPages)
250   Объявляет — uint32 Index = NotPendingDecommit.NextAllocBit(SweepPage);
251   Если (Index == MAX_uint32)
253     Записывает в SweepPage значение 0
254     Выходит из ближайшего цикла или switch — break;
256   Вызывает check(CurrentlyCommitted.IsAllocated(Index) && !NotPendingDecommit.IsAllocated(Index))
257   Вызывает check(CommittedPages)
258   Операция — CommittedPages--
259   Операция — DecommittedPages++
260   Вызывает check(PendingDecommittedPages)
261   Операция — PendingDecommittedPages--
262   Операция — NumFound++
263   Вызывает CurrentlyCommitted.FreeBit(Index)
264   Вызывает NotPendingDecommit.AllocBit(Index)
265   Если (StartDecommitPage == MAX_uint32 || LastDecommitPage + 1 != Index)
267     Если (StartDecommitPage != MAX_uint32)
269       Вызывает DecommitFunction(PageIndexToAddr(StartDecommitPage), (1 + LastDecommitPage - StartDecommitPage) * PageSize)
271     Записывает в StartDecommitPage значение Index
273   Записывает в LastDecommitPage значение Index
274   Записывает в SweepPage значение Index + 1
275   Если (SweepPage >= NumPages)
277     Записывает в SweepPage значение 0
278     Выходит из ближайшего цикла или switch — break;
281 Если (StartDecommitPage != MAX_uint32)
283   Вызывает DecommitFunction(PageIndexToAddr(StartDecommitPage), (1 + LastDecommitPage - StartDecommitPage) * PageSize)
285 Возвращает size_t(NumFound) * PageSize
```

<a id="sym-1215785"></a>

## FPageCache::TryDecommitPending

Source/Runtime/Core/Public/HAL/PageCache.h, строка 288 · function

```
size_t FPageCache::TryDecommitPending(size_t Size,T && DecommitFunction)
```

AST · строки 288–355

```
290 Если (!NumPages)
292   Возвращает 0
294 Вызывает check(Size > 0 && IsAligned(Size, PageSize))
295 Объявляет — uint32 NumNeed = Size / PageSize;
297 Объявляет — uint32 LastDecommitPage = MAX_uint32;
298 Объявляет — uint32 StartDecommitPage = MAX_uint32;
299 Объявляет — uint32 NumFound = 0;
300 Объявляет — UE::TUniqueLock Lock(Mutex);
302 Объявляет — auto DecommitRange = [&]() { uint32 DecommitPageCount = 1 + LastDecommitPage - StartDecommitPage; if (DecommitFunction(PageIndexToAddr(StartDecommitPage), DecommitPageCount * PageSize)) { CommittedPages -= DecommitPageCount; DecommittedPages += DecommitPageCount; check(PendingDecommittedPages >= DecommitPageCount); PendingDecommittedPages -= DecommitPageCount; NumFound += DecommitPageCount; uint32 EndBitIndex = StartDecommitPage + DecommitPageCount; for (uint32 BitIndex = StartDecommitPage; BitIndex < EndBitIndex; BitIndex++) { CurrentlyCommitted.FreeBit(BitIndex); NotPendingDecommit.AllocBit(BitIndex); } } };
322 Цикл с условием — while (NumFound < NumNeed)
324   Вызывает check(SweepPage < NumPages)
325   Объявляет — uint32 Index = NotPendingDecommit.NextAllocBit(SweepPage);
326   Если (Index == MAX_uint32)
328     Записывает в SweepPage значение 0
329     Выходит из ближайшего цикла или switch — break;
331   Вызывает check(CurrentlyCommitted.IsAllocated(Index) && !NotPendingDecommit.IsAllocated(Index))
332   Вызывает check(CommittedPages)
334   Если (StartDecommitPage == MAX_uint32 || LastDecommitPage + 1 != Index)
336     Если (StartDecommitPage != MAX_uint32)
338       Вызывает DecommitRange()
340     Записывает в StartDecommitPage значение Index
342   Записывает в LastDecommitPage значение Index
343   Записывает в SweepPage значение Index + 1
344   Если (SweepPage >= NumPages)
346     Записывает в SweepPage значение 0
347     Выходит из ближайшего цикла или switch — break;
350 Если (StartDecommitPage != MAX_uint32)
352   Вызывает DecommitRange()
354 Возвращает size_t(NumFound) * PageSize
```

<a id="sym-1215786"></a>

## FPageCache::TryDecommitPending::__anon8527b8e90102

Source/Runtime/Core/Public/HAL/PageCache.h, строка 303 · function

```
FPageCache::TryDecommitPending::__anon8527b8e90102()
```

Лямбда AST · строки 303–321

```
302 Захват лямбды — [&]
304 Объявляет — uint32 DecommitPageCount = 1 + LastDecommitPage - StartDecommitPage;
306 Если (DecommitFunction(PageIndexToAddr(StartDecommitPage), DecommitPageCount * PageSize))
308   Обновляет CommittedPages операцией -= с DecommitPageCount
309   Обновляет DecommittedPages операцией += с DecommitPageCount
310   Вызывает check(PendingDecommittedPages >= DecommitPageCount)
311   Обновляет PendingDecommittedPages операцией -= с DecommitPageCount
312   Обновляет NumFound операцией += с DecommitPageCount
314   Объявляет — uint32 EndBitIndex = StartDecommitPage + DecommitPageCount;
315   Цикл — for (uint32 BitIndex = StartDecommitPage; BitIndex < EndBitIndex; BitIndex++)
317     Вызывает CurrentlyCommitted.FreeBit(BitIndex)
318     Вызывает NotPendingDecommit.AllocBit(BitIndex)
```

<a id="sym-1215787"></a>

## FPageCache::GetFreeableMemory

Source/Runtime/Core/Public/HAL/PageCache.h, строка 356 · function

```
size_t FPageCache::GetFreeableMemory()
```

AST · строки 356–360

```
358 Объявляет — UE::TUniqueLock Lock(Mutex);
359 Возвращает size_t(PendingDecommittedPages) * PageSize
```

<a id="sym-1215788"></a>

## FPageCache::GetHitRate

Source/Runtime/Core/Public/HAL/PageCache.h, строка 361 · function

```
float FPageCache::GetHitRate()
```

AST · строки 361–365

```
363 Объявляет — UE::TUniqueLock Lock(Mutex);
364 Возвращает 100.0f * float(CommitHits) / float(CommitHits + CommitMisses + 1)
```

<a id="sym-1215789"></a>

## ThisIsAnUnrealEngineModule

Source/Runtime/Core/Public/HAL/PerModuleInline.inl, строка 13 · function

```
UE_VISUALIZERS_HELPERS REPLACEMENT_OPERATOR_NEW_AND_DELETE UE_DEFINE_FMEMORY_WRAPPERS DLLEXPORT void ThisIsAnUnrealEngineModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1215790"></a>

## UE::Core::Private::CharTextStaticAssert

Source/Runtime/Core/Public/HAL/Platform.h, строка 1340 · function

```
void UE::Core::Private::CharTextStaticAssert()
```

AST · строки 1340–1343

```
1342 Операция — static_assert(sizeof(CharType) == 0, "Unsupported char type passed to CHARTEXT");
```

<a id="sym-1215791"></a>

## FPlatformAffinity::SetAudioRenderThreadMask

Source/Runtime/Core/Public/HAL/PlatformAffinity.h, строка 16 · prototype

```
void FPlatformAffinity::SetAudioRenderThreadMask(const uint64 InNewValue)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193698)

Комментарий исходника

```
Sets the new affinity mask used for the audio render threads
@note It only takes effect for new audio render threads
```

<a id="sym-1215792"></a>

## FPlatformAffinity::GetAudioRenderThreadMask

Source/Runtime/Core/Public/HAL/PlatformAffinity.h, строка 21 · prototype

```
const uint64 FPlatformAffinity::GetAudioRenderThreadMask()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193699)

Комментарий исходника

```
Returns the affinity mask used for the audio render threads
```

<a id="sym-1215793"></a>

## FFileHandleRegistry::FFileHandleRegistry

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 31 · function

```
FFileHandleRegistry::FFileHandleRegistry(int32 InMaxOpenHandles)
```

AST · строки 31–33

```
32 Инициализирует — : MaxOpenHandles(InMaxOpenHandles)
33 Пустое тело функции.
```

<a id="sym-1215794"></a>

## FFileHandleRegistry::~FFileHandleRegistry

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 35 · prototype

```
FFileHandleRegistry::~FFileHandleRegistry()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215795"></a>

## FFileHandleRegistry::InitialOpenFile

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 37 · function

```
FRegisteredFileHandle * FFileHandleRegistry::InitialOpenFile(const TCHAR * Filename)
```

AST · строки 37–56

```
39 Если (HandlesCurrentlyInUse.Increment() > MaxOpenHandles)
41   Вызывает FreeHandles()
44 Объявляет — FRegisteredFileHandle* Handle = PlatformInitialOpenFile(Filename);
45 Если (Handle != nullptr)
47   Объявляет — FScopeLock Lock(&LockSection);
48   Вызывает LinkToTail(Handle)
50 Иначе
52   Вызывает HandlesCurrentlyInUse.Decrement()
55 Возвращает Handle
```

<a id="sym-1215796"></a>

## FFileHandleRegistry::UnTrackAndCloseFile

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 58 · function

```
void FFileHandleRegistry::UnTrackAndCloseFile(FRegisteredFileHandle * Handle)
```

AST · строки 58–75

```
60 Объявляет — bool bWasOpen = false;
62 Объявляет — FScopeLock Lock(&LockSection);
63 Вызывает check(Handle->ReadRequestCount == 0)
64 Если (Handle->bIsOpenAndAvailableForClosing)
66   Вызывает UnLink(Handle)
67   Записывает в bWasOpen значение true
70 Если (bWasOpen)
72   Вызывает PlatformCloseFile(Handle)
73   Вызывает HandlesCurrentlyInUse.Decrement()
```

<a id="sym-1215797"></a>

## FFileHandleRegistry::TrackStartRead

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 79 · function

```
bool FFileHandleRegistry::TrackStartRead(FRegisteredFileHandle * Handle)
```

AST · строки 79–111

```
82 Объявляет — FScopeLock Lock(&LockSection);
84 Если (Handle->ReadRequestCount++ != 0)
86   Возвращает true
89 Если (Handle->bIsOpenAndAvailableForClosing)
91   Вызывает UnLink(Handle)
92   Возвращает true
96 Если (HandlesCurrentlyInUse.Increment() > MaxOpenHandles)
98   Вызывает FreeHandles()
102 Объявляет — bool bSuccess = PlatformReopenFile(Handle);
104 Если (!bSuccess)
106   Объявляет — FScopeLock Lock(&LockSection);
107   Операция — --Handle->ReadRequestCount
110 Возвращает bSuccess
```

<a id="sym-1215798"></a>

## FFileHandleRegistry::TrackEndRead

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 114 · function

```
void FFileHandleRegistry::TrackEndRead(FRegisteredFileHandle * Handle)
```

AST · строки 114–122

```
116 Объявляет — FScopeLock Lock(&LockSection);
118 Если (--Handle->ReadRequestCount == 0)
120   Вызывает LinkToTail(Handle)
```

<a id="sym-1215799"></a>

## FFileHandleRegistry::PlatformInitialOpenFile

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 125 · prototype

```
FRegisteredFileHandle * FFileHandleRegistry::PlatformInitialOpenFile(const TCHAR * Filename)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215800"></a>

## FFileHandleRegistry::PlatformReopenFile

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 126 · prototype

```
bool FFileHandleRegistry::PlatformReopenFile(FRegisteredFileHandle *)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215801"></a>

## FFileHandleRegistry::PlatformCloseFile

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 127 · prototype

```
void FFileHandleRegistry::PlatformCloseFile(FRegisteredFileHandle *)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215802"></a>

## FFileHandleRegistry::FreeHandles

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 131 · function

```
void FFileHandleRegistry::FreeHandles()
```

AST · строки 131–153

```
134 Цикл с условием — while (HandlesCurrentlyInUse.GetValue() > MaxOpenHandles)
136   Объявляет — FRegisteredFileHandle* ToBeClosed = nullptr;
138   Объявляет — FScopeLock Lock(&LockSection);
139   Записывает в ToBeClosed значение PopFromHead()
141   Если (ToBeClosed)
144     Вызывает PlatformCloseFile(ToBeClosed)
145     Вызывает HandlesCurrentlyInUse.Decrement()
147   Иначе
149     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("FFileHandleRegistry: Spinning because we are actively reading from more file handles than we have possible handles.\r\n"))
150     Вызывает FPlatformProcess::SleepNoStats(.1f)
```

<a id="sym-1215803"></a>

## FFileHandleRegistry::LinkToTail

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 155 · function

```
void FFileHandleRegistry::LinkToTail(FRegisteredFileHandle * Handle)
```

AST · строки 155–171

```
157 Вызывает check(!Handle->PreviousLink && !Handle->NextLink && !Handle->bIsOpenAndAvailableForClosing)
158 Записывает в Handle->bIsOpenAndAvailableForClosing значение true
159 Если (OpenAndAvailableForClosingTail)
161   Записывает в Handle->PreviousLink значение OpenAndAvailableForClosingTail
162   Вызывает check(!OpenAndAvailableForClosingTail->NextLink)
163   Записывает в OpenAndAvailableForClosingTail->NextLink значение Handle
165 Иначе
167   Вызывает check(!OpenAndAvailableForClosingHead)
168   Записывает в OpenAndAvailableForClosingHead значение Handle
170 Записывает в OpenAndAvailableForClosingTail значение Handle
```

<a id="sym-1215804"></a>

## FFileHandleRegistry::UnLink

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 173 · function

```
void FFileHandleRegistry::UnLink(FRegisteredFileHandle * Handle)
```

AST · строки 173–197

```
175 Если (OpenAndAvailableForClosingHead == Handle)
177   Вызывает verify(PopFromHead() == Handle)
178   Завершает вызов без значения
180 Вызывает check(Handle->bIsOpenAndAvailableForClosing)
181 Записывает в Handle->bIsOpenAndAvailableForClosing значение false
182 Если (OpenAndAvailableForClosingTail == Handle)
184   Вызывает check(OpenAndAvailableForClosingHead && OpenAndAvailableForClosingHead != Handle && Handle->PreviousLink)
185   Записывает в OpenAndAvailableForClosingTail значение Handle->PreviousLink
186   Записывает в OpenAndAvailableForClosingTail->NextLink значение nullptr
187   Записывает в Handle->NextLink значение nullptr
188   Записывает в Handle->PreviousLink значение nullptr
189   Завершает вызов без значения
191 Вызывает check(Handle->NextLink && Handle->PreviousLink)
192 Записывает в Handle->NextLink->PreviousLink значение Handle->PreviousLink
193 Записывает в Handle->PreviousLink->NextLink значение Handle->NextLink
194 Записывает в Handle->NextLink значение nullptr
195 Записывает в Handle->PreviousLink значение nullptr
```

<a id="sym-1215805"></a>

## FFileHandleRegistry::PopFromHead

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 199 · function

```
FRegisteredFileHandle * FFileHandleRegistry::PopFromHead()
```

AST · строки 199–222

```
201 Объявляет — FRegisteredFileHandle* Result = OpenAndAvailableForClosingHead;
202 Если (Result)
204   Вызывает check(!Result->PreviousLink)
205   Вызывает check(Result->bIsOpenAndAvailableForClosing)
206   Записывает в Result->bIsOpenAndAvailableForClosing значение false
207   Записывает в OpenAndAvailableForClosingHead значение Result->NextLink
208   Если (!OpenAndAvailableForClosingHead)
210     Вызывает check(OpenAndAvailableForClosingTail == Result)
211     Записывает в OpenAndAvailableForClosingTail значение nullptr
213   Иначе
215     Вызывает check(OpenAndAvailableForClosingHead->PreviousLink == Result)
216     Записывает в OpenAndAvailableForClosingHead->PreviousLink значение nullptr
218   Записывает в Result->NextLink значение nullptr
219   Записывает в Result->PreviousLink значение nullptr
221 Возвращает Result
```

<a id="sym-1215806"></a>

## FFileHandleRegistryReadTracker::FFileHandleRegistryReadTracker

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 238 · function

```
FFileHandleRegistryReadTracker::FFileHandleRegistryReadTracker(FFileHandleRegistry & InFileRegistry,FRegisteredFileHandle & InHandle,bool bTrackRead=true)
```

AST · строки 238–251

```
239 Инициализирует — : FileRegistry(InFileRegistry) , Handle(InHandle)
242 Если (bTrackRead)
244   Записывает в State значение FileRegistry.TrackStartRead(&Handle) ? ETrackingState::Success : ETrackingState::Failure
247 Иначе
249   Записывает в State значение ETrackingState::Skip
```

<a id="sym-1215807"></a>

## FFileHandleRegistryReadTracker::~FFileHandleRegistryReadTracker

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 253 · function

```
FFileHandleRegistryReadTracker::~FFileHandleRegistryReadTracker()
```

AST · строки 253–259

```
255 Если (State == ETrackingState::Success)
257   Вызывает FileRegistry.TrackEndRead(&Handle)
```

<a id="sym-1215808"></a>

## FFileHandleRegistryReadTracker::IsValid

Source/Runtime/Core/Public/HAL/PlatformFileCommon.h, строка 261 · function

```
bool FFileHandleRegistryReadTracker::IsValid() const
```

Результат определяет оператор != для левого операнда State и правого операнда ETrackingState::Failure.

AST · строки 261–264

```
263 Возвращает State != ETrackingState::Failure
```

<a id="sym-1215809"></a>

## FPlatformFileManager::FPlatformFileManager

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 31 · prototype

```
FPlatformFileManager::FPlatformFileManager()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193700)

Комментарий исходника

```
Constructor.
```

<a id="sym-1215810"></a>

## FPlatformFileManager::GetPlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 38 · prototype

```
IPlatformFile & FPlatformFileManager::GetPlatformFile()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193701)

Комментарий исходника

```
Gets the currently used platform file.

@return Reference to the currently used platform file.
```

<a id="sym-1215811"></a>

## FPlatformFileManager::GetPlatformPhysical

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 40 · prototype

```
IPlatformFile & FPlatformFileManager::GetPlatformPhysical()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193702)

<a id="sym-1215812"></a>

## FPlatformFileManager::SetPlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 47 · prototype

```
void FPlatformFileManager::SetPlatformFile(IPlatformFile & NewTopmostPlatformFile)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193703)

Комментарий исходника

```
Sets the current platform file.

@param NewTopmostPlatformFile Platform file to be used.
```

<a id="sym-1215813"></a>

## FPlatformFileManager::SetPlatformPhysical

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 49 · prototype

```
void FPlatformFileManager::SetPlatformPhysical(IPlatformFile & NewPhysicalPlatformFile)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193704)

<a id="sym-1215814"></a>

## FPlatformFileManager::FindPlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 57 · prototype

```
IPlatformFile * FPlatformFileManager::FindPlatformFile(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193705)

Комментарий исходника

```
Finds a platform file in the chain of active platform files.

@param Name of the platform file.
@return Pointer to the active platform file or nullptr if the platform file was not found.
```

<a id="sym-1215815"></a>

## FPlatformFileManager::GetPlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 65 · prototype

```
IPlatformFile * FPlatformFileManager::GetPlatformFile(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193707)

Комментарий исходника

```
Creates a new platform file instance.

@param Name of the platform file to create.
@return Platform file instance of the platform file type was found, nullptr otherwise.
```

<a id="sym-1215816"></a>

## FPlatformFileManager::TickActivePlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 70 · prototype

```
void FPlatformFileManager::TickActivePlatformFile()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193706)

Комментарий исходника

```
calls Tick on the platform files in the TopmostPlatformFile chain
```

<a id="sym-1215817"></a>

## FPlatformFileManager::InitializeNewAsyncIO

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 75 · prototype

```
void FPlatformFileManager::InitializeNewAsyncIO()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193710)

Комментарий исходника

```
Performs additional initialization when the new async IO is enabled.
```

<a id="sym-1215818"></a>

## FPlatformFileManager::Get

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 80 · prototype

```
FPlatformFileManager & FPlatformFileManager::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193711)

Комментарий исходника

```
Gets FPlatformFileManager Singleton.
```

<a id="sym-1215819"></a>

## FPlatformFileManager::RemovePlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 90 · prototype

```
void FPlatformFileManager::RemovePlatformFile(IPlatformFile * PlatformFileToRemove)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193708)

Комментарий исходника

```
Removes the specified file wrapper from the platform file wrapper chain.

THIS IS EXTREMELY DANGEROUS AFTER THE ENGINE HAS BEEN INITIALIZED AS WE MAY BE MODIFYING
THE WRAPPER CHAIN WHILE THINGS ARE BEING LOADED

@param The platform file to remove.
```

<a id="sym-1215820"></a>

## FPlatformFileManager::InsertPlatformFile

Source/Runtime/Core/Public/HAL/PlatformFileManager.h, строка 102 · prototype

```
bool FPlatformFileManager::InsertPlatformFile(IPlatformFile * NewPlatformFile)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193709)

Комментарий исходника

```
Inserts a new platform file into the platform file wrapper chain.
The file is inserted before NewPlatformFile->GetLowerLevel().

THIS IS EXTREMELY DANGEROUS AFTER THE ENGINE HAS BEEN INITIALIZED AS WE MAY BE MODIFYING
THE WRAPPER CHAIN WHILE THINGS ARE BEING LOADED

@param The platform file to insert.
@return true if the platform file was inserted.
```

<a id="sym-1215821"></a>

## PlatformMemoryHelpers::GetFrameMemoryStats

Source/Runtime/Core/Public/HAL/PlatformMemoryHelpers.h, строка 10 · prototype

```
FPlatformMemoryStats PlatformMemoryHelpers::GetFrameMemoryStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193712)

Комментарий исходника

```
@return platform specific current memory statistics - caches value for same frame to avoid repeated costly platform calls.
```

<a id="sym-1215822"></a>

## FScopedNamedEventConditional::FScopedNamedEventConditional

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 49 · function

```
FScopedNamedEventConditional::FScopedNamedEventConditional(const struct FColor & Color,const TCHAR * Text,bool bCondition)
```

AST · строки 49–56

```
50 Инициализирует — : bStarted(bCondition)
52 Если (bCondition)
54   Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215823"></a>

## FScopedNamedEventConditional::FScopedNamedEventConditional

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 58 · function

```
FScopedNamedEventConditional::FScopedNamedEventConditional(const struct FColor & Color,const ANSICHAR * Text,bool bCondition)
```

AST · строки 58–65

```
59 Инициализирует — : bStarted(bCondition)
61 Если (bCondition)
63   Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215824"></a>

## FScopedNamedEventConditional::~FScopedNamedEventConditional

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 67 · function

```
FScopedNamedEventConditional::~FScopedNamedEventConditional()
```

AST · строки 67–73

```
69 Если (bStarted)
71   Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1215825"></a>

## FScopedNamedEvent::FScopedNamedEvent

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 83 · function

```
FScopedNamedEvent::FScopedNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

Передаёт управление FPlatformMisc::BeginNamedEvent с аргументами Color, Text. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215826"></a>

## FScopedNamedEvent::FScopedNamedEvent

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 88 · function

```
FScopedNamedEvent::FScopedNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

Передаёт управление FPlatformMisc::BeginNamedEvent с аргументами Color, Text. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215827"></a>

## FScopedNamedEvent::~FScopedNamedEvent

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 93 · function

```
FScopedNamedEvent::~FScopedNamedEvent()
```

Передаёт управление FPlatformMisc::EndNamedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1215828"></a>

## FScopedNamedEventStatic::FScopedNamedEventStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 109 · function

```
FScopedNamedEventStatic::FScopedNamedEventStatic(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 109–116

```
111 Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
112   Вызывает FPlatformMisc::BeginNamedEventStatic(Color, Text)
113   Ветка препроцессора — #else
114     Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215829"></a>

## FScopedNamedEventStatic::FScopedNamedEventStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 118 · function

```
FScopedNamedEventStatic::FScopedNamedEventStatic(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 118–125

```
120 Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
121   Вызывает FPlatformMisc::BeginNamedEventStatic(Color, Text)
122   Ветка препроцессора — #else
123     Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215830"></a>

## FScopedNamedEventStatic::~FScopedNamedEventStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 127 · function

```
FScopedNamedEventStatic::~FScopedNamedEventStatic()
```

Передаёт управление FPlatformMisc::EndNamedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1215831"></a>

## FScopedNamedEventConditionalStatic::FScopedNamedEventConditionalStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 138 · function

```
FScopedNamedEventConditionalStatic::FScopedNamedEventConditionalStatic(const struct FColor & Color,const TCHAR * Text,bool bCondition)
```

AST · строки 138–149

```
139 Инициализирует — : bStarted(bCondition)
141 Если (bCondition)
143   Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
144     Вызывает FPlatformMisc::BeginNamedEventStatic(Color, Text)
145     Ветка препроцессора — #else
146       Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215832"></a>

## FScopedNamedEventConditionalStatic::FScopedNamedEventConditionalStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 151 · function

```
FScopedNamedEventConditionalStatic::FScopedNamedEventConditionalStatic(const struct FColor & Color,const ANSICHAR * Text,bool bCondition)
```

AST · строки 151–162

```
152 Инициализирует — : bStarted(bCondition)
154 Если (bCondition)
156   Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
157     Вызывает FPlatformMisc::BeginNamedEventStatic(Color, Text)
158     Ветка препроцессора — #else
159       Вызывает FPlatformMisc::BeginNamedEvent(Color, Text)
```

<a id="sym-1215833"></a>

## FScopedNamedEventConditionalStatic::~FScopedNamedEventConditionalStatic

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 164 · function

```
FScopedNamedEventConditionalStatic::~FScopedNamedEventConditionalStatic()
```

AST · строки 164–170

```
166 Если (bStarted)
168   Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1215834"></a>

## FScopedEnterBackgroundEvent::FScopedEnterBackgroundEvent

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 220 · function

```
FScopedEnterBackgroundEvent::FScopedEnterBackgroundEvent(const TCHAR * Text)
```

Передаёт управление FPlatformMisc::BeginEnterBackgroundEvent с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает FPlatformMisc::BeginEnterBackgroundEvent(Text)
```

<a id="sym-1215835"></a>

## FScopedEnterBackgroundEvent::~FScopedEnterBackgroundEvent

Source/Runtime/Core/Public/HAL/PlatformMisc.h, строка 225 · function

```
FScopedEnterBackgroundEvent::~FScopedEnterBackgroundEvent()
```

Передаёт управление FPlatformMisc::EndEnterBackgroundEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает FPlatformMisc::EndEnterBackgroundEvent()
```

<a id="sym-1215836"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 13 · prototype

```
UE::HAL::FPipe::FPipe()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215837"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 14 · prototype

```
UE::HAL::FPipe::FPipe(const FPipe &)
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215838"></a>

## UE::HAL::FPipe::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 15 · prototype

```
FPipe & UE::HAL::FPipe::operator =(const FPipe &)
```

Явное объявление · строки 15–15

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215839"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 17 · function

```
UE::HAL::FPipe::FPipe(std::nullptr_t)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1215840"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 21 · function

```
UE::HAL::FPipe::FPipe(FPipe && Other)
```

AST · строки 21–25

```
22 Инициализирует — : ReadHandle{std::exchange(Other.ReadHandle, {})} , WriteHandle{std::exchange(Other.WriteHandle, {})}
24 Пустое тело функции.
```

<a id="sym-1215841"></a>

## UE::HAL::FPipe::~FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 27 · function

```
UE::HAL::FPipe::~FPipe()
```

Передаёт управление FPlatformProcess::ClosePipe с аргументами ReadHandle, WriteHandle. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FPlatformProcess::ClosePipe(ReadHandle, WriteHandle)
```

<a id="sym-1215842"></a>

## UE::HAL::FPipe::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 32 · function

```
FPipe & UE::HAL::FPipe::operator =(std::nullptr_t)
```

Границы Ctags · строки 32–36

```
34 Вызывает FPlatformProcess::ClosePipe(std::exchange(ReadHandle, {}), std::exchange(WriteHandle, {}))
35 Возвращает *this
```

<a id="sym-1215843"></a>

## UE::HAL::FPipe::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 38 · function

```
FPipe & UE::HAL::FPipe::operator =(FPipe && Other)
```

Границы Ctags · строки 38–43

```
40 Вызывает Swap(ReadHandle, Other.ReadHandle)
41 Вызывает Swap(WriteHandle, Other.WriteHandle)
42 Возвращает *this
```

<a id="sym-1215844"></a>

## UE::HAL::FPipe::operator ==

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 45 · function

```
bool UE::HAL::FPipe::operator ==(std::nullptr_t) const
```

Возвращает результат применения оператора ! к ReadHandle.

AST · строки 45–48

```
47 Возвращает !ReadHandle
```

<a id="sym-1215845"></a>

## UE::HAL::FPipe::operator bool

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 50 · function

```
UE::HAL::FPipe::operator bool() const
```

Возвращает результат bool с аргументами ReadHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–53

```
52 Возвращает bool(ReadHandle)
```

<a id="sym-1215846"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 59 · function

```
UE::HAL::FPipe::FPipe(TTuple<FReadHandle,FWriteHandle> Pipe)
```

AST · строки 59–63

```
60 Инициализирует — : ReadHandle{Pipe.Get<FReadHandle>()} , WriteHandle{Pipe.Get<FWriteHandle>()}
62 Пустое тело функции.
```

<a id="sym-1215847"></a>

## UE::HAL::FPipe::__anon45959edc0102

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 67 · function

```
UE::HAL::FPipe::__anon45959edc0102
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [&bWritePipeLocal]
68 Объявляет — void* ReadPipe;
69 Объявляет — void* WritePipe;
70 Если (!FPlatformProcess::CreatePipe(ReadPipe, WritePipe, bWritePipeLocal))
72   Записывает в ReadPipe значение nullptr
73   Записывает в WritePipe значение nullptr
75 Возвращает TTuple<FReadHandle, FWriteHandle>{FReadHandle{ReadPipe}, FWriteHandle{WritePipe}}
```

<a id="sym-1215848"></a>

## UE::HAL::FPipe::FPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 65 · function

```
UE::HAL::FPipe::FPipe(bool bWritePipeLocal)
```

AST · строки 65–78

```
66 Инициализирует — : FPipe{[&bWritePipeLocal] { void* ReadPipe; void* WritePipe; if (!FPlatformProcess::CreatePipe(ReadPipe, WritePipe, bWritePipeLocal)) { ReadPipe = nullptr; WritePipe = nullptr; } return TTuple<FReadHandle, FWriteHandle>{FReadHandle{ReadPipe}, FWriteHandle{WritePipe}}; }()}
77 Пустое тело функции.
```

<a id="sym-1215849"></a>

## UE::HAL::FInputPipe::FInputPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 90 · function

```
UE::HAL::FInputPipe::FInputPipe(FNewPipe)
```

AST · строки 90–93

```
91 Инициализирует — : FPipe{false}
92 Пустое тело функции.
```

<a id="sym-1215850"></a>

## UE::HAL::FInputPipe::NativeHandle

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 95 · function

```
void * UE::HAL::FInputPipe::NativeHandle() const
```

AST · строки 95–98

```
97 Возвращает ReadHandle
```

<a id="sym-1215851"></a>

## UE::HAL::FInputPipe::Read

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 100 · function

```
FString UE::HAL::FInputPipe::Read()
```

AST · строки 100–104

```
102 Вызывает check(*this)
103 Возвращает FPlatformProcess::ReadPipe(ReadHandle)
```

<a id="sym-1215852"></a>

## UE::HAL::FInputPipe::operator FWriteHandle

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 106 · function

```
UE::HAL::FInputPipe::operator FWriteHandle()
```

Границы Ctags · строки 106–109

```
108 Возвращает WriteHandle
```

<a id="sym-1215853"></a>

## UE::HAL::FOutputPipe::FOutputPipe

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 116 · function

```
UE::HAL::FOutputPipe::FOutputPipe(FNewPipe)
```

AST · строки 116–119

```
117 Инициализирует — : FPipe{true}
118 Пустое тело функции.
```

<a id="sym-1215854"></a>

## UE::HAL::FOutputPipe::NativeHandle

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 121 · function

```
void * UE::HAL::FOutputPipe::NativeHandle() const
```

AST · строки 121–124

```
123 Возвращает WriteHandle
```

<a id="sym-1215855"></a>

## UE::HAL::FOutputPipe::Write

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 126 · function

```
bool UE::HAL::FOutputPipe::Write(const FString & Message)
```

AST · строки 126–130

```
128 Вызывает check(*this)
129 Возвращает FPlatformProcess::WritePipe(WriteHandle, Message)
```

<a id="sym-1215856"></a>

## UE::HAL::FOutputPipe::operator FReadHandle

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 132 · function

```
UE::HAL::FOutputPipe::operator FReadHandle()
```

Границы Ctags · строки 132–135

```
134 Возвращает ReadHandle
```

<a id="sym-1215857"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 140 · prototype

```
UE::HAL::FProcess::FProcess()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215858"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 141 · prototype

```
UE::HAL::FProcess::FProcess(const FProcess &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215859"></a>

## UE::HAL::FProcess::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 142 · prototype

```
FProcess & UE::HAL::FProcess::operator =(const FProcess &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215860"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 144 · function

```
UE::HAL::FProcess::FProcess(std::nullptr_t)
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-1215861"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 148 · function

```
UE::HAL::FProcess::FProcess(EProcessId ProcessId)
```

AST · строки 148–151

```
149 Инициализирует — : Handle{FPlatformProcess::OpenProcess(std::underlying_type_t<EProcessId>(ProcessId))}
150 Пустое тело функции.
```

<a id="sym-1215862"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 153 · function

```
UE::HAL::FProcess::FProcess(const FProcessStartInfo & StartInfo)
```

AST · строки 153–156

```
154 Инициализирует — : Handle{FPlatformProcess::CreateProc(StartInfo).Get<FProcHandle>()}
155 Пустое тело функции.
```

<a id="sym-1215863"></a>

## UE::HAL::FProcess::__anon45959edc0202

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 160 · function

```
UE::HAL::FProcess::__anon45959edc0202
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — [&StartInfo, &OutProcessId]
161 Объявляет — TTuple<FProcHandle, EProcessId> Process = FPlatformProcess::CreateProc(StartInfo);
162 Записывает в OutProcessId значение Process.Get<EProcessId>()
163 Возвращает Process.Get<FProcHandle>()
```

<a id="sym-1215864"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 158 · function

```
UE::HAL::FProcess::FProcess(const FProcessStartInfo & StartInfo,EProcessId & OutProcessId)
```

AST · строки 158–166

```
159 Инициализирует — : Handle{[&StartInfo, &OutProcessId] { TTuple<FProcHandle, EProcessId> Process = FPlatformProcess::CreateProc(StartInfo); OutProcessId = Process.Get<EProcessId>(); return Process.Get<FProcHandle>(); }()}
165 Пустое тело функции.
```

<a id="sym-1215865"></a>

## UE::HAL::FProcess::FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 168 · function

```
UE::HAL::FProcess::FProcess(FProcess && Other)
```

AST · строки 168–171

```
169 Инициализирует — : Handle{std::exchange(Other.Handle, {})}
170 Пустое тело функции.
```

<a id="sym-1215866"></a>

## UE::HAL::FProcess::~FProcess

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 173 · function

```
UE::HAL::FProcess::~FProcess()
```

Передаёт управление FPlatformProcess::CloseProc с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает FPlatformProcess::CloseProc(Handle)
```

<a id="sym-1215867"></a>

## UE::HAL::FProcess::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 178 · function

```
FProcess & UE::HAL::FProcess::operator =(std::nullptr_t)
```

Границы Ctags · строки 178–182

```
180 Вызывает FPlatformProcess::CloseProc(Handle)
181 Возвращает *this
```

<a id="sym-1215868"></a>

## UE::HAL::FProcess::operator =

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 184 · function

```
FProcess & UE::HAL::FProcess::operator =(FProcess && Other)
```

Границы Ctags · строки 184–188

```
186 Вызывает Swap(Handle, Other.Handle)
187 Возвращает *this
```

<a id="sym-1215869"></a>

## UE::HAL::FProcess::NativeHandle

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 190 · function

```
decltype(auto) UE::HAL::FProcess::NativeHandle() const
```

Возвращает результат Handle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает Handle.Get()
```

<a id="sym-1215870"></a>

## UE::HAL::FProcess::IsRunning

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 195 · function

```
bool UE::HAL::FProcess::IsRunning()
```

AST · строки 195–199

```
197 Вызывает check(*this)
198 Возвращает FPlatformProcess::IsProcRunning(Handle)
```

<a id="sym-1215871"></a>

## UE::HAL::FProcess::GetExitCode

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 201 · function

```
TOptional<int32> UE::HAL::FProcess::GetExitCode()
```

AST · строки 201–206

```
203 Вызывает check(*this)
204 Объявляет — int32 ExitCode;
205 Возвращает FPlatformProcess::GetProcReturnCode(Handle, &ExitCode) ? TOptional{ExitCode} : NullOpt
```

<a id="sym-1215872"></a>

## UE::HAL::FProcess::WaitForExit

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 210 · function

```
FProcess & UE::HAL::FProcess::WaitForExit()
```

Границы Ctags · строки 210–215

```
212 Вызывает check(*this)
213 Вызывает FPlatformProcess::WaitForProc(Handle)
214 Возвращает *this
```

<a id="sym-1215873"></a>

## UE::HAL::FProcess::Kill

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 219 · function

```
FProcess & UE::HAL::FProcess::Kill(bool bEntireTree=false)
```

Границы Ctags · строки 219–224

```
221 Вызывает check(*this)
222 Вызывает FPlatformProcess::TerminateProc(Handle, bEntireTree)
223 Возвращает *this
```

<a id="sym-1215874"></a>

## UE::HAL::FProcess::operator ==

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 226 · function

```
bool UE::HAL::FProcess::operator ==(std::nullptr_t) const
```

AST · строки 226–229

```
228 Возвращает !Handle.IsValid()
```

<a id="sym-1215875"></a>

## UE::HAL::FProcess::operator bool

Source/Runtime/Core/Public/HAL/PlatformProcess.h, строка 231 · function

```
UE::HAL::FProcess::operator bool() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 231–234

```
233 Возвращает Handle.IsValid()
```

<a id="sym-1215876"></a>

## UE::Core::Private::TModuleSafeThreadLocal::UE_NONCOPYABLE

Source/Runtime/Core/Public/HAL/PlatformTLS.h, строка 28 · prototype

```
UE::Core::Private::TModuleSafeThreadLocal::UE_NONCOPYABLE(TModuleSafeThreadLocal)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1215877"></a>

## UE::Core::Private::TModuleSafeThreadLocal::TModuleSafeThreadLocal

Source/Runtime/Core/Public/HAL/PlatformTLS.h, строка 31 · function

```
UE::Core::Private::TModuleSafeThreadLocal::TModuleSafeThreadLocal()
```

AST · строки 31–35

```
32 Инициализирует — : TlsSlot(FPlatformTLS::AllocTlsSlot())
34 Вызывает verify(TlsSlot != FPlatformTLS::InvalidTlsSlot)
```

<a id="sym-1215878"></a>

## UE::Core::Private::TModuleSafeThreadLocal::~TModuleSafeThreadLocal

Source/Runtime/Core/Public/HAL/PlatformTLS.h, строка 38 · function

```
UE::Core::Private::TModuleSafeThreadLocal::~TModuleSafeThreadLocal()
```

Передаёт управление FPlatformTLS::FreeTlsSlot с аргументами TlsSlot. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-1215879"></a>

## UE::Core::Private::TModuleSafeThreadLocal::Get

Source/Runtime/Core/Public/HAL/PlatformTLS.h, строка 48 · function

```
T & UE::Core::Private::TModuleSafeThreadLocal::Get()
```

Границы Ctags · строки 48–60

```
50 Объявляет — TTlsAutoCleanupValue<T>* TlsValue = static_cast<TTlsAutoCleanupValue<T>*>(FPlatformTLS::GetTlsValue(TlsSlot));
52 Если (TlsValue == nullptr)
54   Записывает в TlsValue значение new TTlsAutoCleanupValue<T>(T())
55   Вызывает TlsValue->Register()
56   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, TlsValue)
59 Возвращает TlsValue->Get()
```

<a id="sym-1215880"></a>

## FPooledSyncEvent::FPooledSyncEvent

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 10 · function

```
FPooledSyncEvent::FPooledSyncEvent(bool bIsManualReset=false)
```

AST · строки 10–13

```
12 Записывает в Event значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
```

<a id="sym-1215881"></a>

## FPooledSyncEvent::~FPooledSyncEvent

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 14 · function

```
FPooledSyncEvent::~FPooledSyncEvent()
```

AST · строки 14–17

```
16 Записывает в *this значение nullptr
```

<a id="sym-1215882"></a>

## FPooledSyncEvent::FPooledSyncEvent

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 20 · prototype

```
FPooledSyncEvent::FPooledSyncEvent(FPooledSyncEvent &&)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215883"></a>

## FPooledSyncEvent::FPooledSyncEvent

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 21 · prototype

```
FPooledSyncEvent::FPooledSyncEvent(const FPooledSyncEvent &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215884"></a>

## FPooledSyncEvent::operator =

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 22 · prototype

```
FPooledSyncEvent & FPooledSyncEvent::operator =(FPooledSyncEvent &&)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215885"></a>

## FPooledSyncEvent::operator =

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 23 · prototype

```
FPooledSyncEvent & FPooledSyncEvent::operator =(const FPooledSyncEvent &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215886"></a>

## FPooledSyncEvent::operator bool

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 25 · function

```
FPooledSyncEvent::operator bool() const
```

Границы Ctags · строки 25–28

```
27 Возвращает !!this->Event
```

<a id="sym-1215887"></a>

## FPooledSyncEvent::operator ->

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 30 · function

```
FEvent * FPooledSyncEvent::operator ->() const
```

AST · строки 30–33

```
32 Возвращает this->Event
```

<a id="sym-1215888"></a>

## FPooledSyncEvent::operator =

Source/Runtime/Core/Public/HAL/PooledSyncEvent.h, строка 35 · function

```
FPooledSyncEvent & FPooledSyncEvent::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 35–43

```
37 Если (Event)
39   Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
40   Записывает в Event значение nullptr
42 Возвращает *this
```

<a id="sym-1215889"></a>

## FRunnable::Init

Source/Runtime/Core/Public/HAL/Runnable.h, строка 32 · function

```
bool FRunnable::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1215890"></a>

## FRunnable::Run

Source/Runtime/Core/Public/HAL/Runnable.h, строка 45 · prototype

```
uint32 FRunnable::Run()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215891"></a>

## FRunnable::Stop

Source/Runtime/Core/Public/HAL/Runnable.h, строка 53 · function

```
void FRunnable::Stop()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1215892"></a>

## FRunnable::Exit

Source/Runtime/Core/Public/HAL/Runnable.h, строка 61 · function

```
void FRunnable::Exit()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1215893"></a>

## FRunnable::GetSingleThreadInterface

Source/Runtime/Core/Public/HAL/Runnable.h, строка 69 · function

```
class:FSingleThreadRunnable * FRunnable::GetSingleThreadInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–72

```
71 Возвращает nullptr
```

<a id="sym-1215894"></a>

## FRunnable::~FRunnable

Source/Runtime/Core/Public/HAL/Runnable.h, строка 75 · prototype

```
FRunnable::~FRunnable()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215895"></a>

## FRunnableThread::GetTlsSlot

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 33 · prototype

```
uint32 FRunnableThread::GetTlsSlot()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193848)

Комментарий исходника

```
Gets a new Tls slot for storing the runnable thread pointer.
```

<a id="sym-1215896"></a>

## FRunnableThread::Create

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 44 · prototype

```
FRunnableThread * FRunnableThread::Create(class FRunnable * InRunnable,const TCHAR * ThreadName,uint32 InStackSize=0,EThreadPriority InThreadPri=TPri_Normal,uint64 InThreadAffinityMask=FPlatformAffinity::GetNoAffinityMask (),EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193851)

Комментарий исходника

```
Factory method to create a thread with the specified stack size and thread priority.

@param InRunnable The runnable object to execute
@param ThreadName Name of the thread
@param InStackSize The size of the stack to create. 0 means use the current thread's stack size
@param InThreadPri Tells the thread whether it needs to adjust its priority or not. Defaults to normal priority
@return The newly created thread or nullptr if it failed
```

<a id="sym-1215897"></a>

## FRunnableThread::SetThreadPriority

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 57 · prototype

```
void FRunnableThread::SetThreadPriority(EThreadPriority NewPriority)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215898"></a>

## FRunnableThread::SetThreadAffinity

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 66 · function

```
bool FRunnableThread::SetThreadAffinity(const FThreadAffinity & Affinity)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1215899"></a>

## FRunnableThread::Suspend

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 74 · prototype

```
void FRunnableThread::Suspend(bool bShouldPause=true)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215900"></a>

## FRunnableThread::Kill

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 86 · prototype

```
bool FRunnableThread::Kill(bool bShouldWait=true)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215901"></a>

## FRunnableThread::WaitForCompletion

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 89 · prototype

```
void FRunnableThread::WaitForCompletion()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215902"></a>

## FRunnableThread::GetThreadType

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 103 · function

```
FRunnableThread::ThreadType FRunnableThread::GetThreadType() const
```

AST · строки 103–106

```
105 Возвращает ThreadType::Real
```

<a id="sym-1215903"></a>

## FRunnableThread::GetThreadID

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 114 · function

```
const uint32 FRunnableThread::GetThreadID() const
```

AST · строки 114–117

```
116 Возвращает ThreadID
```

<a id="sym-1215904"></a>

## FRunnableThread::GetThreadName

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 125 · function

```
const FString & FRunnableThread::GetThreadName() const
```

Границы Ctags · строки 125–128

```
127 Возвращает ThreadName
```

<a id="sym-1215905"></a>

## FRunnableThread::GetThreadPriority

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 131 · function

```
EThreadPriority FRunnableThread::GetThreadPriority() const
```

AST · строки 131–134

```
133 Возвращает ThreadPriority
```

<a id="sym-1215906"></a>

## FRunnableThread::FRunnableThread

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 137 · prototype

```
FRunnableThread::FRunnableThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193849)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1215907"></a>

## FRunnableThread::~FRunnableThread

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 140 · prototype

```
FRunnableThread::~FRunnableThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193850)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1215908"></a>

## FRunnableThread::GetRunnableThread

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 145 · function

```
FRunnableThread * FRunnableThread::GetRunnableThread()
```

AST · строки 145–149

```
147 Объявляет — FRunnableThread* RunnableThread = (FRunnableThread*)FPlatformTLS::GetTlsValue(RunnableTlsSlot);
148 Возвращает RunnableThread
```

<a id="sym-1215909"></a>

## FRunnableThread::CreateInternal

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 162 · prototype

```
bool FRunnableThread::CreateInternal(FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize=0,EThreadPriority InThreadPri=TPri_Normal,uint64 InThreadAffinityMask=0,EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1215910"></a>

## FRunnableThread::SetTls

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 168 · prototype

```
void FRunnableThread::SetTls()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193854)

Комментарий исходника

```
Stores this instance in the runnable thread TLS slot.
```

<a id="sym-1215911"></a>

## FRunnableThread::FreeTls

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 171 · prototype

```
void FRunnableThread::FreeTls()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193855)

Комментарий исходника

```
Deletes all FTlsAutoCleanup objects created for this thread.
```

<a id="sym-1215912"></a>

## FRunnableThread::SetupCreatedThread

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 194 · prototype

```
void FRunnableThread::SetupCreatedThread(FRunnableThread * & NewThread,class FRunnable * InRunnable,const TCHAR * ThreadName,uint32 InStackSize,EThreadPriority InThreadPri,uint64 InThreadAffinityMask,EThreadCreateFlags InCreateFlags)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193852)

Комментарий исходника

```
Called to setup a newly created RunnableThread
```

<a id="sym-1215913"></a>

## FRunnableThread::Tick

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 197 · function

```
void FRunnableThread::Tick()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1215914"></a>

## FRunnableThread::OnPreFork

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 202 · function

```
void FRunnableThread::OnPreFork()
```

AST · строки 202–205

```
204 Вызывает checkf(false, TEXT("Only forkable threads should receive OnPreFork."))
```

<a id="sym-1215915"></a>

## FRunnableThread::OnPostFork

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 210 · function

```
void FRunnableThread::OnPostFork()
```

AST · строки 210–213

```
212 Вызывает checkf(false, TEXT("Only forkable threads should receive OnPostFork."))
```

<a id="sym-1215916"></a>

## FRunnableThread::PostCreate

Source/Runtime/Core/Public/HAL/RunnableThread.h, строка 218 · prototype

```
void FRunnableThread::PostCreate(EThreadPriority ThreadPriority)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193853)

Комментарий исходника

```
Called after the internal thread is created so it can register debug information
```

<a id="sym-1215917"></a>

## FThread::FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 32 · function

```
FThread::FThread()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1215918"></a>

## FThread::FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 45 · prototype

```
FThread::FThread(TCHAR const * ThreadName,TUniqueFunction<void ()> && ThreadFunction,uint32 StackSize=0,EThreadPriority ThreadPriority=TPri_Normal,FThreadAffinity ThreadAffinity=FThreadAffinity (),EForkable IsForkable=NonForkable)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193723)

Комментарий исходника

```
Creates and immediately starts a new system thread that will execute `ThreadFunction` argument.
Can return before the thread is actually started or when it already finished execution.
@param ThreadName Name of the thread
@param ThreadFunction The function that will be executed by the newly created thread
@param StackSize The size of the stack to create. 0 means use the current thread's stack size
@param ThreadPriority Tells the thread whether it needs to adjust its priority or not. Defaults to normal priority
@param ThreadAffinity Tells the thread whether it needs to adjust its affinity or not. Defaults to no affinity
@param IsForkable Tells the thread whether it can be forked. Defaults to NonForkable
```

<a id="sym-1215919"></a>

## FThread::FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 56 · prototype

```
FThread::FThread(TCHAR const * ThreadName,TUniqueFunction<void ()> && ThreadFunction,TUniqueFunction<void ()> && SingleThreadTickFunction,uint32 StackSize=0,EThreadPriority ThreadPriority=TPri_Normal,FThreadAffinity ThreadAffinity=FThreadAffinity (),EForkable IsForkable=NonForkable)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193724)

Комментарий исходника

```
with SingleThreadTickFunction that will be executed every frame if running with `-nothreading
(FPlatformProcess::SupportsMultithreading() == false)
```

<a id="sym-1215920"></a>

## FThread::FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 67 · prototype

```
FThread::FThread(const FThread &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1215921"></a>

## FThread::operator =

Source/Runtime/Core/Public/HAL/Thread.h, строка 68 · prototype

```
FThread & FThread::operator =(const FThread &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1215922"></a>

## FThread::FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 70 · prototype

```
FThread::FThread(FThread &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1215923"></a>

## FThread::operator =

Source/Runtime/Core/Public/HAL/Thread.h, строка 75 · prototype

```
FThread & FThread::operator =(FThread && Other)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193725)

Комментарий исходника

```
Move assignment operator.
Asserts if the instance is joinable.
```

<a id="sym-1215924"></a>

## FThread::~FThread

Source/Runtime/Core/Public/HAL/Thread.h, строка 80 · prototype

```
FThread::~FThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193726)

Комментарий исходника

```
Destructor asserts if the instance is not joined or detached.
```

<a id="sym-1215925"></a>

## FThread::IsJoinable

Source/Runtime/Core/Public/HAL/Thread.h, строка 88 · prototype

```
bool FThread::IsJoinable() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193727)

Комментарий исходника

```
Checks if the thread object identifies an active thread of execution. 
A thread that has finished executing code, but has not yet been joined is still considered an active 
thread of execution and is therefore joinable.
@see Join
```

<a id="sym-1215926"></a>

## FThread::Join

Source/Runtime/Core/Public/HAL/Thread.h, строка 97 · prototype

```
void FThread::Join()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193728)

Комментарий исходника

```
Blocks the current thread until the thread identified by `this` finishes its execution.
The completion of the thread identified by `this` synchronizes with the corresponding successful return from Join().
No synchronization is performed on `this` itself. Concurrently calling Join() on the same FThread object 
from multiple threads constitutes a data race that results in undefined behavior.
@see IsJoinable
```

<a id="sym-1215927"></a>

## FThread::GetThreadId

Source/Runtime/Core/Public/HAL/Thread.h, строка 104 · prototype

```
uint32 FThread::GetThreadId() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193729)

Комментарий исходника

```
@return Thread ID for this thread
```

<a id="sym-1215928"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnThreadStuck,uint32)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnThreadStuck,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1215929"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnThreadUnstuck,uint32)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnThreadUnstuck,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1215930"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnHangDelegate,uint32)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHangDelegate,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1215931"></a>

## FThreadHeartBeatClock::FThreadHeartBeatClock

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 39 · prototype

```
FThreadHeartBeatClock::FThreadHeartBeatClock(double InMaxTimeStep)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193730)

<a id="sym-1215932"></a>

## FThreadHeartBeatClock::Tick

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 41 · prototype

```
void FThreadHeartBeatClock::Tick()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193731)

<a id="sym-1215933"></a>

## FThreadHeartBeatClock::Seconds

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 42 · prototype

```
double FThreadHeartBeatClock::Seconds()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193732)

<a id="sym-1215934"></a>

## FThreadHeartBeat::FHeartBeatInfo::FHeartBeatInfo

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 56 · function

```
FThreadHeartBeat::FHeartBeatInfo::FHeartBeatInfo()
```

AST · строки 56–64

```
57 Инициализирует — : LastHeartBeatTime(0.0) , LastHangTime(0.0) , SuspendedCount(0) , HangDuration(0) , LastStuckTime(0.0) , StuckDuration(0.0) , HeartBeatName()
64 Пустое тело функции.
```

<a id="sym-1215935"></a>

## FThreadHeartBeat::FHeartBeatInfo::Suspend

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 83 · function

```
void FThreadHeartBeat::FHeartBeatInfo::Suspend()
```

AST · строки 83–86

```
85 Операция — SuspendedCount++
```

<a id="sym-1215936"></a>

## FThreadHeartBeat::FHeartBeatInfo::Resume

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 88 · function

```
void FThreadHeartBeat::FHeartBeatInfo::Resume(double CurrentTime)
```

AST · строки 88–95

```
90 Вызывает check(SuspendedCount > 0)
91 Если (--SuspendedCount == 0)
93   Записывает в LastHeartBeatTime значение CurrentTime
```

<a id="sym-1215937"></a>

## FThreadHeartBeat::FThreadHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 148 · prototype

```
FThreadHeartBeat::FThreadHeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193733)

<a id="sym-1215938"></a>

## FThreadHeartBeat::~FThreadHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 149 · prototype

```
FThreadHeartBeat::~FThreadHeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193734)

<a id="sym-1215939"></a>

## FThreadHeartBeat::OnHang

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 151 · prototype

```
void FORCENOINLINE FThreadHeartBeat::OnHang(double HangDuration,uint32 ThreadThatHung)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193741)

<a id="sym-1215940"></a>

## FThreadHeartBeat::OnPresentHang

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 152 · prototype

```
void FORCENOINLINE FThreadHeartBeat::OnPresentHang(double HangDuration)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193740)

<a id="sym-1215941"></a>

## FThreadHeartBeat::OnGPUHang

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 153 · prototype

```
void FORCENOINLINE FThreadHeartBeat::OnGPUHang(double HangDuration)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193742)

<a id="sym-1215942"></a>

## FThreadHeartBeat::IsEnabled

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 155 · prototype

```
bool FThreadHeartBeat::IsEnabled()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193753)

<a id="sym-1215943"></a>

## FThreadHeartBeat::InitSettingsInternal

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 157 · prototype

```
void FThreadHeartBeat::InitSettingsInternal()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193747)

<a id="sym-1215944"></a>

## FThreadHeartBeat::Get

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 171 · prototype

```
FThreadHeartBeat & FThreadHeartBeat::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193735)

Комментарий исходника

```
Gets the heartbeat singleton
```

<a id="sym-1215945"></a>

## FThreadHeartBeat::GetNoInit

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 172 · prototype

```
FThreadHeartBeat * FThreadHeartBeat::GetNoInit()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193738)

<a id="sym-1215946"></a>

## FThreadHeartBeat::Start

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 175 · prototype

```
void FThreadHeartBeat::Start()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193745)

Комментарий исходника

```
Begin measuring heartbeat
```

<a id="sym-1215947"></a>

## FThreadHeartBeat::InitSettings

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 177 · prototype

```
void FThreadHeartBeat::InitSettings()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193746)

Комментарий исходника

```
Update settings from command line or ini
```

<a id="sym-1215948"></a>

## FThreadHeartBeat::HeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 180 · prototype

```
void FThreadHeartBeat::HeartBeat(bool bReadConfig)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193748)

Комментарий исходника

```
Called from a thread once per frame to update the heartbeat time
```

<a id="sym-1215949"></a>

## FThreadHeartBeat::HeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 181 · prototype

```
void FThreadHeartBeat::HeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193749)

<a id="sym-1215950"></a>

## FThreadHeartBeat::PresentFrame

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 183 · prototype

```
void FThreadHeartBeat::PresentFrame()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193750)

Комментарий исходника

```
Called from the rendering or RHI thread when the platform RHI presents a frame (supported platforms only).
```

<a id="sym-1215951"></a>

## FThreadHeartBeat::CheckHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 185 · prototype

```
uint32 FThreadHeartBeat::CheckHeartBeat(double & OutHangDuration)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193754)

Комментарий исходника

```
Called by a supervising thread to check the threads' health
```

<a id="sym-1215952"></a>

## FThreadHeartBeat::KillHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 187 · prototype

```
void FThreadHeartBeat::KillHeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193759)

Комментарий исходника

```
Called by a thread when it's no longer expecting to be ticked
```

<a id="sym-1215953"></a>

## FThreadHeartBeat::MonitorFunctionStart

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 190 · prototype

```
void FThreadHeartBeat::MonitorFunctionStart()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193751)

Комментарий исходника

```
Called from a thread once on entry to a function to be monitored
```

<a id="sym-1215954"></a>

## FThreadHeartBeat::MonitorFunctionEnd

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 192 · prototype

```
void FThreadHeartBeat::MonitorFunctionEnd()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193752)

Комментарий исходника

```
Called by a thread when a function has completed and no longer needs to be monitored
```

<a id="sym-1215955"></a>

## FThreadHeartBeat::CheckFunctionHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 194 · prototype

```
uint32 FThreadHeartBeat::CheckFunctionHeartBeat(double & OutHangDuration)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193755)

Комментарий исходника

```
Called by a supervising thread to check all function calls' being monitored health
```

<a id="sym-1215956"></a>

## FThreadHeartBeat::MonitorCheckpointStart

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 200 · prototype

```
void FThreadHeartBeat::MonitorCheckpointStart(FName EndCheckPoint,double TimeToReachCheckpoint)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193756)

Комментарий исходника

```
Called from a thread to register a checkpoint to be monitored 
@param EndCheckPoint name of the checkpoint that needs to be reached. TimeToReachCheckPoint the time duration we have to reach the specified checkpoint.
```

<a id="sym-1215957"></a>

## FThreadHeartBeat::MonitorCheckpointEnd

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 202 · prototype

```
void FThreadHeartBeat::MonitorCheckpointEnd(FName CheckPoint)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193757)

Комментарий исходника

```
Called from a thread when a checkpoint has ended
```

<a id="sym-1215958"></a>

## FThreadHeartBeat::CheckCheckpointHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 204 · prototype

```
uint32 FThreadHeartBeat::CheckCheckpointHeartBeat(double & OutHangDuration)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193758)

Комментарий исходника

```
Called by a supervising thread to check all checkpoints forward progress
```

<a id="sym-1215959"></a>

## FThreadHeartBeat::SuspendHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 210 · prototype

```
void FThreadHeartBeat::SuspendHeartBeat(bool bAllThreads=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193760)

Комментарий исходника

```
Suspend heartbeat measuring for the current thread if the thread has already had a heartbeat 
@param bAllThreads If true, suspends heartbeat for all threads, not only the current one
```

<a id="sym-1215960"></a>

## FThreadHeartBeat::ResumeHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 215 · prototype

```
void FThreadHeartBeat::ResumeHeartBeat(bool bAllThreads=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193761)

Комментарий исходника

```
Resume heartbeat measuring for the current thread 
@param bAllThreads If true, resumes heartbeat for all threads, not only the current one
```

<a id="sym-1215961"></a>

## FThreadHeartBeat::IsBeating

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 220 · prototype

```
bool FThreadHeartBeat::IsBeating()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193762)

Комментарий исходника

```
Returns true/false if this thread is currently performing heartbeat monitoring
```

<a id="sym-1215962"></a>

## FThreadHeartBeat::SetDurationMultiplier

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 226 · prototype

```
void FThreadHeartBeat::SetDurationMultiplier(double NewMultiplier)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193763)

Комментарий исходника

```
Sets a multiplier to the hang duration (>= 1.0).
Can be used to extend the duration during loading screens etc.
```

<a id="sym-1215963"></a>

## FThreadHeartBeat::GetLastHungThreadId

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 232 · function

```
uint32 FThreadHeartBeat::GetLastHungThreadId() const
```

AST · строки 232–232

```
232 Возвращает LastHungThreadId
```

<a id="sym-1215964"></a>

## FThreadHeartBeat::GetLastStuckThreadId

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 238 · function

```
uint32 FThreadHeartBeat::GetLastStuckThreadId() const
```

AST · строки 238–238

```
238 Возвращает LastStuckThreadId
```

<a id="sym-1215965"></a>

## FThreadHeartBeat::GetOnThreadStuck

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 243 · function

```
FOnThreadStuck & FThreadHeartBeat::GetOnThreadStuck()
```

Границы Ctags · строки 243–243

```
243 Возвращает OnStuck
```

<a id="sym-1215966"></a>

## FThreadHeartBeat::GetOnThreadUnstuck

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 244 · function

```
FOnThreadUnstuck & FThreadHeartBeat::GetOnThreadUnstuck()
```

Границы Ctags · строки 244–244

```
244 Возвращает OnUnstuck
```

<a id="sym-1215967"></a>

## FThreadHeartBeat::GetOnHangDelegate

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 250 · function

```
FOnHangDelegate & FThreadHeartBeat::GetOnHangDelegate()
```

Границы Ctags · строки 250–250

```
250 Возвращает OnHangDelegate
```

<a id="sym-1215968"></a>

## FThreadHeartBeat::GetHangDuration

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 255 · function

```
double FThreadHeartBeat::GetHangDuration() const
```

AST · строки 255–255

```
255 Возвращает ConfigHangDuration
```

<a id="sym-1215969"></a>

## FThreadHeartBeat::Init

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 258 · prototype

```
bool FThreadHeartBeat::Init()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193739)

Комментарий исходника

```
~ Begin FRunnable Interface.
```

<a id="sym-1215970"></a>

## FThreadHeartBeat::Run

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 259 · prototype

```
uint32 FThreadHeartBeat::Run()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193743)

<a id="sym-1215971"></a>

## FThreadHeartBeat::Stop

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 260 · prototype

```
void FThreadHeartBeat::Stop()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193744)

<a id="sym-1215972"></a>

## FSlowHeartBeatScope::FSlowHeartBeatScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 271 · function

```
FSlowHeartBeatScope::FSlowHeartBeatScope(bool bAllThreads=false)
```

AST · строки 271–280

```
272 Инициализирует — : bSuspendedAllThreads(bAllThreads) , bSuspended(false)
275 Если (FThreadHeartBeat* HB = FThreadHeartBeat::GetNoInit())
277   Записывает в bSuspended значение true
278   Вызывает HB->SuspendHeartBeat(bSuspendedAllThreads)
```

<a id="sym-1215973"></a>

## FSlowHeartBeatScope::~FSlowHeartBeatScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 281 · function

```
FSlowHeartBeatScope::~FSlowHeartBeatScope()
```

AST · строки 281–290

```
283 Если (bSuspended)
285   Если (FThreadHeartBeat* HB = FThreadHeartBeat::GetNoInit())
287     Вызывает HB->ResumeHeartBeat(bSuspendedAllThreads)
```

<a id="sym-1215974"></a>

## FFunctionHeartBeatScope::FFunctionHeartBeatScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 299 · function

```
FFunctionHeartBeatScope::FFunctionHeartBeatScope()
```

AST · строки 299–307

```
300 Инициализирует — : bStartedMonitor(false)
302 Если (FThreadHeartBeat* HB = FThreadHeartBeat::GetNoInit())
304   Записывает в bStartedMonitor значение true
305   Вызывает HB->MonitorFunctionStart()
```

<a id="sym-1215975"></a>

## FFunctionHeartBeatScope::~FFunctionHeartBeatScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 308 · function

```
FFunctionHeartBeatScope::~FFunctionHeartBeatScope()
```

AST · строки 308–317

```
310 Если (bStartedMonitor)
312   Если (FThreadHeartBeat* HB = FThreadHeartBeat::GetNoInit())
314     Вызывает HB->MonitorFunctionEnd()
```

<a id="sym-1215976"></a>

## FGameThreadHitchHeartBeatThreaded::FGameThreadHitchHeartBeatThreaded

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 363 · prototype

```
FGameThreadHitchHeartBeatThreaded::FGameThreadHitchHeartBeatThreaded()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193764)

<a id="sym-1215977"></a>

## FGameThreadHitchHeartBeatThreaded::~FGameThreadHitchHeartBeatThreaded

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 364 · prototype

```
FGameThreadHitchHeartBeatThreaded::~FGameThreadHitchHeartBeatThreaded()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193765)

<a id="sym-1215978"></a>

## FGameThreadHitchHeartBeatThreaded::InitSettingsInternal

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 366 · prototype

```
void FGameThreadHitchHeartBeatThreaded::InitSettingsInternal()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193772)

<a id="sym-1215979"></a>

## FGameThreadHitchHeartBeatThreaded::Get

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 377 · prototype

```
FGameThreadHitchHeartBeatThreaded & FGameThreadHitchHeartBeatThreaded::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193766)

Комментарий исходника

```
Gets the heartbeat singleton
```

<a id="sym-1215980"></a>

## FGameThreadHitchHeartBeatThreaded::GetNoInit

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 378 · prototype

```
FGameThreadHitchHeartBeatThreaded * FGameThreadHitchHeartBeatThreaded::GetNoInit()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193769)

<a id="sym-1215981"></a>

## FGameThreadHitchHeartBeatThreaded::InitSettings

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 381 · prototype

```
void FGameThreadHitchHeartBeatThreaded::InitSettings()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193771)

Комментарий исходника

```
Update settings from command line or ini
```

<a id="sym-1215982"></a>

## FGameThreadHitchHeartBeatThreaded::FrameStart

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 386 · prototype

```
void FGameThreadHitchHeartBeatThreaded::FrameStart(bool bSkipThisFrame=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193775)

Комментарий исходника

```
Called at the start of a frame to register the time we are looking to detect a hitch
```

<a id="sym-1215983"></a>

## FGameThreadHitchHeartBeatThreaded::GetFrameStartTime

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 388 · prototype

```
double FGameThreadHitchHeartBeatThreaded::GetFrameStartTime()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193779)

<a id="sym-1215984"></a>

## FGameThreadHitchHeartBeatThreaded::GetCurrentTime

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 389 · prototype

```
double FGameThreadHitchHeartBeatThreaded::GetCurrentTime()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193780)

<a id="sym-1215985"></a>

## FGameThreadHitchHeartBeatThreaded::SuspendHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 394 · prototype

```
void FGameThreadHitchHeartBeatThreaded::SuspendHeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193776)

Комментарий исходника

```
Suspend heartbeat hitch detection. Must call ResumeHeartBeat later to resume.
```

<a id="sym-1215986"></a>

## FGameThreadHitchHeartBeatThreaded::ResumeHeartBeat

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 399 · prototype

```
void FGameThreadHitchHeartBeatThreaded::ResumeHeartBeat()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193777)

Комментарий исходника

```
Resume heartbeat hitch detection. Call only after first calling SuspendHeartBeat.
```

<a id="sym-1215987"></a>

## FGameThreadHitchHeartBeatThreaded::IsStartedSuspended

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 404 · prototype

```
bool FGameThreadHitchHeartBeatThreaded::IsStartedSuspended()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193778)

Комментарий исходника

```
Check if started suspended.
```

<a id="sym-1215988"></a>

## FGameThreadHitchHeartBeatThreaded::Restart

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 407 · function

```
void FGameThreadHitchHeartBeatThreaded::Restart()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-1215989"></a>

## FGameThreadHitchHeartBeatThreaded::PostFork

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 408 · function

```
void FGameThreadHitchHeartBeatThreaded::PostFork()
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-1215990"></a>

## FGameThreadHitchHeartBeatThreaded::Init

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 411 · prototype

```
bool FGameThreadHitchHeartBeatThreaded::Init()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193770)

Комментарий исходника

```
~ Begin FRunnable Interface.
```

<a id="sym-1215991"></a>

## FGameThreadHitchHeartBeatThreaded::Run

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 412 · prototype

```
uint32 FGameThreadHitchHeartBeatThreaded::Run()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193773)

<a id="sym-1215992"></a>

## FGameThreadHitchHeartBeatThreaded::Stop

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 413 · prototype

```
void FGameThreadHitchHeartBeatThreaded::Stop()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193774)

<a id="sym-1215993"></a>

## FDisableHitchDetectorScope::FDisableHitchDetectorScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 426 · function

```
UE_FORCEINLINE_HINT FDisableHitchDetectorScope::FDisableHitchDetectorScope()
```

AST · строки 426–429

```
428 Вызывает FGameThreadHitchHeartBeat::Get().SuspendHeartBeat()
```

<a id="sym-1215994"></a>

## FDisableHitchDetectorScope::~FDisableHitchDetectorScope

Source/Runtime/Core/Public/HAL/ThreadHeartBeat.h, строка 430 · function

```
UE_FORCEINLINE_HINT FDisableHitchDetectorScope::~FDisableHitchDetectorScope()
```

AST · строки 430–433

```
432 Вызывает FGameThreadHitchHeartBeat::Get().ResumeHeartBeat()
```

<a id="sym-1215995"></a>

## FThreadManager::CheckThreadListSafeToContinueIteration

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 32 · prototype

```
bool FThreadManager::CheckThreadListSafeToContinueIteration()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193819)

<a id="sym-1215996"></a>

## FThreadManager::OnThreadListModified

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 33 · prototype

```
void FThreadManager::OnThreadListModified()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193820)

<a id="sym-1215997"></a>

## FThreadManager::FThreadManager

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 37 · prototype

```
FThreadManager::FThreadManager()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193817)

<a id="sym-1215998"></a>

## FThreadManager::~FThreadManager

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 38 · prototype

```
FThreadManager::~FThreadManager()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193818)

<a id="sym-1215999"></a>

## FThreadManager::AddThread

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 46 · prototype

```
void FThreadManager::AddThread(uint32 ThreadId,FRunnableThread * Thread)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193821)

Комментарий исходника

```
Used internally to add a new thread object.

@param Thread thread object.
@see RemoveThread
```

<a id="sym-1216000"></a>

## FThreadManager::RemoveThread

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 54 · prototype

```
void FThreadManager::RemoveThread(FRunnableThread * Thread)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193822)

Комментарий исходника

```
Used internally to remove thread object.

@param Thread thread object to be removed.
@see AddThread
```

